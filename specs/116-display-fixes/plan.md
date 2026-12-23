# Implementation Plan: Display fixes — round art, wrapped mission log, engine names

**Branch**: `aps-116-display-fixes` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/116-display-fixes/spec.md`

## Summary

Three display defects of v0.3.0. (1) The mission log's `Timeline` wraps long entries under the
text column and itself keeps the newest entries that fit, so the three log callers stop counting
two rows per entry. (2) The half-block art reads the terminal's cell ratio: the application asks
the real terminal for its window size in pixels at start and on every resize, keeps the ratio
(height over width of a cell, default 2) and puts it in the `Theme`; the Earthrise art, the
translunar map, the sextant view and the terrain camera scale their vertical axis by the pixel
aspect (ratio / 2), which is exactly 1 at the default, so no snapshot changes. (3) The cruise log
names the S-IVB for the engine events of the TLI burn and the SPS for later burns.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui 0.30 (`Backend::window_size` is not used: the test backend
reports a fake 640×480), crossterm 0.29 (`terminal::window_size`, already a dependency of the
`apollosim` and `apollosim-tui` crates)

**Storage**: N/A

**Testing**: `cargo test` (unit tests, insta snapshots unchanged at the default ratio)

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: TUI application (workspace of five layered crates)

**Performance Goals**: 60 fps unchanged; the window-size query runs at start and on resize only

**Constraints**: no snapshot change at the default ratio; the query never blocks or fails the run

**Scale/Scope**: `apollosim-tui` (theme, timeline, mission select art, cruise map, optics view,
terrain camera, propulsion log lines) and `apollosim` (cell ratio probe, three log callers)

## Constitution Check

- **I. Historical Fidelity**: engine names from the flight plan (S-IVB TLI, SPS burns). Pass.
- **II. Layered Architecture**: the probe lives in the `apollosim` binary crate; the ratio flows to
  widgets through `Theme`; `apollosim-sim` untouched. Pass.
- **III. Deterministic Simulation**: display only; no flight state changes. Pass.
- **IV. Test-First**: tests for the ratio function, wrapping, art proportions and engine names
  written before the code. Pass.
- **V. Performance Budget**: wrapping is per frame over at most the visible entries; art caches
  key on the ratio. Pass.
- **VI. Accessibility & Theming**: improves legibility on any font; all flavors. Pass.
- **VII. Quality Gates / VIII. Conventions / IX. Portability**: crossterm's query works on Unix
  and Windows; a failure falls back. Pass.
- **X. Code Coverage**: new code unit-tested. Pass.
- **XI. Documentation**: CHANGELOG, roadmap (APS-116), crate README of `apollosim-tui`. No
  user-visible key or setting, so README and site need no change. Pass.

## Project Structure

### Documentation (this feature)

```text
specs/116-display-fixes/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/apollosim-tui/src/
├── theme.rs                 # Theme.cell_ratio, with_cell_ratio(), pixel_aspect()
├── widgets/timeline.rs      # wrapping, newest entries that fit
├── widgets/mission_select.rs# Earthrise art scaled by the pixel aspect; cache keyed on it
├── widgets/cruise.rs        # map vertical scale and discs
├── widgets/optics_view.rs   # vertical scale and discs
├── widgets/terrain_view.rs  # Camera vertical pixel scale
└── widgets/propulsion.rs    # cruise_log_lines: S-IVB then SPS
crates/apollosim/src/
├── caps.rs                  # cell_ratio(window size) -> f64, probe()
└── app.rs                   # App.cell_ratio, probe at start and on resize, log callers
```

**Structure Decision**: existing crates only; no new module beyond functions.

## Complexity Tracking

None.
