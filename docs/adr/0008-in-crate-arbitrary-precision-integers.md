# ADR-0008: In-crate arbitrary-precision integers

- Status: Accepted
- Date: 2026-12-29
- Release: v0.3.1

## Context

Stage 3 requires arbitrary-precision integer and rational interfaces. The
options are:

1. adopt `num-bigint` (optionally behind a feature flag), or
2. implement a minimal arbitrary-precision integer in the crate.

The project rules prefer no runtime dependency unless the project needs it,
forbid unsafe code, keep the Rust 1.85 MSRV, and require every limitation to
be documented. `num-bigint` is mature but adds a runtime dependency and its
own feature surface. The kernel operations needed by `BigRational` are
addition, subtraction, multiplication, division, remainder, GCD, comparison,
parsing, and decimal display.

## Decision

Implement `BigInt` in the crate (ADR-0008 option 2). Representation:

- values that fit in `i128` are stored inline;
- larger values are sign plus little-endian base-`2^32` limbs;
- zero is canonical (non-negative, no limbs);
- magnitude arithmetic uses add/sub, schoolbook multiplication, normalized
  bitwise long division with shift-subtract, and binary GCD;
- no runtime dependency is added.

`BigRational` is built on `BigInt` and implements `Field`.

`num-rational` and `nalgebra` are dev-dependencies for benchmarks only.

## Consequences

- The crate keeps "no runtime dependencies" and `#![forbid(unsafe_code)]`.
- Small integers avoid heap allocation; large integers work without code
  changes at call sites.
- The crate owns correctness and performance of the algorithms. Division is
  the simple shift-subtract algorithm, not a divide-and-conquer algorithm;
  it is documented as a limitation.
- `BigInt`/`BigRational` are `Clone`, not `Copy`, so existing linear types
  (bounded by `Copy`) do not accept them as scalars in this release.
- If profiling later shows the in-crate algorithms are too slow, replacing
  the internals with `num-bigint` behind a feature flag can be recorded in a
  new ADR without changing this public API.
