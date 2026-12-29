//! Absolute numerical error bounds.

use core::fmt;

use super::{Interval, next_up};
use crate::MathError;

/// An upper bound on the absolute error of a finite approximation.
///
/// # Purpose
///
/// Reports how far an approximate finite value can be from an exact value.
/// The bound is always finite and non-negative. Operations round upward with
/// [`next_up`] so an accumulated bound does not fall below the true bound
/// through floating-point rounding.
///
/// # Mathematical definition
///
/// A bound `b` states that `|approx - exact| <= b` for the documented
/// approximation. This type stores `b` only; keeping the approximation and
/// the exact value is the caller's responsibility.
///
/// # Errors
///
/// [`ErrorBound::new`] returns [`MathError::Domain`] for NaN, infinite, or
/// negative values. [`ErrorBound::from_interval`] returns
/// [`MathError::Overflow`] when the interval width is infinite.
/// [`ErrorBound::checked_add`] and [`ErrorBound::checked_mul_scalar`] return
/// [`MathError::Overflow`] when the resulting bound is not finite.
///
/// # Examples
///
/// ```
/// use tusi::numeric::{ErrorBound, Interval};
///
/// let bound = ErrorBound::new(0.5).unwrap();
/// assert!(bound.contains(1.0, 1.4));
/// assert!(!bound.contains(1.0, 2.0));
///
/// let enclosure = Interval::new(1.0, 2.0).unwrap();
/// let from_interval = ErrorBound::from_interval(enclosure).unwrap();
/// assert!(from_interval.absolute() >= 1.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ErrorBound {
    absolute: f64,
}

impl ErrorBound {
    /// The zero error bound.
    pub const ZERO: Self = Self { absolute: 0.0 };

    /// Creates a validated absolute error bound.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] when `absolute` is NaN, infinite, or
    /// negative.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{ErrorBound, MathError};
    ///
    /// assert_eq!(ErrorBound::new(0.25).unwrap().absolute(), 0.25);
    /// assert!(matches!(ErrorBound::new(-1.0), Err(MathError::Domain { .. })));
    /// assert!(matches!(ErrorBound::new(f64::NAN), Err(MathError::Domain { .. })));
    /// ```
    pub fn new(absolute: f64) -> Result<Self, MathError> {
        if !absolute.is_finite() {
            return Err(MathError::Domain {
                operation: "ErrorBound::new",
                detail: "bound must be finite",
            });
        }
        if absolute < 0.0 {
            return Err(MathError::Domain {
                operation: "ErrorBound::new",
                detail: "bound must be non-negative",
            });
        }
        Ok(Self {
            absolute: if absolute == 0.0 { 0.0 } else { absolute },
        })
    }

    /// Returns the absolute bound.
    ///
    /// Cost: `O(1)`.
    pub const fn absolute(self) -> f64 {
        self.absolute
    }

    /// Returns `true` when the bound is zero.
    ///
    /// Cost: `O(1)`.
    pub fn is_zero(self) -> bool {
        self.absolute == 0.0
    }

    /// Builds a conservative error bound from an interval width.
    ///
    /// The width `hi - lo` bounds the distance from the midpoint to every
    /// point in the interval. For a point interval the result is
    /// [`ErrorBound::ZERO`]. The width is rounded upward with [`next_up`].
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when the interval width is infinite
    /// or its upward rounding is infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::numeric::{ErrorBound, Interval};
    ///
    /// let point = Interval::from_point(2.0).unwrap();
    /// assert!(ErrorBound::from_interval(point).unwrap().is_zero());
    ///
    /// let interval = Interval::new(1.0, 4.0).unwrap();
    /// assert!(ErrorBound::from_interval(interval).unwrap().absolute() >= 3.0);
    /// ```
    pub fn from_interval(interval: Interval) -> Result<Self, MathError> {
        let width = interval.width();
        if !width.is_finite() {
            return Err(MathError::Overflow);
        }
        if width == 0.0 {
            return Ok(Self::ZERO);
        }
        let rounded = next_up(width);
        if !rounded.is_finite() {
            return Err(MathError::Overflow);
        }
        Ok(Self { absolute: rounded })
    }

    /// Adds two error bounds conservatively.
    ///
    /// The sum is rounded upward. `ZERO + ZERO` is exactly `ZERO`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when the sum or its upward rounding
    /// is infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::numeric::ErrorBound;
    ///
    /// let a = ErrorBound::new(0.25).unwrap();
    /// let b = ErrorBound::new(0.5).unwrap();
    /// let sum = a.checked_add(b).unwrap();
    /// assert!(sum.absolute() >= 0.75);
    /// assert_eq!(ErrorBound::ZERO.checked_add(ErrorBound::ZERO).unwrap(), ErrorBound::ZERO);
    /// ```
    pub fn checked_add(self, other: Self) -> Result<Self, MathError> {
        let sum = self.absolute + other.absolute;
        if !sum.is_finite() {
            return Err(MathError::Overflow);
        }
        if sum == 0.0 {
            return Ok(Self::ZERO);
        }
        let rounded = next_up(sum);
        if !rounded.is_finite() {
            return Err(MathError::Overflow);
        }
        Ok(Self { absolute: rounded })
    }

    /// Scales an error bound by `|scale|` conservatively.
    ///
    /// This models multiplying an approximate value by a finite scalar. The
    /// product is rounded upward.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] when `scale` is NaN or infinite, and
    /// [`MathError::Overflow`] when the product or its upward rounding is
    /// infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::numeric::ErrorBound;
    /// use tusi::MathError;
    ///
    /// let bound = ErrorBound::new(0.25).unwrap();
    /// let scaled = bound.checked_mul_scalar(-2.0).unwrap();
    /// assert!(scaled.absolute() >= 0.5);
    /// assert!(matches!(
    ///     bound.checked_mul_scalar(f64::INFINITY),
    ///     Err(MathError::Domain { .. })
    /// ));
    /// ```
    pub fn checked_mul_scalar(self, scale: f64) -> Result<Self, MathError> {
        if !scale.is_finite() {
            return Err(MathError::Domain {
                operation: "ErrorBound::checked_mul_scalar",
                detail: "scale must be finite",
            });
        }
        if self.absolute == 0.0 || scale == 0.0 {
            return Ok(Self::ZERO);
        }
        let product = self.absolute * scale.abs();
        if !product.is_finite() {
            return Err(MathError::Overflow);
        }
        let rounded = next_up(product);
        if !rounded.is_finite() {
            return Err(MathError::Overflow);
        }
        Ok(Self { absolute: rounded })
    }

    /// Returns `true` when `approx` is within this bound of `exact`.
    ///
    /// Returns `false` when either value is NaN or infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::numeric::ErrorBound;
    ///
    /// let bound = ErrorBound::new(0.01).unwrap();
    /// assert!(bound.contains(1.005, 1.0));
    /// assert!(!bound.contains(1.02, 1.0));
    /// assert!(!bound.contains(f64::NAN, 1.0));
    /// assert!(!bound.contains(f64::INFINITY, f64::INFINITY));
    /// ```
    pub fn contains(self, approx: f64, exact: f64) -> bool {
        if !approx.is_finite() || !exact.is_finite() {
            return false;
        }
        (approx - exact).abs() <= self.absolute
    }
}

impl Default for ErrorBound {
    fn default() -> Self {
        Self::ZERO
    }
}

impl fmt::Display for ErrorBound {
    /// Formats the bound as `error <= b`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error <= {}", self.absolute)
    }
}
