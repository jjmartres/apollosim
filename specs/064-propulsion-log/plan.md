# Implementation Plan: Propulsion, caution & warning and event log

**Branch**: `aps-64-propulsion-log` | **Date**: 2026-12-15 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/064-propulsion-log/spec.md`

## Summary

The simulation crate gains `events` (an `EventLog` fed one `Observation` per step, logging each
change with its `SimClock`) and `rcs::quantity` (percent of each system's load). The TUI gains a
`PropulsionPanel` widget (FUEL/OXID of the selected tank set, THRUST CMD/ENG, RCS A/B, DES QTY
light, built from the existing `Gauge` and `StatusLight`) and `log_lines` to show the log through
the existing `Timeline`.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Testing**: sim unit tests (each kind of change logged once, repeats ignored, blank program
ignored, bound of 256, RCS quantity); tui tests (switch selects tanks, OFF blanks, thrust, RCS, light,
log line text and tones, tiny areas, determinism); snapshots; benchmark.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: panel < 8 ms (expected µs).

**Constraints**: sim deterministic (no clock reads, no hashing order).

**Scale/Scope**: `sim/src/events.rs` (new), `sim/src/rcs.rs`, `sim/src/lib.rs`;
`tui/src/widgets/propulsion.rs` (new), `widgets/mod.rs`, bench; docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: gauges, switch, light threshold and thrust scales from SRC-10; DPS model from SRC-13/SRC-08 already sourced; simplifications listed. |
| II. Layered Architecture | Pass: the sim logs; the TUI formats and draws. The sim reads the DSKY display type from agc (allowed: sim depends on agc). |
| III. Deterministic Simulation | Pass. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | Pass: theme tones; the DES QTY light labelled. |
| VII–X | Pass. |
| XI. Documentation | READMEs, sources usage, CHANGELOG; site unchanged until on screen. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-sim/src/events.rs
crates/apollosim-sim/src/rcs.rs
crates/apollosim-sim/src/lib.rs
crates/apollosim-tui/src/widgets/propulsion.rs
crates/apollosim-tui/src/widgets/mod.rs
crates/apollosim-tui/benches/half_blocks.rs
```

## Complexity Tracking

None.
