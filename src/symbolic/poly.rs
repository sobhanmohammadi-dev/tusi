//! Sparse multivariate polynomials over exact rationals.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Add, Mul, Neg, Sub};

use crate::symbolic::expr::{Expr, ExprKind, Symbol, make_add, make_mul, make_pow};
use crate::{BigInt, BigRational, MathError, Zero};

/// A sparse polynomial with exact rational coefficients.
///
/// Variables are sorted and only variables that occur with a nonzero
/// exponent are stored. Zero coefficients are never stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Polynomial {
    vars: Vec<Symbol>,
    terms: BTreeMap<Vec<u32>, BigRational>,
}

impl Polynomial {
    /// Creates the zero polynomial.
    pub fn zero() -> Self {
        Self {
            vars: Vec::new(),
            terms: BTreeMap::new(),
        }
    }

    /// Creates a constant polynomial.
    pub fn constant(value: BigRational) -> Self {
        let mut terms = BTreeMap::new();
        if !value.is_zero() {
            terms.insert(Vec::new(), value);
        }
        Self {
            vars: Vec::new(),
            terms,
        }
    }

    /// Creates the polynomial that equals one symbol.
    pub fn variable(symbol: Symbol) -> Self {
        let mut terms = BTreeMap::new();
        terms.insert(vec![1], BigRational::ONE);
        Self {
            vars: vec![symbol],
            terms,
        }
    }

    /// Returns the sorted variable list.
    pub fn variables(&self) -> &[Symbol] {
        &self.vars
    }

    /// Returns the number of stored terms.
    pub fn term_count(&self) -> usize {
        self.terms.len()
    }

    /// Returns `true` when the polynomial is zero.
    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    pub(crate) fn is_constant_polynomial(&self) -> bool {
        self.vars.is_empty()
    }

