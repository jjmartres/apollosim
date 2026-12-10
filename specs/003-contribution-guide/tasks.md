# Tasks: Contribution guide and spec-driven workflow documentation

**Input**: Design documents from `specs/003-contribution-guide/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: no automated test tasks (documentation-only); validation is the
[quickstart](quickstart.md) run in the Polish phase.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Create the `.github/ISSUE_TEMPLATE/` directory

## Phase 2: Foundational

- [X] T002 Fix APS-3 acceptance criteria branch naming (`NNN-short-name` → `aps-<n>-<slug>`, spec folder `specs/<nnn>-<slug>`) in docs/roadmap.md

**Checkpoint**: roadmap consistent with the constitution's workflow.

## Phase 3: User Story 1 - Take a roadmap story to a merged pull request (Priority: P1) 🎯 MVP

**Goal**: a single guide from story to merged PR.

**Independent Test**: a newcomer follows only CONTRIBUTING.md to an open PR with green checks.

- [X] T003 [US1] Write CONTRIBUTING.md sections 1–4 (introduction, prerequisites, pick a story, one story = one worktree) per contracts/contributing.md, using naming from data-model.md (Branch, Working copy) and decisions R2, R3, R5, R7 of research.md
- [X] T004 [US1] Write CONTRIBUTING.md section 5 (specify → clarify → plan → tasks → analyze → implement, `specs/<nnn>-<slug>` via `--number`/`--short-name`) per data-model.md Spec folder
- [X] T005 [US1] Write CONTRIBUTING.md sections 6–7 (quality gates commands, 3-OS CI, MSRV 1.89, coverage > 90% from APS-8; documentation and website rule XI)
- [X] T006 [US1] Write CONTRIBUTING.md sections 8–10 (Conventional Commits types and `Refs: APS-n` trailer per R4, no attribution trailers, changelog, pull requests and squash merge)
- [X] T007 [US1] Write CONTRIBUTING.md sections 11–13 (after-merge cleanup with the `--delete-branch` warning per R3, release process per R6, licence)

**Checkpoint**: CONTRIBUTING.md complete and self-sufficient.

## Phase 4: User Story 2 - Issues and pull requests with the right information (Priority: P2)

**Goal**: structured issue forms and a PR template with the constitution checklist.

**Independent Test**: "New issue" offers Story and Bug only; a new PR shows the template.

- [X] T008 [P] [US2] Create .github/ISSUE_TEMPLATE/config.yml (blank issues disabled, roadmap contact link) per contracts/issue-forms.md
- [X] T009 [P] [US2] Create .github/ISSUE_TEMPLATE/story.yml issue form per contracts/issue-forms.md
- [X] T010 [P] [US2] Create .github/ISSUE_TEMPLATE/bug.yml issue form per contracts/issue-forms.md
- [X] T011 [P] [US2] Create .github/pull_request_template.md with the I–XI checklist per contracts/pull-request.md

**Checkpoint**: templates in place.

## Phase 5: User Story 3 - Find the guide and roadmap from the front page (Priority: P3)

**Goal**: one-click access from the README.

**Independent Test**: README links open the roadmap and the guide.

- [X] T012 [US3] Add a "Contributing" section linking CONTRIBUTING.md, docs/roadmap.md and the constitution in README.md

## Phase 6: Polish & Cross-Cutting

- [X] T013 Add an `[Unreleased]` entry for the contribution guide and templates in CHANGELOG.md
- [X] T014 Run quickstart.md checks 1–5 and fix any failure
- [X] T015 Commit, push branch `aps-3-contributing` and open the pull request (quickstart check 6)

## Dependencies & Execution Order

- T001 → T008–T010; T002 independent.
- US1 (T003–T007) is sequential (same file). US2 (T008–T011) parallel, independent of US1.
- US3 (T012) depends on T003 (file must exist for the link to resolve).
- Polish (T013–T015) after all stories.

## Parallel Example: User Story 2

```text
T008 config.yml · T009 story.yml · T010 bug.yml · T011 pull_request_template.md
```

## Implementation Strategy

MVP = US1 (CONTRIBUTING.md). Then US2 templates, US3 README link, then polish and a single PR for
the whole story.
