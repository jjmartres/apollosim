# Implementation Plan: Mission select screen

**Branch**: `aps-71-mission-select` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/071-mission-select/spec.md`

## Summary

A new simulation module `mission` holds the Apollo 11 phase catalogue (`Phase`, `PHASES`). A new
TUI widget `MissionSelect` draws the title screen from it (Earthrise art, pixel title, phase list,
briefing), adapting to the terminal size. The application gains `Screen::Missions`, the command
line's default: it starts there, moves the choice with ↑↓/k j, launches the flyable phase with
Enter into the existing cockpit, and neither steps the simulation nor passes DSKY keys while on
it.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new (ratatui, crossterm as today).

**Testing**: sim unit tests on the catalogue; tui unit tests and insta snapshots of the widget
(full, compact, short, every flavor for the full one), a render benchmark; app tests driving the
loop (start screen, navigation, launch, coming-soon Enter, keys ignored, clock frozen), CLI tests
on the default screen and `--help`.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace (bin + libraries)

**Performance Goals**: the screen renders in well under the 8 ms frame budget at 160×48 (the art
is the costly part; measured by a criterion benchmark).

**Constraints**: deterministic drawing (hash-based stars and noise, no randomness); the mock-up
example and its screenshots unchanged.

**Scale/Scope**: `sim/src/mission.rs` (new), `sim/src/lib.rs`; `tui/src/widgets/mission_select.rs`
(new), `tui/src/widgets/mod.rs`, a benchmark; `apollosim/src/{app,keys,settings,cli}.rs`; docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: phase names and programs from the mock-up and Apollo 11 flight plan; duration from SRC-06 times; no invented figures for phases not built. |
| II. Layered Architecture | Pass: catalogue in sim (headless), drawing in tui, keys and screen flow in the binary. |
| III. Deterministic Simulation | Pass: the clock does not run on the screen. |
| IV. Test-First | Pass: tests and snapshots written before the code. |
| V–X | Pass: coverage kept above 90%, benchmark added, gates unchanged. |
| XI. Documentation | CHANGELOG, READMEs (usage: `apollosim` opens the mission select), roadmap note; the site's controls list gets the select keys. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-sim/src/mission.rs
crates/apollosim-sim/src/lib.rs
crates/apollosim-tui/src/widgets/mission_select.rs
crates/apollosim-tui/src/widgets/mod.rs
crates/apollosim-tui/benches/
crates/apollosim/src/app.rs
crates/apollosim/src/keys.rs
crates/apollosim/src/settings.rs
crates/apollosim/src/cli.rs
```

## Complexity Tracking

None.
