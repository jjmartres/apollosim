# Implementation Plan: Contribution guide and spec-driven workflow documentation

**Branch**: `aps-3-contributing` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-contribution-guide/spec.md`

## Summary

Document the path from a roadmap story to a merged pull request. Deliverables are documentation
and repository metadata only: a root `CONTRIBUTING.md`, GitHub issue forms (Story, Bug) with blank
issues disabled, a pull request template carrying a constitution checklist (I–XI), README links,
a roadmap fix for branch naming, and a CHANGELOG entry. Decisions are recorded in
[research.md](research.md); the required content of each file is specified in
[contracts/](contracts/).

## Technical Context

**Language/Version**: Markdown (GitHub Flavored), YAML (GitHub issue forms schema)

**Primary Dependencies**: none (GitHub renders issue forms and PR templates natively)

**Storage**: N/A — files in the repository

**Testing**: YAML parse check of issue forms, relative-link check, assistant-name grep, CI
unchanged and green (see [quickstart.md](quickstart.md))

**Target Platform**: GitHub web UI; commands in the guide run in a POSIX shell on Linux, macOS and
Windows (Git Bash)

**Project Type**: documentation / repository process

**Performance Goals**: N/A

**Constraints**: English only; no AI assistant names or attribution; must not contradict the
constitution, which remains the source of truth

**Scale/Scope**: 1 guide (~250 lines), 3 issue-form files, 1 PR template, 3 small edits

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Applies | Status |
| --- | --- | --- |
| I. Historical Fidelity | No (process docs) | N/A |
| II. Layered Architecture | No code | N/A |
| III. Deterministic Simulation | No code | N/A |
| IV. Test-First | Partially — validation checks defined before writing (quickstart) | ✅ |
| V. Performance Budget | No code | N/A |
| VI. Accessibility & Theming | Docs use text, not colour, for meaning | ✅ |
| VII. Quality Gates | CI must stay green; gates documented in the guide | ✅ |
| VIII. Conventions | English, Conventional Commits, changelog entry | ✅ |
| IX. Portability | Guide commands valid on Linux, macOS, Windows (Git Bash) | ✅ |
| X. Code Coverage | No code; target documented | N/A |
| XI. Documentation | This story *is* documentation; website not yet built (APS-9) | ✅ |

**Result**: PASS — no violations. Post-design re-check: PASS (no change).

## Project Structure

### Documentation (this feature)

```text
specs/003-contribution-guide/
├── spec.md
├── plan.md              # This file
├── research.md          # Decisions
├── data-model.md        # Story / working copy / spec folder / PR lifecycle
├── quickstart.md        # Validation guide
├── contracts/
│   ├── contributing.md       # Required sections of CONTRIBUTING.md
│   ├── issue-forms.md        # Required fields of the Story and Bug forms
│   └── pull-request.md       # Required content of the PR template
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks output
```

### Source Code (repository root)

```text
CONTRIBUTING.md                         # new
README.md                               # edit: Contributing section + links
CHANGELOG.md                            # edit: [Unreleased] entry
docs/roadmap.md                         # edit: APS-3 branch naming
.github/
├── ISSUE_TEMPLATE/
│   ├── config.yml                      # new: blank issues disabled, roadmap link
│   ├── story.yml                       # new: Story issue form
│   └── bug.yml                         # new: Bug issue form
└── pull_request_template.md            # new
```

**Structure Decision**: repository-root documentation plus `.github/` metadata; no crate or source
change.

## Complexity Tracking

No violations to justify.
