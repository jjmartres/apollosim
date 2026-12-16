# Feature Specification: Rope build strategy (spike)

**Feature Branch**: `aps-81-rope`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-81 (epic APS-80): decide how to obtain the Luminary099 core-rope image.
Options compared: assembling with yaYUL, writing a Rust assembler, or using the published
binaries; licences and reproducibility assessed. The decision is recorded as an ADR, with the
checksum of the reference rope.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A trusted rope for the emulator (Priority: P1)

A developer building the AGC emulator gets the fixed memory of the flown Luminary099 program from
the workspace, with no external tool, and can trust it word for word.

**Independent Test**: load the rope; every bank passes the AGC's own checksum rule, and the image
matches the checksum recorded in the ADR.

**Acceptance Scenarios**:

1. **Given** the workspace, **When** the rope is loaded, **Then** 36 banks of 1,024 words are
   available and each sums to its own bank number.
2. **Given** an altered listing, **When** it is loaded, **Then** the faulty bank and its line are
   reported.

### Edge Cases

- Unused words (`@`), proofing marks after `BANK=`, comments, missing or duplicated banks, short
  or long banks, words that are not five octal digits.

## Requirements *(mandatory)*

- **FR-001**: The options (yaYUL, a Rust assembler, a published image) MUST be compared on licence
  and reproducibility in an ADR.
- **FR-002**: The ADR MUST record the checksum of the reference rope.
- **FR-003**: The chosen rope MUST be checked bank by bank when loaded.

## Success Criteria *(mandatory)*

- **SC-001**: All 36 banks pass their checksum.
- **SC-002**: The rope loads in under 0.1 s.

## Assumptions

- The Virtual AGC octal listing is the reference, since Virtual AGC checks its own assembly against
  it.
