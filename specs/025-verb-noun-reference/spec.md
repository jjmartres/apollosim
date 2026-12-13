# Feature Specification: DSKY verb/noun reference panel

**Feature Branch**: `aps-25-verb-noun-reference`

**Created**: 2026-12-13

**Status**: Draft

**Input**: Roadmap story APS-25 (epic APS-20, depends on APS-22): "As a player, I want a searchable
verb/noun cheat sheet, so that I do not need external documentation during a flight."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Look up what the computer understands (Priority: P1)

The player presses `/`. A panel opens on the right. It lists every verb, noun and program the
running computer supports:

- each verb and program, with its name;
- each noun, with its name and what each register shows, in which format and unit, for example
  `R1 HORIZONTAL VELOCITY  XXXX.X ft/s`.

**Why this priority**: this is the story.

**Independent Test**: open the panel in the sandbox and find V16, N36 (hours, minutes, seconds)
and P00.

**Acceptance Scenarios**:

1. **Given** the cockpit or the sandbox, **When** the player presses `/`, **Then** the reference
   panel lists the simplified computer's verbs, nouns and programs, with their names, the register
   formats and the units.
2. **Given** the panel is open, **When** the player presses Esc, **Then** it closes and the keys
   act as before.
3. **Given** a computer that publishes no tables, **When** the panel opens, **Then** it says there
   is no reference.

---

### User Story 2 - Search the sheet (Priority: P1)

While the panel is open, typing filters it. The match ignores case and looks at the code (`V16`,
`N36`, `P00`), the name, the component names and the format text. Backspace deletes, and the arrow
and page keys scroll.

**Independent Test**: type `alt`. Only the entries mentioning altitude remain.

**Acceptance Scenarios**:

1. **Given** the panel is open, **When** the player types `clock`, **Then** only N36 remains.
2. **Given** the filter `v3`, **Then** V32 to V37 are listed.
3. **Given** a filter that matches nothing, **Then** the panel says so.
4. **Given** the list is longer than the panel, **When** the player presses Down or PageDown,
   **Then** it scrolls, never past the end.

---

### User Story 3 - One source of truth (Priority: P1)

The panel is generated from the tables the computer itself uses to accept or refuse a verb, a
noun or a program. Anything listed works, and anything not listed lights OPR ERR.

**Independent Test**: for every number from 0 to 99, a verb is accepted exactly when the panel
lists it, and the same holds for nouns and programs.

**Acceptance Scenarios**:

1. **Given** each verb, noun and program listed, **When** it is keyed, **Then** it does not light
   OPR ERR merely for being unknown.
2. **Given** any number not listed, **When** it is keyed as a verb, a noun or a program, **Then**
   OPR ERR lights.

### Edge Cases

- **Keys while the panel is open**: they go to the filter, so `q` is a letter. Esc closes the
  panel, and Esc again quits.
- **Clicks**: a click under the panel does not press the DSKY key beneath it.
- **Help**: while the panel is open, `?` is a letter of the filter. While the help is open, `/`
  does nothing.
- **Small terminals**: the panel takes at most 50 columns. In the too-small screen it still opens
  over the message.

## Requirements *(mandatory)*

- **FR-001**: `/` MUST open the reference panel in the cockpit and in the sandbox, docked on the
  right between the top row and the footer.
- **FR-002**: The panel MUST list:
  - verbs (`Vnn NAME`) and programs (`Pnn NAME`);
  - nouns (`Nnn NAME`), each followed by one line per register: the component name, its format
    and its unit.
- **FR-003**: The listed tables MUST be the ones the computer uses to accept verbs, nouns and
  programs.
- **FR-004**: Typing MUST filter the list, case-insensitively, on the code, name, component and
  format text. Backspace removes the last character.
- **FR-005**: Up, Down, PageUp and PageDown MUST scroll the list, never past its end.
- **FR-006**: Esc MUST close the panel. While it is open, no key reaches the DSKY or the mission
  keys, and clicks under it are ignored.
- **FR-007**: The footer MUST show the panel's keys while it is open. The help and the footer MUST
  list `/`.
- **FR-008**: A computer without tables MUST show "No reference for this computer".

## Key Entities

- **Reference**: the verbs, nouns and programs a computer supports.
- **Verb**: a number and a name.
- **Program**: a number and a name.
- **Noun**: a number, a name, and three components, each with a name and a format with its unit.

## Success Criteria *(mandatory)*

- **SC-001**: The player finds the noun for the clock (N36) in at most 6 keystrokes from the
  cockpit (`/clock`).
- **SC-002**: The tests check that every verb, noun and program the computer accepts is listed,
  and that nothing else is.
- **SC-003**: Every entry shows its name, and every noun shows a format and unit for each
  register.

## Assumptions

- **Names**: verb and noun names come from Luminary099 (`PINBALL_GAME_BUTTONS_AND_LIGHTS.agc`
  VERBTAB comments, `PINBALL_NOUN_TABLES.agc`). N60, N63, N64 and N68 also get a short summary
  name.
- **Program names**: P00 is "LGC IDLING", the program list name.
- **Search**: no fuzzy search. A substring match is enough for about 30 entries.
