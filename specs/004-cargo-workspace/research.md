# Research: Cargo workspace and crate layering

## R1 — Workspace shape

- **Decision**: virtual workspace (root `Cargo.toml` has only `[workspace]`), members `crates/*`,
  `resolver = "3"` (edition 2024 default).
- **Rationale**: no crate is special at the root; `cargo build/test/clippy` act on all members by
  default, so existing CI commands keep covering everything.
- **Alternatives considered**: root package `apollosim` + `[workspace]` (root commands only test
  the root package unless `--workspace`; the binary would sit apart from its siblings).

## R2 — Shared metadata, dependencies and lints

- **Decision**: `[workspace.package]` (version, edition, rust-version, license, authors,
  repository, homepage), `[workspace.dependencies]` (external versions + internal path crates),
  `[workspace.lints.rust]` `unsafe_code = "forbid"`, `missing_docs = "deny"`; every crate uses
  `*.workspace = true` and `[lints] workspace = true`.
- **Rationale**: FR-007/FR-008 in one place; lints apply to all crates including the binary
  (which documents its crate root).
- **Alternatives considered**: `#![forbid(unsafe_code)]` attributes in each crate (duplicated, easy
  to forget in a new crate).

## R3 — Layering check

- **Decision**: `scripts/check-layering.sh` (POSIX sh) runs, for each of `apollosim-sim`,
  `apollosim-agc`, `apollosim-rope`,
  `cargo tree -p <crate> -e normal,build,dev --prefix none --format '{p}'` and fails if a package
  name matches `ratatui`, `ratatui-*`, `crossterm`, `apollosim-tui` or `apollosim`; it also fails if
  `apollosim-tui` depends on `apollosim` and if `apollosim-agc`/`apollosim-rope` depend on
  `apollosim-sim`. On failure it prints the inverted tree (`cargo tree -i <dep> -p <crate>`) to
  show the offending path. New CI job "Layering" on ubuntu.
- **Rationale**: `cargo tree` is in every toolchain, covers transitive and dev/build edges (edge
  cases), and needs no extra tool.
- **Alternatives considered**: `cargo deny` bans with `wrappers` (APS-5 will add cargo-deny, but
  bans are global, not per crate); compile-time only (a crate can still add the dependency).

## R4 — Moving the theme and the mock-ups

- **Decision**: `src/theme.rs` → `crates/apollosim-tui/src/theme.rs`, exported as
  `apollosim_tui::theme`; `examples/mockup.rs` → `crates/apollosim-tui/examples/mockup.rs`,
  imports updated; `scripts/screenshots.sh` runs `cargo run -p apollosim-tui --example mockup`.
  Missing docs on enum variants and pub items are added (required by `missing_docs`).
- **Rationale**: the theme is a TUI concern (depends on ratatui `Color`).
- **Note**: `cargo run --example mockup` from the root of a virtual workspace resolves the example
  across members; verified in quickstart.

## R5 — Binary, install and release

- **Decision**: the binary package keeps the name `apollosim` and bin name `apollosim`; release
  workflow unchanged (`upload-rust-binary-action` with `bin: apollosim` builds within the
  workspace); `cargo install --git …` still works because exactly one member has a binary.
- **Rationale**: FR-006 with zero release changes.

## R6 — Dependency directions

- **Decision**: application → tui, sim, agc; tui → (sim, agc allowed later, not added now);
  sim → agc allowed (not added now); agc → rope allowed (not added now). This story only creates
  application → tui.
- **Rationale**: avoid speculative edges; the contract documents what is allowed.

## R7 — Placeholders

- **Decision**: sim/agc/rope expose only crate-level docs and a `pub const CRATE: &str` name with a
  unit test, so they build, are documented, tested and appear in coverage.
- **Rationale**: FR-010; an empty lib with no test would be dead weight in coverage reports.
