# Feature Specification: Homebrew tap and Linux packages

**Feature Branch**: `aps-92-packages`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-92 (epic APS-90): "As a macOS or Linux user, I want to install apollosim
with my package manager, so that updates are easy." Acceptance: a Homebrew tap formula is updated
automatically on release; `.deb` and `.rpm` packages are attached to each release.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Linux packages (Priority: P1)

A Debian/Ubuntu or Fedora/openSUSE user downloads the `.deb` or `.rpm` of a release for x86_64 or
ARM64 and installs it: `apollosim` is on the path, its documentation and licences installed.

**Independent Test**: build both packages from a release binary; install the `.deb`, unpack the
`.rpm`; `apollosim --version` prints the release's version.

**Acceptance Scenarios**:

1. **Given** a release tag, **When** the release workflow runs, **Then** four packages (`.deb` and
   `.rpm`, x86_64 and ARM64) are attached with their checksums and smoke-tested.

### User Story 2 - Homebrew (Priority: P2)

A macOS or Linux user runs `brew install jjmartres/tap/apollosim` and gets the release's
pre-built binary; each release updates the formula.

**Independent Test**: render the formula for a version from checksum files; it is valid Ruby,
names the four archives (macOS and Linux, Intel and ARM) with their checksums, and passes
Homebrew's style check.

**Acceptance Scenarios**:

1. **Given** a release with the tap token set, **When** the archives are smoke-tested, **Then** the
   formula in the tap is replaced by one for the new version.
2. **Given** no token, **Then** the step is skipped with a notice and the release succeeds.
3. **Given** a pre-release, **Then** the tap is left alone: it follows stable releases only.

### Edge Cases

- A pre-release version such as `0.1.0-rc.1` becomes `0.1.0~rc.1` in Debian's version order and
  a valid RPM version.

## Requirements *(mandatory)*

- **FR-001**: Each release MUST attach `.deb` and `.rpm` packages for Linux x86_64 and ARM64, with
  SHA-256 checksums, built from the same binaries as the archives.
- **FR-002**: The packages MUST be smoke-tested before the release completes.
- **FR-003**: The Homebrew formula MUST be generated from the release's checksums and pushed to
  the tap on stable releases when the token is set.
- **FR-004**: The formula generation MUST be checked on every pull request.

## Success Criteria *(mandatory)*

- **SC-001**: After a stable release, installing takes one package-manager command.
- **SC-002**: A broken formula template or package metadata fails the pull request.

## Assumptions

- The tap repository (`jjmartres/homebrew-tap`) and its token are created by the maintainer;
  this story publishes nothing.
