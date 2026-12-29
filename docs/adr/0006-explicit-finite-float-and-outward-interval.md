# ADR-0006: Explicit finite Float and outward-rounded Interval

- Status: Accepted
- Date: 2026-12-29
- Release: v0.3.0

## Context

Stage 3 requires floating-point infrastructure with explicit numerical
semantics and interval arithmetic with directed rounding. IEEE 754 values
include NaN, infinities, and signed zero, and hardware rounding modes are
not controllable in safe stable Rust.

## Decision

1. `Float` wraps a finite `f64` only. Constructors and checked operations
   return `MathError` for NaN, infinities, overflow, division by zero, and
   domain errors. `Float` implements `ApproximateScalar` but not `Ring` or
   `Field`.
2. `Interval` is a closed bounded interval with finite endpoints. Each
   operation rounds the lower bound down and the upper bound up with
   `next_down` and `next_up`. The helpers use `f64::to_bits` /
   `f64::from_bits` to keep the MSRV at 1.85.
3. Every interval operation widens its endpoints by one step, even for
   exact results. This is conservative and correct without hardware
   rounding control. Any non-finite intermediate returns
   `MathError::Overflow`.

## Consequences

- No silent NaN or infinity in library results.
- Interval enclosures are always valid; they can be a few ulps wider than
  the tightest enclosure.
- Exact and approximate arithmetic stay separated by traits and types.
- A future backend can add tighter rounding with `fesetround` or
  compensated arithmetic behind the same API.
