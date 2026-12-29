//! Conformance tests for `BigInt` and `BigRational`.

use tusi::{BigInt, BigRational, ExactScalar, Field, MathError, One, Rational, Ring, Zero};

fn bi(text: &str) -> BigInt {
    text.parse().expect("valid integer")
}

fn br(num: i128, den: i128) -> BigRational {
    BigRational::new(BigInt::from_i128(num), BigInt::from_i128(den)).expect("nonzero denominator")
}

#[test]
fn bigint_small_values_and_predicates() {
    let zero = BigInt::ZERO;
    let one = BigInt::ONE;
    assert_eq!(zero, BigInt::from_i128(0));
    assert_eq!(one, BigInt::from_i128(1));
    assert!(zero.is_zero());
    assert!(!one.is_zero());
    assert!(BigInt::from_i128(-7).is_negative());
    assert!(!BigInt::from_i128(-7).is_positive());
    assert!(BigInt::from_i128(7).is_positive());
    assert_eq!(BigInt::from_i128(-7).signum(), -1);
    assert_eq!(zero.signum(), 0);
    assert_eq!(one.signum(), 1);
    assert_eq!(BigInt::from_i128(-7).abs(), BigInt::from_i128(7));
    assert_eq!(BigInt::from_i128(7).to_i128(), Some(7));
    assert_eq!(BigInt::from(42_i64), BigInt::from_i128(42));
    assert_eq!(BigInt::from(42_u32), BigInt::from_i128(42));
    assert_eq!(i128::try_from(BigInt::from_i128(-9)), Ok(-9));
    assert_eq!(i128::try_from(&BigInt::from_i128(9)), Ok(9));
}

#[test]
fn bigint_i128_boundary_negation_abs_and_division() {
    let min = BigInt::from_i128(i128::MIN);
    let max = BigInt::from_i128(i128::MAX);
    let two_127 = max.clone() + BigInt::ONE;
    assert_eq!(min.abs(), two_127);
    assert_eq!(-min.clone(), two_127);
    assert_eq!(min.checked_div(&BigInt::from_i128(-1)), Ok(two_127.clone()));
    assert_eq!(min.checked_rem(&BigInt::from_i128(-1)), Ok(BigInt::ZERO));
    assert_eq!(i128::try_from(two_127.clone()), Err(MathError::Overflow));
    assert_eq!(i128::try_from(min.abs()), Err(MathError::Overflow));
    assert_eq!(two_127.clone() - BigInt::ONE, BigInt::from_i128(i128::MAX));
    assert_eq!(min + max, BigInt::from_i128(-1));
}

#[test]
fn bigint_carry_propagation_across_limbs() {
    let two_128 = BigInt::from_i128(2).pow(128);
    assert_eq!(
        two_128.to_string(),
        "340282366920938463463374607431768211456"
    );
    assert_eq!(two_128.to_i128(), None);
    assert_eq!(two_128.clone() - BigInt::ONE + BigInt::ONE, two_128);
    let all_ones = two_128.clone() - BigInt::ONE;
    assert_eq!(
        all_ones.to_string(),
        "340282366920938463463374607431768211455"
    );
    assert_eq!(all_ones.clone() + BigInt::ONE, two_128);
    assert_eq!(
        all_ones.clone() - BigInt::ONE,
        bi("340282366920938463463374607431768211454")
    );
}

#[test]
fn bigint_large_parse_display_and_errors() {
    let text = "123456789012345678901234567890123456789012345678901234567890";
    let n: BigInt = text.parse().unwrap();
    assert_eq!(n.to_string(), text);
    assert_eq!(n.to_i128(), None);
    assert_eq!(n.signum(), 1);
    let negative: BigInt = format!("-{text}").parse().unwrap();
    assert_eq!(negative.abs(), n);
    assert_eq!(negative.to_string(), format!("-{text}"));
    assert_eq!("+000123".parse::<BigInt>().unwrap(), BigInt::from_i128(123));
    assert_eq!("-0".parse::<BigInt>().unwrap(), BigInt::ZERO);
    assert_eq!("  42  ".parse::<BigInt>().unwrap(), BigInt::from_i128(42));
    for bad in ["", "   ", "+", "-", "12x", "1 2", "1.5"] {
        let err = bad.parse::<BigInt>().unwrap_err();
        assert!(!err.to_string().is_empty(), "{bad:?}");
    }
    assert_eq!(BigInt::ZERO.to_string(), "0");
}