    /// Iterates over exponent vectors and coefficients.
    pub fn terms(&self) -> impl Iterator<Item = (&[u32], &BigRational)> + '_ {
        self.terms
            .iter()
            .map(|(exponents, coeff)| (exponents.as_slice(), coeff))
    }

    /// Returns the total degree, or `None` for the zero polynomial.
    pub fn degree(&self) -> Option<u32> {
        self.terms
            .keys()
            .map(|exponents| exponents.iter().sum::<u32>())
            .max()
    }

    /// Returns the degree in one variable, or `None` for the zero polynomial.
    pub fn degree_in(&self, symbol: &Symbol) -> Option<u32> {
        if self.is_zero() {
            return None;
        }
        let Some(index) = self.vars.iter().position(|var| var == symbol) else {
            return Some(0);
        };
        self.terms
            .keys()
            .map(|exponents| exponents.get(index).copied().unwrap_or(0))
            .max()
    }

    /// Returns the constant term.
    pub fn constant_term(&self) -> BigRational {
        let key = vec![0; self.vars.len()];
        self.terms.get(&key).cloned().unwrap_or(BigRational::ZERO)
    }

    fn from_parts(vars: Vec<Symbol>, terms: BTreeMap<Vec<u32>, BigRational>) -> Self {
        let mut nonzero: BTreeMap<Vec<u32>, BigRational> = terms
            .into_iter()
            .filter(|(_, coeff)| !coeff.is_zero())
            .collect();
        if nonzero.is_empty() {
            return Self::zero();
        }
        let used: Vec<bool> = (0..vars.len())
            .map(|index| {
                nonzero
                    .keys()
                    .any(|key| key.get(index).copied().unwrap_or(0) > 0)
            })
            .collect();
        if used.iter().all(|flag| *flag) {
            return Self {
                vars,
                terms: nonzero,
            };
        }
        let kept: Vec<Symbol> = vars
            .iter()
            .zip(&used)
            .filter(|(_, flag)| **flag)
            .map(|(symbol, _)| symbol.clone())
            .collect();
        let mut reindexed = BTreeMap::new();
        for (key, coeff) in std::mem::take(&mut nonzero) {
            let new_key: Vec<u32> = key
                .into_iter()
                .zip(&used)
                .filter(|(_, flag)| **flag)
                .map(|(exponent, _)| exponent)
                .collect();
            reindexed.insert(new_key, coeff);
        }
        Self {
            vars: kept,
            terms: reindexed,
        }
    }

    fn union_vars(left: &[Symbol], right: &[Symbol]) -> Vec<Symbol> {
        let mut out = left.to_vec();
        for symbol in right {
            if !out.contains(symbol) {
                out.push(symbol.clone());
            }
        }
        out.sort();
        out
    }

    fn embed(&self, vars: &[Symbol]) -> BTreeMap<Vec<u32>, BigRational> {
        let positions: Vec<usize> = self
            .vars
            .iter()
            .map(|symbol| {
                vars.iter()
                    .position(|candidate| candidate == symbol)
                    .expect("variable in union")
            })
            .collect();
        let mut out = BTreeMap::new();
        for (key, coeff) in &self.terms {
            let mut embedded = vec![0_u32; vars.len()];
            for (old_index, exponent) in key.iter().enumerate() {
                embedded[positions[old_index]] = *exponent;
            }
            out.insert(embedded, coeff.clone());
        }
        out
    }

    fn add_with_limit(&self, other: &Self, max_terms: usize) -> Result<Self, MathError> {
        let vars = Self::union_vars(&self.vars, &other.vars);
        let mut terms = self.embed(&vars);
        for (key, coeff) in other.embed(&vars) {
            let entry = terms.entry(key).or_insert_with(|| BigRational::ZERO);
            *entry = entry.clone() + coeff;
        }
        terms.retain(|_, coeff| !coeff.is_zero());
        if terms.len() > max_terms {
            return Err(MathError::Unsupported {
                operation: "Polynomial::from_expr",
            });
        }
        Ok(Self::from_parts(vars, terms))
    }

    fn negate_coefficients(&self) -> Self {
        let terms = self
            .terms
            .iter()
            .map(|(key, coeff)| (key.clone(), -coeff.clone()))
            .collect();
        Self {
            vars: self.vars.clone(),
            terms,
        }
    }

    fn mul_with_limit(&self, other: &Self, max_terms: usize) -> Result<Self, MathError> {
        if self.is_zero() || other.is_zero() {
            return Ok(Self::zero());
        }
        let vars = Self::union_vars(&self.vars, &other.vars);
        let left = self.embed(&vars);
        let right = other.embed(&vars);
        let mut terms: BTreeMap<Vec<u32>, BigRational> = BTreeMap::new();
        for (left_key, left_coeff) in &left {
            for (right_key, right_coeff) in &right {
                let mut key = vec![0_u32; vars.len()];
                for index in 0..vars.len() {
                    key[index] = left_key[index].saturating_add(right_key[index]);
                }
                let entry = terms.entry(key).or_insert_with(|| BigRational::ZERO);
                *entry = entry.clone() + left_coeff.clone() * right_coeff.clone();
                if terms.len() > max_terms {
                    return Err(MathError::Unsupported {
                        operation: "Polynomial::from_expr",
                    });
                }
            }
        }
        terms.retain(|_, coeff| !coeff.is_zero());
        Ok(Self::from_parts(vars, terms))
    }

    pub(crate) fn pow_with_limit(
        &self,
        exponent: u32,
        max_terms: usize,
    ) -> Result<Self, MathError> {
        if exponent == 0 {
            return Ok(Self::constant(BigRational::ONE));
        }
        let mut result = Self::constant(BigRational::ONE);
        let mut factor = self.clone();
        let mut remaining = exponent;
        while remaining > 0 {
            if remaining & 1 == 1 {
                result = result.mul_with_limit(&factor, max_terms)?;
            }
            remaining >>= 1;
            if remaining > 0 {
                factor = factor.mul_with_limit(&factor, max_terms)?;
            }
        }
        Ok(result)
    }

    /// Converts a polynomial expression to a polynomial.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Unsupported`] when `expr` contains functions,
    /// non-polynomial powers, or division.
    pub fn from_expr(expr: &Expr) -> Result<Self, MathError> {
        Self::from_expr_bounded(expr, usize::MAX)
    }

    pub(crate) fn from_expr_bounded(expr: &Expr, max_terms: usize) -> Result<Self, MathError> {
        match &expr.kind {
            ExprKind::Integer(n) => Ok(Self::constant(BigRational::from_big_integer(n.clone()))),
            ExprKind::Rational(r) => Ok(Self::constant(r.clone())),
            ExprKind::Symbol(symbol) => Ok(Self::variable(symbol.clone())),
            ExprKind::Add(terms) => {
                let mut sum = Self::zero();
                for term in terms {
                    let next = Self::from_expr_bounded(term, max_terms)?;
                    sum = sum.add_with_limit(&next, max_terms)?;
                    if sum.term_count() > max_terms {
                        return Err(MathError::Unsupported {
                            operation: "Polynomial::from_expr",
                        });
                    }
                }
                Ok(sum)
            }
            ExprKind::Mul(factors) => {
                let mut product = Self::constant(BigRational::ONE);
                for factor in factors {
                    let next = Self::from_expr_bounded(factor, max_terms)?;
                    product = product.mul_with_limit(&next, max_terms)?;
                }
                Ok(product)
            }
            ExprKind::Pow(base, exponent) => {
                let base_poly = Self::from_expr_bounded(base, max_terms)?;
                let ExprKind::Integer(n) = &exponent.kind else {
                    return Err(MathError::Unsupported {
                        operation: "Polynomial::from_expr",
                    });
                };
                if n.is_negative() {
                    return Err(MathError::Unsupported {
                        operation: "Polynomial::from_expr",
                    });
                }
                let Some(exponent_value) = n.to_i128() else {
                    return Err(MathError::Unsupported {
                        operation: "Polynomial::from_expr",
                    });
                };
                if exponent_value > 100_000 {
                    return Err(MathError::Unsupported {
                        operation: "Polynomial::from_expr",
                    });
                }
                base_poly.pow_with_limit(exponent_value as u32, max_terms)
            }
            ExprKind::Function(_, _) => Err(MathError::Unsupported {
                operation: "Polynomial::from_expr",
            }),
        }
    }

    /// Converts the polynomial back to a canonical expression.
    pub fn to_expr(&self) -> Expr {
        let mut terms = Vec::with_capacity(self.terms.len());
        for (key, coeff) in &self.terms {
            let mut monomial = Vec::new();
            for (index, exponent) in key.iter().enumerate() {
                if *exponent > 0 {
                    let variable = Expr::symbol(self.vars[index].clone());
                    monomial.push(make_pow(variable, Expr::integer(*exponent as i128)));
                }
            }
            let base = if monomial.is_empty() {
                Expr::one()
            } else {
                make_mul(monomial)
            };
            terms.push(make_mul(vec![Expr::from_big_rational(coeff.clone()), base]));
        }
        make_add(terms)
    }

    fn make_monic(mut self) -> Self {
        if self.is_zero() {
            return self;
        }
        let leading = self
            .terms
            .iter()
            .next_back()
            .map(|(_, coeff)| coeff.clone())
            .unwrap_or(BigRational::ONE);
        if leading == BigRational::ONE {
            return self;
        }
        for coeff in self.terms.values_mut() {
            *coeff = coeff.clone() / leading.clone();
        }
        self
    }
}

