//! Guarded canonical simplification rules.

use crate::BigInt;
use crate::symbolic::Context;
use crate::symbolic::eval::exact_sqrt;
use crate::symbolic::expr::{Expr, ExprKind, Function, make_add, make_mul, make_pow, negate_expr};

pub(crate) fn simplify(expr: &Expr, ctx: &Context, max_passes: usize) -> Expr {
    let mut current = expr.clone();
    for _ in 0..max_passes {
        let next = simplify_node(&current, ctx);
        if next == current {
            break;
        }
        current = next;
    }
    current
}

fn simplify_node(expr: &Expr, ctx: &Context) -> Expr {
    match &expr.kind {
        ExprKind::Integer(_) | ExprKind::Rational(_) | ExprKind::Symbol(_) => expr.clone(),
        ExprKind::Add(terms) => {
            make_add(terms.iter().map(|term| simplify_node(term, ctx)).collect())
        }
        ExprKind::Mul(factors) => make_mul(
            factors
                .iter()
                .map(|factor| simplify_node(factor, ctx))
                .collect(),
        ),
        ExprKind::Pow(base, exponent) => {
            let base = simplify_node(base, ctx);
            let exponent = simplify_node(exponent, ctx);
            simplify_pow(base, exponent, ctx)
        }
        ExprKind::Function(function, args) => {
            let args: Vec<Expr> = args.iter().map(|arg| simplify_node(arg, ctx)).collect();
            simplify_function(function, args, ctx)
        }
    }
}

fn is_positive_number(expr: &Expr) -> bool {
    matches!(expr.as_number(), Some(value) if value.numerator().is_positive())
}

fn is_nonnegative_number(expr: &Expr) -> bool {
    matches!(expr.as_number(), Some(value) if !value.numerator().is_negative())
}

fn known_real(expr: &Expr, ctx: &Context) -> bool {
    match &expr.kind {
        ExprKind::Integer(_) | ExprKind::Rational(_) => true,
        ExprKind::Symbol(symbol) => ctx.assumptions(symbol).is_real(),
        _ => false,
    }
}

fn known_positive(expr: &Expr, ctx: &Context) -> bool {
    match &expr.kind {
        ExprKind::Integer(_) | ExprKind::Rational(_) => is_positive_number(expr),
        ExprKind::Symbol(symbol) => ctx.assumptions(symbol).is_positive(),
        ExprKind::Mul(factors) => {
            !factors.is_empty() && factors.iter().all(|factor| known_positive(factor, ctx))
        }
        ExprKind::Function(Function::Exp, args) if args.len() == 1 => known_real(&args[0], ctx),
        _ => false,
    }
}

pub(crate) fn known_real_expr(expr: &Expr, ctx: &Context) -> bool {
    known_real(expr, ctx)
}

/// Returns the positive form of a term when the term has a negative sign.
fn strip_negative(expr: &Expr) -> Option<Expr> {
    match &expr.kind {
        ExprKind::Integer(n) if n.is_negative() => Some(Expr::big_integer(-n.clone())),
        ExprKind::Rational(r) if r.numerator().is_negative() => {
            Some(Expr::from_big_rational(-r.clone()))
        }
        ExprKind::Mul(factors) => {
            let first = factors.first()?;
            let value = first.as_number()?;
            if !value.numerator().is_negative() {
                return None;
            }
            let mut rest = factors.clone();
            rest[0] = Expr::from_big_rational(-value);
            Some(make_mul(rest))
        }
        _ => None,
    }
}

fn simplify_pow(base: Expr, exponent: Expr, ctx: &Context) -> Expr {
    if let ExprKind::Pow(inner_base, inner_exponent) = &base.kind {
        if inner_exponent.is_number() && exponent.is_number() {
            let combined = make_mul(vec![(**inner_exponent).clone(), exponent.clone()]);
            return make_pow((**inner_base).clone(), combined);
        }
    }
    if let ExprKind::Function(Function::Sqrt, args) = &base.kind {
        if let Some(arg) = args.first() {
            if matches!(exponent.as_integer(), Some(value) if value == &BigInt::from_i128(2))
                && (known_positive(arg, ctx) || is_nonnegative_number(arg))
            {
                return arg.clone();
            }
        }
    }
    if let (Some(value), Some(exp_value)) = (base.as_number(), exponent.as_number()) {
        if !exp_value.is_integer()
            && exp_value.numerator() == &BigInt::from_i128(1)
            && exp_value.denominator() == &BigInt::from_i128(2)
        {
            if let Some(root) = exact_sqrt(&value) {
                return Expr::from_big_rational(root);
            }
        }
    }
    make_pow(base, exponent)
}

