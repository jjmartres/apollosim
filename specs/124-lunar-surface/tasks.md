---
description: "Task list for APS-124, lunar surface"
---

# Tasks: Lunar surface

**Input**: Design documents from `specs/124-lunar-surface/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/keys.md, quickstart.md

**Tests**: test-first (constitution IV): each test task comes before its implementation and must
fail first.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Add `FlightPhase::Surface` (save word `surface`, LM, start 102:46:00, end 124:18:00)
  with a save/read test in `crates/apollosim-sim/src/scenario.rs`.
- [X] T002 [P] Add `Outcome::ReadyForLiftOff` and `Outcome::NotAligned` (data-model.md `Outcome`)
  in `crates/apollosim-sim/src/touchdown.rs`, with names in the debrief widget and the app.

## Phase 2: Foundational

- [X] T003 [P] Test then write the reticle geometry in `crates/apollosim-agc/src/simplified/aot.rs`
  (research R4; data-model.md `Aot.detent`, `Aot.cursor`, `Aot.spiral`): detents from the pad
  load, OANB's optic axis, R59's cursor and spiral of a star, SURFSTAR's star of a cursor and
  spiral; tests: round trip within 0.001°, detents at about −60, 0, 60, 120, 180, −120° and 45°,
  a star beyond 30° out of the field.
- [X] T004 Test then add the inertial stable member to the LM's IMU in
  `crates/apollosim-sim/src/imu.rs` and `crates/apollosim-sim/src/simulation.rs` (research R2,
  R3; data-model.md `Platform.basic`, `Platform.drift`): CDUs and PIPAs against it, the drift,
  gyro torquing from `Commands.gyro`; tests: identity outside phase 06 (existing tests pass), the
  gravity's direction in the stable member turns about 0.55° an hour, the drift reaches the set
  angle, a torque turns it.
- [X] T005 [P] Test then wire the LM's AOT marks: `Crew`/inputs MARK X, MARK Y, MARK REJECT in
  `crates/apollosim-agc/src/io.rs`; in `crates/apollosim-agc/src/emulator/spacecraft.rs` channel
  16 bits 3, 4, 5 with MARKRUPT for the LM, and the gyro torquing pulses counted for the LM
  (research R6); tests in the emulator's module.
- [X] T006 Test then write the AOT instrument in `crates/apollosim-sim/src/aot.rs` (research R4;
  data-model.md `Aot`): detent, reticle angles and steps, the field's stars (catalogue and
  bright) through `sky::Local` and the platform; test: Rigel's acquisition-aid angles put the
  reticle on Rigel.

## Phase 3: User Story 1 - Align the platform on the stars (Priority: P1)

**Goal**: the phase starts at 102:46:00, T1 and T2 are called, the two-star P57 is flown on both
computers.

**Independent Test**: launch phase 06, P57 on Rigel and Navi, read N05 and N93.

- [X] T007 [US1] Test then write the simplified LGC's P57 in
  `crates/apollosim-agc/src/simplified/p57.rs` with the program list, PRO/ENTR/V32/V34 and nouns
  04, 05, 06, 34, 70, 71, 79, 89, 93 in `simplified/{mod,pinball,nouns}.rs` (research R5;
  data-model.md `LGC P57 state`): options 3 and 4, techniques 2 and 3, gravity from the PIPAs,
  torquing through `Commands.gyro`; tests: the display flow of R5, a two-star alignment on exact
  sightings gives N05 under 0.01° and N93 equal to the misalignment.
- [X] T008 [US1] Test then add `Luminary::apollo11_surface` in
  `crates/apollosim-agc/src/emulator/luminary.rs` (research R6): REFSMMAT of the basic-to-stable
  member turn, SURFFLAG, the LM's and CSM's state vectors, mass, clock.
- [X] T009 [US1] Test then write `crates/apollosim-sim/src/surface.rs`: the start (phase 07's
  masses, platform with the initial misalignment), the timeline (research R1, R8; data-model.md
  `Ground`), the calls in `crates/apollosim-sim/src/capcom.rs`, the alignments recorded
  (data-model.md `Surface alignment`); and `seeded_surface` with its step in
  `crates/apollosim-sim/src/scenario.rs` (AOT acts recorded and replayed).
- [X] T010 [US1] Full-flight test, part 1, in `crates/apollosim-sim/tests/surface.rs`: a scripted
  crew flies the two-star P57 with the AOT on each computer; N05 under 0.1°, the platform within
  0.05° after the torquing.

## Phase 4: User Story 2 - Through the EVA and the rest to the lift-off alignment (Priority: P2)

**Goal**: jumps through the timeline, the drift check and the lift-off alignment, the end and the
debrief.

**Independent Test**: from the first alignment, jump, fly both alignments, jump to the end.

- [X] T011 [US2] Test then add the jumps for phase 06 (`jump_target`, `do_jump`, replay) in
  `crates/apollosim-sim/src/scenario.rs` (research R8); tests: no jump during a P57 or past an
  alignment to fly; replay gives the same end.
- [X] T012 [US2] Test then add the end, outcome and score (research R7) in
  `crates/apollosim-sim/src/surface.rs` and `crates/apollosim-sim/src/debrief.rs`.
- [X] T013 [US2] Full-flight test, part 2, in `crates/apollosim-sim/tests/surface.rs`: the drift
  check within 0.1° of Apollo 11's torquing, the lift-off alignment, the end "Ready for lift-off"
  within 0.1°, on each computer.

## Phase 5: User Story 3 - Guidance and fidelity (Priority: P3)

**Goal**: hints, mission select, the AOT view and keys, the debrief rows.

**Independent Test**: follow the NEXT line from start to end; save and resume halfway.

- [X] T014 [P] [US3] Hints: `Context::Surface` in `crates/apollosim-sim/src/hints.rs` with tests in
  `hints/tests.rs` (P57's displays, the detent and angles to aim for, MARK, the loads, the
  jumps); `hints.expect` in the full-flight test.
- [X] T015 [P] [US3] Mission select: phase 06 flyable ("LM · P57", difficulty 4, 1,292 min,
  briefing) in `crates/apollosim-sim/src/mission.rs`; snapshots.
- [X] T016 [US3] The AOT view widget `crates/apollosim-tui/src/widgets/aot.rs` (contracts/keys.md)
  with snapshot tests; app: launch, `e` window/AOT, AOT keys, MARK keys, `j`, debrief rows
  (each P57's N05 and N93 against Apollo 11's, the final misalignment) in
  `crates/apollosim/src/{app,keys}.rs` and `crates/apollosim-tui/src/widgets/debrief.rs`.

## Phase 6: Polish

- [X] T017 [P] Docs: README, crate READMEs, CHANGELOG, `docs/sources.md` (SRC-49 ALSJ surface
  pages, epic matrix), roadmap (APS-124 delivered), `site/index.html`.
- [X] T018 Remove the scratch probe `crates/apollosim-sim/tests/scratch_p57.rs`; quality gates:
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- [X] T019 Manual run in tmux (quickstart), commit in the user's name, PR, CI, squash merge,
  worktree removed.

## Dependencies

- T001–T006 before the stories; T003 before T006 and T007; T004 and T005 before T008 and T010.
- US1 (T007–T010) before US2 (T011–T013); US3 after US2.

## Parallel examples

- T002, T003 and T005 together; T014 and T015 together.

## Implementation strategy

MVP: US1 (the two-star alignment on both computers); then US2 joins the phase to the lift-off;
US3 polishes.
