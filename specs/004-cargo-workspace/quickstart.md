# Quickstart: validate the workspace

Run from the root of the story's worktree.

## 1. Quality gates on the whole workspace

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo +1.89 check --workspace --all-targets
```

Expected: all succeed; tests include theme, splash and the three placeholder tests.

## 2. Five crates

```sh
cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(sorted(p["name"] for p in json.load(sys.stdin)["packages"]))'
```

Expected: `['apollosim', 'apollosim-agc', 'apollosim-rope', 'apollosim-sim', 'apollosim-tui']`.

## 3. Layering check passes, then catches a violation

```sh
scripts/check-layering.sh                         # → layering: ok
cargo add -p apollosim-sim crossterm@0.29; scripts/check-layering.sh; echo "exit $?"
cargo remove -p apollosim-sim crossterm
```

Expected: first `layering: ok`; then a violation naming `apollosim-sim` and `crossterm`, `exit 1`.
Repeat with a dev-dependency (`cargo add --dev -p apollosim-agc ratatui@0.30`, then `cargo remove --dev -p
apollosim-agc ratatui`) — also caught, through the transitive `crossterm`.

## 4. Existing features from their new home

```sh
cargo run --example mockup -- --html "$(mktemp -d)"   # exports 12 HTML files
cargo run                                              # splash; press q
```

Optional (needs chrome + magick): `scripts/screenshots.sh` then `git status assets/` → no change.

## 5. Docs and lints enforced

- Each `crates/*/README.md` exists.
- Removing a `///` doc from `crates/apollosim-tui/src/theme.rs` makes `cargo check` fail
  (`missing_docs`).

## 6. Install still works

```sh
cargo install --path crates/apollosim --root "$(mktemp -d)"
```

Expected: installs the `apollosim` binary. CI (6 existing jobs + Layering) is green on the PR.
