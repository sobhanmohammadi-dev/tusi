# ADR-0004: Exact rational arithmetic on i128 with checked overflow

- Status: Accepted
- Date: 2026-12-29
- Release: v0.2.0

## Context

Stage 2 requires an exact rational number type that implements the `Field`
trait. Options include a big-integer library, a hand-written big integer, or
fixed-width integers with overflow checks.

The project rules say: no unnecessary dependencies, report overflow, never
silently lose precision, and keep the `Field` contract exact.

## Decision

Implement `Rational` with `i128` numerator and denominator in canonical form.
Use `checked_*` arithmetic and GCD cancellation to delay overflow. Return
`MathError::Overflow` when a result does not fit. Operator implementations
(`+`, `-`, `*`, `/`, unary `-`) panic on overflow and on division by zero and
document this behavior.

## Consequences

- Exact arithmetic with no dependency and no heap allocation.
- `Rational` is `Copy`, so it works in const-generic vectors and matrices.
- Very large numerators or denominators overflow. v0.3.0 can add an arbitrary
  precision type with the same `Field` trait.
- Numeric literal parsing (`FromStr`) is not part of this release.
