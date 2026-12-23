# Tasks: Lunar orbit insertion

**Input**: design documents in `specs/122-loi/` (plan.md, research.md, data-model.md,
quickstart.md)

**Tests**: test-first, as the constitution requires (IV). Each test task comes before the code it
covers.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Add `FlightPhase::LunarOrbit` (phase 03, command module, start 075:35:00, save name
  `loi`) to `crates/apollosim-sim/src/scenario.rs`, with its round-trip test there first.
- [X] T002 Create the module `crates/apollosim-sim/src/cruise/lunar.rs` (declared in
  `cruise/mod.rs`) with Apollo 11's lunar constants from research R1 and R8: table 7-II's LOI
  states, table 7-V, the LOS/AOS times, the END (080:35:00) and the two plans
  (data-model.md LOI plans `name`, `.read_up`, `.tig`, `.pad`, `.weight`, `.orbit`, `.flown`).
  A test checks each |pad| against the PAD's ΔVT within 0.2 ft/s (the validation rule in
  data-model.md LOI plans `pad`).

## Phase 2: Foundational (blocking)

- [X] T003 [P] Tests then code: the Moon-fixed frame and `from_flight`/`flight` about the Moon
  (research R2). Table 7-II's ignition state must round-trip, and `apsides_about_moon` (data-model
  `Orbit`) must give a circular orbit's radius, in `crates/apollosim-sim/src/cruise/lunar.rs`.
- [X] T004 [P] Tests then code: `Primary` in the simplified CMC (research R6, data-model
  `Primary`), in `crates/apollosim-agc/src/simplified/cmc.rs`. Navigation with lunar gravity,
  `coasted` on μ_moon, P30's local vertical axes about the Moon, and N42 and N62 altitudes above
  1,737.4 km. A lunar circular orbit must stay circular over one revolution, and N42 must show it.
