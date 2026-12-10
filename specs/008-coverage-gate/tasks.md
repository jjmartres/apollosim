# Tasks: Code coverage gate above 90%

**Input**: Design documents from `specs/008-coverage-gate/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: included (test-first, constitution IV): the gate is proven red at the 80.77% baseline
before any new test is written.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Install `cargo-llvm-cov` locally and reproduce the research.md R1 baseline (80.77%)

## Phase 2: Foundational

- [X] T002 Write scripts/coverage.sh per contracts/coverage-script.md (data-model.md Coverage measurement.threshold strict `>`, Coverage measurement.lcov path, Exclusion.regex with justification comment), POSIX sh, executable

## Phase 3: User Story 1 - Coverage below the threshold blocks the merge (Priority: P1) 🎯 MVP

**Goal**: coverage > 90% and a required failing check below it.

**Independent Test**: quickstart §1–§4.

- [X] T003 [US1] Run scripts/coverage.sh on the unchanged code: expect ~80.77% and exit 1 (red)
- [X] T004 [P] [US1] Add tests for `Flavor::name`, `Flavor::slug` (all four flavors) and `mix` with a non-RGB colour in crates/apollosim-tui/src/theme.rs
- [X] T005 [US1] Write tests first in crates/apollosim/src/app.rs: quit on `q` and `Esc` press, ignore key release and other keys, render splash on each iteration (TestBackend + scripted events)
- [X] T006 [US1] Move `draw` and the event loop into crates/apollosim/src/app.rs, generic over the ratatui `Backend` and an event source; reduce crates/apollosim/src/main.rs to terminal set-up/restore with the exclusion justification comment (data-model.md Exclusion.content, Exclusion.justification)
- [X] T007 [US1] Run scripts/coverage.sh: > 90%, exit 0; then quickstart §3 (untested function in crates/apollosim-sim/src/lib.rs → exit 1, then revert)
- [X] T008 [US1] Add job `Coverage` to .github/workflows/ci.yml per contracts/coverage-job.md (SHA pins from research.md R5; lcov artifact per data-model.md Coverage measurement.lcov)
- [X] T009 [US1] Append `Coverage` to REQUIRED_CHECKS in scripts/protect-main.sh (data-model.md Required check)

## Phase 4: User Story 2 - Coverage visible on PRs and front page (Priority: P2)

**Goal**: job summary, artifact, self-hosted badge.

**Independent Test**: quickstart §6–§8.

- [X] T010 [P] [US2] Write scripts/coverage-badge.sh rendering the SVG (data-model.md Badge.label, Badge.colour)
- [X] T011 [US2] Add the badge step to the `Coverage` job in .github/workflows/ci.yml, pushes to `main` only, orphan branch `badges` (data-model.md Badge.location)
- [X] T012 [US2] Add the coverage badge to README.md

## Phase 5: User Story 3 - Local reproduction and honest exclusions (Priority: P2)

**Goal**: one documented local command; exclusion rule documented.

**Independent Test**: quickstart §2 and §5 following CONTRIBUTING only.

- [X] T013 [US3] Add a "Coverage" section to CONTRIBUTING.md (install, `scripts/coverage.sh [--html]`, Homebrew LLVM variables, exclusion rule) and add Coverage to the required-checks list

## Phase 6: Polish & Cross-Cutting

- [X] T014 [P] Add a CHANGELOG.md entry under `[Unreleased]`
- [X] T015 [P] Tick T016 in specs/101-vuln-scanning/tasks.md (settings applied 2026-12-10)
- [X] T016 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, scripts/check-layering.sh, YAML validity, pin lint (APS-101 quickstart §3)
- [X] T017 Commit, push, open the PR, wait for green CI and check the job summary and artifact (quickstart §7)
- [ ] T018 After the user merges: check the `badges` branch and README badge, run scripts/protect-main.sh (quickstart §8)

## Dependencies & Execution Order

- T001 → T002 → T003 (red) → T004 ∥ T005 → T006 → T007 (green) → T008 → T009.
- US2 needs T008 (same job). US3 needs T002.
- Polish last; T018 only after merge.

## Parallel Example

```text
T004 theme.rs tests || T005 app.rs tests || T010 coverage-badge.sh
```

## Implementation Strategy

MVP = US1 (the gate). Then visibility (US2) and docs (US3) in the same PR.
