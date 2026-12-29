//! Exact rational numbers on 128-bit signed integers.

use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::{
    AdditiveGroup, AdditiveMonoid, AdditiveSemigroup, ExactScalar, Field, MathError,
    MultiplicativeMonoid, MultiplicativeSemigroup, One, Ring, Zero,
};

/// An exact rational number `num / den`.
///
/// # Invariants
///
/// Every value has a canonical form:
///
/// - `den > 0`;
/// - `gcd(|num|, den) == 1` when `num != 0`;
/// - `num == 0` implies `den == 1`.
///
/// # Arithmetic
///
/// The checked methods ([`Rational::checked_add`], [`Rational::checked_sub`],
/// [`Rational::checked_mul`], [`Rational::checked_div`],
/// [`Rational::checked_neg`], and [`Rational::reciprocal`]) return
/// [`MathError::Overflow`] when a result does not fit in `i128`, and
/// [`MathError::DivisionByZero`] for a zero divisor.
///
/// The operators `+`, `-`, `*`, `/`, and unary `-` panic on the same
/// conditions because Rust operators cannot return a `Result`. Use the
/// checked methods if your inputs can overflow.
///
/// # Complexity
///
/// Normalization uses the Euclidean GCD in `O(log min(|num|, den))` steps.
/// Addition, subtraction, multiplication, and division use at most three
/// GCDs and a constant number of checked multiplications.
///
/// # Examples
///
/// ```
/// use tusi::Rational;
///
/// let half = Rational::new(1, 2).unwrap();
/// let third = Rational::new(2, 6).unwrap();
/// assert_eq!(half + third, Rational::new(5, 6).unwrap());
/// assert_eq!(half * third, Rational::new(1, 6).unwrap());
/// assert_eq!(Rational::new(1, 0), Err(tusi::MathError::DivisionByZero));
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Rational {
    num: i128,
    den: i128,
}

