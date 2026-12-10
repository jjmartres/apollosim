# Feature Specification: Verify the release pipeline end to end

**Feature Branch**: `aps-6-release-check`

**Created**: 2026-12-10

**Status**: Draft

**Input**: Roadmap story APS-6: "As a user, I want downloadable binaries for my platform, so that I
can run apollosim without a Rust toolchain." Acceptance criteria: a `v0.1.0-rc.1` tag creates a
GitHub pre-release with archives for the five targets, each with a SHA-256 checksum; each archive's
binary starts on its platform (smoke-tested on CI runners); release notes come from the matching
`CHANGELOG.md` section.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Download a working binary for my platform (Priority: P1)

A user opens the releases page, downloads the archive for their platform (Linux x86_64 or ARM64,
macOS Intel or Apple Silicon, Windows x86_64), checks it against its checksum, extracts it and runs
`apollosim`, without installing Rust.

**Why this priority**: it is the story's purpose; a release whose binaries do not start is worse
than no release.

**Independent Test**: after pushing `v0.1.0-rc.1`, the release has 5 archives and 5 checksum files,
and an automated job on each platform downloads its archive, verifies the checksum and runs the
binary.

**Acceptance Scenarios**:

1. **Given** the tag `v0.1.0-rc.1` pushed on `main`, **When** the release workflow finishes, **Then**
   a release marked *pre-release* exists with one archive and one SHA-256 file per target.
2. **Given** each target, **When** its archive is downloaded from the release on a machine of that
   platform, **Then** the checksum matches and `apollosim --version` prints `apollosim 0.1.0-rc.1`
   and exits 0.
3. **Given** a target whose build or smoke test fails, **When** the workflow ends, **Then** the run is
   marked failed and names the target.

---

### User Story 2 - Release notes match the changelog (Priority: P1)

The release description is the `CHANGELOG.md` section of that version, so users see what changed.

**Why this priority**: the acceptance criteria require it and it is the only human-readable part of
the release.

**Independent Test**: compare the release body with the `[0.1.0-rc.1]` section of `CHANGELOG.md`.

**Acceptance Scenarios**:

1. **Given** a `## [0.1.0-rc.1]` section, **When** the release is created, **Then** its notes are that
   section's content.
2. **Given** a tag with no matching section, **When** the workflow runs, **Then** it stops before
   building anything, with a message naming the missing section.

---

### User Story 3 - Inconsistent tags are rejected early (Priority: P2)

A maintainer who tags a version that does not match the workspace version, or a commit that is not
on `main`, gets an immediate failure instead of a half-published release.

**Why this priority**: prevents broken or mislabelled releases; the happy path works without it.

**Independent Test**: run the pre-flight check locally with a mismatching tag and with the right one.

**Acceptance Scenarios**:

1. **Given** tag `v0.1.0-rc.2` while the workspace version is `0.1.0-rc.1`, **When** the pre-flight
   runs, **Then** it fails stating both values and no release is created.
2. **Given** a tagged commit not contained in `main`, **When** the release workflow runs, **Then** it
   refuses to publish.

### Edge Cases

- The binary is a full-screen interactive program: the smoke test must not need a terminal, hence a
  non-interactive `--version` (and `--help`); an unknown argument prints usage and exits with
  status 2 without touching the terminal.
- macOS Intel: the binary must be tested on an Intel machine, not only cross-built.
- Re-pushing a tag after a failed run: the maintainer deletes the release and tag, fixes, re-tags
  (documented in CONTRIBUTING).
- The rc release stays published as a pre-release; it is not the "latest" release.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Pushing a tag `vX.Y.Z[-pre]` MUST create a GitHub release, marked pre-release when the
  tag has a pre-release suffix.
- **FR-002**: The release MUST carry one archive per target (5 targets) containing the binary,
  README, licences and changelog, each with a SHA-256 checksum file.
- **FR-003**: For each target, an automated job on that platform MUST download the archive from the
  release, verify the checksum and run `apollosim --version`, expecting the tag's version.
- **FR-004**: `apollosim --version` / `-V` MUST print `apollosim <version>`; `--help` / `-h` MUST
  print usage; both exit 0 without entering the interactive screen. Any other argument MUST print
  usage to stderr and exit 2. No argument keeps today's behaviour.
- **FR-005**: Before building, a pre-flight MUST check that the tag equals `v` + workspace version,
  that `CHANGELOG.md` has a section for that version, and that the tagged commit is on `main`.
- **FR-006**: Release notes MUST be the matching `CHANGELOG.md` section.
- **FR-007**: This change MUST prepare `0.1.0-rc.1` (workspace version and changelog section, per the
  documented release steps); the tag is pushed after merge.
- **FR-008**: CONTRIBUTING's release section MUST describe the pre-flight, the smoke tests and how to
  retry a failed release.
- **FR-009**: The APS-8 task list MUST record that the badge and protection were verified (T018).

### Key Entities

- **Release**: tag, version, pre-release flag, notes, assets.
- **Asset**: target, archive, checksum file.
- **Target**: triple, platform runner used to build and to smoke-test.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `v0.1.0-rc.1` produces 5 archives + 5 checksums on a pre-release.
- **SC-002**: 5 of 5 smoke tests pass on their native platform.
- **SC-003**: A mismatching tag fails in under 1 minute, before any build.
- **SC-004**: The whole release workflow completes in under 20 minutes.

## Assumptions

- The five targets are those already in the release workflow.
- GitHub-hosted runners cover all five platforms natively, including an Intel macOS runner.
- The `v0.1.0-rc.1` release is kept as a visible pre-release (it is a real test artifact).
- `--version` is the minimal start-up check; launching the full-screen UI is covered by the unit
  tests of the splash loop.