#[test]
fn bigint_large_multiplication() {
    let a = bi("99999999999999999999");
    let b = bi("99999999999999999999");
    assert_eq!(
        (a * b).to_string(),
        "9999999999999999999800000000000000000001"
    );
    let c = bi("1234567890123456789012345678901234567890");
    let d = bi("987654321098765432109876543210");
    let product = c.clone() * d.clone();
    assert_eq!(
        product.to_string(),
        "1219326311370217952261850327337448559633622923332237463801111263526900"
    );
    assert_eq!(product.checked_div(&c), Ok(d));
}

#[test]
fn bigint_division_truncates_toward_zero() {
    let a = BigInt::from_i128(-7);
    let b = BigInt::from_i128(3);
    assert_eq!(a.checked_div(&b), Ok(BigInt::from_i128(-2)));
    assert_eq!(a.checked_rem(&b), Ok(BigInt::from_i128(-1)));
    let c = BigInt::from_i128(7);
    let d = BigInt::from_i128(-3);
    assert_eq!(c.checked_div(&d), Ok(BigInt::from_i128(-2)));
    assert_eq!(c.checked_rem(&d), Ok(BigInt::from_i128(1)));
    assert_eq!(a.checked_div(&d), Ok(BigInt::from_i128(2)));
    assert_eq!(a.checked_rem(&d), Ok(BigInt::from_i128(-1)));
    assert_eq!(BigInt::ZERO.checked_div(&b), Ok(BigInt::ZERO));
    assert_eq!(BigInt::ZERO.checked_rem(&b), Ok(BigInt::ZERO));
    assert_eq!(
        BigInt::ONE.checked_div(&BigInt::ZERO),
        Err(MathError::DivisionByZero)
    );
    assert_eq!(
        BigInt::ONE.checked_rem(&BigInt::ZERO),
        Err(MathError::DivisionByZero)
    );
}

#[test]
fn bigint_large_division_identities() {
    let cases = [
        (
            "123456789012345678901234567890123456789012345678901234567890",
            "98765432109876543210987654321",
        ),
        (
            "99999999999999999999999999999999999999999999999999999999999999",
            "1234567890123456789012345678901234567890",
        ),
        (
            "340282366920938463463374607431768211456",
            "18446744073709551617",
        ),
        ("-123456789012345678901234567890", "12345678901234567"),
    ];
    for (numer, denom) in cases {
        let a = bi(numer);
        let b = bi(denom);
        let q = a.checked_div(&b).unwrap();
        let r = a.checked_rem(&b).unwrap();
        assert_eq!(q.clone() * b.clone() + r.clone(), a, "{numer} / {denom}");
        assert!(r.abs() < b.abs(), "{numer} / {denom}");
        if a.is_negative() && !r.is_zero() {
            assert!(r.is_negative(), "{numer} / {denom}");
        }
    }
    let a = BigInt::from_i128(2).pow(300);
    let b = BigInt::from_i128(2).pow(100) * BigInt::from_i128(7);
    let q = a.checked_div(&b).unwrap();
    let r = a.checked_rem(&b).unwrap();
    assert_eq!(q * b + r, a);
}

