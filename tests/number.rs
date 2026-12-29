//! Conformance tests for `Rational` and `Complex`.

use core::num::Wrapping;
use std::collections::HashSet;

use tusi::{Complex, Field, MathError, One, Rational, Ring, Zero};

fn r(num: i128, den: i128) -> Rational {
    Rational::new(num, den).expect("valid rational")
}

#[test]
fn rational_normalizes_to_canonical_form() {
    assert_eq!(r(2, 4), r(1, 2));
    assert_eq!(r(-2, -4), r(1, 2));
    assert_eq!(r(2, -4), r(-1, 2));
    assert_eq!(r(0, 7), Rational::ZERO);
    assert_eq!(r(0, -7), Rational::ZERO);
    assert_eq!(r(6, 3), Rational::from_integer(2));
    assert_eq!(r(i128::MIN, 2).numerator(), i128::MIN / 2);
    assert_eq!(r(i128::MIN, 2).denominator(), 1);
    assert_eq!(Rational::new(0, 0), Err(MathError::DivisionByZero));
    assert_eq!(Rational::new(1, 0), Err(MathError::DivisionByZero));
    assert_eq!(Rational::new(1, i128::MIN), Err(MathError::Overflow));
}

#[test]
fn rational_accessors_display_and_hash() {
    let half = r(1, 2);
    assert_eq!(half.numerator(), 1);
    assert_eq!(half.denominator(), 2);
    assert!(!half.is_integer());
    assert!(Rational::from_integer(-3).is_integer());
    assert_eq!(half.to_string(), "1/2");
    assert_eq!(Rational::from_integer(-3).to_string(), "-3");
    assert_eq!(r(-1, 2).to_string(), "-1/2");

    let mut set = HashSet::new();
    set.insert(half);
    set.insert(r(2, 4));
    set.insert(r(1, 3));
    assert_eq!(set.len(), 2);
}

#[test]
fn rational_checked_errors() {
    let max = Rational::from_integer(i128::MAX);
    let min = Rational::from_integer(i128::MIN);
    assert_eq!(max.checked_add(&Rational::ONE), Err(MathError::Overflow));
    assert_eq!(min.checked_sub(&Rational::ONE), Err(MathError::Overflow));
    assert_eq!(
        max.checked_mul(&Rational::from_integer(2)),
        Err(MathError::Overflow)
    );
    assert_eq!(
        Rational::ONE.checked_div(&Rational::ZERO),
        Err(MathError::DivisionByZero)
    );
    assert_eq!(Rational::ZERO.reciprocal(), Err(MathError::DivisionByZero));
    assert_eq!(min.checked_neg(), Err(MathError::Overflow));
    assert_eq!(
        r(1, i128::MAX).checked_add(&r(1, i128::MAX)),
        Ok(r(2, i128::MAX))
    );
    assert_eq!(
        r(1, i128::MAX).checked_add(&r(1, i128::MAX - 1)),
        Err(MathError::Overflow)
    );
}

#[test]
#[should_panic(expected = "rational arithmetic failed")]
fn rational_operator_panics_on_division_by_zero() {
    let _ = r(1, 2) / Rational::ZERO;
}

#[test]
#[should_panic(expected = "rational arithmetic failed")]
fn rational_operator_panics_on_overflow() {
    let _ = Rational::from_integer(i128::MAX) + Rational::ONE;
}

fn sample_rationals() -> Vec<Rational> {
    let mut values = Vec::new();
    for num in -3_i128..=3 {
        for den in 1_i128..=4 {
            values.push(r(num, den));
        }
    }
    values.push(Rational::ZERO);
    values.push(Rational::ONE);
    values.push(Rational::from_integer(-1));
    values
}

