# Feature Specification: Display fixes — round art, wrapped mission log, engine names

**Feature Branch**: `aps-116-display-fixes`

**Created**: 2026-12-23

**Status**: Draft

**Input**: New roadmap story APS-116 [Bug] (epic APS-10): three display defects reported by the
user on v0.3.0 (2026-12-23, screenshots on macOS). Round art is stretched on terminals whose cells
are not twice as tall as wide; the mission log cuts long entries at the panel's right edge; the
translunar and entry phases log "Descent engine on" for the S-IVB and SPS burns.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The mission log shows whole messages (Priority: P1)

A player flies Apollo 11's translunar injection. CAPCOM's call-outs are long ("Apollo 11, this is
Houston. Slightly less than one minute to ignition and everything is Go."). Today the log cuts them
at the panel's right edge, so the player never reads the end. After the fix a long entry continues
on the next lines, indented under the text column, the time column stays aligned, and the newest
entry is always shown whole at the bottom of the panel.

**Why this priority**: CAPCOM's words are the story of the flight; a cut message loses the
information the player needs (go/no-go, the next event). It shows in every phase with a log.

**Independent Test**: render the log with an entry longer than the panel's width and check that
the whole text appears, wrapped, and that the newest entry is complete.

**Acceptance Scenarios**:

1. **Given** a log entry longer than the panel's text column, **When** the log is drawn, **Then**
   the entry wraps onto continuation lines that start under the first character of its text, and
   no word of it is lost.
2. **Given** more entries than fit, **When** the log is drawn, **Then** it shows the newest entries
   that fit whole, the newest at the bottom, and drops the oldest first.
3. **Given** a panel too small for even the newest entry, **When** the log is drawn, **Then** the
   newest entry's first lines are shown (never an empty panel).
4. **Given** short entries only, **When** the log is drawn, **Then** it looks as before.

---

### User Story 2 - Round things look round on every terminal (Priority: P2)

A player whose terminal uses a tall font or a large line spacing opens the mission select screen.
Today the Moon and the Earth of the Earthrise art look stretched vertically (on the reported
terminal a cell is about 11.1 px wide and 28.5 px tall, a ratio of 2.57 instead of the 2 the art
assumes, so circles are ~28% too tall). After the fix the art reads the terminal's cell size and
draws the Moon and the Earth round; the same holds for the Earth and the Moon of the translunar
trajectory map, the bodies of the sextant view and the Earth over the lunar horizon.

**Why this priority**: it is cosmetic but it is the first screen a player sees.

**Independent Test**: draw the Earthrise art and the trajectory map at a cell ratio of 2.57 and
check that a body's drawn height in pixels matches its width once the cell ratio is applied.

**Acceptance Scenarios**:

1. **Given** a terminal that reports its size in pixels with cells 2.57 times taller than wide,
   **When** the mission select screen is drawn, **Then** the Moon and the Earth of the art are as
   wide as they are tall on screen (within one pixel).
2. **Given** a terminal that reports no pixel size, **When** any screen is drawn, **Then** the art
   is exactly as today (cells assumed twice as tall as wide).
3. **Given** the terminal is resized or its font changes, **When** the next frame is drawn,
   **Then** the art follows the new cell ratio.
4. **Given** an absurd report (zero, or a ratio outside 1 to 4), **When** the ratio is read,
   **Then** the default ratio is used.

---

### User Story 3 - The log names the engine that fires (Priority: P3)

During Apollo 11's translunar injection the log says "Descent engine on" when the S-IVB starts its
TLI burn, and the same wording appears for the SPS burns of the midcourse corrections. After the
fix the log says "S-IVB engine on/off" for TLI and "SPS engine on/off" for the command module's
SPS burns, and the lunar module phases keep "Descent" and "Ascent".

**Why this priority**: a wrong word, but a jarring one: the lunar module is not even flying.

**Independent Test**: turn the events of a translunar flight (TLI, then an SPS burn) and of an
entry into log lines and read the engine names.

**Acceptance Scenarios**:

1. **Given** the S-IVB's TLI burn, **When** the log is drawn, **Then** it reads "S-IVB engine on"
   at ignition and "S-IVB engine off" at cutoff.
2. **Given** an SPS burn of the command module, **When** the log is drawn, **Then** it reads "SPS
   engine on" and "SPS engine off".
3. **Given** the lunar module's descent or ascent, **When** the log is drawn, **Then** the wording
   is unchanged.

### Edge Cases

- A single word longer than the text column (a long number or call sign) is split, not dropped.
- The log panel is narrower than the time column: the entry is cut as before, no crash.
- The terminal reports a pixel size for the window but zero rows or columns.
- The art cache must be rebuilt when the cell ratio changes, not only when the area changes.
- Entries in the entry phase use the same log, including the SM jettison before entry.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The mission log MUST wrap an entry that does not fit the text column onto
  continuation lines indented to the text column, breaking at word boundaries where possible.
- **FR-002**: The mission log MUST show the newest entries that fit, the newest last and whole when
  the panel has room for it, and MUST keep the time column aligned.
- **FR-003**: The wrapping MUST apply to every phase that shows a mission log (descent, ascent,
  rendezvous, translunar, entry).
- **FR-004**: The application MUST read the terminal's cell size in pixels at start and whenever the
  terminal is resized, and derive the cell ratio (height over width).
- **FR-005**: When the terminal reports no usable pixel size, or a ratio outside 1 to 4, the cell
  ratio MUST default to 2 (today's assumption).
- **FR-006**: The Earthrise art, the translunar trajectory map's bodies, the sextant view's bodies
  and the Earth over the lunar horizon MUST be drawn with the cell ratio so that circles are round
  on screen.
- **FR-007**: At the default ratio every screen MUST look exactly as before (no snapshot change).
- **FR-008**: The log MUST name the engine firing: "S-IVB" for the translunar injection, "SPS" for
  the command module's burns, "Descent" and "Ascent" for the lunar module, unchanged.
- **FR-009**: Reading the cell size MUST never change the flight or block the start: a failed query
  is the default ratio.

### Key Entities

- **Cell ratio**: the height of a terminal cell over its width, read from the terminal or
  defaulted to 2; it sets the shape of a half-block pixel (ratio / 2 taller than wide).
- **Log entry**: a time and a text with a tone; drawn on one or more lines.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: No mission log entry loses a character in any phase, at the minimum terminal size and
  above.
- **SC-002**: At a cell ratio of 2.57 the drawn Moon and Earth of the Earthrise art have a height
  to width ratio of 1 ± 5% on screen; at a ratio of 2 they are unchanged.
- **SC-003**: Every existing snapshot test passes unchanged at the default ratio.
- **SC-004**: No log line says "Descent" or "Ascent" engine in the translunar or entry phases.

## Assumptions

- Most modern terminals (Ghostty, kitty, WezTerm, iTerm2, Terminal.app, Alacritty, Windows
  Terminal) report the window's pixel size; those that do not keep today's look.
- The trajectory map, sextant and horizon views compute their discs from a pixel scale, so applying
  the ratio there is a change of the vertical scale, not a redesign; the FDAI ball and the tape
  meters are not round art and stay as they are.
- The entry phase's own burns (none before the SM jettison in the flown part) use "SPS"; the CM's
  RCS firings are not logged as engine events today and stay so.
- A command-line override of the cell ratio is out of scope.
- The missing phases (01, 03, 04, 06) are a separate epic.
