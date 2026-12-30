//! Symbolic expressions, symbols, assumptions, and canonical constructors.

use core::fmt;
use core::str::FromStr;
use std::collections::BTreeMap;

use crate::{BigInt, BigRational, MathError, Zero};

/// A symbol name used in symbolic expressions.
///
/// # Validity
///
/// A name starts with an ASCII letter or `_` and continues with ASCII
/// letters, digits, or `_`. Names are case-sensitive. Symbols are compared
/// and ordered by name.
///
/// # Examples
///
/// ```
/// use tusi::symbolic::Symbol;
///
/// let x = Symbol::new("x").unwrap();
/// assert_eq!(x.name(), "x");
/// assert!(Symbol::new("").is_err());
/// assert!(Symbol::new("1x").is_err());
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Symbol(String);

impl Symbol {
    /// Creates a validated symbol.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] when the name is empty, starts with a
    /// character other than an ASCII letter or `_`, or contains a character
    /// other than an ASCII letter, digit, or `_`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{MathError, Symbol};
    ///
    /// assert_eq!(Symbol::new("x_1").unwrap().name(), "x_1");
    /// assert!(matches!(Symbol::new("x+y"), Err(MathError::Domain { .. })));
    /// ```
    pub fn new(name: &str) -> Result<Self, MathError> {
        let mut bytes = name.bytes();
        let Some(first) = bytes.next() else {
            return Err(MathError::Domain {
                operation: "Symbol::new",
                detail: "symbol name is empty",
            });
        };
        if !(first.is_ascii_alphabetic() || first == b'_') {
            return Err(MathError::Domain {
                operation: "Symbol::new",
                detail: "symbol name must start with a letter or underscore",
            });
        }
        if !bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_') {
            return Err(MathError::Domain {
                operation: "Symbol::new",
                detail: "symbol name contains an invalid character",
            });
        }
        Ok(Self(name.to_string()))
    }

    /// Returns the symbol name.
    ///
    /// Cost: `O(1)`.
    pub fn name(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Symbol {
    type Err = MathError;

    /// Parses a validated symbol name.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::new(text)
    }
}

/// Assumptions about a symbol.
///
/// Unknown predicates are `false` in this structure; they mean "not known",
/// not "false". Each builder method adds a fact and its logical
/// consequences. For example, `positive` implies `real`, `complex`, and
/// `nonzero`; `integer` implies `rational`, `real`, and `complex`.
///
/// # Examples
///
/// ```
/// use tusi::symbolic::SymbolAssumptions;
///
/// let a = SymbolAssumptions::new().with_positive();
/// assert!(a.is_real());
/// assert!(a.is_nonzero());
/// assert!(a.is_positive());
/// assert!(!a.is_integer());
///
/// let n = SymbolAssumptions::new().with_integer();
/// assert!(n.is_rational());
/// assert!(n.is_real());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SymbolAssumptions {
    complex: bool,
    real: bool,
    rational: bool,
    integer: bool,
    positive: bool,
    negative: bool,
    nonzero: bool,
}

impl SymbolAssumptions {
    /// Creates assumptions with no known predicates.
    pub const fn new() -> Self {
        Self {
            complex: false,
            real: false,
            rational: false,
            integer: false,
            positive: false,
            negative: false,
            nonzero: false,
        }
    }

    /// Adds the fact that the symbol is complex.
    pub fn with_complex(mut self) -> Self {
        self.complex = true;
        self
    }

    /// Adds the fact that the symbol is real (and complex).
    pub fn with_real(mut self) -> Self {
        self.complex = true;
        self.real = true;
        self
    }

    /// Adds the fact that the symbol is rational (and real).
    pub fn with_rational(mut self) -> Self {
        self.complex = true;
        self.real = true;
        self.rational = true;
        self
    }

    /// Adds the fact that the symbol is an integer (and rational).
    pub fn with_integer(mut self) -> Self {
        self.complex = true;
        self.real = true;
        self.rational = true;
        self.integer = true;
        self
    }

    /// Adds the fact that the symbol is positive (and real, nonzero).
    ///
    /// Clears a previous negative assumption.
    pub fn with_positive(mut self) -> Self {
        self.complex = true;
        self.real = true;
        self.nonzero = true;
        self.positive = true;
        self.negative = false;
        self
    }

