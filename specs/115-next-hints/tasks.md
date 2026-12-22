# Tasks: Next-action hints

**Input**: Design documents from `specs/115-next-hints/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/hints.md, quickstart.md

**Tests**: test-first (constitution IV). Every test task is written and seen failing before its
implementation task.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [ ] T001 Add the APS-115 story to epic APS-10 in docs/roadmap.md (fields, user story,
  acceptance criteria from spec.md), and declare `pub mod hints;` in
  crates/apollosim-sim/src/lib.rs with an empty crates/apollosim-sim/src/hints.rs

---

## Phase 2: Foundational (blocking prerequisites)

- [ ] T002 Write the tests of the types in crates/apollosim-sim/src/hints/tests.rs:
  - a `Situation` (data-model.md `Situation.context`, `Situation.display`, `Situation.alarm`,
    `Situation.pad`, `Situation.jump`, `Situation.events`) maps to a `Hint` (data-model.md
    `Hint.kind`, `Hint.text`);
  - `Hint::badge()` returns `NEXT`, `FIX` or `DONE`;
  - `Guide::update` reallocates only when the hint changes (data-model.md `Guide.last`).
- [ ] T003 Implement `Context`, `Events`, `PadLoads` (data-model.md `PadLoads.n33`,
  `PadLoads.n81`), `Situation`, `Kind`, `Hint` and `Guide` in crates/apollosim-sim/src/hints.rs.
  `hint(&Situation, &Guide)` starts with the shared cases: OPR ERR, alarms, flight over
  (contracts/hints.md rows 1–4).
- [ ] T004 [P] Write the tests in crates/apollosim-sim/src/scenario.rs and
  crates/apollosim-sim/src/cruise/flight.rs: `Flight::situation()` and `Cruise::situation()`
  carry the display, program, latest alarm, GET, PAD loads (from `current_pad()`), jump
  (`jump_target().is_some()`) and events of a fresh flight of each phase.
- [ ] T005 Implement `Flight::situation()` in crates/apollosim-sim/src/scenario.rs and
  `Cruise::situation()` in crates/apollosim-sim/src/cruise/flight.rs. Neither touches the flight
  state (`&self`).

**Checkpoint**: the situation and the shared hints exist and are tested.

---

## Phase 3: User Story 1 — Know what to do next in any phase (P1) 🎯 MVP

**Goal**: every flyable phase shows a hint above the key bar, keys first.

**Independent Test**: launch each phase; the line is never empty, and at each flashing display
it names the crew's answer.

### Tests

- [ ] T006 [P] [US1] Write the unit tests of the hint tables, one per row 5–14 and 17–45 of
  contracts/hints.md, in crates/apollosim-sim/src/hints/tests.rs: descent (simplified and
  Luminary099 displays), ascent, rendezvous (including the V16N85 residual-to-key choice and the
  V37 `41E`/`20E` choice through `Guide.targeted`), translunar (including the N33/N81 loads from
  `PadLoads` and the P52 displays) and entry.
- [ ] T007 [P] [US1] Write the layout tests in crates/apollosim-tui/src/layout.rs:
  - `cockpit(area, false)` returns today's rects at 120×36, 160×48 and larger;
  - `cockpit(area, true)` adds a 1-row `next` above the footer at 120×37 and 160×49;
  - at the exact minimum height, `next` shares the footer row (at most 60% of the width).
- [ ] T008 [P] [US1] Write the `NextLine` widget tests and an insta snapshot for each badge in
  crates/apollosim-tui/src/widgets/next.rs. A long text is cut with `…`.
- [ ] T009 [P] [US1] Add hint assertions to the scripted crews at each decision point, on both
  computers where the test flies both. Before the crew presses PRO, ENTR, a load, `S`, `j`, a
  THC pulse or MARK, `situation()` → `hint()` must name that key or load. Files:
  - crates/apollosim-sim/tests/luminary099.rs
  - crates/apollosim-sim/tests/ascent.rs
  - crates/apollosim-sim/tests/rendezvous.rs
  - crates/apollosim-sim/tests/translunar.rs
  - crates/apollosim-sim/tests/entry.rs

### Implementation

- [ ] T010 [US1] Implement the descent table (rows 5–13) in crates/apollosim-sim/src/hints.rs.
- [ ] T011 [US1] Implement the ascent table (rows 17–20) in crates/apollosim-sim/src/hints.rs.
- [ ] T012 [US1] Implement the rendezvous table (rows 21–27) with the GET schedule and
  `Guide.targeted` (data-model.md `Guide.targeted`) in crates/apollosim-sim/src/hints.rs.
- [ ] T013 [US1] Implement the translunar table (rows 28–36) with `PadLoads` and `Guide.loaded`
  (data-model.md `Guide.loaded`) in crates/apollosim-sim/src/hints.rs.
- [ ] T014 [US1] Implement the entry table (rows 37–44) and the sandbox tips (row 45) in
  crates/apollosim-sim/src/hints.rs.
- [ ] T015 [P] [US1] Implement the `NextLine` widget in crates/apollosim-tui/src/widgets/next.rs
  (badge styled by kind, Catppuccin roles) and export it from
  crates/apollosim-tui/src/widgets/mod.rs.
- [ ] T016 [P] [US1] Implement the optional `next` rect in `cockpit` and in the sandbox layout in
  crates/apollosim-tui/src/layout.rs, and update their callers.
- [ ] T017 [US1] Draw the line in crates/apollosim/src/app.rs. The app holds one `Guide` per
  flight or cruise, reset on launch and resume. `cockpit()` and `sandbox()` pass the hint to the
  layout and the widget. Add an app test: a fresh Apollo 11 TLI shows "V16N62E" on the screen.

**Checkpoint**: US1 is complete; the crews pass with their hint assertions.

---

## Phase 4: User Story 2 — Recover from a mistake (P1)

**Goal**: OPR ERR and program alarms give a FIX hint, then the procedure comes back.

**Independent Test**: key an invalid verb, read the line, press RSET, and the procedure hint
returns.

- [ ] T018 [P] [US2] Write the tests in crates/apollosim-sim/src/hints/tests.rs:
  - OPR ERR in every context gives FIX with `r`;
  - 1202 and 1201 in the descent give "go on that alarm";
  - another code gives V05N09E;
  - the light cleared gives the procedure hint again.
- [ ] T019 [P] [US2] Write an app test in crates/apollosim/src/app.rs: key `V99E` in the Apollo 11
  descent, the screen shows `FIX`, `r` brings back `NEXT`.
- [ ] T020 [US2] Complete the recovery cases (rows 1–3) and their precedence over the tables in
  crates/apollosim-sim/src/hints.rs. Add a test that the descent with alarms shows the 1202 hint
  when the alarm comes (crates/apollosim-sim/tests/luminary099.rs, alarms on).

---

## Phase 5: User Story 3 — Fly without help (P2)

**Goal**: `h` toggles the line; the choice is saved; `--no-hints` wins for the session.

**Independent Test**: toggle, restart, and the state is kept; `--no-hints` leaves the file
untouched.

- [ ] T021 [P] [US3] Write the settings tests in crates/apollosim/src/settings.rs: `hints` parsed
  from `hints = true|false`, absent means `true`, saved with the theme; `--no-hints` overrides
  the file in `session()`.
- [ ] T022 [P] [US3] Write the key tests in crates/apollosim/src/keys.rs and app.rs:
  - `h` is bound once (`no_code_is_bound_twice_for_one_focus`);
  - `h` toggles in the cockpit, the sandbox and the mission select screen;
  - with hints off the screen equals today's cell for cell (SC-003);
  - the toggle is saved, except under `--no-hints`.
- [ ] T023 [P] [US3] Write the CLI tests in crates/apollosim/src/cli.rs: `--no-hints` is parsed
  and listed in `--help`, and `h` and `hints` appear in the usage and settings texts.
- [ ] T024 [US3] Implement the `hints` setting and the generalised save (`Store::save` of the
  settings, `Flow::Settings`) in crates/apollosim/src/settings.rs and app.rs.
- [ ] T025 [US3] Implement `--no-hints` and the texts in crates/apollosim/src/cli.rs.
- [ ] T026 [US3] Implement `Action::Hints` on `h` (focus Any), the mission select footer entry
  and the help text in crates/apollosim/src/keys.rs and app.rs.

---

## Phase 6: User Story 4 — Every mission, every computer (P2)

**Goal**: Apollo 12 and 14 descents, and the same hints on the emulators.

**Independent Test**: the Apollo 12 and 14 crews and the emulator flights pass with their hint
assertions.

- [ ] T027 [P] [US4] Add hint assertions to the Apollo 12 and Apollo 14 crews in
  crates/apollosim-sim/tests/apollo12.rs and crates/apollosim-sim/tests/apollo14.rs: the
  workaround's three loads at their moments, and PRO after the first.
- [ ] T028 [P] [US4] Write a unit test in crates/apollosim-sim/src/hints/tests.rs: the same
  display gives the same hint whatever the computer, for each context.
- [ ] T029 [US4] Implement the Apollo 12 (row 14) and Apollo 14 (rows 15–16) cases in
  crates/apollosim-sim/src/hints.rs.

---

## Phase 7: Polish & Cross-Cutting

- [ ] T030 [P] Document `h`, `hints` and `--no-hints`, and describe the NEXT line in README.md
  (controls and settings) and in site/index.html (controls table).
- [ ] T031 [P] Add an `Added` entry for APS-115 to CHANGELOG.md, and mention the hints module in
  crates/apollosim-sim/README.md and the widget in crates/apollosim-tui/README.md.
- [ ] T032 Mark APS-115 Delivered in docs/roadmap.md.
- [ ] T033 Run the gates from the worktree: `cargo fmt --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `CI=true cargo test --release --workspace`,
  `scripts/check-layering.sh`, `cargo deny check`, `scripts/coverage.sh` (> 90%),
  `scripts/site.sh check`, and the quickstart by hand.

---

## Dependencies & Execution Order

- Setup (T001), then Foundational (T002–T005), block all stories.
- US1 (T006–T017) is the MVP. US2 (T018–T020) builds on the shared cases of T003 and the
  drawing of T017. US3 (T021–T026) needs only T017's drawing. US4 (T027–T029) extends the
  descent table of T010.
- Polish comes last.

## Parallel Opportunities

- T004 runs alongside T002/T003 (different files).
- In US1, T006, T007, T008 and T009 are independent test files. T015 and T016 (tui) can be
  built alongside the sim tables T010–T014.
- In US3, T021, T022 and T023 are independent.
- In Polish, T030 and T031 are independent.

## Implementation Strategy

1. MVP: Setup, Foundational, then US1. Verify the line in every phase, with the crews passing.
2. US2 (recovery), then US3 (toggle, setting, flag), then US4 (Apollo 12/14, both computers).
3. Polish and gates, then the PR.
