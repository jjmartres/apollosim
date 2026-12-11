# Tasks: Keyboard and mouse input for the keypad

**Tests**: test-first.

## Phase 1: Setup

- [X] T001 Stubs: `Key`, `Input` in `crates/apollosim-agc/src/dsky.rs`; `key_at` and `Dsky::pressed` in `crates/apollosim-tui/src/widgets/dsky.rs`

## Phase 2: Foundational

- [X] T002 Tests for the keycodes of all 19 keys (`data-model.md` `Key`, `Input`; contracts/keypad.md). Implement in `crates/apollosim-agc/src/dsky.rs`.
- [X] T003 Tests in `crates/apollosim-tui/src/widgets/dsky.rs`:
  - `key_at` hits every key centre in both arrangements;
  - misses gaps and lamps;
  - pressed changes only that key;
  - pressed snapshot.

  Implement, with the keypad geometry shared by drawing and hit test.

## Phase 3: User Story 1 - Keyboard (P1)

- [X] T004 [US1] Tests in `crates/apollosim/src/keys.rs`:
  - focus-aware lookup (`data-model.md` `Focus`);
  - no code bound twice per focus;
  - DSKY section;
  - `+` by focus.

  Implement the table changes.
- [X] T005 [US1] App tests in `crates/apollosim/src/app.rs`:
  - V16N36 Enter delivers 21 01 06 37 03 06 34;
  - PRO;
  - `+` by focus;
  - pressed state timing (`data-model.md` `App.pressed`).

  Implement the keypad receiver and the pressed state; wire `main.rs` with a no-op receiver.

## Phase 4: User Story 2 - Mouse (P2)

- [X] T006 [US2] App tests:
  - clicks on keys in the full and compact cockpits;
  - gaps;
  - help open;
  - too small (`data-model.md` `App.area`).

  Implement the mouse handling; enable mouse capture in `main.rs` (released on exit and on panic).

## Phase 5: User Story 3 - Help and footer (P3)

- [X] T007 [US3] Tests: the footer in both focuses, the help's DSKY section, and `--help`. Implement the footer by focus.

## Phase 6: Polish

- [X] T008 Docs: README controls, crate READMEs, CHANGELOG
- [X] T009 Gates; manual tmux run (keys, mouse via tmux, focus); commit; PR; CI
