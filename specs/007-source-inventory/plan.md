# Implementation Plan: Historical source inventory

**Branch**: `aps-7-source-inventory` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/007-source-inventory/spec.md`

## Summary

Research spike delivering `docs/sources.md`: 24 primary sources with stable identifiers
(`SRC-01`…), verified links (checked 2026-12-10), honest rights statements, usage and dependent
epics; an epic → source matrix; a gaps list; and the citation convention `[SRC-nn §location]`,
referenced from CONTRIBUTING and the PR template. Key finding: the Lunar Surface Journal and Flight
Journal moved from `nasa.gov/history` to `apollojournals.org` (old URLs now land on a generic NASA
page), so all journal links use the new host.

## Technical Context

**Language/Version**: Markdown documentation only

**Primary Dependencies**: none

**Storage**: `docs/sources.md` in the repository

**Testing**: link check script run during the spike (`curl`, HTTP 200/206 and expected content
type/title); quickstart checks for required families, epic coverage and identifier uniqueness

**Target Platform**: GitHub rendering of Markdown

**Project Type**: documentation / research spike

**Performance Goals**: N/A

**Constraints**: link only, never redistribute scans; rights stated as found, never upgraded

**Scale/Scope**: ~24 sources, 10 epics

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | PASS | This spike is the backbone of principle I: inventory + citation convention |
| II–VI, IX, X | N/A | No code |
| VII Quality gates | PASS | Existing checks unaffected |
| VIII Conventions | PASS | English, Conventional Commits, CHANGELOG |
| XI Documentation | PASS | New doc linked from README, CONTRIBUTING and the PR template |

Post-design re-check: PASS.

## Project Structure

### Documentation (this feature)

```text
specs/007-source-inventory/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/citation.md
└── tasks.md
```

### Source Code (repository root)

```text
docs/sources.md                      # the inventory (deliverable)
CONTRIBUTING.md                      # §4: cite sources with the convention
.github/pull_request_template.md     # principle I item points to docs/sources.md
README.md                            # link to docs/sources.md
CHANGELOG.md

specs/006-release-check/tasks.md     # tick T014
```

**Structure Decision**: one Markdown file; identifiers are stable forever (never renumbered; a
withdrawn source keeps its number, marked withdrawn).

## Complexity Tracking

None.
