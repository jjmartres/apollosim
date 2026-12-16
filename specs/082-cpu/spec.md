# Feature Specification: AGC CPU core

**Feature Branch**: `aps-82-cpu`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-82 (epic APS-80): "As a developer, I want a correct AGC instruction set
implementation, so that the flight software executes faithfully." Acceptance: 15-bit words with
ones'-complement arithmetic, overflow handling and the 16-bit accumulator; all basic and extracode
instructions, with memory-cycle-accurate timing; unit tests cover every instruction, including
edge cases (−0, overflow).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Instructions behave as on the AGC (Priority: P1)

A developer runs hand-assembled programs and the Luminary099 rope; every instruction gives the
results and takes the cycles documented for the Block II AGC.

**Independent Test**: unit tests per instruction; Luminary099 executes its restart code from the
rope.

**Acceptance Scenarios**:

1. **Given** a program using any basic or extracode instruction, **When** it runs, **Then** A, L,
   Q, memory, channels and the program counter match the documented semantics, including ±0 and
   overflow, and each instruction takes its documented number of memory cycles.
2. **Given** the Luminary099 rope, **When** the computer starts, **Then** it runs the GOJAM entry
   and settles in the Executive's idle loop.

### Edge Cases

- (+1)+(−1) = −0; overflow kept in A and Q; DV with a zero divisor; MP signs of zero products;
  CCS through overflow; INDEX turning TC 6 into a plain transfer; DCA L; editing registers.

## Requirements *(mandatory)*

- **FR-001**: All basic instructions and extracodes MUST be implemented with their timing.
- **FR-002**: Banked memory (erasable, fixed, superbank) and the I/O channels MUST be addressable.
- **FR-003**: Interrupt entry and RESUME MUST be available for the next story.

## Success Criteria *(mandatory)*

- **SC-001**: Every instruction has unit tests; coverage of the emulator above 95%.
- **SC-002**: Luminary099 runs its restart path from the real rope.

## Assumptions

- The Virtual AGC assembly language manual (SRC-04) is the reference for semantics and timing;
  counters, the timers' pulses and the I/O wiring come in APS-83 and APS-84.
