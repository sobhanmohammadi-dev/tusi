# Design specification: vectors and matrices (v0.2.0)

- Status: Approved for implementation in v0.2.0
- Date: 2026-12-29
- Stage: 2 (Core Mathematical Structures)

## 1. Purpose and scope

This module adds static-size vectors and matrices over scalar types that
implement the Tusi algebra traits:

- `Vector<T, N>`: an `N`-element vector stored inline in `[T; N]`.
- `Matrix<T, R, C>`: an `R` by `C` matrix stored inline in `[[T; C]; R]`.

Both types are generic over `T`, so they work with exact types such as
`Rational` and with any future ring or field.

## 2. Mathematical definitions

- A vector over a ring `T` is an element of `T^N`. Addition is componentwise.
  Scalar multiplication is componentwise. The dot product is
  `sum_i a_i * b_i`.
- A matrix over `T` is an element of `T^(R x C)`. Addition is componentwise.
  Matrix multiplication is `(A * B)[i][j] = sum_k A[i][k] * B[k][j]` for
  `A: R x C` and `B: C x C2`.
- The identity matrix `I_n` has ones on the diagonal and zeros elsewhere.
- The trace is the sum of the diagonal entries.
- The determinant is defined for 2x2 and 3x3 matrices by the Leibniz
  expansion:
  - `det([[a, b], [c, d]]) = ad - bc`
  - `det([[a, b, c], [d, e, f], [g, h, i]]) = a(ei - fh) - b(di - fg) + c(dh - eg)`

## 3. Assumptions and contracts

- Dimensions are part of the type. A dimension error cannot occur at run
  time for addition, matrix multiplication, or matrix-vector
  multiplication.
- Indexing through `get` returns `Option<&T>`. The `Index` operator panics on
  an out-of-range index, as Rust index expressions conventionally do.
- Entry access by index is publicly available as `get(row, col)`; the
  internal arrays are private.
- Constructor `Vector::new([T; N])` and `Matrix::new([[T; C]; R])` take the
  storage directly.
- Algebraic laws hold for `T: Ring`; checked error behavior follows `T`.

## 4. Public API design

`tusi::linear::Vector<T, N>`:

- `new(data)`, `zero()`, `basis(index) -> Option<Self>`
- `get(index) -> Option<&T>`, `as_slice() -> &[T]`
- `dot(other) -> T`
- `Add`, `Sub`, `Neg`, `Mul<T>` (scalar scaling), `Index<usize>`

`tusi::linear::Matrix<T, R, C>`:

- `new(data)`, `zero()`, `get(row, col) -> Option<&T>`, `as_rows()`
- `identity()` for square matrices `Matrix<T, N, N>`
- `transpose() -> Matrix<T, C, R>`
- `trace() -> T` for square matrices
- `determinant() -> T` for `2x2` and `3x3`
- `Add`, `Sub`, `Mul<Matrix<T, C, C2>>`, `Mul<Vector<T, C>>`, `Mul<T>` (scaling)
- `Index<(usize, usize)>` and `Index<usize>` (row)

## 5. Complexity

| Operation | Time | Space |
| --- | --- | --- |
| Vector add, sub, scale | `O(N)` | `O(N)` |
| Dot product | `O(N)` | `O(1)` |
| Matrix add, sub, scale | `O(R C)` | `O(R C)` |
| Matrix multiply `R x C` by `C x C2` | `O(R C C2)` | `O(R C2)` |
| Matrix-vector multiply | `O(R C)` | `O(R)` |
| Transpose | `O(R C)` | `O(R C)` |
| Trace | `O(N)` | `O(1)` |
| 2x2 and 3x3 determinant | `O(1)` | `O(1)` |

The implementation uses the straightforward triple loop for matrix
multiplication in row order (`i`, `k`, `j`) so the inner loop reads and
writes contiguous memory. No blocking or Strassen algorithm is used at
this size.

## 6. Error semantics

- Dimension mismatches are rejected at compile time by the const generic
  dimensions.
- `get`, `basis`, and `as_slice` return `Option` or lists of valid indices.
- Arithmetic follows the scalar type. For `Rational`, operator overflow and
  division by zero panic; callers that need `Result` use the `Rational`
  checked methods directly.
- `determinant` is not provided for sizes other than 2x2 and 3x3 in this
  release. A general algorithm is planned for v0.4.0 (linear algebra domain).

## 7. Numerical semantics

Exact when `T` is exact. No floating-point assumptions are in the library
code. Matrix operations use `T::zero()` as the accumulator, so a future
approximate scalar type must supply its own `Zero`.

## 8. Memory strategy

Inline arrays, no heap allocation, no `unsafe`. `Vector<T, N>` is `N * size_of::<T>()`
bytes. `Matrix<T, R, C>` is `R * C * size_of::<T>()`. Both are `Copy` and
`Eq` when `T` is.

## 9. Dependencies and layout

No dependencies. Module layout:

```text
src/number/mod.rs      re-exports Rational and Complex
src/number/rational.rs
src/number/complex.rs
src/linear/mod.rs      Vector and Matrix
```

## 10. Testing strategy

- Vector: addition, subtraction, negation, scaling, dot product, basis
  vectors, indexing, zero.
- Matrix: addition, multiplication (including non-square), identity as the
  multiplicative identity, associativity of multiplication for 3x3,
  distributivity, transpose properties, trace, 2x2 and 3x3 determinants,
  matrix-vector multiplication.
- Exact tests over `Rational` and `Complex<Rational>`, and ring-only tests
  over `Wrapping<i64>`.
- Deterministic pseudo-random inputs (a small linear congruential generator
  in the test file) to test laws over many values without an added
  dependency.

## 11. Benchmarks

`benches/baseline.rs` (no harness, no dependency) measures:

- `Rational` addition, multiplication, division, and normalization.
- `Complex<Rational>` multiplication and division.
- `Matrix<Rational, 4, 4>` multiply, `Matrix<Rational, 8, 8>` multiply.
- `Vector<Rational, 16>` dot product.
- `Matrix<Rational, 2, 2>` determinant.

The raw output is archived under `archives/benchmarks/` with the
environment and commit hash. One optimization iteration is attempted only
if the baseline shows a clear dominant cost.

## 12. Known limitations and alternatives

- **Dynamic-size vectors and matrices:** deferred. The const generic types
  cover the exact, compile-time-known shapes of this stage. Dynamic shapes
  need runtime dimension errors and belong with the numerical backend in
  v0.3.0. Rejected for v0.2.0 to keep the error model and API focused.
- **LU decomposition and general determinant:** deferred to the linear
  algebra domain (v0.4.0). The 2x2 and 3x3 formulas are exact and complete
  for those sizes.
- **Inverse matrix:** deferred. Requires a general determinant or a
  division-capable field and partial pivoting for approximate bases.
- **Column-major storage:** rejected; row-major matches the natural array
  nesting in Rust and the `i, k, j` loop order.