#[test]
fn bigint_gcd_and_power() {
    let a = BigInt::from_i128(12);
    let b = BigInt::from_i128(18);
    assert_eq!(a.gcd(&b), BigInt::from_i128(6));
    assert_eq!(
        BigInt::ZERO.gcd(&BigInt::from_i128(-9)),
        BigInt::from_i128(9)
    );
    assert_eq!(BigInt::ZERO.gcd(&BigInt::ZERO), BigInt::ZERO);
    let big_a = BigInt::from_i128(2).pow(100) * BigInt::from_i128(3);
    let big_b = BigInt::from_i128(2).pow(80) * BigInt::from_i128(5);
    assert_eq!(big_a.gcd(&big_b), BigInt::from_i128(2).pow(80));
    assert_eq!(
        BigInt::from_i128(2).pow(200).to_string(),
        "1606938044258990275541962092341162602522202993782792835301376"
    );
    assert_eq!(BigInt::from_i128(-2).pow(3), BigInt::from_i128(-8));
    assert_eq!(BigInt::ZERO.pow(0), BigInt::ONE);
}

#[test]
fn bigint_order_ring_and_marker() {
    assert!(bi("-1000000000000000000000000000000000000000") < BigInt::from_i128(-1));
    assert!(bi("1000000000000000000000000000000000000000") > BigInt::from_i128(1));
    assert_eq!(
        bi("-1000000000000000000000000000000000000000")
            .cmp(&bi("-1000000000000000000000000000000000000001")),
        core::cmp::Ordering::Greater
    );

    let a = bi("1234567890123456789012345678901234567890");
    let b = bi("-987654321098765432109876543210");
    let c = BigInt::from_i128(37);
    assert_eq!(a.clone() + b.clone(), b.clone() + a.clone());
    assert_eq!(
        (a.clone() + b.clone()) + c.clone(),
        a.clone() + (b.clone() + c.clone())
    );
    assert_eq!(a.clone() * (b.clone() + c.clone()), a.clone() * b + a * c);
    assert_eq!(BigInt::zero(), BigInt::ZERO);
    assert_eq!(BigInt::one(), BigInt::ONE);
    fn requires<T: Ring + ExactScalar>() {}
    requires::<BigInt>();
}

#[test]
#[should_panic(expected = "big integer division failed")]
fn bigint_operator_panics_on_zero_divisor() {
    let _ = BigInt::ONE / BigInt::ZERO;
}

#[test]
#[should_panic(expected = "big integer division failed")]
fn bigint_remainder_panics_on_zero_divisor() {
    let _ = BigInt::ONE % BigInt::ZERO;
}

#[test]
fn bigrational_canonical_form_and_accessors() {
    let r = br(6, -4);
    assert_eq!(r.numerator(), &BigInt::from_i128(-3));
    assert_eq!(r.denominator(), &BigInt::from_i128(2));
    assert!(!r.is_integer());
    assert_eq!(r.to_string(), "-3/2");
    assert_eq!(
        BigRational::new(BigInt::ZERO, BigInt::from_i128(7)).unwrap(),
        BigRational::ZERO
    );
    assert_eq!(
        BigRational::new(BigInt::ZERO, BigInt::from_i128(-7)).unwrap(),
        BigRational::ZERO
    );
    assert_eq!(
        BigRational::new(BigInt::ONE, BigInt::ZERO),
        Err(MathError::DivisionByZero)
    );
    assert_eq!(br(6, 3).to_string(), "2");
    assert!(br(6, 3).is_integer());
    assert_eq!(BigRational::from_integer(-3).to_string(), "-3");
    assert_eq!(
        BigRational::from_big_integer(BigInt::from_i128(5)),
        br(5, 1)
    );
    assert_eq!(BigRational::from(3_i128), br(3, 1));
    assert_eq!(BigRational::from(BigInt::from_i128(3)), br(3, 1));
}

