//! Finite IEEE 754 binary64 values with checked operations.

use core::fmt;
use core::str::FromStr;

use crate::{ApproximateScalar, MathError};

/// A finite IEEE 754 binary64 value.
///
/// # Purpose
///
/// `Float` gives access to approximate arithmetic without silent NaN or
/// infinity. Every operation is checked and returns a [`MathError`] when
/// the result is undefined or not finite.
///
/// # Mathematical definition
///
/// A `Float` represents a finite real value with IEEE 754 binary64
/// rounding to nearest, ties to even. NaN and infinities are not valid
/// values of this type.
///
/// # Contract
///
/// - Every constructed `Float` is finite.
/// - [`Float::checked_add`], [`Float::checked_sub`], [`Float::checked_mul`],
///   [`Float::checked_div`], and [`Float::checked_sqrt`] return `Ok` only
///   for a finite, defined result.
/// - Division by `+0.0` or `-0.0` returns [`MathError::DivisionByZero`].
/// - A result that overflows to infinity returns [`MathError::Overflow`].
/// - The square root of a negative value returns [`MathError::Domain`].
///
/// # Numerical behavior
///
/// Rounds as IEEE 754 binary64 with round-to-nearest-ties-even. No wider
/// precision is used. `Float` implements [`ApproximateScalar`] only. It
/// does not implement `Ring` or `Field`, because rounding and overflow
/// break the field laws.
///
/// # Complexity
///
/// Every operation is `O(1)` time and space.
///
/// # Examples
///
/// ```
/// use tusi::{Float, MathError};
///
/// let a = Float::new(1.5).unwrap();
/// let b = Float::new(0.25).unwrap();
/// assert_eq!(a.checked_add(b), Ok(Float::new(1.75).unwrap()));
/// assert_eq!(a.checked_div(Float::new(0.0).unwrap()), Err(MathError::DivisionByZero));
/// assert_eq!(Float::new(f64::NAN), Err(MathError::Domain {
///     operation: "Float::new",
///     detail: "NaN is not allowed",
/// }));
/// assert_eq!(Float::new(f64::INFINITY).is_err(), true);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Float(f64);

impl Float {
    /// The value `0.0`.
    pub const ZERO: Self = Self(0.0);

    /// The value `1.0`.
    pub const ONE: Self = Self(1.0);

    /// Creates a `Float` from an `f64`.
    ///
    /// # Parameters
    ///
    /// - `value`: the value to store.
    ///
    /// # Errors
    ///
    /// - [`MathError::Domain`] when `value` is NaN or infinite.
    ///
    /// # Returns
    ///
    /// A finite `Float`. Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Float, MathError};
    ///
    /// assert_eq!(Float::new(2.5).unwrap().to_f64(), 2.5);
    /// assert_eq!(Float::new(-0.0).unwrap().to_f64(), 0.0);
    /// assert_eq!(
    ///     Float::new(f64::NEG_INFINITY),
    ///     Err(MathError::Domain {
    ///         operation: "Float::new",
    ///         detail: "infinite value is not allowed",
    ///     })
    /// );
    /// ```
    pub fn new(value: f64) -> Result<Self, MathError> {
        if value.is_nan() {
            return Err(MathError::Domain {
                operation: "Float::new",
                detail: "NaN is not allowed",
            });
        }
        if !value.is_finite() {
            return Err(MathError::Domain {
                operation: "Float::new",
                detail: "infinite value is not allowed",
            });
        }
        Ok(Self(value))
    }

    /// Returns the stored `f64`, which is always finite.
    ///
    /// Cost: `O(1)`.
    pub const fn to_f64(self) -> f64 {
        self.0
    }

    /// Returns `true` when the value is `+0.0` or `-0.0`.
    ///
    /// Cost: `O(1)`.
    pub fn is_zero(self) -> bool {
        self.0 == 0.0
    }

    /// Returns `true` when the value is strictly negative.
    ///
    /// `-0.0` is not negative by this test. Cost: `O(1)`.
    pub fn is_negative(self) -> bool {
        self.0 < 0.0
    }

    /// Returns the absolute value.
    ///
    /// Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Float;
    ///
    /// let x = Float::new(-3.5).unwrap();
    /// assert_eq!(x.abs(), Float::new(3.5).unwrap());
    /// ```
    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// Adds two finite values with overflow detection.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when the rounded result is infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Float, MathError};
    ///
    /// let max = Float::new(f64::MAX).unwrap();
    /// assert_eq!(max.checked_add(max), Err(MathError::Overflow));
    /// ```
    pub fn checked_add(self, rhs: Self) -> Result<Self, MathError> {
        finite_result(self.0 + rhs.0)
    }