- [X] T005 [P] Tests then code: Comanche055's lunar uplink (research R7, data-model `Comanche
  lunar uplink`), in `crates/apollosim-agc/src/emulator/comanche.rs`. B27/B5 scaling, CMOONFLG and
  MOONFLAG set, and average-G with μ_moon. Reading the state back must give the uplinked vector.
- [X] T006 Tests then code: `lunar::start_state()`, the backward full-gravity coast from table
  7-II (research R3), and the masses (research R4), in `cruise/lunar.rs`. Coasting it forward
  with `world::coast` must reach table 7-II within 50 m.
- [X] T007 Tests then code: `lunar::solve(plan, state, now) -> Pad`, the finite-burn,
  two-parameter targeting (research R5), in `cruise/lunar.rs`. Add `Pad.orbit` in
  `cruise/ground.rs` (data-model LOI plans). From the start state the LOI-1 solve must
  reach 169.7 × 60.0 within 0.5 n.mi. and the LOI-2 solve 66.1 × 54.5.

## Phase 3: User Story 1 — Fly LOI-1 behind the Moon (P1) 🎯 MVP

**Goal**: phase 03 starts at 075:35:00 with the LOI-1 PAD; P30 and P40 fly the burn into a
169.7 × 60.0 orbit; LOS and AOS are logged.

**Independent test**: `lunar_orbit.rs` LOI-1 part, on both computers.

- [X] T008 [US1] Write the full-flight test `crates/apollosim-sim/tests/lunar_orbit.rs`, reusing
  the translunar crew script pattern. It loads the PAD in P30 and flies P40, and asserts the
  orbit after LOI-1 within 5 n.mi. and the firing time within 15 s, on the simplified CMC and on
  Comanche055 (fails first).
- [X] T009 [US1] Add `World::lunar_orbit()` in `crates/apollosim-sim/src/cruise/world.rs`: the
  docked stack at the start state, the Moon-relative platform and REFSMMAT (research R3), and no
  drift.
- [X] T010 [US1] Make `Cruise::new` handle `LunarOrbit` in `crates/apollosim-sim/src/cruise/flight.rs`:
  - the world and the computers' setup;
  - the uplink about the Moon in `CmComputer::uplink` when in phase 03;
  - the Comanche setup with the 62,710 + 33,294.5 lb weights.
- [X] T011 [US1] Ground for phase 03 in `cruise/flight.rs`, with the new callouts and event kinds
  in `crates/apollosim-sim/src/capcom.rs` and `events.rs`:
  - the LOI-1 PAD solved and listed at the start;
  - LOS and AOS events;
  - CAPCOM silent in between;
  - the burn status call at AOS.
- [X] T012 [US1] Burns and outcome in `cruise/flight.rs`: `watch_burn` names LOI-1 and LOI-2 from
  the lunar plans; `finish` ends with `NoLoi`, `Impact` or `LunarOrbit` (research R9, data-model
  `Outcome`); the score follows; the EMS and the SPS propellant work in phase 03.
- [X] T013 [US1] Make the flight unit tests in `crates/apollosim-sim/src/cruise/flight_tests.rs`
  pass:
  - the start at 075:35:00 with the PAD;
  - the LOS and AOS log;
  - no jump past an unflown LOI-1;
  - the outcome NoLoi at the end without a burn.

## Phase 4: User Story 2 — Circularise with LOI-2 (P2)

**Goal**: `j` goes to the LOI-2 PAD with a fresh uplink; P40 flies to 66.1 × 54.5; the debrief
compares.

**Independent test**: `lunar_orbit.rs` complete flight.

- [X] T014 [US2] Extend `tests/lunar_orbit.rs` to the jump, the LOI-2 burn, the orbit within
  5 n.mi., the firing time within 3 s and the outcome `LunarOrbit` (fails first).
- [X] T015 [US2] Jumps for phase 03 in `cruise/flight.rs` (research R8): to 078:58:58 after
  LOI-1, then to TIG − 15 min. At the read-up: the LOI-2 PAD solved, the callout, and the state
  vector uplinked.
- [X] T016 [US2] Debrief data in `cruise/flight.rs`: the orbit after each burn, kept for the
  debrief view.

## Phase 5: User Story 3 — Guided like the other phases (P3)

- [X] T017 [P] [US3] Hints: a `Context::LunarOrbit` reusing the PAD/P30/P40 rules plus a LOS
  line, tested first in `crates/apollosim-sim/src/hints/tests.rs`, code in
  `crates/apollosim-sim/src/hints.rs`. The full-flight crew follows the hints (common::Hints).
- [X] T018 [P] [US3] Make phase 03 flyable in `crates/apollosim-sim/src/mission.rs` ("CM · P30
  P40", difficulty 3, 300 minutes from 075:35 to 080:35, briefing), updating that module's tests.
- [X] T019 [US3] App wiring in `crates/apollosim/src/app.rs`, with tests there:
  - launch;
  - the save name and resume;
  - the replay;
  - the panel title;
  - the Moon-centred map;
  - the debrief view.
- [X] T020 [P] [US3] The Moon-centred map in `crates/apollosim-tui/src/widgets/cruise.rs`: a
  `centre` option drawing the Moon to scale, with a snapshot test. Add the lunar orbit rows to
  the debrief view in its widget file.

## Phase 6: Polish & cross-cutting

- [X] T021 [P] Docs:
  - README phase table and help;
  - `crates/*/README.md`;
  - CHANGELOG Unreleased/Added;
  - `docs/sources.md` (SRC-47, coverage row, gaps);
  - `docs/roadmap.md` (APS-122 delivered);
  - `site/index.html` (phase 03 flyable).
- [X] T022 Quality gates:
  - `cargo fmt --check`;
  - `cargo clippy --all-targets -- -D warnings`;
  - `cargo test --release --workspace`;
  - `scripts/check-layering.sh`;
  - `cargo deny check`.
- [X] T023 Manual run in tmux (quickstart step 3), then commit, open the PR and watch CI.

## Dependencies

- T001–T002 → T003–T007 (T003, T004, T005 in parallel; T006 needs T003; T007 needs T006).
- US1 (T008–T013) needs Phase 2. US2 needs US1. US3 needs US1; T017, T018 and T020 run in
  parallel.
- Polish comes last.

## Implementation strategy

MVP = US1 (LOI-1 on both computers). Then LOI-2, the guidance and the docs, all in one PR.
