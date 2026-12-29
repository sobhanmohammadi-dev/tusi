# ADR-0003: Version policy below 1.0.0

- Status: Accepted
- Date: 2026-12-29
- Release: v0.1.0

## Context

The project plan requires that Tusi never reaches version 1.0.0 or higher
during this assignment. Releases use version branches `v0.x.y` with matching
annotated tags.

## Decision

1. The package version matches `0.MINOR.PATCH`. v0.1.0 is the first release.
2. Each release unit gets a branch named `v0.x.y` from the latest approved
   `master`, and an annotated tag with the same name on the completed commit.
3. Branch and tag names match the Cargo version exactly.
4. `scripts/check-version.sh` enforces these rules. It fails when:
   - the Cargo version does not match `0.x.y`,
   - the version is `1.0.0` or higher,
   - the lockfile version does not match the manifest version.
5. CI runs the script on every push and pull request.
6. Under SemVer, changing the public API in the `0.x` series may require a
   minor version bump. Breaking changes are recorded in `CHANGELOG.md`.
7. Tags are never moved or reused.

## Consequences

- An accidental `1.x` or higher release fails CI.
- The release branch, tag, changelog, citation metadata, and Cargo version
  stay in sync.
