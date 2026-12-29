//! Dynamic-size vectors and matrices with checked shapes.

use crate::{MathError, Ring, Zero};

fn mismatch(operation: &'static str) -> MathError {
    MathError::Domain {
        operation,
        detail: "dimension mismatch",
    }
}

/// A heap-backed vector with a run-time length.
///
/// # Purpose
///
/// Represents an element of `T^n` when `n` is known only at run time.
/// Use [`crate::Vector`] when the length is known at compile time.
///
/// # Errors
///
/// Methods that combine two vectors return
/// `Err(MathError::Domain { operation, detail: "dimension mismatch" })`
/// when the lengths differ. Scalar overflow behavior follows `T` (for
/// example, `Rational` panics on overflow, as documented on that type).
///
/// # Complexity
///
/// Addition, subtraction, and scaling take `O(n)` time and `O(n)` space.
/// `dot` takes `O(n)` time and `O(1)` extra space. `get` and `len` are
/// `O(1)`.
///
/// # Examples
///
/// ```
/// use tusi::{DVector, Rational};
///
/// let i = Rational::from_integer;
/// let a = DVector::from_vec(vec![i(1), i(2), i(3)]);
/// let b = DVector::from_vec(vec![i(4), i(5), i(6)]);
/// assert_eq!(a.dot(&b), Ok(i(32)));
/// assert!(a.try_add(&DVector::from_vec(vec![i(1)])).is_err());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DVector<T> {
    data: Vec<T>,
}

impl<T> DVector<T> {
    /// Creates a vector from a `Vec`.
    ///
    /// Cost: `O(1)` (moves the buffer).
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::DVector;
    ///
    /// let v = DVector::from_vec(vec![1_i32, 2, 3]);
    /// assert_eq!(v.len(), 3);
    /// ```
    pub fn from_vec(data: Vec<T>) -> Self {
        Self { data }
    }

    /// Returns the number of entries. Cost: `O(1)`.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns `true` for a vector with no entries. Cost: `O(1)`.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Returns a reference to the entry at `index`, or `None`.
    ///
    /// Cost: `O(1)`. This method does not panic.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::DVector;
    ///
    /// let v = DVector::from_vec(vec![10_i32, 20]);
    /// assert_eq!(v.get(0), Some(&10));
    /// assert_eq!(v.get(5), None);
    /// ```
    pub fn get(&self, index: usize) -> Option<&T> {
        self.data.get(index)
    }

    /// Returns the entries as a slice. Cost: `O(1)`.
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }
}

impl<T: Zero + Clone> DVector<T> {
    /// Returns a vector of `len` zeros.
    ///
    /// Cost: `O(len)` time and space.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DVector, Rational};
    ///
    /// let z = DVector::<Rational>::zeros(2);
    /// assert_eq!(z.as_slice(), &[Rational::ZERO, Rational::ZERO]);
    /// ```
    pub fn zeros(len: usize) -> Self {
        Self {
            data: vec![T::zero(); len],
        }
    }
}

impl<T: Ring + Copy> DVector<T> {
    /// Returns the dot product of two vectors of equal length.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] with `operation: "DVector::dot"` when
    /// the lengths differ.
    ///
    /// # Complexity
    ///
    /// `O(n)` time, `O(1)` extra space.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DVector, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let a = DVector::from_vec(vec![i(1), i(2)]);
    /// let b = DVector::from_vec(vec![i(3), i(4)]);
    /// assert_eq!(a.dot(&b), Ok(i(11)));
    /// ```
    pub fn dot(&self, rhs: &Self) -> Result<T, MathError> {
        if self.len() != rhs.len() {
            return Err(mismatch("DVector::dot"));
        }
        let mut acc = T::zero();
        for i in 0..self.len() {
            acc = acc + self.data[i] * rhs.data[i];
        }
        Ok(acc)
    }

