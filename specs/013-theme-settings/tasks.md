# Tasks: Theme selection and persistent settings

**Input**: Design documents from `specs/013-theme-settings/`

**Tests**: test-first (constitution IV): each test task is written and seen failing before its
implementation task.

## Phase 1: Setup

- [X] T001 Add `toml` 1.x as a workspace dependency in `Cargo.toml` and to `crates/apollosim/Cargo.toml`; check `cargo deny check`

## Phase 2: Foundational

- [X] T002 [P] Test `Flavor::from_name` (slugs, names, any case, `frappé`, unknown, empty) in `crates/apollosim-tui/src/theme.rs`
- [X] T003 Implement `Flavor::from_name` in `crates/apollosim-tui/src/theme.rs`

## Phase 3: User Story 1 - Switch flavor while running (P1)

**Goal**: `t` cycles the flavor; the screen names it. **Independent test**: scripted loop with `t` presses.

- [X] T004 [US1] Tests in `crates/apollosim/src/app.rs`:
  - `t` cycles four flavors and wraps, and the flavor name is shown;
  - the clock, pause and warp are unchanged;
  - the save callback gets each new flavor; releases are ignored;
  - the key line lists `t`.
- [X] T005 [US1] Implement in `crates/apollosim/src/app.rs`: `run` takes the initial flavor and a save callback; `App` keeps the flavor; `draw` uses `Theme::new(flavor)`, shows "THEME <name>" and adds `t` to the key line.

## Phase 4: User Story 2 - The choice is remembered (P2)

**Goal**: settings file loaded at start, saved on `t`. **Independent test**: temp-folder store tests and the session wrapper.

- [X] T006 [US2] Tests in `crates/apollosim/src/settings.rs`:
  - load: missing, empty, valid, unknown key, invalid TOML, wrong type, unknown flavor, unreadable (data-model.md `Settings.theme`), no folder (data-model.md `Store.path`); `config_dir` for each platform with a fake environment;
  - save: creates the folder, keeps unknown keys, replaces an invalid file, leaves no `.tmp`, fails in a read-only folder;
  - session: the effective flavor follows `--theme` > file > Mocha, and warnings come after the screen with the first save error only.
- [X] T007 [US2] Implement `Settings`, `Store::{new, platform, load, save}` and `session` in `crates/apollosim/src/settings.rs` per data-model.md
- [X] T008 [US2] Wire the platform store and the session in `crates/apollosim/src/main.rs` (no branching)

## Phase 5: User Story 3 - Choose the flavor from the command line (P3)

- [X] T009 [US3] Tests in `crates/apollosim/src/cli.rs` (contracts/cli-and-settings.md):
  - `--theme X` and `--theme=X` pass the flavor;
  - a missing or unknown flavor gives exit 2 and the error text;
  - a repeated `--theme` or an extra argument is an error;
  - help lists `--theme` and `t`.
- [X] T010 [US3] Implement the argument parsing and help text in `crates/apollosim/src/cli.rs`; the `run_tui` closure receives `Option<Flavor>`

## Phase 6: Polish

- [X] T011 [P] Docs: `README.md` (controls, `--theme`, settings file per platform), `crates/apollosim/README.md`, `CHANGELOG.md`
- [X] T012 Gates: fmt, clippy, tests, layering, deny, coverage (`scripts/coverage.sh`)
- [X] T013 Run quickstart.md by hand (tmux), record results
- [ ] T014 Commit, push, open the PR, wait for CI

## Dependencies

- T001 comes before everything.
- T002 and T003 come before T004 and T009.
- US1, then US2 (`session` needs `run`'s signature), then US3.
- Polish comes last.

## Implementation strategy

US1 alone is the MVP: a visible theme switch without persistence.
