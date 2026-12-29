# Architecture overview

Tusi is a layered mathematical infrastructure library. This document
describes the layer model, the dependency rules, and the crate plan for
later versions.

## Layer model

| Layer | Name | Scope | Status v0.1.0 |
| --- | --- | --- | --- |
| 1 | Rust foundation | Traits, generics, error model, foundational interfaces | Implemented |
| 2 | Numeric and memory infrastructure | Number representations, precision, allocation, SIMD, serialization | Planned |
| 3 | Core mathematical types | Scalars, vectors, matrices, sets, functions, tensors | Planned |
| 4 | Computational engines | Exact arithmetic, numerical computation, symbolic engine, automatic differentiation, verification | Planned |
| 5 | Mathematical structures | Groups, rings, fields, spaces, morphisms, relations | Partially: trait vocabulary in Layer 1 |
| 6 | Mathematical domains | Algebra, analysis, geometry, number theory, topology, logic | Planned |
| 7 | Advanced mathematical systems | Optimization, differential equations, statistics, tensors | Planned |
| 8 | Application ecosystem | Scientific computing, engineering, AI, simulation, integrations | Planned |

## Dependency rules

1. A layer depends only on lower layers.
2. Layer 1 traits are generic and do not depend on floating-point types.
3. Exact and approximate arithmetic are separate concepts. `ExactScalar` and
   `ApproximateScalar` are distinct markers, and `f64` does not implement
   `Field`.
4. The symbolic engine (Layer 4) has a clean public API and no dependency on
   higher layers. It will be reusable by other applications and will move to
   its own crate when the workspace is introduced (see ADR-0002).
5. Dependencies must be acyclic.

## Crate dependency graph (v0.1.0)

```text
tusi
├── biography   (about_tusi, no internal dependencies)
├── error       (MathError, no internal dependencies)
└── foundation  (algebraic traits, depends on error)
```

All public items are re-exported at the crate root.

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

Design details: [`docs/design/mathematical-foundation.md`](../design/mathematical-foundation.md).
