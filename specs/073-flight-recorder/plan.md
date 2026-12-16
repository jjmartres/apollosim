# Implementation Plan: Flight recorder, replay and debrief

**Branch**: `aps-73-flight-recorder` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

The simulation's `Flight` records its inputs (keys, crew-control changes, by step) and a 1 s
trace; `Flight::replaying` rebuilds it and plays the recording back. A sim module `debrief` holds
the sourced Apollo 11 profile and computes the outcome and score. A tui `Debrief` widget draws the
three charts (ratatui `Chart`) and the summary; the application adds the debrief screen, `d`,
the automatic opening, and the replay mode.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89 · **Dependencies**: none new · **Testing**: replay bit
identity, trace, score rules, profile values; widget snapshot; app keys and screens ·
**Performance**: debrief frame < 8 ms · **Constraints**: deterministic.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: every Apollo 11 point cites SRC-06 or SRC-08; the score is labelled a game rule. |
| II. Layers | Pass: recording and debrief data in sim; drawing in tui; keys in the binary. |
| III. Determinism | Pass: replay is the reason for the story; tested bit for bit. |
| IV–XI | Pass: tests first, docs, site. |

## Project Structure

```text
crates/apollosim-sim/src/{scenario,debrief,lib}.rs
crates/apollosim-tui/src/widgets/{debrief,mod}.rs
crates/apollosim/src/{app,keys,settings}.rs
```
