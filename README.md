# Tusi

**Tusi Mathematical Infrastructure** is a Rust library for rigorous,
high-performance mathematics. It covers exact and approximate arithmetic,
algebraic structures, symbolic computation, and numerical methods. It is
modular, trait-based, and designed for serious use.

The project is named in honor of **Nasir al-Din al-Tusi** (1201–1274), the
Persian polymath who made trigonometry an independent discipline, created the
geometric device now called the Tusi couple, and directed the Maragha
Observatory. Tusi the library follows the same priorities: precision,
breadth, and careful reasoning.

> **Status:** early development, version **0.3.0**. The project stays in the
> `0.x.y` series. This release contains Stages 1 and 2 and the core of
> Stage 3. See the [roadmap](docs/roadmap.md) for the remaining stages.

## Features in v0.3.0

| Area | Status | Notes |
| --- | --- | --- |
| `tusi::about_tusi` | Implemented | Embedded English biography, no network needed |
| Foundational algebraic traits | Implemented | `Zero`, `One`, `AdditiveGroup`, `Ring`, `Field`, and related traits |
| Exact vs approximate markers | Implemented | `ExactScalar` and `ApproximateScalar` |
| Error model | Implemented | `MathError` for mathematical exceptions |
| `Rational` | Implemented (v0.2.0) | Exact `i128` ratio in canonical form; `Field`, `ExactScalar`; checked overflow |
| `Complex<T>` | Implemented (v0.2.0) | `Field` for `Complex<Rational>`; generic `Ring` over `Field` bases |
| `Vector<T, N>` | Implemented (v0.2.0) | Static-size vector; dot product, scaling, componentwise ops |
| `Matrix<T, R, C>` | Implemented (v0.2.0) | Static-size matrix; multiply, transpose, trace, 2x2/3x3 determinant |
| `DVector<T>`, `DMatrix<T>` | Implemented (v0.3.0) | Dynamic-size types; shape errors return `MathError::Domain` |
| `Float` | Implemented (v0.3.0) | Finite IEEE 754 binary64 with checked operations |
| `Interval` | Implemented (v0.3.0) | Closed interval with outward rounding |
| `PrecisionPolicy` | Implemented (v0.3.0) | Validated relative and absolute tolerances |
| `proptest` property tests | Implemented (v0.3.0) | Dev-dependency only; 7 properties |
| Arbitrary-precision integers | Not yet | Remaining Stage 3 item |
| Symbolic engine | Planned for v0.4.0 | Stage 4 of the project plan |

## Installation

Add the library to `Cargo.toml`:

```toml
[dependencies]
tusi = "0.3"
```

For local development, clone the repository and build with Rust 1.85 or newer.
The crate has no third-party runtime dependencies. `proptest` 1.6.0 is a
dev-dependency for tests only.

## Quick start

```rust
fn main() {
    let biography = tusi::about_tusi();
    println!("{biography}");
}
```

`about_tusi()` returns a `&'static str`. The text is embedded in the library.
The call does not allocate, cannot fail, and needs no network access.

```bash
cargo run --example about_tusi
```

## Exact numbers

`Rational` stores a canonical ratio `p/q` with `p, q` in `i128`, `q > 0`,
and `gcd(|p|, q) = 1`. Checked methods return `MathError`; operators panic on
overflow and on division by zero.

```rust
use tusi::{MathError, Rational};

let a = Rational::new(1, 2).unwrap();
let b = Rational::new(1, 3).unwrap();
assert_eq!(a + b, Rational::new(5, 6).unwrap());
assert_eq!(a.checked_div(&Rational::ZERO), Err(MathError::DivisionByZero));
assert_eq!(
    Rational::from_integer(i128::MAX).checked_add(&Rational::ONE),
    Err(MathError::Overflow)
);
```

`Complex<Rational>` is exact and implements `Field`:

```rust
use tusi::{Complex, Rational};

let z = Complex::new(Rational::new(1, 2).unwrap(), Rational::new(3, 4).unwrap());
let w = z.try_inv().unwrap();
assert_eq!(z * w, Complex::ONE);
```

## Linear algebra

`Vector<T, N>` and `Matrix<T, R, C>` store entries inline and take their
dimensions from const generic parameters. A dimension mismatch is a compile
error. All operations are generic over ring scalars, so they work with
`Rational`, `Complex<Rational>`, and `Wrapping<i64>`.

