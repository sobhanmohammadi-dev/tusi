//! Baseline benchmark suite for v0.3.1.
//!
//! Run with: `cargo bench`
//!
//! This benchmark uses only `std::time::Instant` and `std::hint::black_box`.
//! It has no dependency and no harness. Each case runs a fixed number of
//! repetitions. The output is plain text with total time and time per
//! operation, so it can be archived directly.

use std::hint::black_box;
use std::time::Instant;

use tusi::numeric::{Float, Interval};
use tusi::{BigInt, BigRational, Complex, DMatrix, Matrix, Rational, Vector};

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

    // Float addition (closed v0.3.0 section).
    {
        let iterations = 500_000;
        let a = Float::new(1.5).unwrap();
        let b = Float::new(0.25).unwrap();
        let start = Instant::now();
        let mut acc = 0.0_f64;
        for _ in 0..iterations {
            let x = black_box(a).checked_add(black_box(b)).unwrap();
            acc += x.to_f64();
        }
        black_box(acc);
        report("float::add", iterations, start, "");
    }

    // Float multiplication.
    {
        let iterations = 500_000;
        let a = Float::new(1.5).unwrap();
        let b = Float::new(0.25).unwrap();
        let start = Instant::now();
        let mut acc = 0.0_f64;
        for _ in 0..iterations {
            let x = black_box(a).checked_mul(black_box(b)).unwrap();
            acc += x.to_f64();
        }
        black_box(acc);
        report("float::mul", iterations, start, "");
    }

    // Float division.
    {
        let iterations = 500_000;
        let a = Float::new(1.5).unwrap();
        let b = Float::new(0.25).unwrap();
        let start = Instant::now();
        let mut acc = 0.0_f64;
        for _ in 0..iterations {
            let x = black_box(a).checked_div(black_box(b)).unwrap();
            acc += x.to_f64();
        }
        black_box(acc);
        report("float::div", iterations, start, "");
    }

    // Interval addition.
    {
        let iterations = 200_000;
        let a = Interval::new(1.0, 2.0).unwrap();
        let b = Interval::new(3.0, 4.0).unwrap();
        let start = Instant::now();
        let mut acc = 0.0_f64;
        for _ in 0..iterations {
            let x = black_box(a).checked_add(black_box(b)).unwrap();
            acc += x.lo();
        }
        black_box(acc);
        report("interval::add", iterations, start, "");
    }

    // Interval multiplication.
    {
        let iterations = 200_000;
        let a = Interval::new(-1.0, 2.0).unwrap();
        let b = Interval::new(3.0, 4.0).unwrap();
        let start = Instant::now();
        let mut acc = 0.0_f64;
        for _ in 0..iterations {
            let x = black_box(a).checked_mul(black_box(b)).unwrap();
            acc += x.hi();
        }
        black_box(acc);
        report("interval::mul", iterations, start, "");
    }

    // Interval division.
    {
        let iterations = 200_000;
        let a = Interval::new(1.0, 2.0).unwrap();
        let b = Interval::new(2.0, 4.0).unwrap();
        let start = Instant::now();
        let mut acc = 0.0_f64;
        for _ in 0..iterations {
            let x = black_box(a).checked_div(black_box(b)).unwrap();
            acc += x.midpoint();
        }
        black_box(acc);
        report("interval::div", iterations, start, "");
    }

    // Dynamic 8x8 matrix multiply over Q.
    {
        let iterations = 500;
        let a_data: Vec<Rational> = (0..64).map(|k| i(k as i128)).collect();
        let b_data: Vec<Rational> = (0..64).map(|k| i(((k * 7 + 3) % 5) as i128)).collect();
        let a = DMatrix::from_row_major(8, 8, a_data).unwrap();
        let b = DMatrix::from_row_major(8, 8, b_data).unwrap();
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(&a).try_mul(black_box(&b)).unwrap();
            acc ^= x.get(7, 7).unwrap().numerator();
        }
        black_box(acc);
        report("dmatrix8x8::mul", iterations, start, "");
    }

    // BigInt addition on 200-bit values.
    {
        let iterations = 50_000;
        let a = BigInt::from_i128(2).pow(200) + BigInt::from_i128(12_345);
        let b = BigInt::from_i128(2).pow(190) + BigInt::from_i128(67_890);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a.clone()) + black_box(b.clone());
            acc ^= x.signum() as i128;
        }
        black_box(acc);
        report("bigint::add", iterations, start, acc);
    }

    // BigInt multiplication of 160-bit values.
    {
        let iterations = 5_000;
        let a = BigInt::from_i128(2).pow(160) + BigInt::from_i128(12_345);
        let b = BigInt::from_i128(2).pow(150) + BigInt::from_i128(54_321);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a.clone()) * black_box(b.clone());
            acc ^= x.signum() as i128;
        }
        black_box(acc);
        report("bigint::mul", iterations, start, acc);
    }

    // BigInt division of a 256-bit value by a 68-bit value (multi-limb).
    {
        let iterations = 500;
        let a =
            BigInt::from_i128(2).pow(256) + BigInt::from_i128(2).pow(100) + BigInt::from_i128(7);
        let b = BigInt::from_i128(10).pow(20) + BigInt::from_i128(3);
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(&a).checked_div(black_box(&b)).unwrap();
            acc ^= x.signum() as i128;
        }
        black_box(acc);
        report("bigint::div", iterations, start, acc);
    }

    // BigRational addition of large fractions.
    {
        let iterations = 2_000;
        let p = BigInt::from_i128(2).pow(80) + BigInt::from_i128(17);
        let q = BigInt::from_i128(3).pow(50) + BigInt::from_i128(29);
        let a = BigRational::new(p.clone(), q.clone()).unwrap();
        let b = BigRational::new(p + BigInt::from_i128(1), q + BigInt::from_i128(2)).unwrap();
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a.clone()) + black_box(b.clone());
            acc ^= x.numerator().signum() as i128;
        }
        black_box(acc);
        report("bigrational::add", iterations, start, acc);
    }

    // BigRational multiplication of large fractions.
    {
        let iterations = 2_000;
        let p = BigInt::from_i128(2).pow(80) + BigInt::from_i128(17);
        let q = BigInt::from_i128(3).pow(50) + BigInt::from_i128(29);
        let a = BigRational::new(p.clone(), q.clone()).unwrap();
        let b = BigRational::new(p + BigInt::from_i128(1), q + BigInt::from_i128(2)).unwrap();
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(a.clone()) * black_box(b.clone());
            acc ^= x.numerator().signum() as i128;
        }
        black_box(acc);
        report("bigrational::mul", iterations, start, acc);
    }

    // Sparse 8x8 dynamic matrix multiply: dense loop versus zero-skipping loop.
    {
        let iterations = 2_000;
        let a_data: Vec<Rational> = (0..64)
            .map(|k| {
                let r = k / 8;
                let c = k % 8;
                if r == c || (r + c) % 5 == 0 {
                    i((k % 7 + 1) as i128)
                } else {
                    i(0)
                }
            })
            .collect();
        let b_data: Vec<Rational> = (0..64).map(|k| i(((k * 7 + 3) % 5) as i128)).collect();
        let a = DMatrix::from_row_major(8, 8, a_data).unwrap();
        let b = DMatrix::from_row_major(8, 8, b_data).unwrap();
        let expected = a.try_mul(&b).unwrap();
        assert_eq!(sparse_zero_skip_mul(&a, &b), expected);

        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = black_box(&a).try_mul(black_box(&b)).unwrap();
            acc ^= x.get(7, 7).unwrap().numerator();
        }
        black_box(acc);
        report("dmatrix8x8_sparse::mul_dense", iterations, start, acc);

        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let x = sparse_zero_skip_mul(black_box(&a), black_box(&b));
            acc ^= x.get(7, 7).unwrap().numerator();
        }
        black_box(acc);
        report("dmatrix8x8_sparse::mul_skipzero", iterations, start, acc);
    }
}

fn sparse_zero_skip_mul(a: &DMatrix<Rational>, b: &DMatrix<Rational>) -> DMatrix<Rational> {
    let rows = a.rows();
    let inner = a.cols();
    let cols = b.cols();
    let mut data = vec![Rational::ZERO; rows * cols];
    for i in 0..rows {
        for k in 0..inner {
            let aik = a.data()[i * inner + k];
            if aik == Rational::ZERO {
                continue;
            }
            for j in 0..cols {
                data[i * cols + j] = data[i * cols + j] + aik * b.data()[k * cols + j];
            }
        }
    }
    DMatrix::from_row_major(rows, cols, data).expect("shape was checked")
}
