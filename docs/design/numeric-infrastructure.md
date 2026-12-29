# Design specification: numeric infrastructure (v0.3.0)

- Status: Approved for implementation in v0.3.0
- Date: 2026-12-29
- Stage: 3 (Computational Infrastructure)

## 1. Purpose and scope

This module adds the approximate side of the library and keeps it separate
from exact arithmetic:

- `Float`: a finite IEEE 754 binary64 value with checked operations.
- `Interval`: a closed real interval `[lo, hi]` with outward rounding.
- `PrecisionPolicy`: tolerances for approximate comparison.

Floating-point types do not implement `Ring` or `Field` in this crate.
`Float` implements the `ApproximateScalar` marker only. Exact types keep
their exact traits.

## 2. Mathematical definitions

- A `Float` is an IEEE 754 binary64 number that is finite (not NaN, not
  infinite). It represents a real number with rounding to nearest, ties to
  even, as defined by IEEE 754.
- An `Interval` is a closed set `{x in R : lo <= x <= hi}` with finite
  endpoints `lo <= hi`. The width is `hi - lo`; the midpoint is
  `(lo + hi) / 2`, computed without overflow as `lo / 2 + hi / 2`.
- Outward rounding: a computed lower bound is replaced by the next
  representable float toward negative infinity, and an upper bound by the
  next representable float toward positive infinity.

## 3. Contracts and invariants

`Float`:

