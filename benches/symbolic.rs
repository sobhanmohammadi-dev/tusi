//! Symbolic engine benchmark suite for v0.4.0.
//!
//! Run with: `cargo bench --bench symbolic`
//!
//! This benchmark uses only `std::time::Instant` and `std::hint::black_box`.
//! It has no dependency and no harness.

use std::hint::black_box;
use std::time::Instant;

use tusi::BigRational;
use tusi::symbolic::{Assignment, Context, Equation, Polynomial, Symbol};

fn report(name: &str, iterations: u64, start: Instant, checksum: impl std::fmt::Debug) {
    let elapsed = start.elapsed();
    let total_ns = elapsed.as_nanos() as f64;
    let per_op = total_ns / iterations as f64;
    println!(
        "{name:<38} {iterations:>10} iterations  {total_ns:>14.0} ns total  {per_op:>10.1} ns/op  checksum={checksum:?}"
    );
}

fn main() {
    println!("tusi v{} symbolic benchmark", env!("CARGO_PKG_VERSION"));
    println!(
        "profile: {}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );
    println!();

    let ctx = Context::new();
    let x = Symbol::new("x").expect("valid symbol");

    // Parsing a polynomial expression.
    {
        let iterations = 20_000;
        let input = "x^3 + 2*x^2 + 3*x + 4";
        let start = Instant::now();
        let mut acc = 0_usize;
        for _ in 0..iterations {
            let expr = black_box(&ctx)
                .parse(black_box(input))
                .expect("valid input");
            acc ^= expr.node_count();
        }
        black_box(acc);
        report("symbolic::parse", iterations, start, acc);
    }

    // Canonical display round trip.
    {
        let iterations = 20_000;
        let expr = ctx.parse("x^3 + 2*x^2 + 3*x + 4").expect("valid input");
        let start = Instant::now();
        let mut acc = 0_usize;
        for _ in 0..iterations {
            let text = black_box(&expr).to_string();
            acc ^= text.len();
        }
        black_box(acc);
        report("symbolic::print", iterations, start, acc);
    }

    // Guarded simplification.
    {
        let iterations = 10_000;
        let expr = ctx
            .parse("sin(-x) + abs(-3) + exp(0) + x^3")
            .expect("valid input");
        let start = Instant::now();
        let mut acc = 0_usize;
        for _ in 0..iterations {
            let simplified = black_box(&ctx).simplify(black_box(&expr));
            acc ^= simplified.node_count();
        }
        black_box(acc);
        report("symbolic::simplify", iterations, start, acc);
    }

    // Exact evaluation at a rational point.
    {
        let iterations = 20_000;
        let expr = ctx.parse("x^3 + 2*x^2 + 3*x + 4").expect("valid input");
        let assignment = Assignment::new().with_exact(x.clone(), BigRational::from_integer(7));
        let start = Instant::now();
        let mut acc = 0_i128;
        for _ in 0..iterations {
            let value = ctx
                .eval_exact(black_box(&expr), black_box(&assignment))
                .expect("evaluable");
            acc ^= value.numerator().signum() as i128;
        }
        black_box(acc);
        report("symbolic::eval_exact", iterations, start, acc);
    }

    // Differentiation.
    {
        let iterations = 5_000;
        let expr = ctx
            .parse("x^5 + 3*x^2 + sin(2*x) + exp(x^2)")
            .expect("valid input");
        let start = Instant::now();
        let mut acc = 0_usize;
        for _ in 0..iterations {
            let derivative = black_box(&ctx)
                .differentiate(black_box(&expr), black_box(&x))
                .expect("differentiable");
            acc ^= derivative.node_count();
        }
        black_box(acc);
        report("symbolic::differentiate", iterations, start, acc);
    }

    // Basic integration.
    {
        let iterations = 5_000;
        let expr = ctx.parse("3*x^2 + sin(2*x) + exp(x)").expect("valid input");
        let start = Instant::now();
        let mut acc = 0_usize;
        for _ in 0..iterations {
            let integral = black_box(&ctx)
                .integrate(black_box(&expr), black_box(&x))
                .expect("integrable");
            acc ^= integral.node_count();
        }
        black_box(acc);
        report("symbolic::integrate", iterations, start, acc);
    }

    // Polynomial expansion in two variables.
    {
        let iterations = 2_000;
        let expr = ctx
            .parse("(1 + x + y)^4 * (1 - x + y)^4")
            .expect("valid input");
        let start = Instant::now();
        let mut acc = 0_usize;
        for _ in 0..iterations {
            let expanded = black_box(&ctx)
                .expand(black_box(&expr))
                .expect("polynomial");
            acc ^= expanded.node_count();
        }
        black_box(acc);
        report("symbolic::expand", iterations, start, acc);
    }

    // Polynomial multiplication in two variables.
    {
        let iterations = 2_000;
        let left =
            Polynomial::from_expr(&ctx.parse("(1 + x + y)^4").expect("valid input")).expect("poly");
        let right =
            Polynomial::from_expr(&ctx.parse("(1 - x + y)^4").expect("valid input")).expect("poly");
        let start = Instant::now();
        let mut acc = 0_usize;
        for _ in 0..iterations {
            let product = black_box(left.clone()) * black_box(right.clone());
            acc ^= product.term_count();
        }
        black_box(acc);
        report("symbolic::poly_mul", iterations, start, acc);
    }

    // Univariate polynomial GCD.
    {
        let iterations = 2_000;
        let left =
            Polynomial::from_expr(&ctx.parse("x^4 - 1").expect("valid input")).expect("poly");
        let right =
            Polynomial::from_expr(&ctx.parse("x^3 - 1").expect("valid input")).expect("poly");
        let start = Instant::now();
        let mut acc = 0_usize;
        for _ in 0..iterations {
            let gcd = black_box(&left).gcd(black_box(&right)).expect("gcd");
            acc ^= gcd.term_count();
        }
        black_box(acc);
        report("symbolic::poly_gcd", iterations, start, acc);
    }

    // Quadratic equation solving.
    {
        let iterations = 5_000;
        let equation = Equation::new(
            ctx.parse("x^2 - 3*x + 2").expect("valid input"),
            ctx.integer(0),
        );
        let start = Instant::now();
        let mut acc = 0_usize;
        for _ in 0..iterations {
            let solutions = black_box(&ctx)
                .solve(black_box(&equation), black_box(&x))
                .expect("solvable");
            acc ^= solutions
                .solutions()
                .map_or(0, <[tusi::symbolic::Expr]>::len);
        }
        black_box(acc);
        report("symbolic::solve_quadratic", iterations, start, acc);
    }
}