impl Add for Polynomial {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        self.add_with_limit(&rhs, usize::MAX)
            .expect("unbounded addition cannot fail")
    }
}

impl Sub for Polynomial {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self.add_with_limit(&rhs.negate_coefficients(), usize::MAX)
            .expect("unbounded subtraction cannot fail")
    }
}

impl Neg for Polynomial {
    type Output = Self;

    fn neg(self) -> Self {
        self.negate_coefficients()
    }
}

impl Mul for Polynomial {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.mul_with_limit(&rhs, usize::MAX)
            .expect("unbounded multiplication cannot fail")
    }
}

pub(crate) fn dense_trim(coeffs: &mut Vec<BigRational>) {
    while matches!(coeffs.last(), Some(coeff) if coeff.is_zero()) {
        coeffs.pop();
    }
}

pub(crate) fn dense_eval(coeffs: &[BigRational], x: &BigRational) -> BigRational {
    let mut acc = BigRational::ZERO;
    for coeff in coeffs.iter().rev() {
        acc = acc * x.clone() + coeff.clone();
    }
    acc
}

/// Divides a dense polynomial by `x - root`; returns the quotient when exact.
pub(crate) fn dense_divide_linear(
    coeffs: &[BigRational],
    root: &BigRational,
) -> Option<Vec<BigRational>> {
    if coeffs.len() <= 1 {
        return None;
    }
    let degree = coeffs.len() - 1;
    let mut quotient = vec![BigRational::ZERO; degree];
    let mut carry = coeffs[degree].clone();
    quotient[degree - 1] = carry.clone();
    for index in (1..degree).rev() {
        carry = coeffs[index].clone() + carry.clone() * root.clone();
        quotient[index - 1] = carry.clone();
    }
    let remainder = coeffs[0].clone() + carry * root.clone();
    if remainder.is_zero() {
        dense_trim(&mut quotient);
        Some(quotient)
    } else {
        None
    }
}

