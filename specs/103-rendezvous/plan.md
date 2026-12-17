# Implementation Plan: Rendezvous with Columbia

**Branch**: `aps-103-rendezvous` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

## Summary

Apollo 11's phase 08 "Rendezvous & docking" becomes flyable from 124:51:00 to station-keeping.

- **World** (`apollosim-sim`):
  - Columbia coasts beside Eagle.
  - A rendezvous radar antenna slews, locks and measures.
  - The THC's translations reach the computer.
  - The flight ends at station-keeping, at 128:15:00, when the RCS runs dry, or in a crash.
- **I/O** (`apollosim-agc::io`): sensors gain the rendezvous radar, crew controls gain the THC,
  and commands gain the radar drive.
- **Simplified computer**: two-body conics (Kepler, Lambert), and P20, P32, P33, P34, P35 and
  P41 with their nouns. The DAP gains translations.
- **Luminary099**:
  - its own programs;
  - the emulator wires the RR (CDUT/CDUS, error counters, channel 12/13/14/33 bits, RNRAD and
    RADARUPT) and the THC (channel 31);
  - a rendezvous set-up with both state vectors.
- **Scenario**: `FlightPhase::Rendezvous`, the initial conditions (research R1), the burns
  record, the end conditions, the CAPCOM and Columbia calls, and saves.
- **Front-end**: phase 08 is flyable; the tapes show the RR; Columbia appears in the window;
  the THC keys and warp up to ×100; a rendezvous debrief.

## Technical Context

- **Language/Version**: Rust 2024, MSRV 1.89
- **Primary Dependencies**: ratatui; no new crates
- **Storage**: saved flights gain `phase=rendezvous`; their crew line gains `thc=x,y,z` (absent
  means centred)
- **Testing**:
  - cargo test, with unit tests for the conics, the radar, the THC and the programs;
  - full flights in `crates/apollosim-sim/tests/rendezvous.rs`.
- **Target Platform**: Linux, macOS, Windows terminals
- **Project Type**: Cargo workspace (bin + libraries)
- **Performance Goals**: three simulated hours per full-flight test (well under five minutes in
  CI); ×100 warp interactive in release
- **Constraints**:
  - the descent and the ascent are unchanged;
  - determinism for replays;
  - old saves still load.
- **Scale/Scope**: the largest story of the epic. New sim modules (`rendezvous.rs`, `rr.rs`), new
  computer modules (`simplified/conic.rs`, `simplified/rendezvous.rs`), emulator wiring, the
  scenario, debrief, CAPCOM and front-end changes.

## Constitution Check

- **I. Historical fidelity**: burns, orbits and times from SRC-08; PAD, call-outs and calls from
  SRC-39 (AFJ, new); the programs' behaviour and the RR interface from SRC-01. The fitted
  Columbia placement and the placeholders (RCS mass, beam width, slew gain) are named as such in
  research.md.
- **II. Layered architecture**: radar and Columbia in the simulation; programs in the computers;
  the TUI receives values. The layering script is unchanged.
- **III. Determinism**: no wall-clock; the conics use `apollosim_agc::trig` where the simplified
  computer needs transcendental functions.
- **IV. Test-first**: unit tests before the code; full flights with both computers.
- **V. Performance**: one more body and one radar per step.
- **VI. Accessibility**: Catppuccin tones reused; RR data or "no data" shown by label, not by
  colour alone.
- **VII–X. Gates and coverage**: fmt, clippy, tests, layering, deny, coverage > 90%, package.
- **XI. Documentation**: README, crate READMEs, CHANGELOG, roadmap, site and sources (SRC-39) in
  this PR.

No violation.

## Project Structure

```text
crates/apollosim-agc/src/io.rs                  # RendezvousRadar, RadarDrive, Translation
crates/apollosim-agc/src/simplified/conic.rs    # new: Kepler, Lambert, apsides
crates/apollosim-agc/src/simplified/rendezvous.rs # new: P20, P32–P35, P41
crates/apollosim-agc/src/simplified/{mod,pinball,nouns,dap}.rs
crates/apollosim-agc/src/emulator/{spacecraft,luminary}.rs # RR and THC wiring, set-up
crates/apollosim-sim/src/rr.rs                  # new: rendezvous radar
crates/apollosim-sim/src/rendezvous.rs          # new: Columbia, burns record, end of flight
crates/apollosim-sim/src/{simulation,scenario,mission,debrief,capcom,time,touchdown}.rs
crates/apollosim-tui/src/widgets/*              # tapes, window, debrief, mission select, help
crates/apollosim/src/{app,keys}.rs              # THC keys, warp, launching the phase
crates/apollosim-sim/tests/rendezvous.rs        # new: full flights
```

## Complexity Tracking

| Risk | Mitigation |
| --- | --- |
| Luminary099's P20/R21/R22 need hardware never emulated (RR CDUs, RADARUPT for the RR) | follow the interface notes from SRC-01 (research R4); unit tests on the wiring; spike P20 alone before the burns |
| Long full-flight tests | the coasts take no crew action; Luminary runs over 20× real time in debug |
| Orbit integration differences between Luminary and the simulation | marks incorporate as in flight; measure in the full-flight test |
| Manual burns by the scripted crew | null N85 in pulses; tolerances per the spec |
