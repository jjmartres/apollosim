# Tasks: Historical source inventory

**Input**: Design documents from `specs/007-source-inventory/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: documentation spike — validation through the quickstart checks (links, coverage,
identifier uniqueness), run before the PR.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Live-check every candidate link and record host rights statements in specs/007-source-inventory/research.md (R1, R2)

## Phase 2: Foundational

- [X] T002 Create docs/sources.md skeleton: purpose, rights categories (data-model.md Source.rights), link-check date, sections Sources / Epic matrix / Gaps / Citing sources

## Phase 3: User Story 1 - Find the authoritative source for a behaviour (Priority: P1) 🎯 MVP

**Goal**: one entry per primary source with verified link and honest rights.

**Independent Test**: quickstart §1, §2, §4, §6.

- [X] T003 [US1] Write the flight software entries SRC-01…SRC-05 in docs/sources.md (data-model.md Source.id, Source.version, Source.links, Source.rights, Source.usage)
- [X] T004 [US1] Write the mission record entries (ALSJ, AFJ, mission report, flight plan) in docs/sources.md, using apollojournals.org per research.md R1
- [X] T005 [US1] Write the LM hardware entries (handbooks, Experience Reports DPS/RCS/radar, display and control) in docs/sources.md with Apollo 11 applicability (research.md R3)
- [X] T006 [US1] Write the guidance and LPD entries (Klumpp R-695, memo, R-539, Bennett, GSOP) and the terrain entry in docs/sources.md

## Phase 4: User Story 2 - Know which work depends on which source (Priority: P1)

**Goal**: dependent epics per source and an epic → source matrix with gaps.

**Independent Test**: quickstart §3.

- [X] T007 [US2] Fill Source.epics (data-model.md) for every entry and add the epic matrix APS-10…APS-100 in docs/sources.md
- [X] T008 [US2] Add the Gaps section (data-model.md Gap.need, Gap.impact, Gap.epics, Gap.workaround) in docs/sources.md

## Phase 5: User Story 3 - Cite sources the same way everywhere (Priority: P2)

**Goal**: one citation convention, discoverable.

**Independent Test**: quickstart §5.

- [X] T009 [US3] Add "Citing sources" to docs/sources.md per contracts/citation.md
- [X] T010 [P] [US3] Point CONTRIBUTING.md §4 and the principle I item of .github/pull_request_template.md to docs/sources.md#citing-sources

## Phase 6: Polish & Cross-Cutting

- [X] T011 [P] Link docs/sources.md from README.md and add a CHANGELOG.md entry under `[Unreleased]`
- [X] T012 [P] Tick T014 in specs/006-release-check/tasks.md (v0.1.0-rc.1 published and smoke-tested 2026-12-10)
- [X] T013 Run quickstart §1–§5 (link check of every URL in docs/sources.md)
- [X] T014 Commit, push, open the PR, wait for green CI

## Dependencies & Execution Order

- T001 → T002 → T003…T006 (same file, sequential) → T007 → T008 → T009.
- T010, T011, T012 independent files.
- T013 after all content; T014 last.

## Parallel Example

```text
T010 CONTRIBUTING + PR template || T011 README + CHANGELOG || T012 APS-6 tasks
```

## Implementation Strategy

MVP = US1 (the entries). Matrix, gaps and citation convention complete the spike in the same PR.
