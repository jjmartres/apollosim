# Tasks: DSKY verb/noun reference panel

**Tests**: test-first. Each test task is written and seen failing first.

## Phase 1: Foundational (the computer's tables)

- [X] T001 Write tests in `crates/apollosim-agc/src/simplified/mod.rs`:
  - for every number from 0 to 99, a verb, noun or program is accepted exactly when
    `Lgc::reference()` lists it;
  - every noun has three components with formats;
  - `MockAgc` returns `Reference::EMPTY`.

  The fields are data-model.md `Reference.verbs`, `Reference.nouns`, `Reference.programs`,
  `Noun.components` and `Component.format`.
- [X] T002 Implement:
  - `crates/apollosim-agc/src/reference.rs`: `Reference`, `Verb`, `Noun`, `Component`, `Format`
    (with `layout()` and `unit()`), `Base` and `Program`;
  - `Agc::reference` in `crates/apollosim-agc/src/lib.rs`;
  - the `VERBS`, `NOUNS` and `PROGRAMS` tables in `crates/apollosim-agc/src/simplified/`.

  PINBALL's `execute`, the noun lookup and V37 all go through the tables.

## Phase 2: User Stories 1 and 2, the panel and its search (P1)

- [X] T003 [US1] [US2] Write tests in `crates/apollosim-tui/src/widgets/reference.rs`:
  - it lists V16, N36 (with HOURS, MINUTES, SECONDS and their units) and P00;
  - filtering (`clock` leaves N36; `v3` leaves V32–V37);
  - "No match";
  - "No reference for this computer";
  - scrolling is clamped at the end;
  - `layout::side`.
- [X] T004 [US1] [US2] Implement in `crates/apollosim-tui/src/widgets/reference.rs` and
  `crates/apollosim-tui/src/layout.rs`:
  - `ReferencePanel` (the query, the offset, `lines()` for the scroll limit);
  - `layout::side`.
- [X] T005 [US1] [US2] Write app tests in `crates/apollosim/src/app.rs` and
  `crates/apollosim/src/keys.rs`:
  - `/` opens the panel;
  - typing filters, and no key reaches the DSKY;
  - Backspace, scrolling, Esc;
  - clicks under the panel are ignored;
  - the footer and help list `/`.
- [X] T006 [US1] [US2] Implement the panel state, key routing, drawing and footer in
  `crates/apollosim/src/app.rs` and `crates/apollosim/src/keys.rs`.

## Phase 3: User Story 3

Covered by T001 and T002.

## Phase 4: Polish

- [X] T007 Update the docs: `README.md`, `crates/apollosim-agc/README.md`,
  `crates/apollosim-tui/README.md`, `CHANGELOG.md`.
- [X] T008 Run the gates, check the screenshots, run `quickstart.md` in tmux.

## Dependencies

T001 → T002 → T003 → T004 → T005 → T006 → T007 → T008.
