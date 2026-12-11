# Implementation Plan: Theme selection and persistent settings

**Branch**: `aps-13-theme-settings` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/013-theme-settings/spec.md`

## Summary

- `t` cycles the flavor of the running app (`Flavor::next`, which already wraps).
- The splash names the flavor and lists `t` in its key line.
- A small `settings` module in the binary loads and saves `settings.toml` in the platform config
  folder:
  - loading is forgiving: a bad file gives the defaults and a warning;
  - saving is a read-modify-write of the TOML table, so unknown keys survive, and the file is
    replaced atomically (temporary file + rename).
- `--theme <flavor>` / `--theme=<flavor>` are parsed by the existing hand-written CLI.
- Warnings and save failures are printed on stderr after the terminal is restored.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**:
- existing: ratatui, crossterm, color-eyre, apollosim-tui;
- per-user config folder found by hand from the environment (constitution IX: platform
  conventions). `directories` was rejected: its `option-ext` dependency is MPL-2.0; see
  research.md;
- **new: `toml` 1.x** (MIT OR Apache-2.0, MSRV 1.85): read and write the file as a TOML table.
  No serde derive is needed for one key.

**Storage**: `<config dir>/settings.toml`:
- Linux: `$XDG_CONFIG_HOME/apollosim` or `~/.config/apollosim`;
- macOS: `~/Library/Application Support/apollosim`;
- Windows: `%APPDATA%\apollosim`.

**Testing**:
- unit tests for flavor-name parsing (tui), CLI parsing, settings load/save in a temporary folder
  (including damaged files and an unwritable folder), and the session wrapper with an injected
  store and screen;
- app tests with the scripted loop (key `t`, flavor shown, save callback calls).

**Target Platform**: Linux, macOS, Windows

**Project Type**: binary + TUI library

**Performance Goals**: one small file write per `t` press; nothing per frame

**Constraints**:
- `main.rs` stays without branching (coverage exclusion);
- the simulation crate is untouched.

**Scale/Scope**: ~300 lines with tests

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | N/A | |
| II Layered architecture | PASS | Flavor parsing in `apollosim-tui`; file I/O and paths in the binary; sim untouched |
| III Deterministic simulation | PASS | Flavor changes never touch the clock (tested) |
| IV Test-first | PASS | Tests for parsing, settings and keys written and seen failing first |
| V Performance budget | PASS | No per-frame work added |
| VI Accessibility & theming | PASS | Player picks a light or dark flavor; the flavor name is written, not only shown by colour |
| VII Quality gates | PASS | fmt, clippy, tests, MSRV (toml MSRV 1.85 ≤ 1.89), `cargo deny` |
| VIII Conventions | PASS | |
| IX Portability | PASS | Platform config folder per OS convention; atomic rename works on all three systems |
| X Coverage | PASS | All logic outside `main.rs`, which only wires the real path, streams and terminal |
| XI Documentation | PASS | README (controls, settings file), `--help`, CHANGELOG, website controls (validated with the owner before pushing) |

New dependencies justified above. No violations. Post-design re-check: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/013-theme-settings/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/cli-and-settings.md
└── tasks.md
```

### Source Code

```text
Cargo.toml                                  # + toml (workspace dep)
crates/apollosim-tui/src/theme.rs           # Flavor::from_name
crates/apollosim/Cargo.toml                 # + toml
crates/apollosim/src/settings.rs            # Settings, Store (load/save), session wrapper
crates/apollosim/src/cli.rs                 # --theme, help text
crates/apollosim/src/app.rs                 # flavor in App, key t, flavor shown, save callback
crates/apollosim/src/main.rs                # wires the real path
README.md  crates/apollosim/README.md  CHANGELOG.md
```

## Complexity Tracking

None.
