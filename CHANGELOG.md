# Changelog

All notable changes to Tusi are recorded in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/) inside the `0.x.y` series. No
version at or above `1.0.0` is permitted during development.

## [Unreleased]

No unreleased changes.

## [0.4.0] - 2026-12-30

Stage 4 completion. Adds the symbolic computation engine in
`tusi::symbolic` with canonical expressions, symbols and assumptions, a
bounded parser and versioned serialization, exact and approximate
evaluation, guarded simplification, sparse polynomial algebra, calculus,
equation solvers, linear-system solvers, tests, benchmarks, and external
SymPy/SymEngine comparison.

### Added

- `tusi::symbolic::Expr`, `Symbol`, `SymbolAssumptions`, and `Function`:
  canonical expressions with flattened sorted sums and products, combined
  like terms and powers, exact numeric folding, canonical `Display`, and
  versioned `serialize` with prefix `tusi-expr-v1:`.
- `tusi::symbolic::Context` and `Limits`: parsing, deserialization,
  assumptions, exact and approximate evaluation, simplification, expansion,
  substitution, differentiation, integration, limits, equation solving, and
  linear-system solving, with input length, token, depth, node, expansion
  term, and simplification pass limits.
- `tusi::symbolic::ParseError` with syntax position/reason and limit
  variants.
- `tusi::symbolic::Value` and `Assignment`: exact rational evaluation and
  approximate evaluation with `Float` and `ErrorBound` propagation.
- `tusi::symbolic::Polynomial`: sparse multivariate polynomials over
  `BigRational` with addition, subtraction, multiplication, negation,
  degrees, expansion, univariate exact division, univariate GCD, rational
  roots, and partial factorization.
- `Context::differentiate`, `Context::integrate`, `Context::limit`,
  `Context::substitute`, `Context::solve`, and `Context::solve_linear_system`,
  with `Equation`, `SolutionSet`, `LimitPoint`, `LimitResult`, and
  `LinearSystemSolution`.
- `BigRational` now implements `PartialOrd` and `Ord` by exact cross
  multiplication.
- Tests: `tests/symbolic.rs` (13 tests), two new polynomial and derivative
  properties in `tests/properties.rs` (12 properties total), and 12 new doc
  tests.
- `examples/stage4.rs`, `benches/symbolic.rs`, and
  `scripts/benchmark_symbolic.py`; five-run symbolic baseline and external
  SymPy 1.14.0 / SymEngine 0.16.0 comparison archives.
- Design implementation record in `docs/design/symbolic-engine.md` and
  ADR-0010.
- Release notes `docs/releases/v0.4.0.md` and archive
  `archives/releases/v0.4.0.json`.

### Changed

- Package version is now `0.4.0`.
- `lib.rs` adds `pub mod symbolic` and root re-exports for `Assignment`,
  `Context`, `Equation`, `Expr`, `Function`, `LinearSystemSolution`,
  `LimitPoint`, `LimitResult`, `ParseError`, `Polynomial`, `SolutionSet`,
  `Symbol`, `SymbolAssumptions`, and `Value`.
- README, roadmap, architecture overview, lib docs, and citation metadata
  describe the completed Stage 4 symbolic engine and the next Stage 5.

### Known limitations

- Polynomial GCD, exact division, and factorization are univariate over the
  rationals; multivariate GCD and factorization return
  `MathError::Unsupported`. Factorization extracts rational linear factors;
  a remaining higher-degree factor may still be reducible.
- Exact evaluation supports integer exponents up to absolute value 4096 and
  special exact function values only. Non-integer rational exponent
  evaluation and general exact transcendental values return
  `MathError::Unsupported`.
- Canonical product simplification cancels powers formally (`x * x^-1 = 1`);
  simplification is equivalent where all divisions and functions are defined.
- Equation solving returns real solutions. Higher-degree equations are
  solved only when rational roots reduce the remainder to degree at most two.
- Limits cover rational functions at finite points and infinity, finite
  `0/0` L'Hopital quotients up to 8 steps, and constant expressions.
  One-sided limits and general series methods are not implemented.
- Integration implements polynomial powers, powers of linear expressions,
  `1/x`, and `sin`, `cos`, `exp`, `log`, and `sqrt` of linear expressions.
- Differentiation of `abs` with a non-constant argument and of user-defined
  functions is unsupported.
- Benchmarks remain on a shared 2-vCPU VM with large spread; the Python
  comparison includes interpreter overhead and SymEngine 0.16 exposes only
  parse, differentiate, and expand from the compared cases.

## [0.3.1] - 2026-12-29

Stage 3 completion. Adds arbitrary-precision integers and rationals, a
numerical error bound, a CPU backend trait layer, repeated benchmark sampling
with external comparisons, and the Stage 4 symbolic-engine design.

### Added

- `tusi::BigInt`: arbitrary-precision signed integer stored inline for
  `i128` values and in base-`2^32` limbs otherwise. Supports `from_i128`,
  `to_i128`, `TryFrom` to `i128`, `abs`, `signum`, `checked_div`,
  `checked_rem`, `gcd`, `pow`, decimal `FromStr`/`Display`, operators, ordering,
  `Ring`, and `ExactScalar`.
