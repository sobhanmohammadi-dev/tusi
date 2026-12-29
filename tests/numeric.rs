//! Conformance tests for the numeric infrastructure: Float, Interval, and
//! PrecisionPolicy.

use tusi::numeric::{ErrorBound, Float, Interval, PrecisionPolicy, next_down, next_up};
use tusi::{ApproximateScalar, MathError};

fn f(x: f64) -> Float {
    Float::new(x).expect("finite float")
}

#[test]
fn float_construction_rejects_nan_and_infinity() {
    assert_eq!(
        Float::new(f64::NAN),
        Err(MathError::Domain {
            operation: "Float::new",
            detail: "NaN is not allowed"
        })
    );
    assert_eq!(
        Float::new(f64::INFINITY),
        Err(MathError::Domain {
            operation: "Float::new",
            detail: "infinite value is not allowed"
        })
    );
    assert_eq!(
        Float::new(f64::NEG_INFINITY),
        Err(MathError::Domain {
            operation: "Float::new",
            detail: "infinite value is not allowed"
        })
    );
    assert!(Float::new(-0.0).is_ok());
    assert!(Float::new(f64::MIN_POSITIVE).is_ok());
    assert!(Float::new(5e-324).is_ok());
    assert_eq!(Float::ZERO, f(0.0));
    assert_eq!(Float::ONE, f(1.0));
    assert_eq!(f(2.5).to_f64(), 2.5);
}

#[test]
fn float_basic_predicates() {
    assert!(f(0.0).is_zero());
    assert!(f(-0.0).is_zero());
    assert!(!f(1.0).is_zero());
    assert!(f(-2.0).is_negative());
    assert!(!f(-0.0).is_negative());
    assert!(!f(2.0).is_negative());
    assert_eq!(f(-3.5).abs(), f(3.5));
    assert_eq!(f(2.0).checked_neg(), Ok(f(-2.0)));
    assert_eq!(f(2.0).to_string(), "2");
    assert_eq!(f(-0.5).to_string(), "-0.5");
}

#[test]
fn float_checked_arithmetic() {
    let a = f(1.5);
    let b = f(0.25);
    assert_eq!(a.checked_add(b), Ok(f(1.75)));
    assert_eq!(a.checked_sub(b), Ok(f(1.25)));
    assert_eq!(a.checked_mul(b), Ok(f(0.375)));
    assert_eq!(a.checked_div(b), Ok(f(6.0)));
    assert_eq!(f(9.0).checked_sqrt(), Ok(f(3.0)));
    assert_eq!(f(0.0).checked_sqrt(), Ok(f(0.0)));
    assert!(matches!(
        f(-1.0).checked_sqrt(),
        Err(MathError::Domain { .. })
    ));
}

#[test]
fn float_division_by_zero_and_overflow() {
    let one = f(1.0);
    assert_eq!(one.checked_div(f(0.0)), Err(MathError::DivisionByZero));
    assert_eq!(one.checked_div(f(-0.0)), Err(MathError::DivisionByZero));
    let max = f(f64::MAX);
    assert_eq!(max.checked_add(max), Err(MathError::Overflow));
    assert_eq!(max.checked_mul(f(2.0)), Err(MathError::Overflow));
    assert_eq!(max.checked_sub(f(-f64::MAX)), Err(MathError::Overflow));
    assert_eq!(f(1e-308).checked_div(f(1e308)), Ok(f(0.0)));
    assert_eq!(f(1e308).checked_div(f(1e-308)), Err(MathError::Overflow));
}

#[test]
fn float_is_approximately_scalar_marker() {
    fn assert_marker<T: ApproximateScalar>() {}
    assert_marker::<Float>();
}

#[test]
fn float_parse_round_trip_and_errors() {
    assert_eq!("2.5".parse::<Float>(), Ok(f(2.5)));
    assert_eq!(" -0.25 ".parse::<Float>(), Ok(f(-0.25)));
    let err = "NaN".parse::<Float>().unwrap_err();
    assert!(err.to_string().contains("not NaN"));
    let err = "inf".parse::<Float>().unwrap_err();
    assert!(err.to_string().contains("finite"));
    let err = "abc".parse::<Float>().unwrap_err();
    assert!(err.to_string().contains("syntax"));
}

