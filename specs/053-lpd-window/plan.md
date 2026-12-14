# Implementation Plan: LPD reticle and window geometry

**Branch**: `aps-53-lpd-window` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/053-lpd-window/spec.md`

## Summary

`TerrainView` gains an aim (heading, elevation) through a shared `Camera` (projection of body
directions to pixels and back). A new `CommanderWindow` widget renders the terrain aimed at the
window's centre, fitted to its outline (figure 25, SRC-29), paints the cabin outside the outline,
the LPD scale and horizontal line, the site marker, then draws the raster and the scale's labels.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: tui unit tests (mask, marker at the agc's `lpd_angle`, no marker behind or outside,
camera round trip), snapshots of the window, criterion benchmark.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: 100×36 window < 8 ms in release.

**Constraints**: one projection for every layer; nothing drawn outside the area.

**Scale/Scope**: `widgets/terrain_view.rs` (camera), `widgets/window.rs` (new), bench, docs,
`docs/sources.md` (SRC-29).

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: outline from SRC-29 figure 25, LPD definition and 65° edge from SRC-18; graduation spacing a documented placeholder. |
| II. Layered Architecture | Pass: tui only. |
| III. Deterministic Simulation | N/A (rendering). |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass: benchmarked. |
| VI. Accessibility & Theming | Pass: theme colours per flavour (cabin `surface0`, reticle `peach`, marker `green`). |
| VII–X | Pass. |
| XI. Documentation | tui README, sources (SRC-29), CHANGELOG. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-tui/src/widgets/terrain_view.rs  # Camera, aimed TerrainView
crates/apollosim-tui/src/widgets/window.rs        # CommanderWindow, outline, LPD scale, marker
crates/apollosim-tui/benches/half_blocks.rs       # window benchmark
docs/sources.md                                   # SRC-29
```

## Complexity Tracking

None.
