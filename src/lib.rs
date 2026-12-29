//! # Tusi
//!
//! Tusi is a Rust library for mathematical infrastructure. It is named in
//! honor of Nasir al-Din al-Tusi (1201-1274), the Persian polymath who
//! worked in mathematics, astronomy, philosophy, and theology.
//!
//! This release (v0.2.0, Stage 2: Core Mathematical Structures) contains:
//!
//! - [`about_tusi`], which returns an embedded English biography of the
//!   scholar.
//! - Foundational algebraic traits ([`Zero`], [`One`], [`Ring`], [`Field`],
//!   and related traits) that separate exact from approximate arithmetic.
//! - [`MathError`], the error type for mathematical operations.
//! - Exact number types: [`Rational`] (canonical `i128` ratio) and
//!   [`Complex`]`<T>` (complex numbers, with `Field` for
//!   `Complex<Rational>`).
//! - Static linear algebra: [`Vector`]`<T, N>` and [`Matrix`]`<T, R, C>`
//!   over ring scalars.
//!
//! Future releases add computational backends, dynamic-size types, a
//! symbolic computation engine, and the later stages described in the
//! roadmap. See `docs/roadmap.md`.
//!
//! # Quick start
//!
//! ```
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
//! assert!(tusi::about_tusi().contains("Nasir al-Din al-Tusi"));
//! ```
//!
//! # Version policy
//!
//! The crate stays in the `0.x.y` series. Versions at or above `1.0.0` are
//! not allowed by the release checks.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod biography;
mod error;
mod foundation;
pub mod linear;
pub mod number;

pub use biography::about_tusi;
pub use error::MathError;
pub use foundation::{
    AdditiveGroup, AdditiveMonoid, AdditiveSemigroup, ApproximateScalar, ExactScalar, Field,
    MultiplicativeMonoid, MultiplicativeSemigroup, One, Ring, Zero,
};
pub use linear::{Matrix, Vector};
pub use number::{Complex, Rational};
