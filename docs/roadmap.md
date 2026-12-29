# Roadmap and status

This document tracks the stages from the project plan and the state of each
stage. The latest release is **v0.1.0**.

## Stage status

| Stage | Name | Status | Release |
| --- | --- | --- | --- |
| 1 | Mathematical Foundation | Complete for v0.1.0 | v0.1.0 |
| 2 | Core Mathematical Structures | Not started | v0.2.0 (planned) |
| 3 | Computational Infrastructure | Not started | v0.2.0 (planned) |
| 4 | Symbolic Computation Engine | Not started (highest priority after Stage 3) | v0.3.0 (planned) |
| 5 | Mathematical Domains | Not started | v0.4.0 (planned) |
| 6 | Advanced Mathematical Systems | Not started | v0.5.0 (planned) |
| 7 | Hardware Acceleration and Verification | Not started | v0.5.0 (planned) |
| 8 | Ecosystem and GitHub Release Preparation | Partially: repository, CI, licenses, README | v0.6.0 (planned) |

## Stage 1 outputs: v0.1.0

| Required output | Location | State |
| --- | --- | --- |
| Mathematical foundation specification | `docs/design/mathematical-foundation.md` | Done |
| Core type-system specification | `docs/design/mathematical-foundation.md`, sections 4-8 | Done |
| Trait hierarchy specification | `docs/design/mathematical-foundation.md`, section 4 | Done |
| Algebraic foundation specification | `docs/design/mathematical-foundation.md`, section 2 | Done |
| Error and validation specification | `docs/design/mathematical-foundation.md`, section 6 | Done |
| Architectural decision records | `docs/adr/0001` to `0003` | Done |
| Initial implementation | `src/` | Done |
| Unit and property-based tests | `tests/foundation.rs`, `tests/about_tusi.rs` | Done (law tests; `proptest` comes with Stage 2) |

## Planned releases

### v0.2.0 — Core Mathematical Structures and Computational Infrastructure

- `Integer`, `Rational`, `Complex` exact types with `Field` implementations.
- Vectors and matrices, static and dynamic sizes.
- Exact arithmetic backend, IEEE 754 infrastructure, interval arithmetic.
- Baseline benchmarks and a first optimization record.
- `proptest` property tests.

### v0.3.0 — Symbolic Computation Engine

Expressions, parser, evaluation, simplification, polynomial algebra, calculus,
equation solvers, assumptions, serialization, benchmarks against SymPy and
SymEngine. You can track the design work for each stage in `docs/design/`.
The engine must be complete before Stage 5 starts.

### v0.4.0 — Mathematical Domains

Number theory, discrete mathematics, sets, logic, graphs, geometry, topology,
real and complex analysis, probability, statistics.

### v0.5.0 — Advanced Systems, Backends, and Verification

Automatic differentiation, optimization, ODE/PDE, tensors, CPU and SIMD
backends, parallel execution, GPU interfaces, differential testing.

### v0.6.0 — Ecosystem and Release Preparation

API polish, complete docs, benchmark comparisons, package metadata, release
candidate records, and publication preparation. The version stays below
`1.0.0`.

## Continuation record

After v0.1.0, the next task is to start branch `v0.2.0` from `master` and
write the design specification for `tusi-number` (exact integers, rationals,
complex numbers) and `tusi-linear` (vectors and matrices) before writing
code. See the end of `docs/releases/v0.1.0.md`.
