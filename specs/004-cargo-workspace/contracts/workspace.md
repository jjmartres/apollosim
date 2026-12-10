# Contract: workspace manifests and public surface

## Root `Cargo.toml`

- `[workspace]` with `members = ["crates/*"]`, `resolver = "3"`.
- `[workspace.package]`: `version = "0.1.0"`, `edition = "2024"`, `rust-version = "1.89"`,
  `license = "MIT OR Apache-2.0"`, `authors`, `repository`, `homepage`.
- `[workspace.dependencies]`: `catppuccin`, `color-eyre`, `crossterm`, `ratatui` (current
  versions) and path entries for every internal crate.
- `[workspace.lints.rust]`: `unsafe_code = "forbid"`, `missing_docs = "deny"`.
- `[profile.release]` unchanged (lto, codegen-units = 1, strip).

## Each crate `Cargo.toml`

- `name`, `description`, `readme = "README.md"`, keywords/categories where relevant;
  everything else `*.workspace = true`; `[lints] workspace = true`.

## Public surface after this story

| Crate | Public items |
| --- | --- |
| `apollosim` | binary `apollosim` (splash screen, `q`/`Esc` quits) |
| `apollosim-tui` | `theme::{Flavor, Theme, mix}` (unchanged API); example `mockup` |
| `apollosim-sim` | `CRATE` constant (placeholder) |
| `apollosim-agc` | `CRATE` constant (placeholder) |
| `apollosim-rope` | `CRATE` constant (placeholder) |
