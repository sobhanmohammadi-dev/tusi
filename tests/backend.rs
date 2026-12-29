//! Conformance tests for the CPU backend trait layer.

use core::num::Wrapping;

use tusi::{CpuBackend, DMatrix, DVector, MathError, Rational, ScalarBackend, Zero};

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
fn scalar_backend_matches_dynamic_operations() {
    let backend = ScalarBackend;
    let a = DMatrix::from_row_major(2, 3, vec![i(1), i(2), i(3), i(4), i(5), i(6)]).unwrap();
    let b = DMatrix::from_row_major(3, 2, vec![i(7), i(8), i(9), i(10), i(11), i(12)]).unwrap();
    let v = DVector::from_vec(vec![i(7), i(8), i(9)]);

    assert_eq!(
        backend.matrix_multiply(&a, &b).unwrap(),
        a.try_mul(&b).unwrap()
    );
    assert_eq!(
        backend.matrix_vector(&a, &v).unwrap(),
        a.try_mul_vector(&v).unwrap()
    );

    let left = DVector::from_vec(vec![i(1), i(2), i(3)]);
    let right = DVector::from_vec(vec![i(4), i(5), i(6)]);
    assert_eq!(
        backend.dot(left.as_slice(), right.as_slice()).unwrap(),
        left.dot(&right).unwrap()
    );
    assert_eq!(
        backend
            .vector_add(left.as_slice(), right.as_slice())
            .unwrap()
            .as_slice(),
        left.try_add(&right).unwrap().as_slice()
    );
}

#[test]
fn scalar_backend_handles_empty_shapes() {
    let backend = ScalarBackend;
    assert_eq!(
        backend.dot(&[] as &[Rational], &[]).unwrap(),
        Rational::ZERO
    );

    let a = DMatrix::<Rational>::from_row_major(2, 0, vec![]).unwrap();
    let b = DMatrix::<Rational>::from_row_major(0, 3, vec![]).unwrap();
    let product = backend.matrix_multiply(&a, &b).unwrap();
    assert_eq!((product.rows(), product.cols()), (2, 3));
    assert!(product.data().iter().all(Zero::is_zero));

    let zero_cols = DMatrix::<Rational>::zeros(0, 3);
    let v = DVector::from_vec(vec![i(1), i(2), i(3)]);
    let result = backend.matrix_vector(&zero_cols, &v).unwrap();
    assert!(result.is_empty());
}

#[test]
fn scalar_backend_shape_errors() {
    let backend = ScalarBackend;
    assert_eq!(
        backend.dot(&[i(1)], &[i(1), i(2)]),
        Err(dim_err("CpuBackend::dot"))
    );
    assert_eq!(
        backend.vector_add(&[i(1)], &[i(1), i(2)]),
        Err(dim_err("CpuBackend::vector_add"))
    );
    let a = DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3), i(4)]).unwrap();
    let wrong_matrix = DMatrix::<Rational>::zeros(3, 2);
    assert_eq!(
        backend.matrix_multiply(&a, &wrong_matrix),
        Err(dim_err("CpuBackend::matrix_multiply"))
    );
    assert_eq!(
        backend.matrix_vector(&a, &DVector::from_vec(vec![i(1)])),
        Err(dim_err("CpuBackend::matrix_vector"))
    );
}

#[test]
fn scalar_backend_works_with_wrapping_ring() {
    let backend = ScalarBackend;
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
    assert_eq!(
        backend.matrix_multiply(&a, &b).unwrap(),
        a.try_mul(&b).unwrap()
    );
    let v = DVector::from_vec(vec![Wrapping(i64::MAX), Wrapping(1)]);
    assert_eq!(
        backend.matrix_vector(&a, &v).unwrap(),
        a.try_mul_vector(&v).unwrap()
    );
    assert_eq!(
        backend.dot(&[Wrapping(i64::MAX)], &[Wrapping(2)]).unwrap(),
        Wrapping(i64::MAX) * Wrapping(2)
    );
}
