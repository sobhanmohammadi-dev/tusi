//! Equation solvers for polynomial, rational, and linear systems.

use std::collections::BTreeMap;

use crate::symbolic::Context;
use crate::symbolic::calculus::substitute;
use crate::symbolic::eval::exact_sqrt;
use crate::symbolic::expr::{Expr, ExprKind, Function, Symbol, make_add, make_mul, negate_expr};
use crate::symbolic::poly::{Polynomial, dense_divide_linear, dense_rational_roots, dense_trim};
use crate::{BigRational, MathError, Zero};

/// An equation `lhs = rhs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Equation {
    lhs: Expr,
    rhs: Expr,
}

impl Equation {
    /// Creates an equation from two expressions.
    pub fn new(lhs: Expr, rhs: Expr) -> Self {
        Self { lhs, rhs }
    }

    /// Returns the left side.
    pub fn lhs(&self) -> &Expr {
        &self.lhs
    }

    /// Returns the right side.
    pub fn rhs(&self) -> &Expr {
        &self.rhs
    }

    /// Returns `lhs - rhs` as a canonical expression.
    pub fn difference(&self) -> Expr {
        make_add(vec![self.lhs.clone(), negate_expr(self.rhs.clone())])
    }
}

/// A set of solutions for one equation over the real numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SolutionSet {
    /// No real solution exists.
    Empty,
    /// A finite set of exact solution expressions.
    Finite(Vec<Expr>),
    /// Every real number is a solution.
    AllReals,
    /// Every real number except the listed excluded values is a solution.
    AllRealsExcept(Vec<Expr>),
}

impl SolutionSet {
    /// Returns the listed solutions, when the set is listed explicitly.
    pub fn solutions(&self) -> Option<&[Expr]> {
        match self {
            Self::Finite(values) | Self::AllRealsExcept(values) => Some(values),
            Self::Empty | Self::AllReals => None,
        }
    }

    /// Returns `true` when the solution set is empty.
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
}

/// The result of solving a linear system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinearSystemSolution {
    /// The system is inconsistent.
    Empty,
    /// The system has one solution for every symbol.
    Unique(BTreeMap<Symbol, Expr>),
    /// The system has more than one solution.
    Infinite,
}

/// Converts an expression to a quotient of polynomials in one symbol.
pub(crate) fn rational_function(
    expr: &Expr,
    symbol: &Symbol,
    operation: &'static str,
) -> Result<(Polynomial, Polynomial), MathError> {
    let unsupported = || MathError::Unsupported { operation };
    match &expr.kind {
        ExprKind::Integer(n) => Ok((
            Polynomial::constant(BigRational::from_big_integer(n.clone())),
            Polynomial::constant(BigRational::ONE),
        )),
        ExprKind::Rational(r) => Ok((
            Polynomial::constant(r.clone()),
            Polynomial::constant(BigRational::ONE),
        )),
        ExprKind::Symbol(found) => {
            if found == symbol {
                Ok((
                    Polynomial::variable(found.clone()),
                    Polynomial::constant(BigRational::ONE),
                ))
            } else {
                Err(unsupported())
            }
        }
        ExprKind::Add(terms) => {
            let mut numerator = Polynomial::zero();
            let mut denominator = Polynomial::constant(BigRational::ONE);
            for term in terms {
                let (term_num, term_den) = rational_function(term, symbol, operation)?;
                numerator = numerator * term_den.clone() + term_num * denominator.clone();
                denominator = denominator * term_den;
            }
            Ok((numerator, denominator))
        }
        ExprKind::Mul(factors) => {
            let mut numerator = Polynomial::constant(BigRational::ONE);
            let mut denominator = Polynomial::constant(BigRational::ONE);
            for factor in factors {
                let (factor_num, factor_den) = rational_function(factor, symbol, operation)?;
                numerator = numerator * factor_num;
                denominator = denominator * factor_den;
            }
            Ok((numerator, denominator))
        }
        ExprKind::Pow(base, exponent) => {
            let (base_num, base_den) = rational_function(base, symbol, operation)?;
            let ExprKind::Integer(n) = &exponent.kind else {
                return Err(unsupported());
            };
            let Some(value) = n.to_i128() else {
                return Err(unsupported());
            };
            if value.unsigned_abs() > 1024 {
                return Err(unsupported());
            }
            let magnitude = value.unsigned_abs() as u32;
            if value >= 0 {
                let numerator = base_num
                    .pow_with_limit(magnitude, usize::MAX)
                    .map_err(|_| unsupported())?;
                let denominator = base_den
                    .pow_with_limit(magnitude, usize::MAX)
                    .map_err(|_| unsupported())?;
                Ok((numerator, denominator))
            } else {
                if base_num.is_zero() {
                    return Err(MathError::DivisionByZero);
                }
                let numerator = base_den
                    .pow_with_limit(magnitude, usize::MAX)
                    .map_err(|_| unsupported())?;
                let denominator = base_num
                    .pow_with_limit(magnitude, usize::MAX)
                    .map_err(|_| unsupported())?;
                Ok((numerator, denominator))
            }
        }
        ExprKind::Function(_, _) => Err(unsupported()),
    }
}

