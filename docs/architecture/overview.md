# Architecture overview

Tusi is a layered mathematical infrastructure library. This document
describes the layer model, the dependency rules, and the crate plan for
later versions.

## Layer model

| Layer | Name | Scope | Status v0.3.1 |
| --- | --- | --- | --- |
| 1 | Rust foundation | Traits, generics, error model, foundational interfaces | Implemented (v0.1.0) |
| 2 | Numeric and memory infrastructure | Number representations, precision, error bounds, allocation, SIMD, serialization | Partial: `Float`, `Interval`, `PrecisionPolicy`, `ErrorBound`, `BigInt`/`BigRational` (v0.3.0–v0.3.1); serialization, SIMD planned |
| 3 | Core mathematical types | Scalars, vectors, matrices, sets, functions, tensors | Partial: `Rational`, `Complex`, `BigInt`, `BigRational`, static and dynamic `Vector`/`Matrix` (v0.2.0–v0.3.1); sets, functions, tensors planned |
| 4 | Computational engines | Exact arithmetic, numerical computation, symbolic engine, automatic differentiation, verification | Partial: exact and arbitrary-precision arithmetic, checked float/interval arithmetic, error bounds, `CpuBackend` layer (v0.3.1); symbolic engine designed and next, verification planned |
| 5 | Mathematical structures | Groups, rings, fields, spaces, morphisms, relations | Partial: trait vocabulary in Layer 1; other structures planned |
| 6 | Mathematical domains | Algebra, analysis, geometry, number theory, topology, logic | Planned for v0.5.0 |
| 7 | Advanced mathematical systems | Optimization, differential equations, statistics, tensors | Planned for v0.6.0 |
| 8 | Application ecosystem | Scientific computing, engineering, AI, simulation, integrations | Planned |

## Dependency rules

1. A layer depends only on lower layers.
2. Layer 1 traits are generic and do not depend on floating-point types.
3. Exact and approximate arithmetic are separate concepts. `ExactScalar` and
   `ApproximateScalar` are distinct markers, and `f64` does not implement
   `Field`.
4. The symbolic engine (Layer 4, v0.4.0) has a clean public API and no
   dependency on higher layers. It will be reusable by other applications and
   will move to its own crate when the workspace is introduced (see ADR-0002).
   Its design is `docs/design/symbolic-engine.md`.
5. Dependencies must be acyclic.
6. The library has no runtime dependencies. `proptest`, `num-rational`, and
   `nalgebra` are dev-dependencies for tests and benchmarks only.

## Module dependency graph (v0.3.1)

```text
tusi
├── biography   (about_tusi, no internal dependencies)
├── error       (MathError, no internal dependencies)
├── foundation  (algebraic traits, depends on error)
├── number      (Rational, Complex<T>, BigInt, BigRational; depends on foundation and error)
├── numeric     (Float, Interval, PrecisionPolicy, ErrorBound; depends on error)
├── linear      (Vector, Matrix, DVector, DMatrix; depends on foundation)
└── backend     (CpuBackend<T>, ScalarBackend; depends on linear, foundation, error)
```

All public items are re-exported at the crate root. The crate is still one
package; a workspace split follows ADR-0002 when a real boundary appears.
The symbolic engine of a later stage will move to a separate crate.

## Planned crate dependency graph (later releases)

```text
tusi (facade)
 ├── tusi-core ── tusi-traits ── tusi-number ── tusi-algebra
 │                                       ├──── tusi-linear
 │                                       └──── tusi-numeric
 ├── tusi-symbolic (standalone, minimal dependencies)
 ├── tusi-calculus / tusi-differential / tusi-optimization
 └── tusi-prelude
```

The exact split will follow ADR-0002: a module becomes a crate only when a
real boundary justifies it.

## Error model

Mathematical failures return `Result<T, MathError>`. Implementation errors
(bugs) panic; mathematical exceptions (division by zero, domain errors,
overflow, unsupported operations) return an error value. Parsers and
rewriting code will also enforce resource limits.

## Module documentation

- `src/lib.rs`: crate documentation and public re-exports.
- `src/biography.rs`: `about_tusi` and the embedded biography.
- `src/foundation.rs`: trait hierarchy and its contracts.
- `src/error.rs`: `MathError`.
- `src/number/rational.rs`: `Rational`.
- `src/number/bigint.rs`: `BigInt`, `ParseBigIntError`.
- `src/number/bigrational.rs`: `BigRational`.
- `src/number/complex.rs`: `Complex<T>`.
- `src/linear/mod.rs`: `Vector<T, N>` and `Matrix<T, R, C>`.
- `src/linear/dynamic.rs`: `DVector<T>` and `DMatrix<T>`.
- `src/numeric/float.rs`: `Float`, `ParseFloatError`.
- `src/numeric/interval.rs`: `Interval`, `next_up`, `next_down`.
- `src/numeric/error_bound.rs`: `ErrorBound`.
- `src/numeric/mod.rs`: `PrecisionPolicy`.
- `src/backend.rs`: `CpuBackend<T>`, `ScalarBackend`.

Design details:

- [`docs/design/mathematical-foundation.md`](../design/mathematical-foundation.md)
- [`docs/design/number-types.md`](../design/number-types.md)
- [`docs/design/linear-algebra.md`](../design/linear-algebra.md)
- [`docs/design/numeric-infrastructure.md`](../design/numeric-infrastructure.md)
- [`docs/design/dynamic-linear-algebra.md`](../design/dynamic-linear-algebra.md)
- [`docs/design/stage3-completion.md`](../design/stage3-completion.md)
- [`docs/design/symbolic-engine.md`](../design/symbolic-engine.md)
