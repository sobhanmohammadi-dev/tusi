# ADR-0005: Static const-generic vectors and matrices first

- Status: Accepted
- Date: 2026-12-29
- Release: v0.2.0

## Context

Stage 2 asks for vectors and matrices with static-size and dynamic-size
representations where appropriate. A full dynamic type needs runtime
dimension checks, error returns for every operation, and heap storage.

## Decision

v0.2.0 ships static types:

- `Vector<T, const N: usize>`
- `Matrix<T, const R: usize, const C: usize>`

Dimensions are type parameters. Dimension mismatch is a compile error, not a
runtime error. Storage is inline arrays with no `unsafe` and no allocation.
Dynamic-size types are deferred to v0.3.0, next to the numerical backend that
needs them.

## Consequences

- Zero runtime overhead and no dimension-error branch in the inner loops.
- Exact and generic types such as `Rational` and `Wrapping<i64>` work
  directly.
- Users with shapes known only at run time must wait for v0.3.0 or use
  their own storage. This is documented as a known limitation.