pub(crate) fn solve(
    equation: &Equation,
    symbol: &Symbol,
    ctx: &Context,
) -> Result<SolutionSet, MathError> {
    let operation = "Context::solve";
    let (left_num, left_den) = rational_function(&equation.lhs, symbol, operation)?;
    let (right_num, right_den) = rational_function(&equation.rhs, symbol, operation)?;
    let numerator = left_num * right_den.clone() - right_num * left_den.clone();
    let denominator = left_den * right_den;
    if denominator.is_zero() {
        return Err(MathError::Domain {
            operation,
            detail: "equation denominator is zero",
        });
    }
    if numerator.is_zero() {
        let excluded = if denominator.is_constant_polynomial() {
            Vec::new()
        } else {
            match solve_polynomial(&denominator, symbol)? {
                SolutionSet::Finite(roots) => roots,
                SolutionSet::Empty => Vec::new(),
                _ => return Err(MathError::Unsupported { operation }),
            }
        };
        return if excluded.is_empty() {
            Ok(SolutionSet::AllReals)
        } else {
            Ok(SolutionSet::AllRealsExcept(excluded))
        };
    }
    let gcd = numerator.gcd(&denominator)?;
    let reduced = numerator.div_exact(&gcd)?;
    let candidates = solve_polynomial(&reduced, symbol)?;
    let SolutionSet::Finite(roots) = candidates else {
        return Ok(candidates);
    };
    let denominator_expr = denominator.to_expr();
    let kept: Vec<Expr> = roots
        .into_iter()
        .filter(|root| {
            let substituted = substitute(&denominator_expr, symbol, root);
            !ctx.simplify(&substituted).is_zero()
        })
        .collect();
    if kept.is_empty() {
        Ok(SolutionSet::Empty)
    } else {
        Ok(SolutionSet::Finite(kept))
    }
}

fn solve_polynomial(poly: &Polynomial, symbol: &Symbol) -> Result<SolutionSet, MathError> {
    let operation = "Context::solve";
    if poly.variables().iter().any(|var| var != symbol) {
        return Err(MathError::Unsupported { operation });
    }
    let (_, mut coeffs) = poly.to_dense_univariate(operation)?;
    dense_trim(&mut coeffs);
    if coeffs.is_empty() {
        return Ok(SolutionSet::AllReals);
    }
    if coeffs.len() == 1 {
        return Ok(SolutionSet::Empty);
    }
    let mut roots = solve_dense(coeffs)?;
    roots.sort();
    roots.dedup();
    if roots.is_empty() {
        Ok(SolutionSet::Empty)
    } else {
        Ok(SolutionSet::Finite(roots))
    }
}

fn solve_dense(mut coeffs: Vec<BigRational>) -> Result<Vec<Expr>, MathError> {
    let operation = "Context::solve";
    dense_trim(&mut coeffs);
    if coeffs.len() <= 1 {
        return Ok(Vec::new());
    }
    if coeffs.len() == 2 {
        let root = -coeffs[0].clone() / coeffs[1].clone();
        return Ok(vec![Expr::from_big_rational(root)]);
    }
    if coeffs.len() == 3 {
        let a = coeffs[2].clone();
        let b = coeffs[1].clone();
        let c = coeffs[0].clone();
        let discriminant = b.clone() * b.clone() - BigRational::from_integer(4) * a.clone() * c;
        if discriminant.is_zero() {
            let denominator = BigRational::from_integer(2) * a;
            let root = -b / denominator;
            return Ok(vec![Expr::from_big_rational(root)]);
        }
        if discriminant.numerator().is_negative() {
            return Ok(Vec::new());
        }
        let denominator = BigRational::from_integer(2) * a;
        if let Some(root) = exact_sqrt(&discriminant) {
            let first = (-b.clone() + root.clone()) / denominator.clone();
            let second = (-b - root) / denominator;
            let mut roots = vec![
                Expr::from_big_rational(first),
                Expr::from_big_rational(second),
            ];
            roots.sort();
            roots.dedup();
            return Ok(roots);
        }
        let root_expr = Expr::function(Function::Sqrt, vec![Expr::from_big_rational(discriminant)]);
        let inverse_denominator = denominator.reciprocal()?;
        let minus_b = Expr::from_big_rational(-b);
        let plus = make_mul(vec![
            Expr::from_big_rational(inverse_denominator.clone()),
            make_add(vec![minus_b.clone(), root_expr.clone()]),
        ]);
        let minus = make_mul(vec![
            Expr::from_big_rational(inverse_denominator),
            make_add(vec![minus_b, negate_expr(root_expr)]),
        ]);
        let mut roots = vec![plus, minus];
        roots.sort();
        roots.dedup();
        return Ok(roots);
    }
    let rational = dense_rational_roots(&coeffs)?;
    let mut remaining = coeffs;
    let mut result = Vec::new();
    for root in rational {
        while remaining.len() > 1 {
            let Some(quotient) = dense_divide_linear(&remaining, &root) else {
                break;
            };
            result.push(Expr::from_big_rational(root.clone()));
            remaining = quotient;
        }
    }
    dense_trim(&mut remaining);
    if remaining.len() <= 1 {
        return Ok(result);
    }
    if remaining.len() <= 3 {
        let mut rest = solve_dense(remaining)?;
        result.append(&mut rest);
        return Ok(result);
    }
    Err(MathError::Unsupported { operation })
}