    /// Adds two vectors of equal length.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] with `operation: "DVector::try_add"`
    /// when the lengths differ.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DVector, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let a = DVector::from_vec(vec![i(1), i(2)]);
    /// let b = DVector::from_vec(vec![i(10), i(20)]);
    /// assert_eq!(a.try_add(&b), Ok(DVector::from_vec(vec![i(11), i(22)])));
    /// ```
    pub fn try_add(&self, rhs: &Self) -> Result<Self, MathError> {
        if self.len() != rhs.len() {
            return Err(mismatch("DVector::try_add"));
        }
        let data = (0..self.len())
            .map(|i| self.data[i] + rhs.data[i])
            .collect();
        Ok(Self { data })
    }

    /// Subtracts two vectors of equal length.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] with `operation: "DVector::try_sub"`
    /// when the lengths differ.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DVector, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let a = DVector::from_vec(vec![i(5), i(7)]);
    /// let b = DVector::from_vec(vec![i(2), i(3)]);
    /// assert_eq!(a.try_sub(&b), Ok(DVector::from_vec(vec![i(3), i(4)])));
    /// ```
    pub fn try_sub(&self, rhs: &Self) -> Result<Self, MathError> {
        if self.len() != rhs.len() {
            return Err(mismatch("DVector::try_sub"));
        }
        let data = (0..self.len())
            .map(|i| self.data[i] - rhs.data[i])
            .collect();
        Ok(Self { data })
    }

    /// Multiplies every entry by `scalar`.
    ///
    /// Cost: `O(n)`. This method cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DVector, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let v = DVector::from_vec(vec![i(1), i(2)]);
    /// assert_eq!(v.scale(i(3)), DVector::from_vec(vec![i(3), i(6)]));
    /// ```
    pub fn scale(&self, scalar: T) -> Self {
        let data = self.data.iter().map(|&x| x * scalar).collect();
        Self { data }
    }
}

/// A heap-backed row-major matrix with run-time shape.
///
/// # Purpose
///
/// Represents an element of `T^(rows x cols)` when the shape is known only
/// at run time. Use [`crate::Matrix`] when the shape is known at compile
/// time.
///
/// # Invariant
///
/// `data().len() == rows() * cols()`.
///
/// # Errors
///
/// - [`DMatrix::from_row_major`] returns [`MathError::Domain`] when the
///   data length differs from `rows * cols`, and [`MathError::Overflow`]
///   when `rows * cols` overflows `usize`.
/// - `try_add`, `try_sub`, `try_mul`, and `try_mul_vector` return
///   `MathError::Domain` with the operation name on a shape mismatch.
///
/// # Complexity
///
/// Matrix multiplication is `O(r c c2)` time and `O(r c2)` space. Addition
/// and transpose are `O(r c)`. `get`, `rows`, `cols`, and `data` are `O(1)`.
///
/// # Examples
///
/// ```
/// use tusi::{DMatrix, DVector, Rational};
///
/// let i = Rational::from_integer;
/// let a = DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3), i(4)]).unwrap();
/// assert_eq!(a.rows(), 2);
/// assert_eq!(a.cols(), 2);
/// assert_eq!(a.get(1, 0), Some(&i(3)));
///
/// let v = DVector::from_vec(vec![i(5), i(6)]);
/// assert_eq!(a.try_mul_vector(&v), Ok(DVector::from_vec(vec![i(17), i(39)])));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DMatrix<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

impl<T: Zero + Clone> DMatrix<T> {
    /// Returns a `rows x cols` matrix of zeros.
    ///
    /// # Panics
    ///
    /// Panics when `rows * cols` overflows `usize` or the allocation fails.
    /// Use [`DMatrix::from_row_major`] with checked input when the shape
    /// comes from untrusted data.
    ///
    /// Cost: `O(rows * cols)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DMatrix, Rational};
    ///
    /// let z = DMatrix::<Rational>::zeros(2, 3);
    /// assert_eq!((z.rows(), z.cols()), (2, 3));
    /// assert!(z.data().iter().all(tusi::Zero::is_zero));
    /// ```
    pub fn zeros(rows: usize, cols: usize) -> Self {
        let total = rows.checked_mul(cols).expect("matrix size overflow");
        Self {
            rows,
            cols,
            data: vec![T::zero(); total],
        }
    }
}

