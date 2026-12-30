//! Symbolic computation engine.
//!
//! # Purpose
//!
//! This module provides canonical symbolic expressions, a bounded parser,
//! exact and approximate evaluation, guarded simplification, sparse
//! multivariate polynomials, differentiation, basic integration, basic
//! limits, equation solvers, and linear-system solvers.
//!
//! The engine has no runtime dependencies. It uses [`BigInt`](crate::BigInt)
//! and [`BigRational`] for exact arithmetic and
//! [`Float`] with [`ErrorBound`] for approximate evaluation.
//!
//! # Representation
//!
//! Expressions are canonical. Sums and products are flattened and sorted,
//! like terms are combined, numeric coefficients are folded, and powers of
//! the same base are combined. The internal expression variants are
//! private, so callers cannot build non-canonical expressions.
//!
//! # Examples
//!
//! ```
//! use tusi::symbolic::{Context, Equation, LimitPoint, LimitResult, Symbol};
//! use tusi::BigRational;
//!
//! let ctx = Context::new();
//! let x = Symbol::new("x").unwrap();
//!
//! let expr = ctx.parse("x^2 + 2*x + 1").unwrap();
//! let derivative = ctx.differentiate(&expr, &x).unwrap();
//! assert_eq!(derivative.to_string(), "2 + 2*x");
//!
//! let equation = Equation::new(ctx.parse("x^2 - 1").unwrap(), ctx.integer(0));
//! let solutions = ctx.solve(&equation, &x).unwrap();
//! assert_eq!(solutions.solutions().unwrap().len(), 2);
//!
//! let limit = ctx
//!     .limit(&ctx.parse("1/x").unwrap(), &x, &LimitPoint::PositiveInfinity)
//!     .unwrap();
//! assert_eq!(limit, LimitResult::Finite(tusi::symbolic::Expr::zero()));
//!
//! let value = ctx
//!     .eval(&ctx.parse("x^2").unwrap(), &tusi::symbolic::Assignment::new()
//!         .with_exact(x, BigRational::from_integer(3)))
//!     .unwrap();
//! assert_eq!(value.exact(), Some(&BigRational::from_integer(9)));
//! ```

mod calculus;
mod eval;
mod expr;
mod parse;
mod poly;
mod simplify;
mod solve;

use std::collections::BTreeMap;

use crate::numeric::{ErrorBound, Float};
use crate::{BigRational, MathError};

pub use calculus::{LimitPoint, LimitResult};
pub use eval::{Assignment, Value};
pub use expr::{Expr, Function, Symbol, SymbolAssumptions};
pub use parse::ParseError;
pub use poly::Polynomial;
pub use solve::{Equation, LinearSystemSolution, SolutionSet};

/// Prefix of the versioned expression serialization.
pub const SERIALIZATION_PREFIX: &str = "tusi-expr-v1:";

/// Resource limits for parsing, simplification, and expansion.
///
/// # Examples
///
/// ```
/// use tusi::symbolic::Limits;
///
/// let limits = Limits { max_depth: 8, ..Limits::default() };
/// assert_eq!(limits.max_depth, 8);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum input length in bytes for the parser.
    pub max_input_len: usize,
    /// Maximum token count for the parser.
    pub max_tokens: usize,
    /// Maximum nesting depth for the parser.
    pub max_depth: usize,
    /// Maximum number of expression nodes after parsing.
    pub max_nodes: usize,
    /// Maximum number of polynomial terms during expansion.
    pub max_expansion_terms: usize,
    /// Maximum number of simplification passes.
    pub max_simplify_passes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input_len: 4096,
            max_tokens: 2048,
            max_depth: 64,
            max_nodes: 4096,
            max_expansion_terms: 4096,
            max_simplify_passes: 16,
        }
    }
}

