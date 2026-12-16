# Implementation Plan: Spacecraft interfaces for the emulator

**Branch**: `aps-86-spacecraft` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

`emulator::spacecraft::Spacecraft` holds the LM's side of the wiring. `Computer::step` calls
`sense` with the step's sensors, `tick` after every instruction or counter cycle, which runs the
radar gate, held clicks, hand-controller reads, CDU pulses and jitter, and `command` at the end
of the step. `Computer::set_radar_cdu_jitter` switches the Apollo 11 cycle stealing.

## Constitution Check

- I (fidelity): bits, counters and scale factors from Luminary099 (SRC-01) and the Virtual AGC
  engine (SRC-31); simplifications listed in the module doc.
- II (layering): stays in `apollosim-agc`; the jet table matches `apollosim-sim::rcs::JETS`
  without depending on it.

Pass.