fn dense_rem(mut left: Vec<BigRational>, right: &[BigRational]) -> Vec<BigRational> {
    let right_degree = right.len() - 1;
    let leading = &right[right_degree];
    while left.len() >= right.len() && !left.is_empty() {
        let left_degree = left.len() - 1;
        let shift = left_degree - right_degree;
        let factor = left[left_degree].clone() / leading.clone();
        for index in 0..=right_degree {
            left[shift + index] =
                left[shift + index].clone() - factor.clone() * right[index].clone();
        }
        dense_trim(&mut left);
    }
    left
}

fn dense_div_exact(
    numerator: &[BigRational],
    denominator: &[BigRational],
) -> Result<Vec<BigRational>, MathError> {
    if denominator.is_empty() {
        return Err(MathError::DivisionByZero);
    }
    if numerator.len() < denominator.len() {
        if numerator.is_empty() {
            return Ok(Vec::new());
        }
        return Err(MathError::Unsupported {
            operation: "Polynomial::div_exact",
        });
    }
    let denominator_degree = denominator.len() - 1;
    let leading = &denominator[denominator_degree];
    let mut remainder = numerator.to_vec();
    let mut quotient = vec![BigRational::ZERO; numerator.len() - denominator.len() + 1];
    while remainder.len() >= denominator.len() && !remainder.is_empty() {
        let remainder_degree = remainder.len() - 1;
        let shift = remainder_degree - denominator_degree;
        let factor = remainder[remainder_degree].clone() / leading.clone();
        quotient[shift] = factor.clone();
        for index in 0..=denominator_degree {
            remainder[shift + index] =
                remainder[shift + index].clone() - factor.clone() * denominator[index].clone();
        }
        dense_trim(&mut remainder);
    }
    if !remainder.is_empty() {
        return Err(MathError::Unsupported {
            operation: "Polynomial::div_exact",
        });
    }
    dense_trim(&mut quotient);
    Ok(quotient)
}

fn divisors(value: u64) -> Vec<u64> {
    let mut out = Vec::new();
    let mut divisor = 1_u64;
    while divisor.saturating_mul(divisor) <= value {
        if value % divisor == 0 {
            out.push(divisor);
            let other = value / divisor;
            if other != divisor {
                out.push(other);
            }
        }
        divisor += 1;
    }
    out.sort_unstable();
    out
}

fn bigint_magnitude_u64(value: &BigInt, limit: u64) -> Option<u64> {
    let small = value.to_i128()?;
    if small < 0 {
        return None;
    }
    let magnitude = small as u128;
    if magnitude > limit as u128 {
        return None;
    }
    Some(magnitude as u64)
}

