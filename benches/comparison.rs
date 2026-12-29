//! External comparison benchmark for v0.3.1.
//!
//! Run with: `cargo bench --bench comparison`
//!
//! Compares Tusi with `num-rational` for rational arithmetic and with
//! `nalgebra` for static matrix multiplication on equivalent exact inputs.
//! These crates are dev-dependencies used only by this benchmark.

use std::hint::black_box;
use std::time::Instant;

use nalgebra::{Matrix4 as NaMatrix4, SMatrix};
use num_rational::Ratio;
use tusi::{Matrix, Rational};

fn i(n: i128) -> Rational {
    Rational::from_integer(n)
}

fn report(name: &str, iterations: u64, start: Instant, checksum: impl std::fmt::Debug) {
    let elapsed = start.elapsed();
    let total_ns = elapsed.as_nanos() as f64;
    let per_op = total_ns / iterations as f64;
    println!(
        "{name:<38} {iterations:>10} iterations  {total_ns:>14.0} ns total  {per_op:>10.1} ns/op  checksum={checksum:?}"
    );
}

fn main() {
    println!(
        "tusi v{} external comparison benchmark",
        env!("CARGO_PKG_VERSION")
    );
    println!(
        "profile: {}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );
    println!();

    // Rational addition: Tusi and num-rational.
    {
        let iterations = 200_000;
        let a_t = Rational::new(17, 19).unwrap();
        let b_t = Rational::new(23, 29).unwrap();
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a_t) + black_box(b_t);
            acc ^= x.numerator();
        }
        black_box(acc);
        report("rational::add_tusi", iterations, start, acc);

        let a_n = Ratio::new(17_i128, 19_i128);
        let b_n = Ratio::new(23_i128, 29_i128);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a_n) + black_box(b_n);
            acc ^= *x.numer();
        }
        black_box(acc);
        report("rational::add_num_rational", iterations, start, acc);
    }

    // Rational multiplication: Tusi and num-rational.
    {
        let iterations = 200_000;
        let a_t = Rational::new(17, 19).unwrap();
        let b_t = Rational::new(23, 29).unwrap();
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a_t) * black_box(b_t);
            acc ^= x.numerator();
        }
        black_box(acc);
        report("rational::mul_tusi", iterations, start, acc);

        let a_n = Ratio::new(17_i128, 19_i128);
        let b_n = Ratio::new(23_i128, 29_i128);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a_n) * black_box(b_n);
            acc ^= *x.numer();
        }
        black_box(acc);
        report("rational::mul_num_rational", iterations, start, acc);
    }

    // Rational division: Tusi and num-rational.
    {
        let iterations = 200_000;
        let a_t = Rational::new(17, 19).unwrap();
        let b_t = Rational::new(23, 29).unwrap();
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a_t) / black_box(b_t);
            acc ^= x.numerator();
        }
        black_box(acc);
        report("rational::div_tusi", iterations, start, acc);

        let a_n = Ratio::new(17_i128, 19_i128);
        let b_n = Ratio::new(23_i128, 29_i128);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a_n) / black_box(b_n);
            acc ^= *x.numer();
        }
        black_box(acc);
        report("rational::div_num_rational", iterations, start, acc);
    }

    // Static 4x4 matrix multiply over exact rationals.
    {
        let iterations = 5_000;
        let a_t = Matrix::new([
            [i(1), i(2), i(3), i(4)],
            [i(5), i(6), i(7), i(8)],
            [i(9), i(10), i(11), i(12)],
            [i(13), i(14), i(15), i(16)],
        ]);
        let b_t = Matrix::new([
            [i(2), i(0), i(1), i(0)],
            [i(0), i(1), i(0), i(2)],
            [i(1), i(0), i(2), i(0)],
            [i(0), i(2), i(0), i(1)],
        ]);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a_t) * black_box(b_t);
            acc ^= x[(3, 3)].numerator();
        }
        black_box(acc);
        report("matrix4x4::mul_tusi", iterations, start, acc);

        let a_data: Vec<Ratio<i128>> = (1..=16).map(|k| Ratio::new(k, 1)).collect();
        let b_data: Vec<Ratio<i128>> = vec![2, 0, 1, 0, 0, 1, 0, 2, 1, 0, 2, 0, 0, 2, 0, 1]
            .into_iter()
            .map(|k| Ratio::new(k, 1))
            .collect();
        let a_n = NaMatrix4::from_row_slice(&a_data);
        let b_n = NaMatrix4::from_row_slice(&b_data);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(&a_n) * black_box(&b_n);
            acc ^= *x[(3, 3)].numer();
        }
        black_box(acc);
        report("matrix4x4::mul_nalgebra", iterations, start, acc);
    }

    // Static 8x8 matrix multiply over exact rationals.
    {
        let iterations = 500;
        let a_t: Matrix<Rational, 8, 8> = Matrix::new(core::array::from_fn(|r| {
            core::array::from_fn(|c| i((r * 8 + c) as i128))
        }));
        let b_t: Matrix<Rational, 8, 8> = Matrix::new(core::array::from_fn(|r| {
            core::array::from_fn(|c| i(((c * 7 + r * 3) % 5) as i128))
        }));
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a_t) * black_box(b_t);
            acc ^= x[(7, 7)].numerator();
        }
        black_box(acc);
        report("matrix8x8::mul_tusi", iterations, start, acc);

        let a_data: Vec<Ratio<i128>> = (0..64).map(|k| Ratio::new(k, 1)).collect();
        let b_data: Vec<Ratio<i128>> = (0..64)
            .map(|k| Ratio::new(((k * 7 + 3) % 5) as i128, 1))
            .collect();
        let a_n = SMatrix::<Ratio<i128>, 8, 8>::from_row_slice(&a_data);
        let b_n = SMatrix::<Ratio<i128>, 8, 8>::from_row_slice(&b_data);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(&a_n) * black_box(&b_n);
            acc ^= *x[(7, 7)].numer();
        }
        black_box(acc);
        report("matrix8x8::mul_nalgebra", iterations, start, acc);
    }
}
