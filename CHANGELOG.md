# Changelog

All notable changes to Tusi are recorded in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/) inside the `0.x.y` series. No
version at or above `1.0.0` is permitted during development.

## [Unreleased]

No unreleased changes.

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

[Unreleased]: https://github.com/sobhanmohammadi-dev/tusi/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/sobhanmohammadi-dev/tusi/releases/tag/v0.3.0
[0.2.0]: https://github.com/sobhanmohammadi-dev/tusi/releases/tag/v0.2.0
[0.1.0]: https://github.com/sobhanmohammadi-dev/tusi/releases/tag/v0.1.0
