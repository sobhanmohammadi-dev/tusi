# Design specification: symbolic computation engine (v0.4.0)

- Status: Approved and implemented in v0.4.0
- Date: 2026-12-29
- Stage: 4 (Symbolic Computation Engine)

## 1. Purpose and scope

Stage 4 adds a standalone symbolic computation engine. This document records
the design before any code, as required by the roadmap. The engine will be
released as v0.4.0 after v0.3.1 completes Stage 3.

Scope:

- expression representation and canonical ordering;
- expression input/output and serialization;
- evaluation over exact and approximate scalar models;
- simplification and term rewriting;
- polynomial algebra (multivariate polynomials, GCD, factorization);
- calculus (derivatives, limits with explicit domains, basic integration);
- equation solvers (polynomial, rational, and linear systems);
- assumptions about symbols (real/complex, positive, integer, nonzero);
- resource limits for parsing, rewriting, and expansion;
- benchmarks against SymPy and SymEngine on documented cases.

Out of scope for v0.4.0: arbitrary differential equations, heavy algebraic
number theory, symbolic summation with proofs, and code generation.

## 2. Architecture

The symbolic engine is a separate module (`tusi::symbolic`) in v0.4.0 and
will become its own crate when it needs independent versioning (ADR-0002).
It depends only on the crate's trait layer, `Rational`/`BigRational`, and the
error model. It does not depend on linear algebra, numerics, or higher
layers.

```text
tusi::symbolic
├── expr          expression arena, symbols, constants, ordering
├── parse         tokenizer and parser with explicit grammar and depth limits
├── eval          evaluation to exact/approximate values
├── simplify      canonical rewrite rules and guarded simplification
├── poly          sparse multivariate polynomials
├── calculus      derivative, limit, integral entry points
├── solve         equation and linear-system solvers
├── assumptions   symbol domains and query predicates
└── print         text output and stable serialization
```

## 3. Mathematical model

### Expressions

An expression is one of:

- `Integer(BigInt)`, `Rational(BigRational)` (exact literals);
- `Symbol(SymbolId)` with declared assumptions;
- `Add`, `Mul`, `Pow`, `Function(head, args)` in canonical form:
  - `Add` is flattened, sorted by canonical order, with numeric coefficients
    combined and zero coefficients removed;
  - `Mul` is flattened, sorted, numeric coefficient first, with powers of the
    same base combined;
  - `Pow(base, exponent)` keeps exact rational exponents reduced; `0^0`
    follows documented convention (`1` for algebraic simplification, error
    for evaluation where the domain excludes it);
  - `Function` covers known elementary functions (`sin`, `cos`, `tan`,
    `exp`, `log`, `sqrt`, `abs`) and user-declared function symbols.
- Canonical ordering is total and deterministic (structural order on
  discriminant, symbol identifier, exponent, then children).

### Assumptions

Each symbol has domain flags: `complex`, `real`, `rational`, `integer`, and
predicates `positive`, `negative`, `nonzero`. Simplification rules that
require a domain (for example `sqrt(x^2) = abs(x)` or `log(exp(x)) = x`)
must check assumptions and return an unevaluated expression when a needed
predicate is unknown. Assumptions are never guessed from a variable name.

## 4. Contracts

- Parsing is deterministic and bounded by a maximum token count, expression
  depth, and input length. Exceeding a limit returns
  `MathError::Unsupported` or a dedicated `ParseError`; it never overflows
  the stack.
- Every rewrite rule is documented and tested for semantic preservation over
  its stated domains.
- `simplify` returns a mathematically equivalent expression on the declared
  domain. It may return an unsimplified equivalent form when a rule needs an
  unknown assumption.
- All division by a symbol or expression is checked; division by a known zero
  returns `MathError::DivisionByZero`.
- Serialization is versioned and round-trips through the parser.

## 5. Public API sketch (for v0.4.0)

