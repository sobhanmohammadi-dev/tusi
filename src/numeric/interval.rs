//! Closed real intervals with outward rounding.

use core::fmt;

use crate::MathError;

/// Moves `x` to the next representable `f64` toward positive infinity.
///
/// # Behavior
///
/// - `next_up(f64::INFINITY)` returns `f64::INFINITY`.
/// - `next_up(f64::NAN)` returns `f64::NAN`.
/// - `next_up(0.0)` and `next_up(-0.0)` return the smallest positive
///   subnormal number.
/// - `next_up(f64::MAX)` returns `f64::INFINITY`.
///
/// The implementation uses bit patterns so it works on Rust 1.85, before
/// `f64::next_up` became stable. Cost: `O(1)`, no `unsafe`.
///
/// # Examples
///
/// ```
/// use tusi::numeric::next_up;
///
/// assert_eq!(next_up(1.0), 1.0 + f64::EPSILON);
/// assert_eq!(next_up(f64::MAX), f64::INFINITY);
/// ```
pub fn next_up(x: f64) -> f64 {
    if x.is_nan() || x == f64::INFINITY {
        return x;
    }
    if x == 0.0 {
        return f64::from_bits(1);
    }
    let bits = x.to_bits();
    if x > 0.0 {
        f64::from_bits(bits + 1)
    } else {
        f64::from_bits(bits - 1)
    }
}

/// Moves `x` to the next representable `f64` toward negative infinity.
///
/// # Behavior
///
/// - `next_down(f64::NEG_INFINITY)` returns `f64::NEG_INFINITY`.
/// - `next_down(f64::NAN)` returns `f64::NAN`.
/// - `next_down(0.0)` and `next_down(-0.0)` return the negative of the
///   smallest positive subnormal number.
/// - `next_down(f64::MIN)` returns `f64::NEG_INFINITY`.
///
/// Cost: `O(1)`, no `unsafe`.
///
/// # Examples
///
/// ```
/// use tusi::numeric::next_down;
///
/// assert_eq!(next_down(1.0), 1.0 - f64::EPSILON / 2.0);
/// assert_eq!(next_down(f64::MIN), f64::NEG_INFINITY);
/// ```
pub fn next_down(x: f64) -> f64 {
    if x.is_nan() || x == f64::NEG_INFINITY {
        return x;
    }
    if x == 0.0 {
        return -f64::from_bits(1);
    }
    let bits = x.to_bits();
    if x > 0.0 {
        f64::from_bits(bits - 1)
    } else {
        f64::from_bits(bits + 1)
    }
}

/// A closed real interval `[lo, hi]` with finite endpoints.
///
/// # Purpose
///
/// Encloses a real value or range. Arithmetic methods return an interval
/// that contains every exact result for all inputs in the operands.
///
/// # Invariants
///
/// - `lo` and `hi` are finite.
/// - `lo <= hi`.
///
/// # Rounding
///
/// Each computed lower bound moves one representable value toward negative
/// infinity, and each upper bound moves one step toward positive infinity
/// with [`next_down`] and [`next_up`]. This uses safe stable Rust with no
/// hardware rounding-mode control. Intervals can be a few ulps wider than
/// the tightest enclosure, but they never exclude a true result.
///
/// # Errors
///
/// - [`Interval::new`] returns [`MathError::Domain`] for NaN or `lo > hi`,
///   and [`MathError::Overflow`] for an infinite endpoint.
/// - Arithmetic returns [`MathError::Overflow`] when an intermediate or
///   widened bound is not finite.
/// - [`Interval::checked_div`] returns [`MathError::DivisionByZero`] when
///   the divisor contains zero.
///
/// # Complexity
///
/// Every operation is `O(1)` time and space.
///
/// # Examples
///
/// ```
/// use tusi::{Interval, MathError};
///
/// let a = Interval::new(1.0, 2.0).unwrap();
/// let b = Interval::new(3.0, 4.0).unwrap();
/// let sum = a.checked_add(b).unwrap();
/// assert!(sum.lo() <= 4.0 && sum.hi() >= 5.0);
/// assert!(sum.contains(4.5));
///
/// let zero = Interval::new(-1.0, 1.0).unwrap();
/// assert_eq!(a.checked_div(zero), Err(MathError::DivisionByZero));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    lo: f64,
    hi: f64,
}

