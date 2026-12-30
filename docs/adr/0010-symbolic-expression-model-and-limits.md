# ADR-0010: Canonical symbolic expression model and resource limits

- Status: Accepted
- Date: 2026-12-30
- Release: v0.4.0

## Context

Stage 4 requires a symbolic expression representation, parser, printer,
versioned serialization, assumptions, simplification, polynomial algebra,
calculus, and solvers. The crate has no runtime dependencies and forbids
unsafe code. The engine must be deterministic, bounded in resource use, and
must not build non-canonical expressions that break algebraic invariants.

## Decision

- Implement the engine in `tusi::symbolic` inside the existing crate, as
  planned in `docs/design/symbolic-engine.md` and ADR-0002.
- Store the expression variants in a private `ExprKind` enum behind a public
  `Expr` wrapper. Expressions are constructed only through canonical
  constructors:
  - integers and rationals are folded into exact numbers;
  - sums and products are flattened, combined, zero terms removed, and sorted
    by the derived total structural order;
  - numeric coefficients are placed first in products and powers of the same
    base are combined;
  - `0^0 = 1`, `x^0 = 1`, `x^1 = x`, `0^positive = 0`;
  - numeric power folding is limited to integer exponents with absolute value
    at most 64.
- Cancel powers formally in products (`x * x^-1 = 1`). Document that
  simplification is equivalent where all divisions and functions are defined,
  and make evaluation return `MathError::DivisionByZero` for a zero base with a
  negative exponent.
- Keep a zero coefficient product when it contains a known undefined power
  such as `0^-1`, so substitution and limits do not silently turn an undefined
  expression into zero.
- Use `Context` to hold symbol assumptions and `Limits`
  (`max_input_len`, `max_tokens`, `max_depth`, `max_nodes`,
  `max_expansion_terms`, `max_simplify_passes`). Parsing checks input length,
  token count, nesting depth, and final node count. Expansion checks term
  count during polynomial multiplication.
- Serialize with the version prefix `tusi-expr-v1:` followed by canonical
  text. Deserialization requires that exact prefix.
- Evaluate in exact `BigRational` mode or approximate `Float` + `ErrorBound`
  mode. Exact mode supports integer exponents up to absolute value 4096,
  rational arithmetic, and special exact function values. Approximate mode
  propagates conservative absolute bounds with upward rounding.
- Implement univariate polynomial GCD, exact division, rational roots, and
  partial factorization over `BigRational`; multivariate GCD, factorization,
  and unsupported equation degrees return `MathError::Unsupported`.
- Keep solvers over the real numbers; return exact symbolic `sqrt`
  expressions for quadratic irrational roots.

## Consequences

- Callers cannot build invalid expression trees, so equality and canonical
  ordering are structural and deterministic.
- Formal cancellation means `x/x` simplifies to `1` even when evaluating at
  `x = 0` would be undefined. Rational equations handle original denominator
  exclusions explicitly in the solver.
- Resource limits prevent stack overflow and expansion bombs for configured
  inputs; they are explicit context settings rather than global state.
- The engine has no runtime dependencies and remains a module until a real
  boundary justifies a separate crate.
- Symbolic benchmarks compare Tusi with equivalent SymPy and SymEngine cases
  through a separate Python script; Python interpreter overhead and different
  algorithms are documented limitations of that comparison.
