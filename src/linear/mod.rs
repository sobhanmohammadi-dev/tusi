//! Static-size vectors and matrices over ring scalars.
//!
//! The types in this module store their entries inline in arrays:
//!
//! - [`Vector<T, N>`] is an element of `T^N`.
//! - [`Matrix<T, R, C>`] is an element of `T^(R x C)`.
//!
//! Dimensions are const generic parameters, so a dimension mismatch is a
//! compile error. Storage needs no heap allocation and no `unsafe` code.
//!
//! # Scalar bounds
//!
//! Linear algebra operations need a small set of scalar operations:
//!
//! - addition is used for addition and dot products, so the scalar must
//!   implement `Add`;
//! - accumulation from zero needs [`Zero`], which [`Ring`] provides;
//! - multiplication needs `Mul`, which [`Ring`] provides;
//! - determinants need subtraction, which [`Ring`] provides.
//!
//! Most operations therefore require `T: Ring + Copy`. This works with
//! [`crate::Rational`], [`crate::Complex`]`<Rational>`, and
//! `core::num::Wrapping<i64>`.
//!
//! # Numerical behavior
//!
//! Operations are exact when `T` is exact. Overflow behavior follows `T`:
//! for [`crate::Rational`], an overflow panics, as documented on that type.
//!
//! # Examples
//!
//! ```
//! use tusi::{Matrix, Rational, Vector};
//!
//! let i = Rational::from_integer;
//! let a = Matrix::new([[i(2), i(1)], [i(1), i(3)]]);
//! let v = Vector::new([i(5), i(6)]);
//! let w = a * v;
//! assert_eq!(w, Vector::new([i(16), i(23)]));
//! assert_eq!(a.determinant(), i(5));
//! ```

mod dynamic;

pub use dynamic::{DMatrix, DVector};

use core::ops::{Add, Index, Mul, Neg, Sub};

use crate::{One, Ring, Zero};

/// A static-size vector with `N` entries.
///
/// # Purpose
///
/// Represents an element of `T^N`. The entries are stored in `[T; N]`.
///
/// # Operations
///
/// - componentwise `Add`, `Sub`, and `Neg`;
/// - `Mul<T>` and [`Vector::scale`] for scalar multiplication;
/// - [`Vector::dot`] for the dot product;
/// - [`Vector::zero`] and [`Vector::basis`] constructors.
///
/// # Complexity
///
/// Every operation is `O(N)` except `new`, `get`, `as_slice`, and `Index`,
/// which are `O(1)`. Memory is `N * size_of::<T>()` bytes, inline.
///
/// # Errors and panics
///
/// The indexed `Index` operator panics for an out-of-range index.
/// [`Vector::get`] returns `Option` and does not panic. Arithmetic panics
/// only if the scalar type's operators panic.
///
/// # Examples
///
/// ```
/// use tusi::{Rational, Vector};
///
/// let i = Rational::from_integer;
/// let a = Vector::new([i(1), i(2), i(3)]);
/// let b = Vector::new([i(4), i(5), i(6)]);
/// assert_eq!(a.dot(&b), i(32));
/// assert_eq!(a + b, Vector::new([i(5), i(7), i(9)]));
/// assert_eq!(a.scale(i(2)), Vector::new([i(2), i(4), i(6)]));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Vector<T, const N: usize> {
    data: [T; N],
}

impl<T, const N: usize> Vector<T, N> {
    /// Creates a vector from an array of entries.
    ///
    /// # Parameters
    ///
    /// - `data`: the entries in index order.
    ///
    /// # Returns
    ///
    /// The vector with entry `i` equal to `data[i]`. Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Vector;
    ///
    /// let v = Vector::new([1_i32, 2, 3]);
    /// assert_eq!(v.get(0), Some(&1));
    /// assert_eq!(v.get(3), None);
    /// ```
    pub const fn new(data: [T; N]) -> Self {
        Self { data }
    }

    /// Returns the entries as a slice.
    ///
    /// Cost: `O(1)`.
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    /// Returns a reference to the entry at `index`, or `None`.
    ///
    /// Cost: `O(1)`. This method does not panic.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Vector;
    ///
    /// let v = Vector::new([10_i32, 20]);
    /// assert_eq!(v.get(1), Some(&20));
    /// assert_eq!(v.get(2), None);
    /// ```
    pub fn get(&self, index: usize) -> Option<&T> {
        self.data.get(index)
    }
}

