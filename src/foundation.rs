//! Foundational algebraic traits.
//!
//! # Purpose
//!
//! This module defines the first layer of the Tusi trait hierarchy:
//! additive and multiplicative structures, rings, fields, and markers that
//! separate exact from approximate scalar types. The traits are generic
//! and do not depend on floating-point types.
//!
//! # Mathematical definitions
//!
//! - An *additive semigroup* is a set with an associative addition.
//! - An *additive monoid* adds an identity element `0`.
//! - An *additive group* adds an inverse under `neg`.
//! - A *multiplicative monoid* is a set with an associative multiplication
//!   and an identity element `1`.
//! - A *ring* is an additive group with a multiplicative monoid in which
//!   multiplication distributes over addition. This crate does not require
//!   the ring to be commutative or to have a multiplicative identity other
//!   than the one required by [`MultiplicativeMonoid`].
//! - A *field* is a commutative ring with `1 != 0` in which every nonzero
//!   element has a multiplicative inverse. [`Field::try_div`] and
//!   [`Field::try_inv`] report division by zero as
//!   [`MathError::DivisionByZero`].
//!
//! # Contracts
//!
//! Rust traits cannot state equational laws. Implementors must satisfy the
//! laws described in each trait's documentation. The test suite checks the
//! laws for the implementations that ship with the crate. A trait bound is
//! a promise from the implementor, not a proof from the compiler.
//!
//! # Exact and approximate arithmetic
//!
//! [`ExactScalar`] and [`ApproximateScalar`] are marker traits. A type
//! must not implement both. Exact types represent values with no rounding
//! error. Approximate types, such as IEEE 754 floating-point numbers, can
//! round, overflow to infinity, or produce NaN. Generic code can use these
//! markers to keep the two semantics apart.

use core::ops::{Add, Mul, Neg, Sub};

use crate::MathError;

/// An additive identity element.
///
/// # Purpose
///
/// Provides the value `0` for an additive monoid.
///
/// # Mathematical definition
///
/// `zero()` returns an element `0` such that `0 + x = x` and `x + 0 = x`
/// for every `x` of the type.
///
/// # Examples
///
/// ```
/// use core::num::Wrapping;
/// use tusi::Zero;
///
/// assert_eq!(<Wrapping<i64> as Zero>::zero(), Wrapping(0));
/// assert!(Zero::is_zero(&Wrapping(0_i64)));
/// assert!(!Zero::is_zero(&Wrapping(1_i64)));
/// ```
pub trait Zero: Sized + Add<Self, Output = Self> {
    /// Returns the additive identity element.
    fn zero() -> Self;

    /// Returns `true` if and only if `self` equals the additive identity.
    fn is_zero(&self) -> bool;
}

/// A multiplicative identity element.
///
/// # Purpose
///
/// Provides the value `1` for a multiplicative monoid.
///
/// # Mathematical definition
///
/// `one()` returns an element `1` such that `1 * x = x` and `x * 1 = x`
/// for every `x` of the type.
///
/// # Examples
///
/// ```
/// use core::num::Wrapping;
/// use tusi::One;
///
/// assert_eq!(<Wrapping<i64> as One>::one(), Wrapping(1));
/// ```
pub trait One: Sized + Mul<Self, Output = Self> {
    /// Returns the multiplicative identity element.
    fn one() -> Self;
}

/// A set with an associative addition.
///
/// # Laws
///
/// For all `a`, `b`, `c` of the type: `(a + b) + c = a + (b + c)`.
///
/// # Complexity
///
/// The trait adds no methods. Each operation has the complexity of the
/// implementor's `Add` implementation.
pub trait AdditiveSemigroup: Sized + Add<Self, Output = Self> {}

/// A set with an associative addition and an identity element.
///
/// # Laws
///
/// `Self: AdditiveSemigroup`, and `0 + a = a = a + 0` for all `a`.
pub trait AdditiveMonoid: AdditiveSemigroup + Zero {}

/// A set with an associative addition, an identity, and additive inverses.
///
/// # Laws
///
/// `Self: AdditiveMonoid`, and for every `a` the element `-a` satisfies
/// `a + (-a) = 0` and `(-a) + a = 0`. Subtraction is defined by
/// `a - b = a + (-b)`.
///
/// # Examples
///
/// ```
/// use core::num::Wrapping;
/// use tusi::AdditiveGroup;
///
/// fn needs_group<T: AdditiveGroup>() {}
/// needs_group::<Wrapping<i64>>();
///
/// let a = Wrapping(7_i64);
/// let b = Wrapping(3_i64);
/// assert_eq!(a - b, Wrapping(4));
/// assert_eq!(-a, Wrapping(-7));
/// assert_eq!(a + (-a), Wrapping(0));
/// ```
pub trait AdditiveGroup: AdditiveMonoid + Neg<Output = Self> + Sub<Self, Output = Self> {}

/// A set with an associative multiplication.
///
/// # Laws
///
/// For all `a`, `b`, `c` of the type: `(a * b) * c = a * (b * c)`.
pub trait MultiplicativeSemigroup: Sized + Mul<Self, Output = Self> {}

/// A set with an associative multiplication and an identity element.
///
/// # Laws
///
/// `Self: MultiplicativeSemigroup`, and `1 * a = a = a * 1` for all `a`.
pub trait MultiplicativeMonoid: MultiplicativeSemigroup + One {}

