# Design specification: mathematical foundation (Stage 1)

- Status: Approved and implemented for v0.1.0
- Date: 2026-12-29

## 1. Purpose and scope

The foundation gives Tusi a generic vocabulary for algebraic structures and
an error type for mathematical failures. It covers additive and
multiplicative monoids, groups, rings, fields, and markers that separate
exact from approximate arithmetic. It does not cover number types, matrices,
or algorithms; those start in v0.2.0.

## 2. Mathematical definitions

- Additive semigroup: a set with an associative binary operation `+`.
- Additive monoid: an additive semigroup with `0` such that `0 + a = a = a + 0`.
- Additive group: an additive monoid with a unary `-` such that
  `a + (-a) = 0`. Subtraction is `a - b = a + (-b)`.
- Multiplicative monoid: a set with an associative `*` and `1` such that
  `1 * a = a = a * 1`.
- Ring: an additive group with a multiplicative monoid, where `*`
  distributes over `+` on both sides. This crate does not require
  commutative multiplication.
- Field: a ring with commutative `*`, `1 != 0`, and a multiplicative inverse
  for every nonzero element.

## 3. Assumptions and contracts

Rust traits cannot express equational laws. Each trait documents its laws;
implementors promise to satisfy them. Tests check the laws for the
implementations in the crate. A `T: Ring` bound is a promise from the
implementor, not a compiler proof.

## 4. Supported structures

- `Zero`, `One`
- `AdditiveSemigroup`, `AdditiveMonoid`, `AdditiveGroup`
- `MultiplicativeSemigroup`, `MultiplicativeMonoid`
- `Ring`, `Field`
- `ExactScalar`, `ApproximateScalar`

Built-in implementations:

| Type | Implements | Reason |
| --- | --- | --- |
| `Wrapping<i64>` | `Ring`, `ExactScalar` | Arithmetic modulo `2^64`; all ring laws hold |
| `Wrapping<u64>` | `Ring`, `ExactScalar` | Same |
| `f64` | none of the algebraic traits | NaN, infinities, and rounding break the laws |

## 5. Public API design

All traits live in `tusi::foundation` and are re-exported at the crate root.
`Field` provides `try_div` and `try_inv`, which return a `Result`. Zero
testing uses `Zero::is_zero`, which `Field` inherits through `Ring`. `Div`
is not required by `Field`, because operator division cannot return an
error.

`MathError` has four variants: `DivisionByZero`, `Domain { operation,
detail }`, `Overflow`, and `Unsupported { operation }`. It implements
`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `Display`, and
`std::error::Error`.

## 6. Error semantics

- Division by zero in a `Field` returns `MathError::DivisionByZero`.
- Inputs outside an operation's domain return `MathError::Domain`.
- Out-of-range results return `MathError::Overflow`.
- Valid mathematics that an algorithm does not support returns
  `MathError::Unsupported`.

## 7. Edge cases

- Signed zero, NaN, and infinities are outside the trait model. Approximate
  types will handle them in their own APIs (Layer 2).
- `Wrapping<i64>` addition wraps on overflow, which is exact modulo `2^64`.
  Plain `i64` does not implement the traits, because its addition can
  overflow and panic in debug builds.

## 8. Numerical semantics

Exact types implement `ExactScalar`. Approximate types implement
`ApproximateScalar`. A type must not implement both. Generic algorithms
state which marker they require.

## 9. Algorithm selection and complexity

The foundation adds no algorithms. Each trait method has the complexity of
the implementor's operator. Inherent overhead is zero: traits are
statically dispatched.

## 10. Memory strategy and concurrency

Trait methods take `&self` or operands by value; there are no shared mutable
statics. All types in the crate are `Send + Sync` when their components are.
The biography is a `&'static str` with no allocation.

## 11. Dependencies

None. The crate uses only the Rust standard library.

## 12. Security and resource considerations

No unsafe code (`#![forbid(unsafe_code)]`). No parsing, allocation, or
recursion in this release, so there is no untrusted-input attack surface.

## 13. Testing strategy

- `tests/foundation.rs` checks the ring laws for `Wrapping<i64>` and
  `Wrapping<u64>` over boundary values, and checks that `Field` is
  implementable using the prime field `F_5` (all 25 operand pairs).
- `tests/about_tusi.rs` checks the biography length, content, uncertainty
  statements, and pointer stability.
- Rustdoc examples run under `cargo test` as doctests.

These tests check the shipped implementations. They do not prove the trait
laws for all types.

## 14. Benchmarking strategy

The foundation contains no algorithm, so there is no baseline benchmark in
v0.1.0. Benchmarks start with the number types in v0.2.0.

## 15. Known limitations

- Commutativity of rings is not encoded in a separate trait.
- `Div` and `Rem` are not part of the trait hierarchy.
- `Field` has no shipped implementation yet. v0.2.0 adds `Rational` and
  `Complex`.
- No `no_std` support. This will be evaluated for the foundational crates in
  later versions.

## 16. Alternatives and trade-offs

- **Implement `Ring` for primitive integers.** Rejected: overflow breaks
  the laws or panics. `Wrapping` types keep the laws exact.
- **Implement `Field` for `f64`.** Rejected: NaN, infinities, and rounding
  violate the field laws. A separate approximate API will model IEEE 754
  behavior explicitly.
- **Use a marker trait for commutativity.** Deferred: no algorithm needs it
  yet. Add it when a non-commutative ring exists.
- **Return `Option` from `try_div`.** Rejected: `MathError` carries the
  reason and matches the rest of the crate.