```text
tusi::symbolic::{Expr, Symbol, SymbolAssumptions, Context}
Context::new()
Context::symbol("x") -> Result<Expr, MathError>
Context::integer(42) -> Expr
Context::parse("x^2 + 2*x + 1") -> Result<Expr, ParseError>
Expr::to_string() -> String            // canonical text
Expr::serialize() -> String            // versioned form
Context::eval(&expr, &Assignment) -> Result<Value, MathError>
Context::simplify(&expr) -> Expr
Context::differentiate(&expr, symbol) -> Result<Expr, MathError>
Context::solve(&equation, symbol) -> Result<SolutionSet, MathError>
```

## 6. Evaluation semantics

- Exact mode evaluates integers and rationals with `BigInt`/`BigRational`;
  overflowing fixed-width conversions return `MathError::Overflow`.
- Approximate mode uses `Float`/`Interval` and returns an `ErrorBound` with
  the result when the caller requests error reporting.
- Unknown symbols make evaluation return `MathError::Domain` unless the
  expression is a polynomial evaluated by a dedicated solver path.

## 7. Algorithms and complexity

- Canonicalization: `O(n log n)` per flattened node for sorting.
- Simplification: repeated bottom-up passes with a documented pass limit;
  each pass is linear in expression size plus the cost of sort and combine.
- Sparse multivariate polynomials: maps from exponent vectors to
  coefficients; multiplication is `O(number of nonzero terms product)`.
- Polynomial GCD over `Q`: primitive pseudo-remainder sequence or modular
  GCD after profiling; must terminate on the documented coefficient domain.
- Differentiation: linear rules plus product, quotient, chain, and power
  rules, `O(n)` on expression size.
- Polynomial solving: exact rational root theorem and quadratic formula
  over exact fields; unsupported degrees return `MathError::Unsupported`.
- Rewriting and expansion obey explicit step and node limits.

## 8. Error semantics

| Condition | Result |
| --- | --- |
| Invalid token or syntax | `ParseError` with position and reason |
| Limit exceeded | `ParseError::Limit` or `MathError::Unsupported` |
| Division by zero expression | `MathError::DivisionByZero` |
| Unknown symbol in evaluation | `MathError::Domain` |
| Unsupported equation degree | `MathError::Unsupported` |
| Unknown domain for a simplification rule | leave expression unchanged |

## 9. Testing strategy

- Parser round trips and precedence tests (`2*x^2` versus `(2*x)^2`).
- Canonicalization invariants: idempotence, total order, flattened nodes.
- Rewrite-rule tests with both satisfying and violating assumptions.
- Differential tests against exact rational evaluation for polynomial
  identities.
- Property tests for polynomial ring laws and derivative linearity.
- Bounded-resource tests for deeply nested input and expansion bomb inputs.
- Symbolic benchmark cases for Tusi and equivalent documented cases in
  SymPy and SymEngine, with environment, commit hash, median, and spread
  archived.

## 10. Release phases

1. `v0.4.0` foundation: expression representation, parser, printer,
   evaluation, assumptions, limits, basic simplification, tests, benchmarks.
2. Later in Stage 4: polynomial algebra, calculus, solvers, serialization
   versioning, and broader comparisons. Each phase keeps the public API
   documented and tested.

The first implementation task after v0.3.1 is the expression representation
and parser, not a full computer algebra system in one step.

## 11. Implementation record (v0.4.0)

The engine is implemented in `tusi::symbolic` with these private modules and
public re-exports:

- `expr`: `Symbol`, `SymbolAssumptions`, `Function`, canonical `Expr`,
  `Display`, versioned serialization with prefix `tusi-expr-v1:`.
- `parse`: tokenizer and recursive-descent parser with `ParseError` and
  context limits (`Limits`).
- `eval`: `Value`, `Assignment`, exact rational evaluation and approximate
  evaluation with `Float` and `ErrorBound`.
- `simplify`: guarded bottom-up rewriting with a pass limit.
- `poly`: `Polynomial`, sparse multivariate polynomials over `BigRational`.
- `calculus`: differentiation, basic integration, substitution, and limits.
- `solve`: `Equation`, `SolutionSet`, `LinearSystemSolution`, polynomial,
  rational, and linear-system solving.
- `mod`: `Context`, `Limits`, re-exports, and the serialization prefix.

