//! Differentiation, basic integration, substitution, and limits.

use crate::symbolic::Context;
use crate::symbolic::eval::{Assignment, eval_approx, eval_exact};
use crate::symbolic::expr::{
    Expr, ExprKind, Function, Symbol, make_add, make_mul, make_pow, negate_expr,
};
use crate::symbolic::poly::{Polynomial, dense_eval};
use crate::symbolic::simplify::known_real_expr;
use crate::symbolic::solve::rational_function;
use crate::{BigInt, BigRational, MathError, Zero};

fn half() -> Expr {
    Expr::from_big_rational(
        BigRational::new(BigInt::from_i128(1), BigInt::from_i128(2)).expect("nonzero denominator"),
    )
}

pub(crate) fn substitute(expr: &Expr, symbol: &Symbol, replacement: &Expr) -> Expr {
    match &expr.kind {
        ExprKind::Integer(_) | ExprKind::Rational(_) => expr.clone(),
        ExprKind::Symbol(found) => {
            if found == symbol {
                replacement.clone()
            } else {
                expr.clone()
            }
        }
        ExprKind::Add(terms) => make_add(
            terms
                .iter()
                .map(|term| substitute(term, symbol, replacement))
                .collect(),
        ),
        ExprKind::Mul(factors) => make_mul(
            factors
                .iter()
                .map(|factor| substitute(factor, symbol, replacement))
                .collect(),
        ),
        ExprKind::Pow(base, exponent) => make_pow(
            substitute(base, symbol, replacement),
            substitute(exponent, symbol, replacement),
        ),
        ExprKind::Function(function, args) => Expr::function(
            function.clone(),
            args.iter()
                .map(|arg| substitute(arg, symbol, replacement))
                .collect(),
        ),
    }
}

pub(crate) fn differentiate(
    expr: &Expr,
    symbol: &Symbol,
    ctx: &Context,
) -> Result<Expr, MathError> {
    let result = differentiate_node(expr, symbol, ctx)?;
    Ok(ctx.simplify(&result))
}

