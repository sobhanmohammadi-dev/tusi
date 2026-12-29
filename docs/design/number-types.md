# Design specification: core number types (v0.2.0)

- Status: Approved for implementation in v0.2.0
- Date: 2026-12-29
- Stage: 2 (Core Mathematical Structures)

## 1. Purpose and scope

This module adds exact number types for the foundation traits:

- `Rational`: an exact ratio of two 128-bit signed integers.
- `Complex<T>`: a complex number over a scalar type `T`.

`Integer` arithmetic uses Rust's primitive integers (for example `i128`)
together with checked operations. The library does not wrap a primitive
integer in a new type in this release.

Floating-point types and arbitrary-precision integers are out of scope. They
belong to the computational infrastructure in v0.3.0.

## 2. Mathematical definitions

- A rational number is a value `p/q` with `p, q` in the integers `Z`, `q != 0`.
  The canonical form has `q > 0` and `gcd(|p|, q) = 1`. Every rational has
  exactly one canonical form.
- A complex number over a field `T` is a formal sum `a + b i` with `a, b` in
  `T` and `i^2 = -1`. Addition and multiplication follow from this rule:
  - `(a + bi) + (c + di) = (a + c) + (b + d)i`
  - `(a + bi)(c + di) = (ac - bd) + (ad + bc)i`
- The norm squared of `a + bi` is `a^2 + b^2`. Its conjugate is `a - bi`.

## 3. Assumptions, invariants, and domains

`Rational` invariants, enforced on every construction:

1. `den > 0`.
2. `gcd(|num|, den) == 1` for `num != 0`.
3. `num == 0` implies `den == 1`.

The value range is `num, den` in `i128`. If a result cannot be represented,
the checked methods return `MathError::Overflow`. The operators panic on
overflow and on division by zero, because Rust operators cannot return a
`Result`. Callers that must not panic use `checked_add`, `checked_sub`,
`checked_mul`, `checked_div`, `checked_neg`, and `reciprocal`.

`Complex<T>` has no invariant beyond the invariants of `T`.

## 4. Supported structures

| Type | Structure | Bounds |
| --- | --- | --- |
| `Rational` | `Field`, `ExactScalar` | `i128` numerator and denominator |
| `Complex<T>` | `Ring` | `T: Field + Copy` |
| `Complex<Rational>` | `Field` | `Q(i)` is a field |

### Why `Field` for `Complex<T>` is not generic

For a general field `T`, `Complex<T>` need not be a field. Example: over
`F_5`, `2^2 = -1`, so `(2 + i)(2 - i) = 2^2 + 1 = 0` gives nonzero zero
divisors. `Complex<Rational>` is a field because the equation `a^2 + b^2 = 0`
has only the solution `a = b = 0` in the rational numbers. The crate
implements `Field` only for `Complex<Rational>` and documents the generic
`Ring` for other field bases. Generic complex field types for floating-point
bases will come with the numeric module, where the field laws are explicit
approximations.

## 5. Public API design

`tusi::number::Rational`:

- `Rational::new(num, den) -> Result<Rational, MathError>`
- `Rational::from_integer(n) -> Rational`
- `Rational::ZERO`, `Rational::ONE`
- `numerator()`, `denominator()`, `is_integer()`
- `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `checked_neg`,
  `reciprocal`
- operator impls: `Add`, `Sub`, `Mul`, `Div`, `Neg`, `Display`, `PartialEq`,
  `Eq`, `Hash`, `Copy`, `Clone`, `Debug`
- trait impls: `Zero`, `One`, `AdditiveGroup`, `Ring`, `Field`, `ExactScalar`

`tusi::number::Complex<T>`:

- `Complex::new(re, im)`
- `re()`, `im()`, `conj()`, `norm_squared()`
- `Complex<Rational>`: `try_div`, `try_inv`
- operator impls: `Add`, `Sub`, `Mul`, `Neg`, `Div` (for `Complex<Rational>`),
  `Display` (when `T: Display`), `PartialEq`, `Eq`, `Hash`
- trait impls: the algebraic traits as in section 4

## 6. Input and output contracts

- `Rational::new(0, k)` returns `0/1` for `k != 0` and `Err(DivisionByZero)`
  for `k == 0`.
- `Rational::new(n, k)` with negative `k` moves the sign to the numerator.
- `checked_div` and `reciprocal` return `Err(MathError::DivisionByZero)` for a
  zero divisor.
- `Complex<Rational>::try_div(a, b)` returns `Err(DivisionByZero)` when
  `b == 0 + 0i`, and otherwise `Ok(q)` with `q * b == a`.

## 7. Error semantics

| Condition | Checked method result | Operator behavior |
| --- | --- | --- |
| Zero divisor | `Err(MathError::DivisionByZero)` | panics with a clear message |
| Result not in `i128` range | `Err(MathError::Overflow)` | panics with a clear message |
| `Complex` division by zero | `Err(MathError::DivisionByZero)` | panics `DivisionByZero` |

## 8. Edge cases

- `i128::MIN` cannot be negated in `i128`. `Rational::new(i128::MIN, 1)` is
  valid, but `checked_neg` returns `Overflow`, and `-r` panics. This limit
  comes from the fixed-width representation and is documented.
- `Rational::new(i128::MIN, -1)` overflows during normalization and returns
  `Overflow`.
- Arithmetic reduces fractions with the Euclidean GCD and cancels common
  factors before multiplication to avoid needless overflow.

## 9. Numerical semantics

Exact. No rounding occurs. Overflow is reported, never wrapped. `Rational`
implements `ExactScalar`. Floating-point types do not implement these
traits.

## 10. Algorithm selection and complexity

- Normalization: Euclidean GCD, `O(log min(|num|, den))` integer operations.
- Addition: one GCD, then multiplications with cancellation, `O(log M)`
  where `M` is the size of the operands in bits.
- Multiplication and division: cross-cancellation with two GCDs, then
  checked products. The intermediate values are the smallest possible in
  this representation.
- Complex multiplication: 3 multiplications and 5 additions/subtractions
  (not Karatsuba, which is not worth it at this size).
- Complex division: norm squared, then one scalar `Field::try_inv`. No
  overflow beyond the scalar type.

## 11. Memory strategy

`Rational` is two `i128` values (32 bytes) and `Copy`, with no allocation.
`Complex<T>` is two `T` values and `Copy` when `T: Copy`, with no allocation.

## 12. Concurrency

All types are plain values. They are `Send + Sync` when their components are.

## 13. Dependencies

None. Only the standard library.

## 14. Security and resource considerations

No unsafe code. Fixed-width arithmetic cannot grow without limit, so there
is no unbounded memory growth. Overflow returns an error or panics, as
documented.

## 15. Testing strategy

- Field laws for `Rational` over small fractions and boundary values.
- Field laws for `Complex<Rational>` over small Gaussian rationals.
- Overflow and division-by-zero tests for each checked method.
- Normalization, equality, hashing, and `Display` tests.
- Ring laws for the wraparound types stay in `tests/foundation.rs`.

## 16. Known limitations

- Numerator and denominator are `i128`; larger values need an arbitrary
  precision type in v0.3.0.
- No `FromStr` parser in this release.
- No floating-point complex base with `Field` in this release.

## 17. Alternatives

- **Big integers now:** rejected for v0.2.0 because it adds a dependency or a
  large amount of code. Later v0.3.0 can add `BigRational` behind the same
  `Field` trait.
- **Normalize lazily:** rejected. Canonical form keeps equality and hashing
  simple and correct.
- **Generic `Field for Complex<T>`:** rejected as incorrect for fields where
  `-1` is a sum of two squares (for example `F_5`).
