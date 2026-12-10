# Feature Specification: Vulnerability scanning and automated security updates

**Feature Branch**: `aps-101-vuln-scanning`

**Created**: 2026-12-10

**Status**: Draft

**Input**: New roadmap story APS-101 (epic APS-1, follow-up of APS-5): "As the maintainer, I want
the repository scanned for vulnerabilities, leaked secrets and misconfigurations, and vulnerable
dependencies fixed automatically, so that security issues surface in GitHub's Security tab and get
patched without manual watch." Scope: Trivy filesystem scan with results in code scanning,
third-party CI actions pinned by commit, Dependabot alerts and security updates enabled
reproducibly, a better Dependabot configuration, the new check required on `main`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Security findings are visible and block risky changes (Priority: P1)

When a pull request introduces a high or critical vulnerability, a leaked secret or a dangerous
misconfiguration, a scan fails the pull request and the finding appears, with its location, in
the repository's Security tab. The same scan runs on `main` and weekly so that new findings on
unchanged code also surface.

**Why this priority**: it widens the APS-5 dependency check to secrets and configuration and
gives a single place to review findings.

**Independent Test**: on a throwaway branch, commit a fake but well-formed credential (e.g. an
AWS-style access key) and observe the scan fail and the finding appear in code scanning; remove it
and observe the scan pass.

**Acceptance Scenarios**:

1. **Given** today's repository, **When** the scan runs, **Then** it passes with no high or
   critical finding.
2. **Given** a pull request adding a secret-like string, **When** CI runs, **Then** the scan check
   fails and names the file and line.
3. **Given** any scan run (pull request, `main`, weekly, manual), **When** it completes, **Then**
   its findings are uploaded to the Security tab, including lower-severity ones for information.
4. **Given** branch protection, **When** the scan check fails or is missing, **Then** the pull
   request cannot be merged.

---

### User Story 2 - Vulnerable dependencies are patched automatically (Priority: P1)

When a dependency (Rust crate or CI action) used by the project gets a security advisory, GitHub
alerts the maintainer and opens a pull request that upgrades it, which goes through the same
checks as any other change.

**Why this priority**: closes the loop opened by APS-5: detection without a fix path means manual
watch.

**Independent Test**: read the repository security settings back from the API and confirm
vulnerability alerts and automated security updates are enabled.

**Acceptance Scenarios**:

1. **Given** the repository, **When** its security settings are read, **Then** vulnerability
   alerts and automated security fixes are enabled.
2. **Given** those settings, **When** they are lost or changed, **Then** one documented command
   restores them.

---

### User Story 3 - Routine dependency updates are low-noise and conventional (Priority: P2)

Weekly version updates arrive as a small number of grouped pull requests whose titles follow the
project's commit conventions and carry labels, so they pass review quickly and keep the history
readable.

**Why this priority**: quality of life; existing updates already work.

**Independent Test**: inspect the update configuration and the next update pull requests.

**Acceptance Scenarios**:

1. **Given** several minor or patch updates in the same week, **When** updates run, **Then** they
   arrive as one pull request per ecosystem (Rust crates, CI actions), majors separately.
2. **Given** an update pull request, **When** it is opened, **Then** its title starts with
   `build(deps):` for crates or `ci(deps):` for actions and it carries a `dependencies` label.

---

### User Story 4 - CI actions cannot be swapped under our feet (Priority: P2)

Third-party CI actions are referenced by an immutable commit identifier (with the human-readable
version as a comment), so a compromised or moved tag upstream cannot change what runs in CI;
update pull requests keep these references current.

**Why this priority**: tag hijacking of popular actions is a known supply-chain attack vector.

**Independent Test**: list every `uses:` line of the workflows; all third-party actions reference
a 40-character commit identifier.

**Acceptance Scenarios**:

1. **Given** the workflows, **When** they are inspected, **Then** every third-party action is
   pinned to a full commit identifier with its version in a comment.
2. **Given** a new version of a pinned action, **When** update automation runs, **Then** it
   proposes the new commit identifier and version comment.

### Edge Cases

- A false-positive secret (e.g. a test fixture): documented ignore mechanism with justification,
  reviewed in a pull request.
- A vulnerability with no fixed version: the scan only fails on vulnerabilities that have a fix,
  others are reported in the Security tab.
- Uploading results is not possible for pull requests from forks (no write token): the scan still
  runs and fails on findings; only the upload is skipped.
- The vulnerability database being unreachable: the job fails visibly rather than passing.
- Adding the scan to the required checks must happen after it exists on `main`, otherwise every
  merge is blocked.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: CI MUST scan the repository files for known vulnerabilities in dependencies, secrets
  and misconfigurations on every pull request, every push to `main`, weekly and on demand.
- **FR-002**: The scan MUST fail on findings of severity HIGH or CRITICAL (vulnerabilities only
  when a fixed version exists), and report all severities to the Security tab (code scanning).
- **FR-003**: The scan check MUST be added to the required checks of `main` (protection script),
  re-applied after merge.
- **FR-004**: Vulnerability alerts and automated security updates MUST be enabled, through a
  versioned, idempotent script that also reads the settings back.
- **FR-005**: The dependency update configuration MUST group minor and patch updates per ecosystem,
  use the `build(deps)` / `ci(deps)` title prefixes and the `dependencies` label.
- **FR-006**: Every third-party action in the workflows MUST be pinned to a full commit identifier
  with a version comment; first-party `actions/*` included.
- **FR-007**: Ignored findings MUST be recorded in a versioned ignore file, each with a reason.
- **FR-008**: The roadmap MUST list APS-101 under epic APS-1; CONTRIBUTING MUST document the scan,
  the ignore process and the security settings script; CHANGELOG updated.
- **FR-009**: The APS-5 task list MUST record that branch protection was applied (T013).

### Key Entities

- **Finding**: type (vulnerability, secret, misconfiguration), severity, location, fix available.
- **Ignore entry**: finding identifier, reason.
- **Security setting**: vulnerability alerts, automated security fixes (on/off).
- **Pinned action**: action name, commit identifier, version comment.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of pull requests are scanned; the scan adds less than 2 minutes to CI.
- **SC-002**: A planted secret-like string is detected in 100% of test runs and blocks the merge.
- **SC-003**: Findings appear in the Security tab within one CI run.
- **SC-004**: Vulnerability alerts and automated security updates read back as enabled.
- **SC-005**: 100% of third-party action references in the workflows are pinned to commits.
- **SC-006**: Weekly update pull requests drop to at most one minor/patch pull request per
  ecosystem.

## Assumptions

- The repository is public: code scanning, Dependabot alerts and security updates are free.
- Secret scanning and push protection are already enabled on the repository (checked).
- Trivy is the scanner (user request); it complements, not replaces, the cargo-deny check.
- The fail threshold is HIGH and CRITICAL; MEDIUM and LOW are informational.
- The new story key is APS-101 because the APS-1 block (APS-2…APS-9) is full; Jira keys are
  sequential and need not match the epic number.
