//! CPU execution backend trait layer.
//!
//! # Purpose
//!
//! Defines the primitive operations that a CPU backend provides to the
//! linear algebra layer. [`ScalarBackend`] is the portable reference
//! implementation. Later SIMD and parallel backends implement the same
//! trait for the scalar types they support.
//!
//! # Design
//!
//! The scalar type is a trait parameter [`CpuBackend<T>`], not a generic
//! method parameter, so a backend can implement the trait for one scalar
//! type without unstable specialization. Backend selection is static.
//!
//! # Errors
//!
//! Every method checks lengths and shapes before arithmetic and returns
//! [`MathError::Domain`] with `detail: "dimension mismatch"` on mismatch.
//! Arithmetic overflow behavior follows the scalar type `T`.
//!
//! # Examples
//!
//! ```
//! use tusi::{CpuBackend, DMatrix, Rational, ScalarBackend};
//!
//! let backend = ScalarBackend;
//! let i = Rational::from_integer;
//! let a = DMatrix::from_row_major(1, 2, vec![i(1), i(2)]).unwrap();
//! let b = DMatrix::from_row_major(2, 2, vec![i(3), i(4), i(5), i(6)]).unwrap();
//! let c = backend.matrix_multiply(&a, &b).unwrap();
//! assert_eq!(c.data(), &[i(13), i(16)]);
//! ```

use crate::{DMatrix, DVector, MathError, Ring};

fn mismatch(operation: &'static str) -> MathError {
    MathError::Domain {
        operation,
        detail: "dimension mismatch",
    }
}

/// Primitive CPU operations for a scalar type `T`.
///
/// # Purpose
///
/// Gives linear algebra algorithms a backend boundary. `T` is constrained by
/// [`Ring`] and `Copy`, matching the existing scalar bounds of the linear
/// types.
///
/// # Contracts
///
/// - Every method returns [`MathError::Domain`] with
///   `detail: "dimension mismatch"` when lengths or shapes do not agree.
/// - Results are exact when `T` has exact arithmetic; overflow behavior
///   follows `T`.
/// - The trait is implemented by [`ScalarBackend`] for every compatible
///   `T`.
///
/// # Examples
///
/// ```
/// use tusi::{CpuBackend, Rational, ScalarBackend};
///
/// let backend = ScalarBackend;
/// let i = Rational::from_integer;
/// let dot = backend.dot(&[i(1), i(2)], &[i(3), i(4)]).unwrap();
/// assert_eq!(dot, i(11));
/// ```
pub trait CpuBackend<T: Ring + Copy> {
    /// Returns the dot product `sum_i a[i] * b[i]`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] when `a.len() != b.len()`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{CpuBackend, Rational, ScalarBackend};
    ///
    /// let i = Rational::from_integer;
    /// assert_eq!(
    ///     ScalarBackend.dot(&[i(1), i(2)], &[i(3), i(4)]).unwrap(),
    ///     i(11)
    /// );
    /// ```
    fn dot(&self, a: &[T], b: &[T]) -> Result<T, MathError>;

    /// Adds two equal-length slices componentwise.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] when `a.len() != b.len()`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{CpuBackend, Rational, ScalarBackend};
    ///
    /// let i = Rational::from_integer;
    /// assert_eq!(
    ///     ScalarBackend.vector_add(&[i(1), i(2)], &[i(3), i(4)]).unwrap(),
    ///     vec![i(4), i(6)]
    /// );
    /// ```
    fn vector_add(&self, a: &[T], b: &[T]) -> Result<Vec<T>, MathError>;

    /// Multiplies two matrices with matching inner dimensions.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] when `a.cols() != b.rows()`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{CpuBackend, DMatrix, Rational, ScalarBackend};
    ///
    /// let i = Rational::from_integer;
    /// let a = DMatrix::from_row_major(1, 2, vec![i(1), i(2)]).unwrap();
    /// let b = DMatrix::from_row_major(2, 1, vec![i(3), i(4)]).unwrap();
    /// let c = ScalarBackend.matrix_multiply(&a, &b).unwrap();
    /// assert_eq!(c.data(), &[i(11)]);
    /// ```
    fn matrix_multiply(&self, a: &DMatrix<T>, b: &DMatrix<T>) -> Result<DMatrix<T>, MathError>;

    /// Multiplies a matrix by a vector of matching inner dimension.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] when `a.cols() != v.len()`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{CpuBackend, DMatrix, DVector, Rational, ScalarBackend};
    ///
    /// let i = Rational::from_integer;
    /// let a = DMatrix::from_row_major(1, 2, vec![i(1), i(2)]).unwrap();
    /// let v = DVector::from_vec(vec![i(3), i(4)]);
    /// let w = ScalarBackend.matrix_vector(&a, &v).unwrap();
    /// assert_eq!(w.as_slice(), &[i(11)]);
    /// ```
    fn matrix_vector(&self, a: &DMatrix<T>, v: &DVector<T>) -> Result<DVector<T>, MathError>;
}

/// Portable scalar reference backend.
///
/// # Purpose
///
/// Implements [`CpuBackend<T>`] with ordinary loops for every
/// `T: Ring + Copy`. It is the correctness reference for later SIMD and
/// parallel backends.
///
/// # Examples
///
/// ```
/// use tusi::{CpuBackend, Rational, ScalarBackend};
///
/// let i = Rational::from_integer;
/// let backend = ScalarBackend;
/// assert_eq!(backend.dot(&[i(2), i(3)], &[i(4), i(5)]).unwrap(), i(23));
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct ScalarBackend;

impl<T: Ring + Copy> CpuBackend<T> for ScalarBackend {
    fn dot(&self, a: &[T], b: &[T]) -> Result<T, MathError> {
        if a.len() != b.len() {
            return Err(mismatch("CpuBackend::dot"));
        }
        let mut acc = T::zero();
        for i in 0..a.len() {
            acc = acc + a[i] * b[i];
        }
        Ok(acc)
    }

    fn vector_add(&self, a: &[T], b: &[T]) -> Result<Vec<T>, MathError> {
        if a.len() != b.len() {
            return Err(mismatch("CpuBackend::vector_add"));
        }
        Ok(a.iter().zip(b.iter()).map(|(&x, &y)| x + y).collect())
    }

    fn matrix_multiply(&self, a: &DMatrix<T>, b: &DMatrix<T>) -> Result<DMatrix<T>, MathError> {
        if a.cols() != b.rows() {
            return Err(mismatch("CpuBackend::matrix_multiply"));
        }
        let rows = a.rows();
        let inner = a.cols();
        let cols = b.cols();
        let mut data = vec![T::zero(); rows * cols];
        for i in 0..rows {
            for k in 0..inner {
                let aik = a.data()[i * inner + k];
                for j in 0..cols {
                    data[i * cols + j] = data[i * cols + j] + aik * b.data()[k * cols + j];
                }
            }
        }
        DMatrix::from_row_major(rows, cols, data)
            .map_err(|_| mismatch("CpuBackend::matrix_multiply"))
    }

    fn matrix_vector(&self, a: &DMatrix<T>, v: &DVector<T>) -> Result<DVector<T>, MathError> {
        if a.cols() != v.len() {
            return Err(mismatch("CpuBackend::matrix_vector"));
        }
        let mut data = Vec::with_capacity(a.rows());
        for i in 0..a.rows() {
            let mut acc = T::zero();
            for j in 0..a.cols() {
                acc = acc + a.data()[i * a.cols() + j] * v.as_slice()[j];
            }
            data.push(acc);
        }
        Ok(DVector::from_vec(data))
    }
}
