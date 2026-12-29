# Design specification: Stage 3 completion (v0.3.1)

- Status: Approved for implementation in v0.3.1
- Date: 2026-12-29
- Stage: 3 (Computational Infrastructure), remaining items

## 1. Purpose and scope

v0.3.0 delivered the approximate numeric foundation and dynamic linear
types. This release completes Stage 3 with:

- `BigInt`: arbitrary-precision signed integers with no runtime dependency.
- `BigRational`: arbitrary-precision exact rationals with `Field`.
- Checked conversions between `BigInt`/`BigRational` and
  `i128`/`Rational`.
- `ErrorBound`: an absolute numerical error bound for reporting.
- `CpuBackend<T>` and `ScalarBackend`: a CPU backend trait layer that future
  SIMD and parallel backends can implement.
- Repeated benchmark sampling and external comparison (`num-rational`,
  `nalgebra`), plus a sparse-zero matrix multiply experiment.

## 2. Mathematical definitions

### `BigInt`

A signed integer `z` with unlimited magnitude, stored in sign-magnitude form.
Every integer is representable; arithmetic never overflows.

### `BigRational`

An exact rational `p/q` with `p, q` integers, `q != 0`, in canonical form:

1. `q > 0`;
2. `gcd(|p|, q) = 1` for `p != 0`;
3. `p = 0` implies `q = 1`.

`BigRational` is a field: addition, subtraction, multiplication, negation,
and division (except by zero) are exact and closed.

### `ErrorBound`

An upper bound `b >= 0` on the absolute error `|approx - exact|` of a finite
approximation. Values are finite `f64`; NaN, infinity, and negative values
are rejected. Operations round the bound upward with `next_up` so a
computed bound does not fall below the true bound through rounding.

### `CpuBackend<T>`

A trait for primitive CPU execution operations on a scalar type `T: Ring +
Copy`: dot product, vector addition, matrix multiplication, and
matrix-vector multiplication. `ScalarBackend` is the portable reference
implementation. Future SIMD and parallel backends implement the same trait.

## 3. Contracts and invariants

### `BigInt`

- Canonical representation: small values (fitting `i128`) are stored inline;
  larger values use little-endian base-`2^32` limbs with no leading zero
  limbs. Zero is non-negative with no limbs.
- Addition, subtraction, multiplication, and negation cannot fail.
- Division truncates toward zero; remainder has the sign of the dividend.
- `checked_div` and `checked_rem` return `MathError::DivisionByZero` for a
  zero divisor. Operators `/` and `%` panic on a zero divisor.
- `gcd` returns a non-negative integer; `gcd(0, 0) = 0`.
- `FromStr` accepts an optional `+` or `-` sign and decimal digits with
  optional surrounding whitespace. Empty input, a lone sign, and non-digit
  characters return `ParseBigIntError`.
- `TryFrom` to `i128` returns `MathError::Overflow` when the value does not
  fit.

### `BigRational`

- Canonical invariant enforced by every constructor and operation.
- `new` returns `MathError::DivisionByZero` for a zero denominator.
- Addition, subtraction, multiplication, and negation cannot fail.
- `checked_div` and `reciprocal` return `MathError::DivisionByZero` for a
  zero divisor/inverse. The `/` operator panics on a zero divisor.
- `TryFrom` to `Rational` returns `MathError::Overflow` if the numerator or
  denominator does not fit `i128` (a canonical denominator is positive).
- `From<Rational>` cannot fail.

### `ErrorBound`

- `new` rejects NaN, infinity, and negative values with `MathError::Domain`.
- `from_interval` uses the interval width as a safe upper bound on the
  distance from the interval midpoint to any point in the interval. An
  infinite width returns `MathError::Overflow`.
- `checked_add` adds two bounds and rounds up; an infinite result returns
  `MathError::Overflow`.
- `checked_mul_scalar` multiplies a bound by `|scale|` and rounds up.
  Non-finite scale returns `MathError::Domain`; infinite result returns
  `MathError::Overflow`.
- `contains(approx, exact)` is true only when both values are finite and
  `|approx - exact| <= absolute`. It returns false for NaN or infinity.

### `CpuBackend<T>`

- All methods return `MathError::Domain` with
  `detail: "dimension mismatch"` for incompatible lengths or shapes.
- Shape errors are checked before any arithmetic.
- Arithmetic overflow behavior follows `T`.

## 4. Public API

`tusi::{BigInt, BigRational}` (also under `tusi::number`):

- `BigInt`: `ZERO`, `ONE`, `from_i128`, `to_i128`, `is_zero`,
  `is_negative`, `is_positive`, `signum`, `abs`, `checked_neg`,
  `checked_div`, `checked_rem`, `gcd`, `pow`, `Display`, `FromStr`,
  `ParseBigIntError`, `From<i128>`, `TryFrom<BigInt> for i128`,
  `Add`, `Sub`, `Mul`, `Div`, `Rem`, `Neg`, `PartialOrd`, `Ord`,
  `Zero`, `One`, `Ring`, `ExactScalar`.