Public API differences from the sketch in section 5:

- `Context::parse` returns `Result<Expr, ParseError>` as specified;
  `ParseError` has `Syntax { position, reason }` and `Limit { position, limit }`
  forms.
- `Context::symbol` returns `Result<Expr, MathError>`; `Context::integer`
  returns `Expr`.
- `Context::eval` chooses exact mode when the assignment has only exact
  values or is empty; otherwise it uses approximate mode and returns
  `Value::Approximate { value, bound }`. `eval_exact` and `eval_approx` are
  explicit entry points.
- `Context::solve` takes an `Equation` (`lhs = rhs`) and one symbol.
- `Context::solve_linear_system`, `Context::limit`, `Context::integrate`,
  `Context::expand`, `Context::substitute`, and `Context::differentiate`
  are the calculus and solver entry points.

Implementation limits recorded for this release:

- Canonical numeric power folding is limited to integer exponents with
  absolute value at most 64. Exact evaluation computes integer exponents up
  to absolute value 4096. Non-integer rational exponent evaluation and exact
  transcendental function values other than special values
  (`sin(0)`, `cos(0)`, `tan(0)`, `exp(0)`, `log(1)`, perfect-square `sqrt`,
  `abs`) return `MathError::Unsupported`.
- Canonical product simplification cancels powers formally (`x * x^-1 = 1`).
  Simplification is equivalent where all divisions and functions are defined;
  evaluation at a zero base with a negative exponent returns
  `MathError::DivisionByZero`.
- Assumption-dependent rules require declared assumptions. They are never
  guessed from symbol names. Implemented guarded rules include `abs(x)`,
  `sqrt(x^2)`, `log(exp(x))`, `exp(log(x))`, `log(x^n)` for positive bases,
  and `log(x*y)` for positive factors.
- Polynomial GCD, exact division, and factorization operate on univariate
  polynomials over the rationals. Multivariate GCD and factorization return
  `MathError::Unsupported`. Factorization extracts `x` powers and all
  rational linear factors; a remaining factor of degree two or more is
  returned as one factor and can still be reducible. Irreducible
  factorization beyond rational linear factors is not implemented.
- Rational root search is bounded to constant and leading integer
  coefficient magnitudes at most `10^9` and at most 50,000 tested candidates.
- Equation solving returns real solutions. Quadratic irrational roots are
  returned as exact expressions with `sqrt`; higher-degree equations are
  solved only when rational roots reduce the remainder to degree at most two.
  Rational equations cancel polynomial factors and exclude values where the
  original denominator is zero; identities return `AllReals` or
  `AllRealsExcept`.
- Linear systems use exact rational Gauss-Jordan elimination. Non-linear
  equations return `MathError::Unsupported`; underdetermined systems return
  `LinearSystemSolution::Infinite` without a parameterization.
- Limits cover rational functions at finite points and at infinity, L'Hopital
  for finite `0/0` quotients up to 8 steps, and constant expressions. Other
  limits return `MathError::Unsupported`. One-sided limits are not part of
  the v0.4.0 API.
- Integration implements polynomial powers, powers of linear expressions,
  `1/x`, and `sin`, `cos`, `exp`, `log`, and `sqrt` of linear expressions.
  Other integrands return `MathError::Unsupported`.
- Differentiation of `abs` with a non-constant argument and of user-defined
  functions returns `MathError::Unsupported`.
- Expansion enforces `max_expansion_terms` during polynomial conversion and
  returns `MathError::Unsupported { operation: "Context::expand" }` when the
  limit is exceeded.
- Approximate evaluation returns conservative absolute error bounds built
  from rational-to-float conversion, first-order propagation, and upward
  rounding. The square root bound near zero is rejected when the input bound
  is nonzero.
- Benchmarks: Tusi symbolic benchmark in `benches/symbolic.rs`; external
  script `scripts/benchmark_symbolic.py` runs equivalent documented cases in
  SymPy and SymEngine when they are installed. Five-run medians, spread,
  environment, and commit are archived under `archives/benchmarks/`.

