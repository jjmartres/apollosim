# Feature Specification: Theme selection and persistent settings

**Feature Branch**: `aps-13-theme-settings`

**Created**: 2026-12-11

**Status**: Draft

**Input**: Roadmap story APS-13 (epic APS-10, depends on APS-12): "As a player, I want to choose
my Catppuccin flavor and have it remembered, so that the simulator matches my terminal."
Acceptance criteria: `t` cycles Latte → Frappé → Macchiato → Mocha at runtime; the choice is
saved to a config file in the platform config directory and restored at start-up;
`--theme <flavor>` overrides it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Switch flavor while running (Priority: P1)

The player presses `t` and the whole screen redraws in the next Catppuccin flavor, in the order
Latte → Frappé → Macchiato → Mocha and back to Latte. The name of the current flavor is shown on
screen, so the player always knows which one is active.

**Why this priority**: it is the visible part of the story; a light terminal needs Latte and a
dark one a dark flavor. It is useful even if nothing is remembered.

**Independent Test**: start the simulator, press `t` four times; the flavor shown goes through
the four names and comes back to the first, and the colours change each time.

**Acceptance Scenarios**:

1. **Given** the simulator shows Mocha, **When** the player presses `t`, **Then** the next frame
   is drawn in Latte and the screen names "Latte".
2. **Given** any flavor, **When** the player presses `t` four times, **Then** the same flavor is
   back.
3. **Given** the mission clock is running, **When** the player presses `t`, **Then** the clock,
   pause state and time warp are unaffected.

---

### User Story 2 - The choice is remembered (Priority: P2)

The player's last choice made with `t` is stored in a settings file in the usual configuration
folder of their system. The next time they start the simulator it opens in that flavor. The file
is plain text that a player can read and edit by hand.

**Why this priority**: without it the player has to cycle the flavor at every start; it builds on
US1.

**Independent Test**: start with no settings file, press `t` once, quit, start again; the
simulator opens in Latte and the settings file names it.

**Acceptance Scenarios**:

1. **Given** no settings file, **When** the simulator starts, **Then** it uses Mocha and does
   not create a file until the player changes something.
2. **Given** the player pressed `t` until Frappé and quit, **When** the simulator starts again,
   **Then** it opens in Frappé.
3. **Given** a settings file that is unreadable, not valid, or names an unknown flavor, **When**
   the simulator starts, **Then** it opens with Mocha anyway and, after the session, prints one
   line saying which file was ignored and why.
4. **Given** the settings file cannot be written (read-only folder, full disk), **When** the
   player presses `t`, **Then** the flavor still changes on screen, the session goes on, and one
   line reports the failure after the session.
5. **Given** a settings file that also contains settings this version does not know, **When**
   the simulator starts, **Then** it opens normally with the flavor from the file.

---

### User Story 3 - Choose the flavor from the command line (Priority: P3)

The player starts the simulator with `--theme latte` (or `--theme=latte`) to use a flavor for
this session only, for instance in a terminal with a different background, without changing the
remembered choice.

**Why this priority**: an override for scripts, screenshots and other terminals; the two stories
above cover everyday use.

**Independent Test**: with a settings file naming Mocha, start with `--theme latte`; the screen is
in Latte; quit; start without the option; it is in Mocha again.

**Acceptance Scenarios**:

1. **Given** a settings file naming Mocha, **When** the player starts with `--theme latte`,
   **Then** the screen is in Latte and the file still names Mocha after the session.
2. **Given** a session started with `--theme latte`, **When** the player presses `t`, **Then**
   the new flavor (Frappé) is shown and saved, like any choice made with `t`.
3. **Given** the names `latte`, `Latte`, `FRAPPE`, `frappé`, `Macchiato`, `mocha`, **When** used
   with `--theme`, **Then** each is accepted.
4. **Given** `--theme dracula` or `--theme` with no name, **When** the simulator starts, **Then**
   it does not open the screen, prints an error listing the four valid names, and exits with
   the usage error status (2).
5. **Given** `--help`, **When** printed, **Then** it describes `--theme <flavor>` and the `t` key.

### Edge Cases

- The configuration folder does not exist yet: it is created on the first save.
- The settings file is empty: treated as having no setting (Mocha, no warning).
- The process is killed while saving: the previous file stays whole; a half-written file is
  never left behind.
- The system has no configuration folder (no home directory): the simulator runs, `t` works for
  the session, and one line says after the session that settings cannot be saved.
- `--theme` given twice, or with another unexpected argument: usage error, as for any unknown
  argument.
- `t` key repeats (key held down) count as presses; releases are ignored, like the other keys.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Pressing `t` MUST switch to the next flavor in the order Latte, Frappé, Macchiato,
  Mocha, wrapping from Mocha to Latte, and the next frame MUST be drawn in it.
- **FR-002**: The screen MUST show the name of the current flavor.
- **FR-003**: Switching flavor MUST NOT change the mission clock, pause state or time warp.
- **FR-004**: Each flavor change made with `t` MUST be saved to a settings file in the platform's
  standard per-user configuration folder for the application.
- **FR-005**: At start-up, the simulator MUST use the flavor from the settings file, or Mocha when
  there is no file or no flavor in it.
- **FR-006**: The settings file MUST be plain text, readable and editable by hand, with one
  setting per line (`theme = "mocha"`); settings it does not know MUST be ignored without error.
- **FR-007**: A missing, unreadable or invalid settings file MUST NOT prevent the simulator from
  starting; it MUST then use the defaults and, for an unreadable or invalid file, report it in one
  line on the error output after the session.
- **FR-008**: A failed save MUST NOT interrupt the session; the failure MUST be reported once, in
  one line on the error output, after the session.
- **FR-009**: A save MUST replace the file in one step, so that an interrupted save leaves either
  the old or the new file, never a partial one.
- **FR-010**: `--theme <flavor>` and `--theme=<flavor>` MUST set the flavor for the session
  without saving it; the four names MUST be accepted in any letter case and `frappe` with or
  without its accent.
- **FR-011**: An unknown or missing flavor name after `--theme` MUST be a usage error: no screen,
  a message listing the valid names, exit status 2.
- **FR-012**: `--help` and the on-screen key line MUST describe `t`; `--help` MUST describe
  `--theme <flavor>`.

### Key Entities

- **Settings**: the player's remembered preferences. For now one item, the flavor; designed so
  that later stories (fallbacks, units) can add items without breaking existing files.
- **Settings file**: the stored form of Settings, in the per-user configuration folder.
- **Flavor**: one of Latte, Frappé, Macchiato, Mocha (already defined by the theme).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After pressing `t`, the new flavor is on screen within one frame (under 1/30 s).
- **SC-002**: In 100% of tested start-ups, the flavor last chosen with `t` is the one shown.
- **SC-003**: Every tested damaged settings file (empty, unreadable, invalid text, unknown flavor,
  wrong type) still gives a running simulator, with a single warning line except for the empty
  file.
- **SC-004**: An interrupted save never leaves a settings file that differs from both the old and
  the new content.
- **SC-005**: A player can change the flavor by editing the file by hand, following only the
  documentation, with no other tool.

## Assumptions

- Only the splash screen exists today; it is the only screen that changes flavor. Later screens
  use the same theme and follow automatically.
- Mocha stays the default, as the theme already defines.
- The warning lines are printed after the session, on the error output, because the full screen
  hides anything printed while it is open.
- No setting other than the flavor is stored by this story; font and colour fallbacks are
  APS-14, the help overlay APS-16.
- Saving on each change, not on exit, so that a crash does not lose the choice.
