# Implementation Plan: Save and resume

**Branch**: `aps-74-save-resume` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

The snapshot is the flight's `Recording` (APS-73). `Recording::to_text` / `from_text` (sim, no
I/O) give a versioned line format; `Flight::resume` flies the recording again to its last step
and hands control back. The application writes and reads `flight.txt` in the settings folder,
binds `w` (save) and `l` (resume), and shows the saved GET and one-line notices.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89 · **Dependencies**: none new · **Testing**: text
round trip and errors, bit-exact resume, app keys and files in a temporary folder ·
**Performance**: a 20-minute flight resumes in < 5 s in release.

## Constitution Check

| Principle | Status |
| --- | --- |
| II. Layers | Pass: the format in sim (strings only); files in the binary. |
| III. Determinism | Pass: resuming relies on, and tests, bit-exact determinism. |
| Others | Pass: tests first, docs, site. |

## Project Structure

```text
crates/apollosim-sim/src/scenario.rs
crates/apollosim/src/{app,keys,settings,main}.rs
```