impl<T: Zero + crate::One + Clone> DMatrix<T> {
    /// Returns the `n x n` identity matrix.
    ///
    /// # Panics
    ///
    /// Panics when `n * n` overflows `usize` or the allocation fails.
    ///
    /// Cost: `O(n^2)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DMatrix, Rational};
    ///
    /// let i = DMatrix::<Rational>::identity(2);
    /// assert_eq!(i.get(0, 0), Some(&Rational::ONE));
    /// assert_eq!(i.get(0, 1), Some(&Rational::ZERO));
    /// ```
    pub fn identity(n: usize) -> Self {
        let mut m = Self::zeros(n, n);
        for k in 0..n {
            m.data[k * n + k] = T::one();
        }
        m
    }
}

impl<T: Ring + Copy> DMatrix<T> {
    /// Creates a row-major matrix from `rows`, `cols`, and `data`.
    ///
    /// # Errors
    ///
    /// - [`MathError::Overflow`] when `rows * cols` overflows `usize`.
    /// - [`MathError::Domain`] with `operation: "DMatrix::from_row_major"`
    ///   when `data.len() != rows * cols`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DMatrix, MathError, Rational};
    ///
    /// let i = Rational::from_integer;
    /// assert!(DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3)]).is_err());
    /// let m = DMatrix::from_row_major(1, 3, vec![i(1), i(2), i(3)]).unwrap();
    /// assert_eq!(m.get(0, 2), Some(&i(3)));
    /// ```
    pub fn from_row_major(rows: usize, cols: usize, data: Vec<T>) -> Result<Self, MathError> {
        let total = rows.checked_mul(cols).ok_or(MathError::Overflow)?;
        if data.len() != total {
            return Err(MathError::Domain {
                operation: "DMatrix::from_row_major",
                detail: "data length does not match rows * cols",
            });
        }
        Ok(Self { rows, cols, data })
    }

    /// Returns the number of rows. Cost: `O(1)`.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Returns the number of columns. Cost: `O(1)`.
    pub fn cols(&self) -> usize {
        self.cols
    }

