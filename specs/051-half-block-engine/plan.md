# Implementation Plan: Half-block rendering engine

**Branch**: `aps-51-half-block-engine` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/051-half-block-engine/spec.md`

## Summary

`widgets/canvas.rs` gains `Pixels`, an owned RGB raster at the supersampled resolution (2×4
samples per cell), filled per sample or from a function and drawn as half-block cells by a rounded
2×2 average. A criterion benchmark measures the 100×36 window through `HalfBlocks` and `Pixels`.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: `criterion` (dev-dependency, benchmark only).

**Storage**: N/A

**Testing**: unit tests in `canvas.rs`; benchmark `crates/apollosim-tui/benches/half_blocks.rs`.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: < 8 ms per 100×36 frame in release (constitution V: 30 FPS at 160×48).

**Constraints**: no per-frame allocation once sized; existing snapshots unchanged.

**Scale/Scope**: one widget module, one benchmark, Cargo manifests, README, CHANGELOG.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | N/A (rendering infrastructure). |
| II. Layered Architecture | Pass: tui only. |
| III. Deterministic Simulation | N/A (no simulation change). |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass: measured with criterion; bounded allocation. |
| VI. Accessibility & Theming | Pass: colours come from callers; overlay contrast unchanged. |
| VII. Quality Gates | Pass: `criterion` licence (Apache-2.0 OR MIT) checked by cargo deny. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass. |
| X. Code Coverage | Pass (benchmarks excluded from coverage, as test code). |
| XI. Documentation | TUI README (canvas, benchmark results), CHANGELOG. No user-visible change for the site. |

Post-design re-check: unchanged, all pass.

## Project Structure

```text
crates/apollosim-tui/src/widgets/canvas.rs   # Pixels
crates/apollosim-tui/src/widgets/mod.rs      # re-export
crates/apollosim-tui/benches/half_blocks.rs  # criterion benchmark
crates/apollosim-tui/Cargo.toml              # criterion dev-dependency, [[bench]]
```

## Complexity Tracking

None.
