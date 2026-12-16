# Tasks: Apollo 14 abort-switch workaround

**Input**: design documents in `specs/113-apollo14/`
**Tests**: requested (test-first, constitution IV).

## Phase 1: Setup

- [X] T001 Register the Apollo 14 Mission Report (SRC-35), the ALSJ Apollo 14 landing page (SRC-36) and the Luminary178 reconstruction (SRC-37) in docs/sources.md, and extend SRC-01's usage with `P70-P71.agc` (10,11, P70/P71) and P63IGN/TIG-0

## Phase 2: Foundational

- [X] T002 Test then implement the failed ABORT switch in `Simulation` (data-model.md Simulation.abort_fault): the discrete reaches the sensors, the flight does not end, in crates/apollosim-sim/src/simulation.rs
- [X] T003 Test then implement the simplified erasable model (data-model.md Simplified Lgc.erasable, Simplified Lgc.let_abort): 1011 ↔ program, 105 bit 400 ↔ LETABORT, other words kept, in crates/apollosim-agc/src/simplified/mod.rs
- [X] T004 Test then implement nouns 01 (machine address: address in R3, then R1) and 07 (ECADR, bits, 1/0) in crates/apollosim-agc/src/simplified/nouns.rs and pinball.rs
- [X] T005 Test then implement P63IGN setting LETABORT, TIG-0 arming the ZOOM only in P63 (data-model.md Simplified Lgc.Burn::zoom_armed), the burn going on in MODREG 70/71, and the R10 abort monitor starting P70/P71, in crates/apollosim-agc/src/simplified/burnbaby.rs and r10.rs
- [X] T006 Test then implement `Mission::Apollo14` and its `Descent` (data-model.md Mission.Apollo14, Descent.abort_fault and Apollo 14 values), in crates/apollosim-sim/src/mission.rs
- [X] T007 Flight: set the fault from the mission and end the flight with `Outcome::Abort` when PROG shows 70 or 71, in crates/apollosim-sim/src/scenario.rs and touchdown.rs

## Phase 3: User Story 1 - The workaround saves the landing (P1)

**Independent test**: crates/apollosim-sim/tests/apollo14.rs flies both computers with the keys.

- [X] T008 [US1] Write full flights with the workaround for the simplified computer and Luminary099 (nominal, < 200 m) in crates/apollosim-sim/tests/apollo14.rs
- [X] T009 [US1] Test the Apollo 14 start (107:52:26) and PDI state in crates/apollosim-sim/src/scenario.rs
- [X] T010 [US1] Make both flights pass (tune nothing in Luminary099; fix the simplified model if needed)

## Phase 4: User Story 2 - Without the workaround the computer aborts (P2)

- [X] T011 [US2] Test, in crates/apollosim-sim/tests/apollo14.rs: PRO only → P70 within 5 s of ignition and the abort outcome, both computers; the re-enable entry → abort within 1 s; the flown order (first entry before TIG) → no guidance (simplified and Luminary099)

## Phase 5: User Story 3 - Mission choice, briefing, CAPCOM and debrief (P3)

- [X] T012 [P] [US3] Test then implement CAPCOM's Apollo 14 script and the adapted read-ups (data-model.md Callouts) in crates/apollosim-sim/src/capcom.rs
- [X] T013 [P] [US3] Test then implement Apollo 14's debrief profile in crates/apollosim-sim/src/debrief.rs
- [X] T014 [US3] TUI: tones of the new callouts, debrief sources for Apollo 14, mission select subtitle and phases, in crates/apollosim-tui/src/widgets/
- [X] T015 [US3] App: `m` cycles three missions, `u` for missions with an update; app tests, in crates/apollosim/src/app.rs
- [X] T016 [US3] Saved flights: `mission=apollo14` round trip, in crates/apollosim-sim/src/scenario.rs

## Phase 6: Polish

- [X] T017 [P] Docs: README (Apollo 14, both key sequences), crate READMEs, CHANGELOG, roadmap APS-113 notes, site
- [X] T018 Remove the scratch experiment crates/apollosim-sim/tests/abort_scratch.rs
- [X] T019 Gates: fmt, clippy, tests, layering, deny, coverage > 90%, package

## Dependencies

- T002–T007 before every story; T008–T010 (US1) is the MVP; US2 reuses T008's crew; US3 is independent of US2.

## Parallel examples

- T012 and T013 (different files); T017 alongside T015.

## Implementation strategy

MVP = Phase 1–3 (the workaround flown to a landing on both computers); then US2's abort
checks, then the player-facing polish of US3.