fn differentiate_node(expr: &Expr, symbol: &Symbol, ctx: &Context) -> Result<Expr, MathError> {
    match &expr.kind {
        ExprKind::Integer(_) | ExprKind::Rational(_) => Ok(Expr::zero()),
        ExprKind::Symbol(found) => Ok(if found == symbol {
            Expr::one()
        } else {
            Expr::zero()
        }),
        ExprKind::Add(terms) => {
            let mut derivatives = Vec::with_capacity(terms.len());
            for term in terms {
                derivatives.push(differentiate_node(term, symbol, ctx)?);
            }
            Ok(make_add(derivatives))
        }
        ExprKind::Mul(factors) => {
            if factors.is_empty() {
                return Ok(Expr::zero());
            }
            let mut accumulated = differentiate_node(&factors[0], symbol, ctx)?;
            let mut prefix = factors[0].clone();
            for factor in &factors[1..] {
                let derivative = differentiate_node(factor, symbol, ctx)?;
                let left = make_mul(vec![accumulated.clone(), factor.clone()]);
                let right = make_mul(vec![prefix.clone(), derivative]);
                accumulated = make_add(vec![left, right]);
                prefix = make_mul(vec![prefix, factor.clone()]);
            }
            Ok(accumulated)
        }
        ExprKind::Pow(base, exponent) => {
            let d_base = differentiate_node(base, symbol, ctx)?;
            let d_exponent = differentiate_node(exponent, symbol, ctx)?;
            if d_exponent.is_zero() {
                let lowered = make_add(vec![(**exponent).clone(), Expr::integer(-1)]);
                return Ok(make_mul(vec![
                    (**exponent).clone(),
                    make_pow((**base).clone(), lowered),
                    d_base,
                ]));
            }
            if d_base.is_zero() {
                if !known_real_expr(base, ctx) || !is_positive_base(base, ctx) {
                    return Err(MathError::Domain {
                        operation: "Context::differentiate",
                        detail: "variable exponent requires a positive base",
                    });
                }
                return Ok(make_mul(vec![
                    make_pow((**base).clone(), (**exponent).clone()),
                    Expr::function(Function::Log, vec![(**base).clone()]),
                    d_exponent,
                ]));
            }
            if !is_positive_base(base, ctx) {
                return Err(MathError::Unsupported {
                    operation: "Context::differentiate",
                });
            }
            let log_base = Expr::function(Function::Log, vec![(**base).clone()]);
            let first = make_mul(vec![d_exponent, log_base]);
            let second = make_mul(vec![
                (**exponent).clone(),
                d_base,
                make_pow((**base).clone(), Expr::integer(-1)),
            ]);
            Ok(make_mul(vec![
                make_pow((**base).clone(), (**exponent).clone()),
                make_add(vec![first, second]),
            ]))
        }
        ExprKind::Function(function, args) => {
            if matches!(function, Function::Other(_)) {
                return Err(MathError::Unsupported {
                    operation: "Context::differentiate",
                });
            }
            if args.len() != 1 {
                return Err(MathError::Domain {
                    operation: "Context::differentiate",
                    detail: "built-in function expects one argument",
                });
            }
            let arg = &args[0];
            let d_arg = differentiate_node(arg, symbol, ctx)?;
            match function {
                Function::Sin => Ok(make_mul(vec![
                    d_arg,
                    Expr::function(Function::Cos, vec![arg.clone()]),
                ])),
                Function::Cos => {
                    let negative_sin =
                        negate_expr(Expr::function(Function::Sin, vec![arg.clone()]));
                    Ok(make_mul(vec![d_arg, negative_sin]))
                }
                Function::Tan => {
                    let tangent = Expr::function(Function::Tan, vec![arg.clone()]);
                    let factor = make_add(vec![Expr::one(), make_pow(tangent, Expr::integer(2))]);
                    Ok(make_mul(vec![d_arg, factor]))
                }
                Function::Exp => Ok(make_mul(vec![
                    d_arg,
                    Expr::function(Function::Exp, vec![arg.clone()]),
                ])),
                Function::Log => Ok(make_mul(vec![
                    d_arg,
                    make_pow(arg.clone(), Expr::integer(-1)),
                ])),
                Function::Sqrt => {
                    let root = Expr::function(Function::Sqrt, vec![arg.clone()]);
                    Ok(make_mul(vec![
                        d_arg,
                        half(),
                        make_pow(root, Expr::integer(-1)),
                    ]))
                }
                Function::Abs => {
                    if d_arg.is_zero() {
                        Ok(Expr::zero())
                    } else {
                        Err(MathError::Unsupported {
                            operation: "Context::differentiate",
                        })
                    }
                }
                Function::Other(_) => unreachable!(),
            }
        }
    }
}

fn is_positive_base(expr: &Expr, ctx: &Context) -> bool {
    match &expr.kind {
        ExprKind::Integer(_) | ExprKind::Rational(_) => {
            matches!(expr.as_number(), Some(value) if value.numerator().is_positive())
        }
        ExprKind::Symbol(symbol) => ctx.assumptions(symbol).is_positive(),
        ExprKind::Function(Function::Exp, args) if args.len() == 1 => {
            known_real_expr(&args[0], ctx)
        }
        _ => false,
    }
}

fn linear_slope(
    expr: &Expr,
    symbol: &Symbol,
    ctx: &Context,
) -> Result<Option<BigRational>, MathError> {
    let derivative = differentiate(expr, symbol, ctx)?;
    if derivative.contains_symbol(symbol) {
        return Ok(None);
    }
    Ok(derivative.as_number())
}

pub(crate) fn integrate(expr: &Expr, symbol: &Symbol, ctx: &Context) -> Result<Expr, MathError> {
    let result = integrate_node(expr, symbol, ctx)?;
    Ok(ctx.simplify(&result))
}

