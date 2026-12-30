//! Exact rational numbers over arbitrary-precision integers.

use core::cmp::Ordering;
use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::{
    AdditiveGroup, AdditiveMonoid, AdditiveSemigroup, BigInt, ExactScalar, Field, MathError,
    MultiplicativeMonoid, MultiplicativeSemigroup, One, Rational, Ring, Zero,
};

/// An exact rational number `num / den` over [`BigInt`].
///
/// # Invariants
///
/// Every value has a canonical form:
///
/// - `den > 0`;
/// - `gcd(|num|, den) == 1` when `num != 0`;
/// - `num == 0` implies `den == 1`.
///
/// The value set is unlimited: arithmetic does not overflow.
///
/// # Errors and panics
///
/// [`BigRational::new`] returns [`MathError::DivisionByZero`] for a zero
/// denominator. [`BigRational::checked_div`] and [`BigRational::reciprocal`]
/// return [`MathError::DivisionByZero`] for a zero divisor. The `/` operator
/// panics on a zero divisor. Addition, subtraction, multiplication, and
/// negation cannot fail.
///
/// # Conversion
///
/// `From<Rational>` always succeeds. `TryFrom<BigRational> for Rational`
/// returns [`MathError::Overflow`] when the numerator or denominator does
/// not fit in `i128`.
///
/// # Complexity
///
/// Operations use cross-cancellation with [`BigInt::gcd`] so intermediates
/// stay small. `BigRational` is `Clone` (not `Copy`) because large values
/// own heap storage.
///
/// # Examples
///
/// ```
/// use tusi::{BigInt, BigRational, Field, MathError};
///
/// let a = BigRational::new(BigInt::from_i128(1), BigInt::from_i128(3)).unwrap();
/// let b = BigRational::new(BigInt::from_i128(1), BigInt::from_i128(6)).unwrap();
/// assert_eq!(a + b, BigRational::new(BigInt::from_i128(1), BigInt::from_i128(2)).unwrap());
/// assert_eq!(
///     BigRational::ZERO.try_inv(),
///     Err(MathError::DivisionByZero)
/// );
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BigRational {
    num: BigInt,
    den: BigInt,
}

impl BigRational {
    /// The rational number `0`.
    pub const ZERO: Self = Self {
        num: BigInt::ZERO,
        den: BigInt::ONE,
    };

    /// The rational number `1`.
    pub const ONE: Self = Self {
        num: BigInt::ONE,
        den: BigInt::ONE,
    };

    /// Creates a canonical rational `num / den`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `den` is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{BigInt, BigRational};
    ///
    /// let r = BigRational::new(BigInt::from_i128(6), BigInt::from_i128(-4)).unwrap();
    /// assert_eq!(r.numerator(), &BigInt::from_i128(-3));
    /// assert_eq!(r.denominator(), &BigInt::from_i128(2));
    /// assert_eq!(BigRational::new(BigInt::ZERO, BigInt::from_i128(7)).unwrap(), BigRational::ZERO);
    /// ```
    pub fn new(num: BigInt, den: BigInt) -> Result<Self, MathError> {
        if den.is_zero() {
            return Err(MathError::DivisionByZero);
        }
        if num.is_zero() {
            return Ok(Self::ZERO);
        }
        let (num, den) = if den.is_negative() {
            (-num, -den)
        } else {
            (num, den)
        };
        let g = num.gcd(&den);
        let num = num.checked_div(&g).expect("nonzero gcd");
        let den = den.checked_div(&g).expect("nonzero gcd");
        Ok(Self { num, den })
    }

    /// Creates a rational from an `i128` integer.
    ///
    /// Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{BigInt, BigRational};
    ///
    /// assert_eq!(BigRational::from_integer(-3).numerator(), &BigInt::from_i128(-3));
    /// ```
    pub fn from_integer(n: i128) -> Self {
        Self {
            num: BigInt::from_i128(n),
            den: BigInt::ONE,
        }
    }

    /// Creates a rational from a [`BigInt`] integer.
    ///
    /// Cost: `O(1)` (moves the integer).
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{BigInt, BigRational};
    ///
    /// let n: BigInt = "123456789012345678901234567890".parse().unwrap();
    /// let r = BigRational::from_big_integer(n.clone());
    /// assert_eq!(r.numerator(), &n);
    /// assert_eq!(r.denominator(), &BigInt::ONE);
    /// ```
    pub fn from_big_integer(n: BigInt) -> Self {
        Self {
            num: n,
            den: BigInt::ONE,
        }
    }

