//! Stage 3 quick tour: approximate numerics and dynamic linear algebra.
//!
//! Run with: `cargo run --example stage3`

use tusi::numeric::{Float, Interval, PrecisionPolicy};
use tusi::{DMatrix, DVector, MathError, Rational};

fn main() {
    let x = Float::new(0.1)
        .expect("finite")
        .checked_add(Float::new(0.2).expect("finite"))
        .expect("finite result");
    let y = Float::new(0.3).expect("finite");
    println!(
        "0.1 + 0.2 = {}, approx_eq(0.3) = {}",
        x,
        PrecisionPolicy::DEFAULT.approx_eq(x.to_f64(), y.to_f64())
    );

    let a = Interval::new(1.0, 2.0).expect("valid interval");
    let b = Interval::new(3.0, 4.0).expect("valid interval");
    let sum = a.checked_add(b).expect("no overflow");
    println!(
        "[1, 2] + [3, 4] = {sum}, contains 4.5 = {}",
        sum.contains(4.5)
    );

    let contains_zero = Interval::new(-1.0, 1.0).expect("valid interval");
    println!(
        "[1, 2] / [-1, 1] = {:?}",
        a.checked_div(contains_zero).err()
    );
    println!(
        "division by zero is reported as: {}",
        MathError::DivisionByZero
    );

    let i = Rational::from_integer;
    let m = DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3), i(4)]).expect("2x2 data");
    let v = DVector::from_vec(vec![i(5), i(6)]);
    let w = m.try_mul_vector(&v).expect("matching shape");
    println!(
        "dynamic A * v = [{}, {}]",
        w.get(0).expect("entry"),
        w.get(1).expect("entry")
    );
    let bad = DVector::from_vec(vec![i(5)]);
    println!("shape mismatch = {:?}", m.try_mul_vector(&bad).err());
}
