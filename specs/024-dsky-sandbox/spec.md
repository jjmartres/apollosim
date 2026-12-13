# Feature Specification: DSKY standalone sandbox mode

**Feature Branch**: `aps-24-dsky-sandbox`

**Created**: 2026-12-13

**Status**: Draft

**Input**: Roadmap story APS-24 (epic APS-20, depends on APS-23 and APS-31): "As a curious user, I
want a sandbox where I can practise verb/noun entry, so that I can learn the DSKY before flying."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Practise on a full-screen DSKY (Priority: P1)

The user runs `apollosim dsky`. A DSKY fills the screen, titled "DSKY SANDBOX · LGC", connected to
the simplified Lunar Guidance Computer (APS-33). They key verbs and nouns from the keyboard or by
clicking:

- V16 N36 shows the computer clock running;
- V35 runs the lamp test;
- an invalid entry lights OPR ERR, and RSET clears it.

**Why this priority**: this is the whole story.

**Independent Test**: run `apollosim dsky`, key `v16n36⏎`, and watch R1–R3 count the clock.

**Acceptance Scenarios**:

1. **Given** `apollosim dsky` in a 120×36 terminal, **When** it starts, **Then** the full DSKY
   (lamps, display, keypad) is shown with nothing of the cockpit around it, and PROG reads 00.
2. **Given** the sandbox, **When** the user keys V16 N36 ENTR and 3 s pass, **Then** the computer
   clock shows 3 s.
3. **Given** the sandbox, **When** the user keys V35 ENTR, **Then** every lamp lights for 5 s.
4. **Given** the sandbox, **When** the user keys V77 ENTR, **Then** OPR ERR lights. **When** they
   press RSET, **Then** it goes out.
5. **Given** the sandbox, **When** the user clicks a DSKY key, **Then** it is pressed as from the
   keyboard.

---

### User Story 2 - Every key goes to the DSKY (Priority: P2)

The DSKY always has the focus in the sandbox:

- `+` and `-` are the sign keys;
- `tab` does nothing, and the footer does not offer it;
- the footer lists the DSKY keys, help and quit;
- pause (`space`, shown as PAUSED in the panel title, since there is no header), theme and
  help work as in the cockpit;
- the time warp, bound to `+` and `-` when the window has the focus, is not available.

**Independent Test**: in the sandbox, press `+` during a load. A plus sign appears.

**Acceptance Scenarios**:

1. **Given** the sandbox, **When** the user presses `+`, **Then** the DSKY receives the + key.
2. **Given** the sandbox, **When** the user presses `tab`, **Then** nothing changes.
3. **Given** the sandbox, **Then** the footer reads
   `v verb   n noun   0-9 ± keys   ⏎ entr   p pro   r rset   ? help   q quit`.

---

### User Story 3 - Any terminal size (Priority: P2)

The sandbox picks a layout from the terminal size:

- **Full DSKY**: when the terminal is at least 61×36.
- **Side-by-side compact DSKY**: otherwise, when it is at least 120×26.
- **Neither**: a "too small" message names both sizes.

**Independent Test**: start at 120×30, then at 100×30.

**Acceptance Scenarios**:

1. **Given** 160×48 or 120×36, **Then** the full DSKY is centred.
2. **Given** 120×30, **Then** the compact DSKY is shown.
3. **Given** 100×30, **Then** a message says the terminal is too small and needs 61×36 or 120×26.

### Edge Cases

- **Resizing**: the layout follows the new size on the next frame.
- **Arguments**: `dsky` may come before or after the display options. `dsky dsky` and any other
  word are usage errors.
- **Help overlay**: it covers the sandbox, and clicks under it do nothing, as in the cockpit.

## Requirements *(mandatory)*

- **FR-001**: `apollosim dsky` MUST open the sandbox screen, accepting the same display options as
  the cockpit.
- **FR-002**: The sandbox MUST show only a DSKY panel titled "DSKY SANDBOX · LGC" and the key-hint
  footer.
- **FR-003**: The sandbox MUST run the simplified computer at real time, and `space` MUST pause
  it. While paused, the panel title MUST say PAUSED.
- **FR-004**: The DSKY MUST always have the focus in the sandbox:
  - `+` and `-` press the sign keys;
  - `tab` has no effect and is not in the footer.
- **FR-005**: Mouse clicks MUST press the DSKY keys under the pointer, in both layouts.
- **FR-006**: The layout MUST follow FR-007 to FR-009 (US 3).
- **FR-007**: Full DSKY at 61×36 or more.
- **FR-008**: Compact DSKY at 120×26 or more.
- **FR-009**: A too-small message naming both sizes otherwise.
- **FR-010**: `--help` MUST document the `dsky` command.

## Success Criteria *(mandatory)*

- **SC-001**: From the command line, a user reaches a keyable DSKY with one command, and V16 N36
  shows the clock within one second of ENTR.
- **SC-002**: The three acceptance behaviours (clock, lamp test, OPR ERR) are verified by tests
  through the real computer.
- **SC-003**: The sandbox works in every terminal of at least 61×36 or 120×26. Smaller terminals
  get an explanation, never a broken screen.

## Assumptions

- **Not included**: no mission, window or instruments in the sandbox. It is for learning the DSKY
  only.
- **Clock**: the computer clock starts at zero when the sandbox opens.
- **Theme**: the theme key saves the theme, as in the cockpit.