impl Interval {
    /// Creates a closed interval `[lo, hi]`.
    ///
    /// # Parameters
    ///
    /// - `lo`: lower endpoint, finite.
    /// - `hi`: upper endpoint, finite, with `lo <= hi`.
    ///
    /// # Errors
    ///
    /// - [`MathError::Domain`] when an endpoint is NaN or `lo > hi`.
    /// - [`MathError::Overflow`] when an endpoint is infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Interval, MathError};
    ///
    /// assert!(Interval::new(1.0, 2.0).is_ok());
    /// assert!(matches!(Interval::new(2.0, 1.0), Err(MathError::Domain { .. })));
    /// assert_eq!(Interval::new(0.0, f64::INFINITY), Err(MathError::Overflow));
    /// ```
    pub fn new(lo: f64, hi: f64) -> Result<Self, MathError> {
        if lo.is_nan() || hi.is_nan() {
            return Err(MathError::Domain {
                operation: "Interval::new",
                detail: "NaN endpoint",
            });
        }
        if !lo.is_finite() || !hi.is_finite() {
            return Err(MathError::Overflow);
        }
        if lo > hi {
            return Err(MathError::Domain {
                operation: "Interval::new",
                detail: "lower bound is greater than upper bound",
            });
        }
        Ok(Self { lo, hi })
    }

    /// Creates the interval `[x, x]` for a finite value `x`.
    ///
    /// # Errors
    ///
    /// - [`MathError::Domain`] when `x` is NaN.
    /// - [`MathError::Overflow`] when `x` is infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Interval;
    ///
    /// let p = Interval::from_point(2.0).unwrap();
    /// assert_eq!((p.lo(), p.hi()), (2.0, 2.0));
    /// ```
    pub fn from_point(x: f64) -> Result<Self, MathError> {
        Self::new(x, x)
    }

    /// Returns the lower endpoint. Cost: `O(1)`.
    pub const fn lo(self) -> f64 {
        self.lo
    }

    /// Returns the upper endpoint. Cost: `O(1)`.
    pub const fn hi(self) -> f64 {
        self.hi
    }

    /// Returns the midpoint `(lo + hi) / 2`, computed without overflow.
    ///
    /// Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Interval;
    ///
    /// let i = Interval::new(-1.0, 3.0).unwrap();
    /// assert_eq!(i.midpoint(), 1.0);
    /// ```
    pub fn midpoint(self) -> f64 {
        self.lo / 2.0 + self.hi / 2.0
    }

    /// Returns the width `hi - lo`. The result can be infinite for a very
    /// wide interval, even though the endpoints are finite.
    ///
    /// Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Interval;
    ///
    /// let i = Interval::new(1.0, 4.0).unwrap();
    /// assert_eq!(i.width(), 3.0);
    /// ```
    pub fn width(self) -> f64 {
        self.hi - self.lo
    }

    /// Returns `true` when `x` is in `[lo, hi]`. NaN returns `false`.
    ///
    /// Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Interval;
    ///
    /// let i = Interval::new(1.0, 2.0).unwrap();
    /// assert!(i.contains(1.5));
    /// assert!(!i.contains(2.5));
    /// assert!(!i.contains(f64::NAN));
    /// ```
    pub fn contains(self, x: f64) -> bool {
        !x.is_nan() && x >= self.lo && x <= self.hi
    }

    /// Returns `true` when the two closed intervals overlap.
    ///
    /// Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Interval;
    ///
    /// let a = Interval::new(1.0, 3.0).unwrap();
    /// let b = Interval::new(3.0, 5.0).unwrap();
    /// assert!(a.intersects(b));
    /// ```
    pub fn intersects(self, rhs: Self) -> bool {
        self.lo <= rhs.hi && rhs.lo <= self.hi
    }

