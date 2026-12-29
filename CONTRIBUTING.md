# Contributing to Tusi

Thank you for your interest in Tusi. This guide explains the workflow and the
engineering standards.

## Ground rules

- Respect the [Code of Conduct](CODE_OF_CONDUCT.md).
- Never report a security problem in a public issue. Follow
  [SECURITY.md](SECURITY.md).
- Keep versions in the `0.x.y` series. Versions at or above `1.0.0` are not
  allowed.
- No `unsafe` code. The crate forbids it with `#![forbid(unsafe_code)]`.
- Do not add a dependency unless the project needs it. Explain the need in
  the pull request.

## Development workflow

1. Start from the latest `master` branch.
2. Create a version branch for the next release unit (for example `v0.2.0`),
   or a topic branch from the active version branch.
3. Read the design document for the module under `docs/design/` before you
   write code. For a substantial module, write or update the design document
   first.
4. Write the implementation and its tests together.
5. Update the documentation, the changelog, and the relevant archive
   records.
6. Run the checks:

   ```bash
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   cargo doc --no-deps
   bash scripts/check-version.sh
   ```

7. Commit with a Conventional Commit message, for example
   `feat(algebra): add rational number type` or
   `fix(numeric): correct interval rounding at the upper bound`.
8. Open a pull request into `master` and complete the template.

## Commit messages

Use Conventional Commits:

- `feat(scope): ...` for new capability
- `fix(scope): ...` for a defect fix
- `perf(scope): ...` for a measured optimization
- `docs(scope): ...` for documentation
- `test(scope): ...` for tests
- `bench(scope): ...` for benchmarks
- `refactor(scope): ...` for a change that does not alter behavior
- `chore(release): ...` for release preparation

Do not use messages such as `update`, `changes`, `fixes`, or `final`.

## Mathematical and documentation standards

- Every public item must have a Rustdoc comment that describes its purpose,
  inputs, outputs, errors, limitations, and at least one runnable example.
- State the laws of a trait in its documentation. A trait bound is a promise
  from the implementor, not a proof from the compiler.
- Do not hide unsupported operations behind approximate or incorrect
  results. Return `MathError::Unsupported` or document the limitation.
- Do not claim that tests prove a general theorem. State what was tested.
- Record benchmark results with the environment, commit hash, and raw data
  under `archives/benchmarks/`.
- Archive old design and benchmark records. Do not replace them.

## Releases

Each release unit has a version branch `v0.x.y` and a matching annotated tag.
The procedure is in [`docs/releases/v0.1.0.md`](docs/releases/v0.1.0.md) and
applies to all later releases.
