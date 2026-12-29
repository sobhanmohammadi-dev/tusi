//! Stage 2 quick tour: exact numbers and static linear algebra.
//!
//! Run with: `cargo run --example stage2`

use tusi::{Complex, Matrix, Rational, Vector};

fn main() {
    let half = Rational::new(1, 2).unwrap();
    let third = Rational::new(1, 3).unwrap();
    println!("1/2 + 1/3 = {}", half + third);
    println!("1/2 / 1/3 = {}", half / third);

    let z = Complex::new(half, third);
    println!("z = {z}, z * conj(z) = {}", z.norm_squared());

    let i = Rational::from_integer;
    let a = Matrix::new([[i(2), i(1)], [i(1), i(3)]]);
    let v = Vector::new([i(5), i(6)]);
    println!("A * v = [{}, {}]", (a * v)[0], (a * v)[1]);
    println!("det(A) = {}", a.determinant());
}
