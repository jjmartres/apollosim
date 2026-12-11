# Implementation Plan: Widget library from the mock-ups

**Branch**: `aps-12-widgets` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/012-widget-library/spec.md`

## Summary

Move the eight reusable drawing helpers of `examples/mockup.rs` into `apollosim_tui::widgets` as
ratatui `Widget`s that take a `&Theme`:

- `Panel`, `Pill`, `StatusLight`, `Register` (seven segments), `HalfBlocks` (canvas), `Gauge`,
  `Tape`, `Timeline`;
- a shared `Tone` and the half-block pixel helpers (`bitmap`, `overlay`, `under`).

Each widget gets `insta` snapshot tests in the four flavors, plus edge-case tests (empty content,
tiny areas, out-of-range values). The example is then rebuilt on the library, without changing a
single cell: its 12 HTML exports are compared byte for byte with a baseline exported from `main`
before the refactor.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**:
- ratatui 0.30.2 and catppuccin (existing);
- **new dev-dependency: `insta` 1.49.0** (Apache-2.0, MSRV 1.66), for snapshot tests.

**Storage**: snapshot files under `crates/apollosim-tui/src/widgets/snapshots/` (committed)

**Testing**:
- `cargo test`: insta snapshots (Buffer debug dump: symbols and styles) and unit tests;
- doc tests for the usage example;
- the mock-up export diff, run by hand and recorded.

**Target Platform**: Linux, macOS, Windows

**Project Type**: library crate (`apollosim-tui`) + example

**Performance Goals**: unchanged; widgets allocate only their formatted text

**Constraints**:
- Output identical to the mock-ups.
- No colour literals in widgets (theme roles only; colours passed by the caller come from the
  theme).
- No dependency on `apollosim-sim`.

**Scale/Scope**: ~700 lines moved or rewritten, 32+ snapshots

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | N/A | Visual components only; DSKY layout unchanged |
| II Layered architecture | PASS | Widgets in `apollosim-tui`, no simulation dependency; layering check unchanged |
| III Deterministic simulation | N/A | |
| IV Test-first | PASS | Snapshot tests are written first and fail (no snapshot) before each widget exists; edge tests before code |
| V Performance budget | PASS | Same drawing code; no per-frame caching needed yet |
| VI Accessibility & theming | PASS | Theme roles only; `Tone` gives meaning a shared mapping; text labels kept next to colours. The Nerd Font fallback is APS-14 |
| VII Quality gates | PASS | fmt, clippy, tests, MSRV, `cargo deny` (insta licence Apache-2.0 allowed) |
| VIII Conventions | PASS | |
| IX Portability | PASS | Pure buffer drawing |
| X Coverage | PASS | Library code fully exercised by snapshots and edge tests |
| XI Documentation | PASS | rustdoc on every public item, a compiled usage example, crate README, CHANGELOG. The website is unaffected: no user-visible change |

No violations. Post-design re-check: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/012-widget-library/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/widgets.md
└── tasks.md
```

### Source Code

```text
crates/apollosim-tui/Cargo.toml                # + insta (dev)
crates/apollosim-tui/src/lib.rs                # pub mod tone, widgets
crates/apollosim-tui/src/tone.rs               # Tone → theme role
crates/apollosim-tui/src/widgets/mod.rs        # re-exports, usage example (doc test), snapshot helper
crates/apollosim-tui/src/widgets/{panel,pill,light,register,canvas,gauge,tape,timeline}.rs
crates/apollosim-tui/src/widgets/snapshots/    # insta .snap files
crates/apollosim-tui/examples/mockup.rs        # rebuilt on the library
crates/apollosim-tui/README.md  CHANGELOG.md  CONTRIBUTING.md (snapshot review)
```

## Complexity Tracking

None.
