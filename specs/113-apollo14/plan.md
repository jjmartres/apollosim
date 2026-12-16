# Implementation Plan: Apollo 14 abort-switch workaround

**Branch**: `aps-113-apollo14` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

`Mission` gains Apollo 14 (Antares, February 1971, Fra Mauro). Its `Descent` carries the mission
report's PDI state and masses, the target (LROC LM moved 55 ft S and 165 ft W), the +2,800 ft
site update, the debrief profile and a new flag, `abort_fault`: the ABORT switch is failed.

`Simulation` gains a failed-switch fault: the ABORT discrete reaches the computer (channel 30
bit 1 for Luminary099) without the crew's switch, so it does not end the flight by itself.
`Flight` sets it from the mission, and ends the flight with `Outcome::Abort` once the computer
shows P70 or P71 in PROG.

Luminary099 needs no change: its R10 abort check and P63's TIG-0 logic give exactly the
behaviour, with the adapted keys (research.md R1–R2). The simplified computer gets the same
behaviour (research.md R3):

- a small erasable model: MODREG at 1011 (its program), FLAGWRD9 at 105 (bit 400 = LETABORT),
  other words kept in a map;
- nouns 01 (machine address: the address in R3 first, then R1) and 07 (ECADR, bits, set/reset);
- P63IGN sets LETABORT; TIG-0 arms the ZOOM only if MODREG is 63; the burn goes on while MODREG
  is 70 or 71; R10's abort monitor starts P70 (or P71 for ABORT STAGE).

CAPCOM gets Apollo 14's script (Haise, Antares) and two adapted read-ups of the keys. The
application cycles three missions; the briefing names the keys.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui (TUI), no new crates

**Storage**: saved flights: `mission=apollo14` is a new value of an existing key

**Testing**: cargo test; full-flight tests in `crates/apollosim-sim/tests/apollo14.rs`

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: Cargo workspace (bin + libraries)

**Performance Goals**: unchanged (one flag test per step)

**Constraints**: Apollo 11 and 12 unchanged (SC-005); determinism (replays)

**Scale/Scope**: about 10 files across agc, sim, tui and the binary, plus one test flight file

## Constitution Check

- **I. Historical fidelity**: Apollo 14 numbers cited from SRC-35 (Mission Report), SRC-36 (ALSJ)
  and SRC-34 (LROC); the flown keys from SRC-36 and SRC-37 (Luminary178). The adaptation to
  Luminary099 (address 1011, no ZOOMFLAG, first entry after TIG) is documented in the module
  docs, the briefing, CAPCOM's read-up, the README and the roadmap, with the listing lines
  (SRC-01 `P70-P71.agc` 10,11; `BURN_BABY_BURN` TIG-0, P63IGN).
- **II. Layered architecture**: the fault lives in `apollosim-sim`; the simplified computer
  models Luminary099 only (no missions); the TUI gets strings.
- **III. Determinism**: the fault is a mission constant; the keys are recorded inputs.
- **IV. Test-first**: unit tests for N01/N07 loads, the abort monitor, TIG-0 arming, the burn
  surviving MODREG 71, mission data, CAPCOM's script; then full flights with and without the
  workaround for both computers, and the re-enable abort.
- **V. Performance**: no new per-frame work.
- **VII–X**: gates unchanged, coverage above 90%.
- **XI. Documentation**: README, crate READMEs, CHANGELOG, sources, roadmap, site in the same PR.

Pass.

## Project Structure

### Documentation (this feature)

```text
specs/113-apollo14/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/ui.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/apollosim-agc/src/simplified/   erasable model, nouns 01/07, abort monitor, TIG-0 arming
crates/apollosim-sim/src/simulation.rs  abort fault
crates/apollosim-sim/src/mission.rs     Apollo 14, Descent::abort_fault
crates/apollosim-sim/src/scenario.rs    fault from the mission, abort outcome on P70/P71
crates/apollosim-sim/src/touchdown.rs   abort assessment from the computer
crates/apollosim-sim/src/capcom.rs      Apollo 14 script and read-ups
crates/apollosim-sim/src/debrief.rs     Apollo 14 profile
crates/apollosim-sim/tests/apollo14.rs  full flights
crates/apollosim-tui/src/widgets/       debrief sources label, tones of new callouts
crates/apollosim/src/app.rs             three missions
```

**Structure Decision**: existing workspace; no new crate.

## Complexity Tracking

None.