#[test]
fn next_up_and_next_down_values() {
    assert_eq!(next_up(1.0), 1.0 + f64::EPSILON);
    assert_eq!(next_down(1.0), 1.0 - f64::EPSILON / 2.0);
    assert_eq!(next_up(0.0), f64::from_bits(1));
    assert_eq!(next_up(-0.0), f64::from_bits(1));
    assert_eq!(next_down(0.0), -f64::from_bits(1));
    assert_eq!(next_down(-0.0), -f64::from_bits(1));
    assert_eq!(next_up(-1.0), -1.0 + f64::EPSILON / 2.0);
    assert_eq!(next_down(-1.0), -1.0 - f64::EPSILON);
    assert_eq!(next_up(f64::MAX), f64::INFINITY);
    assert_eq!(next_down(f64::MIN), f64::NEG_INFINITY);
    assert_eq!(next_up(f64::INFINITY), f64::INFINITY);
    assert_eq!(next_down(f64::NEG_INFINITY), f64::NEG_INFINITY);
    assert!(next_up(f64::NAN).is_nan());
    assert!(next_down(f64::NAN).is_nan());
    // Round trip on normal numbers.
    assert_eq!(next_down(next_up(3.25)), 3.25);
    assert_eq!(next_up(next_down(3.25)), 3.25);
}

#[test]
fn interval_validation_and_accessors() {
    assert_eq!(
        Interval::new(2.0, 1.0),
        Err(MathError::Domain {
            operation: "Interval::new",
            detail: "lower bound is greater than upper bound"
        })
    );
    assert!(matches!(
        Interval::new(f64::NAN, 1.0),
        Err(MathError::Domain { .. })
    ));
    assert_eq!(Interval::new(0.0, f64::INFINITY), Err(MathError::Overflow));
    let a = Interval::new(-1.0, 3.0).unwrap();
    assert_eq!(a.lo(), -1.0);
    assert_eq!(a.hi(), 3.0);
    assert_eq!(a.midpoint(), 1.0);
    assert_eq!(a.width(), 4.0);
    assert_eq!(a.to_string(), "[-1, 3]");
    assert!(a.contains(-1.0));
    assert!(a.contains(3.0));
    assert!(!a.contains(3.0001));
    assert!(!a.contains(f64::NAN));
    assert!(a.intersects(Interval::new(3.0, 4.0).unwrap()));
    assert!(!a.intersects(Interval::new(4.0, 5.0).unwrap()));
    let p = Interval::from_point(2.0).unwrap();
    assert_eq!((p.lo(), p.hi()), (2.0, 2.0));
    // Midpoint must not overflow for large endpoints.
    let wide = Interval::new(f64::MAX / 2.0, f64::MAX).unwrap();
    assert!(wide.midpoint().is_finite());
}

#[test]
fn interval_operations_enclosures() {
    let a = Interval::new(1.0, 2.0).unwrap();
    let b = Interval::new(3.0, 4.0).unwrap();

    let sum = a.checked_add(b).unwrap();
    assert!(sum.lo() <= 4.0 && sum.hi() >= 5.0);
    assert!(sum.contains(4.0) && sum.contains(5.0) && sum.contains(4.5));

    let diff = a.checked_sub(b).unwrap();
    assert!(diff.lo() <= -3.0 && diff.hi() >= -1.0);
    assert!(diff.contains(-2.0));

    let prod = a.checked_mul(Interval::new(-1.0, 2.0).unwrap()).unwrap();
    assert!(prod.lo() <= -2.0 && prod.hi() >= 4.0);

    let quot = a.checked_div(Interval::new(0.5, 2.0).unwrap()).unwrap();
    assert!(quot.lo() <= 0.5 && quot.hi() >= 4.0);

    let zero_width_point = Interval::from_point(1.0)
        .unwrap()
        .checked_add(Interval::from_point(2.0).unwrap())
        .unwrap();
    assert!(zero_width_point.lo() < 3.0 && zero_width_point.hi() > 3.0);
}

#[test]
fn interval_errors() {
    let a = Interval::new(1.0, 2.0).unwrap();
    let with_zero = Interval::new(-1.0, 1.0).unwrap();
    assert_eq!(a.checked_div(with_zero), Err(MathError::DivisionByZero));
    assert_eq!(
        a.checked_div(Interval::from_point(0.0).unwrap()),
        Err(MathError::DivisionByZero)
    );
    let big = Interval::from_point(f64::MAX).unwrap();
    assert_eq!(
        big.checked_mul(Interval::from_point(4.0).unwrap()),
        Err(MathError::Overflow)
    );
    assert_eq!(big.checked_add(big), Err(MathError::Overflow));
    let near_max = Interval::new(f64::MAX, f64::MAX).unwrap();
    // Widening f64::MAX by one step reaches infinity and must be reported.
    assert_eq!(
        Interval::from_point(f64::MAX - f64::MAX / 4.0)
            .unwrap()
            .checked_mul(Interval::from_point(1.5).unwrap()),
        Err(MathError::Overflow)
    );
    assert!(near_max.hi().is_finite());
}

