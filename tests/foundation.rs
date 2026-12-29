//! Law tests for the foundational algebraic traits.

use core::num::Wrapping;
use core::ops::{Add, Div, Mul, Neg, Sub};

use tusi::{
    AdditiveGroup, AdditiveMonoid, AdditiveSemigroup, ExactScalar, Field, MathError,
    MultiplicativeMonoid, MultiplicativeSemigroup, One, Ring, Zero,
};

fn values_i64() -> Vec<Wrapping<i64>> {
    [-3_i64, -1, 0, 1, 2, 7, i64::MAX, i64::MIN]
        .into_iter()
        .map(Wrapping)
        .collect()
}

#[test]
fn wrapping_i64_satisfies_ring_laws() {
    let v = values_i64();
    for &a in &v {
        assert_eq!(a + Wrapping::zero(), a);
        assert_eq!(Wrapping::zero() + a, a);
        assert_eq!(a * Wrapping::one(), a);
        assert_eq!(Wrapping::one() * a, a);
        assert_eq!(a + (-a), Wrapping::zero());
        assert_eq!(a - a, Wrapping::zero());
        for &b in &v {
            assert_eq!(a + b, b + a);
            assert_eq!(a * b, b * a);
            for &c in &v {
                assert_eq!((a + b) + c, a + (b + c));
                assert_eq!((a * b) * c, a * (b * c));
                assert_eq!(a * (b + c), a * b + a * c);
                assert_eq!((a + b) * c, a * c + b * c);
            }
        }
    }
}

#[test]
fn wrapping_u64_satisfies_ring_laws() {
    let v: Vec<Wrapping<u64>> = [0_u64, 1, 2, 5, u64::MAX]
        .into_iter()
        .map(Wrapping)
        .collect();
    for &a in &v {
        assert_eq!(a + Wrapping::zero(), a);
        assert_eq!(a * Wrapping::one(), a);
        assert_eq!((-a) + a, Wrapping::zero());
        for &b in &v {
            assert_eq!(a + b, b + a);
            for &c in &v {
                assert_eq!((a + b) + c, a + (b + c));
                assert_eq!(a * (b + c), a * b + a * c);
            }
        }
    }
}

#[test]
fn zero_and_one_behave_as_expected() {
    assert!(Zero::is_zero(&Wrapping(0_i64)));
    assert!(!Zero::is_zero(&Wrapping(1_i64)));
    assert_eq!(<Wrapping<u64> as One>::one(), Wrapping(1));
}

/// The prime field F_5, used only to check that the `Field` contract is
/// implementable and that zero divisors are reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Mod5(u8);

impl Mod5 {
    fn new(x: u8) -> Self {
        Self(x % 5)
    }
}

impl Add for Mod5 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.0 + o.0)
    }
}

impl Sub for Mod5 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.0 + 5 - o.0)
    }
}

impl Neg for Mod5 {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(5 - self.0)
    }
}

impl Mul for Mod5 {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self::new(self.0 * o.0)
    }
}

impl Zero for Mod5 {
    fn zero() -> Self {
        Self(0)
    }
    fn is_zero(&self) -> bool {
        self.0 == 0
    }
}

impl One for Mod5 {
    fn one() -> Self {
        Self(1)
    }
}

impl AdditiveSemigroup for Mod5 {}
impl AdditiveMonoid for Mod5 {}
impl AdditiveGroup for Mod5 {}
impl MultiplicativeSemigroup for Mod5 {}
impl MultiplicativeMonoid for Mod5 {}
impl Ring for Mod5 {}

impl Field for Mod5 {
    fn try_div(&self, rhs: &Self) -> Result<Self, MathError> {
        if rhs.is_zero() {
            return Err(MathError::DivisionByZero);
        }
        let inv = rhs.try_inv()?;
        Ok(*self * inv)
    }

    fn try_inv(&self) -> Result<Self, MathError> {
        let inv = match self.0 {
            1 => 1,
            2 => 3,
            3 => 2,
            4 => 4,
            _ => return Err(MathError::DivisionByZero),
        };
        Ok(Self(inv))
    }
}

// `Div` is not part of the `Field` contract. This impl shows that a field
// type can still offer the standard operator when it wants to.
impl Div for Mod5 {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        self.try_div(&rhs)
            .expect("Mod5 division by zero in operator form")
    }
}

#[test]
fn prime_field_satisfies_field_contract() {
    let elems: Vec<Mod5> = (0..5).map(Mod5).collect();
    assert_ne!(Mod5::one(), Mod5::zero());
    for &a in &elems {
        for &b in &elems {
            assert_eq!(a + b, b + a);
            assert_eq!(a * b, b * a);
            if b.is_zero() {
                assert_eq!(a.try_div(&b), Err(MathError::DivisionByZero));
                assert_eq!(b.try_inv(), Err(MathError::DivisionByZero));
            } else {
                let q = a.try_div(&b).expect("nonzero divisor");
                assert_eq!(q * b, a);
                assert_eq!(a * b.try_inv().unwrap(), q);
            }
        }
    }
}

#[test]
fn exact_and_approximate_are_distinct_markers() {
    fn assert_exact<T: ExactScalar>() {}
    assert_exact::<Wrapping<i64>>();
    assert_exact::<Wrapping<u64>>();
    // f64 is approximate and intentionally does not implement ExactScalar
    // or Field. This compile-time fact is documented, not asserted here.
}

#[test]
fn math_error_messages_are_stable() {
    assert_eq!(MathError::DivisionByZero.to_string(), "division by zero");
    assert_eq!(MathError::Overflow.to_string(), "numeric overflow");
    assert_eq!(
        MathError::Unsupported {
            operation: "symbolic integration"
        }
        .to_string(),
        "unsupported operation: symbolic integration"
    );
    assert_eq!(
        MathError::Domain {
            operation: "sqrt",
            detail: "negative input"
        }
        .to_string(),
        "domain error in sqrt: negative input"
    );
}
