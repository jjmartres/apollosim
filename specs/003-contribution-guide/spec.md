# Feature Specification: Contribution guide and spec-driven workflow documentation

**Feature Branch**: `aps-3-contributing`

**Created**: 2026-12-10

**Status**: Draft

**Input**: Roadmap story APS-3: "As a contributor, I want a documented workflow from a roadmap
story to a merged pull request, so that I can contribute without guesswork." Scope: contribution
guide (one story = one worktree, branch naming, spec-driven command sequence, commit conventions,
quality gates, documentation and website rule, changelog and release process), issue and pull
request templates with a constitution checklist, README links, and a roadmap fix for branch naming.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Take a roadmap story to a merged pull request (Priority: P1)

A contributor picks a story from the roadmap (e.g. APS-12) and follows a single written guide that
tells them, in order: how to create the isolated working copy and branch for that story, which
specification steps to run and where their outputs live, how to name commits, which checks must
pass locally and in CI, what documentation and website pages to update, and how the pull request
gets reviewed and merged.

**Why this priority**: without this, every contribution depends on tribal knowledge; it is the
core value of the story.

**Independent Test**: a person who has never contributed follows only the guide to deliver a
trivial story (e.g. a typo fix tied to a story key) and reaches an open pull request with green
checks without asking any question.

**Acceptance Scenarios**:

1. **Given** a roadmap story `APS-n`, **When** the contributor follows the guide, **Then** they
   create a dedicated working copy on a branch named `aps-<n>-<slug>` from the latest `main`.
2. **Given** the working copy, **When** they follow the specification steps, **Then** the guide
   lists the sequence specify → clarify (optional) → plan → tasks → implement, and states that the
   specification folder is numbered after the story (`specs/<nnn>-<slug>`, e.g. APS-3 →
   `specs/003-...`).
3. **Given** finished work, **When** they commit, **Then** the guide shows the Conventional
   Commits format, the `Refs: APS-n` trailer, and states that commits carry the author's own
   identity and no tool attribution trailers.
4. **Given** a pull request is merged, **When** the contributor cleans up, **Then** the guide
   explains how to remove the working copy and branch without losing git-ignored local files.

---

### User Story 2 - Open issues and pull requests with the right information (Priority: P2)

A contributor or user opens a new issue (proposed story or bug report) or a pull request, and the
forms guide them to provide the information maintainers need, including a checklist of the
constitution principles for pull requests.

**Why this priority**: structured inputs make review faster and enforce the constitution at the
point of change, but the guide alone already enables contribution.

**Independent Test**: open a new issue and a new pull request on the repository and verify the
templates appear with every required field and checklist item.

**Acceptance Scenarios**:

1. **Given** the repository's "new issue" page, **When** a user chooses a template, **Then** they
   can pick "Story" (user story, acceptance criteria, epic, story points) or "Bug" (steps to
   reproduce, expected vs actual, platform, terminal, version).
2. **Given** a new pull request, **When** it is opened, **Then** its description is pre-filled with
   the story key, a summary, and a checklist covering each constitution principle (I–XI) plus the
   quality gates, changelog, documentation and website updates.

---

### User Story 3 - Find the contribution guide and roadmap from the front page (Priority: P3)

A visitor lands on the README and can reach the roadmap and the contribution guide in one click.

**Why this priority**: discoverability; low effort, depends on the guide existing.

**Independent Test**: from the README, follow the links to the roadmap and the guide.

**Acceptance Scenarios**:

1. **Given** the README, **When** a visitor reads the status or contributing section, **Then** it
   links to `docs/roadmap.md` and to the contribution guide.

---

### Edge Cases

- A change that is not tied to an existing roadmap story (e.g. a dependency update or a typo):
  the guide states when a new story must be added to the roadmap first and when a small
  maintenance change may reference no story.
- A story already in progress (working copy or branch exists): the guide explains how to resume
  instead of creating a duplicate.
- Coverage gate not yet enforced (before APS-8): the guide states the >90% target and that the CI
  gate arrives with APS-8.
- A contributor on Windows: every command in the guide works in a POSIX shell available on all
  three platforms, or a platform alternative is given.