- Every `Float` is finite. `Float::new` rejects NaN and infinities.
- `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `checked_sqrt`
  return `Ok` only when the result is finite and defined.
- `checked_div` returns `MathError::DivisionByZero` when the divisor is
  `+0.0` or `-0.0`.
- `checked_sqrt` returns `MathError::Domain` for a negative argument.
- An operation whose result overflows to infinity returns
  `MathError::Overflow`.
- Rounding follows IEEE 754 round-to-nearest-ties-even. No wider precision
  is used internally.

`Interval`:

- Endpoints are finite and `lo <= hi`. `Interval::new` returns
  `MathError::Domain` for NaN or `lo > hi`, and `MathError::Overflow` for
  an infinite endpoint.
- The fundamental invariant: for every `x` in `self` and `y` in `rhs`, the
  exact real result `op(x, y)` lies in `self.op(rhs)` when that operation
  returns `Ok`.
- Outward rounding uses `next_down` / `next_up` on each computed endpoint.
  The implementation widens every endpoint by one representable value, even
  when the result is exact. This is conservative: it can make an interval
  wider than necessary, never narrower. The reason is that Rust does not
  expose the hardware rounding-direction control in safe stable code.
- `checked_div` returns `MathError::DivisionByZero` when the divisor interval
  contains zero (`rhs.lo <= 0 <= rhs.hi`).
- Any non-finite intermediate or result returns `MathError::Overflow`; a
  closed bounded interval is never silently replaced by an unbounded one.

`PrecisionPolicy`:

- `relative_tolerance >= 0`, `absolute_tolerance >= 0`, both finite, and
  `relative_tolerance <= 1`. Other values return `MathError::Domain`.
- `approx_eq(a, b)` is true when both values are finite and
  `|a - b| <= max(relative_tolerance * max(|a|, |b|), absolute_tolerance)`.
- `approx_eq` returns false for NaN or infinite inputs. It is not a
  transitive relation; document this for callers.

## 4. Public API

`tusi::numeric`:

- `Float`: `new`, `to_f64`, `zero`, `one`, `is_zero`, `is_negative`,
  `abs`, `checked_neg`, `checked_add`, `checked_sub`, `checked_mul`,
  `checked_div`, `checked_sqrt`, `PartialEq`, `PartialOrd`, `Display`,
  `FromStr`, `ApproximateScalar`.
- `Interval`: `new`, `from_point`, `lo`, `hi`, `midpoint`, `width`,
  `contains`, `intersects`, `checked_add`, `checked_sub`, `checked_mul`,
  `checked_div`, `Display`.
- `PrecisionPolicy`: `new`, `relative_tolerance`, `absolute_tolerance`,
  `approx_eq`, `DEFAULT`, `Default`.

## 5. Error semantics

| Condition | Result |
| --- | --- |
| NaN input to `Float::new` or `Interval::new` | `MathError::Domain` |
| Infinite input to `Float::new` | `MathError::Domain` |
| Infinite endpoint to `Interval::new` | `MathError::Overflow` |
| Result overflows to infinity | `MathError::Overflow` |
| Division by zero (float or interval containing zero) | `MathError::DivisionByZero` |
| Square root of a negative number | `MathError::Domain` |
| `lo > hi` for an interval | `MathError::Domain` |
| Negative tolerance or relative tolerance > 1 | `MathError::Domain` |
| Invalid float text in `FromStr` | error type `ParseFloatError` with `MathError` inside |

## 6. Edge cases

- Signed zero: `-0.0 == 0.0`. A zero divisor includes both signs.
  `Float::new(-0.0)` is valid.
- Subnormal numbers are valid finite values.
- `next_up(f64::MAX)` is positive infinity and `next_down(f64::MIN)` is
  negative infinity. The interval operations check this and return
  `MathError::Overflow`.
- `next_up(0.0) = f64::MIN_POSITIVE * EPSILON` (the smallest subnormal);
  `next_down(0.0)` is the negation of that value. `next_up(-0.0)` is the
  smallest positive subnormal.
- `Interval::midpoint` avoids overflow by halving before adding.
- `Interval::contains` is false for NaN.

## 7. Algorithm selection and complexity

- `Float` operations are one IEEE operation plus a finiteness check:
  `O(1)` time and space.
- `Interval` addition, subtraction: 2 endpoint operations plus widening.
  Multiplication and division: 4 products or quotients, min and max, then
  widening. All `O(1)`.
- `next_up` / `next_down` use bit manipulation of the IEEE 754
  representation via `to_bits` and `from_bits`. No `unsafe`.
- `PrecisionPolicy::approx_eq` is `O(1)`.

## 8. Dependencies

None. Rust 1.85 is the MSRV. The crate avoids `f64::next_up` because that
method became stable after 1.85; the local bit-level helpers are small and
tested.

## 9. Testing strategy

- `Float`: rejection of NaN and infinity, each checked operation, division
  by signed zero, square root of negative, overflow to infinity, signed
  zero, display and parse round trip, subnormal input.
- `Interval`: `next_up`/`next_down` values at 0, 1, and max; enclosure
  property for addition, subtraction, multiplication, and division over
  deterministic and property-based random inputs; division by an interval
  that contains zero; overflow handling; width, midpoint, contains,
  intersects.
- `PrecisionPolicy`: validation errors and `approx_eq` cases including
  zero, negative values, NaN, and infinity.
- Property tests with `proptest` (dev-dependency only). The library itself
  adds no runtime dependency.

## 10. Benchmarks

The v0.3.0 benchmark suite extends `benches/baseline.rs` with:

- `float::add`, `float::mul`, `float::div`
- `interval::add`, `interval::mul`, `interval::div`
- `dvector8x8` dynamic matrix multiplication for comparison with the static
  matrix baseline.

The raw baseline and after-optimization data and the environment are
archived under `archives/benchmarks/`.

## 11. Known limitations and alternatives

- No directed-rounding hardware mode; outward rounding is by one step, so
  intervals can be up to a few ulps wider than the tightest possible
  enclosure.
- No arbitrary-precision integer type in this release. It is the first task
  of the next release unit (see `docs/releases/v0.3.0.md`).
- No compensated (Kahan) arithmetic in this release.
- `Std` only. `no_std` support is not evaluated yet.
- Alternative rejected: implementing `Field` for `Float`. NaN and overflow
  break the laws, and `Float` is finite by construction; a separate checked
  API makes the failure modes explicit.
- Alternative rejected: using `f64::next_up` directly. It would raise the
  MSRV above 1.85.
