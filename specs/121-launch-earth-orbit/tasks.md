# Tasks: Launch and Earth orbit

**Input**: Design documents from `specs/121-launch-earth-orbit/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/displays.md, quickstart.md

**Tests**: test-first (constitution IV): each implementation task is preceded or accompanied by its
tests; the full flights are the acceptance.

## Phase 1: Setup and risk probes

- [X] T001 Probe Comanche055 before lift-off in a scratch test `crates/apollosim-agc/tests/scratch_p11.rs`:
  load LAUNCHAZ, LATITUDE and AZIMUTH, key V37E01E, check P01 goes to P02, raise the lift-off
  discrete (channel 30 bit 5, inverted as CHKCOMED reads it) and check P11 starts with V06N62;
  try V75 as the fallback (research R6). Record the findings in research.md R6.
- [X] T002 [P] Probe the insertion target in a scratch test `crates/apollosim-sim/tests/scratch_launch.rs`:
  coast `cruise::world::start_state()` back to 0:11:49.3 and compare with FER table 4-5 (altitude,
  velocity, flight path angle, inclination, apsides); record the differences in research.md R2.

## Phase 2: Foundational

- [X] T003 Lift-off input: `Crew.on_pad` in `crates/apollosim-agc/src/io.rs` (data-model.md
  `Lift-off input.Crew.on_pad`), wired to channel 30 bit 5 for Comanche in
  `crates/apollosim-agc/src/emulator/spacecraft.rs` with the CSM's coarse alignment, with tests.
- [X] T004 `FlightPhase::Launch` / the cruise's launch phase: save word `launch` in
  `crates/apollosim-sim/src/scenario.rs` and the cruise options in
  `crates/apollosim-sim/src/cruise/flight.rs`, with a round-trip test.

## Phase 3: User Story 1 — Ride the Saturn V to orbit with P11 (P1) 🎯 MVP

**Goal**: lift-off to insertion on both computers. **Independent test**: the insertion against FER
table 4-5 and the events against table 2-2.

- [X] T005 [P] [US1] Tests first for the Saturn V in `crates/apollosim-sim/src/saturn.rs` (test
  module): the timed events at FER table 2-2's times, max Q near 83 s, the S-IC separation state
  near FER table 4-3, the S-IVB cutoff within 2 s of 11:39.3 and insertion within the spec's
  tolerances (data-model.md `Saturn.events`, `Insertion`).
- [X] T006 [US1] The Saturn V model `crates/apollosim-sim/src/saturn.rs`: stages, thrust, flow,
  masses, drag, events, roll/pitch programme, linear-tangent guidance to the target, cutoff
  (research R1–R3; data-model.md `Saturn.stage`, `Saturn.engines`, `Saturn.mixture_shifted`,
  `Saturn.tower`, `Saturn.interstage`, `Saturn.guidance`, `Saturn.target`); register in `lib.rs`.
- [X] T007 [US1] The launch world: `World::launch()` and the boost step in
  `crates/apollosim-sim/src/cruise/world.rs` (the pad state with the Earth's rotation, the platform
  on the launch-pad orientation with the misalignment, the lift-off input at 0.6 s), the stack
  handing over to the S-IVB stage after cutoff; the boost reading (data-model.md `Boost reading`).
- [X] T008 [P] [US1] Simplified CMC P02 and P11 in `crates/apollosim-agc/src/simplified/p11.rs`
  with tests in `p11_tests.rs`: P02 shown, the lift-off input or V75 starts P11, V06N62 every 2 s
  (contracts/displays.md), V37E00E ends it; noun 62 in `nouns.rs`.
- [X] T009 [US1] Comanche055 prelaunch setup in `crates/apollosim-agc/src/emulator/comanche.rs`
  (`Comanche::apollo11_launch`, from T001's findings), with a test that P11 starts at lift-off.
- [X] T010 [US1] The launch ground `crates/apollosim-sim/src/cruise/launch.rs`: the boost calls
  (research R7) as new `Callout`s in `crates/apollosim-sim/src/capcom.rs` with texts, their tones
  in `crates/apollosim-tui/src/widgets/propulsion.rs`.
- [X] T011 [US1] `Cruise::new` for the launch in `crates/apollosim-sim/src/cruise/flight.rs`: the
  world, the computer (simplified or Comanche), the steps, the insertion recorded (data-model.md
  `Insertion`).

## Phase 4: User Story 2 — Check the orbit and realign the platform (P2)

**Goal**: V82, the P52, the uplink and the jumps. **Independent test**: from insertion, V82 and the
P52's N05/N93 against Apollo 11's.

- [X] T012 [P] [US2] Simplified CMC V82 (V16N44: HAPO, HPER, TFF, recomputed every 2 s in P11) in
  `crates/apollosim-agc/src/simplified/{cmc,nouns}.rs` with tests (contracts/displays.md).
- [X] T013 [US2] The venting solve and coast in `crates/apollosim-sim/src/cruise/launch.rs` with
  tests (data-model.md `Venting`): the coast from the insertion reaches phase 02's start state.
- [X] T014 [US2] The orbit ground: ΔAZ, stations' AOS/LOS, the P52 readback, the uplink at 1:43:57,
  Go for TLI; jump targets (research R7) in `crates/apollosim-sim/src/cruise/{launch,flight}.rs`,
  with tests (no jump during the boost or a P52).
- [X] T015 [US2] The misalignment calibrated so that the P52 at 0:48 measures Apollo 11's N93
  (research R5) in `crates/apollosim-sim/src/cruise/launch.rs`, with a test.

## Phase 5: User Story 3 — Reach phase 02's start, debrief, save and replay (P3)

- [X] T016 [US3] Outcome and score at 2:34:00 (data-model.md `Outcome`) in
  `crates/apollosim-sim/src/cruise/{flight,launch}.rs`; the sim debrief in
  `crates/apollosim-sim/src/debrief.rs`.
- [X] T017 [US3] Full-flight test per computer `crates/apollosim-sim/tests/launch.rs` (quickstart):
  the events, insertion, V82, the P52, the end state, the score ≥ 90, resume and replay equal.
- [X] T018 [P] [US3] Hints `Context::Launch` in `crates/apollosim-sim/src/hints.rs` with tests;
  mission select phase 01 flyable in `crates/apollosim-sim/src/mission.rs` and the snapshots.
- [X] T019 [US3] Cockpit and app: the boost panel (`BoostPanel` in
  `crates/apollosim-tui/src/widgets/cruise.rs`, snapshot tests) in the window during the boost;
  launch from phase 01, `j`, the debrief rows (insertion, orbit, P52 against Apollo 11's) in
  `crates/apollosim-tui/src/widgets/debrief.rs` and `crates/apollosim/src/app.rs`, with app tests.

## Phase 6: Polish

- [X] T020 [P] Docs: README, crate READMEs, CHANGELOG, `docs/sources.md` (SRC-50, SRC-51), roadmap
  (APS-121 and epic APS-120 delivered), `site/index.html`; research.md updated with what the
  implementation found.
- [X] T021 Remove the scratch probes; quality gates: `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- [X] T022 Manual run in tmux (quickstart), commit in the user's name, PR, CI, squash merge, remove
  the worktree.

## Dependencies

- T001 → T009; T002 → T006, T013. T003 → T008, T009. T004 → T011.
- US1 (T005–T011) before US2 (T012–T015) before US3 (T016–T019); T020–T022 last.

## Parallel examples

- T001 and T002 together; T005 and T008 together; T012 alongside T013; T018 alongside T019.

## Implementation strategy

MVP: US1 (lift-off to insertion, both computers). Then the orbit's work (US2), then the joined
end, debrief and cockpit (US3), then docs.
