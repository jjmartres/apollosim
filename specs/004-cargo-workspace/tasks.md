# Tasks: Cargo workspace and crate layering

**Input**: Design documents from `specs/004-cargo-workspace/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: included (constitution IV, test-first). Test tasks precede the implementation they
cover and must fail first.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Create crate directories `crates/apollosim/src`, `crates/apollosim-tui/{src,examples}`, `crates/apollosim-sim/src`, `crates/apollosim-agc/src`, `crates/apollosim-rope/src`

## Phase 2: Foundational

- [X] T002 Rewrite root Cargo.toml as a virtual workspace (`members = ["crates/*"]`, `resolver = "3"`, `[workspace.package]`, `[workspace.dependencies]` with external and internal path crates, `[workspace.lints.rust]` `unsafe_code = "forbid"` and `missing_docs = "deny"`, release profile kept) per contracts/workspace.md and research.md R1–R2
- [X] T003 Move src/main.rs → crates/apollosim/src/main.rs (git mv) and create crates/apollosim/Cargo.toml (inherits workspace fields, depends on apollosim-tui, color-eyre, crossterm, ratatui; `[lints] workspace = true`); add a crate-level `//!` doc
- [X] T004 Move src/theme.rs → crates/apollosim-tui/src/theme.rs and examples/mockup.rs → crates/apollosim-tui/examples/mockup.rs (git mv); create crates/apollosim-tui/Cargo.toml and crates/apollosim-tui/src/lib.rs (`pub mod theme;`, crate docs); delete src/lib.rs
- [X] T005 Update imports `apollosim::theme` → `apollosim_tui::theme` in crates/apollosim/src/main.rs and crates/apollosim-tui/examples/mockup.rs; regenerate Cargo.lock with `cargo check --workspace`

**Checkpoint**: workspace builds with two crates.

## Phase 3: User Story 1 - Layering enforced by the build (Priority: P1) 🎯 MVP

**Goal**: five crates with downward-only dependencies and a CI check rejecting terminal deps.

**Independent Test**: quickstart §2 and §3 (check passes, then fails on an injected `crossterm`).

### Tests first

- [X] T006 [P] [US1] Write placeholder unit test `crate_name_is_published` asserting `CRATE == "apollosim-sim"` in crates/apollosim-sim/src/lib.rs (fails to compile until the constant exists)
- [X] T007 [P] [US1] Same test for `apollosim-agc` in crates/apollosim-agc/src/lib.rs
- [X] T008 [P] [US1] Same test for `apollosim-rope` in crates/apollosim-rope/src/lib.rs
- [X] T009 [US1] Write scripts/check-layering.sh per contracts/layering.md (rules per data-model.md Component "Must never depend on") and verify it fails on an injected `crossterm` dependency in apollosim-sim and a dev-dependency `ratatui` in apollosim-agc before reverting

### Implementation

- [X] T010 [P] [US1] Create crates/apollosim-sim/Cargo.toml and implement `pub const CRATE` with crate docs (responsibility per data-model.md Component apollosim-sim) in crates/apollosim-sim/src/lib.rs
- [X] T011 [P] [US1] Create crates/apollosim-agc/Cargo.toml and implement `pub const CRATE` with crate docs (mention the future `Agc` trait, APS-31) in crates/apollosim-agc/src/lib.rs
- [X] T012 [P] [US1] Create crates/apollosim-rope/Cargo.toml and implement `pub const CRATE` with crate docs in crates/apollosim-rope/src/lib.rs
- [X] T013 [US1] Add a `Layering` job (ubuntu-latest, stable toolchain, runs `scripts/check-layering.sh`) to .github/workflows/ci.yml

**Checkpoint**: `scripts/check-layering.sh` → `layering: ok`; five crates listed by cargo metadata.

## Phase 4: User Story 2 - Existing features keep working (Priority: P1)

**Goal**: splash, theme and mock-ups unchanged from their new home.

**Independent Test**: quickstart §1, §4 and §6.

- [X] T014 [US2] Add rustdoc to every public item of crates/apollosim-tui/src/theme.rs (enum variants, `ALL`, methods, fields) so `missing_docs` passes, without changing behaviour; keep existing tests green
- [X] T015 [US2] Make crates/apollosim-tui/examples/mockup.rs compile under workspace lints (crate-level `//!` doc) and verify `cargo run --example mockup -- --html <tmp>` from the root exports 12 files
- [X] T016 [US2] Update scripts/screenshots.sh to run `cargo run -p apollosim-tui --example mockup` against the workspace manifest
- [X] T017 [US2] Update the MSRV comment in .github/workflows/ci.yml to point at `[workspace.package] rust-version` in Cargo.toml; confirm release.yml needs no change (bin `apollosim`)

**Checkpoint**: splash runs, mock-ups export, `cargo install --path crates/apollosim` works.

## Phase 5: User Story 3 - Documented components under quality gates (Priority: P2)

**Goal**: README per crate; docs and unsafe lints enforced.

**Independent Test**: quickstart §5.

- [X] T018 [P] [US3] Write crates/apollosim/README.md (role, allowed deps per data-model.md Component apollosim)
- [X] T019 [P] [US3] Write crates/apollosim-tui/README.md (per data-model.md Component apollosim-tui)
- [X] T020 [P] [US3] Write crates/apollosim-sim/README.md (per data-model.md Component apollosim-sim)
- [X] T021 [P] [US3] Write crates/apollosim-agc/README.md (per data-model.md Component apollosim-agc)
- [X] T022 [P] [US3] Write crates/apollosim-rope/README.md (per data-model.md Component apollosim-rope)
- [X] T023 [US3] Add a "Workspace layout" section to README.md and a "Crate layering" note to CONTRIBUTING.md (where code goes, `scripts/check-layering.sh`)

## Phase 6: Polish & Cross-Cutting

- [X] T024 [P] Update docs/roadmap.md "Target architecture" to mark the layering as implemented by APS-4 (with the check) and CHANGELOG.md `[Unreleased]` (Changed: Cargo workspace)
- [X] T025 Run quickstart.md §1–§6 and fix any failure
- [X] T026 Commit, push `aps-4-cargo-workspace`, open the pull request with the constitution checklist and wait for green CI (7 jobs)

## Dependencies & Execution Order

- T001 → T002 → T003/T004 → T005 (foundational, sequential: shared manifest and lockfile).
- US1: T006–T008 [P] before T010–T012 [P]; T009 before T013. US1 depends on Phase 2.
- US2: T014–T017 depend on T004–T005; independent of US1 except the shared CI file (T013 before T017).
- US3: T018–T022 [P] after the crates exist (T010–T012); T023 after them.
- Polish after all stories.

## Parallel Example: User Story 1

```text
T006 sim test · T007 agc test · T008 rope test
then T010 sim · T011 agc · T012 rope
```

## Implementation Strategy

MVP = Phase 2 + US1 (layered workspace with the check). Then US2 (no regression), US3 (docs),
polish, single PR.
