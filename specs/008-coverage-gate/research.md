# Research: Code coverage gate above 90%

## R1 — Baseline measurement (2026-12-10)

`cargo llvm-cov --workspace --all-targets --summary-only` (cargo-llvm-cov 0.9.4, LLVM 23):

| File | Lines | Missed | Cover |
| --- | --- | --- | --- |
| apollosim-agc/src/lib.rs | 3 | 0 | 100% |
| apollosim-rope/src/lib.rs | 3 | 0 | 100% |
| apollosim-sim/src/lib.rs | 3 | 0 | 100% |
| apollosim-tui/src/theme.rs | 99 | 15 | 84.85% |
| apollosim/src/main.rs | 48 | 15 | 68.75% |
| **Total** | 156 | 30 | **80.77%** |

Missed: `Flavor::name`, `Flavor::slug`, the non-RGB branch of `mix`, `main()` and the `run` loop.
Examples (`crates/apollosim-tui/examples/`) are outside the report by cargo-llvm-cov's default
filter (tests, examples, benches directories), which matches the product-code scope of principle X.

- **Decision**: reach > 90% with real tests (name/slug values, non-RGB mix, scripted event loop),
  not with exclusions.

## R2 — Exclusion mechanism on stable

- `#[coverage(off)]` needs the nightly `coverage_attribute` feature: rejected (CI and MSRV are
  stable).
- **Decision**: file-level exclusion with `--ignore-filename-regex`, defined once in
  `scripts/coverage.sh`. `main.rs` is reduced to terminal set-up/restore (needs a real TTY), with a
  comment stating why it is excluded; everything else moves to `app.rs`, generic over the ratatui
  `Backend` and an event source so tests drive it with `TestBackend` and scripted key events.
- **Rationale**: explicit (one regex, one comment), minimal (~6 lines), no logic hidden.

## R3 — Threshold semantics

`--fail-under-lines` fails only when coverage is *less than* MIN, so 90.00% would pass.
**Decision**: the script reads the total from `cargo llvm-cov report --json --summary-only` and
fails unless it is strictly greater than 90 (`THRESHOLD=90` in the script, referencing principle X).

## R4 — Badge without third-party service

Alternatives: Codecov/Coveralls (account + token, rejected by spec), shields.io endpoint (external
renderer, rejected). **Decision**: `scripts/coverage-badge.sh` renders a flat SVG; on pushes to `main`
the job force-pushes it as the only commit of an orphan `badges` branch (`contents: write` for that
job only). README links
`https://raw.githubusercontent.com/jjmartres/apollosim/badges/coverage.svg`. Colours: green > 90,
yellow > 75, red otherwise. Fork PRs never push (job runs the badge step only on `push` to `main`).

## R5 — CI installation and pins

`dtolnay/rust-toolchain` (stable + `llvm-tools-preview`), `taiki-e/install-action` (tool:
`cargo-llvm-cov`), `Swatinem/rust-cache`, `actions/upload-artifact`, all SHA-pinned:

| Action | Version | SHA |
| --- | --- | --- |
| taiki-e/install-action | v2.90.18 | ddbdb3c12fbe943b2930a6348dda5ca57d70454f |
| actions/upload-artifact | v7.0.2 | cf430e030ddbb5b0abf93d22962f4752f3646cd9 |

## R6 — Local tooling

`cargo install cargo-llvm-cov` (or `brew install cargo-llvm-cov`), plus `rustup component add
llvm-tools-preview`. Without rustup (Homebrew Rust), set `LLVM_COV` and `LLVM_PROFDATA` to the LLVM
matching `rustc -vV`; documented in CONTRIBUTING.
