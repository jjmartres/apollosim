# Feature Specification: DSKY widget

**Feature Branch**: `aps-22-dsky-widget`

**Created**: 2026-12-11

**Status**: Draft

**Input**: Roadmap story APS-22 (epic APS-20, depends on APS-12 and APS-21): "As a player, I want the
DSKY rendered as in the mock-ups, so that it looks and reads like the real panel."

Acceptance criteria:
- seven-segment registers with ghost segments, EL labels, status lights and keypad match the
  mock-up layout in all four flavors;
- flashing VERB/NOUN blink at about 1.5 Hz;
- lit lights follow the model.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The DSKY looks like the real panel (Priority: P1)

The player sees the DSKY panel of the cockpit as in the mock-ups:
- the 14 status lamps, in two columns;
- the electroluminescent display in its bezel:
  - COMP ACTY;
  - PROG, VERB and NOUN with their labels;
  - R1–R3 separated by rules;
  - seven-segment digits whose unlit segments stay faintly visible;
- the keypad below, laid out as on the real DSKY.

The panel shows whatever the computer puts in the display model. Today that is the idle computer:
PROG 00, everything else blank and dark.

**Why this priority**: the DSKY is the main way to talk to the computer. Every later DSKY and AGC
story shows its results here.

**Independent Test**: draw the mock-up's P64 scene through the widget. The mock-up screens are
unchanged except for the lamp labels, which are now the real ones.

**Acceptance Scenarios**:

1. **Given** the P64 scene (PROG 64, V06 N64, R1 "+35 42", R2 −145, R3 +5200, COMP ACTY lit),
   **When** drawn at 59×33, **Then** it matches the mock-up layout in each of the four flavors.
2. **Given** a display with PROG and RESTART lit, **When** drawn, **Then** exactly those two lamps
   are lit, both in the warning colour, and the other twelve are dark.
3. **Given** the cockpit at 160×48, **When** drawn, **Then** the DSKY panel shows PROG 00 and the
   keypad.

---

### User Story 2 - VERB and NOUN flash to ask for input (Priority: P2)

When the computer asks for operator input, the VERB and NOUN digits blink about 1.5 times a
second: lit for a third of a second, dark for a third of a second. Their labels and the rest of
the display stay steady.

**Independent Test**: draw a flashing display at the two blink phases; the VERB and NOUN digits
differ, nothing else does.

**Acceptance Scenarios**:

1. **Given** a flashing display, **When** drawn in the "on" phase, **Then** VERB and NOUN show
   their digits; **When** drawn in the "off" phase, **Then** the digits are dark (only ghost
   segments) and everything else is identical.
2. **Given** real time t, **When** the phase is computed, **Then** it is "on" for t in [0, 1/3 s),
   "off" for [1/3 s, 2/3 s), and repeats every 2/3 s (1.5 Hz).
3. **Given** a display that does not flash, **When** drawn in either phase, **Then** it looks the
   same.

---

### User Story 3 - The DSKY in the compact cockpit (Priority: P3)

In the compact cockpit (120×36), the DSKY view is wide and short. The same parts are arranged
side by side:
- the lamps on the left;
- the display in the middle, with PROG, VERB and NOUN in one row;
- the keypad on the right.

**Independent Test**: draw at 118×23. Every lamp, all five registers' digits and every key are
visible.

**Acceptance Scenarios**:

1. **Given** the compact cockpit with the DSKY view, **When** drawn, **Then** all 14 lamp positions,
   COMP ACTY, PROG, VERB, NOUN, R1–R3 and the 19 keys are visible.

### Edge Cases

- An area smaller than both arrangements: the full arrangement is drawn, clipped, and nothing
  outside the area changes.
- Plain glyphs (no Nerd Font) and 256 colours: the widget uses the existing pill and light widgets,
  which already fall back.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The widget MUST draw a DSKY display state into the area it is given (a panel's inner
  area), using the full arrangement of the mock-up when the area is at least 59×33.
- **FR-002**: Otherwise, when the area is at least 118×23, it MUST use the compact arrangement.
- **FR-003**: Lamps MUST be lit exactly when the model says so, with warning lamps in the warning
  colour. Lamp labels are the real ones (UPLINK ACTY, GIMBAL LOCK…); the two spare positions are
  unlabelled.
- **FR-004**: Digits MUST be drawn as seven-segment glyphs with ghost segments. A blank digit or
  sign shows only ghost segments.
- **FR-005**: While the display flashes, the VERB and NOUN digits MUST be dark during the off half
  of each 2/3 s period, measured in real time.
- **FR-006**: The keypad MUST show the 19 keys in the real DSKY layout (VERB, NOUN, +, −, 0–9, CLR,
  PRO, KEY REL, ENTR, RSET).
- **FR-007**: The mock-up example MUST draw its DSKY with the widget.
- **FR-008**: The cockpit's DSKY panel MUST show the idle computer: PROG 00, the rest blank and
  dark.

### Key Entities

- **DSKY display state** (from APS-21): what to draw.
- **Blink phase**: on or off, derived from real time.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The mock-up screens, exported before and after, differ only in the lamp labels and
  lamp widths.
- **SC-002**: The blink period is 2/3 s ± 1 frame, with equal on and off times.
- **SC-003**: Snapshots in the four flavors for both arrangements.
- **SC-004**: Drawing the DSKY takes under 1 ms per frame at 160×48 (release build).

## Assumptions

- Key presses and the pressed state are APS-23. This story draws the keys at rest.
- Blinking uses real time, so it keeps its rate under time warp and while paused.
