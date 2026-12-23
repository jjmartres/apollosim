# Implementation Plan: Launch and Earth orbit

**Branch**: `aps-121-launch-earth-orbit` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/121-launch-earth-orbit/spec.md`

## Summary

Phase 01 of Apollo 11 becomes flyable in the command module, as a new phase of the CM flight
(`cruise::Cruise`), like the entry and lunar orbit insertion:

- **Start.** GET 000:00:00 on pad 39A, the Saturn V on the pad with its masses, the platform on the
  launch-pad orientation (Z down, X downrange at the flight azimuth 72.058°) with the
  gyrocompassing misalignment, the computer in P02.
- **Saturn V.** A new launch-vehicle model in the simulation (`saturn`): three stages with their
  thrust and mass flow, drag through the existing atmosphere, the events at the Flight Evaluation
  Report's times (inboard cutoffs, staging, interstage and tower jettison, mixture ratio shift),
  the S-IC's roll and pitch programme and an iterative guidance for the S-II and S-IVB that cuts
  off on the insertion target. The insertion target is phase 02's start state coasted back to
  0:11:49.3, so the phase joins the next by construction (research R2).
- **Coast.** From insertion the S-IVB stack coasts in the cruise's world; the S-IVB's venting is a
  small thrust solved once at insertion so that the coast reaches phase 02's start state at
  2:34:00 (research R4). The CSM's computer sees none of it, as in flight.
- **Computers.**
  - Simplified CMC: P02 (shown, platform held), P11 started by the lift-off signal or V75
    (V06N62 every 2 s), V82 (V16N44: apogee, perigee, time of free fall), P52 option 3 as today.
  - Comanche055: started in P01 → P02 with the pad's erasable load (LAUNCHAZ, LATITUDE, AZIMUTH),
    the lift-off discrete on channel 30 bit 5 at 0:00:00.6; its own P11, V82 and P52 run.
- **Ground.** CAPCOM's and the crew's calls at Apollo 11's times, the stations' AOS and LOS, the
  ΔAZ correction, the uplink at 1:43:57, Go for TLI; jumps between the events (none during the
  boost or a P52).
- **Around it.** Boost panel in the cockpit, outcome (in orbit, aligned or not) and score, debrief
  (insertion, orbit, P52 against Apollo 11's), hints, mission select (phase 01 flyable), save
  word, docs and site.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui, crossterm (unchanged); no new crate

**Storage**: save files (`Recording` with the launch phase, save word `launch`)

**Testing**: `cargo test`; full-flight test `crates/apollosim-sim/tests/launch.rs` per computer

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: Cargo workspace (rope → agc → sim → tui → bin)

**Performance Goals**: the boost at the cruise's step for 12 minutes; the coast jumps analytically
between events, so a full flight with jumps takes under a minute of computation with Comanche055
in the tests

**Constraints**: determinism (acts and jumps recorded by tick), trigonometry through
`apollosim_agc::trig` in the computers, no AI mention, historical sources cited

**Scale/Scope**: about 2,500 lines across agc, sim, tui and bin, plus docs

## Constitution Check

- **I. Historical fidelity**: SRC-08 Mission Report (lift-off, insertion, the P52 of 0:48 in
  table 8.6-I, masses in table A-I); new SRC-51, the Saturn V Flight Evaluation Report AS-506
  (event times table 2-2, trajectory tables 4-1 to 4-5, masses section 20); new SRC-50, the Flight
  Journal's day 1 launch and Earth orbit pages (calls, times, stations, the P52's readback);
  SRC-40/SRC-02 Comanche055 (`P11.agc`, `IMU_CALIBRATION_AND_ALIGNMENT.agc` CHKCOMED/PRELTERM,
  `R30.agc` V82, `EXTENDED_VERBS.agc` V75). Placeholders (pitch programme coefficients, drag table,
  the venting's solved thrust, the misalignment's split) are named in research.md.
- **II. Layered architecture**: the Saturn V, its guidance, the venting and the ground in the
  simulation; P02, P11 and V82 in the computers; the panels receive readings.
- **III. Determinism**: the boost and the venting solve are deterministic; jumps recorded as acts.
- **IV. Test-first**: the Saturn V's events and insertion, the insertion target, the venting solve,
  the simplified CMC's P11 and V82, Comanche's lift-off and the jumps come with tests first; the
  full flights are the acceptance.
- **V. Performance**: jumps coast analytically (the existing `coast`).
- **VI. Accessibility**: the boost panel gives every value as text.
- **VII–X**: gates, conventions, portability, coverage.
- **XI. Documentation**: README, CHANGELOG, crate READMEs, `docs/sources.md` (SRC-50, SRC-51),
  roadmap (APS-121 and APS-120 delivered), site, help.

Result: PASS (re-checked after design: PASS).

## Project Structure

### Documentation (this feature)

```text
specs/121-launch-earth-orbit/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/displays.md
├── checklists/requirements.md
└── tasks.md            # /speckit-tasks
```

### Source Code (repository root)

```text
crates/apollosim-agc/src/simplified/p11.rs          # NEW: P02 hold, P11 (lift-off, V75, V06N62)
crates/apollosim-agc/src/simplified/{cmc,nouns,pinball}.rs  # V82 → V16N44, N62, N44
crates/apollosim-agc/src/io.rs                      # lift-off discrete in the inputs
crates/apollosim-agc/src/emulator/{comanche,spacecraft}.rs  # prelaunch setup, channel 30 bit 5
crates/apollosim-sim/src/saturn.rs                  # NEW: Saturn V stages, events, guidance
crates/apollosim-sim/src/cruise/launch.rs           # NEW: phase 01 start, ground, venting, finish
crates/apollosim-sim/src/cruise/{world,flight,ground}.rs  # launch world, steps, jumps, outcome
crates/apollosim-sim/src/{csm,capcom,mission,debrief,hints,scenario}.rs
crates/apollosim-sim/tests/launch.rs                # NEW: full flight per computer
crates/apollosim-tui/src/widgets/cruise.rs          # boost panel (BoostPanel)
crates/apollosim-tui/src/widgets/{debrief,propulsion,mission_select}.rs
crates/apollosim/src/{app,keys}.rs                  # launch, boost panel, j
```

**Structure Decision**: the launch is a CM phase of the cruise engine (same world, computer,
optics, P52 and ground machinery); the Saturn V is its own module, as the S-IVB's TLI model is in
`csm`.

## Complexity Tracking

No constitution violation.
