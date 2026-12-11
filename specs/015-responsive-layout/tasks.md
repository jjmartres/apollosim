# Tasks: Responsive layout and minimum terminal size

**Input**: Design documents from `specs/015-responsive-layout/`

**Tests**: test-first.

## Phase 1: Setup

- [X] T001 Add `pub mod layout` with type stubs in `crates/apollosim-tui/src/layout.rs` and `lib.rs`

## Phase 2: Foundational

- [X] T002 Tests in `crates/apollosim-tui/src/layout.rs` (data-model.md Mode, View and Cockpit fields and invariants):
  - `Mode::of` at the thresholds;
  - `View::toggle`.
- [X] T003 Implement `Mode`, `View`, `MIN` and `FULL` in `crates/apollosim-tui/src/layout.rs`

## Phase 3: User Story 1 - Full cockpit (P1)

- [X] T004 [US1] Layout tests in `layout.rs`:
  - exact regions at 160×48 (equal to the mock-up constraints);
  - larger sizes grow the window and keep the DSKY at 61 and the instruments at 11;
  - the sweep 120..=200 × 36..=60 stays inside with no overlap.
- [X] T005 [US1] Implement `Cockpit` and `cockpit()` for full mode in `layout.rs`
- [X] T006 [US1] App tests in `crates/apollosim/src/app.rs` at 160×48:
  - every panel title and the header items are drawn;
  - the pre-flight information is in the window region;
  - `tab` moves `◆` to the DSKY and back;
  - the footer lists the keys.
- [X] T007 [US1] Implement the cockpit shell in `crates/apollosim/src/app.rs` (header, footer, pre-flight panel, placeholders, `tab`)

## Phase 4: User Story 2 - Compact cockpit (P2)

- [X] T008 [US2] Layout tests in `layout.rs`: exact compact regions at 120×36, one main view per `View`, 159×48 and 160×47 compact
- [X] T009 [US2] Implement compact mode in `layout.rs`
- [X] T010 [US2] App tests in `app.rs`:
  - at 120×36, the window first, then the DSKY after `tab`, with the header naming the view;
  - growing the terminal to 160×48 keeps the DSKY focused.
- [X] T011 [US2] Header view name in compact mode in `app.rs`

## Phase 5: User Story 3 - Too small (P3)

- [X] T012 [US3] Tests:
  - `TooSmall` at 100×30 shows the three sizes;
  - every size from 0×0 to 119×35 draws without panic (`layout.rs`);
  - the app at 100×30 still quits with `q` and toggles pause;
  - resizing to 120×36 shows the cockpit (`app.rs`).
- [X] T013 [US3] Implement the `TooSmall` widget in `layout.rs` and use it in `app.rs`

## Phase 6: Polish

- [X] T014 [P] `--help` key `tab` in `crates/apollosim/src/cli.rs` (test first)
- [X] T015 [P] Docs: README (sizes, tab), `crates/apollosim-tui/README.md` (layout module), CHANGELOG
- [X] T016 Gates: fmt, clippy, tests, `CI=true` tests, layering, deny, coverage
- [X] T017 Manual quickstart in tmux at the three sizes; record results
- [ ] T018 Commit, push, PR, CI

## Dependencies

- Setup and Foundational come first.
- Then US1, US2 and US3 in order (they share `layout.rs` and `app.rs`).
- Polish comes last.