/// A symbolic computation context.
///
/// A context holds symbol assumptions and resource limits. Parsing,
/// simplification, evaluation, calculus, and solving use the context.
///
/// # Examples
///
/// ```
/// use tusi::symbolic::{Context, SymbolAssumptions};
/// use tusi::Symbol;
///
/// let ctx = Context::new().with_assumptions(
///     Symbol::new("x").unwrap(),
///     SymbolAssumptions::new().with_positive(),
/// );
/// let simplified = ctx.simplify(&ctx.parse("sqrt(x^2)").unwrap());
/// assert_eq!(simplified.to_string(), "x");
/// ```
#[derive(Clone, Debug)]
pub struct Context {
    assumptions: BTreeMap<Symbol, SymbolAssumptions>,
    limits: Limits,
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

impl Context {
    /// Creates a context with no assumptions and default limits.
    pub fn new() -> Self {
        Self {
            assumptions: BTreeMap::new(),
            limits: Limits::default(),
        }
    }

    /// Creates a context with the given resource limits.
    pub fn with_limits(limits: Limits) -> Self {
        Self {
            assumptions: BTreeMap::new(),
            limits,
        }
    }

    /// Returns the resource limits.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Adds or replaces the assumptions for a symbol.
    pub fn set_assumptions(&mut self, symbol: Symbol, assumptions: SymbolAssumptions) {
        self.assumptions.insert(symbol, assumptions);
    }

    /// Adds or replaces assumptions and returns the context.
    pub fn with_assumptions(mut self, symbol: Symbol, assumptions: SymbolAssumptions) -> Self {
        self.set_assumptions(symbol, assumptions);
        self
    }

    /// Returns the assumptions for a symbol.
    ///
    /// A symbol without recorded assumptions returns
    /// [`SymbolAssumptions::new`].
    pub fn assumptions(&self, symbol: &Symbol) -> SymbolAssumptions {
        self.assumptions.get(symbol).copied().unwrap_or_default()
    }

    /// Creates a symbol expression from a name.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] when the name is not a valid symbol.
    pub fn symbol(&self, name: &str) -> Result<Expr, MathError> {
        Ok(Expr::symbol(Symbol::new(name)?))
    }

    /// Creates an integer expression.
    pub fn integer(&self, value: i128) -> Expr {
        Expr::integer(value)
    }

    /// Parses expression text with the context limits.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] for syntax errors and exceeded limits.
    pub fn parse(&self, input: &str) -> Result<Expr, ParseError> {
        parse::parse(input, &self.limits)
    }

    /// Parses a versioned serialized expression.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] when the version prefix is missing or the
    /// remaining text is not a valid expression.
    pub fn deserialize(&self, text: &str) -> Result<Expr, ParseError> {
        let Some(rest) = text.strip_prefix(SERIALIZATION_PREFIX) else {
            return Err(ParseError::Syntax {
                position: 0,
                reason: "missing serialization version prefix 'tusi-expr-v1:'".to_string(),
            });
        };
        parse::parse(rest, &self.limits).map_err(|err| err.offset(SERIALIZATION_PREFIX.len()))
    }

    /// Evaluates an expression.
    ///
    /// Exact mode is used when the assignment contains only exact values or
    /// is empty. Otherwise approximate mode is used and the result carries
    /// an error bound.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] for an unassigned symbol or a domain
    /// error, [`MathError::DivisionByZero`] for division by zero, and
    /// [`MathError::Unsupported`] for unsupported exact function values.
    pub fn eval(&self, expr: &Expr, assignment: &Assignment) -> Result<Value, MathError> {
        if assignment.all_exact() {
            eval::eval_exact(expr, assignment).map(Value::Exact)
        } else {
            let (value, bound) = eval::eval_approx(expr, assignment)?;
            Ok(Value::Approximate { value, bound })
        }
    }

    /// Evaluates an expression in exact rational mode.
    ///
    /// # Errors
    ///
    /// Returns [`MathError`] when a symbol has no exact value, a function
    /// value is not supported exactly, or division by zero occurs.
    pub fn eval_exact(
        &self,
        expr: &Expr,
        assignment: &Assignment,
    ) -> Result<BigRational, MathError> {
        eval::eval_exact(expr, assignment)
    }

