# Implementation Plan: Low-altitude effects

**Branch**: `aps-55-low-altitude` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/055-low-altitude/spec.md`

## Summary

A new sim module `shape` gives the LM's outer volumes in body axes and whether a ray meets them.
`TerrainView::shadow` tests each ground hit toward the Sun against that shape; `TerrainView::dust`
veils ground pixels with a radial, moving, thrust-proportional haze below 100 ft. `CommanderWindow`
passes both through.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Testing**: sim unit tests (rays through and past the shape); tui tests (dust onset, thrust,
motion; shadow downrange, in the window); benchmark.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: window < 8 ms.

**Constraints**: sim code exactly rounded operations only.

**Scale/Scope**: `shape.rs` (new), `terrain_view.rs`, `window.rs`, bench, docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: onset and behaviour from SRC-08/SRC-06; dimensions from SRC-29, SRC-28; placeholders documented. |
| II. Layered Architecture | Pass. |
| III. Deterministic Simulation | Pass: hashed streaks, no randomness source. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass: bounding-sphere test before the shape. |
| VI. Accessibility & Theming | Pass: theme ramp colours. |
| VII–X | Pass. |
| XI. Documentation | READMEs, sources usage, gap row, CHANGELOG. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-sim/src/shape.rs
crates/apollosim-tui/src/widgets/terrain_view.rs
crates/apollosim-tui/src/widgets/window.rs
crates/apollosim-tui/benches/half_blocks.rs
```

## Complexity Tracking

None.