```rust
use tusi::{Matrix, Rational, Vector};

let i = Rational::from_integer;
let a = Matrix::new([[i(2), i(1)], [i(1), i(3)]]);
let v = Vector::new([i(5), i(6)]);
let w = a * v;

assert_eq!(w, Vector::new([i(16), i(23)]));
assert_eq!(a.determinant(), i(5));
assert_eq!(a.trace(), i(5));
assert_eq!(Matrix::<Rational, 2, 2>::identity() * a, a);
```

```bash
cargo run --example stage2
```

Dynamic-size types use checked methods, because shapes are known only at run
time and operators cannot return a `Result`:

```rust
use tusi::{DMatrix, DVector, MathError, Rational};

let i = Rational::from_integer;
let a = DMatrix::from_row_major(2, 2, vec![i(1), i(2), i(3), i(4)]).unwrap();
let v = DVector::from_vec(vec![i(5), i(6)]);
assert_eq!(
    a.try_mul_vector(&v),
    Ok(DVector::from_vec(vec![i(17), i(39)]))
);
let wrong = DVector::from_vec(vec![i(1)]);
assert!(matches!(
    a.try_mul_vector(&wrong),
    Err(MathError::Domain { operation: "DMatrix::try_mul_vector", .. })
));
```

## Approximate numerics

`Float` rejects NaN and infinities and reports overflow, division by zero,
and domain errors. `Interval` encloses real results with outward rounding by
one representable value, so an enclosure is always valid but can be a few ulps
wider than the tightest one.

```rust
use tusi::numeric::{Float, Interval, PrecisionPolicy};
use tusi::MathError;

let sum = Float::new(0.1).unwrap().checked_add(Float::new(0.2).unwrap()).unwrap();
assert!(PrecisionPolicy::DEFAULT.approx_eq(sum.to_f64(), 0.3));
assert_eq!(
    Float::new(1.0).unwrap().checked_div(Float::new(0.0).unwrap()),
    Err(MathError::DivisionByZero)
);

let a = Interval::new(1.0, 2.0).unwrap();
let b = Interval::new(3.0, 4.0).unwrap();
let enclosed = a.checked_add(b).unwrap();
assert!(enclosed.contains(4.5));
assert_eq!(
    a.checked_div(Interval::new(-1.0, 1.0).unwrap()),
    Err(MathError::DivisionByZero)
);
```

```bash
cargo run --example stage3
```

## Algebraic traits

The traits are generic and do not depend on floating-point types. Arithmetic
modulo `2^64` is a ring, so `Wrapping<i64>` implements `Ring` and
`ExactScalar`. `f64` does not implement `Field`, because NaN, infinities, and
rounding break the field laws. The crate keeps exact and approximate arithmetic
as separate concepts.

```rust
use core::num::Wrapping;
use tusi::{One, Ring, Zero};

let a = Wrapping(2_i64);
let b = Wrapping(3_i64);
let c = Wrapping(4_i64);
assert_eq!(a * (b + c), a * b + a * c);
assert_eq!(<Wrapping<i64> as Zero>::zero() + a, a);
assert_eq!(<Wrapping<i64> as One>::one() * a, a);
fn requires_ring<T: Ring>() {}
requires_ring::<Wrapping<i64>>();
```

## Architecture

```text
                 ┌───────────────────────────────────────────────┐
                 │                 tusi (root)                   │
                 │ about_tusi · MathError · traits · re-exports  │
                 └───────────────────────────────────────────────┘
                     │                     │
        ┌────────────┴────────┐   ┌────────┴────────────────────┐
        │ number              │   │ linear                      │
        │ Rational, Complex   │   │ Vector, Matrix, DVector,    │
        │                     │   │ DMatrix                     │
        └─────────────────────┘   └─────────────────────────────┘
                     │                     │
        ┌────────────┴────────┐   ┌────────┴──────────────┐
        │ numeric             │   │ foundation (traits) · │
        │ Float, Interval,    │   │ error                 │
        │ PrecisionPolicy     │   └───────────────────────┘
        └─────────────────────┘
```

Layers: Layer 1 traits are implemented. Layer 2 numeric infrastructure
(`Float`, `Interval`, `PrecisionPolicy`) and Layer 3 core number types and
static and dynamic vectors and matrices are implemented in v0.2.0–v0.3.0.
Arbitrary-precision integers and the remaining Stage 3 items are next.
Layers 4–8 are planned. The symbolic engine (Layer 4) will stand alone and
will not depend on higher layers. Read
[`docs/architecture/overview.md`](docs/architecture/overview.md).

