# Feature Specification: Publish to crates.io and cargo-binstall

**Feature Branch**: `aps-91-crates-io`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-91 (epic APS-90): "As a Rust user, I want `cargo install apollosim` and
`cargo binstall apollosim`, so that I can install it in one command." Acceptance: crates are
published by the release workflow; binstall metadata points at the GitHub release assets.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install in one command (Priority: P1)

Once a release is out, a Rust user runs `cargo install apollosim` (built from crates.io) or
`cargo binstall apollosim` (the release's pre-built archive, no compilation)
and gets the same `apollosim` as the release archives.

**Independent Test**: package every published crate on each pull request; check that the
binstall address of each target names an archive the release workflow uploads.

**Acceptance Scenarios**:

1. **Given** a release tag, **When** the release workflow has built and smoke-tested the
   archives, **Then** it publishes the computer, simulation, interface and application crates,
   in that order.
2. **Given** no publishing token in the repository, **When** a release runs, **Then** publishing
   is skipped with a notice and the release still succeeds.
3. **Given** a released version, **When** binstall resolves it for any of the five targets,
   **Then** the address is that of the archive attached to the release.

### Edge Cases

- The rope crate has no code yet: it is not published.
- A pre-release tag publishes a pre-release version, which `cargo install` takes only when asked.

## Requirements *(mandatory)*

- **FR-001**: The release workflow MUST publish the four crates after the smoke tests pass.
- **FR-002**: Without the token, publishing MUST be skipped, visibly, without failing.
- **FR-003**: The application MUST carry binstall metadata matching the release archive names.
- **FR-004**: Every pull request MUST check that the crates package and build from their
  packaged sources.
- **FR-005**: The README and the contributing guide MUST describe the installation and the
  token.

## Success Criteria *(mandatory)*

- **SC-001**: After a release, installing takes one command on every supported platform.
- **SC-002**: A packaging regression fails the pull request that introduces it.

## Assumptions

- This story publishes nothing itself: the first publication happens at the next release tag,
  decided by the maintainer, after adding the crates.io token as a repository secret.