/// A ring: an additive group with an associative multiplication that
/// distributes over addition.
///
/// # Laws
///
/// For all `a`, `b`, `c` of the type:
/// `a * (b + c) = a * b + a * c` and `(a + b) * c = a * c + b * c`.
///
/// # Note on commutativity
///
/// This trait does not require commutative multiplication. Types with a
/// commutative multiplication can document that fact in their own
/// implementation. The crate currently implements `Ring` for
/// [`core::num::Wrapping<i64>`] and [`core::num::Wrapping<u64>`], where
/// arithmetic is modulo `2^64` and the laws hold without overflow.
///
/// # Examples
///
/// ```
/// use core::num::Wrapping;
/// use tusi::{One, Ring, Zero};
///
/// let a = Wrapping(2_i64);
/// let b = Wrapping(3_i64);
/// let c = Wrapping(4_i64);
/// assert_eq!(a * (b + c), a * b + a * c);
/// assert_eq!(<Wrapping<i64> as Zero>::zero() * a, Wrapping(0));
/// let _ = <Wrapping<i64> as One>::one();
/// let _ = -a;
/// ```
pub trait Ring: AdditiveGroup + MultiplicativeMonoid {}

/// A field: a commutative ring with `1 != 0` in which every nonzero
/// element has a multiplicative inverse.
///
/// # Purpose
///
/// Marks types that support exact division except at zero. Division
/// methods return a [`Result`] so that division by zero is reported, not
/// hidden.
///
/// # Laws
///
/// For all `a`, `b`, `c` of the type:
///
/// - `Self: Ring` and multiplication is commutative:
///   `a * b = b * a`.
/// - `1 != 0`.
/// - If `b != 0`, then `try_div(a, b)` returns `Ok(q)` with `q * b = a`.
/// - `try_div(a, 0)` and `try_inv(0)` return
///   `Err(MathError::DivisionByZero)`.
///
/// Use [`Zero::is_zero`] to test for zero. `Field` does not declare a
/// second `is_zero` method, so the two names cannot collide.
///
/// # Errors
///
/// [`Field::try_div`] and [`Field::try_inv`] return
/// [`MathError::DivisionByZero`] when the divisor is zero.
///
/// # Note
///
/// IEEE 754 floats do not implement `Field` in this crate. Their arithmetic
/// includes NaN, infinities, and signed zero, and it does not satisfy the
/// field laws. Approximate scalar types are marked with
/// [`ApproximateScalar`] instead. Rational and complex types planned for
/// v0.2.0 will implement `Field`.
pub trait Field: Ring {
    /// Divides `self` by `rhs`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `rhs` is zero.
    fn try_div(&self, rhs: &Self) -> Result<Self, MathError>;

    /// Returns the multiplicative inverse of `self`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `self` is zero.
    fn try_inv(&self) -> Result<Self, MathError>;
}

/// Marker for scalar types with exact arithmetic.
///
/// # Contract
///
/// An `ExactScalar` type represents every supported value with no
/// rounding error. Operations that cannot produce an exact result must
/// return an error or use a type that can. A type must not implement both
/// `ExactScalar` and [`ApproximateScalar`].
///
/// # Note
///
/// This marker does not promise that the arithmetic is closed. For example,
/// `u64` is exact, but subtraction can underflow. Closure is the job of
/// the algebraic traits.
pub trait ExactScalar {}

/// Marker for scalar types with approximate arithmetic.
///
/// # Contract
///
/// An `ApproximateScalar` type can round results, and it can have special
/// values such as NaN and infinity. Algorithms that require exact results
/// must not accept an `ApproximateScalar` type without a documented error
/// bound. A type must not implement both `ApproximateScalar` and
/// [`ExactScalar`].
pub trait ApproximateScalar {}

impl Zero for core::num::Wrapping<i64> {
    fn zero() -> Self {
        Self(0)
    }

    fn is_zero(&self) -> bool {
        self.0 == 0
    }
}

impl One for core::num::Wrapping<i64> {
    fn one() -> Self {
        Self(1)
    }
}

impl AdditiveSemigroup for core::num::Wrapping<i64> {}
impl AdditiveMonoid for core::num::Wrapping<i64> {}
impl AdditiveGroup for core::num::Wrapping<i64> {}
impl MultiplicativeSemigroup for core::num::Wrapping<i64> {}
impl MultiplicativeMonoid for core::num::Wrapping<i64> {}
impl Ring for core::num::Wrapping<i64> {}
impl ExactScalar for core::num::Wrapping<i64> {}

impl Zero for core::num::Wrapping<u64> {
    fn zero() -> Self {
        Self(0)
    }

    fn is_zero(&self) -> bool {
        self.0 == 0
    }
}

impl One for core::num::Wrapping<u64> {
    fn one() -> Self {
        Self(1)
    }
}

impl AdditiveSemigroup for core::num::Wrapping<u64> {}
impl AdditiveMonoid for core::num::Wrapping<u64> {}
impl AdditiveGroup for core::num::Wrapping<u64> {}
impl MultiplicativeSemigroup for core::num::Wrapping<u64> {}
impl MultiplicativeMonoid for core::num::Wrapping<u64> {}
impl Ring for core::num::Wrapping<u64> {}
impl ExactScalar for core::num::Wrapping<u64> {}
