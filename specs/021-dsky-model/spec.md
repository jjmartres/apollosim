# Feature Specification: DSKY display model

**Feature Branch**: `aps-21-dsky-model`

**Created**: 2026-12-11

**Status**: Draft

**Input**: Roadmap story APS-21 (epic APS-20, depends on APS-4): "As a developer, I want a
UI-independent model of the DSKY display, so that any computer implementation can drive it."

Acceptance criteria:
- The model holds:
  - PROG, VERB and NOUN;
  - R1–R3: a sign and five digits, each digit individually blankable;
  - the 14 status lights, plus COMP ACTY.
- VERB/NOUN flashing (operator input requested) is represented.
- The model is covered by unit tests.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A computer sets what the DSKY shows (Priority: P1)

A computer implementation updates the display: it sets the program number, the verb and the noun,
puts values in the three registers, and lights or clears status lights. A screen or a test reads
the same state back, without knowing which computer produced it.

**Why this priority**: every later DSKY story builds on this state:
- the widget (APS-22);
- the keypad (APS-23);
- the sandbox (APS-24);
- both computers (APS-30, APS-80).

**Independent Test**: set every field and light, then read them back. A fresh display is fully
blank.

**Acceptance Scenarios**:

1. **Given** a fresh display, **When** it is read, **Then** every digit and sign is blank, every
   light is off, COMP ACTY is off and nothing flashes.
2. **Given** a display, **When** PROG is set to 64, VERB to 06 and NOUN to 64, **Then** they read
   back as "64", "06" and "64".
3. **Given** a display, **When** R1 is set to +35 and R2 to −145, **Then** they read back as
   "+00035" and "-00145".
4. **Given** a register, **When** its third digit is blanked, **Then** that digit reads as blank
   and the others are unchanged (as in the "+35 42" minutes-seconds display).
5. **Given** the display, **When** the 1202 alarm lights PROG and the computer is busy, **Then**
   the PROG light and COMP ACTY read as lit, and the other 13 lights as off.

---

### User Story 2 - The DSKY asks for operator input (Priority: P2)

When the computer wants the crew to respond, VERB and NOUN flash. The model records whether they
flash; the screen decides how to blink.

**Independent Test**: set flashing on, read it back, set it off.

**Acceptance Scenarios**:

1. **Given** a display, **When** flashing is requested, **Then** the display reports VERB and NOUN
   as flashing, with their digits unchanged.

### Edge Cases

- A decimal value beyond five digits (above 99999 or below −99999) is refused, and the register
  is left unchanged.
- A register can show a value with a blank sign (an octal display, e.g. V05).
- A digit is a single value from 0 to 9. Anything else is refused.
- The two unlabelled light positions exist (the panel has 14), but have no label.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The display MUST hold:
  - PROG, VERB and NOUN, each two digits;
  - R1, R2 and R3, each a sign (plus, minus or blank) and five digits;
  - every digit either 0–9 or blank.
- **FR-002**: It MUST hold 14 status lights in the Apollo 11 LM panel order, each with its label
  and whether it is a warning (TEMP, GIMBAL LOCK, PROG, RESTART, TRACKER, ALT and VEL show in
  yellow):
  - left column: UPLINK ACTY, NO ATT, STBY, KEY REL, OPR ERR and two unlabelled positions;
  - right column: TEMP, GIMBAL LOCK, PROG, RESTART, TRACKER, ALT, VEL.
- **FR-003**: It MUST hold COMP ACTY, separately from the 14 lights.
- **FR-004**: It MUST hold whether VERB and NOUN flash.
- **FR-005**: A register MUST be settable from a signed decimal value of at most five digits. Out
  of range values MUST be refused without changing the register.
- **FR-006**: Every field MUST be readable as text for a seven-segment display:
  - two characters for PROG, VERB and NOUN;
  - six for a register (sign first);
  - a blank shown as a space.
- **FR-007**: A fresh display MUST be fully blank and dark.
- **FR-008**: The model MUST not depend on any screen or terminal code.

### Key Entities

- **Display**: PROG, VERB, NOUN, three registers, 14 lights, COMP ACTY, flashing.
- **Register**: sign and five digits.
- **Light**: one of the 14 panel positions, with its label and warning colour.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All 14 lights and COMP ACTY can be set and cleared independently: 2^15 combinations
  are representable, checked by setting each one alone.
- **SC-002**: Every signed decimal value from −99999 to +99999 round-trips through a register as
  text.
- **SC-003**: The model's code is fully covered by tests (100% of lines).
- **SC-004**: The headless crate still builds without any terminal library (layering check).

## Assumptions

- The simplified computer (APS-30) and the emulator (APS-80) will both drive this model. The
  emulator decodes channel 10 relay words into it later; that decoding is out of scope.
- Blinking timing (about 1.5 Hz) belongs to the widget (APS-22), not the model.
- Light names follow the Apollo 11 LM DSKY (SRC-01, SRC-04).