fn integrate_node(expr: &Expr, symbol: &Symbol, ctx: &Context) -> Result<Expr, MathError> {
    if !expr.contains_symbol(symbol) {
        return Ok(make_mul(vec![expr.clone(), Expr::symbol(symbol.clone())]));
    }
    let unsupported = || MathError::Unsupported {
        operation: "Context::integrate",
    };
    match &expr.kind {
        ExprKind::Integer(_) | ExprKind::Rational(_) => Err(unsupported()),
        ExprKind::Symbol(found) => {
            if found != symbol {
                return Err(unsupported());
            }
            Ok(make_mul(vec![
                half(),
                make_pow(expr.clone(), Expr::integer(2)),
            ]))
        }
        ExprKind::Add(terms) => {
            let mut parts = Vec::with_capacity(terms.len());
            for term in terms {
                parts.push(integrate_node(term, symbol, ctx)?);
            }
            Ok(make_add(parts))
        }
        ExprKind::Mul(factors) => {
            let mut constants = Vec::new();
            let mut variables = Vec::new();
            for factor in factors {
                if factor.contains_symbol(symbol) {
                    variables.push(factor.clone());
                } else {
                    constants.push(factor.clone());
                }
            }
            if variables.len() != 1 {
                return Err(unsupported());
            }
            let inner = integrate_node(&variables[0], symbol, ctx)?;
            constants.push(inner);
            Ok(make_mul(constants))
        }
        ExprKind::Pow(base, exponent) => {
            if exponent.contains_symbol(symbol) {
                return Err(unsupported());
            }
            let Some(exp_value) = exponent.as_number() else {
                return Err(unsupported());
            };
            let Some(slope) = linear_slope(base, symbol, ctx)? else {
                return Err(unsupported());
            };
            if slope.is_zero() {
                return Err(unsupported());
            }
            let inverse_slope = slope.reciprocal()?;
            if exp_value == BigRational::from_integer(-1) {
                let log = Expr::function(Function::Log, vec![(**base).clone()]);
                return Ok(make_mul(vec![Expr::from_big_rational(inverse_slope), log]));
            }
            let new_exponent = exp_value + BigRational::ONE;
            let inverse_new = new_exponent.reciprocal()?;
            let coefficient = inverse_new.checked_div(&slope)?;
            Ok(make_mul(vec![
                Expr::from_big_rational(coefficient),
                make_pow((**base).clone(), Expr::from_big_rational(new_exponent)),
            ]))
        }
        ExprKind::Function(function, args) => {
            if matches!(function, Function::Other(_)) || args.len() != 1 {
                return Err(unsupported());
            }
            let arg = &args[0];
            if matches!(function, Function::Sqrt) {
                let rewritten = make_pow(arg.clone(), half());
                return integrate_node(&rewritten, symbol, ctx);
            }
            let Some(slope) = linear_slope(arg, symbol, ctx)? else {
                return Err(unsupported());
            };
            if slope.is_zero() {
                return Err(unsupported());
            }
            let inverse = slope.reciprocal()?;
            let base_integral = match function {
                Function::Sin => negate_expr(Expr::function(Function::Cos, vec![arg.clone()])),
                Function::Cos => Expr::function(Function::Sin, vec![arg.clone()]),
                Function::Exp => Expr::function(Function::Exp, vec![arg.clone()]),
                Function::Log => {
                    let log = Expr::function(Function::Log, vec![arg.clone()]);
                    let product = make_mul(vec![arg.clone(), log]);
                    make_add(vec![product, negate_expr(arg.clone())])
                }
                Function::Tan | Function::Abs | Function::Sqrt | Function::Other(_) => {
                    return Err(unsupported());
                }
            };
            Ok(make_mul(vec![
                Expr::from_big_rational(inverse),
                base_integral,
            ]))
        }
    }
}

/// A point toward which a limit is taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LimitPoint {
    /// A finite exact rational point.
    Finite(BigRational),
    /// Positive infinity.
    PositiveInfinity,
    /// Negative infinity.
    NegativeInfinity,
}

/// The result of a limit operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LimitResult {
    /// A finite limit, represented exactly when possible.
    Finite(Expr),
    /// The expression grows without bound in the positive direction.
    PositiveInfinity,
    /// The expression grows without bound in the negative direction.
    NegativeInfinity,
    /// No two-sided limit exists.
    DoesNotExist,
}

fn exact_at_point(
    expr: &Expr,
    symbol: &Symbol,
    point: &BigRational,
    ctx: &Context,
) -> Option<BigRational> {
    let substituted = substitute(expr, symbol, &Expr::from_big_rational(point.clone()));
    let simplified = ctx.simplify(&substituted);
    eval_exact(&simplified, &Assignment::new()).ok()
}

