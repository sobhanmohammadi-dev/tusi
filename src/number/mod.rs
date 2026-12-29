//! Core exact number types.
//!
//! This module provides [`Rational`], an exact ratio of 128-bit signed
//! integers; [`BigInt`] and [`BigRational`], arbitrary-precision integer and
//! rational types; and [`Complex<T>`], a complex number over a scalar type
//! `T`.
//!
//! All types implement the algebraic traits from the crate root and keep
//! exact arithmetic: no rounding occurs. Fixed-width overflow in `Rational`
//! is reported, not wrapped. `BigInt` and `BigRational` do not overflow.

mod bigint;
mod bigrational;
mod complex;
mod rational;

pub use bigint::{BigInt, ParseBigIntError};
pub use bigrational::BigRational;
pub use complex::Complex;
pub use rational::Rational;
