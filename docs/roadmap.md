# Roadmap and status

This document tracks the stages from the project plan and the state of each
stage. The latest release is **v0.3.1**, which completes Stage 3.

## Stage status

| Stage | Name | Status | Release |
| --- | --- | --- | --- |
| 1 | Mathematical Foundation | Complete | v0.1.0 |
| 2 | Core Mathematical Structures | Complete: `Rational`, `Complex`, static `Vector` and `Matrix`, dynamic types | v0.2.0 |
| 3 | Computational Infrastructure | **Complete**: approximate numerics, `BigInt`/`BigRational`, `ErrorBound`, dynamic linear types, `CpuBackend` layer, property tests, repeated benchmarks, external comparison | v0.3.0 (partial), v0.3.1 (complete) |
| 4 | Symbolic Computation Engine | Designed; implementation next | planned v0.4.0 |
| 5 | Mathematical Domains | Not started | planned |
| 6 | Advanced Mathematical Systems | Not started | planned |
| 7 | Hardware Acceleration and Verification | Not started; Stage 3 `CpuBackend` layer is the interface boundary | planned |
| 8 | Ecosystem and GitHub Release Preparation | Partially: repository, CI, licenses, README | planned |

## Stage 3 outputs (complete in v0.3.1)

| Stage 3 scope item | State |
| --- | --- |
| Floating-point computation infrastructure | Done: `Float` (v0.3.0) |
| Interval arithmetic infrastructure | Done: `Interval` (v0.3.0) |
| Precision policies | Done: `PrecisionPolicy` (v0.3.0) |
| Numerical error measurement and reporting | Done: `ErrorBound` (v0.3.1) |
| Arbitrary-precision computation interfaces | Done: `BigInt`, `BigRational`, checked conversions (v0.3.1) |
| Memory and allocation strategies | Documented in design specs; no custom allocator |
| CPU execution infrastructure | Done: `CpuBackend<T>` and `ScalarBackend` (v0.3.1) |
| SIMD, GPU, parallel interfaces | Deferred to Stage 7 as planned; trait layer is ready |
| Stability and reproducibility policies | Done: five-run medians, spread, environment, and commit archived (v0.3.1) |
| Baseline benchmarks and external comparison | Done: baseline, `num-rational`, `nalgebra`, sparse experiment (v0.3.1) |
| `proptest` property tests | Done: 10 properties (v0.3.0, extended v0.3.1) |

## Planned releases

### v0.4.0 — Symbolic Computation Engine (Stage 4)

The design is recorded in
[`docs/design/symbolic-engine.md`](design/symbolic-engine.md) before any code.
The first implementation task is expression representation, parser, printer,
evaluation, assumptions, resource limits, and basic simplification. Later in
Stage 4: polynomial algebra, calculus, equation solvers, serialization
versioning, benchmarks against SymPy and SymEngine. The engine must be
complete before Stage 5 starts.

### v0.5.0 — Mathematical Domains (Stage 5)

Number theory, discrete mathematics, sets, logic, graphs, geometry, topology,
real and complex analysis, probability, statistics.

### v0.6.0 — Advanced Systems, Backends, and Verification (Stages 6–7)

Automatic differentiation, optimization, ODE/PDE, tensors, CPU and SIMD
backends, parallel execution, GPU interfaces, differential testing.

### v0.7.0 — Ecosystem and Release Preparation (Stage 8)

API polish, complete docs, benchmark comparisons, package metadata, and
publication preparation. The version stays below `1.0.0`.

## Continuation record

The next task is to start the next version branch from `master` after the
v0.3.1 pull request merges, and implement Stage 4 according to
[`docs/design/symbolic-engine.md`](design/symbolic-engine.md). See the end of
[`docs/releases/v0.3.1.md`](releases/v0.3.1.md).
