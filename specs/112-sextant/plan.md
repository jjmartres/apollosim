# Implementation Plan: CM navigation — sextant, telescope and P52

**Branch**: `aps-112-sextant` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

## Summary

The translunar cruise (phase 02) gains the CM optics and P52 option 3, flown on both computers.

- **Sky** (`apollosim-sim`):
  - `stars`: the background stars (Yale Bright Star Catalogue to magnitude 3.5, embedded as a
    small table) beside the 37 navigation stars of `sky::CATALOGUE`, all as unit vectors in the
    basic reference frame (mean equator and equinox of 1969.5 as the computer's, research R3).
  - `optics`: the CM optics (shaft, trunnion, mode switch, hand controller, servo toward a
    commanded angle), their line of sight with Comanche's NB1NB2 geometry, and what each view sees.
- **Platform** (`apollosim-sim::cruise::world`): the stable member drifts at a constant rate
  from the start (research R4) and turns under gyro torquing commands.
- **I/O** (`apollosim-agc::io`): sensors gain the optics (shaft, trunnion, mode switch, MARK,
  MARK REJECT); commands gain the optics drive and the gyro torquing (angles about the stable
  member axes).
- **Simplified CMC**: P52 option 3 (nouns 05, 06, 70, 71, 92, 93; V51 and V50N25 00014/15/16),
  the auto optics, the marks, the star angle difference, the torquing angles and the gyro
  torquing.
- **Comanche055** (`apollosim-agc::emulator`): the CSM wiring gains the optics CDUs (CDUT 035,
  CDUS 036), the optics drive (CDUTCMD/CDUSCMD with channel 12 bit 2 and channel 14 bits 12/11),
  channel 12 bit 1 zeroing, the mode switch on channel 33 bits 4–5, MARK/MARK REJECT on channel
  16 bits 6–7 with KEYRUPT2, and the gyro torquing (GYROCMD 047, channel 14 bits 6–10); the
  set-up zeroes the optics.
- **Cruise**: a P52 event at 24:02:00 (jump target, attitude, CAPCOM calls), the optics state,
  recordings of the optics acts, the P52 result, the debrief line and the score.
- **Front-end**: an optics view (telescope and sextant) toggled in place of the trajectory map,
  keys for the mode switch, the hand controller, MARK and MARK REJECT, the help.

## Technical Context

- **Language/Version**: Rust 2024, MSRV 1.89
- **Primary Dependencies**: ratatui. No new crates.
- **Storage**: saved flights gain optics acts (hand controller, switch, marks).
- **Testing**: unit tests for the optics geometry, the drift and torquing, the wiring, the
  simplified P52; full flights in `crates/apollosim-sim/tests/translunar.rs` with a P52 for both
  computers.
- **Target Platform**: Linux, macOS and Windows terminals
- **Project Type**: Cargo workspace (bin + libraries)
- **Performance Goals**: the optics view within the 8 ms frame budget (a few hundred stars
  projected per frame).
- **Constraints**: the LM phases and APS-104's flights unchanged except for the drift (the
  translunar tests gain a P52); replays deterministic; old saves still load.
- **Scale/Scope**: one subsystem (optics) with its views and one program (P52).

## Constitution Check

- **I. Historical fidelity**: SRC-41 (P52 times, stars, N05, N93, attitude, calls), SRC-02
  (P51-P53, R52–R55, STAR_TABLES, T4RUPT OPTDRIVE, MARKRUPT, IMU mode switching, SXTNB and
  NB1NB2), the Yale Bright Star Catalogue (new SRC-42). Placeholders named in research.md: the
  drift rates, the optics servo and hand controller rates, the fields of view where unsourced.
- **II. Layered architecture**: optics and sky in the simulation; P52 in the computers; the
  views receive projected points. rope → agc → sim → tui → bin.
- **III. Determinism**: drift and torquing are pure functions of time and commands; optics acts
  are recorded by step; trigonometry through `apollosim_agc::trig`.
- **IV. Test-first**: geometry, drift, torquing, wiring and P52 tests before the code.
- **V. Performance**: star projection is a dot product per star; the background table is
  small.
- **VI. Accessibility**: Catppuccin roles; the compact layout keeps the optics view.
- **VII–X**: the gates, conventions, portability and coverage as usual.
- **XI. Documentation**: README, CHANGELOG, crate READMEs, sources (SRC-41 page, SRC-42),
  roadmap, site and help in the PR.

Result: PASS.

## Project Structure

```text
crates/apollosim-agc/src/io.rs                      # + Optics in Sensors, optics drive and gyro torquing in Commands
crates/apollosim-agc/src/simplified/cmc.rs          # + P52 option 3
crates/apollosim-agc/src/simplified/p52.rs          # new: marks, star angle difference, torquing
crates/apollosim-agc/src/emulator/spacecraft.rs     # + optics and gyro wiring (CSM)
crates/apollosim-agc/src/emulator/comanche.rs       # zero the optics in the set-up
crates/apollosim-sim/src/stars.rs                   # new: bright-star background
crates/apollosim-sim/src/optics.rs                  # new: CM optics
crates/apollosim-sim/src/cruise/world.rs            # drift, torquing, optics in the world
crates/apollosim-sim/src/cruise/flight.rs           # P52 event, acts, result, score
crates/apollosim-sim/tests/translunar.rs            # + P52 with both computers
crates/apollosim-tui/src/widgets/optics_view.rs     # new: telescope and sextant views
crates/apollosim-tui/src/widgets/debrief.rs         # P52 line
crates/apollosim/src/{app.rs,keys.rs}               # view toggle, optics keys
```

## Complexity Tracking

None.