impl<T: Zero + Copy, const N: usize> Vector<T, N> {
    /// Returns the zero vector.
    ///
    /// # Behavior
    ///
    /// Every entry is `T::zero()`. Cost: `O(N)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use core::num::Wrapping;
    /// use tusi::{Vector, Zero};
    ///
    /// let z = Vector::<Wrapping<i64>, 3>::zero();
    /// assert!(z.as_slice().iter().all(Zero::is_zero));
    /// ```
    pub fn zero() -> Self {
        Self {
            data: [T::zero(); N],
        }
    }
}

impl<T: Zero + One + Copy, const N: usize> Vector<T, N> {
    /// Returns the `index`-th standard basis vector, or `None` when
    /// `index >= N`.
    ///
    /// # Behavior
    ///
    /// The result has `T::one()` at position `index` and `T::zero()`
    /// elsewhere. Cost: `O(N)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Rational, Vector};
    ///
    /// let e1 = Vector::<Rational, 3>::basis(1).unwrap();
    /// assert_eq!(e1, Vector::new([Rational::ZERO, Rational::ONE, Rational::ZERO]));
    /// assert_eq!(Vector::<Rational, 3>::basis(3), None);
    /// ```
    pub fn basis(index: usize) -> Option<Self> {
        if index >= N {
            return None;
        }
        let mut data = [T::zero(); N];
        data[index] = T::one();
        Some(Self { data })
    }
}

impl<T: Ring + Copy, const N: usize> Vector<T, N> {
    /// Returns the dot product `sum_i self[i] * other[i]`.
    ///
    /// # Complexity
    ///
    /// `O(N)` scalar multiplications and `O(N)` additions; `O(1)` extra
    /// space. Uses `T::zero()` as the initial accumulator.
    ///
    /// # Numerical behavior
    ///
    /// Exact when `T` is exact. Overflow behavior follows `T`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Rational, Vector};
    ///
    /// let i = Rational::from_integer;
    /// let a = Vector::new([i(1), i(2)]);
    /// let b = Vector::new([i(3), i(4)]);
    /// assert_eq!(a.dot(&b), i(11));
    /// ```
    pub fn dot(&self, other: &Self) -> T {
        let mut acc = T::zero();
        for i in 0..N {
            acc = acc + self.data[i] * other.data[i];
        }
        acc
    }
}

impl<T: Mul<Output = T> + Copy, const N: usize> Vector<T, N> {
    /// Multiplies every entry by `scalar`.
    ///
    /// # Complexity
    ///
    /// `O(N)` scalar multiplications; `O(N)` inline storage.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Rational, Vector};
    ///
    /// let v = Vector::new([Rational::from_integer(1), Rational::from_integer(2)]);
    /// assert_eq!(v.scale(Rational::new(1, 2).unwrap()), Vector::new([Rational::new(1, 2).unwrap(), Rational::ONE]));
    /// ```
    pub fn scale(self, scalar: T) -> Self {
        Self {
            data: core::array::from_fn(|i| self.data[i] * scalar),
        }
    }
}

impl<T: Add<Output = T> + Copy, const N: usize> Add for Vector<T, N> {
    type Output = Self;

    /// Adds two vectors componentwise.
    fn add(self, rhs: Self) -> Self {
        Self {
            data: core::array::from_fn(|i| self.data[i] + rhs.data[i]),
        }
    }
}

impl<T: Sub<Output = T> + Copy, const N: usize> Sub for Vector<T, N> {
    type Output = Self;

    /// Subtracts two vectors componentwise.
    fn sub(self, rhs: Self) -> Self {
        Self {
            data: core::array::from_fn(|i| self.data[i] - rhs.data[i]),
        }
    }
}

impl<T: Neg<Output = T> + Copy, const N: usize> Neg for Vector<T, N> {
    type Output = Self;

    /// Negates every entry.
    fn neg(self) -> Self {
        Self {
            data: core::array::from_fn(|i| -self.data[i]),
        }
    }
}

impl<T: Mul<Output = T> + Copy, const N: usize> Mul<T> for Vector<T, N> {
    type Output = Self;

