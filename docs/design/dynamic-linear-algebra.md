# Design specification: dynamic-size vectors and matrices (v0.3.0)

- Status: Approved for implementation in v0.3.0
- Date: 2026-12-29
- Stage: 3 (Computational Infrastructure)

## 1. Purpose and scope

v0.2.0 added static types `Vector<T, N>` and `Matrix<T, R, C>` whose shapes
are known at compile time (ADR-0005). This release adds heap-backed types
whose shapes are known only at run time:

- `DVector<T>`: a vector with a run-time length.
- `DMatrix<T>`: a row-major matrix with run-time rows and columns.

## 2. Contracts

`DVector<T>`:

- `from_vec(data)` stores any length, including 0.
- `len()`, `is_empty()`, `get(i) -> Option<&T>`, `as_slice() -> &[T]`.
- `zeros(len)` needs `T: Zero + Clone`.
- `try_add`, `try_sub`, `dot` return
  `Err(MathError::Domain { operation, detail: "dimension mismatch" })` when
  lengths differ.
- `scale(scalar)` keeps the length and cannot fail.

`DMatrix<T>`:

- `from_row_major(rows, cols, data)` returns
  `Err(MathError::Domain { operation: "DMatrix::from_row_major", detail: "data length does not match rows * cols" })`
  when `data.len() != rows * cols`. `rows * cols` overflow returns
  `MathError::Overflow`.
- `zeros(rows, cols)`, `identity(n)`, `rows()`, `cols()`, `get(r, c)`,
  `data() -> &[T]`.
- `transpose()` swaps shape and data.
- `try_add`, `try_sub` require equal shapes; `try_mul` requires
  `self.cols == rhs.rows`; `try_mul_vector` requires
  `self.cols == v.len`. On mismatch they return `MathError::Domain` with
  the operation name.
- Multiplication is the standard row-column sum; row-major storage and the
  `i, k, j` loop order keep the inner loop contiguous.

## 3. Error semantics

| Condition | Result |
| --- | --- |
| Length or shape mismatch | `MathError::Domain { operation, detail }` |
| `rows * cols` overflow | `MathError::Overflow` |
| Scalar overflow (for example `Rational`) | Panics through the scalar operator, as documented on `Rational` |

Operators are not implemented for the dynamic types, because operators
cannot return `Result`. The checked methods are the public API.

## 4. Complexity

| Operation | Time | Space |
| --- | --- | --- |
| Construction from `Vec` | `O(1)` (move) | `O(n)` |
| `zeros` | `O(n)` | `O(n)` |
| Vector add, sub, scale | `O(n)` | `O(n)` |
| Dot product | `O(n)` | `O(1)` |
| Matrix add, sub | `O(r c)` | `O(r c)` |
| Matrix transpose | `O(r c)` | `O(r c)` |
| Matrix multiply | `O(r c c2)` | `O(r c2)` |
| Matrix-vector multiply | `O(r c)` | `O(r)` |

## 5. Invariants

- `DMatrix::data().len() == rows * cols`.
- No index operation can panic: `get` returns `Option`.
- `DMatrix::identity(n)` has ones on the diagonal and zeros elsewhere.

## 6. Dependencies and layout

- No dependency. Uses `Vec<T>` from the standard library.
- Code lives in `src/linear/dynamic.rs` and is re-exported from
  `tusi::linear` and the crate root.

## 7. Testing strategy

- Shape validation errors for all checked operations.
- Agreement with static `Vector` and `Matrix` for the same inputs.
- Identity, associativity, and transpose laws over `Rational` with a
  deterministic generator and `proptest`.
- Empty vectors and matrices (0 length, 0 rows, 0 columns where valid).
- Multiplication of non-square shapes and mismatched shapes.

## 8. Known limitations

- Scalar errors follow the scalar type (`Rational` panics on overflow).
- No determinant, inverse, or slicing in this release. Those belong to the
  linear algebra domain in v0.5.0.
- No `serde` support yet.

## 9. Alternatives

- **Reuse the static types with `Vec` storage:** rejected; separate names
  and checked methods make the runtime error model explicit.
- **Operators returning `Result`:** not possible in Rust without a custom
  operator trait; checked methods are clearer.
- **Column-major storage:** rejected for consistency with the static
  `Matrix` and with the row-wise inner loop.
