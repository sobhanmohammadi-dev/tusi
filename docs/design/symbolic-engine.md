# Design specification: symbolic computation engine (v0.4.0)

- Status: Proposed design for Stage 4; no implementation in v0.3.1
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
- Benchmark cases mirrored in SymPy and SymEngine on the same inputs, with
  environment, commit hash, median, and spread archived.

## 10. Release phases

1. `v0.4.0` foundation: expression representation, parser, printer,
   evaluation, assumptions, limits, basic simplification, tests, benchmarks.
2. Later in Stage 4: polynomial algebra, calculus, solvers, serialization
   versioning, and broader comparisons. Each phase keeps the public API
   documented and tested.

The first implementation task after v0.3.1 is the expression representation
and parser, not a full computer algebra system in one step.