    /// Multiplies the vector by a scalar (same as [`Vector::scale`]).
    fn mul(self, rhs: T) -> Self {
        self.scale(rhs)
    }
}

impl<T, const N: usize> Index<usize> for Vector<T, N> {
    type Output = T;

    /// Returns the entry at `index`.
    ///
    /// # Panics
    ///
    /// Panics when `index >= N`, as array indexing does.
    fn index(&self, index: usize) -> &T {
        &self.data[index]
    }
}

/// A static-size matrix with `R` rows and `C` columns.
///
/// # Purpose
///
/// Represents an element of `T^(R x C)` in row-major order. The entries are
/// stored in `[[T; C]; R]`.
///
/// # Operations
///
/// - componentwise `Add` and `Sub`;
/// - `Mul` for matrix multiplication (`R x C` by `C x C2`), matrix-vector
///   multiplication, and scalar scaling;
/// - [`Matrix::identity`], [`Matrix::transpose`], [`Matrix::trace`] for
///   square matrices;
/// - [`Matrix::determinant`] for 2x2 and 3x3 matrices.
///
/// # Complexity
///
/// Matrix multiplication is `O(R C C2)` time and `O(R C2)` space. Addition
/// and transpose are `O(R C)`. Trace and determinant are `O(N)` and `O(1)`
/// for the supported sizes. All storage is inline.
///
/// # Errors and panics
///
/// Dimensions are part of the type, so dimension errors do not occur at run
/// time. `Index` panics for an out-of-range row, column, or position; use
/// [`Matrix::get`] for a non-panicking lookup. Arithmetic panics only if
/// the scalar type's operators panic.
///
/// # Examples
///
/// ```
/// use tusi::{Matrix, Rational};
///
/// let i = Rational::from_integer;
/// let a = Matrix::new([[i(1), i(2)], [i(3), i(4)]]);
/// let b = Matrix::new([[i(0), i(1)], [i(1), i(0)]]);
/// assert_eq!(a * b, Matrix::new([[i(2), i(1)], [i(4), i(3)]]));
/// assert_eq!(a.transpose(), Matrix::new([[i(1), i(3)], [i(2), i(4)]]));
/// assert_eq!(Matrix::<Rational, 2, 2>::identity(), Matrix::new([[i(1), i(0)], [i(0), i(1)]]));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Matrix<T, const R: usize, const C: usize> {
    data: [[T; C]; R],
}

impl<T, const R: usize, const C: usize> Matrix<T, R, C> {
    /// Creates a matrix from a row-major array of rows.
    ///
    /// # Parameters
    ///
    /// - `data`: `R` rows, each an array of `C` entries.
    ///
    /// # Returns
    ///
    /// The matrix with entry `(r, c)` equal to `data[r][c]`. Cost: `O(1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Matrix;
    ///
    /// let m = Matrix::new([[1_i32, 2], [3, 4]]);
    /// assert_eq!(m.get(1, 0), Some(&3));
    /// assert_eq!(m.get(2, 0), None);
    /// ```
    pub const fn new(data: [[T; C]; R]) -> Self {
        Self { data }
    }

    /// Returns the rows as an array of row arrays.
    ///
    /// Cost: `O(1)`.
    pub fn as_rows(&self) -> &[[T; C]; R] {
        &self.data
    }

    /// Returns a reference to the entry at `(row, col)`, or `None`.
    ///
    /// Cost: `O(1)`. This method does not panic.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Matrix;
    ///
    /// let m = Matrix::new([[1_i32, 2], [3, 4]]);
    /// assert_eq!(m.get(0, 1), Some(&2));
    /// assert_eq!(m.get(0, 2), None);
    /// ```
    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        self.data.get(row).and_then(|r| r.get(col))
    }
}

impl<T: Zero + Copy, const R: usize, const C: usize> Matrix<T, R, C> {
    /// Returns the zero matrix.
    ///
    /// # Behavior
    ///
    /// Every entry is `T::zero()`. Cost: `O(R C)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use core::num::Wrapping;
    /// use tusi::{Matrix, Zero};
    ///
    /// let z = Matrix::<Wrapping<i64>, 2, 3>::zero();
    /// assert!(z.as_rows().iter().flatten().all(Zero::is_zero));
    /// ```
    pub fn zero() -> Self {
        Self {
            data: [[T::zero(); C]; R],
        }
    }
}

