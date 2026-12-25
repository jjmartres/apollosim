# Tasks: Fast-forward to the next step

**Input**: Design documents from `specs/125-fast-forward/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/keys.md, quickstart.md
**Tests**: test-first (constitution IV): each story's tests come before its code.

## Phase 1: Setup

- [X] T001 Add the roadmap story APS-125 (epic APS-10, acceptance criteria from spec.md) in docs/roadmap.md

## Phase 2: Foundational

- [X] T002 Write tests for the stop rule (first step strictly more than 2:00 ahead, stop = step − 2:00) and for `needs_player` (rising edges and growths, per data-model.md `Attention`) in crates/apollosim-sim/src/fast.rs
- [X] T003 Implement `Step` (data-model.md `Step.at`, `Step.name`), `Refusal` (data-model.md `Refusal`), `Attention` (data-model.md `Attention.flashing`, `.prog`, `.alarms`, `.engine`, `.pads`, `.over`), `LEAD = 2:00` and `next_of(steps, now)` in crates/apollosim-sim/src/fast.rs; export from crates/apollosim-sim/src/lib.rs

## Phase 3: User Story 1 - Fast-forward a coast to just before the next step (P1) 🎯 MVP

**Goal**: `>` in the command module phases runs the flight fast and stops at ×1 two minutes before the next step, or earlier on what needs the player.
**Independent Test**: translunar phase after TLI: `>` stops at the evasive burn's read-up − 2:00 at ×1, with the notice.

- [X] T004 [P] [US1] Tests for `Cruise::next_step` in each CM phase (translunar, lunar orbit, launch, entry: the steps of research R2) and `Cruise::attention` in crates/apollosim-sim/src/cruise/flight.rs tests
- [X] T005 [US1] Implement `Cruise::next_step() -> Result<Step, Refusal>` and `Cruise::attention()` in crates/apollosim-sim/src/cruise/flight.rs (steps from `PLANS`, `lunar`, `launch`, `reentry` constants)
- [X] T006 [P] [US1] App tests: `>` starts a fast-forward (FastForward per data-model.md), the loop stops at the stop time at ×1 with the notice "<step> in 2:00", and on a PAD read-up, in crates/apollosim/src/app.rs tests
- [X] T007 [US1] Implement `App.fast: Option<FastForward>`, the `>` key, the budgeted loop (24 ms per frame, clock checked every 64 steps, the stop time checked before each step) and the arrival notice in crates/apollosim/src/app.rs
- [X] T008 [US1] Header pill `▶▶ <step> −2:00 · <time left>` (`FF` in plain mode) in place of the warp, in both header layouts, with a test, in crates/apollosim/src/app.rs

## Phase 4: User Story 2 - Interrupt or refuse a fast-forward (P2)

**Goal**: the player keeps control: interruptions and refusals per contracts/keys.md.
**Independent Test**: Space, `+`, `-`, `>`, `j`, Esc stop it at ×1 then do their own action; during a burn `>` notices the refusal.

- [X] T009 [P] [US2] App tests for each interrupting key and for the refusals ("burning", "during the boost", "during P52", "flight over", "no step ahead") in crates/apollosim/src/app.rs tests
- [X] T010 [US2] Implement the interruptions (before the key's own action) and the refusal notices, and stop on the debrief or the end of the flight, in crates/apollosim/src/app.rs

## Phase 5: User Story 3 - Every phase and the guidance know `>` (P3)

**Goal**: the lunar module phases, the hints and the help.
**Independent Test**: the descent stops at PDI − 2:00; a hint that offers `j` also offers `>`.

- [X] T011 [P] [US3] Tests for `Flight::next_step` and `Flight::attention` (descent PDI for Apollo 11, 12, 14; ascent TIG; rendezvous burn TIGs; undocking DOI PAD, TIG, AOS, end; surface stay times) in crates/apollosim-sim/src/scenario.rs tests
- [X] T012 [US3] Implement `Flight::next_step` and `Flight::attention` in crates/apollosim-sim/src/scenario.rs, with `Stay::steps` in crates/apollosim-sim/src/surface.rs
- [X] T013 [US3] App test: the Apollo 11 descent's `>` stops at 102:31:05 at ×1, in crates/apollosim/src/app.rs tests; wire the LM flights into the loop
- [X] T014 [P] [US3] Hints: add "· > fast-forwards" wherever a hint offers `j`, with tests, in crates/apollosim-sim/src/hints.rs and crates/apollosim-sim/src/hints/tests.rs
- [X] T015 [US3] Help overlay and key bar entries for `>` in crates/apollosim/src/app.rs

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T016 [P] Docs: README (controls), CHANGELOG, roadmap delivered note, site/index.html key table
- [X] T017 Measure the fast-forward's real time over 1 h of coast per computer (release) and record it in research.md; delete crates/apollosim-sim/tests/scratch_speed.rs
- [X] T018 Quality gates: cargo fmt --check, cargo clippy --all-targets --all-features -- -D warnings, cargo test
- [X] T019 Manual run in tmux (translunar and descent), PR, CI, merge

## Dependencies & Execution Order

- Phase 1 → Phase 2 → US1 → US2 (uses the US1 state) → US3 (LM flights reuse the loop) → Polish.
- Within a story, the tests come first; [P] tasks touch different files.

## Parallel Example: User Story 1

```text
T004 (cruise/flight.rs tests) and T006 (app.rs tests) can be written together.
```

## Implementation Strategy

MVP = Phases 1–3 (the CM phases fast-forward). Then the interruptions (US2), then the LM phases,
hints and help (US3), then docs and gates.
