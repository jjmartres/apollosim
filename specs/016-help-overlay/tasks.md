# Tasks: Help overlay and key bindings

**Input**: Design documents from `specs/016-help-overlay/`

**Tests**: test-first.

## Phase 1: Setup

- [X] T001 Stub modules: `crates/apollosim-tui/src/widgets/{help,hints}.rs` (re-exported from `widgets/mod.rs`) and `crates/apollosim/src/keys.rs`

## Phase 2: Foundational (the binding table)

- [X] T002 Tests in `crates/apollosim/src/keys.rs` (data-model.md Binding):
  - every `codes` is non-empty and no code is bound twice;
  - every action appears;
  - `action()` maps each code;
  - `sections()` groups by context in order;
  - `help_text()` has one line per binding;
  - the footer entries for both states.
- [X] T003 Implement `Binding`, `Action`, `BINDINGS` (contracts/help.md) and the derived functions in `keys.rs`

## Phase 3: User Story 1 - Help overlay (P1)

- [X] T004 [P] [US1] Tests in `crates/apollosim-tui/src/widgets/help.rs`:
  - snapshots in four flavors;
  - `stays_inside`;
  - the whole content visible at 120×36.
- [X] T005 [US1] Implement `HelpOverlay` and `Section` in `help.rs`
- [X] T006 [US1] App tests in `crates/apollosim/src/app.rs`:
  - `?` opens and closes;
  - `Esc` closes without quitting, then quits;
  - `space`, `tab` and `t` work with the help open;
  - `q` quits;
  - `?` with the Shift modifier;
  - the overlay on the too-small screen.
- [X] T007 [US1] Implement the help state, key handling through `keys::action` and the overlay drawing in `app.rs`

## Phase 4: User Story 2 - Footer (P2)

- [X] T008 [P] [US2] Tests in `crates/apollosim-tui/src/widgets/hints.rs`:
  - an exact fit;
  - dropping by priority (ties from the right);
  - never a partial entry;
  - every width from 0 to 200;
  - snapshot.
- [X] T009 [US2] Implement `KeyHints` and `Hint` in `hints.rs`
- [X] T010 [US2] App tests: footer entries in both states; implement the footer with `KeyHints` and `keys::footer` in `app.rs`

## Phase 5: User Story 3 - One list (P3)

- [X] T011 [US3] CLI test: the Keys section equals `keys::help_text()`. Implement the generated help in `crates/apollosim/src/cli.rs`
- [X] T012 [US3] Test: every binding's codes reach a handled action in the app (no dead binding)

## Phase 6: Polish

- [X] T013 [P] Docs: README controls (`?`), tui README (two widgets), CHANGELOG
- [X] T014 Gates: fmt, clippy, tests, `CI=true` tests, layering, deny, coverage
- [X] T015 Manual quickstart in tmux; record results
- [X] T016 Commit, push, PR, CI

## Dependencies

- T001 comes first, then T002 and T003.
- The library widgets (T004/T005, T008/T009) can run in parallel with the table.
- The app tasks need both.
- Polish comes last.