impl<T: Copy, const R: usize, const C: usize> Matrix<T, R, C> {
    /// Returns the transpose, a `C x R` matrix.
    ///
    /// # Behavior
    ///
    /// `(A^T)[c][r] = A[r][c]`. The transpose of the transpose equals the
    /// original matrix. Cost: `O(R C)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::Matrix;
    ///
    /// let m = Matrix::new([[1_i32, 2, 3], [4, 5, 6]]);
    /// let t = m.transpose();
    /// assert_eq!(t.get(2, 1), Some(&6));
    /// assert_eq!(t.transpose(), m);
    /// ```
    pub fn transpose(&self) -> Matrix<T, C, R> {
        Matrix {
            data: core::array::from_fn(|c| core::array::from_fn(|r| self.data[r][c])),
        }
    }
}

impl<T: One + Zero + Copy, const N: usize> Matrix<T, N, N> {
    /// Returns the `N x N` identity matrix.
    ///
    /// # Behavior
    ///
    /// Entry `(i, i)` is `T::one()` and every other entry is `T::zero()`.
    /// Cost: `O(N^2)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use core::num::Wrapping;
    /// use tusi::Matrix;
    ///
    /// let i = Matrix::<Wrapping<i64>, 2, 2>::identity();
    /// assert_eq!(i.get(0, 0), Some(&Wrapping(1)));
    /// assert_eq!(i.get(0, 1), Some(&Wrapping(0)));
    /// ```
    pub fn identity() -> Self {
        let mut data = [[T::zero(); N]; N];
        for (i, row) in data.iter_mut().enumerate() {
            row[i] = T::one();
        }
        Self { data }
    }
}

impl<T: Ring + Copy, const N: usize> Matrix<T, N, N> {
    /// Returns the trace, the sum of the diagonal entries.
    ///
    /// # Complexity
    ///
    /// `O(N)` additions.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Matrix, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let m = Matrix::new([[i(1), i(2)], [i(3), i(4)]]);
    /// assert_eq!(m.trace(), i(5));
    /// ```
    pub fn trace(&self) -> T {
        let mut acc = T::zero();
        for (i, row) in self.data.iter().enumerate() {
            acc = acc + row[i];
        }
        acc
    }
}

impl<T: Ring + Copy> Matrix<T, 2, 2> {
    /// Returns the determinant `ad - bc` of a 2x2 matrix
    /// `[[a, b], [c, d]]`.
    ///
    /// # Complexity
    ///
    /// Constant time, constant space.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Matrix, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let m = Matrix::new([[i(1), i(2)], [i(3), i(4)]]);
    /// assert_eq!(m.determinant(), i(-2));
    /// ```
    pub fn determinant(&self) -> T {
        self.data[0][0] * self.data[1][1] - self.data[0][1] * self.data[1][0]
    }
}

impl<T: Ring + Copy> Matrix<T, 3, 3> {
    /// Returns the determinant of a 3x3 matrix by the Leibniz expansion.
    ///
    /// # Mathematical definition
    ///
    /// For `A = [[a, b, c], [d, e, f], [g, h, i]]`:
    /// `det(A) = a(ei - fh) - b(di - fg) + c(dh - eg)`.
    ///
    /// # Complexity
    ///
    /// Constant time (9 scalar multiplications, 5 additions and
    /// subtractions), constant space.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Matrix, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let m = Matrix::new([[i(2), i(0), i(1)], [i(1), i(3), i(2)], [i(1), i(1), i(4)]]);
    /// assert_eq!(m.determinant(), i(18));
    /// let singular = Matrix::new([[i(1), i(2), i(3)], [i(4), i(5), i(6)], [i(7), i(8), i(9)]]);
    /// assert_eq!(singular.determinant(), Rational::ZERO);
    /// ```
    pub fn determinant(&self) -> T {
        let a = self.data[0][0];
        let b = self.data[0][1];
        let c = self.data[0][2];
        let d = self.data[1][0];
        let e = self.data[1][1];
        let f = self.data[1][2];
        let g = self.data[2][0];
        let h = self.data[2][1];
        let i = self.data[2][2];
        a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
    }
}

impl<T: Add<Output = T> + Copy, const R: usize, const C: usize> Add for Matrix<T, R, C> {
    type Output = Self;

