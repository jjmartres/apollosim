# Implementation Plan: Procedural lunar terrain in perspective

**Branch**: `aps-52-terrain-view` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/052-terrain-view/spec.md`

## Summary

The sim's terrain gains West crater and its boulder field, and `Terrain::surface`, the height and
slope prefiltered for a footprint, computed analytically from the same populations. `moon` gains the
Sun's direction at landing. The TUI gains `TerrainView`, a ray caster that renders the LM's forward
view into the APS-51 `Pixels` raster: one ray per pixel against the landing-site sphere, four
coverage sub-rays, Lambert shading in the theme's ramp.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: sim unit tests (surface, prefilter, West crater, sun); tui unit tests (horizon dip,
crater shading, sky); criterion benchmark of the view; re-pinned closed-loop runs.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: 100×36 view < 8 ms in release (approach and 150 m).

**Constraints**: terrain functions from exactly rounded operations only; `Terrain::height` keeps its
existing populations bit-identical, West crater added on top.

**Scale/Scope**: `terrain.rs`, `moon.rs` (sim); `widgets/terrain_view.rs`, `widgets/canvas.rs`
(`set_pixel`), the benchmark (tui); docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: Sun elevation derived from SRC-08, West crater from SRC-06/SRC-08; placeholders (field of view, Sun azimuth) documented. |
| II. Layered Architecture | Pass: terrain in sim, rendering in tui (tui may depend on sim). |
| III. Deterministic Simulation | Pass: terrain pure and exactly rounded; re-pins justified by West crater. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass: footprint prefilter, one shading sample per pixel, no allocation per frame (caller-owned raster); benchmarked. |
| VI. Accessibility & Theming | Pass: theme ramp per flavour. |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass. |
| X. Code Coverage | Pass. |
| XI. Documentation | sim and tui READMEs, sources (SRC-06/SRC-08 uses), CHANGELOG; site unchanged (the view is not in the app yet). |

Post-design re-check: unchanged, all pass.

## Project Structure

```text
crates/apollosim-sim/src/terrain.rs             # West crater, boulder field, Terrain::surface
crates/apollosim-sim/src/moon.rs                # SUN_ELEVATION, sun()
crates/apollosim-sim/src/simulation.rs          # re-pins
crates/apollosim-tui/src/widgets/canvas.rs      # Pixels::set_pixel
crates/apollosim-tui/src/widgets/terrain_view.rs# TerrainView
crates/apollosim-tui/benches/half_blocks.rs     # terrain view benchmarks
```

## Complexity Tracking

None.
