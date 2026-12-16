# Feature Specification: Emulator debugging tools

**Feature Branch**: `aps-88-debugger`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-88 (epic APS-80): "As a developer or enthusiast, I want to inspect the
running AGC, so that I can understand the flight software." Acceptance: a debug panel shows
registers, the current bank and the source line from the Luminary099 listing; supports
breakpoints and single-stepping.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See what the computer is running (Priority: P1)

**Independent Test**: in a Luminary099 flight, `g` opens a panel with the registers, the banks and
the listing line of the instruction about to run.

**Acceptance Scenarios**:

1. **Given** a Luminary099 flight, **When** `g` is pressed, **Then** the panel shows running or
   halted, A, L, Q, Z, B, FB and EB, the source file and line, and the listing around the
   instruction.
2. **Given** the simplified computer, **When** `g` is pressed, **Then** the panel says the debugger
   needs Luminary099.

### User Story 2 - Stop and step (Priority: P1)

**Independent Test**: a breakpoint at T4RUPT's lead-in (4020) halts the computer and the flight,
opens the panel; `s` runs one instruction; `space` runs again.

**Acceptance Scenarios**:

1. **Given** a breakpoint set by address or label, **When** the computer reaches it, **Then** it
   halts, the flight holds still and the debugger opens.
2. **Given** a halted computer, **When** `s` is pressed, **Then** exactly one instruction runs.
3. **Given** the panel, **When** it is closed, **Then** the computer runs again.

### Edge Cases

- An instruction in erasable memory has no source line and takes no breakpoint.
- An unknown address or label is reported, and nothing is set.
- Released from a breakpoint, the computer passes it once.

## Requirements *(mandatory)*

- **FR-001**: Every rope word MUST map to its Luminary099 listing line, checked against the rope.
- **FR-002**: Breakpoints MUST be set by `BB,AAAA`, `AAAA` (fixed-fixed) or a label.
- **FR-003**: A halted computer MUST hold the flight still.

## Success Criteria *(mandatory)*

- **SC-001**: All listed words match the rope; a breakpoint at 4020 is reached within 0.2 s of
  flight; one step runs one instruction.

## Assumptions

- Single steps run ahead of the mission time, which then waits for them; a debugged flight may no
  longer replay to the bit.
- Breakpoints are not saved with the flight.
