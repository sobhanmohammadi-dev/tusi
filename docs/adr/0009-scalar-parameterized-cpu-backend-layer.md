# ADR-0009: Scalar-parameterized CPU backend layer

- Status: Accepted
- Date: 2026-12-29
- Release: v0.3.1

## Context

Stage 3 requires a CPU execution infrastructure layer that the later SIMD
and parallel backends (Stage 7) can implement. The reference code today is
hard-wired scalar loops inside `DVector`/`DMatrix`.

A backend trait must be implementable by:

- the portable scalar reference;
- a SIMD backend specialized for selected scalar types;
- a parallel backend that partitions rows or columns.

A trait with generic methods over all `T` cannot be specialized for a
single scalar type on stable Rust, so it cannot express "implement this only
for `f64`".

## Decision

Define `CpuBackend<T>` in `tusi::backend` with `T: Ring + Copy` as a trait
parameter, not a generic method parameter. The trait provides:

- `dot(&[T], &[T]) -> Result<T, MathError>`;
- `vector_add(&[T], &[T]) -> Result<Vec<T>, MathError>`;
- `matrix_multiply(&DMatrix<T>, &DMatrix<T>) -> Result<DMatrix<T>, MathError>`;
- `matrix_vector(&DMatrix<T>, &DVector<T>) -> Result<DVector<T>, MathError>`.

`ScalarBackend` implements the trait for every `T: Ring + Copy`. Shape
mismatches return `MathError::Domain` with the operation detail; arithmetic
overflow behavior follows `T`.

## Consequences

- Future backends can implement `CpuBackend<f64>` or `CpuBackend<Rational>`
  without unstable specialization.
- The trait is static-dispatch only; object safety is not a goal because
  backend selection is a compile-time choice.
- `DMatrix`/`DVector` keep their existing inherent methods in v0.3.1. They
  can delegate to a backend in a later release without breaking callers.
- The reference backend is portable and makes no SIMD or thread claims.
