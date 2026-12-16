# Implementation Plan: Emulator debugging tools

**Branch**: `aps-88-debugger` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

- `apollosim-rope::source::SourceMap` reads `data/Luminary099.map`, made from the Virtual AGC
  listing.
- `apollosim-agc::emulator::debug::Location` locates the instruction about to run (Z − 1, with the
  fixed bank).
- `Computer` gains breakpoints, `halt`, `resume` and `single_step`; `Cpu` counts the instructions
  it executes.
- `Flight` holds still while halted.
- `apollosim-tui::widgets::DebuggerPanel` draws the state, and `g` opens it in the application.

## Constitution Check

- I (fidelity): the source lines are the original listing's; the map is checked word by word
  against the rope.
- II (layering): the map lives with the rope (bottom); agc re-exports it; tui and the binary read it
  through agc.
- Quality: tests per layer, a widget snapshot in every flavour, app tests on Luminary099.

Pass.