#[test]
fn rational_satisfies_field_laws() {
    let v = sample_rationals();
    assert_eq!(Rational::one(), Rational::ONE);
    assert_ne!(Rational::zero(), Rational::one());
    for &a in &v {
        assert_eq!(a + Rational::zero(), a);
        assert_eq!(a * Rational::one(), a);
        assert_eq!(a + (-a), Rational::zero());
        for &b in &v {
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
fn wrapping_integers_still_form_a_ring() {
    fn requires_ring<T: Ring>() {}
    requires_ring::<Wrapping<i64>>();
    requires_ring::<Rational>();
    requires_ring::<Complex<Rational>>();
}

fn z(re: i128, im: i128) -> Complex<Rational> {
    Complex::new(r(re, 1), r(im, 1))
}

#[test]
fn complex_arithmetic_and_accessors() {
    let a = Complex::new(r(1, 2), r(3, 4));
    assert_eq!(*a.re(), r(1, 2));
    assert_eq!(*a.im(), r(3, 4));
    assert_eq!(a.conj(), Complex::new(r(1, 2), r(-3, 4)));
    assert_eq!(a + Complex::ZERO, a);
    assert_eq!(a - a, Complex::ZERO);
    assert_eq!(-a, Complex::new(r(-1, 2), r(-3, 4)));
    assert_eq!(Complex::<Rational>::zero(), Complex::ZERO);
    assert_eq!(Complex::<Rational>::one(), Complex::ONE);
    assert!(Complex::ZERO.is_zero());
    assert!(!a.is_zero());

    let b = Complex::new(r(1, 1), r(-1, 1));
    let c = Complex::new(r(2, 1), r(3, 1));
    assert_eq!(b * c, Complex::new(r(5, 1), r(1, 1)));
    assert_eq!(a.norm_squared(), r(1, 4) + r(9, 16));
    assert_eq!(z(3, 4).norm_squared(), Rational::from_integer(25));
    assert_eq!(format!("{}", z(1, 2)), "(1) + (2)i");
}

#[test]
fn complex_division_and_errors() {
    let a = Complex::new(r(1, 1), r(1, 1));
    let b = Complex::new(r(1, 1), r(-1, 1));
    assert_eq!(
        a.try_div(&b),
        Ok(Complex::new(Rational::ZERO, Rational::ONE))
    );
    assert_eq!(a.try_div(&Complex::ZERO), Err(MathError::DivisionByZero));
    assert_eq!(Complex::ZERO.try_inv(), Err(MathError::DivisionByZero));
    assert_eq!(a / b, Complex::new(Rational::ZERO, Rational::ONE));
    assert_eq!(Field::try_div(&a, &b), Ok(a / b));
    assert_eq!(Field::try_inv(&a), a.try_inv());
}

#[test]
#[should_panic(expected = "complex division failed")]
fn complex_operator_panics_on_zero_divisor() {
    let _ = Complex::ONE / Complex::ZERO;
}

fn sample_complex() -> Vec<Complex<Rational>> {
    let mut values = Vec::new();
    for re in -2_i128..=2 {
        for im in -2_i128..=2 {
            values.push(Complex::new(r(re, 1), r(im, 1)));
            values.push(Complex::new(r(re, 2), r(im, 3)));
        }
    }
    values
}

#[test]
fn complex_rational_satisfies_field_laws() {
    let v = sample_complex();
    assert_ne!(Complex::<Rational>::one(), Complex::<Rational>::zero());
    for &a in &v {
        assert_eq!(a + Complex::zero(), a);
        assert_eq!(a * Complex::one(), a);
        assert_eq!(a + (-a), Complex::zero());
        for &b in &v {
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
            for &c in &v {
                assert_eq!((a + b) + c, a + (b + c));
                assert_eq!((a * b) * c, a * (b * c));
                assert_eq!(a * (b + c), a * b + a * c);
            }
        }
    }
}

#[test]
fn complex_overflow_is_reported() {
    let big = Complex::new(
        Rational::from_integer(i128::MAX),
        Rational::from_integer(i128::MAX),
    );
    assert_eq!(big.try_inv(), Err(MathError::Overflow));
}
