# Implementation Plan: FDAI attitude indicator

**Branch**: `aps-61-fdai` | **Date**: 2026-12-15 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/061-fdai/spec.md`

## Summary

The simplified LGC gains the FDAI error needle drive: `Commands::needles`, error counter counts on
the P, Q and R axes, from the autopilot's following errors every other 100 ms cycle, as Luminary's
ALTDSPLY/NEEDLER. A new TUI widget `Fdai` draws the attitude ball from the three gimbal angles
into a `Pixels` raster, the error needles over it, the rate needles on scales around it and the
numeric read-outs.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Testing**: agc unit tests (needle counts from an offset attitude, zero when off, 200 ms refresh,
limits); tui tests (ball moves with each gimbal, needles, pinning, read-outs, wrap, tiny areas,
determinism); snapshot of the widget; benchmark.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: instrument < 8 ms (expected well under 1 ms at 40×20).

**Constraints**: agc code deterministic (exactly rounded operations); the TUI may use std trig.

**Scale/Scope**: `io.rs`, `simplified/dap.rs`, `simplified/mod.rs`, `mock.rs`/tests (agc);
`widgets/fdai.rs` (new), `widgets/mod.rs`, bench (tui); docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: needle scaling and refresh from SRC-01 NEEDLER/ALTDSPLY; rate scales from SRC-10 p. 3-23; sources from SRC-10 p. 3-20; ball styling and layout are documented placeholders (gap row). |
| II. Layered Architecture | Pass: agc outputs counts; the TUI only draws what it is given. |
| III. Deterministic Simulation | Pass: no randomness, counts from the DAP's state. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass: one pass over the ball's pixels. |
| VI. Accessibility & Theming | Pass: theme colours; read-outs in text. |
| VII–X | Pass. |
| XI. Documentation | READMEs, sources usage, gap row, CHANGELOG; site unchanged until the instrument is on screen. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-agc/src/io.rs
crates/apollosim-agc/src/simplified/dap.rs
crates/apollosim-agc/src/simplified/mod.rs
crates/apollosim-tui/src/widgets/fdai.rs
crates/apollosim-tui/src/widgets/mod.rs
crates/apollosim-tui/benches/half_blocks.rs
```

## Complexity Tracking

None.
