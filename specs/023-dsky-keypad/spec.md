# Feature Specification: Keyboard and mouse input for the keypad

**Feature Branch**: `aps-23-dsky-keypad`

**Created**: 2026-12-11

**Status**: Draft

**Input**: Roadmap story APS-23 (epic APS-20, depends on APS-22): "As a player, I want to key verbs and
nouns from my keyboard or by clicking, so that I can operate the computer naturally."

Acceptance criteria:
- Keys map to DSKY keys: `v` VERB, `n` NOUN, `0-9`, `+`, `-`, `Enter` ENTR, `c` CLR, `p` PRO,
  `k` KEY REL, `r` RSET.
- Clicking a keypad key presses it, and the key shows a pressed state.
- Key codes are delivered to the `Agc` as 5-bit keycodes, as on channel 15.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Key the DSKY from the keyboard (Priority: P1)

The player types `v 1 6 n 3 6 Enter` (V16N36: show the mission clock). Each key presses the
matching DSKY key: the key shows pressed on the keypad for a moment, and the computer receives the
DSKY keycode.

`+` and `-` are both a DSKY key and the time warp. They go to the DSKY when it has the focus
(after `tab`), and change the time warp otherwise.

**Why this priority**: keying verbs and nouns is how the crew operated the computer.

**Independent Test**: press each mapped key and check the keycode delivered and the pressed key on
screen.

**Acceptance Scenarios**:

1. **Given** the cockpit, **When** the player types `v`, `1`, `6`, `n`, `3`, `6`, `Enter`, **Then**
   the computer receives VERB, 1, 6, NOUN, 3, 6, ENTR as channel-15 keycodes 21, 01, 06, 37, 03,
   06, 34 (octal).
2. **Given** a DSKY key just pressed, **When** the screen is drawn within 150 ms, **Then** that key
   shows pressed; **When** drawn after 150 ms, **Then** it is at rest.
3. **Given** the window has the focus, **When** the player presses `+`, **Then** the time warp goes
   up and the computer receives nothing. **Given** the DSKY has the focus, **When** the player
   presses `+`, **Then** the computer receives `+` (32 octal) and the warp is unchanged.
4. **Given** the cockpit, **When** the player presses `p`, **Then** the computer receives PRO
   (which on the real DSKY is not a keycode but a discrete signal).

---

### User Story 2 - Click the keypad (Priority: P2)

The player clicks a key on the drawn keypad, in the full or the compact cockpit. It acts exactly
like the keyboard.

**Independent Test**: click the centre of each of the 19 keys and check the input delivered;
click outside the keys and nothing is delivered.

**Acceptance Scenarios**:

1. **Given** the full cockpit, **When** the player clicks on ENTR, **Then** ENTR is pressed (shown
   and delivered).
2. **Given** the compact DSKY view, **When** the player clicks on 5, **Then** 5 is pressed.
3. **Given** a click on the gap between keys, on a lamp, or with the help open over the keypad,
   **Then** nothing is pressed.

---

### User Story 3 - Help and footer list the DSKY keys (Priority: P3)

The help overlay gains a DSKY section. The footer shows the DSKY keys when the DSKY has the focus.

**Acceptance Scenarios**:

1. **Given** the help is open, **Then** it lists the DSKY keys under a "DSKY" heading. It notes
   that `+` and `-` go to the DSKY when it has the focus.
2. **Given** the DSKY has the focus, **Then** the footer reads `v verb   n noun   0-9 ± keys   ⏎
   entr   p pro   r rset`, followed by `tab view`, `? help` and `q quit` as space allows.

### Edge Cases

- Keys repeat when held: each repeat is a new press, as each press on the real DSKY sends its code
  again.
- A click while the terminal is too small: there is no keypad, so nothing happens.
- Mouse capture must not break the terminal: it is released on exit, including on error.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The keys `v n 0-9 Enter c p k r` MUST always press the matching DSKY key.
- **FR-002**: `+` and `-` MUST press the DSKY `+`/`-` keys when the DSKY has the focus, and change
  the time warp otherwise.
- **FR-003**: Each press MUST deliver one input to the computer:
  - the 5-bit channel-15 keycode for the 18 coded keys: 0 = 20, 1–9 = 01–11, VERB = 21, RSET = 22,
    KEY REL = 31, + = 32, − = 33, ENTR = 34, CLR = 36, NOUN = 37 (octal);
  - PRO as its own input.
- **FR-004**: A left click on a drawn key MUST press it. Clicks elsewhere MUST do nothing.
- **FR-005**: A pressed key MUST show a pressed state for 150 ms of real time.
- **FR-006**: The help overlay, the footer and `--help` MUST list the DSKY keys from the same table
  as the other keys.
- **FR-007**: The terminal MUST be returned to its normal mouse mode on exit.

### Key Entities

- **DSKY key**: one of 19 keys; its channel-15 code, or PRO.
- **Pressed key**: which key, and when, for the pressed state.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All 19 keys can be pressed both from the keyboard and by mouse, and each delivers the
  documented code (100%, tested).
- **SC-002**: The pressed state appears on the next frame and lasts 150 ms ± 1 frame.
- **SC-003**: Every key binding is in the single table; the test that rejects any key bound twice
  in one focus still passes.

## Assumptions

- The `Agc` trait arrives with APS-31. Until then the keypad inputs go to a receiver chosen by the
  program, which ignores them; tests receive them instead.
- Keycodes follow the Block II DSKY channel-15 encoding (SRC-01, SRC-23).