#[test]
fn bigrational_arithmetic_and_field_laws() {
    let a = br(1, 2);
    let b = br(1, 3);
    let c = br(-2, 5);
    assert_eq!(a.clone() + b.clone(), br(5, 6));
    assert_eq!(a.clone() - b.clone(), br(1, 6));
    assert_eq!(a.clone() * b.clone(), br(1, 6));
    assert_eq!(a.clone() / b.clone(), br(3, 2));
    assert_eq!(-a.clone(), br(-1, 2));
    assert_eq!(a.clone() + (-a.clone()), BigRational::ZERO);
    assert_eq!(a.clone() + BigRational::zero(), a);
    assert_eq!(a.clone() * BigRational::one(), a);
    assert_eq!(a.clone() + b.clone(), b.clone() + a.clone());
    assert_eq!(
        (a.clone() + b.clone()) + c.clone(),
        a.clone() + (b.clone() + c.clone())
    );
    assert_eq!(
        a.clone() * (b.clone() + c.clone()),
        a.clone() * b.clone() + a.clone() * c
    );
    assert_eq!(Field::try_div(&a, &b), Ok(br(3, 2)));
    assert_eq!(Field::try_inv(&a), Ok(br(2, 1)));
    assert_ne!(<BigRational as One>::one(), <BigRational as Zero>::zero());
    fn requires<T: Ring + Field + ExactScalar>() {}
    requires::<BigRational>();
}

#[test]
fn bigrational_large_values_and_cross_cancellation() {
    let ten30 = BigInt::from_i128(10).pow(30);
    let r = BigRational::new(
        ten30.clone() * BigInt::from_i128(3),
        ten30.clone() * BigInt::from_i128(6),
    )
    .unwrap();
    assert_eq!(r, br(1, 2));

    let a = BigRational::new(BigInt::ONE, ten30.clone()).unwrap();
    let sum = a.clone() + a.clone();
    assert_eq!(
        sum,
        BigRational::new(BigInt::from_i128(2), ten30.clone()).unwrap()
    );
    let product = sum.clone() * BigRational::new(ten30.clone(), BigInt::from_i128(2)).unwrap();
    assert_eq!(product, BigRational::ONE);
    assert_eq!(
        sum.reciprocal(),
        Ok(BigRational::new(ten30, BigInt::from_i128(2)).unwrap())
    );
}

#[test]
fn bigrational_errors_and_conversions() {
    let a = br(1, 2);
    assert_eq!(
        a.checked_div(&BigRational::ZERO),
        Err(MathError::DivisionByZero)
    );
    assert_eq!(
        BigRational::ZERO.reciprocal(),
        Err(MathError::DivisionByZero)
    );
    assert_eq!(BigRational::ZERO.try_inv(), Err(MathError::DivisionByZero));

    let from_rational = BigRational::from(Rational::from_integer(i128::MIN));
    assert_eq!(
        Rational::try_from(from_rational.clone()),
        Ok(Rational::from_integer(i128::MIN))
    );
    let fraction = Rational::new(6, -8).unwrap();
    let converted = BigRational::from(fraction);
    assert_eq!(converted, br(-3, 4));
    assert_eq!(Rational::try_from(converted), Ok(fraction));

    let too_big_num =
        BigRational::new(BigInt::from_i128(i128::MAX) + BigInt::ONE, BigInt::ONE).unwrap();
    assert_eq!(Rational::try_from(too_big_num), Err(MathError::Overflow));
    let too_big_den =
        BigRational::new(BigInt::ONE, BigInt::from_i128(i128::MAX) + BigInt::ONE).unwrap();
    assert_eq!(Rational::try_from(&too_big_den), Err(MathError::Overflow));
    assert_eq!(
        (BigInt::from_i128(10).pow(40) / BigInt::from_i128(3)).to_string(),
        "3333333333333333333333333333333333333333"
    );
    assert_eq!(
        BigInt::from_i128(10).pow(40) % BigInt::from_i128(3),
        BigInt::ONE
    );
}

#[test]
#[should_panic(expected = "big rational division failed")]
fn bigrational_operator_panics_on_zero_divisor() {
    let _ = br(1, 2) / BigRational::ZERO;
}