    /// Adds the fact that the symbol is negative (and real, nonzero).
    ///
    /// Clears a previous positive assumption.
    pub fn with_negative(mut self) -> Self {
        self.complex = true;
        self.real = true;
        self.nonzero = true;
        self.negative = true;
        self.positive = false;
        self
    }

    /// Adds the fact that the symbol is nonzero.
    pub fn with_nonzero(mut self) -> Self {
        self.nonzero = true;
        self
    }

    /// Returns `true` when the symbol is known to be complex.
    pub const fn is_complex(self) -> bool {
        self.complex
    }

    /// Returns `true` when the symbol is known to be real.
    pub const fn is_real(self) -> bool {
        self.real
    }

    /// Returns `true` when the symbol is known to be rational.
    pub const fn is_rational(self) -> bool {
        self.rational
    }

    /// Returns `true` when the symbol is known to be an integer.
    pub const fn is_integer(self) -> bool {
        self.integer
    }

    /// Returns `true` when the symbol is known to be positive.
    pub const fn is_positive(self) -> bool {
        self.positive
    }

    /// Returns `true` when the symbol is known to be negative.
    pub const fn is_negative(self) -> bool {
        self.negative
    }

    /// Returns `true` when the symbol is known to be nonzero.
    pub const fn is_nonzero(self) -> bool {
        self.nonzero
    }
}

/// Known elementary functions and user-defined function symbols.
///
/// Known functions take one argument. User-defined functions keep their
/// validated name and may take one or more arguments; evaluation and
/// differentiation of user-defined functions are unsupported.
///
/// # Examples
///
/// ```
/// use tusi::symbolic::Function;
///
/// assert_eq!(Function::from_name("sin"), Function::Sin);
/// assert_eq!(Function::from_name("f").name(), "f");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Function {
    /// Sine.
    Sin,
    /// Cosine.
    Cos,
    /// Tangent.
    Tan,
    /// Exponential.
    Exp,
    /// Natural logarithm.
    Log,
    /// Square root.
    Sqrt,
    /// Absolute value.
    Abs,
    /// User-defined function name.
    Other(String),
}

impl Function {
    /// Maps a name to a known function or a user-defined function name.
    pub fn from_name(name: &str) -> Self {
        match name {
            "sin" => Self::Sin,
            "cos" => Self::Cos,
            "tan" => Self::Tan,
            "exp" => Self::Exp,
            "log" => Self::Log,
            "sqrt" => Self::Sqrt,
            "abs" => Self::Abs,
            other => Self::Other(other.to_string()),
        }
    }

    /// Returns the printed name of the function.
    pub fn name(&self) -> &str {
        match self {
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Tan => "tan",
            Self::Exp => "exp",
            Self::Log => "log",
            Self::Sqrt => "sqrt",
            Self::Abs => "abs",
            Self::Other(name) => name,
        }
    }