    /// Returns the canonical numerator.
    ///
    /// Cost: `O(1)`.
    pub fn numerator(&self) -> &BigInt {
        &self.num
    }

    /// Returns the canonical denominator, which is always positive.
    ///
    /// Cost: `O(1)`.
    pub fn denominator(&self) -> &BigInt {
        &self.den
    }

    /// Returns `true` when the denominator is `1`.
    ///
    /// Cost: `O(1)`.
    pub fn is_integer(&self) -> bool {
        self.den == BigInt::ONE
    }

    /// Returns the reciprocal `den / num`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `self` is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{BigInt, BigRational, MathError};
    ///
    /// let r = BigRational::new(BigInt::from_i128(2), BigInt::from_i128(3)).unwrap();
    /// assert_eq!(
    ///     r.reciprocal(),
    ///     Ok(BigRational::new(BigInt::from_i128(3), BigInt::from_i128(2)).unwrap())
    /// );
    /// assert_eq!(BigRational::ZERO.reciprocal(), Err(MathError::DivisionByZero));
    /// ```
    pub fn reciprocal(&self) -> Result<Self, MathError> {
        if self.num.is_zero() {
            return Err(MathError::DivisionByZero);
        }
        Self::new(self.den.clone(), self.num.clone())
    }

    /// Divides `self` by `rhs`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `rhs` is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{BigInt, BigRational, MathError};
    ///
    /// let a = BigRational::new(BigInt::from_i128(1), BigInt::from_i128(2)).unwrap();
    /// let b = BigRational::new(BigInt::from_i128(3), BigInt::from_i128(4)).unwrap();
    /// assert_eq!(
    ///     a.checked_div(&b),
    ///     Ok(BigRational::new(BigInt::from_i128(2), BigInt::from_i128(3)).unwrap())
    /// );
    /// assert_eq!(a.checked_div(&BigRational::ZERO), Err(MathError::DivisionByZero));
    /// ```
    pub fn checked_div(&self, rhs: &Self) -> Result<Self, MathError> {
        self.div_ref(rhs)
    }

    fn add_ref(&self, rhs: &Self) -> Self {
        let g = self.den.gcd(&rhs.den);
        let left_mul = rhs.den.checked_div(&g).expect("nonzero gcd");
        let right_mul = self.den.checked_div(&g).expect("nonzero gcd");
        let num = self.num.clone() * left_mul.clone() + rhs.num.clone() * right_mul;
        let den = self.den.clone() * left_mul;
        Self::new(num, den).expect("nonzero denominator")
    }

    fn sub_ref(&self, rhs: &Self) -> Self {
        let g = self.den.gcd(&rhs.den);
        let left_mul = rhs.den.checked_div(&g).expect("nonzero gcd");
        let right_mul = self.den.checked_div(&g).expect("nonzero gcd");
        let num = self.num.clone() * left_mul.clone() - rhs.num.clone() * right_mul;
        let den = self.den.clone() * left_mul;
        Self::new(num, den).expect("nonzero denominator")
    }

    fn mul_ref(&self, rhs: &Self) -> Self {
        if self.num.is_zero() || rhs.num.is_zero() {
            return Self::ZERO;
        }
        let g1 = self.num.gcd(&rhs.den);
        let g2 = rhs.num.gcd(&self.den);
        let n1 = self.num.checked_div(&g1).expect("nonzero gcd");
        let d2 = rhs.den.checked_div(&g1).expect("nonzero gcd");
        let n2 = rhs.num.checked_div(&g2).expect("nonzero gcd");
        let d1 = self.den.checked_div(&g2).expect("nonzero gcd");
        Self::new(n1 * n2, d1 * d2).expect("nonzero denominator")
    }

    fn div_ref(&self, rhs: &Self) -> Result<Self, MathError> {
        if rhs.num.is_zero() {
            return Err(MathError::DivisionByZero);
        }
        if self.num.is_zero() {
            return Ok(Self::ZERO);
        }
        let g1 = self.num.gcd(&rhs.num);
        let g2 = self.den.gcd(&rhs.den);
        let n1 = self.num.checked_div(&g1).expect("nonzero gcd");
        let n2 = rhs.num.checked_div(&g1).expect("nonzero gcd");
        let d1 = self.den.checked_div(&g2).expect("nonzero gcd");
        let d2 = rhs.den.checked_div(&g2).expect("nonzero gcd");
        Self::new(n1 * d2, d1 * n2).map_err(|_| MathError::DivisionByZero)
    }
}

