# ADR-0007: Dynamic linear types with checked methods

- Status: Accepted
- Date: 2026-12-29
- Release: v0.3.0

## Context

ADR-0005 deferred dynamic-size vectors and matrices to v0.3.0. Runtime
shapes need explicit error handling and heap storage.

## Decision

Add `DVector<T>` and `DMatrix<T>` backed by `Vec<T>`. All operations that
can see a shape mismatch return `Result<_, MathError>` with
`MathError::Domain { operation, detail }`. Operators are not implemented
for these types. Index access uses `get` and returns `Option`. The static
types are unchanged.

## Consequences

- Runtime shapes are supported with clear errors.
- The checked API is more verbose than operator syntax; this is accepted
  because operators cannot return errors.
- The static types remain the zero-overhead choice when shapes are known.
