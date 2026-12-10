# Quickstart: validate the supply-chain gates

Run from the root of the story's worktree. Requires `cargo-deny` (`cargo install --locked
cargo-deny`) and `gh`.

## 1. Policy passes on the current tree

```sh
cargo deny check
```

Expected: `advisories ok, bans ok, licenses ok, sources ok` (duplicate-version warnings allowed).

## 2. Policy rejects bad dependencies

```sh
cargo add -p apollosim-sim gmp-mpfr-sys            # LGPL-3.0+ (not allow-listed)
cargo deny check licenses; echo "exit $?"           # → non-zero, licence named
cargo remove -p apollosim-sim gmp-mpfr-sys

cargo add -p apollosim-sim --git https://github.com/rust-lang/log log
cargo deny check sources; echo "exit $?"            # → non-zero, unknown git source
cargo remove -p apollosim-sim log
```

Expected: both fail with the offending crate named; tree clean afterwards (`git status`).

## 3. Workflow

- On the PR, the `Dependencies` job runs and passes.
- `gh workflow run supply-chain.yml` (after merge) starts a manual run.

## 4. Protection (after merge)

```sh
scripts/protect-main.sh --dry-run    # payload lists the 8 required checks
scripts/protect-main.sh              # applies; prints the required checks read back
gh api repos/{owner}/{repo}/branches/main/protection --jq '.required_status_checks.contexts, .enforce_admins.enabled'
```

Expected: the 8 checks, `strict`, admins included, pull requests required (GitHub then rejects
direct pushes to `main`).
