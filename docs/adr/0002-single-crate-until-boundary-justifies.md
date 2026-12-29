# ADR-0002: One crate until a boundary justifies a new crate

- Status: Accepted
- Date: 2026-12-29
- Release: v0.1.0

## Context

The project plan lists many possible crates (`tusi-core`, `tusi-algebra`,
`tusi-symbolic`, and others). The project also states that crates must be
created when a mathematical or engineering boundary justifies independent
development, and that empty crates must not be created to fill a list.

v0.1.0 contains about 500 lines: the biography function, the foundational
trait hierarchy, and the error type. Splitting this code into several
crates would add manifests and version constraints without a real boundary.

## Decision

v0.1.0 ships as one crate, `tusi`, with internal modules `biography`,
`foundation`, and `error`. The root crate re-exports the public items, so
`tusi::about_tusi` is available at the crate root as required.

A module becomes its own crate when one of these conditions holds:

1. It must be usable on its own by another application (the symbolic engine
   is the main example).
2. It has a dependency set that most users do not need.
3. It forms a stable public boundary that other Tusi crates depend on.
4. Its size and test suite make independent compilation useful.

When a workspace is introduced, the root package keeps the name `tusi` and
re-exports the public API, so existing paths such as `tusi::about_tusi`
continue to work.

## Consequences

- Fewer files and faster builds in v0.1.0.
- No circular dependencies are possible yet.
- When the first extra crate is added, `Cargo.toml` gains a `[workspace]`
  section and the dependency graph document is updated.
