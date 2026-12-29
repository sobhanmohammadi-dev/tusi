//! Error types for mathematical operations.

use core::fmt;

/// Errors that mathematical operations can report.
///
/// # Purpose
///
/// `MathError` separates mathematical exceptions, such as division by
/// zero, from implementation errors. Operations that cannot return a
/// valid mathematical result return `Result<T, MathError>`.
///
/// # Mathematical definition
///
/// Each variant describes a failure of the preconditions of an operation.
/// The variants do not carry floating-point values or payloads, so the
/// type is `Copy` and `Eq`.
///
/// # Examples
///
/// ```
/// use tusi::MathError;
///
/// let err = MathError::DivisionByZero;
/// assert_eq!(err.to_string(), "division by zero");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MathError {
    /// The right operand was zero in an operation that requires a nonzero
    /// divisor.
    DivisionByZero,
    /// An input was outside the domain of the operation.
    ///
    /// `operation` names the operation and `detail` states the failed
    /// precondition.
    Domain {
        /// Name of the operation that failed.
        operation: &'static str,
        /// Short description of the failed precondition.
        detail: &'static str,
    },
    /// An intermediate or final value was outside the representable range.
    Overflow,
    /// The operation is valid mathematics but is not supported by this
    /// implementation.
    Unsupported {
        /// Name of the operation that is not supported.
        operation: &'static str,
    },
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DivisionByZero => f.write_str("division by zero"),
            Self::Domain { operation, detail } => {
                write!(f, "domain error in {operation}: {detail}")
            }
            Self::Overflow => f.write_str("numeric overflow"),
            Self::Unsupported { operation } => {
                write!(f, "unsupported operation: {operation}")
            }
        }
    }
}

impl std::error::Error for MathError {}
