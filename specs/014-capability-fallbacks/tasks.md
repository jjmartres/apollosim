# Tasks: Font and colour capability fallbacks

**Input**: Design documents from `specs/014-capability-fallbacks/`

**Tests**: test-first; every test task is seen failing before its implementation.

## Phase 1: Setup

- [X] T001 Save a baseline of the 12 mock-up HTML exports (`cargo run -p apollosim-tui --example mockup -- --html <scratch>/before`) to review the expected changes later

## Phase 2: Foundational

- [X] T002 [P] Tests: `nerd_font` defaults to true and `with_nerd_font` sets it (data-model.md `Theme.nerd_font`), in `crates/apollosim-tui/src/theme.rs`
- [X] T003 Implement `Theme.nerd_font` and `Theme::with_nerd_font` in `crates/apollosim-tui/src/theme.rs`

## Phase 3: User Story 1 - Readable without a Nerd Font (P1)

- [X] T004 [US1] Tests in `crates/apollosim-tui/src/widgets/pill.rs`:
  - snapshots of plain caps in the four flavors;
  - same width either way;
  - no character in U+E000–U+F8FF with plain glyphs, for every widget (test in `widgets/mod.rs`).
- [X] T005 [US1] Implement `PLAIN_CAP_L`, `PLAIN_CAP_R` and the cap choice in `crates/apollosim-tui/src/widgets/pill.rs`, re-exported from `widgets/mod.rs`

## Phase 4: User Story 2 - 256 colours (P2)

- [X] T006 [US2] Tests in `crates/apollosim-tui/src/color.rs`:
  - `nearest_256` equals brute force for every theme colour of every flavor and a 17³ RGB grid;
  - results lie in 16–255; `Reset`, `Indexed` and named colours are kept;
  - `reduce` leaves no RGB colour and does nothing in `TrueColor`;
  - an ignored timing test for SC-005.
- [X] T007 [US2] Implement `ColorDepth`, `nearest_256` and `reduce` in `crates/apollosim-tui/src/color.rs`; add `pub mod color` in `lib.rs`
- [X] T008 [P] [US2] Tests for `ColorMode::from_name` and `detect` with a fake environment (FR-004) in `crates/apollosim/src/caps.rs`
- [X] T009 [US2] Implement `crates/apollosim/src/caps.rs`

## Phase 5: User Story 3 - Status never by colour alone (P3)

- [X] T010 [US3] Tests: lit and unlit lights differ once colours are stripped (light.rs); focused and unfocused panels differ (panel.rs); update the light and panel snapshots after review
- [X] T011 [US3] Implement `Pill::modifier`, light bold/dim and the panel `◆` in `crates/apollosim-tui/src/widgets/{pill,light,panel}.rs`

## Phase 6: Wiring (all stories)

- [X] T012 Settings tests: the `nerd_font` and `colors` keys (data-model.md `Settings.nerd_font`, `Settings.colors`), invalid values, and `t` keeping them, in `crates/apollosim/src/settings.rs`
- [X] T013 CLI tests: `--no-nerd-font`, `--colors`, `--colors=`, errors, repeats, any order, help text, in `crates/apollosim/src/cli.rs`
- [X] T014 Session tests: option > file > default for each field (data-model.md Options), and Look built with the detected depth, in `settings.rs`
- [X] T015 App tests in `crates/apollosim/src/app.rs`:
  - the state pill with plain or Nerd Font caps;
  - the DISPLAY line;
  - no RGB colour in 256 mode.
- [X] T016 Implement T012–T015 in `settings.rs`, `cli.rs` (Options) and `app.rs` (Look, pill, DISPLAY, reduce); wire detection in `main.rs`
- [X] T017 Mock-up example: `--no-nerd-font` and `--colors 256` in terminal mode, in `crates/apollosim-tui/examples/mockup.rs`

## Phase 7: Polish

- [X] T018 Compare the exports with the T001 baseline: only lights and focused-panel markers changed. Regenerate `assets/screenshots/` with `scripts/screenshots.sh`
- [X] T019 [P] Docs: README (display options, settings keys), tui README (color module), CHANGELOG
- [X] T020 Gates: fmt, clippy, tests, `CI=true` tests, layering, deny, coverage; release timing test
- [X] T021 Manual quickstart in tmux; record results
- [ ] T022 Commit, push, PR, CI

## Dependencies

- T001 comes before T011, so the baseline is taken from the untouched code.
- T002 and T003 come before T005.
- US1, US2 and US3 are independent of each other.
- The wiring phase needs all three; polish comes last.
