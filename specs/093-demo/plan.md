# Implementation Plan: Demo recordings

**Branch**: `aps-93-demo` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

`crates/apollosim-sim/examples/demo_flight.rs` flies the Apollo 11 descent with PRO answered at
V99 and V06N64 until 20 s into P64 and prints the recording (APS-74 text). `scripts/demo.sh`
builds the release binary and the example, writes the flight and a settings file (Mocha) in a
scratch `XDG_CONFIG_HOME`, and runs `vhs demo/landing.tape` → `assets/demo.gif`. A `demo` job in
the release workflow installs VHS 2.0.0, ttyd, ffmpeg and JetBrainsMono Nerd Font (checksums
pinned), runs the script and attaches `apollosim-demo.gif`.

## Constitution Check

Docs and release only; the flight is the project's deterministic code. Pass.