impl PartialOrd for BigRational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BigRational {
    /// Compares two rationals by cross multiplication.
    ///
    /// Cost: `O(n + m)` big-integer operations for the two products.
    fn cmp(&self, other: &Self) -> Ordering {
        let left = self.num.clone() * other.den.clone();
        let right = other.num.clone() * self.den.clone();
        left.cmp(&right)
    }
}

impl Add for BigRational {
    type Output = Self;

    /// Adds two rationals. This cannot fail.
    fn add(self, rhs: Self) -> Self {
        self.add_ref(&rhs)
    }
}

impl Sub for BigRational {
    type Output = Self;

    /// Subtracts two rationals. This cannot fail.
    fn sub(self, rhs: Self) -> Self {
        self.sub_ref(&rhs)
    }
}

impl Mul for BigRational {
    type Output = Self;

    /// Multiplies two rationals. This cannot fail.
    fn mul(self, rhs: Self) -> Self {
        self.mul_ref(&rhs)
    }
}

impl Div for BigRational {
    type Output = Self;

    /// Divides two rationals.
    ///
    /// # Panics
    ///
    /// Panics when the divisor is zero. Use [`BigRational::checked_div`] to
    /// handle that case.
    fn div(self, rhs: Self) -> Self {
        match self.div_ref(&rhs) {
            Ok(value) => value,
            Err(err) => panic!("big rational division failed: {err}"),
        }
    }
}

impl Neg for BigRational {
    type Output = Self;

    /// Negates the rational. This cannot fail.
    fn neg(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }
}

impl From<Rational> for BigRational {
    fn from(value: Rational) -> Self {
        Self::new(
            BigInt::from_i128(value.numerator()),
            BigInt::from_i128(value.denominator()),
        )
        .expect("rational denominator is nonzero")
    }
}

impl From<BigInt> for BigRational {
    fn from(value: BigInt) -> Self {
        Self::from_big_integer(value)
    }
}

impl From<i128> for BigRational {
    fn from(value: i128) -> Self {
        Self::from_integer(value)
    }
}

impl TryFrom<&BigRational> for Rational {
    type Error = MathError;

    /// Converts a big rational to a fixed-width [`Rational`].
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when the numerator or denominator
    /// does not fit in `i128`.
    fn try_from(value: &BigRational) -> Result<Self, Self::Error> {
        let num = i128::try_from(&value.num)?;
        let den = i128::try_from(&value.den)?;
        Rational::new(num, den)
    }
}

impl TryFrom<BigRational> for Rational {
    type Error = MathError;

    /// Converts a big rational to a fixed-width [`Rational`].
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when the numerator or denominator
    /// does not fit in `i128`.
    fn try_from(value: BigRational) -> Result<Self, Self::Error> {
        Self::try_from(&value)
    }
}

impl Zero for BigRational {
    fn zero() -> Self {
        Self::ZERO
    }

    fn is_zero(&self) -> bool {
        self.num.is_zero()
    }
}

impl One for BigRational {
    fn one() -> Self {
        Self::ONE
    }
}

impl AdditiveSemigroup for BigRational {}
impl AdditiveMonoid for BigRational {}
impl AdditiveGroup for BigRational {}
impl MultiplicativeSemigroup for BigRational {}
impl MultiplicativeMonoid for BigRational {}
impl Ring for BigRational {}
impl ExactScalar for BigRational {}

impl Field for BigRational {
    /// Divides with [`BigRational::checked_div`].
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `rhs` is zero.
    fn try_div(&self, rhs: &Self) -> Result<Self, MathError> {
        self.div_ref(rhs)
    }

    /// Returns the reciprocal with [`BigRational::reciprocal`].
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `self` is zero.
    fn try_inv(&self) -> Result<Self, MathError> {
        self.reciprocal()
    }
}

impl fmt::Display for BigRational {
    /// Formats the value as `num` when the denominator is `1`, and as
    /// `num/den` otherwise.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_integer() {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}
