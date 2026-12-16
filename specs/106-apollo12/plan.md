# Implementation Plan: Apollo 12 pinpoint landing

**Branch**: `aps-106-apollo12` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

`apollosim-sim::mission` gains `Mission` (Apollo 11, Apollo 12): its name and date, the LM's
call sign, its phase catalogue and its descent data (`mission::Descent`):

- the PDI time and state, the target, the masses and the planned landing time;
- the navigation error and its update;
- CAPCOM's script and the debrief's reference points.

`scenario` reads that data instead of Apollo 11 constants, which are kept as Apollo 11's values.
`Options` gains `mission` and `site_update`. Both are saved in the `options` line, and a flight
saved without them loads as Apollo 11 with the update on.

The computers' landing site starts 4,200 ft uprange of the target (research.md R3). At the
update time,
`Flight::step` uplinks a landing site shift to the computer:

- `Lgc::uplink_landing_site(downrange)` rotates the burn's LAND, or the pending site if no burn
  has started yet;
- `Luminary::uplink_landing_site(downrange)` rotates LAND in erasable, and keeps the shift in
  place when it puts LAND back on +X after GUIDINIT.

CAPCOM follows a per-mission script. Apollo 12's call-outs come from the ALSJ transcript. The
debrief takes the mission's reference profile. The application cycles the mission with `m`
and the update with `u`. The mission select widget takes the subtitle and phases of the chosen
mission. The status line, the debrief title and the event log name the mission.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui (TUI), no new crates

**Storage**: saved flights (text, `apollosim-flight 1`); the format gains optional keys only

**Testing**: cargo test; full-flight tests in `crates/apollosim-sim/tests/`, insta snapshots for
widgets

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: Cargo workspace (bin + libraries)

**Performance Goals**: unchanged flying frame budget (no extra per-step cost beyond one time check)

**Constraints**: Apollo 11 bit-identical (FR-012); determinism (replays)

**Scale/Scope**: about 6 source files changed per crate, plus 2 new test flights

## Constitution Check

- **I. Historical fidelity**:
  - Every Apollo 12 number is cited in a new SRC entry: the Apollo 12 Mission Report, the ALSJ
    Apollo 12 landing page and the LROC coordinates.
  - Three adaptations are documented in the module docs, the briefing and the README: the
    uplinked update (Luminary116's Noun 69 is not in Luminary099), Luminary099 flying Apollo 12,
    and the same site sphere.
- **II. Layered architecture**: mission data lives in `apollosim-sim`. Each AGC crate gets one
  uplink method and knows nothing of missions. The TUI receives strings and phases.
- **III. Determinism**: the update is triggered by the ground elapsed time, not by input, so
  replays reproduce it.
- **IV. Test-first**:
  - Tests come first for the mission data, both uplinks, the options round trip, CAPCOM's Apollo
    12 script and the debrief profile.
  - Then two full Apollo 12 flights (simplified and Luminary099), plus one without the update.
- **V. Performance**: nothing new per frame.
- **VII–X. Quality gates and coverage**: the gates are unchanged, and coverage stays above 90%.
- **XI. Documentation**: README, crate READMEs, CHANGELOG, sources, roadmap notes and the site
  (mission choice), all in the same PR.

Pass.

## Project Structure

### Documentation (this feature)

```text
specs/106-apollo12/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/ui.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/apollosim-agc/src/simplified/{mod.rs,landing.rs}   uplink_landing_site
crates/apollosim-agc/src/emulator/luminary.rs              uplink_landing_site
crates/apollosim-sim/src/mission.rs                        Mission, Descent data, phases
crates/apollosim-sim/src/scenario.rs                       options, initial state, uplink
crates/apollosim-sim/src/capcom.rs                         per-mission script
crates/apollosim-sim/src/debrief.rs                        per-mission profile
crates/apollosim-sim/tests/apollo12.rs                     full flights
crates/apollosim-tui/src/widgets/{mission_select,debrief}.rs  mission strings
crates/apollosim/src/{app.rs,keys.rs}                      m and u keys, status line
docs/sources.md, README.md, CHANGELOG.md, docs/roadmap.md, site/
```

**Structure Decision**: existing workspace layering; no new crate.
