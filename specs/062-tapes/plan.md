# Implementation Plan: Altitude and altitude-rate tapes

**Branch**: `aps-62-tapes` | **Date**: 2026-12-15 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/062-tapes/spec.md`

## Summary

The simplified LGC gains R10's altitude meter output: `Crew::mode_select_pgncs` (channel 30 bit 6)
in, `Commands::altitude_meter: Option<AltitudeMeter>` out (altitude in 2.345 ft counts, altitude
rate in 0.5 ft/s counts), refreshed alternately every 250 ms from P63 ignition. A new TUI widget
`TapeMeter` picks the reading with the MODE SEL switch (radar, computer, AGS) and draws the ALT
and ALT RATE tapes through a `Pixels` raster so they scroll at half-cell resolution, with a
graduation step that changes with the value. The design-system `Tape` stays as it is.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Testing**: agc unit tests (nothing before ignition or away from PGNCS, rate then altitude every
250 ms, counts and scaling, extrapolation, never negative); tui tests (source selection, smooth
offset, step ladder, nautical miles, pinning, OFF flag, tiny areas, determinism); snapshot;
benchmark.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: instrument < 8 ms (expected well under 1 ms at 30×20).

**Constraints**: agc code deterministic (exactly rounded operations only).

**Scale/Scope**: `io.rs`, `simplified/r10.rs` (new), `simplified/mod.rs` (agc);
`widgets/tape_meter.rs` (new), `widgets/mod.rs`, bench (tui); docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: meter scaling, timing and enabling from SRC-01 R10; sources and switch from SRC-10; tape range from SRC-16; graduation ladder a documented placeholder (gap row). |
| II. Layered Architecture | Pass: agc outputs counts; the TUI selects and draws. |
| III. Deterministic Simulation | Pass: no randomness. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass: a few columns of pixels. |
| VI. Accessibility & Theming | Pass: theme colours; values also in text; OFF flag in text. |
| VII–X | Pass. |
| XI. Documentation | READMEs, sources usage, gap row, CHANGELOG; site unchanged until the instrument is on screen. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-agc/src/io.rs
crates/apollosim-agc/src/simplified/r10.rs
crates/apollosim-agc/src/simplified/mod.rs
crates/apollosim-tui/src/widgets/tape_meter.rs
crates/apollosim-tui/src/widgets/mod.rs
crates/apollosim-tui/benches/half_blocks.rs
```

## Complexity Tracking

None.
