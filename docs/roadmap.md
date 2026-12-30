# Roadmap and status

This document tracks the stages from the project plan and the state of each
stage. The latest release is **v0.4.0**, which completes Stage 4.

## Stage status

| Stage | Name | Status | Release |
| --- | --- | --- | --- |
| 1 | Mathematical Foundation | Complete | v0.1.0 |
| 2 | Core Mathematical Structures | Complete: `Rational`, `Complex`, static `Vector` and `Matrix`, dynamic types | v0.2.0 |
| 3 | Computational Infrastructure | **Complete**: approximate numerics, `BigInt`/`BigRational`, `ErrorBound`, dynamic linear types, `CpuBackend` layer, property tests, repeated benchmarks, external comparison | v0.3.0 (partial), v0.3.1 (complete) |
| 4 | Symbolic Computation Engine | **Complete**: canonical expressions, assumptions, bounded parser and serialization, exact/approximate evaluation, guarded simplification, sparse polynomial algebra, calculus, solvers, benchmarks | v0.4.0 |
| 5 | Mathematical Domains | Not started; next | planned v0.5.0 |
| 6 | Advanced Mathematical Systems | Not started | planned |
| 7 | Hardware Acceleration and Verification | Not started; Stage 3 `CpuBackend` layer is the interface boundary | planned |
| 8 | Ecosystem and GitHub Release Preparation | Partially: repository, CI, licenses, README | planned |

## Stage 4 outputs (complete in v0.4.0)

| Stage 4 scope item | State |
| --- | --- |
| Expression representation and canonical ordering | Done: `Expr`, `Symbol`, `SymbolAssumptions`, `Function`; canonical private variants |
| Expression input/output and serialization | Done: bounded parser with `ParseError`, canonical `Display`, `tusi-expr-v1:` serialization |
| Exact and approximate evaluation | Done: `BigRational` exact mode, `Float` + `ErrorBound` approximate mode |
| Simplification and term rewriting | Done: guarded bottom-up passes with assumption checks and pass limit |
| Assumptions about symbols | Done: complex, real, rational, integer, positive, negative, nonzero |
| Resource limits | Done: input length, token count, depth, node count, expansion terms, simplification passes |
| Polynomial algebra | Done: sparse multivariate polynomials, univariate GCD and exact division, rational roots, partial rational factorization; multivariate GCD/factorization and irreducible higher-degree factorization unsupported |
| Calculus | Done: differentiation, basic integration, finite/infinite rational limits, finite `0/0` L'Hopital; one-sided and general series limits unsupported |
| Equation solvers | Done: polynomial and rational equations over the reals, exact rational roots, quadratic irrational roots, exact linear-system solver; higher-degree equations need reduction to degree at most two |
| Benchmarks against SymPy and SymEngine | Done: `benches/symbolic.rs`, `scripts/benchmark_symbolic.py`, five-run medians/spread archived; SymEngine 0.16 exposes parse, differentiate, and expand only |

## Planned releases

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

The next task is to start branch `v0.5.0` from `master` after the v0.4.0 pull
request merges, and implement Stage 5 (Mathematical Domains) according to the
project plan. The Stage 4 record and next-task notes are in
[`docs/releases/v0.4.0.md`](releases/v0.4.0.md).
