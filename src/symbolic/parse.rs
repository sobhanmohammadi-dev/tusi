//! Tokenizer and parser for canonical symbolic expressions.

use core::fmt;
use core::str::FromStr;

use crate::symbolic::Limits;
use crate::symbolic::expr::{Expr, Function, Symbol, make_add, make_mul, make_pow, negate_expr};
use crate::{BigInt, BigRational};

/// An error returned when parsing symbolic text fails.
///
/// # Examples
///
/// ```
/// use tusi::symbolic::{Context, ParseError};
///
/// let ctx = Context::new();
/// assert!(matches!(ctx.parse("x +"), Err(ParseError::Syntax { .. })));
/// assert!(ctx.parse("x + 1").is_ok());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The input has a syntax error at a byte position.
    Syntax {
        /// Byte offset into the input where the error was found.
        position: usize,
        /// Short description of the error.
        reason: String,
    },
    /// The input exceeds a configured resource limit.
    Limit {
        /// Byte offset into the input where the limit was reached.
        position: usize,
        /// Name of the limit that was exceeded.
        limit: &'static str,
    },
}

impl ParseError {
    /// Returns the byte offset where the error was found.
    pub fn position(&self) -> usize {
        match self {
            Self::Syntax { position, .. } | Self::Limit { position, .. } => *position,
        }
    }

    /// Returns a short description of the error.
    pub fn reason(&self) -> String {
        match self {
            Self::Syntax { reason, .. } => reason.clone(),
            Self::Limit { limit, .. } => format!("limit exceeded: {limit}"),
        }
    }

