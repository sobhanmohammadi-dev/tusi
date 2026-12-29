//! Property-based tests with proptest for numeric and dynamic linear types.

use proptest::prelude::*;

use tusi::numeric::Interval;
use tusi::{DMatrix, DVector, Rational, Zero};

fn rational_strategy() -> impl Strategy<Value = Rational> {
    (-1000_i128..=1000, 1_i128..=100)
        .prop_map(|(n, d)| Rational::new(n, d).expect("valid rational"))
}

fn interval_strategy(lo: f64, hi: f64) -> impl Strategy<Value = Interval> {
    (lo..hi, lo..hi).prop_map(|(a, b)| {
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        Interval::new(a, b).expect("valid interval")
    })
}

fn matrix_strategy(n: usize) -> impl Strategy<Value = DMatrix<Rational>> {
    prop::collection::vec(rational_strategy(), n * n)
        .prop_map(move |data| DMatrix::from_row_major(n, n, data).expect("correct length"))
}

proptest! {
    #[test]
    fn rational_addition_is_commutative_and_associative(
        a in rational_strategy(),
        b in rational_strategy(),
        c in rational_strategy(),
    ) {
        prop_assert_eq!(a + b, b + a);
        prop_assert_eq!((a + b) + c, a + (b + c));
        prop_assert_eq!(a * (b + c), a * b + a * c);
        if !b.is_zero() {
            let q = a / b;
            prop_assert_eq!(q * b, a);
        }
    }

    #[test]
    fn interval_add_encloses_midpoints(
        a in interval_strategy(-1e6, 1e6),
        b in interval_strategy(-1e6, 1e6),
    ) {
        let sum = a.checked_add(b).unwrap();
        let x = a.midpoint();
        let y = b.midpoint();
        prop_assert!(sum.lo() <= x + y);
        prop_assert!(sum.hi() >= x + y);
        prop_assert!(sum.lo() <= a.lo() + b.lo());
        prop_assert!(sum.hi() >= a.hi() + b.hi());
        prop_assert_eq!(sum.width() >= 0.0, true);
    }

    #[test]
    fn interval_mul_encloses_corners(
        a in interval_strategy(-1e6, 1e6),
        b in interval_strategy(-1e6, 1e6),
    ) {
        let prod = a.checked_mul(b).unwrap();
        for &x in &[a.lo(), a.hi(), a.midpoint()] {
            for &y in &[b.lo(), b.hi(), b.midpoint()] {
                let exact_rounded = x * y;
                prop_assert!(prod.lo() <= exact_rounded);
                prop_assert!(prod.hi() >= exact_rounded);
            }
        }
    }

    #[test]
    fn interval_div_encloses_corners(
        a in interval_strategy(-1e3, 1e3),
        b in interval_strategy(1e-3, 1e3),
    ) {
        let quot = a.checked_div(b).unwrap();
        for &x in &[a.lo(), a.hi(), a.midpoint()] {
            for &y in &[b.lo(), b.hi(), b.midpoint()] {
                let value = x / y;
                prop_assert!(quot.lo() <= value);
                prop_assert!(quot.hi() >= value);
            }
        }
    }

    #[test]
    fn interval_sub_encloses_differences(
        a in interval_strategy(-1e6, 1e6),
        b in interval_strategy(-1e6, 1e6),
    ) {
        let diff = a.checked_sub(b).unwrap();
        let x = a.midpoint();
        let y = b.midpoint();
        prop_assert!(diff.lo() <= x - y);
        prop_assert!(diff.hi() >= x - y);
    }

    #[test]
    fn dynamic_matrix_identity_and_associativity(
        n in 1_usize..=3,
        a in matrix_strategy(3),
        b in matrix_strategy(3),
        c in matrix_strategy(3),
    ) {
        let a = small_square(&a, n);
        let b = small_square(&b, n);
        let c = small_square(&c, n);
        let identity = DMatrix::<Rational>::identity(n);
        prop_assert_eq!(a.try_mul(&identity).unwrap(), a.clone());
        prop_assert_eq!(identity.try_mul(&a).unwrap(), a.clone());
        let left = a.try_mul(&b).unwrap().try_mul(&c).unwrap();
        let right = a.try_mul(&b.try_mul(&c).unwrap()).unwrap();
        prop_assert_eq!(left, right);
        prop_assert_eq!(a.transpose().transpose(), a);
    }

    #[test]
    fn dynamic_vector_dot_and_add(
        data in prop::collection::vec(rational_strategy(), 1..=8),
        other in prop::collection::vec(rational_strategy(), 1..=8),
    ) {
        let a = DVector::from_vec(data);
        let b = DVector::from_vec(other);
        prop_assert_eq!(a.try_add(&b).is_ok(), a.len() == b.len());
        if a.len() == b.len() {
            prop_assert_eq!(a.dot(&b).unwrap(), b.dot(&a).unwrap());
            let sum = a.try_add(&b).unwrap();
            let diff = sum.try_sub(&b).unwrap();
            prop_assert_eq!(diff, a);
        }
    }
}

fn small_square(m: &DMatrix<Rational>, n: usize) -> DMatrix<Rational> {
    let mut data = Vec::with_capacity(n * n);
    for r in 0..n {
        for c in 0..n {
            data.push(*m.get(r, c).expect("in range"));
        }
    }
    DMatrix::from_row_major(n, n, data).expect("correct length")
}