    /// Returns a reference to the entry at `(row, col)`, or `None`.
    ///
    /// Cost: `O(1)`. This method does not panic.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DMatrix, Rational};
    ///
    /// let m = DMatrix::from_row_major(2, 2, vec![
    ///     Rational::ZERO, Rational::ONE, Rational::ONE, Rational::ZERO,
    /// ]).unwrap();
    /// assert_eq!(m.get(0, 1), Some(&Rational::ONE));
    /// assert_eq!(m.get(2, 0), None);
    /// ```
    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < self.rows && col < self.cols {
            self.data.get(row * self.cols + col)
        } else {
            None
        }
    }

    /// Returns the row-major entries as a slice.
    ///
    /// Cost: `O(1)`.
    pub fn data(&self) -> &[T] {
        &self.data
    }

    /// Returns the transpose, a `cols x rows` matrix.
    ///
    /// # Complexity
    ///
    /// `O(rows * cols)` time and space.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DMatrix, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let m = DMatrix::from_row_major(2, 3, vec![i(1), i(2), i(3), i(4), i(5), i(6)]).unwrap();
    /// let t = m.transpose();
    /// assert_eq!((t.rows(), t.cols()), (3, 2));
    /// assert_eq!(t.get(2, 1), Some(&i(6)));
    /// assert_eq!(t.transpose(), m);
    /// ```
    pub fn transpose(&self) -> Self {
        let mut data = Vec::with_capacity(self.data.len());
        for c in 0..self.cols {
            for r in 0..self.rows {
                data.push(self.data[r * self.cols + c]);
            }
        }
        Self {
            rows: self.cols,
            cols: self.rows,
            data,
        }
    }

    /// Adds two matrices of the same shape.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] with `operation: "DMatrix::try_add"`
    /// when the shapes differ.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DMatrix, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let a = DMatrix::from_row_major(1, 2, vec![i(1), i(2)]).unwrap();
    /// let b = DMatrix::from_row_major(1, 2, vec![i(3), i(4)]).unwrap();
    /// assert_eq!(a.try_add(&b), Ok(DMatrix::from_row_major(1, 2, vec![i(4), i(6)]).unwrap()));
    /// assert!(a.try_add(&DMatrix::zeros(2, 1)).is_err());
    /// ```
    pub fn try_add(&self, rhs: &Self) -> Result<Self, MathError> {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            return Err(mismatch("DMatrix::try_add"));
        }
        let data = self
            .data
            .iter()
            .zip(rhs.data.iter())
            .map(|(&a, &b)| a + b)
            .collect();
        Ok(Self {
            rows: self.rows,
            cols: self.cols,
            data,
        })
    }

    /// Subtracts two matrices of the same shape.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] with `operation: "DMatrix::try_sub"`
    /// when the shapes differ.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DMatrix, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let a = DMatrix::from_row_major(1, 2, vec![i(4), i(6)]).unwrap();
    /// let b = DMatrix::from_row_major(1, 2, vec![i(3), i(4)]).unwrap();
    /// assert_eq!(a.try_sub(&b), Ok(DMatrix::from_row_major(1, 2, vec![i(1), i(2)]).unwrap()));
    /// ```
    pub fn try_sub(&self, rhs: &Self) -> Result<Self, MathError> {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            return Err(mismatch("DMatrix::try_sub"));
        }
        let data = self
            .data
            .iter()
            .zip(rhs.data.iter())
            .map(|(&a, &b)| a - b)
            .collect();
        Ok(Self {
            rows: self.rows,
            cols: self.cols,
            data,
        })
    }

    /// Multiplies an `r x c` matrix by a `c x c2` matrix.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] with `operation: "DMatrix::try_mul"`
    /// when `self.cols != rhs.rows`.
    ///
    /// # Complexity
    ///
    /// `O(r c c2)` time and `O(r c2)` space. The loop order is `i`, `k`, `j`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DMatrix, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let a = DMatrix::from_row_major(1, 2, vec![i(1), i(2)]).unwrap();
    /// let b = DMatrix::from_row_major(2, 2, vec![i(3), i(4), i(5), i(6)]).unwrap();
    /// let c = a.try_mul(&b).unwrap();
    /// assert_eq!(c.data(), &[i(13), i(16)]);
    /// ```
    pub fn try_mul(&self, rhs: &Self) -> Result<Self, MathError> {
        if self.cols != rhs.rows {
            return Err(mismatch("DMatrix::try_mul"));
        }
        let rows = self.rows;
        let inner = self.cols;
        let cols = rhs.cols;
        let mut data = vec![T::zero(); rows * cols];
        for i in 0..rows {
            for k in 0..inner {
                let aik = self.data[i * inner + k];
                for j in 0..cols {
                    data[i * cols + j] = data[i * cols + j] + aik * rhs.data[k * cols + j];
                }
            }
        }
        Ok(Self { rows, cols, data })
    }

    /// Multiplies an `r x c` matrix by a vector of length `c`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] with `operation: "DMatrix::try_mul_vector"`
    /// when `self.cols != vector.len()`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{DMatrix, DVector, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let a = DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3), i(4)]).unwrap();
    /// let v = DVector::from_vec(vec![i(5), i(6)]);
    /// let w = a.try_mul_vector(&v).unwrap();
    /// assert_eq!(w.as_slice(), &[i(17), i(39)]);
    /// ```
    pub fn try_mul_vector(&self, rhs: &DVector<T>) -> Result<DVector<T>, MathError> {
        if self.cols != rhs.len() {
            return Err(mismatch("DMatrix::try_mul_vector"));
        }
        let mut data = Vec::with_capacity(self.rows);
        for i in 0..self.rows {
            let mut acc = T::zero();
            for j in 0..self.cols {
                acc = acc + self.data[i * self.cols + j] * rhs.data[j];
            }
            data.push(acc);
        }
        Ok(DVector { data })
    }
}
