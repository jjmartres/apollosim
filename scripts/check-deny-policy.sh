#!/bin/sh
# Self-test of the dependency policy (deny.toml): injects dependencies the
# policy must reject and checks that cargo-deny refuses them.
#
#   1. gmp-mpfr-sys (LGPL-3.0+)        -> `cargo deny check licenses` must fail
#   2. log from a git repository       -> `cargo deny check sources`  must fail
#
# The manifests and the lockfile are restored afterwards, whatever happens.
# Usage: scripts/check-deny-policy.sh   (exit 0 = policy rejects both)
set -eu
cd "$(dirname "$0")/.."

crate=apollosim-sim
manifest=crates/$crate/Cargo.toml
backup=$(mktemp -d)
cp "$manifest" Cargo.lock "$backup/"
restore() { cp "$backup/Cargo.toml" "$manifest"; cp "$backup/Cargo.lock" Cargo.lock; rm -rf "$backup"; }
trap restore EXIT

failures=0
expect_rejected() { # <check> <description>
  if cargo deny --log-level error check "$1" >/dev/null 2>&1; then
    echo "policy: FAILED to reject $2"
    failures=$((failures + 1))
  else
    echo "policy: rejects $2"
  fi
}

cargo add --quiet -p "$crate" gmp-mpfr-sys
expect_rejected licenses "an LGPL-3.0+ licence (gmp-mpfr-sys)"
restore; backup=$(mktemp -d); cp "$manifest" Cargo.lock "$backup/"

cargo add --quiet -p "$crate" --git https://github.com/rust-lang/log log
expect_rejected sources "a git source (log)"

[ "$failures" -eq 0 ]