pub(crate) fn solve_linear_system(
    equations: &[Equation],
    symbols: &[Symbol],
) -> Result<LinearSystemSolution, MathError> {
    let operation = "Context::solve_linear_system";
    let count = symbols.len();
    let mut rows: Vec<Vec<BigRational>> = Vec::with_capacity(equations.len());
    for equation in equations {
        let difference = equation.difference();
        let poly =
            Polynomial::from_expr(&difference).map_err(|_| MathError::Unsupported { operation })?;
        if poly.degree().is_some_and(|degree| degree > 1) {
            return Err(MathError::Unsupported { operation });
        }
        if poly.variables().iter().any(|var| !symbols.contains(var)) {
            return Err(MathError::Unsupported { operation });
        }
        let mut row = vec![BigRational::ZERO; count + 1];
        for (key, coeff) in poly.terms() {
            let mut degree = 0_u32;
            let mut linear_term = None;
            for (index, exponent) in key.iter().enumerate() {
                if *exponent > 0 {
                    degree += *exponent;
                    linear_term = Some((index, *exponent));
                }
            }
            if degree == 0 {
                row[count] = row[count].clone() - coeff.clone();
            } else if degree == 1 {
                let Some((poly_index, exponent)) = linear_term else {
                    return Err(MathError::Unsupported { operation });
                };
                if exponent != 1 {
                    return Err(MathError::Unsupported { operation });
                }
                let symbol = &poly.variables()[poly_index];
                let Some(target) = symbols.iter().position(|candidate| candidate == symbol) else {
                    return Err(MathError::Unsupported { operation });
                };
                row[target] = row[target].clone() + coeff.clone();
            } else {
                return Err(MathError::Unsupported { operation });
            }
        }
        rows.push(row);
    }
    let row_count = rows.len();
    let mut pivot_row = 0_usize;
    let mut pivot_columns = Vec::new();
    for column in 0..count {
        let Some(found) = (pivot_row..row_count).find(|&row| !rows[row][column].is_zero()) else {
            continue;
        };
        rows.swap(pivot_row, found);
        let pivot = rows[pivot_row][column].clone();
        for entry in rows[pivot_row].iter_mut().take(count + 1).skip(column) {
            *entry = (*entry).clone() / pivot.clone();
        }
        for row in 0..row_count {
            if row == pivot_row || rows[row][column].is_zero() {
                continue;
            }
            let factor = rows[row][column].clone();
            for index in column..=count {
                let reduction = factor.clone() * rows[pivot_row][index].clone();
                rows[row][index] = rows[row][index].clone() - reduction;
            }
        }
        pivot_columns.push(column);
        pivot_row += 1;
        if pivot_row == row_count {
            break;
        }
    }
    for row in &rows {
        if row[..count].iter().all(|value| value.is_zero()) && !row[count].is_zero() {
            return Ok(LinearSystemSolution::Empty);
        }
    }
    if pivot_columns.len() < count {
        return Ok(LinearSystemSolution::Infinite);
    }
    let mut solution = BTreeMap::new();
    for (row_index, column) in pivot_columns.iter().enumerate() {
        solution.insert(
            symbols[*column].clone(),
            Expr::from_big_rational(rows[row_index][count].clone()),
        );
    }
    Ok(LinearSystemSolution::Unique(solution))
}