- Git-ignored local files (e.g. agent or tool state) needed in a working copy: the guide explains
  that they must be copied in, and saved before the working copy is deleted.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The repository MUST provide a contribution guide at its root covering, in order:
  prerequisites, picking a story, creating the working copy and branch, the specification
  sequence, commit conventions, quality gates, documentation and website updates, changelog,
  pull request and review, merge and cleanup, and the release process.
- **FR-002**: The guide MUST state the rule "one user story = one working copy (git worktree) and
  one branch", the branch naming `aps-<n>-<slug>`, and that `main` only changes through pull
  requests with green CI.
- **FR-003**: The guide MUST describe the specification sequence (specify, clarify, plan, tasks,
  implement), what each step produces, and the `specs/<nnn>-<slug>` numbering aligned with the
  story key.
- **FR-004**: The guide MUST define commit conventions: Conventional Commits types used by the
  project, a `Refs: APS-n` trailer, English only, author's own identity, no tool or assistant
  attribution trailers.
- **FR-005**: The guide MUST list the quality gates and the exact commands to run them locally:
  formatting, linting with warnings as errors, tests, minimum supported toolchain 1.89, tests on
  Windows, macOS and Linux in CI, and the >90% coverage target (enforced once APS-8 lands).
- **FR-006**: The guide MUST state constitution principle XI: documentation and the project
  website are updated in the same pull request as the user-visible change.
- **FR-007**: The guide MUST describe the changelog rule (Keep a Changelog, `[Unreleased]`
  section) and the release process (SemVer, `v*` tag on `main`, automated binaries and release
  notes from the changelog).
- **FR-008**: The repository MUST provide two issue templates — "Story" and "Bug" — and disable
  or redirect blank issues to these templates.
- **FR-009**: The repository MUST provide a pull request template containing the story key, a
  summary, and a checklist with one item per constitution principle (I–XI) plus quality gates,
  changelog, documentation and website.
- **FR-010**: The README MUST link to the roadmap and to the contribution guide.
- **FR-011**: The roadmap MUST be corrected so APS-3 references the `aps-<n>-<slug>` branch
  naming instead of `NNN-short-name`.
- **FR-012**: No contribution document, template or commit produced by this story may mention any
  AI assistant or tool attribution.
- **FR-013**: All content MUST be in English and consistent with the constitution (no rule in the
  guide may contradict it; the guide links to the constitution as the source of truth).

### Key Entities

- **Story**: a roadmap item `APS-n` with user story, acceptance criteria, epic and points; the unit
  of work, of working copy and of pull request.
- **Working copy**: a git worktree dedicated to one story, on branch `aps-<n>-<slug>`.
- **Specification folder**: `specs/<nnn>-<slug>` holding spec, plan and tasks for one story.
- **Pull request**: the only way a story lands on `main`; carries the constitution checklist.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A first-time contributor reaches an open pull request with green checks for a
  trivial story using only the guide, in under 30 minutes and without asking a question.
- **SC-002**: 100% of the constitution principles (I–XI) appear in the pull request checklist.
- **SC-003**: Every command shown in the guide runs successfully as written on Linux, macOS and
  Windows (or has a documented platform alternative).
- **SC-004**: From the README, the roadmap and the contribution guide are each reachable in one
  click.
- **SC-005**: Zero occurrences of AI assistant names or attribution trailers in the files added or
  changed by this story.

## Assumptions

- Contributors use GitHub (issues, pull requests, Actions) and have git ≥ 2.5 (worktree support).
- The issue tracker is GitHub Issues; the roadmap file remains the source of truth for stories
  (no external Jira instance).
- Small maintenance changes (dependency bumps, typo fixes, CI tweaks) may be merged without a
  roadmap story, using the `chore`/`ci`/`docs` commit types; anything user-visible needs a story.
- Working copies live next to the repository in `../apollosim.worktrees/`; this location is a
  recommendation, not a requirement.
- The coverage gate and the website do not exist yet (APS-8, APS-9); the guide refers to them as
  upcoming and is updated by those stories.
- A code of conduct and security policy are out of scope for this story.
