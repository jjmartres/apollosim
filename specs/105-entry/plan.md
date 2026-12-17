# Implementation Plan: Entry and splashdown

**Branch**: `aps-105-entry` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

## Summary

Phase 09 of Apollo 11 becomes flyable as a new phase of the command module's flight
(`cruise::Cruise`, `FlightPhase::Entry`): the CSM coasts from 194:40:00 GET to CM/SM separation,
the command module enters the atmosphere under P61–P67 on either computer and the Earth landing
system brings it down to splashdown.

- **Atmosphere and aerodynamics** (`apollosim-sim`):
  - `atmosphere`: the US Standard Atmosphere 1976 (density, temperature, pressure, speed of
    sound) to 86 km, an exponential above (research R3);
  - `entry::aero`: Apollo 11's trim aerodynamics by Mach (SRC-45 table I), the reference area
    (SRC-46), the lift rolled about the relative wind by the bank angle (R4).
- **Vehicle** (`apollosim-sim::csm`): new stages `Csm` (the LM gone) and `Cm` (the CM alone):
  the CM's mass and inertia (SRC-08), its 12 RCS jets driven by the same channel bits as the
  entry DAP's codes (R5), the aerodynamic forces and a restoring moment toward trim, the Earth
  landing system (`entry::els`, R8). The Earth's rotation gives the relative wind.
- **World** (`cruise::world`): the entry start state (table 7-VII's entry interface coasted
  back to 194:40:00, R2), separation on the crew's PRO at V50N25 00041 (R6), the blackout window
  (R7), the EMS (R12), splashdown.
- **Simplified CMC** (`apollosim-agc::simplified`): P61–P67 with Comanche's displays, a
  condensed port of REENTRY_CONTROL's guidance (targeting, initial roll, constant drag,
  HUNTEST, up-control, Kepler, final phase on the reference table) and the entry DAP (R9).
- **Comanche055** (`apollosim-agc::emulator`): the entry set-up (pad loads LADPAD, LODPAD,
  ALFAPAD, EMSALT, the splash target; the entry REFSMMAT), the CM jets on channels 5 and 6 (R10).
- **Flight** (`cruise::flight`): `FlightPhase::Entry` start, events and CAPCOM calls (Evans),
  jumps (R11), the entry result, the debrief data and the score (R13).
- **Mission select**: phase 09 flyable for Apollo 11 only.
- **Front-end**: an entry panel in place of the cruise panel (EMS g-meter and range to go,
  g-vs-V trace, altitude, speed, flight-path angle, bank, g and peak, BLACKOUT, DROGUE, MAIN),
  a ground-track map, the debrief lines, manual roll keys, the help (R14).

## Technical Context

- **Language/Version**: Rust 2024, MSRV 1.89
- **Primary Dependencies**: ratatui. No new crates.
- **Storage**: saved flights gain the phase `Entry` and the manual roll acts; old saves load.
- **Testing**: unit tests for the atmosphere, the aerodynamics, the ELS, the CM jets and
  inertia, the guidance phases, the wiring; full flights in `crates/apollosim-sim/tests/entry.rs`
  on both computers.
- **Target Platform**: Linux, macOS and Windows terminals
- **Project Type**: Cargo workspace (bin + libraries)
- **Performance Goals**: the entry steps within the frame budget; the Comanche flight test
  under a few minutes in release.
- **Constraints**: the translunar phase and the LM phases unchanged; replays deterministic.
- **Scale/Scope**: one phase, one vehicle stage, one program family (P61–P67) on two computers.

## Constitution Check

- **I. Historical fidelity**: SRC-08 (table 7-VII, entry, landing, masses and inertias), SRC-02
  (P61-P67, REENTRY_CONTROL, CM_ENTRY_DIGITAL_AUTOPILOT, ENTRY_LEXICON), new SRC-43 (AFJ day 9:
  Entry PAD, times, calls), SRC-44 (ELS), SRC-45 (trim aerodynamics, guidance phases), SRC-46
  (reference area). Placeholders named in research.md: the CM jet arms, the aerodynamic
  restoring moment, the drogue drag area, the blackout window's speed, the pad load (nominal).
- **II. Layered architecture**: atmosphere, aerodynamics, ELS and the CM in the simulation; the
  guidance in the computers; the panel receives readings. rope → agc → sim → tui → bin.
- **III. Determinism**: pure functions of state and time; acts recorded by step; trigonometry
  through `apollosim_agc::trig`.
- **IV. Test-first**: atmosphere, aero, ELS, guidance and wiring tests before the code; the full
  flights as acceptance tests.
- **V. Performance**: table lookups and one more force per step.
- **VI. Accessibility**: Catppuccin roles; annunciators by text, not colour alone.
- **VII–X**: the gates, conventions, portability and coverage as usual.
- **XI. Documentation**: README, CHANGELOG, crate READMEs, sources (SRC-43…46), roadmap, site
  and help in the PR.

Result: PASS.

## Project Structure

```text
crates/apollosim-agc/src/simplified/cmc.rs          # + P61–P67 flow and displays
crates/apollosim-agc/src/simplified/entry.rs        # new: entry guidance and DAP (port)
crates/apollosim-agc/src/emulator/comanche.rs       # entry set-up (pad loads, REFSMMAT)
crates/apollosim-agc/src/emulator/spacecraft.rs     # CM jets (unchanged bits, documented)
crates/apollosim-sim/src/atmosphere.rs              # new: US 1976 atmosphere
crates/apollosim-sim/src/entry/{mod,aero,els}.rs    # new: trim aerodynamics, landing system
crates/apollosim-sim/src/csm.rs                     # + Csm and Cm stages, CM jets, aero forces
crates/apollosim-sim/src/cruise/world.rs            # entry start, separation, blackout, EMS
crates/apollosim-sim/src/cruise/flight.rs           # Entry phase, events, jumps, result, score
crates/apollosim-sim/src/{scenario,mission}.rs      # FlightPhase::Entry, phase 09 flyable
crates/apollosim-sim/tests/entry.rs                 # new: full entries on both computers
crates/apollosim-tui/src/widgets/entry_panel.rs     # new: EMS and entry instruments
crates/apollosim-tui/src/widgets/entry_map.rs       # new: ground track to the target
crates/apollosim-tui/src/widgets/debrief.rs         # entry lines
crates/apollosim/src/{app.rs,keys.rs}               # launch, panel, manual roll, help
```

## Complexity Tracking

None.
