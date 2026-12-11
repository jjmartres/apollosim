# Implementation Plan: Responsive layout and minimum terminal size

**Branch**: `aps-15-responsive-layout` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/015-responsive-layout/spec.md`

## Summary

A new `apollosim_tui::layout` module provides:
- `Mode::of(size)`: Full, Compact or TooSmall;
- `View`: Window or Dsky, with `toggle`;
- `cockpit(area, view) -> Option<Cockpit>`: the header, footer, window, DSKY and four
  instrument regions, matching the mock-up at 160×48;
- a `TooSmall` widget for the message screen.

The app replaces the splash with a cockpit shell drawn from these regions:
- the header (name, view in compact mode, state pill, warp, flavor, MET pill) and the footer
  (keys);
- the pre-flight information in the window panel;
- placeholders naming the epic in the other panels.

`tab` toggles the view.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui `Layout` (existing); no new dependency

**Storage**: none

**Testing**:
- layout unit tests: exact regions at 160×48 and 120×36, thresholds, and an exhaustive sweep of
  120..=200 × 36..=60 for containment and no overlap;
- the too-small widget at every size from 0×0 to 119×35;
- app tests at full, compact and too-small sizes: tab, resize (the test backend is resized
  between frames), keys on the too-small screen.

**Target Platform**: Linux, macOS, Windows

**Project Type**: TUI library + binary

**Performance Goals**: layout computed once per frame; trivial cost

**Constraints**: same regions as the mock-up at 160×48; `main.rs` unchanged

**Scale/Scope**: ~450 lines with tests

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | N/A | Placeholders only |
| II Layered architecture | PASS | Layout and the too-small widget in `apollosim-tui`; content in the binary |
| III Deterministic simulation | PASS | Resizes and view changes do not touch time (tested) |
| IV Test-first | PASS | Layout and app tests first |
| V Performance budget | PASS | |
| VI Accessibility & theming | PASS | Focus shown by `◆` plus colour; the too-small screen is text |
| VII Quality gates | PASS | |
| VIII Conventions | PASS | |
| IX Portability | PASS | |
| X Coverage | PASS | |
| XI Documentation | PASS | README (sizes, tab), `--help` (tab), crate README, CHANGELOG, website controls via PR #13 |

No violations. Post-design re-check: PASS.

## Project Structure

```text
crates/apollosim-tui/src/layout.rs      # Mode, View, Cockpit, cockpit(), TooSmall (new)
crates/apollosim-tui/src/lib.rs         # pub mod layout
crates/apollosim/src/app.rs             # cockpit shell, tab, view
crates/apollosim/src/cli.rs             # help: tab
README.md  crates/apollosim-tui/README.md  CHANGELOG.md
```

## Complexity Tracking

None.
