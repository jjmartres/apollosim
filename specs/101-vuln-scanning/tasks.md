# Tasks: Vulnerability scanning and automated security updates

**Input**: Design documents from `specs/101-vuln-scanning/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: included (test-first). Detection and lint checks run red before the change.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Verify local `trivy --version` and run quickstart §1 on the current tree to record the baseline

## Phase 2: Foundational

- [X] T002 Run quickstart §3 (pin lint) on .github/workflows and record the unpinned `uses:` lines (expected red: all of them)

## Phase 3: User Story 1 - Security findings visible and blocking (Priority: P1) 🎯 MVP

**Goal**: Trivy job uploading SARIF and failing on fixable HIGH/CRITICAL.

**Independent Test**: quickstart §1, §2 locally; quickstart §5 on the PR.

- [X] T003 [US1] Run quickstart §2 (planted fake AWS key) and confirm Trivy reports it (test of the detector before wiring it into CI)
- [X] T004 [US1] Add job `Trivy` to .github/workflows/supply-chain.yml per contracts/trivy-job.md (permissions, SARIF pass, fork-safe upload, blocking HIGH/CRITICAL pass), thresholds per data-model.md Finding
- [X] T005 [P] [US1] Create .trivyignore with the documented format (data-model.md Ignore entry) and no entries
- [X] T006 [US1] Add `Trivy` to REQUIRED_CHECKS in scripts/protect-main.sh (data-model.md Required check) and to the list in CONTRIBUTING.md

## Phase 4: User Story 2 - Vulnerable dependencies patched automatically (Priority: P1)

**Goal**: Dependabot alerts and security updates on, reproducibly.

**Independent Test**: quickstart §6 after merge.

- [X] T007 [US2] Write scripts/repo-security.sh per contracts/repo-security.md (data-model.md Security setting)

## Phase 5: User Story 3 - Low-noise conventional update PRs (Priority: P2)

**Goal**: grouped, prefixed, labelled Dependabot updates.

**Independent Test**: quickstart §4 and the next Dependabot run.

- [X] T008 [US3] Rewrite .github/dependabot.yml per research.md R4 (data-model.md Dependabot group)

## Phase 6: User Story 4 - CI actions pinned (Priority: P2)

**Goal**: every `uses:` pinned to a SHA with a version comment.

**Independent Test**: quickstart §3 prints `all pinned`.

- [X] T009 [P] [US4] Pin actions in .github/workflows/ci.yml per research.md R2 (dtolnay/rust-toolchain via `toolchain:` input)
- [X] T010 [P] [US4] Pin actions in .github/workflows/release.yml per research.md R2
- [X] T011 [US4] Pin actions in .github/workflows/supply-chain.yml per research.md R2 and re-run quickstart §3 (green)

## Phase 7: Polish & Cross-Cutting

- [X] T012 [P] Add APS-101 to docs/roadmap.md under epic APS-1 (points 3) and update the APS-1 total in the epics overview
- [X] T013 [P] Add a "Security scanning" subsection to CONTRIBUTING.md (local trivy command, .trivyignore process, repo-security.sh, SHA pinning) and a CHANGELOG.md entry
- [X] T014 [P] Tick T013 in specs/005-supply-chain/tasks.md (branch protection applied 2026-12-10)
- [X] T015 Run quickstart §1–§4; commit, push, open the PR, wait for green CI and check code scanning (§5)
- [ ] T016 After the user merges: run scripts/repo-security.sh and scripts/protect-main.sh (quickstart §6)

## Dependencies & Execution Order

- T001–T002 (baselines, red) → US1 (T003 → T004, T005 [P] → T006).
- US2 (T007) and US3 (T008) independent of US1.
- US4: T009, T010 [P]; T011 after T004 (same file).
- Polish after all; T016 only after merge.

## Parallel Example

```text
T005 .trivyignore || T007 repo-security.sh || T008 dependabot.yml || T009 ci.yml || T010 release.yml
```

## Implementation Strategy

MVP = US1 (Trivy blocking + Security tab). Then Dependabot security (US2), update hygiene (US3),
pinning (US4); single PR; settings applied after merge.