    /// Subtracts `rhs` from `self` with overflow detection.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when the rounded result is infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Float;
    ///
    /// let a = Float::new(5.0).unwrap();
    /// let b = Float::new(2.0).unwrap();
    /// assert_eq!(a.checked_sub(b), Ok(Float::new(3.0).unwrap()));
    /// ```
    pub fn checked_sub(self, rhs: Self) -> Result<Self, MathError> {
        finite_result(self.0 - rhs.0)
    }

    /// Multiplies two finite values with overflow detection.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when the rounded result is infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Float, MathError};
    ///
    /// let a = Float::new(1e308).unwrap();
    /// assert_eq!(a.checked_mul(Float::new(10.0).unwrap()), Err(MathError::Overflow));
    /// ```
    pub fn checked_mul(self, rhs: Self) -> Result<Self, MathError> {
        finite_result(self.0 * rhs.0)
    }

    /// Divides `self` by `rhs` with zero and overflow detection.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `rhs` is `+0.0` or `-0.0`.
    /// - [`MathError::Overflow`] when the rounded result is infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Float, MathError};
    ///
    /// let a = Float::new(1.0).unwrap();
    /// let zero = Float::new(-0.0).unwrap();
    /// assert_eq!(a.checked_div(Float::new(4.0).unwrap()), Ok(Float::new(0.25).unwrap()));
    /// assert_eq!(a.checked_div(zero), Err(MathError::DivisionByZero));
    /// ```
    pub fn checked_div(self, rhs: Self) -> Result<Self, MathError> {
        if rhs.0 == 0.0 {
            return Err(MathError::DivisionByZero);
        }
        finite_result(self.0 / rhs.0)
    }

    /// Returns the square root with domain detection.
    ///
    /// # Errors
    ///
    /// - [`MathError::Domain`] when `self` is negative.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Float, MathError};
    ///
    /// assert_eq!(Float::new(9.0).unwrap().checked_sqrt(), Ok(Float::new(3.0).unwrap()));
    /// assert!(matches!(
    ///     Float::new(-1.0).unwrap().checked_sqrt(),
    ///     Err(MathError::Domain { .. })
    /// ));
    /// ```
    pub fn checked_sqrt(self) -> Result<Self, MathError> {
        if self.0 < 0.0 {
            return Err(MathError::Domain {
                operation: "Float::checked_sqrt",
                detail: "negative input",
            });
        }
        Ok(Self(self.0.sqrt()))
    }

    /// Negates the value.
    ///
    /// Negation of a finite float is always finite, so this cannot fail.
    /// Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Float;
    ///
    /// assert_eq!(Float::new(2.0).unwrap().checked_neg(), Ok(Float::new(-2.0).unwrap()));
    /// ```
    pub fn checked_neg(self) -> Result<Self, MathError> {
        Ok(Self(-self.0))
    }
}

fn finite_result(value: f64) -> Result<Float, MathError> {
    if value.is_finite() {
        Ok(Float(value))
    } else {
        Err(MathError::Overflow)
    }
}

impl fmt::Display for Float {
    /// Formats the value with the default `f64` formatting.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Error returned when a string is not a valid finite `Float`.
///
/// # Examples
///
/// ```
/// use tusi::Float;
///
/// assert!("2.5".parse::<Float>().is_ok());
/// assert!("not a number".parse::<Float>().is_err());
/// assert!("NaN".parse::<Float>().is_err());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseFloatError {
    reason: &'static str,
}

impl fmt::Display for ParseFloatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid float: {}", self.reason)
    }
}

impl std::error::Error for ParseFloatError {}

impl FromStr for Float {
    type Err = ParseFloatError;

    /// Parses decimal float text. NaN, infinities, and invalid text are
    /// rejected.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.trim().parse::<f64>() {
            Ok(value) => Float::new(value).map_err(|err| ParseFloatError {
                reason: match err {
                    MathError::Domain { .. } => "value must be finite and not NaN",
                    _ => "value is not valid",
                },
            }),
            Err(_) => Err(ParseFloatError {
                reason: "syntax error",
            }),
        }
    }
}

impl ApproximateScalar for Float {}
