# Feature Specification: Supply-chain quality gates

**Feature Branch**: `aps-5-supply-chain`

**Created**: 2026-12-10

**Status**: Draft

**Input**: Roadmap story APS-5: "As the maintainer, I want dependency checks in CI, so that
vulnerable or incompatible dependencies are caught early." Scope: automated checks of security
advisories, licences (allow-list compatible with MIT OR Apache-2.0), banned and duplicate
dependencies and dependency sources, run on every change and weekly; protection of `main` so that
it only changes through pull requests whose required checks pass; contributor documentation.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Vulnerable or incompatible dependencies are blocked (Priority: P1)

When a pull request adds or updates a dependency that has a known security advisory, an
incompatible licence, an unknown source or is explicitly banned, the maintainer sees a failing
check that names the dependency and the reason, before anything reaches `main`.

**Why this priority**: this is the core protection the story exists for; constitution VII
requires new dependencies to be licence-compatible.

**Independent Test**: on a throwaway branch, add a dependency with an incompatible licence (e.g. a
GPL-licensed crate) and observe the dependency check fail with the licence named; remove it and
observe the check pass.

**Acceptance Scenarios**:

1. **Given** a pull request whose dependency tree contains a crate with an open security
   advisory, **When** CI runs, **Then** the dependency check fails and reports the advisory
   identifier and the affected crate.
2. **Given** a dependency whose licence is not in the allow-list, **When** CI runs, **Then** the
   check fails and names the crate and its licence.
3. **Given** a dependency fetched from a source other than the official registry (e.g. an
   arbitrary git repository), **When** CI runs, **Then** the check fails.
4. **Given** several versions of the same crate in the tree, **When** CI runs, **Then** the
   duplicates are reported (as warnings) so they can be reduced.
5. **Given** today's dependency tree, **When** the check runs, **Then** it passes.

---

### User Story 2 - New advisories are caught without code changes (Priority: P2)

Security advisories are published continuously. Even when nobody pushes code, the maintainer is
alerted within a week when an existing dependency becomes vulnerable.

**Why this priority**: important for a long-lived project, but secondary to blocking new
problems at the door.

**Independent Test**: trigger the scheduled workflow manually and confirm it runs the dependency
check against `main`.

**Acceptance Scenarios**:

1. **Given** no activity on the repository, **When** a week passes, **Then** the dependency check
   runs on `main` and a failure is visible in the repository's Actions page and notifies the
   maintainer.
2. **Given** the scheduled run, **When** the maintainer wants to re-run it, **Then** it can be
   started manually.

---

### User Story 3 - `main` only changes through checked pull requests (Priority: P1)

Nobody — including the maintainer — can push directly to `main` or merge a pull request whose
required checks have not all passed on an up-to-date branch.

**Why this priority**: without it, every gate (format, lint, tests, layering, dependencies) is
advisory only.

**Independent Test**: attempt a direct push to `main` and observe it rejected; open a pull request
with a failing check and observe that merging is blocked.

**Acceptance Scenarios**:

1. **Given** branch protection on `main`, **When** someone pushes directly, **Then** the push is
   rejected.
2. **Given** a pull request, **When** any of the required checks — Format, Clippy, Test on Linux,
   macOS and Windows, MSRV, Layering, Dependencies — is missing or failing, **Then** it cannot be
   merged.
3. **Given** a pull request whose branch is behind `main`, **When** the maintainer tries to merge,
   **Then** they must update it first.
4. **Given** a solo maintainer, **When** all checks pass, **Then** the pull request can be merged
   without a second reviewer.

### Edge Cases

- An advisory with no fix available yet: the guide explains how to record a time-limited, justified
  exception in the configuration, reviewed in a pull request.
- A crate with a dual or compound licence (e.g. `MIT OR Apache-2.0`, `Unicode-3.0`): it passes when
  at least one acceptable reading is in the allow-list.
- Dependabot pull requests must pass the same checks and stay mergeable.
- An unmaintained (not vulnerable) crate advisory: reported, does not fail the build by default
  but must be tracked.
- The advisory database being temporarily unreachable: the job fails visibly rather than passing
  silently.
- Renaming or adding a CI job later: the required-checks list must be updated in the same change
  (documented).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: CI MUST run a dependency check on every pull request and every push to `main`
  covering: security advisories (RustSec database), licences, banned crates and duplicate
  versions, and dependency sources.
- **FR-002**: The check MUST fail on: any vulnerability advisory without a recorded exception;
  any licence outside the allow-list; any source other than the official crates.io registry; any
  explicitly banned crate.
- **FR-003**: The licence allow-list MUST contain only licences compatible with distributing the
  project under MIT OR Apache-2.0 (permissive licences such as MIT, Apache-2.0, BSD-2/3-Clause,
  ISC, Zlib, Unicode-3.0, and similar), and MUST be defined in one versioned configuration file.
- **FR-004**: Duplicate versions of a crate MUST be reported as warnings (not failures).
- **FR-005**: The dependency check MUST also run weekly on `main` and be startable manually.
- **FR-006**: `main` MUST be protected: changes only through pull requests; required checks Format,
  Clippy, Test (ubuntu-latest, macos-latest, windows-latest), MSRV, Layering and Dependencies; the
  branch must be up to date before merging; force pushes and deletion forbidden; rules apply to
  administrators too; no mandatory human approval (solo maintainer).
- **FR-007**: The protection settings MUST be reproducible from the repository (a documented,
  versioned script or command), not only configured by hand.
- **FR-008**: CONTRIBUTING MUST explain how to run the dependency check locally, how to add an
  exception (advisory or licence) with justification and expiry, and that adding a CI job requires
  updating the required checks.
- **FR-009**: Exceptions MUST each carry a reason; advisory exceptions SHOULD reference a
  tracking issue.

### Key Entities

- **Dependency policy**: allow-listed licences, banned crates, allowed sources, advisory
  exceptions (id, reason), duplicate handling.
- **Required check**: CI job name that must pass before merging to `main`.
- **Branch protection**: settings applied to `main` (required checks, strictness, admin
  enforcement, push restrictions).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of pull requests run the dependency check; the check adds less than 2 minutes to
  CI wall time.
- **SC-002**: A dependency with an incompatible licence, a vulnerability advisory or a non-registry
  source is rejected in 100% of test cases.
- **SC-003**: A newly published advisory affecting `main` is surfaced within 7 days without any
  push.
- **SC-004**: 0 direct pushes to `main` are possible; 0 pull requests can be merged with a failing
  or missing required check.
- **SC-005**: A contributor can run the same check locally with one documented command.

## Assumptions

- The project is public on GitHub, so branch protection is available on the free plan.
- The maintainer works alone: no mandatory review approval, but status checks are mandatory for
  everyone, administrators included.
- "Up to date before merging" is acceptable despite occasional extra CI runs.
- Weekly cadence (e.g. Monday morning UTC) is sufficient for advisories; Dependabot already opens
  update pull requests.
- Unmaintained-crate advisories warn rather than fail, to avoid blocking on upstream inactivity.
- The required-check names are the current CI job names; renaming jobs is a breaking change for
  protection and must be done together.
