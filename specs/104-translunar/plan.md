# Implementation Plan: Translunar injection and midcourse corrections

**Branch**: `aps-104-translunar` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

## Summary

Apollo 11's phase 02 "Translunar injection" becomes flyable, from 2:34:00 GET in the parking
orbit to 75:49:50 (the time of LOI ignition). It is the first command module story (ADR 0003).

- **World** (`apollosim-sim`), all new modules:
  - `earth`: constants, Earth rotation (GMST from the launch epoch), geographic and
    flight-path states;
  - `ephemeris`: low-precision analytical Moon and Sun (Meeus);
  - `csm`: the docked CSM and LM (SPS with TVC gimbal, SM RCS, docked inertia) and the S-IVB
    stack with its Instrument Unit;
  - `cruise`: the Earth-centred world (Earth, Moon and Sun gravity), the event schedule and
    jumps, the ground's PADs and state vector uplinks, the burn records, the outcome,
    recordings, and the CAPCOM calls.
- **I/O** (`apollosim-agc::io`): commands gain the TVC gimbal drive (pitch and yaw angles). The
  existing `engine` flag drives the SPS.
- **Simplified CMC** (`apollosim-agc::simplified::cmc`): P00, P30, P40 and P47; nouns 33, 40,
  62, 81, 83 and 85; the CM's ten lamps. It reuses the simplified computer's DSKY and PINBALL
  conventions and has its own small executive.
- **Comanche055** (`apollosim-agc::emulator`):
  - the emulator's wiring gains a CSM variant: SPS on channel 11 bit 13, TVC from TVCPITCH and
    TVCYAW at 85.41″ a bit with channel 12 bit 8, SM RCS jets on channels 5 and 6, and the IMU
    as for the LM;
  - `comanche.rs` sets up the computer: boot, DAP data, masses, REFSMMAT, state vector and
    clock, and uplinks after jumps.
- **Front-end**:
  - phase 02 becomes flyable for Apollo 11;
  - a cruise cockpit (DSKY, FDAI, a window with the Earth and the Moon, SPS and EMS panel, log);
  - `j` jumps to the next event, and warp goes up to ×100;
  - a cruise debrief;
  - saves record `phase=translunar`.

## Technical Context

- **Language/Version**: Rust 2024, MSRV 1.89
- **Primary Dependencies**: ratatui. No new crates.
- **Storage**: saved flights gain `phase=translunar` and `jump` acts.
- **Testing**:
  - unit tests for the ephemerides, the Earth frames, the CSM, the IU, the targeting and the
    CMC programs;
  - full flights in `crates/apollosim-sim/tests/translunar.rs`, with both computers.
- **Target Platform**: Linux, macOS and Windows terminals
- **Project Type**: Cargo workspace (bin + libraries)
- **Performance Goals**: 73 h of mission time in each full-flight test, mostly jumped (coasts
  propagated at a coarse step without the computer). Each test runs well under five minutes in
  CI. Warp ×100 stays interactive in release.
- **Constraints**:
  - the LM phases are unchanged;
  - replays are deterministic;
  - old saves still load.
- **Scale/Scope**: a new vehicle, a new world and a new computer, with all their front-end.

## Constitution Check

- **I. Historical fidelity**:
  - SRC-08 (tables 7-II, 7-III, B-1, 8-X): the times, states, masses and ΔVs;
  - SRC-41 (AFJ, new): the PADs and call-outs;
  - SRC-02 (Comanche055): FENG, 3MDOT, the TVC scaling and the channels;
  - Meeus: the ephemerides.
  
  The placeholders are named as such in research.md: the S-IVB thrust and pitch programme, the
  SM RCS geometry and the TVC servo rate. So is the adaptation of the roadmap's P15.
- **II. Layered architecture**: the bodies, vehicles and ground live in the simulation; the
  programs live in the computers; the TUI receives values. The new modules follow
  rope → agc → sim → tui → bin.
- **III. Determinism**: no wall clock. Jumps are recorded acts, replayed at the same step. The
  ephemerides are pure functions of GET.
- **IV. Test-first**: unit tests come before the code, and full flights are tested with both
  computers.
- **V. Performance**: per step, the work is one ephemeris evaluation per integrator stage and a
  handful of bodies. The work done during jumps is bounded.
- **VI. Accessibility**: Catppuccin roles, the 16-colour fallback and the compact layout are
  reused.
- **VII. Gates**: fmt, clippy, test, layering, deny, coverage above 90 %, and package.
- **VIII. Conventions**: Conventional Commits and Keep a Changelog.
- **IX. Portability**: pure Rust.
- **X. Coverage**: unit tests cover the new modules.
- **XI. Documentation**: README, CHANGELOG, crate READMEs, `docs/sources.md` (SRC-41), the
  roadmap, the site and the in-app help are updated in the PR.

Result: PASS. There are no violations.

## Project Structure

```text
crates/apollosim-agc/src/io.rs                      # + Tvc in Commands
crates/apollosim-agc/src/simplified/cmc.rs          # new: simplified CMC
crates/apollosim-agc/src/simplified/cmc_tests.rs
crates/apollosim-agc/src/emulator/spacecraft.rs     # + Vehicle::Csm wiring
crates/apollosim-agc/src/emulator/comanche.rs       # new: Comanche055 set-up
crates/apollosim-agc/src/dsky.rs                    # CM light set
crates/apollosim-sim/src/earth.rs                   # new
crates/apollosim-sim/src/ephemeris.rs               # new
crates/apollosim-sim/src/csm.rs                     # new: CSM + S-IVB models
crates/apollosim-sim/src/cruise.rs                  # new: world, events, ground, Cruise flight
crates/apollosim-sim/src/mission.rs                 # phase 02 flyable for Apollo 11
crates/apollosim-sim/tests/translunar.rs            # new: full flights
crates/apollosim-tui/src/widgets/cruise_view.rs     # new: window/EMS/SPS panels
crates/apollosim-tui/src/widgets/debrief.rs         # cruise mode
crates/apollosim/src/app.rs                         # Cruise flight alongside Flight
```

## Complexity Tracking

`Cruise` is a second flight type beside `Flight`, not a generalisation of it. `Flight` is tied
to the LM's world (terrain, radars, touchdown). Making it generic would touch every LM phase.
The app holds either flight and dispatches on it.
