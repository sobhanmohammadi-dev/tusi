#!/usr/bin/env bash
# Check the Tusi version policy.
#
# Rules:
#   1. The Cargo.toml version must be 0.MINOR.PATCH.
#   2. No version at or above 1.0.0 is allowed.
#   3. Cargo.lock must contain the same version for the tusi package.
#   4. If a release ref is given (branch name or tag), it must be v0.x.y and
#      must match the Cargo.toml version.
#
# Usage: bash scripts/check-version.sh [release-ref]

set -euo pipefail

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)

if [[ -z "${version}" ]]; then
    echo "error: cannot read version from Cargo.toml" >&2
    exit 1
fi

if [[ ! "${version}" =~ ^0\.([0-9]+)\.([0-9]+)$ ]]; then
    echo "error: version '${version}' is not in the 0.MINOR.PATCH series" >&2
    exit 1
fi

major="${version%%.*}"
if (( major >= 1 )); then
    echo "error: version '${version}' is >= 1.0.0 and is forbidden" >&2
    exit 1
fi

if [[ -f Cargo.lock ]]; then
    lock_version=$(awk '
        /^name = "tusi"$/ { found = 1; next }
        found && /^version = "/ {
            gsub(/^version = "/, "")
            gsub(/"$/, "")
            print
            exit
        }
    ' Cargo.lock)
    if [[ "${lock_version}" != "${version}" ]]; then
        echo "error: Cargo.lock has tusi ${lock_version:-<missing>}, Cargo.toml has ${version}" >&2
        exit 1
    fi
fi

if [[ $# -ge 1 ]]; then
    ref="$1"
    if [[ "${ref}" != "v${version}" ]]; then
        echo "error: release ref '${ref}' does not match v${version}" >&2
        exit 1
    fi
fi

echo "version check passed: tusi ${version} (< 1.0.0)"
