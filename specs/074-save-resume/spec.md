# Feature Specification: Save and resume

**Feature Branch**: `aps-74-save-resume`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-74 (epic APS-70): "As a player, I want to save a flight and resume it later,
so that I can practise a specific phase." Acceptance: snapshots capture the full simulation and
AGC state; loading restores it exactly.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Save a flight and resume it exactly (Priority: P1)

In flight, `w` saves the flight (one slot, overwritten each time). On the mission select screen,
the options show the saved flight's ground elapsed time, and `l` resumes it: the same world and
computer, step for step, the player back at the controls.

**Why this priority**: it is the whole story.

**Independent Test**: fly with PRO answers, a redesignation and P66 clicks; save; resume; the
state is identical to the bit, and both flights stay identical when flown on together.

**Acceptance Scenarios**:

1. **Given** a flight saved at some GET, **When** it is resumed, **Then** position, velocity,
   attitude, masses, the computer's display and program, the event log and the trace equal those
   of the flight when it was saved.
2. **Given** a resumed flight, **When** it is saved again later, **Then** resuming that save
   reproduces the whole flight from the start.
3. **Given** no saved flight, a damaged file or one from an unknown version, **When** `l` is
   pressed, **Then** a one-line message says why and nothing else changes.

### Edge Cases

- Saving during a replay saves the replayed flight.
- Saving with no settings folder (HOME or APPDATA unset): a one-line message.
- A saved flight of 20 minutes resumes within a few seconds.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A save MUST hold everything needed to rebuild the flight exactly: options, seed,
  inputs by step and the number of steps flown, in a versioned text file next to the settings.
- **FR-002**: Resuming MUST restore the simulation and computer state exactly.
- **FR-003**: Reading a missing, damaged or unknown-version file MUST give a one-line message,
  never a crash.
- **FR-004**: `w` saves in flight; `l` resumes from the mission select screen, which shows the
  saved flight's GET; the help lists both.

### Key Entities

- **Saved flight**: format version, options, seed, steps flown, the keys and control changes
  with their steps.

## Success Criteria *(mandatory)*

- **SC-001**: A resumed flight matches the saved one exactly at every compared quantity.
- **SC-002**: A 20-minute flight resumes in under 5 seconds.
- **SC-003**: Every bad file tested gives a message, none a crash.

## Assumptions

- One save slot; several named saves are not needed to practise a phase.
- The cockpit's display-only switches (X-POINTER SCALE, PRPLNT QTY MON) return to their start
  positions; MODE SEL follows the saved computer input (PGNCS or LDG RADAR).
- The file is not meant to be edited by hand, but it is plain text.
