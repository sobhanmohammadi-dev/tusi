//! # Tusi
//!
//! Tusi is a Rust library for mathematical infrastructure. It is named in
//! honor of Nasir al-Din al-Tusi (1201-1274), the Persian polymath who
//! worked in mathematics, astronomy, philosophy, and theology.
//!
//! This release (v0.4.0, Stage 4: Symbolic Computation Engine) contains:
//!
//! - [`about_tusi`], which returns an embedded English biography of the
//!   scholar.
//! - Foundational algebraic traits ([`Zero`], [`One`], [`Ring`], [`Field`],
//!   and related traits) that separate exact from approximate arithmetic.
//! - [`MathError`], the error type for mathematical operations.
//! - Exact number types [`Rational`], [`BigInt`], [`BigRational`], and
//!   [`Complex`], and static linear algebra [`Vector`] and [`Matrix`].
//! - Numeric infrastructure in [`numeric`]: [`Float`] (finite IEEE 754
//!   binary64 with checked operations), [`Interval`] (closed interval with
//!   outward rounding), [`PrecisionPolicy`], and [`ErrorBound`].
//! - Dynamic-size linear types [`DVector`] and [`DMatrix`] with checked
//!   shapes, and the CPU backend layer [`CpuBackend`] with its reference
//!   implementation [`ScalarBackend`].
//! - The symbolic computation engine in [`symbolic`]: canonical expressions,
//!   symbols and assumptions, a bounded parser and versioned serialization,
//!   exact and approximate evaluation, guarded simplification, sparse
//!   polynomial algebra, differentiation, integration, limits, equation
//!   solvers, and linear-system solvers.
//!
//! Future releases add the mathematical domains, advanced systems, hardware
//! backends, and ecosystem layers described in the roadmap. See
//! `docs/roadmap.md`.
//!
//! # Quick start
//!
//! ```
//! use tusi::numeric::{Float, Interval};
//! use tusi::{Matrix, Rational, Vector};
//!
//! let r = Rational::new(1, 2).unwrap();
//! assert_eq!(r + r, Rational::ONE);
//!
//! let i = Rational::from_integer;
//! let a = Matrix::new([[i(2), i(1)], [i(1), i(3)]]);
//! let v = Vector::new([i(1), i(2)]);
//! assert_eq!(a * v, Vector::new([i(4), i(7)]));
//!
//! let x = Float::new(0.1).unwrap();
//! let enclosed = Interval::from_point(0.1).unwrap().checked_add(Interval::from_point(0.2).unwrap()).unwrap();
//! assert!(enclosed.contains(0.3));
//! assert_eq!(x.to_f64(), 0.1);
//!
//! assert!(tusi::about_tusi().contains("Nasir al-Din al-Tusi"));
//! ```
//!
//! # Version policy
//!
//! The crate stays in the `0.x.y` series. Versions at or above `1.0.0` are
//! not allowed by the release checks.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod backend;
mod biography;
mod error;
mod foundation;
pub mod linear;
pub mod number;
pub mod numeric;
pub mod symbolic;

pub use backend::{CpuBackend, ScalarBackend};
pub use biography::about_tusi;
pub use error::MathError;
pub use foundation::{
    AdditiveGroup, AdditiveMonoid, AdditiveSemigroup, ApproximateScalar, ExactScalar, Field,
    MultiplicativeMonoid, MultiplicativeSemigroup, One, Ring, Zero,
};
pub use linear::{DMatrix, DVector, Matrix, Vector};
pub use number::{BigInt, BigRational, Complex, ParseBigIntError, Rational};
pub use numeric::{ErrorBound, Float, Interval, PrecisionPolicy};
pub use symbolic::{
    Assignment, Context, Equation, Expr, Function, LimitPoint, LimitResult, LinearSystemSolution,
    ParseError, Polynomial, SolutionSet, Symbol, SymbolAssumptions, Value,
};
