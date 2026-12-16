# Feature Specification: AGC self-check validation

**Feature Branch**: `aps-85-self-check`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-85 (epic APS-80): "As the maintainer, I want the emulator validated against
the AGC self-check programs and reference traces, so that its accuracy is proven." Acceptance:
the AGC self-check (SELF-CHECK / Validation suite) runs to completion; instruction traces match a
reference emulator on recorded scenarios.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Luminary099 checks the emulated computer (Priority: P1)

**Independent Test**: self-check option 10 (erasable and fixed memory) runs two full passes on the
flown rope with no error; a single flipped rope bit is caught (alarm 01102, one error); SHOW-BANKSUM
(V91, V33) shows every bank's checksum equal to its number.

**Acceptance Scenarios**:

1. **Given** V21N27E 00010E, **When** two minutes pass, **Then** no PROG alarm, and V05N08 shows
   no self-check error.
2. **Given** a rope with one corrupted word, **When** self-check runs, **Then** it raises alarm
   01102 and counts one error.
3. **Given** V91E then V33E, **Then** each of the 36 banks shows its sum ±bank number.

## Requirements *(mandatory)*

- **FR-001**: The validation MUST run the flight software's own checks through the DSKY.

## Success Criteria *(mandatory)*

- **SC-001**: The three scenarios pass in CI.

## Assumptions

- The Virtual AGC Validation suite needs the yaYUL assembler and is not built here. Comparing
  instruction traces with the yaAGC emulator means building and running it locally, which has not
  been done (see research.md). The instruction-by-instruction review against its engine (SRC-31)
  done in APS-83 stands in for it.