## Documentation

- [Architecture overview](docs/architecture/overview.md)
- Design specifications: [foundation](docs/design/mathematical-foundation.md),
  [number types](docs/design/number-types.md),
  [linear algebra](docs/design/linear-algebra.md),
  [numeric infrastructure](docs/design/numeric-infrastructure.md),
  [dynamic linear algebra](docs/design/dynamic-linear-algebra.md)
- [Architecture decision records](docs/adr/)
- [Roadmap and stage status](docs/roadmap.md)
- Release notes: [v0.1.0](docs/releases/v0.1.0.md),
  [v0.2.0](docs/releases/v0.2.0.md),
  [v0.3.0](docs/releases/v0.3.0.md)
- Benchmark archives under [`archives/benchmarks/`](archives/benchmarks/): the
  v0.2.0 baseline and optimization, and the v0.3.0 baseline, after data,
  environment, and [optimization report](archives/benchmarks/v0.3.0-optimization-report.md)
- [History of Nasir al-Din al-Tusi](docs/history/nasir-al-din-al-tusi.md),
  [sources](docs/history/biography-sources.md), and
  [research notes](docs/history/research-notes.md)
- [Changelog](CHANGELOG.md)

API documentation: `cargo doc --open`, or <https://docs.rs/tusi>.

## Benchmarking

```bash
cargo bench
```

`benches/baseline.rs` measures rational arithmetic, complex arithmetic,
static and dynamic matrix multiplication, vector dot products,
determinants, float arithmetic, and interval arithmetic. It has no runtime
dependency. All baseline and after-optimization data are in
[`archives/benchmarks/`](archives/benchmarks/). The measurements are
single-run results on a shared 2-vCPU cloud VM. They are indicative, not a
statistical claim, and there is no external comparison yet.

Measured v0.3.0 result of direct cross-cancellation in
`Rational::checked_div`: `rational::div` 93.9 -> 78.1 ns/op (-17%),
`dmatrix8x8::mul` 59779.7 -> 52827.0 ns/op (-12%). A matrix4x4 outlier
(+34% on unchanged code in a single run) is recorded in the report and needs
repeated samples before it can be called a regression.

## Design principles

1. **Correctness first.** Algorithms follow established mathematics, and
   every intentional limitation is documented.
2. **Exact and approximate are separate.** The type system records which
   arithmetic mode an algorithm uses.
3. **Generic abstractions.** Algebraic structures are not tied to floats.
4. **No hidden failure.** Mathematical exceptions are reported with `Result`
   and `MathError`. Operators that cannot return `Result` are documented.
5. **Evidence over claims.** Tests, benchmarks, and archives record what
   actually ran.
6. **No unsafe code.** The crate forbids unsafe code with
   `#![forbid(unsafe_code)]`.

## Development

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo bench
bash scripts/check-version.sh
```

CI runs these checks on every push and pull request except the benchmark.
Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before you open a pull request.

## Roadmap

| Version | Stage | Scope |
| --- | --- | --- |
| **v0.1.0** | Stage 1 | Foundation, `about_tusi`, algebraic trait hierarchy, error model, governance files |
| **v0.2.0** | Stage 2 | `Rational`, `Complex<T>`, static `Vector` and `Matrix`, baseline benchmarks, one optimization |
| **v0.3.0** | Stage 3 (partial) | `Float`, `Interval`, `PrecisionPolicy`, dynamic `DVector` and `DMatrix`, `proptest` properties, one optimization |
| v0.3.1 (planned) | Stage 3 (rest) | Arbitrary-precision integers, error-bound type, repeated benchmark samples, external comparison |
| v0.4.0 | Stage 4 | Symbolic computation engine: expressions, parser, simplification, algebra, calculus, solvers |
| v0.5.0 | Stage 5 | Mathematical domains: number theory, logic, graphs, geometry, analysis, probability |
| v0.6.0 | Stages 6–7 | Advanced systems, CPU/SIMD/parallel backends, verification |
| v0.7.0 | Stage 8 | Ecosystem and publication readiness |

The next engineering task is recorded at the end of
[`docs/releases/v0.3.0.md`](docs/releases/v0.3.0.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option. Unless you state otherwise, any contribution you submit for
inclusion in this crate, as defined in the Apache-2.0 license, shall be
dual licensed as above, without additional terms.

## Citation

If you use Tusi in scholarly work, cite it with the metadata in
[`CITATION.cff`](CITATION.cff).
