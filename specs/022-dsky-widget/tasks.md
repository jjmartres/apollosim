# Tasks: DSKY widget

**Tests**: test-first.

## Phase 1: Setup

- [X] T001 Workspace dependency `apollosim-agc` in `Cargo.toml`; `crates/apollosim-tui/Cargo.toml` depends on it; stub `crates/apollosim-tui/src/widgets/dsky.rs`, re-exported from `widgets/mod.rs`

## Phase 2: User Story 1 - Looks like the real panel (P1)

- [X] T002 [US1] Tests in `dsky.rs`:
  - snapshots of the P64 scene at `FULL` in four flavors;
  - lit lamps follow the model (`data-model.md` input);
  - `stays_inside`;
  - arrangement selection.
- [X] T003 [US1] Implement the full arrangement in `dsky.rs` (from `examples/mockup.rs`)
- [X] T004 [US1] Mock-up `dsky_panel` uses the widget; diff the HTML export against main's (only the lamp labels change)
- [X] T005 [US1] App test: the cockpit's DSKY panel shows PROG 00 and the keypad. Implement in `crates/apollosim/src/app.rs`

## Phase 3: User Story 2 - Flashing (P2)

- [X] T006 [US2] Tests for `blink_on` (`data-model.md` `blink_on`): phases at 0, 1/3 s and 2/3 s. The two phases differ only on the VERB/NOUN digits; non-flashing displays look the same in both. Implement.
- [X] T007 [US2] App keeps the real elapsed time and passes the phase. Test with a flashing display via a fake clock.

## Phase 4: User Story 3 - Compact (P3)

- [X] T008 [US3] Tests: compact snapshot at `COMPACT` (four flavors); every part visible. Implement the compact arrangement.
- [X] T009 [US3] App test: compact cockpit, DSKY view (tab), shows the keypad and PROG

## Phase 5: Polish

- [X] T010 Timing of a draw in release mode (< 1 ms)
- [X] T011 Screenshots regenerated (`scripts/screenshots.sh`); tui README; CHANGELOG
- [X] T012 Gates; manual tmux run; commit; PR; CI
