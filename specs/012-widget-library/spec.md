# Feature Specification: Widget library from the mock-ups

**Feature Branch**: `aps-12-widgets`

**Created**: 2026-12-11

**Status**: Draft

**Input**: Roadmap story APS-12 (epic APS-10, depends on APS-11): "As a developer, I want reusable
widgets (panel, pill, status light, seven-segment register, half-block canvas, gauge, tape,
timeline), so that screens are consistent and fast to build." Acceptance criteria:
- Each widget is a standard drawable component of the terminal UI and takes a theme.
- Each widget has snapshot tests in all four flavors.
- The mock-up example is rebuilt on top of the library.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Build a screen from ready-made widgets (Priority: P1)

A developer writing a new screen (DSKY, instruments, mission log) places panels, pills, status
lights, seven-segment registers, gauges, tapes and a timeline. They do not redraw them by hand:
they give each widget its content and the current theme, and it draws itself in the right colours
for any of the four Catppuccin flavors.

**Why this priority**: every following screen story (DSKY APS-2x, instruments APS-6x, descent
APS-70) needs these pieces. Today they exist only as private helpers inside the mock-up example.

**Independent Test**: for each widget, render it with sample content in each of the four flavors
and compare the result with a reviewed reference snapshot.

**Acceptance Scenarios**:

1. **Given** a widget, its content and a theme, **When** it is drawn into an area, **Then** it
   draws only inside that area, with colours taken from the theme's roles.
2. **Given** each of the eight widgets, **When** the test suite runs, **Then** a reference
   snapshot exists for each of the four flavors (32 at least), and any visual change fails the
   tests until the snapshot is reviewed and accepted.
3. **Given** a widget drawn into an area too small for it, **When** it is drawn, **Then** it
   clips or truncates without crashing and without writing outside the area.

---

### User Story 2 - The mock-ups are built from the library (Priority: P2)

The mock-up example draws the descent, 1202 alarm and mission-select scenes with the library's
widgets instead of its own copies. It looks exactly as before.

**Why this priority**: it proves the widgets cover real screens. It also removes the duplicated
drawing code, and makes the mock-ups the first consumer of the library.

**Independent Test**: export the 3 scenes × 4 flavors before and after the change and compare them
cell by cell.

**Acceptance Scenarios**:

1. **Given** the mock-up exports made before the change, **When** the rebuilt example exports the
   same scenes, **Then** all 12 outputs are identical.
2. **Given** the rebuilt example, **When** its code is read, **Then** it contains no private copy
   of the eight widgets. Only scene-specific drawing remains: lunar terrain, Earth, LPD reticle,
   FDAI ball, pixel-font title and the HTML export.

---

### User Story 3 - Shared vocabulary for meaning (Priority: P3)

Log entries, pills and lights express meaning (normal, good, info, warning, alarm) through one
shared notion of tone. Each tone maps to a theme colour, so the same meaning always looks the same
on every screen.

**Why this priority**: consistency across screens; it is a small part of the story but avoids every
screen re-inventing its colours.

**Independent Test**: each tone maps to the documented theme role in every flavor.

**Acceptance Scenarios**:

1. **Given** the five tones, **When** they are resolved against a theme, **Then** they give the
   documented roles, in every flavor:
   - normal → subtext1;
   - good → green;
   - info → sapphire;
   - warning → yellow;
   - alarm → red.

### Edge Cases

- **Empty content**: an empty timeline, a pill with empty text or a register with blanks draw
  their frame and nothing else.
- **Out-of-range values**: a gauge ratio below 0 or above 1 is clamped.
- **Unknown characters**: a register character other than a digit, `+`, `-` or a blank shows
  unlit segments.
- **Areas too small**: an area of width or height 0, or smaller than the widget's natural size,
  causes no crash and no write outside the area.
- **Terminal colour depth**: themes are RGB; how the widgets degrade on 256-colour terminals, and
  the fallback without a Nerd Font, belong to APS-14.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The library MUST provide eight widgets:
  - **panel**: a rounded frame with an accent dot and a title, focused or not;
  - **pill**: a rounded label with a foreground and background colour;
  - **status light**: a DSKY indicator, unlit, lit (caution) or lit (warning);
  - **seven-segment register**: digits and sign with faint unlit segments;
  - **half-block canvas**: two square pixels per cell, from a pixel function;
  - **gauge**: a labelled horizontal bar with a percentage;
  - **tape**: a scrolling value scale with the current value highlighted;
  - **timeline**: timestamped entries with tones, the latest emphasised.
- **FR-002**: Every widget MUST be usable as a standard drawable component of the UI toolkit and
  MUST take its colours from a theme, never from fixed colour values.
- **FR-003**: Every widget MUST stay inside the area it is given. It MUST NOT panic for any area
  size or content.
- **FR-004**: Every widget MUST have reference snapshot tests in the four flavors (Latte, Frappé,
  Macchiato, Mocha). The snapshots record characters and colours.
- **FR-005**: A shared tone type (normal, good, info, warning, alarm) MUST map to theme roles, as
  listed in US3.
- **FR-006**: The mock-up example MUST use the library's widgets. Its 12 exports (3 scenes × 4
  flavors) MUST be identical to those made before the change.
- **FR-007**: Every public widget and option MUST be documented, with at least one usage example
  that is compiled and run by the test suite.
- **FR-008**: The library MUST NOT depend on the simulation; widgets receive plain values.

### Key Entities

- **Theme**: the flavor's colour roles (exists).
- **Tone**: the meaning of an element, which maps to a theme role.
- **Widget**: a drawable component configured with content and a theme. There are eight kinds,
  listed in FR-001.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The 8 widgets × 4 flavors = 32 reference snapshots exist, and the tests pass.
- **SC-002**: The 12 mock-up exports match the pre-change baseline byte for byte.
- **SC-003**: No private copy of the eight widgets remains in the mock-up example. The first
  estimate (at least 300 lines fewer) was revised after measurement: the widget code it held was
  about 250 lines, and the builder calls are slightly longer. Measured: 1,326 → 1,181 lines
  (research.md, Validation).
- **SC-004**: Line coverage stays above 90%.
- **SC-005**: A new screen panel (title, two gauges, a timeline) can be written in under 30 lines
  of screen code; the documentation example shows one.

## Assumptions

- **Snapshot tool**: insta is added as a development-only dependency. Its licence (Apache-2.0)
  is on the project's allow-list. CI fails on unreviewed snapshots, which is insta's default under
  `CI`.
- **Layout helpers**: the header and footer bars of the mock-ups are layouts made of pills and key
  hints. They become widgets only if they fall out naturally; otherwise they stay in the example
  until APS-15 or APS-16.
- **Out of scope**: the rounded caps use Nerd Font glyphs, as today; the fallback is APS-14.
- **Placement**: the widgets live in `apollosim-tui`. The binary's splash screen is not changed by
  this story.
