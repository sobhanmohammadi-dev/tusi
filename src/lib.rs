//! # Tusi
//!
//! Tusi is a Rust library for mathematical infrastructure. It is named in
//! honor of Nasir al-Din al-Tusi (1201-1274), the Persian polymath who
//! worked in mathematics, astronomy, philosophy, and theology.
//!
//! This release (v0.1.0) contains the project foundation:
//!
//! - [`about_tusi`], the first public function of the library, which
//!   returns an embedded English biography of the scholar.
//! - Foundational algebraic traits ([`Zero`], [`One`], [`Ring`], [`Field`],
//!   and related traits) that separate exact from approximate arithmetic.
//! - [`MathError`], the error type for mathematical operations.
//!
//! Future releases add core number types, linear algebra, a symbolic
//! computation engine, and the other stages described in the roadmap. See
//! `docs/roadmap.md` for the plan and the current status.
//!
//! # Quick start
//!
//! ```
//! let biography = tusi::about_tusi();
//! assert!(biography.contains("Maragha Observatory"));
//! ```
//!
//! # Version policy
//!
//! The crate stays in the `0.x.y` series for now. Versions at or above
//! `1.0.0` are not allowed by the release checks.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod biography;
mod error;
mod foundation;

pub use biography::about_tusi;
pub use error::MathError;
pub use foundation::{
    AdditiveGroup, AdditiveMonoid, AdditiveSemigroup, ApproximateScalar, ExactScalar, Field,
    MultiplicativeMonoid, MultiplicativeSemigroup, One, Ring, Zero,
};
