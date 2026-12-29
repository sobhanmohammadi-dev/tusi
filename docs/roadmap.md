# Roadmap and status

This document tracks the stages from the project plan and the state of each
stage. The latest release is **v0.3.0**.

## Stage status

| Stage | Name | Status | Release |
| --- | --- | --- | --- |
| 1 | Mathematical Foundation | Complete | v0.1.0 |
| 2 | Core Mathematical Structures | Complete for v0.2.0: Rational, Complex, static Vector and Matrix | v0.2.0 |
| 3 | Computational Infrastructure | **Partial**: Float, Interval, PrecisionPolicy, dynamic types, proptest, optimization; arbitrary precision, error-bound type, backend layer remaining | v0.3.0 (partial), next unit for the rest |
| 4 | Symbolic Computation Engine | Not started (highest priority after Stage 3 is complete) | planned |
| 5 | Mathematical Domains | Not started | planned |
| 6 | Advanced Mathematical Systems | Not started | planned |
| 7 | Hardware Acceleration and Verification | Not started | planned |
| 8 | Ecosystem and GitHub Release Preparation | Partially: repository, CI, licenses, README | planned |

## Stage 3 outputs: v0.3.0

| Stage 3 scope item | State |
| --- | --- |
| Floating-point computation infrastructure | Done: `Float` |
| Interval arithmetic infrastructure | Done: `Interval` |
| Precision policies | Done: `PrecisionPolicy` |
| Numerical error measurement and reporting | Partial: interval width and policy tolerance |
| Arbitrary-precision computation interfaces | Not done in this release |
| Memory and allocation strategies | Documented; no custom allocator |
| CPU execution infrastructure | Reference scalar code; no backend trait layer yet |
| SIMD, GPU, parallel interfaces | Not started (Stage 7) |
| Stability and reproducibility policies | Documented; single-run benchmark methodology needs repeated samples |
| Baseline benchmarks and one optimization | Done: `archives/benchmarks/v0.3.0-*` |
| `proptest` property tests | Done: 7 properties |

## Planned releases

### v0.3.1 — Complete Stage 3

- Arbitrary-precision integers: `BigInt` (or `num-bigint` behind a feature
  flag with an ADR) and `BigRational` with `Field`.
- Error-bound type for numerical error reporting.
- CPU backend trait layer that SIMD and parallel backends can implement.
- Repeated benchmark samples (5 or more runs, median and spread) and
  external comparison with `num-rational` and `nalgebra`; sparse-zero
  matrix multiply experiment.

### v0.4.0 — Symbolic Computation Engine (Stage 4)

Expressions, parser, evaluation, simplification, polynomial algebra, calculus,
equation solvers, assumptions, serialization, benchmarks against SymPy and
SymEngine. You can track the design work for each stage in `docs/design/`.
The engine must be complete before Stage 5 starts.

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
v0.3.0 pull request merges, and complete the remaining Stage 3 items listed
above before starting Stage 4. See the end of `docs/releases/v0.3.0.md`.
