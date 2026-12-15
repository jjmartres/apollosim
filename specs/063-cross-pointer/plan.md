# Implementation Plan: Cross-pointer horizontal velocity indicator

**Branch**: `aps-63-cross-pointer` | **Date**: 2026-12-15 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/063-cross-pointer/spec.md`

## Summary

R10 in the simplified LGC (`simplified/r10.rs`, APS-62) gains the cross-pointer half of each pass:
forward and lateral velocity from the horizontal velocity on UHYP/UHZP turned by the outer gimbal
angle, in counts of 0.5571 ft/s limited to ±359, out as `Commands::cross_pointer`. A new TUI widget
`CrossPointer` picks its reading with the shared `ModeSelect` and draws the X-pointer face through
a `Pixels` raster at the scale the X-POINTER SCALE switch selects.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Testing**: agc unit tests (level downrange motion, yaw by the outer gimbal, limit, enabling,
UHYP latched); LGC integration; tui tests (source selection, deflection on both scales, pinning,
placard, OFF, tiny areas, determinism); snapshots; benchmark.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: instrument < 8 ms (expected tens of µs).

**Constraints**: agc deterministic: `crate::trig::{sin, cos}`, exactly rounded operations.

**Scale/Scope**: `io.rs`, `simplified/r10.rs`, `simplified/mod.rs` (agc); `widgets/cross_pointer.rs`
(new), `widgets/mod.rs`, bench (tui); docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: computation, scaling and limit from SRC-01 R10/GPMATRIX; sources and scales from SRC-10 §2.1; UHYP from the LM's orbit and the face layout documented as simplification/gap. |
| II. Layered Architecture | Pass: agc outputs counts; the TUI selects and draws. |
| III. Deterministic Simulation | Pass: deterministic trig. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | Pass: theme colours; values in text. |
| VII–X | Pass. |
| XI. Documentation | READMEs, sources usage, gap row, CHANGELOG; site unchanged until the instrument is on screen. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-agc/src/io.rs
crates/apollosim-agc/src/simplified/r10.rs
crates/apollosim-agc/src/simplified/mod.rs
crates/apollosim-tui/src/widgets/cross_pointer.rs
crates/apollosim-tui/src/widgets/mod.rs
crates/apollosim-tui/benches/half_blocks.rs
```

## Complexity Tracking

None.
