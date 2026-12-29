//! Numeric infrastructure: approximate arithmetic with explicit semantics.
//!
//! The module keeps approximate computation separate from exact types such
//! as [`crate::Rational`]:
//!
//! - [`Float`]: a finite IEEE 754 binary64 value with checked operations.
//! - [`Interval`]: a closed real interval with outward rounding, plus the
//!   rounding helpers [`next_up`] and [`next_down`].
//! - [`PrecisionPolicy`]: tolerances for approximate comparison.
//! - [`ErrorBound`]: a conservative absolute error bound for reporting.
//!
//! # Numerical semantics
//!
//! - `Float` uses round-to-nearest-ties-even. NaN, infinities, overflow,
//!   division by zero, and invalid domains return [`crate::MathError`].
//! - `Interval` widens every computed bound by one representable value in
//!   the safe direction. This is conservative: an enclosure is always
//!   valid, though it can be wider than the tightest one.
//! - Neither type implements `Ring` or `Field`. `Float` implements the
//!   [`crate::ApproximateScalar`] marker only.
//!
//! # Examples
//!
//! ```
//! use tusi::numeric::{Float, Interval, PrecisionPolicy};
//!
//! let x = Float::new(0.1).unwrap().checked_add(Float::new(0.2).unwrap()).unwrap();
//! let y = Float::new(0.3).unwrap();
//! assert!(PrecisionPolicy::DEFAULT.approx_eq(x.to_f64(), y.to_f64()));
//!
//! let a = Interval::from_point(0.1).unwrap();
//! let b = Interval::from_point(0.2).unwrap();
//! let sum = a.checked_add(b).unwrap();
//! assert!(sum.contains(0.3));
//! ```

mod error_bound;
mod float;
mod interval;

pub use error_bound::ErrorBound;
pub use float::{Float, ParseFloatError};
pub use interval::{Interval, next_down, next_up};

use crate::MathError;

/// Tolerances for approximate comparison of floating-point values.
///
/// # Purpose
///
/// Gives algorithms one validated policy for "close enough" tests. The
/// policy combines a relative tolerance with an absolute tolerance.
///
/// # Mathematical definition
///
/// For finite values `a` and `b`, `approx_eq(a, b)` is true when
///
/// `|a - b| <= max(relative_tolerance * max(|a|, |b|), absolute_tolerance)`.
///
/// # Invariants
///
/// - `relative_tolerance` is finite and in `[0, 1]`.
/// - `absolute_tolerance` is finite and `>= 0`.
///
/// # Errors
///
/// [`PrecisionPolicy::new`] returns [`MathError::Domain`] for a NaN,
/// infinite, negative, or greater-than-one tolerance.
///
/// # Note
///
/// `approx_eq` is reflexive and symmetric, but it is not transitive. Do not
/// use it as an equality for keys or sorting.
///
/// # Examples
///
/// ```
/// use tusi::{MathError, PrecisionPolicy};
///
/// let policy = PrecisionPolicy::new(1e-9, 1e-12).unwrap();
/// assert!(policy.approx_eq(1.0, 1.0 + 1e-12));
/// assert!(!policy.approx_eq(1.0, 1.001));
/// assert!(!policy.approx_eq(f64::NAN, f64::NAN));
/// assert!(!policy.approx_eq(f64::INFINITY, f64::INFINITY));
/// assert!(matches!(PrecisionPolicy::new(-1.0, 0.0), Err(MathError::Domain { .. })));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrecisionPolicy {
    relative_tolerance: f64,
    absolute_tolerance: f64,
}

impl PrecisionPolicy {
    /// Default policy: relative tolerance `1e-12`, absolute tolerance `0`.
    pub const DEFAULT: Self = Self {
        relative_tolerance: 1e-12,
        absolute_tolerance: 0.0,
    };

    /// Creates a validated precision policy.
    ///
    /// # Parameters
    ///
    /// - `relative_tolerance`: relative tolerance in `[0, 1]`.
    /// - `absolute_tolerance`: absolute tolerance `>= 0`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] when a tolerance is NaN, infinite,
    /// negative, or when `relative_tolerance > 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::PrecisionPolicy;
    ///
    /// let p = PrecisionPolicy::new(1e-6, 1e-9).unwrap();
    /// assert_eq!(p.relative_tolerance(), 1e-6);
    /// assert_eq!(p.absolute_tolerance(), 1e-9);
    /// ```
    pub fn new(relative_tolerance: f64, absolute_tolerance: f64) -> Result<Self, MathError> {
        if !relative_tolerance.is_finite() || !absolute_tolerance.is_finite() {
            return Err(MathError::Domain {
                operation: "PrecisionPolicy::new",
                detail: "tolerances must be finite",
            });
        }
        if relative_tolerance < 0.0 || absolute_tolerance < 0.0 {
            return Err(MathError::Domain {
                operation: "PrecisionPolicy::new",
                detail: "tolerances must be non-negative",
            });
        }
        if relative_tolerance > 1.0 {
            return Err(MathError::Domain {
                operation: "PrecisionPolicy::new",
                detail: "relative tolerance must not exceed 1",
            });
        }
        Ok(Self {
            relative_tolerance,
            absolute_tolerance,
        })
    }

    /// Returns the relative tolerance. Cost: `O(1)`.
    pub const fn relative_tolerance(self) -> f64 {
        self.relative_tolerance
    }

    /// Returns the absolute tolerance. Cost: `O(1)`.
    pub const fn absolute_tolerance(self) -> f64 {
        self.absolute_tolerance
    }

    /// Returns `true` when two finite values are within the policy.
    ///
    /// # Behavior
    ///
    /// Returns `false` when either input is NaN or infinite. Equal finite
    /// values, including `+0.0` and `-0.0`, return `true`. Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::PrecisionPolicy;
    ///
    /// let p = PrecisionPolicy::DEFAULT;
    /// assert!(p.approx_eq(0.0, -0.0));
    /// assert!(p.approx_eq(1.0, 1.0 + 4.0 * f64::EPSILON));
    /// assert!(!p.approx_eq(1.0, 1.1));
    /// ```
    pub fn approx_eq(self, a: f64, b: f64) -> bool {
        if !a.is_finite() || !b.is_finite() {
            return false;
        }
        let diff = (a - b).abs();
        if diff == 0.0 {
            return true;
        }
        let scale = a.abs().max(b.abs());
        let relative = self.relative_tolerance * scale;
        let threshold = if self.absolute_tolerance > relative {
            self.absolute_tolerance
        } else {
            relative
        };
        diff <= threshold
    }
}

impl Default for PrecisionPolicy {
    fn default() -> Self {
        Self::DEFAULT
    }
}