- `tusi::BigRational`: canonical exact rational over `BigInt` with `new`,
  `from_integer`, `from_big_integer`, `numerator`, `denominator`,
  `is_integer`, `reciprocal`, `checked_div`, `From<Rational>`,
  `TryFrom<BigRational> for Rational`, `Field`, and `ExactScalar`.
- `tusi::numeric::ErrorBound`: conservative absolute error bound with
  `new`, `absolute`, `from_interval`, `checked_add`, `checked_mul_scalar`,
  `contains`, `Display`, and `Default`.
- `tusi::backend::CpuBackend<T>` and `ScalarBackend`: CPU backend trait layer
  for `dot`, `vector_add`, `matrix_multiply`, and `matrix_vector`, with
  shape errors as `MathError::Domain`.
- Design and ADR records: `docs/design/stage3-completion.md`,
  `docs/design/symbolic-engine.md`, ADR-0008, and ADR-0009.
- Tests: `tests/bignum.rs` (16), `tests/backend.rs` (4), two `ErrorBound`
  tests in `tests/numeric.rs`, and three new property tests in
  `tests/properties.rs`.
- Benchmark cases for `BigInt`, `BigRational`, and sparse-zero matrix
  multiplication; `benches/comparison.rs` compares with `num-rational 0.4.2`
  and `nalgebra 0.33.2` (dev-dependencies only).
- Five-run benchmark raw data, environment record, and
  `archives/benchmarks/v0.3.1-benchmark-report.md`.
- Example `examples/stage3_complete.rs`; release notes and archive.

### Changed

- Package version is now `0.3.1`.
- `lib.rs` re-exports `BigInt`, `BigRational`, `ParseBigIntError`,
  `ErrorBound`, `CpuBackend`, and `ScalarBackend`.
- README, roadmap, architecture overview, and citation metadata describe the
  completed Stage 3 and the next Stage 4 symbolic engine.

### Benchmarks and limits

- Benchmark reports now use median, minimum, maximum, and spread over five
  runs instead of one run. External comparison and the sparse-zero experiment
  are recorded in `archives/benchmarks/v0.3.1-benchmark-report.md`.
- `BigInt`/`BigRational` are `Clone`, not `Copy`, so the current linear types
  (bounded by `Copy`) do not accept them as scalars yet.
- `BigInt` division uses simple bitwise shift-subtract; no resource limit is
  imposed on integer size.

## [0.3.0] - 2026-12-29

Stage 3: Computational Infrastructure, partial release. Adds the approximate
numeric foundation, dynamic linear types, property tests, and a second
measured optimization.

### Added

- `tusi::numeric::Float`: finite IEEE 754 binary64 value with checked
  operations (`checked_add`, `checked_sub`, `checked_mul`, `checked_div`,
  `checked_sqrt`, `checked_neg`), `Display`, `FromStr`,
  `ParseFloatError`, and `ApproximateScalar`.
- `tusi::numeric::Interval`: closed interval with outward rounding
  (`new`, `from_point`, `lo`, `hi`, `midpoint`, `width`, `contains`,
  `intersects`, `checked_add`, `checked_sub`, `checked_mul`,
  `checked_div`).
- `tusi::numeric::next_up` and `next_down`: bit-level rounding helpers
  compatible with Rust 1.85.
- `tusi::numeric::PrecisionPolicy`: validated tolerances and `approx_eq`.
- `tusi::DVector<T>` and `tusi::DMatrix<T>`: dynamic-size linear types
  with checked shape methods returning `MathError::Domain`.
- Tests: `tests/numeric.rs` (11), `tests/dynamic_linear.rs` (6), and
  `tests/properties.rs` (7 `proptest` properties).
- `proptest = 1.6.0` dev-dependency (pinned for the Rust 1.85 MSRV).
- Design specifications for numeric infrastructure and dynamic linear
  algebra; ADR-0006 and ADR-0007.
- Benchmark cases for float, interval, and dynamic matrix operations;
  baseline, after data, environment, and optimization report for v0.3.0.
- Example `examples/stage3.rs`; release notes and archive.

### Changed

- Package version is now `0.3.0`.
- `lib.rs` re-exports `Float`, `Interval`, `PrecisionPolicy`, `DVector`, and
  `DMatrix`.
- README, roadmap, architecture overview, and citation metadata updated.

### Performance

- `Rational::checked_div` now cancels factors directly without building a
  reciprocal. Measured: `rational::div` 93.9 -> 78.1 ns/op (-17%),
  `dmatrix8x8::mul` 59779.7 -> 52827.0 ns/op (-12%). Single-run cloud VM
  data; see `archives/benchmarks/v0.3.0-optimization-report.md`.

### Known limitations

- Arbitrary-precision integer interfaces are not implemented in this
  release. It is the first item of the next release unit.
- Interval outward rounding is one-step conservative.
- Benchmarks are single-run with no confidence interval and no external
  comparison yet.

## [0.2.0] - 2026-12-29

Stage 2: Core Mathematical Structures. This release builds on v0.1.0 and adds
exact number types and static linear algebra.

