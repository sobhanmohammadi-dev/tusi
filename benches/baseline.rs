//! Baseline benchmark suite for v0.2.0.
//!
//! Run with: `cargo bench`
//!
//! This benchmark uses only `std::time::Instant` and `std::hint::black_box`.
//! It has no dependency and no harness. Each case runs a warm-up, then a
//! fixed number of repetitions. The output is plain text with total time and
//! time per operation, so it can be archived directly.

use std::hint::black_box;
use std::time::Instant;

use tusi::{Complex, Matrix, Rational, Vector};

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
    println!("tusi v{} baseline benchmark", env!("CARGO_PKG_VERSION"));
    println!(
        "profile: {}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );
    println!();

    // Rational normalization: new(355, 113) is coprime, so every call does a GCD.
    {
        let iterations = 200_000;
        let start = Instant::now();
        let mut acc = 0_i128;
        for k in 1..=iterations {
            let r = Rational::new(355 * k as i128 + 1, 113 * k as i128 + 3).unwrap();
            acc ^= r.numerator();
        }
        black_box(acc);
        report("rational::new", iterations, start, "");
    }

    // Rational addition of small fractions. Each iteration is independent,
    // so the operands stay small and no overflow can occur.
    {
        let iterations = 200_000;
        let a = Rational::new(17, 19).unwrap();
        let b = Rational::new(23, 29).unwrap();
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a) + black_box(b);
            acc ^= x.numerator();
        }
        black_box(acc);
        report("rational::add", iterations, start, "");
    }

    // Rational multiplication of small fractions.
    {
        let iterations = 200_000;
        let a = Rational::new(17, 19).unwrap();
        let b = Rational::new(23, 29).unwrap();
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a) * black_box(b);
            acc ^= x.numerator();
        }
        black_box(acc);
        report("rational::mul", iterations, start, "");
    }

    // Rational division of small fractions.
    {
        let iterations = 200_000;
        let a = Rational::new(17, 19).unwrap();
        let b = Rational::new(23, 29).unwrap();
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a) / black_box(b);
            acc ^= x.numerator();
        }
        black_box(acc);
        report("rational::div", iterations, start, "");
    }

    // Complex multiplication over Q.
    {
        let iterations = 100_000;
        let a = Complex::new(Rational::new(1, 2).unwrap(), Rational::new(3, 5).unwrap());
        let b = Complex::new(Rational::new(7, 11).unwrap(), Rational::new(-2, 3).unwrap());
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a) * black_box(b);
            acc ^= x.re().numerator() ^ x.im().numerator();
        }
        black_box(acc);
        report("complex::mul", iterations, start, "");
    }

    // Complex division over Q.
    {
        let iterations = 100_000;
        let a = Complex::new(Rational::new(1, 2).unwrap(), Rational::new(3, 5).unwrap());
        let b = Complex::new(Rational::new(7, 11).unwrap(), Rational::new(-2, 3).unwrap());
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a) / black_box(b);
            acc ^= x.re().numerator() ^ x.im().numerator();
        }
        black_box(acc);
        report("complex::div", iterations, start, "");
    }

    // Matrix 4x4 multiply.
    {
        let iterations = 5_000;
        let a = Matrix::new([
            [i(1), i(2), i(3), i(4)],
            [i(5), i(6), i(7), i(8)],
            [i(9), i(10), i(11), i(12)],
            [i(13), i(14), i(15), i(16)],
        ]);
        let b = Matrix::new([
            [i(2), i(0), i(1), i(0)],
            [i(0), i(1), i(0), i(2)],
            [i(1), i(0), i(2), i(0)],
            [i(0), i(2), i(0), i(1)],
        ]);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a) * black_box(b);
            acc ^= x[(3, 3)].numerator();
        }
        black_box(acc);
        report("matrix4x4::mul", iterations, start, "");
    }

    // Matrix 8x8 multiply.
    {
        let iterations = 500;
        let a: Matrix<Rational, 8, 8> = Matrix::new(core::array::from_fn(|r| {
            core::array::from_fn(|c| i((r * 8 + c) as i128))
        }));
        let b: Matrix<Rational, 8, 8> = Matrix::new(core::array::from_fn(|r| {
            core::array::from_fn(|c| i(((c * 7 + r * 3) % 5) as i128))
        }));
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a) * black_box(b);
            acc ^= x[(7, 7)].numerator();
        }
        black_box(acc);
        report("matrix8x8::mul", iterations, start, "");
    }

    // Vector dot product, N = 16.
    {
        let iterations = 100_000;
        let a: Vector<Rational, 16> = Vector::new(core::array::from_fn(|k| i((k + 1) as i128)));
        let b: Vector<Rational, 16> = Vector::new(core::array::from_fn(|k| {
            Rational::new((k + 1) as i128, 3).unwrap()
        }));
        let start = Instant::now();
        let mut acc = Rational::ZERO;
        for _ in 0..iterations {
            acc = acc + black_box(&a).dot(black_box(&b));
        }
        report("vector16::dot", iterations, start, acc);
    }

    // 2x2 determinant.
    {
        let iterations = 200_000;
        let m = Matrix::new([[i(3), i(7)], [i(11), i(13)]]);
        let start = Instant::now();
        let mut acc = Rational::ZERO;
        for _ in 0..iterations {
            acc = acc + black_box(&m).determinant();
        }
        report("matrix2x2::determinant", iterations, start, acc);
    }

    // 3x3 determinant.
    {
        let iterations = 100_000;
        let m = Matrix::new([[i(2), i(0), i(1)], [i(1), i(3), i(2)], [i(1), i(1), i(1)]]);
        let start = Instant::now();
        let mut acc = Rational::ZERO;
        for _ in 0..iterations {
            acc = acc + black_box(&m).determinant();
        }
        report("matrix3x3::determinant", iterations, start, acc);
    }
}