- `BigRational`: `ZERO`, `ONE`, `new`, `from_integer`, `from_big_integer`,
  `numerator`, `denominator`, `is_integer`, `reciprocal`, `checked_div`,
  `Display`, `From<Rational>`, `TryFrom<BigRational> for Rational`,
  `Add`, `Sub`, `Mul`, `Div`, `Neg`, `Zero`, `One`, `Field`, `ExactScalar`.

`tusi::numeric::ErrorBound` (also re-exported at the crate root):

- `ZERO`, `new`, `absolute`, `is_zero`, `from_interval`, `checked_add`,
  `checked_mul_scalar`, `contains`, `Default`, `Display`.

`tusi::backend` (also re-exported at the crate root):

- `CpuBackend<T>`: `dot`, `vector_add`, `matrix_multiply`,
  `matrix_vector`.
- `ScalarBackend`: portable reference implementation.

## 5. Error semantics

| Condition | Result |
| --- | --- |
| `BigInt` division or remainder by zero | `MathError::DivisionByZero` |
| `BigInt` parse error | `ParseBigIntError` with a reason |
| `BigInt` to `i128` out of range | `MathError::Overflow` |
| `BigRational::new` with zero denominator | `MathError::DivisionByZero` |
| `BigRational::checked_div`/`reciprocal` by zero | `MathError::DivisionByZero` |
| `BigRational` to `Rational` out of range | `MathError::Overflow` |
| `ErrorBound::new` with NaN/infinite/negative value | `MathError::Domain` |
| `ErrorBound::from_interval` with infinite width | `MathError::Overflow` |
| `ErrorBound` operation with infinite result | `MathError::Overflow` |
| `ErrorBound::checked_mul_scalar` with non-finite scale | `MathError::Domain` |
| Backend shape mismatch | `MathError::Domain { detail: "dimension mismatch" }` |

## 6. Edge cases

- `BigInt`: `-0 = 0`; `i128::MIN` converts to a positive magnitude `2^127`
  for `abs` and negation; `(2^127) / (-1)` works; decimal parsing accepts
  leading zeros; `pow(0, 0) = 1`.
- `BigRational`: `0 / k` normalizes to `0/1`; negative denominators move
  their sign to the numerator; `i128::MIN` rational converts and converts
  back exactly.
- `ErrorBound::ZERO`: `checked_add(ZERO, ZERO) = ZERO`; `from_interval` of a
  point interval is `ZERO`; `contains(1.0, 1.0)` is true for every bound.
- `ScalarBackend`: empty dot products return `T::zero()`; empty matrix shapes
  `0 x n` and `n x 0` follow the existing `DMatrix` rules.

## 7. Algorithm selection and complexity

- `BigInt` magnitude add/sub: `O(n + m)` limb operations.
- Magnitude multiply: schoolbook `O(n m)` limb multiplications. Karatsuba is
  deferred until profiles show it is needed.
- Magnitude division: normalized bitwise long division with shift-subtract,
  `O(bits * limbs)`; scalar division by one limb is `O(n)`.
- GCD: binary (Stein) GCD on magnitudes, using shifts and subtractions only.
- `BigRational`: operations use cross-cancellation with `gcd` to keep
  intermediate values small, then normalize through `new`.
- `ErrorBound`: every operation is `O(1)`.
- `ScalarBackend`: dot/vector add `O(n)`, matrix multiply `O(r c c2)`,
  matrix-vector `O(r c)`.

## 8. Dependencies

None at runtime. `num-rational = 0.4.2` (with `std`, no `num-bigint`) and
`nalgebra = 0.33.2` are dev-dependencies for external benchmark comparison
only. They do not appear in the library build.

## 9. Testing strategy

- `BigInt`: normalization, sign, comparisons, carry propagation across limbs,
  multiplication across many limbs, division/remainder identities, `i128`
  boundary conversions, `i128::MIN` negation, parsing/display round trips
  with values far beyond `i128`, GCD, power, division-by-zero errors, ring
  laws.
- `BigRational`: canonical form, field laws over sample values including
  values beyond `i128`, exact conversion to/from `Rational`, overflow on
  conversion, division-by-zero errors, display, hash/equality.
- `ErrorBound`: validation, interval conversion, conservative rounding,
  propagation, `contains`, display.
- `ScalarBackend`: agreement with `DVector`/`DMatrix` for all operations,
  shape errors, empty cases, wrapping ring support.
- Property tests: `BigInt` add/sub/mul/div identities, `BigRational` field
  laws with large rationals, `ErrorBound` containment.
- Benchmarks: 5 repeated runs of the full baseline and external comparison
  suite; median and spread reported; sparse-zero matrix multiply experiment.

## 10. Known limitations

- `BigInt`/`BigRational` are `Clone` but not `Copy`, so the current linear
  types (which require `Copy` scalars) do not accept them as scalar types.
- No resource limit or maximum bit length on `BigInt`; allocation failure
  panics. Parsers are not included in untrusted-input APIs yet.
- `BigInt` division uses a simple bitwise algorithm, not divide-and-conquer.
- `ErrorBound` tracks absolute error only; relative error is expressed by
  dividing the bound by an estimate through `checked_mul_scalar`.
- `ScalarBackend` is portable scalar code. It is a trait layer, not a SIMD
  or parallel implementation.
- Interval outward rounding remains one-step conservative from v0.3.0.
