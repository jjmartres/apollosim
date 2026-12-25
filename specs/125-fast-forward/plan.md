# Implementation Plan: Fast-forward to the next step

**Branch**: `aps-125-fast-forward` | **Date**: 2026-12-25 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/125-fast-forward/spec.md`

## Summary

`>` runs the flight as fast as the machine allows, for real, to two minutes before the phase's
next step, then returns to ×1 with a notice. The simulation crate gives each flight its steps
(`next_step`, with a refusal reason) and an attention snapshot (what needs the player); the app
runs steps against a frame-time budget while a fast-forward is set, stops at the stop time or on
an attention change, and shows it in the header. Nothing is recorded: the rate is not part of a
flight's input.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89
**Primary Dependencies**: ratatui, crossterm (unchanged)
**Storage**: N/A (the settings file and the flight save are unchanged)
**Testing**: cargo test (unit tests in `apollosim-sim` and `apollosim`, insta snapshots unchanged)
**Target Platform**: Linux, macOS, Windows terminals
**Project Type**: TUI application (workspace: rope → agc → sim → tui → bin)
**Performance Goals**: ≥ 30 FPS during a fast-forward (constitution V); measured speed in
release on one core: cruise simplified ×848, Comanche055 ×417; descent simplified ×2774,
Luminary099 ×599 (research R1)
**Constraints**: deterministic fixed step (constitution III): a fast-forward only changes how
many steps run per frame
**Scale/Scope**: every flight phase (9 Apollo 11 phases, Apollo 12 and 14 descents)

## Constitution Check

- **I. Historical Fidelity**: steps are the phases' sourced times already in the code (PADs,
  TIGs, calls); no new numbers. ✅
- **II. Layered Architecture**: steps and attention in `apollosim-sim`; the loop, keys and header
  in the bin. No upward dependency. ✅
- **III. Deterministic Simulation**: the step size is unchanged; crew inputs stay keyed to ticks;
  the fast-forward is not recorded and a replay is bit-for-bit the same. ✅
- **IV. Test-First**: unit tests for steps, stops and refusals per phase, app tests for the
  loop, keys and header written before the code. ✅
- **V. Performance Budget**: the steps per frame are bounded by a frame-time budget (24 ms), so
  the frame rate holds; measured before (R1) and after. ✅
- **VI. Accessibility & Theming**: the header pill uses theme colours and the plain Unicode `▶▶`
  (no Nerd Font needed, like the warp's `×`). ✅
- **VII–X**: gates, conventions, portability (std `Instant` only), coverage kept. ✅
- **XI. Documentation**: README, help, CHANGELOG, roadmap (APS-125), site in the same PR. ✅

## Project Structure

### Documentation (this feature)

```text
specs/125-fast-forward/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/keys.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/apollosim-sim/src/
├── fast.rs               # Step, Attention, Refusal, the stop rule (new)
├── cruise/flight.rs      # Cruise::next_step, attention
├── scenario.rs           # Flight::next_step, attention (descent, ascent, rendezvous, DOI, surface)
├── surface.rs            # the stay's steps
└── hints.rs              # "> fast-forwards" beside "j jumps"
crates/apollosim/src/app.rs   # `>`, the budgeted loop, interruptions, header pill, notice, help
```

**Structure Decision**: one new module `fast` in the simulation crate for the shared types and
rule; each flight type answers `next_step()` and `attention()`; the app owns the loop.

## Complexity Tracking

None.
