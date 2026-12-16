# Feature Specification: Demo recordings

**Feature Branch**: `aps-93-demo`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-93 (epic APS-90): "As a visitor, I want an animated demo in the README, so
that I understand the project in seconds." Acceptance: a reproducible script (for example VHS or
asciinema) records a short landing, regenerated in CI on release.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See a landing in seconds (Priority: P1)

A visitor opens the README or the website and sees, in under a minute of animation, the
simulator: the mission select screen with a saved flight, the flight resumed in the P64 approach,
the computer landing the LM at ten times real time, and the debrief against Apollo 11.

**Independent Test**: run the demo script on a clean machine with the pinned tools: it writes the
animation; running it twice gives the same flight (the inputs are recorded, the simulation
deterministic).

**Acceptance Scenarios**:

1. **Given** the repository, **When** the demo script runs, **Then** it records the landing to
   `assets/demo.gif`.
2. **Given** a release tag, **When** the release workflow runs, **Then** the animation is
   regenerated from the tagged sources and attached to the release.

### Edge Cases

- The demo never touches the user's own settings or saved flight: it uses a scratch folder.

## Requirements *(mandatory)*

- **FR-001**: The demo flight MUST be produced by the project's own code, deterministically.
- **FR-002**: One script MUST build the program and record the animation.
- **FR-003**: The release workflow MUST regenerate it with pinned, checksummed tools.
- **FR-004**: The README and the website MUST show it.

## Success Criteria *(mandatory)*

- **SC-001**: The animation lasts under one minute and shows a landing and the debrief.
- **SC-002**: It weighs under 8 MB, so the README loads quickly.

## Assumptions

- The animation is committed once, and a fresh one is attached to each release; the committed one
  is refreshed by hand when the screens change.
