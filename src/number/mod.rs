//! Core exact number types.
//!
//! This module provides [`Rational`], an exact ratio of 128-bit signed
//! integers, and [`Complex<T>`], a complex number over a scalar type `T`.
//!
//! Both types implement the algebraic traits from the crate root and keep
//! exact arithmetic: no rounding occurs. Fixed-width overflow is reported,
//! not wrapped.

mod complex;
mod rational;

pub use complex::Complex;
pub use rational::Rational;
