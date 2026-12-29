# Roadmap and status

This document tracks the stages from the project plan and the state of each
stage. The latest release is **v0.2.0**.

## Stage status

| Stage | Name | Status | Release |
| --- | --- | --- | --- |
| 1 | Mathematical Foundation | Complete | v0.1.0 |
| 2 | Core Mathematical Structures | Complete for v0.2.0: Rational, Complex, static Vector and Matrix | v0.2.0 |
| 3 | Computational Infrastructure | Not started | v0.3.0 (planned) |
| 4 | Symbolic Computation Engine | Not started (highest priority after Stage 3) | v0.4.0 (planned) |
| 5 | Mathematical Domains | Not started | v0.5.0 (planned) |
| 6 | Advanced Mathematical Systems | Not started | v0.6.0 (planned) |
| 7 | Hardware Acceleration and Verification | Not started | v0.6.0 (planned) |
| 8 | Ecosystem and GitHub Release Preparation | Partially: repository, CI, licenses, README | v0.7.0 (planned) |

## Stage 2 outputs: v0.2.0

| Required output | Location | State |
| --- | --- | --- |
| Complete core mathematical type documentation | Rustdoc in `src/number/`, `src/linear/`; `docs/design/number-types.md`, `docs/design/linear-algebra.md` | Done |
| Mathematical invariant specifications | `docs/design/number-types.md` section 3; Rustdoc invariant sections | Done |
| Implementation and API documentation | `src/number/rational.rs`, `src/number/complex.rs`, `src/linear/mod.rs` | Done |
| Reference test cases | `tests/number.rs`, `tests/linear.rs` | Done |
| Property-based tests | Deterministic pseudo-random law tests in `tests/linear.rs`, exhaustive small-domain tests in `tests/number.rs` | Partial: no `proptest`; planned for v0.3.0 |
| Examples | `examples/about_tusi.rs`, `examples/stage2.rs` | Done |
| Baseline benchmark suites | `benches/baseline.rs`, `archives/benchmarks/v0.2.0-baseline.txt` | Done |
| Dynamic-size representations | Deferred by ADR-0005 | Not yet; v0.3.0 |
| Optimization record | `archives/benchmarks/v0.2.0-optimization-report.md` | One iteration done |

## Planned releases

### v0.3.0 — Computational Infrastructure (Stage 3)

- IEEE 754 floating-point wrapper with explicit special-value handling.
- Interval arithmetic with directed rounding.
- Dynamic-size vectors and matrices with runtime dimension errors.
- Arbitrary-precision integer interface (evaluate `num-bigint` behind a
  feature flag and record the dependency decision in an ADR).
- Precision policies, numerical error reporting, CPU backend foundation.
- `proptest` property tests.
- Next optimization iteration: direct cross-cancellation in
  `Rational::checked_div`; sparse-zero skipping; repeated benchmark samples
  with median and confidence interval; external comparisons with
  `num-rational` and `nalgebra`.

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

After v0.2.0, the next task is to start branch `v0.3.0` from `master` and
write the design specification for Stage 3 computational infrastructure
before writing code. See the end of `docs/releases/v0.2.0.md`.
