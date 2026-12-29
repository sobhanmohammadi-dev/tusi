//! Stage 3 completion tour: arbitrary precision, error bounds, and backend.
//!
//! Run with: `cargo run --example stage3_complete`

use tusi::numeric::{ErrorBound, Interval};
use tusi::{BigInt, BigRational, CpuBackend, DMatrix, DVector, Rational, ScalarBackend};

fn main() {
    let big: BigInt = "123456789012345678901234567890"
        .parse()
        .expect("valid integer");
    let quotient = big
        .checked_div(&BigInt::from_i128(7))
        .expect("nonzero divisor");
    println!("big quotient = {quotient}");

    let a =
        BigRational::new(BigInt::from_i128(1), BigInt::from_i128(3)).expect("nonzero denominator");
    let b =
        BigRational::new(BigInt::from_i128(1), BigInt::from_i128(6)).expect("nonzero denominator");
    println!("1/3 + 1/6 = {}", a + b);

    let interval = Interval::new(1.0, 2.0).expect("valid interval");
    let bound = ErrorBound::from_interval(interval).expect("finite width");
    println!("interval {interval}, midpoint distance bound: {bound}");

    let i = Rational::from_integer;
    let matrix = DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3), i(4)]).expect("2x2 data");
    let vector = DVector::from_vec(vec![i(5), i(6)]);
    let product = ScalarBackend
        .matrix_vector(&matrix, &vector)
        .expect("matching shape");
    println!(
        "backend A * v = [{}, {}]",
        product.get(0).expect("entry"),
        product.get(1).expect("entry")
    );
}
