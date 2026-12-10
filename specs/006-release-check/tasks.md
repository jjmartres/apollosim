# Tasks: Verify the release pipeline end to end

**Input**: Design documents from `specs/006-release-check/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: included (test-first, constitution IV). The real end-to-end test is the `v0.1.0-rc.1`
tag, pushed after merge.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Record the baseline: `cargo run -q -- --version` enters the TUI / is not supported today (no CLI), release.yml builds x86_64-apple-darwin on arm64 and has no smoke test

## Phase 2: Foundational

- [X] T002 Write unit tests first in crates/apollosim/src/cli.rs for every row of contracts/cli.md (injected stdout/stderr, fake TUI closure), run them red

## Phase 3: User Story 1 - Download a working binary for my platform (Priority: P1) 🎯 MVP

**Goal**: 5 archives with checksums, each smoke-tested natively from the release.

**Independent Test**: quickstart §1 locally; quickstart §5 after merge.

- [X] T003 [US1] Implement `cli::main` in crates/apollosim/src/cli.rs per contracts/cli.md and make T002 green
- [X] T004 [US1] Wire crates/apollosim/src/main.rs to `cli::main` (real args, stdout, stderr, `app::run` closure), no branching, exclusion comment updated
- [X] T005 [US1] In .github/workflows/release.yml, build `x86_64-apple-darwin` on `macos-15-intel` (data-model.md Target)
- [X] T006 [US1] Add the `smoke-test` job to .github/workflows/release.yml per contracts/release-workflow.md step 3 (data-model.md Asset.archive, Asset.checksum)

## Phase 4: User Story 2 - Release notes match the changelog (Priority: P1)

**Goal**: notes = changelog section; the release exists for 0.1.0-rc.1.

**Independent Test**: quickstart §2 (changelog part) and §5.

- [X] T007 [US2] Prepare 0.1.0-rc.1: `version = "0.1.0-rc.1"` in Cargo.toml `[workspace.package]` (refresh Cargo.lock), rename `[Unreleased]` to `## [0.1.0-rc.1] - 2026-12-10` and add a fresh empty `[Unreleased]` in CHANGELOG.md (data-model.md Release.notes)

## Phase 5: User Story 3 - Inconsistent tags rejected early (Priority: P2)

**Goal**: pre-flight before any build.

**Independent Test**: quickstart §2.

- [X] T008 [US3] Write scripts/check-release.sh per contracts/release-workflow.md (data-model.md Release.tag, Release.notes); run red (`v0.1.0-rc.2`, missing section) then green (`v0.1.0-rc.1`)
- [X] T009 [US3] Run the pre-flight first in the `create-release` job and set `branch: main` on the release action in .github/workflows/release.yml (data-model.md Release.commit)

## Phase 6: Polish & Cross-Cutting

- [X] T010 [P] Update CONTRIBUTING.md §13 (pre-flight, smoke tests, retry procedure) and README.md (`apollosim --version` / `--help`, download from releases)
- [X] T011 [P] Tick T018 in specs/008-coverage-gate/tasks.md (badge and protection verified 2026-12-10)
- [X] T012 Run fmt, clippy, tests, layering, `scripts/coverage.sh` (> 90%), YAML validity and pin lint
- [X] T013 Commit, push, open the PR and wait for green CI
- [X] T014 After the user merges: push tag `v0.1.0-rc.1`, watch the Release run, check quickstart §5

## Dependencies & Execution Order

- T001 → T002 (red) → T003 → T004. T005, T006 independent of the CLI code but T006 relies on it at run time.
- T007, T008 independent; T009 after T008 (same workflow file as T005/T006: edit sequentially).
- Polish last; T014 only after merge.

## Parallel Example

```text
T002/T003 cli.rs || T007 version + changelog || T008 check-release.sh
```

## Implementation Strategy

MVP = US1 (binaries that start). US2 and US3 ship in the same PR; the tag run validates everything.