fn simplify_function(function: &Function, args: Vec<Expr>, ctx: &Context) -> Expr {
    if matches!(function, Function::Other(_)) {
        return Expr::function(function.clone(), args);
    }
    let Some(arg) = args.first().cloned() else {
        return Expr::function(function.clone(), args);
    };
    if args.len() != 1 {
        return Expr::function(function.clone(), args);
    }
    match function {
        Function::Sin => {
            if arg.is_zero() {
                return Expr::zero();
            }
            if let Some(positive) = strip_negative(&arg) {
                let inner = Expr::function(function.clone(), vec![positive]);
                return negate_expr(inner);
            }
        }
        Function::Cos => {
            if arg.is_zero() {
                return Expr::one();
            }
            if let Some(positive) = strip_negative(&arg) {
                return Expr::function(function.clone(), vec![positive]);
            }
        }
        Function::Tan => {
            if arg.is_zero() {
                return Expr::zero();
            }
            if let Some(positive) = strip_negative(&arg) {
                let inner = Expr::function(function.clone(), vec![positive]);
                return negate_expr(inner);
            }
        }
        Function::Exp => {
            if arg.is_zero() {
                return Expr::one();
            }
            if let ExprKind::Function(Function::Log, inner) = &arg.kind {
                if inner.len() == 1 && known_positive(&inner[0], ctx) {
                    return inner[0].clone();
                }
            }
        }
        Function::Log => {
            if arg.is_one() {
                return Expr::zero();
            }
            if let ExprKind::Function(Function::Exp, inner) = &arg.kind {
                if inner.len() == 1 && known_real(&inner[0], ctx) {
                    return inner[0].clone();
                }
            }
            if let ExprKind::Pow(base, exponent) = &arg.kind {
                if known_positive(base, ctx) && exponent.is_number() {
                    let log_base = Expr::function(function.clone(), vec![(**base).clone()]);
                    return make_mul(vec![(**exponent).clone(), log_base]);
                }
            }
            if let ExprKind::Mul(factors) = &arg.kind {
                if !factors.is_empty() && factors.iter().all(|f| known_positive(f, ctx)) {
                    let logs = factors
                        .iter()
                        .map(|factor| Expr::function(function.clone(), vec![factor.clone()]))
                        .collect();
                    return make_add(logs);
                }
            }
        }
        Function::Sqrt => {
            if let Some(value) = arg.as_number() {
                if let Some(root) = exact_sqrt(&value) {
                    return Expr::from_big_rational(root);
                }
            }
            if let ExprKind::Pow(base, exponent) = &arg.kind {
                if let Some(exp_int) = exponent.as_integer().and_then(|value| value.to_i128()) {
                    if exp_int > 0 && exp_int % 2 == 0 {
                        if let Some(half) = exp_int.checked_div(2) {
                            let inner = (**base).clone();
                            if let ExprKind::Symbol(symbol) = &inner.kind {
                                let assumptions = ctx.assumptions(symbol);
                                if assumptions.is_positive() {
                                    return make_pow(inner, Expr::integer(half));
                                }
                                if assumptions.is_negative() {
                                    let positive = negate_expr(inner);
                                    return make_pow(positive, Expr::integer(half));
                                }
                                if assumptions.is_real() {
                                    let absolute = Expr::function(Function::Abs, vec![inner]);
                                    return make_pow(absolute, Expr::integer(half));
                                }
                            }
                        }
                    }
                }
            }
        }
        Function::Abs => {
            if let Some(value) = arg.as_number() {
                let absolute = if value.numerator().is_negative() {
                    -value
                } else {
                    value
                };
                return Expr::from_big_rational(absolute);
            }
            if let Some(positive) = strip_negative(&arg) {
                return Expr::function(function.clone(), vec![positive]);
            }
            if matches!(arg.kind, ExprKind::Function(Function::Abs, _)) {
                return arg;
            }
            if let ExprKind::Symbol(symbol) = &arg.kind {
                let assumptions = ctx.assumptions(symbol);
                if assumptions.is_positive() {
                    return arg;
                }
                if assumptions.is_negative() {
                    return negate_expr(arg);
                }
            }
        }
        Function::Other(_) => {}
    }
    Expr::function(function.clone(), vec![arg])
}