/// Greatest common divisor of two unsigned values.
fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl Rational {
    /// The rational number `0`.
    pub const ZERO: Self = Self { num: 0, den: 1 };

    /// The rational number `1`.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// Creates a rational number from a numerator and a denominator.
    ///
    /// # Parameters
    ///
    /// - `num`: the numerator.
    /// - `den`: the denominator.
    ///
    /// # Returns
    ///
    /// The canonical rational `num / den`. A negative denominator moves its
    /// sign to the numerator.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `den == 0`.
    /// - [`MathError::Overflow`] when the denominator is negative and its
    ///   negation does not fit in `i128` (that is, for `i128::MIN`).
    ///
    /// # Complexity
    ///
    /// `O(log min(|num|, den))` integer operations for the GCD.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Rational;
    ///
    /// let r = Rational::new(6, -4).unwrap();
    /// assert_eq!(r.numerator(), -3);
    /// assert_eq!(r.denominator(), 2);
    /// assert_eq!(Rational::new(0, 5).unwrap(), Rational::ZERO);
    /// ```
    pub fn new(num: i128, den: i128) -> Result<Self, MathError> {
        if den == 0 {
            return Err(MathError::DivisionByZero);
        }
        if num == 0 {
            return Ok(Self::ZERO);
        }
        let (n, d) = if den < 0 {
            (
                num.checked_neg().ok_or(MathError::Overflow)?,
                den.checked_neg().ok_or(MathError::Overflow)?,
            )
        } else {
            (num, den)
        };
        let g = gcd(n.unsigned_abs(), d as u128) as i128;
        Ok(Self {
            num: n / g,
            den: d / g,
        })
    }

    /// Creates a rational number from an integer.
    ///
    /// # Parameters
    ///
    /// * `n`: the integer value.
    ///
    /// # Returns
    ///
    /// The rational `n / 1`. This function cannot fail and has `O(1)` cost.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Rational;
    ///
    /// assert_eq!(Rational::from_integer(3), Rational::new(3, 1).unwrap());
    /// assert!(Rational::from_integer(3).is_integer());
    /// ```
    pub const fn from_integer(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    /// Returns the numerator of the canonical form.
    ///
    /// The denominator is always positive. The sign of the value is the sign
    /// of the numerator. Cost: `O(1)`.
    pub const fn numerator(&self) -> i128 {
        self.num
    }

    /// Returns the denominator of the canonical form.
    ///
    /// The denominator is always positive. Cost: `O(1)`.
    pub const fn denominator(&self) -> i128 {
        self.den
    }

    /// Returns `true` if the denominator of the canonical form is `1`.
    ///
    /// Cost: `O(1)`.
    pub const fn is_integer(&self) -> bool {
        self.den == 1
    }

    /// Adds two rational numbers with overflow detection.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when an intermediate or final value
    /// does not fit in `i128`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{MathError, Rational};
    ///
    /// let a = Rational::new(1, 3).unwrap();
    /// let b = Rational::new(1, 6).unwrap();
    /// assert_eq!(a.checked_add(&b), Ok(Rational::new(1, 2).unwrap()));
    ///
    /// let max = Rational::from_integer(i128::MAX);
    /// assert_eq!(max.checked_add(&Rational::ONE), Err(MathError::Overflow));
    /// ```
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, MathError> {
        let g = gcd(self.den as u128, rhs.den as u128) as i128;
        let left_mul = rhs.den / g;
        let right_mul = self.den / g;
        let a = self.num.checked_mul(left_mul).ok_or(MathError::Overflow)?;
        let b = rhs.num.checked_mul(right_mul).ok_or(MathError::Overflow)?;
        let num = a.checked_add(b).ok_or(MathError::Overflow)?;
        let den = self.den.checked_mul(left_mul).ok_or(MathError::Overflow)?;
        Self::new(num, den)
    }

    /// Subtracts `rhs` from `self` with overflow detection.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when an intermediate or final value
    /// does not fit in `i128`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Rational;
    ///
    /// let a = Rational::new(1, 2).unwrap();
    /// let b = Rational::new(1, 3).unwrap();
    /// assert_eq!(a.checked_sub(&b), Ok(Rational::new(1, 6).unwrap()));
    /// ```
    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, MathError> {
        let g = gcd(self.den as u128, rhs.den as u128) as i128;
        let left_mul = rhs.den / g;
        let right_mul = self.den / g;
        let a = self.num.checked_mul(left_mul).ok_or(MathError::Overflow)?;
        let b = rhs.num.checked_mul(right_mul).ok_or(MathError::Overflow)?;
        let num = a.checked_sub(b).ok_or(MathError::Overflow)?;
        let den = self.den.checked_mul(left_mul).ok_or(MathError::Overflow)?;
        Self::new(num, den)
    }

    /// Multiplies two rational numbers with overflow detection.
    ///
    /// Common factors are cancelled before the multiplication, so the
    /// intermediate values stay as small as possible.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when an intermediate or final value
    /// does not fit in `i128`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{MathError, Rational};
    ///
    /// let a = Rational::new(2, 3).unwrap();
    /// let b = Rational::new(9, 4).unwrap();
    /// assert_eq!(a.checked_mul(&b), Ok(Rational::new(3, 2).unwrap()));
    ///
    /// let big = Rational::from_integer(i128::MAX);
    /// assert_eq!(big.checked_mul(&Rational::from_integer(2)), Err(MathError::Overflow));
    /// ```
    pub fn checked_mul(&self, rhs: &Self) -> Result<Self, MathError> {
        let g1 = gcd(self.num.unsigned_abs(), rhs.den as u128) as i128;
        let g2 = gcd(rhs.num.unsigned_abs(), self.den as u128) as i128;
        let n1 = self.num / g1;
        let d2 = rhs.den / g1;
        let n2 = rhs.num / g2;
        let d1 = self.den / g2;
        let num = n1.checked_mul(n2).ok_or(MathError::Overflow)?;
        let den = d1.checked_mul(d2).ok_or(MathError::Overflow)?;
        // Cross-cancellation leaves every numerator coprime to every
        // denominator, so gcd(num, den) == 1 and the result is canonical.
        // For a zero operand, the canonical zero of the input (0/1) makes
        // the denominator 1. No second GCD is needed here.
        Ok(Self { num, den })
    }

    /// Returns the reciprocal `den / num`.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `self` is zero.
    /// - [`MathError::Overflow`] when the result does not fit in `i128`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{MathError, Rational};
    ///
    /// let a = Rational::new(2, 3).unwrap();
    /// assert_eq!(a.reciprocal(), Ok(Rational::new(3, 2).unwrap()));
    /// assert_eq!(Rational::ZERO.reciprocal(), Err(MathError::DivisionByZero));
    /// ```
    pub fn reciprocal(&self) -> Result<Self, MathError> {
        if self.num == 0 {
            return Err(MathError::DivisionByZero);
        }
        if self.num < 0 {
            let num = self.den.checked_neg().ok_or(MathError::Overflow)?;
            return Ok(Self {
                num,
                den: -self.num,
            });
        }
        Ok(Self {
            num: self.den,
            den: self.num,
        })
    }

    /// Divides `self` by `rhs` with overflow and zero detection.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `rhs` is zero.
    /// - [`MathError::Overflow`] when the result does not fit in `i128`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{MathError, Rational};
    ///
    /// let a = Rational::new(1, 2).unwrap();
    /// let b = Rational::new(3, 4).unwrap();
    /// assert_eq!(a.checked_div(&b), Ok(Rational::new(2, 3).unwrap()));
    /// assert_eq!(a.checked_div(&Rational::ZERO), Err(MathError::DivisionByZero));
    /// ```
    pub fn checked_div(&self, rhs: &Self) -> Result<Self, MathError> {
        if rhs.num == 0 {
            return Err(MathError::DivisionByZero);
        }
        if self.num == 0 {
            return Ok(Self::ZERO);
        }
        // (a/b) / (c/d) = (a*d) / (b*c). Cancel gcd(|a|, |c|) and
        // gcd(b, d) first, as in checked_mul, so the result is already
        // canonical and no reciprocal value is built. Magnitudes use u128
        // so that |i128::MIN| is handled without overflow.
        let g1 = gcd(self.num.unsigned_abs(), rhs.num.unsigned_abs());
        let g2 = gcd(self.den as u128, rhs.den as u128);
        let n1 = self.num.unsigned_abs() / g1;
        let n2 = rhs.num.unsigned_abs() / g1;
        let d1 = (self.den as u128) / g2;
        let d2 = (rhs.den as u128) / g2;
        let num_mag = n1.checked_mul(d2).ok_or(MathError::Overflow)?;
        let den_mag = d1.checked_mul(n2).ok_or(MathError::Overflow)?;
        let den = i128::try_from(den_mag).map_err(|_| MathError::Overflow)?;
        let negative = (self.num < 0) ^ (rhs.num < 0);
        let num = if negative {
            if num_mag == (i128::MAX as u128) + 1 {
                i128::MIN
            } else if num_mag <= i128::MAX as u128 {
                -(num_mag as i128)
            } else {
                return Err(MathError::Overflow);
            }
        } else if num_mag <= i128::MAX as u128 {
            num_mag as i128
        } else {
            return Err(MathError::Overflow);
        };
        Ok(Self { num, den })
    }

    /// Negates `self` with overflow detection.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when `self` equals `i128::MIN`
    /// (with denominator `1`), because its negation does not fit in `i128`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{MathError, Rational};
    ///
    /// let a = Rational::new(1, 2).unwrap();
    /// assert_eq!(a.checked_neg(), Ok(Rational::new(-1, 2).unwrap()));
    /// assert_eq!(Rational::from_integer(i128::MIN).checked_neg(), Err(MathError::Overflow));
    /// ```
    pub fn checked_neg(&self) -> Result<Self, MathError> {
        Ok(Self {
            num: self.num.checked_neg().ok_or(MathError::Overflow)?,
            den: self.den,
        })
    }
}

impl PartialEq for Rational {
    fn eq(&self, other: &Self) -> bool {
        self.num == other.num && self.den == other.den
    }
}

impl Eq for Rational {}

impl core::hash::Hash for Rational {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.num.hash(state);
        self.den.hash(state);
    }
}