pub(crate) fn limit(
    expr: &Expr,
    symbol: &Symbol,
    point: &LimitPoint,
    ctx: &Context,
) -> Result<LimitResult, MathError> {
    if !expr.contains_symbol(symbol) {
        let simplified = ctx.simplify(expr);
        match eval_exact(&simplified, &Assignment::new()) {
            Ok(value) => return Ok(LimitResult::Finite(Expr::from_big_rational(value))),
            Err(MathError::Unsupported { .. }) => {
                eval_approx(&simplified, &Assignment::new())?;
                return Ok(LimitResult::Finite(simplified));
            }
            Err(err) => return Err(err),
        }
    }
    match point {
        LimitPoint::Finite(value) => limit_finite(expr, symbol, value, ctx),
        LimitPoint::PositiveInfinity | LimitPoint::NegativeInfinity => {
            limit_infinite(expr, symbol, point)
        }
    }
}

fn limit_finite(
    expr: &Expr,
    symbol: &Symbol,
    point: &BigRational,
    ctx: &Context,
) -> Result<LimitResult, MathError> {
    let substituted = substitute(expr, symbol, &Expr::from_big_rational(point.clone()));
    let simplified = ctx.simplify(&substituted);
    if let Ok(value) = eval_exact(&simplified, &Assignment::new()) {
        return Ok(LimitResult::Finite(Expr::from_big_rational(value)));
    }
    if eval_approx(&simplified, &Assignment::new()).is_ok() {
        return Ok(LimitResult::Finite(simplified));
    }
    match rational_function(expr, symbol, "Context::limit") {
        Ok((numerator, denominator)) => {
            return limit_rational_function(&numerator, &denominator, point);
        }
        Err(MathError::Unsupported { .. }) => {}
        Err(err) => return Err(err),
    }
    lhopital(expr, symbol, point, ctx)
}

fn limit_rational_function(
    numerator: &Polynomial,
    denominator: &Polynomial,
    point: &BigRational,
) -> Result<LimitResult, MathError> {
    if denominator.is_zero() {
        return Err(MathError::DivisionByZero);
    }
    let mut numerator = numerator.clone();
    let mut denominator = denominator.clone();
    if numerator.is_zero() {
        denominator = Polynomial::constant(BigRational::ONE);
    } else {
        let gcd = numerator.gcd(&denominator)?;
        numerator = numerator.div_exact(&gcd)?;
        denominator = denominator.div_exact(&gcd)?;
    }
    let (_, number_coeffs) = numerator.to_dense_univariate("Context::limit")?;
    let (_, denominator_coeffs) = denominator.to_dense_univariate("Context::limit")?;
    let number_value = dense_eval(&number_coeffs, point);
    let denominator_value = dense_eval(&denominator_coeffs, point);
    if !denominator_value.is_zero() {
        let value = number_value.checked_div(&denominator_value)?;
        return Ok(LimitResult::Finite(Expr::from_big_rational(value)));
    }
    let number_negative = number_value.numerator().is_negative();
    let (left_negative, right_negative) = pole_sides(&denominator_coeffs, point)?;
    let left = number_negative ^ left_negative;
    let right = number_negative ^ right_negative;
    if left == right {
        Ok(if right {
            LimitResult::NegativeInfinity
        } else {
            LimitResult::PositiveInfinity
        })
    } else {
        Ok(LimitResult::DoesNotExist)
    }
}

fn pole_sides(denominator: &[BigRational], point: &BigRational) -> Result<(bool, bool), MathError> {
    let mut chosen = None;
    for exponent in 1..=60_u32 {
        let spare = BigInt::from_i128(2).pow(exponent);
        let delta = BigRational::new(BigInt::ONE, spare).map_err(|_| MathError::DivisionByZero)?;
        let right_point = point.clone() + delta.clone();
        let left_point = point.clone() - delta;
        let right_value = dense_eval(denominator, &right_point);
        let left_value = dense_eval(denominator, &left_point);
        if !right_value.is_zero() && !left_value.is_zero() {
            chosen = Some((
                left_value.numerator().is_negative(),
                right_value.numerator().is_negative(),
            ));
        }
    }
    chosen.ok_or(MathError::Unsupported {
        operation: "Context::limit",
    })
}

