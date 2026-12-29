//! Conformance tests for dynamic-size vectors and matrices.

use tusi::{DMatrix, DVector, MathError, Matrix, Rational, Vector};

fn i(n: i128) -> Rational {
    Rational::from_integer(n)
}

fn dim_err(operation: &'static str) -> MathError {
    MathError::Domain {
        operation,
        detail: "dimension mismatch",
    }
}

#[test]
fn dvector_basics() {
    let a = DVector::from_vec(vec![i(1), i(2), i(3)]);
    let b = DVector::from_vec(vec![i(4), i(5), i(6)]);
    assert_eq!(a.len(), 3);
    assert!(!a.is_empty());
    assert_eq!(a.get(0), Some(&i(1)));
    assert_eq!(a.get(3), None);
    assert_eq!(a.as_slice(), &[i(1), i(2), i(3)]);
    assert_eq!(a.dot(&b), Ok(i(32)));
    assert_eq!(a.try_add(&b), Ok(DVector::from_vec(vec![i(5), i(7), i(9)])));
    assert_eq!(b.try_sub(&a), Ok(DVector::from_vec(vec![i(3), i(3), i(3)])));
    assert_eq!(a.scale(i(2)), DVector::from_vec(vec![i(2), i(4), i(6)]));
    assert_eq!(
        DVector::<Rational>::zeros(2),
        DVector::from_vec(vec![i(0), i(0)])
    );

    let empty = DVector::<Rational>::from_vec(vec![]);
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.dot(&empty), Ok(Rational::ZERO));
    assert_eq!(empty.try_add(&empty), Ok(empty.clone()));
}

#[test]
fn dvector_dimension_mismatch_errors() {
    let a = DVector::from_vec(vec![i(1), i(2)]);
    let b = DVector::from_vec(vec![i(1)]);
    assert_eq!(a.dot(&b), Err(dim_err("DVector::dot")));
    assert_eq!(a.try_add(&b), Err(dim_err("DVector::try_add")));
    assert_eq!(a.try_sub(&b), Err(dim_err("DVector::try_sub")));
}

#[test]
fn dmatrix_construction_and_accessors() {
    let m = DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3), i(4)]).unwrap();
    assert_eq!(m.rows(), 2);
    assert_eq!(m.cols(), 2);
    assert_eq!(m.get(0, 0), Some(&i(1)));
    assert_eq!(m.get(1, 1), Some(&i(4)));
    assert_eq!(m.get(2, 0), None);
    assert_eq!(m.get(0, 2), None);
    assert_eq!(m.data(), &[i(1), i(2), i(3), i(4)]);

    assert_eq!(
        DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3)]),
        Err(MathError::Domain {
            operation: "DMatrix::from_row_major",
            detail: "data length does not match rows * cols"
        })
    );
    assert_eq!(
        DMatrix::<Rational>::from_row_major(usize::MAX, 2, vec![]),
        Err(MathError::Overflow)
    );

    let z = DMatrix::<Rational>::zeros(2, 3);
    assert_eq!((z.rows(), z.cols()), (2, 3));
    assert_eq!(z.data().len(), 6);
    assert!(z.data().iter().all(tusi::Zero::is_zero));

    let identity = DMatrix::<Rational>::identity(3);
    assert_eq!((identity.rows(), identity.cols()), (3, 3));
    for r in 0..3 {
        for c in 0..3 {
            let expected = if r == c { i(1) } else { i(0) };
            assert_eq!(identity.get(r, c), Some(&expected));
        }
    }
    let empty = DMatrix::<Rational>::zeros(0, 3);
    assert_eq!(empty.data().len(), 0);
    assert_eq!(empty.get(0, 0), None);
    assert_eq!(empty.transpose(), DMatrix::<Rational>::zeros(3, 0));
}

