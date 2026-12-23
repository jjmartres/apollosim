---
description: "Task list for APS-123, undocking and descent orbit insertion"
---

# Tasks: Undocking and descent orbit insertion

**Input**: Design documents from `specs/123-undock-doi/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, quickstart.md

**Tests**: test-first (constitution IV): each test task comes before its implementation and must
fail first.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Add `FlightPhase::Undocking` (save name `doi`, LM, start 100:12:00) with a save/read
  test in `crates/apollosim-sim/src/scenario.rs` (data-model.md `FlightPhase::Undocking`).
- [X] T002 [P] Add `Outcome::DescentOrbit` and `Outcome::NoDoi` in
  `crates/apollosim-sim/src/touchdown.rs` (data-model.md `Outcome`), with names in the debrief.

## Phase 2: Foundational

- [X] T003 [P] Test then add `Crew.throttle` (data-model.md `Crew.throttle`) in
  `crates/apollosim-agc/src/io.rs`, and the DPS taking the larger of the computer's command and
  the manual throttle in `crates/apollosim-sim/src/dps.rs` (research R7).
- [X] T004 Test then write `crates/apollosim-sim/src/doi.rs`: the timeline constants (research R9,
  data-model.md Timeline), the DOI plan (data-model.md `DOI plan`), the finite DOI burn (15 s at
  10%, then 40%), and the start state built backwards from phase 05's start (research R2); test:
  flying the PAD's burn from the start state reaches phase 05's start within 200 m and 0.2 m/s,
  and the undocking state is within 3 n.mi. and 15 ft/s of table 7-II.
- [X] T005 Test then add the ground's DOI solve `doi::solve` (research R4, data-model.md `DoiPad`)
  in `crates/apollosim-sim/src/doi.rs`: from a perturbed state the solved burn reaches phase 05's
  start within 100 m; N42's apsides within 1 n.mi. of 57.2 × 8.5.
- [X] T006 Test then add `Flight::jump_target`/`jump` for phase 04 (research R8) in
  `crates/apollosim-sim/src/scenario.rs`: analytic coast of the LM and Columbia, the computer
  re-uplinked, `Act::Jump` recorded and replayed.

## Phase 3: User Story 1 - Fly DOI behind the Moon (P1) 🎯 MVP

**Goal**: DOI loaded in P30 and flown in P40 on both computers.

**Independent Test**: `cargo test -p apollosim-sim --test undocking` reaches the PAD's orbit.

- [X] T007 [US1] Write the full-flight test `crates/apollosim-sim/tests/undocking.rs` per computer:
  jump to the PAD, load P30, jump to TIG − 15 min, P40, PRO at V50N18 and V99, raise the throttle
  to 40% 15 s after ignition, PRO at V16N85; check the orbit (5 × 2 n.mi.), the firing time
  (±5 s of 30.0 s), the end state (2 km, 2 m/s), the outcome.
- [X] T008 [P] [US1] Test then write the simplified LGC P30/P40 (research R5, data-model.md LGC
  P30/P40) in `crates/apollosim-agc/src/simplified/p40.rs`, wired in `pinball.rs`, `nouns.rs`
  (N33 store, N81 store, N40, N42, N85) and `mod.rs` (program list, step).
- [X] T009 [P] [US1] Test then add `Luminary::apollo11_doi` and `Luminary::uplink` (research R6) in
  `crates/apollosim-agc/src/emulator/luminary.rs`.
- [X] T010 [US1] Phase 04 setup in `Flight` (`seeded_undocking`) in
  `crates/apollosim-sim/src/scenario.rs`: the LM state and masses, Columbia as target, the
  computers loaded, the crew switches.
- [X] T011 [US1] The phase's ground in `crates/apollosim-sim/src/scenario.rs` and
  `crates/apollosim-sim/src/capcom.rs`: CAPCOM's calls (research R9), the LM state vector
  uplink, the DOI and PDI PADs, Columbia's separation burn (research R3), LOS/AOS events.
- [X] T012 [US1] Record the DOI burn (engine on → off) and the orbit after it in
  `crates/apollosim-sim/src/scenario.rs`.

## Phase 4: User Story 2 - Coast to the powered descent (P2)

- [X] T013 [US2] The finish (research R10): `DescentOrbit`, `NoDoi`, `Crash` in
  `crates/apollosim-sim/src/scenario.rs`, the score and the debrief data (orbit, end-state miss)
  in `crates/apollosim-sim/src/debrief.rs`, with tests.
- [X] T014 [US2] The jumps after DOI (AOS, end) and the phase's end at 102:23:05, tested in
  `crates/apollosim-sim/src/scenario.rs`.

## Phase 5: User Story 3 - Guidance and the other spacecraft (P3)

- [X] T015 [P] [US3] Hints: `Context::Undocking` in `crates/apollosim-sim/src/hints.rs` (P30, P40,
  throttle, trim, jumps), with tests in `crates/apollosim-sim/src/hints/tests.rs`.
- [X] T016 [P] [US3] Mission select: phase 04 flyable ("LM · P30 P40", difficulty 3, 131 minutes,
  briefing) in `crates/apollosim-sim/src/mission.rs`.
- [X] T017 [US3] App: launch, header name, `j` for flights, throttle keys `[`/`]`, the PAD panel,
  Columbia's range and the debrief rows in `crates/apollosim/src/app.rs`,
  `crates/apollosim/src/keys.rs` and `crates/apollosim-tui/src/widgets/`, with tests.

## Phase 6: Polish

- [X] T018 [P] Docs: README, crate READMEs, CHANGELOG, `docs/sources.md` (SRC-48 and the epic
  matrix), the roadmap (APS-123 delivered), `site/index.html`.
- [X] T019 Quality gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`.
- [X] T020 Manual run in tmux (quickstart step 3), then commit, open the PR and watch CI.

## Dependencies

- Setup → Foundational → US1 → US2 → US3 → Polish; T003, T004, T005 before T010–T012; T008 and T009
  in parallel; T006 before T014.

## Parallel examples

- US1: T008 (LGC) and T009 (Luminary) together.
- US3: T015 and T016 together.

## Implementation Strategy

MVP: US1 (DOI flown on the simplified LGC first, then Luminary099). Then the coast and the end,
then the guidance and the cockpit.