fn limit_infinite(
    expr: &Expr,
    symbol: &Symbol,
    point: &LimitPoint,
) -> Result<LimitResult, MathError> {
    let (numerator, denominator) = rational_function(expr, symbol, "Context::limit")?;
    if denominator.is_zero() {
        return Err(MathError::DivisionByZero);
    }
    let (_, number_coeffs) = numerator.to_dense_univariate("Context::limit")?;
    let (_, denominator_coeffs) = denominator.to_dense_univariate("Context::limit")?;
    if number_coeffs.is_empty() {
        return Ok(LimitResult::Finite(Expr::zero()));
    }
    if denominator_coeffs.is_empty() {
        return Err(MathError::DivisionByZero);
    }
    let number_degree = number_coeffs.len() - 1;
    let denominator_degree = denominator_coeffs.len() - 1;
    if number_degree < denominator_degree {
        return Ok(LimitResult::Finite(Expr::zero()));
    }
    if number_degree == denominator_degree {
        let leading_number = number_coeffs.last().cloned().unwrap_or(BigRational::ZERO);
        let leading_denominator = denominator_coeffs
            .last()
            .cloned()
            .unwrap_or(BigRational::ONE);
        let ratio = leading_number.checked_div(&leading_denominator)?;
        return Ok(LimitResult::Finite(Expr::from_big_rational(ratio)));
    }
    let leading_number = number_coeffs.last().cloned().unwrap_or(BigRational::ZERO);
    let leading_denominator = denominator_coeffs
        .last()
        .cloned()
        .unwrap_or(BigRational::ONE);
    let ratio_negative =
        leading_number.numerator().is_negative() ^ leading_denominator.numerator().is_negative();
    let degree_difference = number_degree - denominator_degree;
    let negative = match point {
        LimitPoint::PositiveInfinity => ratio_negative,
        LimitPoint::NegativeInfinity => ratio_negative ^ (degree_difference % 2 == 1),
        LimitPoint::Finite(_) => unreachable!(),
    };
    Ok(if negative {
        LimitResult::NegativeInfinity
    } else {
        LimitResult::PositiveInfinity
    })
}

fn extract_ratio(expr: &Expr) -> Option<(Expr, Expr)> {
    let mut numerator = Vec::new();
    let mut denominator = Vec::new();
    match &expr.kind {
        ExprKind::Mul(factors) => {
            for factor in factors {
                match &factor.kind {
                    ExprKind::Pow(base, exponent) if matches!(exponent.as_number(), Some(value) if value.numerator().is_negative()) =>
                    {
                        let positive_exponent =
                            make_mul(vec![Expr::integer(-1), (**exponent).clone()]);
                        denominator.push(make_pow((**base).clone(), positive_exponent));
                    }
                    _ => numerator.push(factor.clone()),
                }
            }
        }
        ExprKind::Pow(base, exponent) if matches!(exponent.as_number(), Some(value) if value.numerator().is_negative()) =>
        {
            numerator.push(Expr::one());
            let positive_exponent = make_mul(vec![Expr::integer(-1), (**exponent).clone()]);
            denominator.push(make_pow((**base).clone(), positive_exponent));
        }
        _ => return None,
    }
    if denominator.is_empty() {
        return None;
    }
    Some((make_mul(numerator), make_mul(denominator)))
}

fn lhopital(
    expr: &Expr,
    symbol: &Symbol,
    point: &BigRational,
    ctx: &Context,
) -> Result<LimitResult, MathError> {
    let Some((mut numerator, mut denominator)) = extract_ratio(expr) else {
        return Err(MathError::Unsupported {
            operation: "Context::limit",
        });
    };
    for _ in 0..8 {
        let numerator_value = exact_at_point(&numerator, symbol, point, ctx);
        let denominator_value = exact_at_point(&denominator, symbol, point, ctx);
        match (numerator_value, denominator_value) {
            (Some(number), Some(den)) => {
                if !den.is_zero() {
                    let value = number.checked_div(&den)?;
                    return Ok(LimitResult::Finite(Expr::from_big_rational(value)));
                }
                if !number.is_zero() {
                    return Err(MathError::Unsupported {
                        operation: "Context::limit",
                    });
                }
                numerator = ctx.differentiate(&numerator, symbol)?;
                denominator = ctx.differentiate(&denominator, symbol)?;
            }
            _ => {
                return Err(MathError::Unsupported {
                    operation: "Context::limit",
                });
            }
        }
    }
    Err(MathError::Unsupported {
        operation: "Context::limit",
    })
}
