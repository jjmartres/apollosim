# Tasks: Supply-chain quality gates

**Input**: Design documents from `specs/005-supply-chain/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: included (constitution IV). The negative dependency checks are written as a script and
must fail against a permissive policy before the real policy is accepted.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Verify `cargo deny --version` ≥ 0.22 locally and record the install command for CONTRIBUTING.md

## Phase 2: Foundational

- [X] T002 Write scripts/check-deny-policy.sh: in a temporary copy-free way (add, check, remove) inject `gmp-mpfr-sys` (LGPL) and a git-sourced `log` into apollosim-sim, assert `cargo deny check licenses` and `cargo deny check sources` fail, restore the manifests and lockfile, exit non-zero if any injection is accepted (quickstart §2)

**Checkpoint**: running the script without a `deny.toml` (cargo-deny defaults allow no licences, so licences fail but git sources pass) shows the sources assertion failing — red.

## Phase 3: User Story 1 - Vulnerable or incompatible dependencies are blocked (Priority: P1) 🎯 MVP

**Goal**: a policy that rejects advisories, non-allow-listed licences, unknown sources and bans.

**Independent Test**: quickstart §1 passes and §2 (`scripts/check-deny-policy.sh`) passes.

- [X] T003 [US1] Create deny.toml with `[graph]` all features, `[advisories]` per data-model.md Dependency policy.advisories.yanked / .unmaintained / .ignore, `[licenses]` per .allow / .confidence-threshold / .exceptions (allow-list from research.md R2), `[bans]` per .multiple-versions / .wildcards / .deny, `[sources]` per .unknown-registry / .unknown-git
- [X] T004 [US1] Run `cargo deny check` on the current tree and fix the policy until it passes with only duplicate-version warnings (quickstart §1)
- [X] T005 [US1] Run scripts/check-deny-policy.sh and confirm both injections are rejected (green)
- [X] T006 [US1] Create .github/workflows/supply-chain.yml with job named `Dependencies` (data-model.md Required check) running `EmbarkStudios/cargo-deny-action@v2` (`command: check`), triggers pull_request and push to main

## Phase 4: User Story 2 - New advisories caught without code changes (Priority: P2)

**Goal**: weekly and manual runs.

**Independent Test**: `gh workflow run supply-chain.yml` after merge starts a run on main.

- [X] T007 [US2] Add `schedule: cron "0 6 * * 1"` and `workflow_dispatch` triggers to .github/workflows/supply-chain.yml (research.md R6)

## Phase 5: User Story 3 - `main` only changes through checked pull requests (Priority: P1)

**Goal**: reproducible branch protection.

**Independent Test**: quickstart §4 after merge.

- [X] T008 [US3] Write scripts/protect-main.sh per contracts/branch-protection.md (settings per data-model.md Branch protection and Required check), with `--dry-run` printing the JSON payload
- [X] T009 [US3] Validate the payload with `scripts/protect-main.sh --dry-run` (8 contexts, strict, enforce_admins, 0 approvals, linear history) — do NOT apply before merge

## Phase 6: Polish & Cross-Cutting

- [X] T010 [P] Add a "Dependencies and supply chain" section to CONTRIBUTING.md (local `cargo deny check`, install, exception process per contracts/dependency-policy.md, licence rule, required checks and `scripts/protect-main.sh` when CI jobs change)
- [X] T011 [P] Add `cargo deny check` to the Development commands in README.md and a supply-chain badge; add CHANGELOG.md `[Unreleased]` entry
- [X] T012 Commit, push `aps-5-supply-chain`, open the PR with the constitution checklist, wait for green CI including `Dependencies`
- [ ] T013 After the user merges: run `scripts/protect-main.sh`, verify with quickstart §4, trigger `gh workflow run supply-chain.yml` once

## Dependencies & Execution Order

- T001 → T002 (red) → T003 → T004 → T005 (green) → T006 → T007.
- T008 → T009 independent of US1/US2 (different files).
- T010, T011 [P] after T003–T009. T012 after all; T013 only after merge.

## Parallel Example

```text
T008 protect-main.sh  ||  T003–T005 deny policy
T010 CONTRIBUTING     ||  T011 README/CHANGELOG
```

## Implementation Strategy

MVP = US1 (policy + PR check). Then the weekly schedule (US2), then protection (US3) applied after
merge so that the `Dependencies` required check already exists on `main`.