pub(crate) fn dense_rational_roots(coeffs: &[BigRational]) -> Result<Vec<BigRational>, MathError> {
    let mut work = coeffs.to_vec();
    dense_trim(&mut work);
    if work.len() <= 1 {
        return Ok(Vec::new());
    }
    let mut roots = BTreeSet::new();
    while work.len() > 1 && work[0].is_zero() {
        roots.insert(BigRational::ZERO);
        work.remove(0);
    }
    if work.len() <= 1 {
        return Ok(roots.into_iter().collect());
    }
    let mut lcm = BigInt::ONE;
    for coeff in &work {
        let den = coeff.denominator().clone();
        let g = lcm.gcd(&den);
        lcm = (lcm / g) * den;
    }
    let mut integers: Vec<BigInt> = work
        .iter()
        .map(|coeff| coeff.numerator().clone() * (lcm.clone() / coeff.denominator().clone()))
        .collect();
    let mut content = BigInt::ZERO;
    for value in &integers {
        content = content.gcd(&value.abs());
    }
    if !content.is_zero() {
        for value in &mut integers {
            *value = value.clone() / content.clone();
        }
    }
    let constant = integers[0].abs();
    let leading = integers[integers.len() - 1].abs();
    let Some(constant_value) = bigint_magnitude_u64(&constant, 1_000_000_000) else {
        return Err(MathError::Unsupported {
            operation: "Polynomial::rational_roots",
        });
    };
    let Some(leading_value) = bigint_magnitude_u64(&leading, 1_000_000_000) else {
        return Err(MathError::Unsupported {
            operation: "Polynomial::rational_roots",
        });
    };
    let numerator_divisors = divisors(constant_value);
    let denominator_divisors = divisors(leading_value);
    let candidate_limit = 50_000_usize;
    let mut tested = 0_usize;
    for numerator in &numerator_divisors {
        for denominator in &denominator_divisors {
            let g = {
                let mut a = *numerator;
                let mut b = *denominator;
                while b != 0 {
                    let remainder = a % b;
                    a = b;
                    b = remainder;
                }
                a
            };
            let p = numerator / g;
            let q = denominator / g;
            for sign in [-1_i128, 1_i128] {
                tested += 1;
                if tested > candidate_limit {
                    return Err(MathError::Unsupported {
                        operation: "Polynomial::rational_roots",
                    });
                }
                let candidate = BigRational::new(
                    BigInt::from_i128(sign * p as i128),
                    BigInt::from_i128(q as i128),
                )
                .map_err(|_| MathError::DivisionByZero)?;
                if dense_eval(&work, &candidate).is_zero() {
                    roots.insert(candidate);
                }
            }
        }
    }
    Ok(roots.into_iter().collect())
}

impl Polynomial {
    pub(crate) fn to_dense_univariate(
        &self,
        operation: &'static str,
    ) -> Result<(Option<Symbol>, Vec<BigRational>), MathError> {
        if self.vars.len() > 1 {
            return Err(MathError::Unsupported { operation });
        }
        if self.is_zero() {
            return Ok((None, Vec::new()));
        }
        if self.vars.is_empty() {
            return Ok((None, vec![self.constant_term()]));
        }
        let maximum = self
            .terms
            .keys()
            .filter_map(|key| key.first().copied())
            .max()
            .unwrap_or(0);
        if maximum > 10_000 {
            return Err(MathError::Unsupported { operation });
        }
        let mut dense = vec![BigRational::ZERO; maximum as usize + 1];
        for (key, coeff) in &self.terms {
            let exponent = key.first().copied().unwrap_or(0) as usize;
            dense[exponent] = coeff.clone();
        }
        dense_trim(&mut dense);
        Ok((Some(self.vars[0].clone()), dense))
    }

    pub(crate) fn from_dense(var: Option<Symbol>, coeffs: Vec<BigRational>) -> Self {
        let mut coeffs = coeffs;
        dense_trim(&mut coeffs);
        if coeffs.is_empty() {
            return Self::zero();
        }
        let mut terms = BTreeMap::new();
        let vars: Vec<Symbol> = var.into_iter().collect();
        for (exponent, coeff) in coeffs.into_iter().enumerate() {
            if coeff.is_zero() {
                continue;
            }
            let key = if vars.is_empty() {
                Vec::new()
            } else {
                vec![exponent as u32]
            };
            terms.insert(key, coeff);
        }
        Self::from_parts(vars, terms)
    }

    /// Computes a monic greatest common divisor over the rationals.
    ///
    /// Univariate polynomials are supported exactly. Multivariate inputs
    /// return [`MathError::Unsupported`].
    pub fn gcd(&self, other: &Self) -> Result<Self, MathError> {
        if self.is_zero() && other.is_zero() {
            return Ok(Self::zero());
        }
        if self.is_zero() {
            return Ok(other.clone().make_monic());
        }
        if other.is_zero() {
            return Ok(self.clone().make_monic());
        }
        let (left_var, left) = self.to_dense_univariate("Polynomial::gcd")?;
        let (right_var, right) = other.to_dense_univariate("Polynomial::gcd")?;
        if left.len() <= 1 || right.len() <= 1 {
            return Ok(Self::constant(BigRational::ONE));
        }
        let (Some(left_var), Some(right_var)) = (left_var, right_var) else {
            return Ok(Self::constant(BigRational::ONE));
        };
        if left_var != right_var {
            return Ok(Self::constant(BigRational::ONE));
        }
        let mut a = left;
        let mut b = right;
        while !b.is_empty() {
            let remainder = dense_rem(a, &b);
            a = b;
            b = remainder;
        }
        Ok(Self::from_dense(Some(left_var), a).make_monic())
    }

