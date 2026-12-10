# Feature Specification: Code coverage gate above 90%

**Feature Branch**: `aps-8-coverage-gate`

**Created**: 2026-12-10

**Status**: Draft

**Input**: Roadmap story APS-8: "As the maintainer, I want CI to measure code coverage and fail
below 90%, so that the constitution's coverage principle (X) is enforced rather than hoped for."
Acceptance criteria: CI measures line coverage of the workspace and fails at or below 90%; summary
on each pull request and a downloadable report; explicit, minimal, justified exclusions; README
badge; local instructions in CONTRIBUTING; coverage check required on `main`. Measure first; add
tests or justified exclusions; never lower the threshold.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Coverage below the threshold blocks the merge (Priority: P1)

When a pull request adds code without tests and the workspace line coverage drops to 90% or less,
the coverage check fails and the pull request cannot be merged.

**Why this priority**: it is what turns principle X into a gate.

**Independent Test**: on a throwaway branch, add an untested public function large enough to drop
coverage under 90% and observe the check fail; remove it and observe it pass.

**Acceptance Scenarios**:

1. **Given** the workspace after this story, **When** coverage is measured, **Then** line coverage
   is above 90% and the check passes.
2. **Given** a change dropping line coverage to 90% or below, **When** CI runs, **Then** the
   coverage check fails and states the measured percentage and the threshold.
3. **Given** branch protection, **When** the coverage check fails or is missing, **Then** the pull
   request cannot be merged.

---

### User Story 2 - Coverage is visible on every pull request and on the front page (Priority: P2)

The maintainer sees, for each pull request, a per-file coverage summary on the run page and can
download the detailed report; visitors see the current coverage of `main` as a badge in the README.

**Why this priority**: visibility helps write the missing tests, but the gate alone already
enforces the rule.

**Independent Test**: open a pull request's run page and find the summary table and the report
artifact; open the README and see the badge with the latest `main` percentage.

**Acceptance Scenarios**:

1. **Given** a pull request run, **When** it completes, **Then** its summary shows total and
   per-file line coverage, and a machine-readable report (lcov) is attached to the run.
2. **Given** a push to `main`, **When** coverage is measured, **Then** the README badge shows the
   new percentage, colour-coded, without relying on an external account or service.

---

### User Story 3 - Contributors measure coverage locally and exclusions are honest (Priority: P2)

A contributor runs one documented command to get the same figure as CI, with an HTML report to find
uncovered lines. Code that cannot reasonably be unit-tested (terminal event loop, interactive
preview) is excluded explicitly, with the reason next to it, and kept as small as possible.

**Why this priority**: the gate is only fair if contributors can reproduce it and if exclusions
cannot hide untested logic.

**Independent Test**: follow CONTRIBUTING to run coverage locally and compare with CI; list every
exclusion in the code and check each has a justification.

**Acceptance Scenarios**:

1. **Given** CONTRIBUTING, **When** a contributor runs the documented command, **Then** they get the
   same total as CI (± 0.5 point) and an HTML report.
2. **Given** an exclusion, **When** it is read, **Then** a comment explains why it cannot be tested
   and the excluded code contains no logic that could be extracted and tested.

### Edge Cases

- Examples (`mockup`) are preview tools, not product code: they stay outside the measurement;
  binaries count, and only terminal set-up that needs a real terminal may be excluded.
- Platform differences: the measured figure is the Linux one; tests still run on all three OSes in
  the existing jobs.
- Threshold semantics: exactly 90.0% fails ("above 90%").
- Fork pull requests: the badge is only updated from `main`, never from pull requests.
- Lowering the threshold requires a constitution amendment (principle X), not a CI edit.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: CI MUST measure line coverage of the whole workspace (all crates, unit tests, doc
  tests where supported, examples' tests) on every pull request and push to `main`.
- **FR-002**: The check MUST fail when line coverage is ≤ 90%; the threshold is defined in one
  place and references constitution principle X.
- **FR-003**: Each run MUST publish a summary (total + per file) on the run page and attach an lcov
  report as a downloadable artifact.
- **FR-004**: A coverage badge in the README MUST reflect `main`, be updated automatically on each
  push to `main`, and not depend on an external account or token.
- **FR-005**: Exclusions MUST be explicit in code, minimal (only terminal I/O and interactive event
  loops), and each MUST carry a justification comment; CONTRIBUTING lists the rule.
- **FR-006**: Testable logic currently untested in the binary (event loop, key handling) and the
  theme MUST be covered by new tests rather than excluded.
- **FR-007**: CONTRIBUTING MUST document how to install the tool and run coverage locally (summary
  and HTML report).
- **FR-008**: The coverage check MUST be added to the required checks of `main` (protection
  script), applied after merge.
- **FR-009**: The APS-101 task list MUST record that the repository security settings and the
  protection were applied (T016).

### Key Entities

- **Coverage measurement**: total line %, per-file line %, threshold, pass/fail.
- **Exclusion**: code region, justification.
- **Badge**: percentage, colour, last update (from `main`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Workspace line coverage is above 90% at merge.
- **SC-002**: A change dropping coverage to ≤ 90% is rejected in 100% of cases.
- **SC-003**: The coverage job adds less than 3 minutes to CI.
- **SC-004**: Local and CI totals differ by at most 0.5 point.
- **SC-005**: 100% of exclusions carry a justification; excluded lines are under 5% of the
  workspace.

## Assumptions

- Line coverage (not region or branch) is the metric, as stated in the roadmap.
- `cargo-llvm-cov` is the measuring tool, as named in the roadmap story.
- The badge can be produced by the workflow and stored outside the protected `main` branch (e.g. a
  dedicated unprotected branch), since `main` only accepts pull requests.
- The existing tests are kept; the splash rendering, theme and placeholder tests already exist.
