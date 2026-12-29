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

> **Status:** early development, version **0.1.0**. The project stays in the
> `0.x.y` series. This release contains the project foundation. See the
> [roadmap](docs/roadmap.md) for the planned stages.

## Features in v0.1.0

| Area | Status | Notes |
| --- | --- | --- |
| `tusi::about_tusi` | Implemented | Embedded English biography, no network needed |
| Foundational algebraic traits | Implemented | `Zero`, `One`, `AdditiveGroup`, `Ring`, `Field`, and related traits |
| Exact vs approximate markers | Implemented | `ExactScalar` and `ApproximateScalar` |
| Error model | Implemented | `MathError` for mathematical exceptions |
| Core number types (`Rational`, `Complex`) | Planned for v0.2.0 | See [roadmap](docs/roadmap.md) |
| Symbolic engine | Planned | Stage 4 of the project plan |
| Linear algebra, numerics, backends | Planned | Later stages |

## Installation

Add the library to `Cargo.toml`:

```toml
[dependencies]
tusi = "0.1"
```

For local development, clone the repository and build with Rust 1.85 or newer.

## Quick start

```rust
fn main() {
    let biography = tusi::about_tusi();
    println!("{biography}");
}
```

`about_tusi()` returns a `&'static str`. The text is embedded in the library.
The call does not allocate, cannot fail, and needs no network access.

```
cargo run --example about_tusi
```

## Mathematical example: the algebraic traits

The traits are generic and do not depend on floating-point types. Arithmetic
modulo `2^64` is a ring, so `Wrapping<i64>` implements `Ring` and
`ExactScalar`:

```rust
use core::num::Wrapping;
use tusi::{One, Ring, Zero};

let a = Wrapping(2_i64);
let b = Wrapping(3_i64);
let c = Wrapping(4_i64);

// Distributivity holds for every input of the wrapping type.
assert_eq!(a * (b + c), a * b + a * c);
assert_eq!(<Wrapping<i64> as Zero>::zero() + a, a);
assert_eq!(<Wrapping<i64> as One>::one() * a, a);
let _: fn() = || {
    fn requires_ring<T: Ring>() {}
    requires_ring::<Wrapping<i64>>();
};
```

`Field` requires checked division. `try_div` and `try_inv` report
`MathError::DivisionByZero` when the divisor is zero. `f64` does not
implement `Field`, because NaN, infinities, and rounding break the field laws.
The crate keeps exact and approximate arithmetic as separate concepts.

## Architecture

```text
                 ┌──────────────────────────────────────┐
                 │              tusi (root)             │
                 │  about_tusi · MathError · traits     │
                 └──────────────────────────────────────┘
                                   │
        Layer 1: Rust foundation and trait hierarchy
        Layer 2: numeric and memory infrastructure    (planned)
        Layer 3: core mathematical types              (planned)
        Layer 4: computational engines                (planned)
        Layer 5: mathematical structures              (planned)
        Layer 6: mathematical domains                 (planned)
        Layer 7: advanced mathematical systems        (planned)
        Layer 8: application ecosystem                (planned)
```

Layers depend only on lower layers. The symbolic engine (Layer 4) will stand
alone and will not depend on higher layers. Read
[`docs/architecture/overview.md`](docs/architecture/overview.md) for the
details.

## Documentation

- [Architecture overview](docs/architecture/overview.md)
- [Mathematical foundation specification](docs/design/mathematical-foundation.md)
- [Architecture decision records](docs/adr/)
- [Roadmap and stage status](docs/roadmap.md)
- [Release notes for v0.1.0](docs/releases/v0.1.0.md)
- [History of Nasir al-Din al-Tusi](docs/history/nasir-al-din-al-tusi.md),
  [sources](docs/history/biography-sources.md), and
  [research notes](docs/history/research-notes.md)
- [Changelog](CHANGELOG.md)

API documentation: `cargo doc --open`, or <https://docs.rs/tusi>.

## Design principles

1. **Correctness first.** Algorithms follow established mathematics, and
   every intentional limitation is documented.
2. **Exact and approximate are separate.** The type system records which
   arithmetic mode an algorithm uses.
3. **Generic abstractions.** Algebraic structures are not tied to floats.
4. **No hidden failure.** Mathematical exceptions are reported with `Result`
   and `MathError`.
5. **Evidence over claims.** Tests, benchmarks, and archives record what
   actually ran.
6. **No unsafe code.** The crate forbids unsafe code with
   `#![forbid(unsafe_code)]`.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo doc --no-deps
bash scripts/check-version.sh
```

CI runs these checks on every push and pull request. Read
[`CONTRIBUTING.md`](CONTRIBUTING.md) before you open a pull request.

## Roadmap

| Version | Stage | Scope |
| --- | --- | --- |
| **v0.1.0** | Stage 1 | Foundation, `about_tusi`, algebraic trait hierarchy, error model, governance files |
| v0.2.0 | Stages 2–3 | Core number types (integers, rationals, complex), vectors, matrices, exact and numeric backends |
| v0.3.0 | Stage 4 | Symbolic computation engine: expressions, parser, simplification, algebra, calculus, solvers |
| v0.4.0 | Stage 5 | Mathematical domains: number theory, logic, graphs, geometry, analysis, probability |
| v0.5.0 | Stages 6–7 | Advanced systems, CPU/SIMD/parallel backends, verification and benchmarks |
| v0.6.0 | Stage 8 | Ecosystem and publication readiness |

The next engineering task is recorded at the end of
[`docs/releases/v0.1.0.md`](docs/releases/v0.1.0.md).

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
