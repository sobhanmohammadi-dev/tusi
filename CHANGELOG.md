# Changelog

All notable changes to Tusi are recorded in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/) inside the `0.x.y` series. No
version at or above `1.0.0` is permitted during development.

## [Unreleased]

No unreleased changes.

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

[Unreleased]: https://github.com/sobhanmohammadi-dev/tusi/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/sobhanmohammadi-dev/tusi/releases/tag/v0.1.0