    /// Adds two matrices componentwise.
    fn add(self, rhs: Self) -> Self {
        Self {
            data: core::array::from_fn(|r| {
                core::array::from_fn(|c| self.data[r][c] + rhs.data[r][c])
            }),
        }
    }
}

impl<T: Sub<Output = T> + Copy, const R: usize, const C: usize> Sub for Matrix<T, R, C> {
    type Output = Self;

    /// Subtracts two matrices componentwise.
    fn sub(self, rhs: Self) -> Self {
        Self {
            data: core::array::from_fn(|r| {
                core::array::from_fn(|c| self.data[r][c] - rhs.data[r][c])
            }),
        }
    }
}

impl<T: Mul<Output = T> + Copy, const R: usize, const C: usize> Mul<T> for Matrix<T, R, C> {
    type Output = Self;

    /// Multiplies every entry by a scalar.
    fn mul(self, rhs: T) -> Self {
        Self {
            data: core::array::from_fn(|r| core::array::from_fn(|c| self.data[r][c] * rhs)),
        }
    }
}

impl<T: Ring + Copy, const R: usize, const C: usize, const C2: usize> Mul<Matrix<T, C, C2>>
    for Matrix<T, R, C>
{
    type Output = Matrix<T, R, C2>;

    /// Multiplies an `R x C` matrix by a `C x C2` matrix.
    ///
    /// # Mathematical definition
    ///
    /// `(AB)[i][j] = sum_k A[i][k] * B[k][j]`.
    ///
    /// # Complexity
    ///
    /// `O(R C C2)` scalar multiplications and additions; `O(R C2)` inline
    /// result storage. The loop order is `i`, `k`, `j` so the inner loop
    /// visits rows of `B` and the result row in contiguous order.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Matrix, Rational};
    ///
    /// let i = Rational::from_integer;
    /// let a = Matrix::new([[i(1), i(2)]]);
    /// let b = Matrix::new([[i(3), i(4)], [i(5), i(6)]]);
    /// assert_eq!(a * b, Matrix::new([[i(13), i(16)]]));
    /// ```
    fn mul(self, rhs: Matrix<T, C, C2>) -> Self::Output {
        Matrix {
            data: core::array::from_fn(|i| {
                core::array::from_fn(|j| {
                    let mut acc = T::zero();
                    for k in 0..C {
                        acc = acc + self.data[i][k] * rhs.data[k][j];
                    }
                    acc
                })
            }),
        }
    }
}

impl<T: Ring + Copy, const R: usize, const C: usize> Mul<Vector<T, C>> for Matrix<T, R, C> {
    type Output = Vector<T, R>;

    /// Multiplies an `R x C` matrix by a `C`-element vector.
    ///
    /// # Mathematical definition
    ///
    /// `(A v)[i] = sum_j A[i][j] * v[j]`.
    ///
    /// # Complexity
    ///
    /// `O(R C)` scalar multiplications and additions; `O(R)` result storage.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{Matrix, Rational, Vector};
    ///
    /// let i = Rational::from_integer;
    /// let a = Matrix::new([[i(1), i(2)], [i(3), i(4)]]);
    /// let v = Vector::new([i(5), i(6)]);
    /// assert_eq!(a * v, Vector::new([i(17), i(39)]));
    /// ```
    fn mul(self, rhs: Vector<T, C>) -> Self::Output {
        Vector {
            data: core::array::from_fn(|i| {
                let mut acc = T::zero();
                for j in 0..C {
                    acc = acc + self.data[i][j] * rhs.data[j];
                }
                acc
            }),
        }
    }
}

impl<T, const R: usize, const C: usize> Index<(usize, usize)> for Matrix<T, R, C> {
    type Output = T;

    /// Returns the entry at `(row, col)`.
    ///
    /// # Panics
    ///
    /// Panics when `row >= R` or `col >= C`.
    fn index(&self, index: (usize, usize)) -> &T {
        &self.data[index.0][index.1]
    }
}

impl<T, const R: usize, const C: usize> Index<usize> for Matrix<T, R, C> {
    type Output = [T; C];

    /// Returns the row at `row`.
    ///
    /// # Panics
    ///
    /// Panics when `row >= R`.
    fn index(&self, row: usize) -> &[T; C] {
        &self.data[row]
    }
}