    /// Evaluates an expression in approximate mode with an error bound.
    ///
    /// # Errors
    ///
    /// Returns [`MathError`] for unassigned symbols, domain errors, overflow,
    /// or unsupported operations.
    pub fn eval_approx(
        &self,
        expr: &Expr,
        assignment: &Assignment,
    ) -> Result<(Float, ErrorBound), MathError> {
        eval::eval_approx(expr, assignment)
    }

    /// Simplifies an expression with guarded canonical rules.
    ///
    /// The result is equivalent on the declared domain where all divisions
    /// and functions are defined. Rules that need an unknown assumption are
    /// not applied.
    pub fn simplify(&self, expr: &Expr) -> Expr {
        simplify::simplify(expr, self, self.limits.max_simplify_passes)
    }

    /// Expands an expression as a polynomial.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Unsupported`] when the expression is not a
    /// polynomial or the term limit is exceeded.
    pub fn expand(&self, expr: &Expr) -> Result<Expr, MathError> {
        let poly = Polynomial::from_expr_bounded(expr, self.limits.max_expansion_terms).map_err(
            |err| match err {
                MathError::Unsupported { .. } => MathError::Unsupported {
                    operation: "Context::expand",
                },
                other => other,
            },
        )?;
        Ok(poly.to_expr())
    }

    /// Replaces a symbol by another expression.
    pub fn substitute(&self, expr: &Expr, symbol: &Symbol, replacement: &Expr) -> Expr {
        calculus::substitute(expr, symbol, replacement)
    }

    /// Differentiates an expression with respect to a symbol.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Unsupported`] for user-defined functions and
    /// `abs` with a non-constant argument, and [`MathError::Domain`] for a
    /// variable exponent with a non-positive base.
    pub fn differentiate(&self, expr: &Expr, symbol: &Symbol) -> Result<Expr, MathError> {
        calculus::differentiate(expr, symbol, self)
    }

    /// Integrates an expression with respect to a symbol.
    ///
    /// This implements basic rules: polynomials, powers of linear
    /// expressions, `1/x`, `sin`, `cos`, `exp`, `log`, and `sqrt` of linear
    /// expressions.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Unsupported`] when no implemented rule applies.
    pub fn integrate(&self, expr: &Expr, symbol: &Symbol) -> Result<Expr, MathError> {
        calculus::integrate(expr, symbol, self)
    }

    /// Computes a basic limit.
    ///
    /// Rational functions are handled at finite points and at infinity.
    /// Finite `0/0` forms of quotients are handled by L'Hopital's rule up to
    /// a fixed number of steps. Other limits return
    /// [`MathError::Unsupported`].
    ///
    /// # Errors
    ///
    /// Returns [`MathError`] for domain errors, division by zero, or
    /// unsupported expressions.
    pub fn limit(
        &self,
        expr: &Expr,
        symbol: &Symbol,
        point: &LimitPoint,
    ) -> Result<LimitResult, MathError> {
        calculus::limit(expr, symbol, point, self)
    }

    /// Solves an equation for one symbol over the real numbers.
    ///
    /// Polynomial and rational equations are supported. Exact rational roots
    /// and quadratic irrational roots are returned. Equations that cannot be
    /// solved completely return [`MathError::Unsupported`].
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Unsupported`] for unsupported equations or
    /// symbols, and [`MathError::Domain`] for an undefined equation.
    pub fn solve(&self, equation: &Equation, symbol: &Symbol) -> Result<SolutionSet, MathError> {
        solve::solve(equation, symbol, self)
    }

    /// Solves a linear system over the rationals.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Unsupported`] when an equation is not linear in
    /// the given symbols.
    pub fn solve_linear_system(
        &self,
        equations: &[Equation],
        symbols: &[Symbol],
    ) -> Result<LinearSystemSolution, MathError> {
        solve::solve_linear_system(equations, symbols)
    }
}
