//! Stage 4 symbolic engine tour.
//!
//! Run with: `cargo run --example stage4`

use tusi::BigRational;
use tusi::symbolic::{
    Assignment, Context, Equation, LimitPoint, Limits, Polynomial, Symbol, SymbolAssumptions,
};

fn main() {
    let x = Symbol::new("x").expect("valid symbol");
    let ctx = Context::with_limits(Limits::default())
        .with_assumptions(x.clone(), SymbolAssumptions::new().with_positive());

    let expression = ctx
        .parse("(x^2 - 1)/(x - 1) + sin(0)")
        .expect("valid expression");
    println!("canonical  = {expression}");
    println!("simplified = {}", ctx.simplify(&expression));
    println!("serialized = {}", expression.serialize());

    let assignment = Assignment::new().with_exact(x.clone(), BigRational::from_integer(3));
    let value = ctx
        .eval(
            &ctx.parse("x^2 + 2*x + 1").expect("valid expression"),
            &assignment,
        )
        .expect("evaluable");
    println!("eval at x=3: {value:?}");

    let derivative = ctx
        .differentiate(&ctx.parse("x^3 + sin(2*x)").expect("valid expression"), &x)
        .expect("differentiable");
    println!("derivative = {derivative}");

    let integral = ctx
        .integrate(&ctx.parse("3*x^2 + 1/x").expect("valid expression"), &x)
        .expect("integrable");
    println!("integral   = {integral}");

    let limit = ctx
        .limit(
            &ctx.parse("(x^2 - 1)/(x - 1)").expect("valid expression"),
            &x,
            &LimitPoint::Finite(BigRational::ONE),
        )
        .expect("limit exists");
    println!("limit at 1 = {limit:?}");

    let equation = Equation::new(
        ctx.parse("x^2 - 4").expect("valid expression"),
        ctx.integer(0),
    );
    let solutions = ctx.solve(&equation, &x).expect("solvable");
    println!("solutions of x^2 - 4 = 0: {solutions:?}");

    let polynomial = Polynomial::from_expr(&ctx.parse("(x + 1)^3").expect("valid expression"))
        .expect("polynomial");
    println!(
        "polynomial terms = {}, degree = {:?}, expanded = {}",
        polynomial.term_count(),
        polynomial.degree(),
        polynomial.to_expr()
    );
}