### Added

- `tusi::Rational`: canonical exact rational with `i128` numerator and
  denominator, checked arithmetic (`checked_add`, `checked_sub`,
  `checked_mul`, `checked_div`, `checked_neg`, `reciprocal`), `Display`,
  `Hash`, and `Field` + `ExactScalar` implementations.
- `tusi::Complex<T>`: complex numbers with `conj`, `norm_squared`, exact
  arithmetic, `Display`, generic `Ring` for `T: Field + Copy`, and `Field`
  for `Complex<Rational>`.
- `tusi::Vector<T, N>`: static-size vectors with `zero`, `basis`, `get`,
  `dot`, `scale`, indexing, and componentwise arithmetic.
- `tusi::Matrix<T, R, C>`: static-size matrices with `zero`, `identity`,
  `get`, `transpose`, `trace`, 2x2 and 3x3 `determinant`, matrix
  multiplication, matrix-vector multiplication, scalar scaling, and
  indexing.
- Design specifications in `docs/design/number-types.md` and
  `docs/design/linear-algebra.md`.
- ADR-0004 (rational on `i128` with checked overflow) and ADR-0005 (static
  const-generic linear types first).
- Tests in `tests/number.rs` (12) and `tests/linear.rs` (10), plus doc tests.
- Benchmark suite `benches/baseline.rs`, baseline data, after data, and an
  optimization report under `archives/benchmarks/`.
- Example `examples/stage2.rs`.
- Release notes in `docs/releases/v0.2.0.md` and archive
  `archives/releases/v0.2.0.json`.

### Changed

- Package version is now `0.2.0`.
- `lib.rs` re-exports `Rational`, `Complex`, `Vector`, and `Matrix`.
- README, roadmap, and architecture overview describe the new types.

### Performance

- Removed the redundant third GCD in `Rational::checked_mul`. Measured on the
  v0.2.0 benchmark suite: `rational::mul` 132.8 -> 94.2 ns/op (-29%),
  `rational::div` 116.8 -> 91.6 ns/op (-22%), `complex::mul` 591.1 -> 454.1
  ns/op (-23%), `complex::div` 1042.9 -> 829.0 ns/op (-21%). See
  `archives/benchmarks/v0.2.0-optimization-report.md`. Single-run cloud VM
  measurements; no confidence interval.

### Known limitations

- Numerator and denominator use `i128`; larger values need an arbitrary
  precision type in v0.3.0.
- Operators on `Rational` and `Complex<Rational>` panic on overflow and
  division by zero; the checked methods return `MathError`.
- Vectors and matrices are static-size only. Dynamic-size types are planned
  for v0.3.0.
- Determinant is implemented for 2x2 and 3x3 only.
- No external library benchmark comparison yet.

## [0.1.0] - 2026-12-29

The first development release. This release is the project foundation
(Stage 1 of the project plan).

### Added

- `tusi::about_tusi()`, the first public function of the library. It returns
  an embedded English biography of Nasir al-Din al-Tusi as `&'static str`.
- History archive: `docs/history/nasir-al-din-al-tusi.md`,
  `docs/history/biography-sources.md`, and `docs/history/research-notes.md`.
- Foundational algebraic traits: `Zero`, `One`, `AdditiveSemigroup`,
  `AdditiveMonoid`, `AdditiveGroup`, `MultiplicativeSemigroup`,
  `MultiplicativeMonoid`, `Ring`, and `Field`.
- Exact and approximate scalar markers: `ExactScalar` and
  `ApproximateScalar`.
- `Ring` and `ExactScalar` implementations for `core::num::Wrapping<i64>`
  and `core::num::Wrapping<u64>`.
- `MathError` enum with `DivisionByZero`, `Domain`, `Overflow`, and
  `Unsupported` variants.
- Integration tests for the biography and for algebraic laws, including a
  complete `Field` implementation for the prime field `F_5` used as a law
  test.
- Documentation: README, architecture overview, foundation specification,
  three architecture decision records, release notes, and roadmap.
- Governance and GitHub files: dual licenses, contributing guide, code of
  conduct, security policy, citation metadata, CI and security workflows,
  issue templates, and pull request template.
- `scripts/check-version.sh` to reject versions at or above `1.0.0` and to
  check that the manifest and lockfile versions agree.

### Notes

- The crate forbids unsafe code with `#![forbid(unsafe_code)]`.
- The crate has no third-party dependencies in this release.
- `f64` does not implement `Field` or `ExactScalar`. Exact and approximate
  arithmetic stay separate.

[Unreleased]: https://github.com/sobhanmohammadi-dev/tusi/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/sobhanmohammadi-dev/tusi/releases/tag/v0.4.0
[0.3.1]: https://github.com/sobhanmohammadi-dev/tusi/releases/tag/v0.3.1
[0.3.0]: https://github.com/sobhanmohammadi-dev/tusi/releases/tag/v0.3.0
[0.2.0]: https://github.com/sobhanmohammadi-dev/tusi/releases/tag/v0.2.0
[0.1.0]: https://github.com/sobhanmohammadi-dev/tusi/releases/tag/v0.1.0
