//! Complex numbers over a scalar type.

use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::{
    AdditiveGroup, AdditiveMonoid, AdditiveSemigroup, Field, MathError, MultiplicativeMonoid,
    MultiplicativeSemigroup, One, Rational, Ring, Zero,
};

/// A complex number `re + im * i` over a scalar type `T`.
///
/// # Purpose
///
/// Represents a formal complex number with real part `re` and imaginary
/// part `im`. The type is exact when `T` is exact.
///
/// # Laws
///
/// - `(a + bi) + (c + di) = (a + c) + (b + d)i`
/// - `(a + bi)(c + di) = (ac - bd) + (ad + bc)i`
/// - `conj(a + bi) = a - bi`
/// - `norm_squared(a + bi) = a^2 + b^2`
///
/// # Field support
///
/// `Complex<T>` implements [`Ring`] for every `T: Field + Copy`. It
/// implements [`Field`] only for `T = Rational`, because `Q(i)` is a field.
/// For a general field `T`, `Complex<T>` need not be a field: over `F_5`,
/// `(2 + i)(2 - i) = 0` gives nonzero zero divisors. A generic `Field`
/// implementation would therefore be invalid.
///
/// # Errors
///
/// The checked methods [`Complex::try_div`] and [`Complex::try_inv`] (for
/// `Complex<Rational>`) return [`MathError::DivisionByZero`] for a zero
/// divisor and [`MathError::Overflow`] when a result does not fit in
/// `i128`. The `Div` operator panics on the same conditions.
///
/// # Examples
///
/// ```
/// use tusi::{Complex, Rational};
///
/// let r = Rational::new(1, 2).unwrap();
/// let z = Complex::new(r, r);
/// assert_eq!(z.conj(), Complex::new(r, -r));
/// assert_eq!(z.norm_squared(), Rational::new(1, 2).unwrap());
/// assert_eq!(z + Complex::new(Rational::ONE, Rational::ZERO), Complex::new(r + Rational::ONE, r));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Complex<T> {
    re: T,
    im: T,
}

impl<T> Complex<T> {
    /// Creates a complex number from its real part and imaginary part.
    ///
    /// # Parameters
    ///
    /// - `re`: the real part.
    /// - `im`: the imaginary part.
    ///
    /// # Returns
    ///
    /// The value `re + im * i`. Cost: `O(1)`, no allocation.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Complex;
    ///
    /// let z = Complex::new(1_i32, 2_i32);
    /// assert_eq!(*z.re(), 1);
    /// assert_eq!(*z.im(), 2);
    /// ```
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// Returns a reference to the real part.
    ///
    /// Cost: `O(1)`.
    pub const fn re(&self) -> &T {
        &self.re
    }

    /// Returns a reference to the imaginary part.
    ///
    /// Cost: `O(1)`.
    pub const fn im(&self) -> &T {
        &self.im
    }
}

impl<T: Copy + Neg<Output = T>> Complex<T> {
    /// Returns the complex conjugate `re - im * i`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Complex;
    ///
    /// let z = Complex::new(3_i64, -4_i64);
    /// assert_eq!(z.conj(), Complex::new(3, 4));
    /// ```
    pub fn conj(&self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }
}

impl Complex<Rational> {
    /// The complex number `0 + 0i`.
    pub const ZERO: Self = Self {
        re: Rational::ZERO,
        im: Rational::ZERO,
    };

    /// The complex number `1 + 0i`.
    pub const ONE: Self = Self {
        re: Rational::ONE,
        im: Rational::ZERO,
    };

    /// Divides `self` by `rhs` with overflow and zero detection.
    ///
    /// # Mathematical definition
    ///
    /// `(a + bi) / (c + di) = ((ac + bd) + (bc - ad)i) / (c^2 + d^2)`.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `rhs` is `0 + 0i`.
    /// - [`MathError::Overflow`] when an intermediate or final value does
    ///   not fit in `i128`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Complex, MathError, Rational};
    ///
    /// let a = Complex::new(Rational::new(1, 1).unwrap(), Rational::new(1, 1).unwrap());
    /// let b = Complex::new(Rational::new(1, 1).unwrap(), Rational::new(-1, 1).unwrap());
    /// assert_eq!(a.try_div(&b), Ok(Complex::new(Rational::ZERO, Rational::ONE)));
    /// assert_eq!(a.try_div(&Complex::ZERO), Err(MathError::DivisionByZero));
    /// ```
    pub fn try_div(&self, rhs: &Self) -> Result<Self, MathError> {
        let c = rhs.re;
        let d = rhs.im;
        let den = c.checked_mul(&c)?.checked_add(&d.checked_mul(&d)?)?;
        if Zero::is_zero(&den) {
            return Err(MathError::DivisionByZero);
        }
        let inv = den.reciprocal()?;
        let a = self.re;
        let b = self.im;
        let real = a.checked_mul(&c)?.checked_add(&b.checked_mul(&d)?)?;
        let imag = b.checked_mul(&c)?.checked_sub(&a.checked_mul(&d)?)?;
        Ok(Self {
            re: real.checked_mul(&inv)?,
            im: imag.checked_mul(&inv)?,
        })
    }