impl fmt::Display for Rational {
    /// Formats the value as `num` when the denominator is `1`, and as
    /// `num/den` otherwise.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

fn expect_ok(result: Result<Rational, MathError>) -> Rational {
    match result {
        Ok(value) => value,
        Err(err) => panic!("rational arithmetic failed: {err}"),
    }
}

impl Add for Rational {
    type Output = Self;

    /// Adds two rational numbers. Panics on overflow; use
    /// [`Rational::checked_add`] to handle overflow.
    fn add(self, rhs: Self) -> Self {
        expect_ok(self.checked_add(&rhs))
    }
}

impl Sub for Rational {
    type Output = Self;

    /// Subtracts two rational numbers. Panics on overflow; use
    /// [`Rational::checked_sub`] to handle overflow.
    fn sub(self, rhs: Self) -> Self {
        expect_ok(self.checked_sub(&rhs))
    }
}

impl Mul for Rational {
    type Output = Self;

    /// Multiplies two rational numbers. Panics on overflow; use
    /// [`Rational::checked_mul`] to handle overflow.
    fn mul(self, rhs: Self) -> Self {
        expect_ok(self.checked_mul(&rhs))
    }
}

impl Div for Rational {
    type Output = Self;

    /// Divides two rational numbers. Panics on division by zero or overflow;
    /// use [`Rational::checked_div`] to handle those cases.
    fn div(self, rhs: Self) -> Self {
        expect_ok(self.checked_div(&rhs))
    }
}

impl Neg for Rational {
    type Output = Self;

    /// Negates a rational number. Panics on overflow; use
    /// [`Rational::checked_neg`] to handle overflow.
    fn neg(self) -> Self {
        expect_ok(self.checked_neg())
    }
}

impl Zero for Rational {
    fn zero() -> Self {
        Self::ZERO
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }
}

impl One for Rational {
    fn one() -> Self {
        Self::ONE
    }
}

impl AdditiveSemigroup for Rational {}
impl AdditiveMonoid for Rational {}
impl AdditiveGroup for Rational {}
impl MultiplicativeSemigroup for Rational {}
impl MultiplicativeMonoid for Rational {}
impl Ring for Rational {}
impl ExactScalar for Rational {}

impl Field for Rational {
    /// Divides with the checked implementation.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `rhs` is zero.
    /// - [`MathError::Overflow`] when the result does not fit in `i128`.
    fn try_div(&self, rhs: &Self) -> Result<Self, MathError> {
        self.checked_div(rhs)
    }

    /// Returns the reciprocal with the checked implementation.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `self` is zero.
    /// - [`MathError::Overflow`] when the result does not fit in `i128`.
    fn try_inv(&self) -> Result<Self, MathError> {
        self.reciprocal()
    }
}