#[test]
fn precision_policy_validation_and_comparison() {
    assert_eq!(PrecisionPolicy::default(), PrecisionPolicy::DEFAULT);
    assert_eq!(PrecisionPolicy::DEFAULT.relative_tolerance(), 1e-12);
    assert_eq!(PrecisionPolicy::DEFAULT.absolute_tolerance(), 0.0);

    for (rel, abs) in [
        (-1.0, 0.0),
        (0.0, -1.0),
        (f64::NAN, 0.0),
        (0.0, f64::NAN),
        (f64::INFINITY, 0.0),
        (0.0, f64::INFINITY),
        (1.5, 0.0),
    ] {
        assert!(
            matches!(
                PrecisionPolicy::new(rel, abs),
                Err(MathError::Domain { .. })
            ),
            "rel={rel}, abs={abs}"
        );
    }
    assert!(PrecisionPolicy::new(0.0, 0.0).is_ok());
    assert!(PrecisionPolicy::new(1.0, 0.0).is_ok());

    let p = PrecisionPolicy::new(1e-9, 1e-12).unwrap();
    assert!(p.approx_eq(0.0, -0.0));
    assert!(p.approx_eq(0.0, 1e-13));
    assert!(p.approx_eq(1.0, 1.0 + 1e-10));
    assert!(p.approx_eq(-1.0, -1.0 - 1e-10));
    assert!(!p.approx_eq(1.0, 1.001));
    assert!(!p.approx_eq(f64::NAN, f64::NAN));
    assert!(!p.approx_eq(f64::INFINITY, f64::INFINITY));
    assert!(!p.approx_eq(1.0, f64::NAN));
    let exact = PrecisionPolicy::new(0.0, 0.0).unwrap();
    assert!(exact.approx_eq(1.0, 1.0));
    assert!(!exact.approx_eq(1.0, next_up(1.0)));
}

#[test]
fn error_bound_validation_and_interval_conversion() {
    assert_eq!(ErrorBound::default(), ErrorBound::ZERO);
    assert!(ErrorBound::ZERO.is_zero());
    assert_eq!(ErrorBound::new(0.0).unwrap(), ErrorBound::ZERO);
    assert_eq!(ErrorBound::new(-0.0).unwrap(), ErrorBound::ZERO);
    assert_eq!(ErrorBound::new(0.5).unwrap().absolute(), 0.5);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1] {
        assert!(matches!(
            ErrorBound::new(bad),
            Err(MathError::Domain { .. })
        ));
    }

    let point = Interval::from_point(2.0).unwrap();
    assert_eq!(ErrorBound::from_interval(point).unwrap(), ErrorBound::ZERO);
    let interval = Interval::new(1.0, 4.0).unwrap();
    let bound = ErrorBound::from_interval(interval).unwrap();
    assert!(bound.absolute() >= 3.0);
    let wide = Interval::new(-f64::MAX, f64::MAX).unwrap();
    assert_eq!(ErrorBound::from_interval(wide), Err(MathError::Overflow));
    assert_eq!(ErrorBound::new(0.5).unwrap().to_string(), "error <= 0.5");
}

#[test]
fn error_bound_propagation_and_containment() {
    let a = ErrorBound::new(0.25).unwrap();
    let b = ErrorBound::new(0.5).unwrap();
    let sum = a.checked_add(b).unwrap();
    assert!(sum.absolute() >= 0.75);
    assert_eq!(
        ErrorBound::ZERO.checked_add(ErrorBound::ZERO).unwrap(),
        ErrorBound::ZERO
    );
    let huge = ErrorBound::new(f64::MAX).unwrap();
    assert_eq!(huge.checked_add(huge), Err(MathError::Overflow));

    let scaled = a.checked_mul_scalar(-2.0).unwrap();
    assert!(scaled.absolute() >= 0.5);
    assert_eq!(a.checked_mul_scalar(0.0).unwrap(), ErrorBound::ZERO);
    assert_eq!(
        ErrorBound::ZERO.checked_mul_scalar(f64::MAX).unwrap(),
        ErrorBound::ZERO
    );
    assert!(matches!(
        a.checked_mul_scalar(f64::INFINITY),
        Err(MathError::Domain { .. })
    ));
    assert_eq!(huge.checked_mul_scalar(2.0), Err(MathError::Overflow));

    let bound = ErrorBound::new(0.01).unwrap();
    assert!(bound.contains(1.0, 1.0));
    assert!(bound.contains(1.005, 1.0));
    assert!(!bound.contains(1.02, 1.0));
    assert!(!bound.contains(f64::NAN, 1.0));
    assert!(!bound.contains(f64::INFINITY, f64::INFINITY));
    assert!(ErrorBound::ZERO.contains(0.0, -0.0));
    assert!(!ErrorBound::ZERO.contains(1.0, next_up(1.0)));
}