    /// Returns the multiplicative inverse `1 / self`.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `self` is zero.
    /// - [`MathError::Overflow`] when an intermediate or final value does
    ///   not fit in `i128`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Complex, MathError, Rational};
    ///
    /// let z = Complex::new(Rational::ONE, Rational::ONE);
    /// let inv = z.try_inv().unwrap();
    /// assert_eq!(z * inv, Complex::ONE);
    /// assert_eq!(Complex::ZERO.try_inv(), Err(MathError::DivisionByZero));
    /// ```
    pub fn try_inv(&self) -> Result<Self, MathError> {
        Self::ONE.try_div(self)
    }
}

impl<T: Ring + Copy> Complex<T> {
    /// Returns the norm squared `re^2 + im^2`.
    ///
    /// # Behavior
    ///
    /// Uses the scalar ring operations. For `Rational` inputs, an overflow
    /// panics; use [`Complex::try_div`] for checked division.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Complex, Rational};
    ///
    /// let z = Complex::new(Rational::new(3, 1).unwrap(), Rational::new(4, 1).unwrap());
    /// assert_eq!(z.norm_squared(), Rational::from_integer(25));
    /// ```
    pub fn norm_squared(&self) -> T {
        self.re * self.re + self.im * self.im
    }
}

impl<T: Add<Output = T>> Add for Complex<T> {
    type Output = Self;

    /// Adds two complex numbers componentwise.
    fn add(self, rhs: Self) -> Self {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }
}

impl<T: Sub<Output = T>> Sub for Complex<T> {
    type Output = Self;

    /// Subtracts two complex numbers componentwise.
    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }
}

impl<T: Neg<Output = T>> Neg for Complex<T> {
    type Output = Self;

    /// Negates both parts.
    fn neg(self) -> Self {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }
}

impl<T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T>> Mul for Complex<T> {
    type Output = Self;

    /// Multiplies two complex numbers using
    /// `(a + bi)(c + di) = (ac - bd) + (ad + bc)i`.
    fn mul(self, rhs: Self) -> Self {
        let a = self.re;
        let b = self.im;
        let c = rhs.re;
        let d = rhs.im;
        Self {
            re: a * c - b * d,
            im: a * d + b * c,
        }
    }
}

impl<T: Zero + Copy> Zero for Complex<T> {
    fn zero() -> Self {
        Self {
            re: T::zero(),
            im: T::zero(),
        }
    }

    fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }
}

impl<T: One + Zero + Sub<Output = T> + Copy> One for Complex<T> {
    fn one() -> Self {
        Self {
            re: T::one(),
            im: T::zero(),
        }
    }
}

impl<T: Field + Copy> AdditiveSemigroup for Complex<T> {}
impl<T: Field + Copy> AdditiveMonoid for Complex<T> {}
impl<T: Field + Copy> AdditiveGroup for Complex<T> {}
impl<T: Field + Copy> MultiplicativeSemigroup for Complex<T> {}
impl<T: Field + Copy> MultiplicativeMonoid for Complex<T> {}
impl<T: Field + Copy> Ring for Complex<T> {}

impl Field for Complex<Rational> {
    /// Divides with the checked implementation.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `rhs` is zero.
    /// - [`MathError::Overflow`] when an intermediate or final value does
    ///   not fit in `i128`.
    fn try_div(&self, rhs: &Self) -> Result<Self, MathError> {
        Complex::try_div(self, rhs)
    }

    /// Returns the multiplicative inverse with the checked implementation.
    ///
    /// # Errors
    ///
    /// - [`MathError::DivisionByZero`] when `self` is zero.
    /// - [`MathError::Overflow`] when an intermediate or final value does
    ///   not fit in `i128`.
    fn try_inv(&self) -> Result<Self, MathError> {
        Complex::try_inv(self)
    }
}

impl Div for Complex<Rational> {
    type Output = Self;

    /// Divides two complex rationals. Panics on division by zero or
    /// overflow; use [`Complex::try_div`] to handle those cases.
    ///
    /// # Panics
    ///
    /// Panics when the divisor is zero or a value overflows `i128`.
    fn div(self, rhs: Self) -> Self {
        match self.try_div(&rhs) {
            Ok(value) => value,
            Err(err) => panic!("complex division failed: {err}"),
        }
    }
}

impl<T: fmt::Display> fmt::Display for Complex<T> {
    /// Formats the value as `(re) + (im)i`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}) + ({})i", self.re, self.im)
    }
}