#[test]
fn dmatrix_arithmetic_and_shapes() {
    let a = DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3), i(4)]).unwrap();
    let b = DMatrix::from_row_major(2, 2, vec![i(0), i(1), i(1), i(0)]).unwrap();
    assert_eq!(
        a.try_add(&b),
        Ok(DMatrix::from_row_major(2, 2, vec![i(1), i(3), i(4), i(4)]).unwrap())
    );
    assert_eq!(
        b.try_sub(&b),
        Ok(DMatrix::from_row_major(2, 2, vec![i(0), i(0), i(0), i(0)]).unwrap())
    );
    assert_eq!(
        a.try_mul(&b),
        Ok(DMatrix::from_row_major(2, 2, vec![i(2), i(1), i(4), i(3)]).unwrap())
    );
    assert_eq!(a.transpose().transpose(), a);

    // Non-square multiply.
    let m = DMatrix::from_row_major(2, 3, vec![i(1), i(2), i(3), i(4), i(5), i(6)]).unwrap();
    let n = DMatrix::from_row_major(3, 1, vec![i(7), i(8), i(9)]).unwrap();
    let p = m.try_mul(&n).unwrap();
    assert_eq!((p.rows(), p.cols()), (2, 1));
    assert_eq!(p.data(), &[i(50), i(122)]);

    let v = DVector::from_vec(vec![i(7), i(8), i(9)]);
    let w = m.try_mul_vector(&v).unwrap();
    assert_eq!(w, DVector::from_vec(vec![i(50), i(122)]));

    // Mismatch errors carry the operation name.
    let wrong = DMatrix::<Rational>::zeros(3, 2);
    assert_eq!(a.try_add(&wrong), Err(dim_err("DMatrix::try_add")));
    assert_eq!(a.try_sub(&wrong), Err(dim_err("DMatrix::try_sub")));
    assert_eq!(a.try_mul(&wrong), Err(dim_err("DMatrix::try_mul")));
    // A valid non-square product is not an error: 2x2 times 2x3 gives 2x3.
    assert_eq!(a.try_mul(&m).map(|p| (p.rows(), p.cols())), Ok((2, 3)));
    assert_eq!(
        a.try_mul_vector(&DVector::from_vec(vec![i(1)])),
        Err(dim_err("DMatrix::try_mul_vector"))
    );
}

#[test]
fn dynamic_matches_static_types() {
    let a_static = Matrix::new([[i(1), i(2)], [i(3), i(4)]]);
    let b_static = Matrix::new([[i(5), i(6)], [i(7), i(8)]]);
    let v_static = Vector::new([i(9), i(10)]);

    let a = DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3), i(4)]).unwrap();
    let b = DMatrix::from_row_major(2, 2, vec![i(5), i(6), i(7), i(8)]).unwrap();
    let v = DVector::from_vec(vec![i(9), i(10)]);

    let product = a.try_mul(&b).unwrap();
    let expected = a_static * b_static;
    assert_eq!(
        product.data(),
        expected
            .as_rows()
            .iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>()
    );

    let mv = a.try_mul_vector(&v).unwrap();
    let expected_v = a_static * v_static;
    assert_eq!(mv.as_slice(), expected_v.as_slice());
}

#[test]
fn dynamic_laws_with_wrapping_ring() {
    use core::num::Wrapping;
    let a = DMatrix::from_row_major(
        2,
        2,
        vec![Wrapping(i64::MAX), Wrapping(1), Wrapping(0), Wrapping(2)],
    )
    .unwrap();
    let b = DMatrix::from_row_major(
        2,
        2,
        vec![Wrapping(2), Wrapping(0), Wrapping(1), Wrapping(i64::MIN)],
    )
    .unwrap();
    let identity = DMatrix::<Wrapping<i64>>::identity(2);
    assert_eq!(a.try_mul(&identity), Ok(a.clone()));
    assert_eq!(identity.try_mul(&b), Ok(b.clone()));
    let zero = DMatrix::<Wrapping<i64>>::zeros(2, 2);
    assert_eq!(a.try_add(&zero), Ok(a.clone()));
    assert_eq!(a.try_sub(&a), Ok(zero));
}