    /// Divides by another univariate polynomial when the quotient is exact.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] for a zero divisor and
    /// [`MathError::Unsupported`] when the division is not exact or the
    /// inputs are not univariate in the same variable.
    pub fn div_exact(&self, other: &Self) -> Result<Self, MathError> {
        if other.is_zero() {
            return Err(MathError::DivisionByZero);
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        let (left_var, left) = self.to_dense_univariate("Polynomial::div_exact")?;
        let (right_var, right) = other.to_dense_univariate("Polynomial::div_exact")?;
        if right.len() == 1 {
            let inverse = right[0].reciprocal()?;
            let scaled = left
                .iter()
                .map(|coeff| coeff.clone() * inverse.clone())
                .collect();
            return Ok(Self::from_dense(left_var, scaled));
        }
        if left_var.is_none() || left_var != right_var {
            return Err(MathError::Unsupported {
                operation: "Polynomial::div_exact",
            });
        }
        let quotient = dense_div_exact(&left, &right)?;
        Ok(Self::from_dense(left_var, quotient))
    }

    /// Returns all distinct rational roots of a univariate polynomial.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Unsupported`] for multivariate inputs or when
    /// coefficient magnitudes exceed the root-search bounds.
    pub fn rational_roots(&self) -> Result<Vec<BigRational>, MathError> {
        let (_, coeffs) = self.to_dense_univariate("Polynomial::rational_roots")?;
        dense_rational_roots(&coeffs)
    }

    /// Divides by `x - root` when the root is exact.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Unsupported`] when the polynomial is not
    /// univariate or the remainder is nonzero.
    pub fn divide_by_linear(&self, root: &BigRational) -> Result<Self, MathError> {
        let (var, coeffs) = self.to_dense_univariate("Polynomial::divide_by_linear")?;
        let quotient = dense_divide_linear(&coeffs, root).ok_or(MathError::Unsupported {
            operation: "Polynomial::divide_by_linear",
        })?;
        Ok(Self::from_dense(var, quotient))
    }

    /// Extracts rational linear factors from a univariate polynomial.
    ///
    /// The product of the returned monic factors equals the monic form of
    /// `self`. Every rational root and factor `x` is extracted. A remaining
    /// factor of degree two or more is returned as one factor; irreducible
    /// factorization beyond rational linear factors is not implemented.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Domain`] for the zero polynomial and
    /// [`MathError::Unsupported`] for multivariate inputs or coefficient
    /// magnitudes above the root-search bounds.
    pub fn factor(&self) -> Result<Vec<Self>, MathError> {
        if self.is_zero() {
            return Err(MathError::Domain {
                operation: "Polynomial::factor",
                detail: "zero polynomial has no factorization",
            });
        }
        let (var, mut coeffs) = self.to_dense_univariate("Polynomial::factor")?;
        if coeffs.len() <= 1 {
            return Ok(vec![Self::constant(BigRational::ONE)]);
        }
        if coeffs.len() - 1 > 1000 {
            return Err(MathError::Unsupported {
                operation: "Polynomial::factor",
            });
        }
        let leading = coeffs.last().cloned().unwrap_or(BigRational::ONE);
        for coeff in &mut coeffs {
            *coeff = coeff.clone() / leading.clone();
        }
        let mut factors = Vec::new();
        let x_factor = Self::from_dense(var.clone(), vec![BigRational::ZERO, BigRational::ONE]);
        while coeffs.len() > 1 && coeffs[0].is_zero() {
            factors.push(x_factor.clone());
            coeffs.remove(0);
        }
        if coeffs.len() > 1 {
            let roots = dense_rational_roots(&coeffs)?;
            for root in roots {
                while coeffs.len() > 1 {
                    let Some(quotient) = dense_divide_linear(&coeffs, &root) else {
                        break;
                    };
                    factors.push(Self::from_dense(
                        var.clone(),
                        vec![-root.clone(), BigRational::ONE],
                    ));
                    coeffs = quotient;
                }
            }
        }
        if coeffs.len() > 1 {
            factors.push(Self::from_dense(var, coeffs));
        }
        if factors.is_empty() {
            factors.push(Self::constant(BigRational::ONE));
        }
        Ok(factors)
    }
}