    pub(crate) fn offset(mut self, offset: usize) -> Self {
        match &mut self {
            Self::Syntax { position, .. } | Self::Limit { position, .. } => {
                *position += offset;
            }
        }
        self
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { position, reason } => {
                write!(f, "parse error at byte {position}: {reason}")
            }
            Self::Limit { position, limit } => {
                write!(f, "parse limit at byte {position}: {limit}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Number(Expr),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
    End,
}

#[derive(Clone, Debug)]
struct Spanned {
    token: Token,
    position: usize,
}

fn syntax(position: usize, reason: impl Into<String>) -> ParseError {
    ParseError::Syntax {
        position,
        reason: reason.into(),
    }
}

fn tokenize(input: &str, limits: &Limits) -> Result<Vec<Spanned>, ParseError> {
    if input.len() > limits.max_input_len {
        return Err(ParseError::Limit {
            position: 0,
            limit: "input length",
        });
    }
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        let token = match byte {
            b'+' => {
                i += 1;
                Token::Plus
            }
            b'-' => {
                i += 1;
                Token::Minus
            }
            b'*' => {
                i += 1;
                Token::Star
            }
            b'/' => {
                i += 1;
                Token::Slash
            }
            b'^' => {
                i += 1;
                Token::Caret
            }
            b'(' => {
                i += 1;
                Token::LParen
            }
            b')' => {
                i += 1;
                Token::RParen
            }
            b',' => {
                i += 1;
                Token::Comma
            }
            b'0'..=b'9' => {
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                let mut decimal = false;
                let mut fraction_len = 0_usize;
                if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
                    decimal = true;
                    i += 1;
                    let fraction_start = i;
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                    fraction_len = i - fraction_start;
                }
                let text = &input[start..i];
                if decimal {
                    let digits: String = text.chars().filter(|ch| *ch != '.').collect();
                    let numerator = BigInt::from_str(&digits)
                        .map_err(|_| syntax(start, "invalid decimal literal"))?;
                    let denominator = BigInt::from_i128(10).pow(fraction_len as u32);
                    let value = BigRational::new(numerator, denominator)
                        .map_err(|_| syntax(start, "invalid decimal literal"))?;
                    Token::Number(Expr::from_big_rational(value))
                } else {
                    let value = BigInt::from_str(text)
                        .map_err(|_| syntax(start, "invalid integer literal"))?;
                    Token::Number(Expr::big_integer(value))
                }
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                Token::Ident(input[start..i].to_string())
            }
            _ => {
                let ch = input[start..].chars().next().unwrap_or('?');
                return Err(syntax(start, format!("unexpected character '{ch}'")));
            }
        };
        out.push(Spanned {
            token,
            position: start,
        });
        if out.len() > limits.max_tokens {
            return Err(ParseError::Limit {
                position: start,
                limit: "token count",
            });
        }
    }
    out.push(Spanned {
        token: Token::End,
        position: input.len(),
    });
    Ok(out)
}

struct Parser<'a> {
    tokens: &'a [Spanned],
    index: usize,
    limits: &'a Limits,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Spanned], limits: &'a Limits) -> Self {
        Self {
            tokens,
            index: 0,
            limits,
            depth: 0,
        }
    }

    fn peek(&self) -> &Spanned {
        &self.tokens[self.index]
    }

    fn position(&self) -> usize {
        self.peek().position
    }

    fn advance(&mut self) {
        if self.index + 1 < self.tokens.len() {
            self.index += 1;
        }
    }

    fn enter(&mut self, position: usize) -> Result<(), ParseError> {
        self.depth += 1;
        if self.depth > self.limits.max_depth {
            return Err(ParseError::Limit {
                position,
                limit: "expression depth",
            });
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn parse(mut self) -> Result<Expr, ParseError> {
        let expr = self.parse_expression()?;
        if !matches!(self.peek().token, Token::End) {
            return Err(syntax(
                self.position(),
                "unexpected trailing token after expression",
            ));
        }
        Ok(expr)
    }

    fn parse_expression(&mut self) -> Result<Expr, ParseError> {
        let position = self.position();
        self.enter(position)?;
        let result = self.parse_additive();
        self.leave();
        result
    }

    fn parse_additive(&mut self) -> Result<Expr, ParseError> {
        let mut terms = vec![self.parse_term()?];
        loop {
            match self.peek().token {
                Token::Plus => {
                    self.advance();
                    terms.push(self.parse_term()?);
                }
                Token::Minus => {
                    self.advance();
                    let term = self.parse_term()?;
                    terms.push(negate_expr(term));
                }
                _ => break,
            }
        }
        Ok(make_add(terms))
    }

    fn parse_term(&mut self) -> Result<Expr, ParseError> {
        let mut factors = vec![self.parse_unary()?];
        loop {
            match self.peek().token {
                Token::Star => {
                    self.advance();
                    factors.push(self.parse_unary()?);
                }
                Token::Slash => {
                    let position = self.position();
                    self.advance();
                    let rhs = self.parse_unary()?;
                    if rhs.is_zero() {
                        return Err(syntax(position, "division by zero"));
                    }
                    factors.push(make_pow(rhs, Expr::integer(-1)));
                }
                _ => break,
            }
        }
        Ok(make_mul(factors))
    }

    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        let position = self.position();
        match self.peek().token {
            Token::Plus => {
                self.advance();
                self.parse_unary()
            }
            Token::Minus => {
                self.advance();
                self.enter(position)?;
                let result = self.parse_unary().map(negate_expr);
                self.leave();
                result
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, ParseError> {
        let base = self.parse_primary()?;
        if matches!(self.peek().token, Token::Caret) {
            let position = self.position();
            self.advance();
            self.enter(position)?;
            let exponent = self.parse_unary();
            self.leave();
            let exponent = exponent?;
            if base.is_zero()
                && matches!(exponent.as_number(), Some(value) if value.numerator().is_negative())
            {
                return Err(syntax(position, "division by zero"));
            }
            Ok(make_pow(base, exponent))
        } else {
            Ok(base)
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        let spanned = self.peek().clone();
        let position = spanned.position;
        match spanned.token {
            Token::Number(value) => {
                self.advance();
                Ok(value)
            }
            Token::Ident(name) => {
                self.advance();
                if matches!(self.peek().token, Token::LParen) {
                    self.advance();
                    self.enter(position)?;
                    let args = self.parse_arguments()?;
                    self.leave();
                    let function = Function::from_name(&name);
                    if function.is_builtin() && args.len() != 1 {
                        return Err(syntax(
                            position,
                            format!("function '{name}' takes exactly one argument"),
                        ));
                    }
                    Ok(Expr::function(function, args))
                } else {
                    let symbol =
                        Symbol::new(&name).map_err(|_| syntax(position, "invalid symbol"))?;
                    Ok(Expr::symbol(symbol))
                }
            }
            Token::LParen => {
                self.advance();
                let value = self.parse_expression()?;
                if !matches!(self.peek().token, Token::RParen) {
                    return Err(syntax(self.position(), "expected ')'"));
                }
                self.advance();
                Ok(value)
            }
            _ => Err(syntax(
                position,
                "expected a number, symbol, function call, or '('",
            )),
        }
    }

    fn parse_arguments(&mut self) -> Result<Vec<Expr>, ParseError> {
        if matches!(self.peek().token, Token::RParen) {
            return Err(syntax(
                self.position(),
                "function requires at least one argument",
            ));
        }
        let mut args = vec![self.parse_expression()?];
        while matches!(self.peek().token, Token::Comma) {
            self.advance();
            args.push(self.parse_expression()?);
        }
        if !matches!(self.peek().token, Token::RParen) {
            return Err(syntax(self.position(), "expected ')'"));
        }
        self.advance();
        Ok(args)
    }
}

pub(crate) fn parse(input: &str, limits: &Limits) -> Result<Expr, ParseError> {
    let tokens = tokenize(input, limits)?;
    let parser = Parser::new(&tokens, limits);
    let expr = parser.parse()?;
    if expr.node_count() > limits.max_nodes {
        return Err(ParseError::Limit {
            position: input.len(),
            limit: "expression nodes",
        });
    }
    Ok(expr)
}