    /// Adds two intervals with outward rounding.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when an intermediate sum or widened
    /// endpoint is not finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Interval;
    ///
    /// let a = Interval::new(1.0, 2.0).unwrap();
    /// let b = Interval::new(10.0, 20.0).unwrap();
    /// let c = a.checked_add(b).unwrap();
    /// assert!(c.lo() <= 11.0 && c.hi() >= 22.0);
    /// ```
    pub fn checked_add(self, rhs: Self) -> Result<Self, MathError> {
        Self::widen(self.lo + rhs.lo, self.hi + rhs.hi)
    }

    /// Subtracts `rhs` from `self` with outward rounding.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when an intermediate difference or
    /// widened endpoint is not finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Interval;
    ///
    /// let a = Interval::new(1.0, 2.0).unwrap();
    /// let b = Interval::new(0.5, 0.5).unwrap();
    /// let c = a.checked_sub(b).unwrap();
    /// assert!(c.lo() <= 0.5 && c.hi() >= 1.5);
    /// ```
    pub fn checked_sub(self, rhs: Self) -> Result<Self, MathError> {
        Self::widen(self.lo - rhs.hi, self.hi - rhs.lo)
    }

    /// Multiplies two intervals with outward rounding.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when a product or widened endpoint
    /// is not finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Interval;
    ///
    /// let a = Interval::new(-1.0, 2.0).unwrap();
    /// let b = Interval::new(3.0, 4.0).unwrap();
    /// let c = a.checked_mul(b).unwrap();
    /// assert!(c.lo() <= -4.0 && c.hi() >= 8.0);
    /// ```
    pub fn checked_mul(self, rhs: Self) -> Result<Self, MathError> {
        let products = [
            self.lo * rhs.lo,
            self.lo * rhs.hi,
            self.hi * rhs.lo,
            self.hi * rhs.hi,
        ];
        let mut lo = products[0];
        let mut hi = products[0];
        for &p in &products[1..] {
            if !p.is_finite() {
                return Err(MathError::Overflow);
            }
            if p < lo {
                lo = p;
            }
            if p > hi {
                hi = p;
            }
        }
        Self::widen(lo, hi)
    }

    /// Divides `self` by `rhs` with outward rounding.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `rhs` contains zero.
    /// - [`MathError::Overflow`] when a quotient or widened endpoint is not
    ///   finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Interval, MathError};
    ///
    /// let a = Interval::new(1.0, 2.0).unwrap();
    /// let b = Interval::new(2.0, 4.0).unwrap();
    /// let c = a.checked_div(b).unwrap();
    /// assert!(c.lo() <= 0.25 && c.hi() >= 1.0);
    ///
    /// let containing_zero = Interval::new(-1.0, 1.0).unwrap();
    /// assert_eq!(a.checked_div(containing_zero), Err(MathError::DivisionByZero));
    /// ```
    pub fn checked_div(self, rhs: Self) -> Result<Self, MathError> {
        if rhs.lo <= 0.0 && rhs.hi >= 0.0 {
            return Err(MathError::DivisionByZero);
        }
        let quotients = [
            self.lo / rhs.lo,
            self.lo / rhs.hi,
            self.hi / rhs.lo,
            self.hi / rhs.hi,
        ];
        let mut lo = quotients[0];
        let mut hi = quotients[0];
        for &q in &quotients[1..] {
            if !q.is_finite() {
                return Err(MathError::Overflow);
            }
            if q < lo {
                lo = q;
            }
            if q > hi {
                hi = q;
            }
        }
        Self::widen(lo, hi)
    }

    /// Builds a widened interval from rounded bounds.
    fn widen(lo: f64, hi: f64) -> Result<Self, MathError> {
        if !lo.is_finite() || !hi.is_finite() {
            return Err(MathError::Overflow);
        }
        let lo = next_down(lo);
        let hi = next_up(hi);
        if !lo.is_finite() || !hi.is_finite() {
            return Err(MathError::Overflow);
        }
        Ok(Self { lo, hi })
    }
}

impl fmt::Display for Interval {
    /// Formats the interval as `[lo, hi]`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}, {}]", self.lo, self.hi)
    }
}