    /// Returns `true` for the built-in functions.
    pub fn is_builtin(&self) -> bool {
        !matches!(self, Self::Other(_))
    }
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Canonical symbolic expression.
///
/// # Representation
///
/// The internal form is one of exact integers, exact non-integer rationals,
/// symbols, sums, products, powers, or functions. Expressions are
/// canonical:
///
/// - integers and rationals are folded into exact numbers;
/// - sums are flattened, like terms are combined, zero terms are removed,
///   and terms are sorted by a total structural order;
/// - products are flattened, numeric coefficients are combined and placed
///   first, powers of the same base are combined, and factors are sorted;
/// - powers with exponent `0` become `1`, and powers with exponent `1`
///   become the base (`0^0 = 1` for algebraic simplification); evaluation
///   and parsing reject division by a known zero.
///
/// Constructors (`Expr::integer`, [`crate::symbolic::Context::parse`], and
/// others) preserve these invariants. The internal variants are private so
/// callers cannot build non-canonical values.
///
/// # Serialization
///
/// [`Expr::serialize`] writes `tusi-expr-v1:<canonical text>`, and
/// `Context::deserialize` requires and removes that exact prefix before
/// parsing.
///
/// # Examples
///
/// ```
/// use tusi::symbolic::Context;
///
/// let ctx = Context::new();
/// let a = ctx.parse("x + x + 1").unwrap();
/// let b = ctx.parse("1 + 2*x").unwrap();
/// assert_eq!(a, b);
/// assert_eq!(a.to_string(), "1 + 2*x");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Expr {
    pub(crate) kind: ExprKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum ExprKind {
    Integer(BigInt),
    Rational(BigRational),
    Symbol(Symbol),
    Add(Vec<Expr>),
    Mul(Vec<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Function(Function, Vec<Expr>),
}

fn numeric_expr(value: BigRational) -> Expr {
    Expr::from_big_rational(value)
}

/// Splits a canonical term into its rational coefficient and optional base.
fn split_coefficient(term: Expr) -> (BigRational, Option<Expr>) {
    match term.kind {
        ExprKind::Integer(n) => (BigRational::from_big_integer(n), None),
        ExprKind::Rational(r) => (r, None),
        ExprKind::Mul(mut factors) => {
            if factors.is_empty() {
                (BigRational::ONE, None)
            } else if let Some(value) = factors[0].as_number() {
                let rest = factors.split_off(1);
                let base = match rest.len() {
                    0 => None,
                    1 => Some(rest.into_iter().next().expect("length one")),
                    _ => Some(Expr {
                        kind: ExprKind::Mul(rest),
                    }),
                };
                (value, base)
            } else {
                (
                    BigRational::ONE,
                    Some(Expr {
                        kind: ExprKind::Mul(factors),
                    }),
                )
            }
        }
        other => (BigRational::ONE, Some(Expr { kind: other })),
    }
}

pub(crate) fn make_add(mut terms: Vec<Expr>) -> Expr {
    let mut flat = Vec::new();
    let mut stack = terms.drain(..).rev().collect::<Vec<_>>();
    while let Some(term) = stack.pop() {
        match term.kind {
            ExprKind::Add(children) => {
                for child in children.into_iter().rev() {
                    stack.push(child);
                }
            }
            _ => flat.push(term),
        }
    }
    let mut constant = BigRational::ZERO;
    let mut by_base: BTreeMap<Expr, BigRational> = BTreeMap::new();
    for term in flat {
        let (coefficient, base) = split_coefficient(term);
        if coefficient.is_zero() {
            continue;
        }
        if let Some(base) = base {
            let entry = by_base.entry(base).or_insert_with(|| BigRational::ZERO);
            *entry = entry.clone() + coefficient;
        } else {
            constant = constant + coefficient;
        }
    }
    let mut out = Vec::new();
    if !constant.is_zero() {
        out.push(numeric_expr(constant));
    }
    for (base, coefficient) in by_base {
        if coefficient.is_zero() {
            continue;
        }
        let term = if coefficient == BigRational::ONE {
            base
        } else {
            make_mul(vec![numeric_expr(coefficient), base])
        };
        out.push(term);
    }
    out.sort();
    match out.len() {
        0 => Expr::zero(),
        1 => out.pop().expect("length one"),
        _ => Expr {
            kind: ExprKind::Add(out),
        },
    }
}

fn is_undefined_power(expr: &Expr) -> bool {
    if let ExprKind::Pow(base, exponent) = &expr.kind {
        if base.is_zero() {
            if let Some(value) = exponent.as_number() {
                return value.numerator().is_negative();
            }
        }
    }
    false
}

pub(crate) fn make_mul(mut factors: Vec<Expr>) -> Expr {
    let mut flat = Vec::new();
    let mut stack = factors.drain(..).rev().collect::<Vec<_>>();
    while let Some(factor) = stack.pop() {
        match factor.kind {
            ExprKind::Mul(children) => {
                for child in children.into_iter().rev() {
                    stack.push(child);
                }
            }
            _ => flat.push(factor),
        }
    }
    let undefined: Vec<Expr> = flat
        .iter()
        .filter(|factor| is_undefined_power(factor))
        .cloned()
        .collect();
    let mut coefficient = BigRational::ONE;
    let mut by_base: BTreeMap<Expr, Expr> = BTreeMap::new();
    for factor in flat {
        match factor.kind {
            ExprKind::Integer(n) => {
                coefficient = coefficient * BigRational::from_big_integer(n);
            }
            ExprKind::Rational(r) => {
                coefficient = coefficient * r;
            }
            ExprKind::Pow(base, exponent) => {
                let base = *base;
                let prior = by_base.remove(&base).unwrap_or_else(Expr::zero);
                let combined = make_add(vec![prior, *exponent]);
                if !combined.is_zero() {
                    by_base.insert(base, combined);
                }
            }
            other => {
                let base = Expr { kind: other };
                let prior = by_base.remove(&base).unwrap_or_else(Expr::zero);
                let combined = make_add(vec![prior, Expr::one()]);
                if !combined.is_zero() {
                    by_base.insert(base, combined);
                }
            }
        }
    }
    if coefficient.is_zero() {
        if undefined.is_empty() {
            return Expr::zero();
        }
        let mut factors = vec![Expr::zero()];
        factors.extend(undefined);
        factors.sort();
        return Expr {
            kind: ExprKind::Mul(factors),
        };
    }
    let mut out = Vec::new();
    let include_coefficient = coefficient != BigRational::ONE;
    if include_coefficient {
        out.push(numeric_expr(coefficient));
    }
    for (base, exponent) in by_base {
        if exponent.is_zero() {
            continue;
        }
        if exponent.is_one() {
            out.push(base);
        } else {
            out.push(make_pow(base, exponent));
        }
    }
    out.sort();
    match out.len() {
        0 => Expr::one(),
        1 => out.pop().expect("length one"),
        _ => Expr {
            kind: ExprKind::Mul(out),
        },
    }
}

fn is_zero_pow_value(base: &Expr, exponent: &Expr) -> bool {
    if !base.is_zero() {
        return false;
    }
    matches!(exponent.as_number(), Some(value) if value.numerator().is_positive())
}

const MAX_FOLD_EXPONENT: i128 = 64;

/// Computes `base^exponent` for an integer exponent when it is small.
fn rational_pow_integer(base: &BigRational, exponent: i128) -> Option<BigRational> {
    if exponent == 0 {
        return Some(BigRational::ONE);
    }
    if base.is_zero() {
        if exponent < 0 {
            return None;
        }
        return Some(BigRational::ZERO);
    }
    if exponent.unsigned_abs() > MAX_FOLD_EXPONENT as u128 {
        return None;
    }
    if base.numerator().to_i128().is_none() || base.denominator().to_i128().is_none() {
        return None;
    }
    let e = exponent.unsigned_abs() as u32;
    let (num, den) = if exponent > 0 {
        (base.numerator().pow(e), base.denominator().pow(e))
    } else {
        (base.denominator().pow(e), base.numerator().pow(e))
    };
    BigRational::new(num, den).ok()
}

pub(crate) fn make_pow(base: Expr, exponent: Expr) -> Expr {
    if exponent.is_zero() {
        return Expr::one();
    }
    if exponent.is_one() {
        return base;
    }
    if base.is_one() {
        return Expr::one();
    }
    if is_zero_pow_value(&base, &exponent) {
        return Expr::zero();
    }
    if let (Some(b), Some(e)) = (base.as_number(), exponent.as_number()) {
        if e.is_integer() {
            if let Some(value) = e.numerator().to_i128() {
                if let Some(result) = rational_pow_integer(&b, value) {
                    return numeric_expr(result);
                }
            }
        }
    }
    Expr {
        kind: ExprKind::Pow(Box::new(base), Box::new(exponent)),
    }
}

pub(crate) fn negate_expr(value: Expr) -> Expr {
    match value.kind {
        ExprKind::Integer(n) => {
            let negated = -n;
            Expr::big_integer(negated)
        }
        ExprKind::Rational(r) => Expr::from_big_rational(-r),
        other => make_mul(vec![Expr::integer(-1), Expr { kind: other }]),
    }
}

impl Expr {
    /// The constant zero.
    pub fn zero() -> Self {
        Self::integer(0)
    }

    /// The constant one.
    pub fn one() -> Self {
        Self::integer(1)
    }

    /// Creates an integer expression from an `i128`.
    pub fn integer(n: i128) -> Self {
        Self {
            kind: ExprKind::Integer(BigInt::from_i128(n)),
        }
    }

    /// Creates an integer expression from a [`BigInt`].
    pub fn big_integer(n: BigInt) -> Self {
        Self {
            kind: ExprKind::Integer(n),
        }
    }

    /// Creates an exact rational expression.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `den` is zero, or
    /// [`MathError::Overflow`] when normalization of `i128::MIN` overflows.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::symbolic::Expr;
    ///
    /// assert_eq!(Expr::rational(4, 2).unwrap(), Expr::integer(2));
    /// assert_eq!(Expr::rational(1, 2).unwrap().to_string(), "1/2");
    /// assert!(Expr::rational(1, 0).is_err());
    /// ```
    pub fn rational(num: i128, den: i128) -> Result<Self, MathError> {
        let value = BigRational::new(BigInt::from_i128(num), BigInt::from_i128(den))?;
        Ok(Self::from_big_rational(value))
    }

    /// Creates a canonical expression from a [`BigRational`].
    ///
    /// Integer-valued rationals become integer expressions.
    pub fn from_big_rational(value: BigRational) -> Self {
        if value.is_integer() {
            Self {
                kind: ExprKind::Integer(value.numerator().clone()),
            }
        } else {
            Self {
                kind: ExprKind::Rational(value),
            }
        }
    }

    /// Creates a symbol expression.
    pub fn symbol(symbol: Symbol) -> Self {
        Self {
            kind: ExprKind::Symbol(symbol),
        }
    }

    pub(crate) fn function(function: Function, args: Vec<Expr>) -> Self {
        Self {
            kind: ExprKind::Function(function, args),
        }
    }

    /// Returns `true` when the expression is exactly zero.
    pub fn is_zero(&self) -> bool {
        matches!(&self.kind, ExprKind::Integer(n) if n.is_zero())
    }

    /// Returns `true` when the expression is exactly one.
    pub fn is_one(&self) -> bool {
        matches!(&self.kind, ExprKind::Integer(n) if n == &BigInt::ONE)
    }

    /// Returns `true` when the expression is an integer or rational number.
    pub fn is_number(&self) -> bool {
        matches!(self.kind, ExprKind::Integer(_) | ExprKind::Rational(_))
    }

    /// Returns the integer value when the expression is an integer literal.
    pub fn as_integer(&self) -> Option<&BigInt> {
        match &self.kind {
            ExprKind::Integer(n) => Some(n),
            _ => None,
        }
    }

    /// Returns the exact numeric value when the expression is a number.
    pub fn as_number(&self) -> Option<BigRational> {
        match &self.kind {
            ExprKind::Integer(n) => Some(BigRational::from_big_integer(n.clone())),
            ExprKind::Rational(r) => Some(r.clone()),
            _ => None,
        }
    }

    /// Returns the symbol when the expression is a symbol.
    pub fn as_symbol(&self) -> Option<&Symbol> {
        match &self.kind {
            ExprKind::Symbol(symbol) => Some(symbol),
            _ => None,
        }
    }

    /// Returns the number of expression nodes.
    ///
    /// A literal or symbol counts as one node; a composite node counts as
    /// one plus its children.
    pub fn node_count(&self) -> usize {
        match &self.kind {
            ExprKind::Integer(_) | ExprKind::Rational(_) | ExprKind::Symbol(_) => 1,
            ExprKind::Add(terms) | ExprKind::Mul(terms) => {
                1 + terms.iter().map(Self::node_count).sum::<usize>()
            }
            ExprKind::Pow(base, exponent) => 1 + base.node_count() + exponent.node_count(),
            ExprKind::Function(_, args) => 1 + args.iter().map(Self::node_count).sum::<usize>(),
        }
    }

    /// Returns a versioned stable serialization.
    ///
    /// The result starts with `tusi-expr-v1:` followed by canonical text.
    /// Use `Context::deserialize` to parse it back.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::symbolic::Context;
    ///
    /// let ctx = Context::new();
    /// let expr = ctx.parse("x^2 + 1/2").unwrap();
    /// let text = expr.serialize();
    /// assert!(text.starts_with("tusi-expr-v1:"));
    /// assert_eq!(ctx.deserialize(&text).unwrap(), expr);
    /// ```
    pub fn serialize(&self) -> String {
        format!("tusi-expr-v1:{self}")
    }

    /// Returns `true` when the expression contains `symbol`.
    pub fn contains_symbol(&self, symbol: &Symbol) -> bool {
        match &self.kind {
            ExprKind::Integer(_) | ExprKind::Rational(_) => false,
            ExprKind::Symbol(found) => found == symbol,
            ExprKind::Add(terms) | ExprKind::Mul(terms) => {
                terms.iter().any(|term| term.contains_symbol(symbol))
            }
            ExprKind::Pow(base, exponent) => {
                base.contains_symbol(symbol) || exponent.contains_symbol(symbol)
            }
            ExprKind::Function(_, args) => args.iter().any(|arg| arg.contains_symbol(symbol)),
        }
    }
}

fn write_pow(base: &Expr, exponent: &Expr, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let base_needs_parens = match &base.kind {
        ExprKind::Integer(n) => n.is_negative(),
        ExprKind::Symbol(_) | ExprKind::Function(_, _) => false,
        _ => true,
    };
    if base_needs_parens {
        f.write_str("(")?;
        write_prec(base, 0, f)?;
        f.write_str(")")?;
    } else {
        write_prec(base, 4, f)?;
    }
    f.write_str("^")?;
    let exponent_needs_parens = !matches!(&exponent.kind, ExprKind::Integer(n) if !n.is_negative());
    if exponent_needs_parens {
        f.write_str("(")?;
        write_prec(exponent, 0, f)?;
        f.write_str(")")?;
    } else {
        write_prec(exponent, 4, f)?;
    }
    Ok(())
}

fn write_prec(expr: &Expr, parent_prec: u8, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let my_prec = match &expr.kind {
        ExprKind::Integer(_)
        | ExprKind::Rational(_)
        | ExprKind::Symbol(_)
        | ExprKind::Function(_, _) => 4,
        ExprKind::Pow(_, _) => 3,
        ExprKind::Mul(_) => 2,
        ExprKind::Add(_) => 1,
    };
    let parens = my_prec < parent_prec;
    if parens {
        f.write_str("(")?;
    }
    match &expr.kind {
        ExprKind::Integer(n) => write!(f, "{n}")?,
        ExprKind::Rational(r) => write!(f, "{r}")?,
        ExprKind::Symbol(symbol) => write!(f, "{symbol}")?,
        ExprKind::Add(terms) => {
            for (index, term) in terms.iter().enumerate() {
                let (negative, positive) = positive_term(term);
                if index == 0 {
                    if negative {
                        f.write_str("-")?;
                    }
                } else if negative {
                    f.write_str(" - ")?;
                } else {
                    f.write_str(" + ")?;
                }
                write_prec(&positive, 1, f)?;
            }
        }
        ExprKind::Mul(factors) => {
            let mut start = 0;
            if let Some(first) = factors.first() {
                if matches!(&first.kind, ExprKind::Integer(n) if n == &BigInt::from_i128(-1)) {
                    f.write_str("-")?;
                    start = 1;
                }
            }
            for (offset, factor) in factors[start..].iter().enumerate() {
                if offset > 0 {
                    f.write_str("*")?;
                }
                write_prec(factor, 2, f)?;
            }
        }
        ExprKind::Pow(base, exponent) => write_pow(base, exponent, f)?,
        ExprKind::Function(function, args) => {
            write!(f, "{function}(")?;
            for (index, arg) in args.iter().enumerate() {
                if index > 0 {
                    f.write_str(", ")?;
                }
                write_prec(arg, 0, f)?;
            }
            f.write_str(")")?;
        }
    }
    if parens {
        f.write_str(")")?;
    }
    Ok(())
}

/// Splits a canonical term into a sign flag and a positive form.
fn positive_term(term: &Expr) -> (bool, Expr) {
    match &term.kind {
        ExprKind::Integer(n) if n.is_negative() => (true, Expr::big_integer(-n.clone())),
        ExprKind::Rational(r) if r.numerator().is_negative() => {
            (true, Expr::from_big_rational(-r.clone()))
        }
        ExprKind::Mul(factors) => {
            if let Some(first) = factors.first() {
                if let Some(value) = first.as_number() {
                    if value.numerator().is_negative() {
                        let mut rest = factors.clone();
                        rest[0] = numeric_expr(-value);
                        return (true, make_mul(rest));
                    }
                }
            }
            (false, term.clone())
        }
        _ => (false, term.clone()),
    }
}

impl fmt::Display for Expr {
    /// Formats the expression as canonical text that the parser accepts.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_prec(self, 0, f)
    }
}
