# Feature Specification: Responsive layout and minimum terminal size

**Feature Branch**: `aps-15-responsive-layout`

**Created**: 2026-12-11

**Status**: Draft

**Input**: Roadmap story APS-15 (epic APS-10, depends on APS-12): "As a player, I want the layout
to adapt to my terminal size, so that it works on a laptop as well as on a large screen."
Acceptance criteria:
- layouts are defined for 120×36 (compact) and 160×48 (full);
- below the minimum size, a clear "terminal too small" screen shows the required size;
- `tab` switches the main view (window / DSKY focus) in compact mode.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The cockpit fits a large screen (Priority: P1)

On a terminal of at least 160 columns by 48 rows, the player sees the whole cockpit, as in the
mock-ups:
- a header bar;
- the commander's window on the left and the DSKY on the right;
- a row of four instrument panels (FDAI, ALT · ALT RATE, PROPULSION, MISSION LOG);
- a footer listing the keys.

Today the window panel holds the pre-flight information (mission clock, run state, theme,
display mode). The other panels name the part of the roadmap that will fill them. `tab` moves the
focus between the window and the DSKY.

**Why this priority**: it is the frame every later epic draws into (DSKY, instruments, out-the-
window view). It replaces the bare splash.

**Independent Test**: draw the screen at 160×48; every panel title is present in the expected
region, and the pre-flight information shows in the window panel.

**Acceptance Scenarios**:

1. **Given** a 160×48 terminal, **When** the simulator runs, **Then** the header, window, DSKY, the
   four instrument panels and the footer are all visible and do not overlap.
2. **Given** the full layout, **When** the player presses `tab`, **Then** the focus moves from the
   window to the DSKY (its title marker becomes `◆` and its border takes the accent colour), and
   back on the next press.
3. **Given** a terminal larger than 160×48, **When** drawn, **Then** the panels grow to use the
   space; the DSKY keeps its width and the instruments their height.
4. **Given** the mission clock running, **When** drawn, **Then** the header shows the MET, the run
   state and the time warp, and the pre-flight panel shows them too.

---

### User Story 2 - A compact cockpit for a laptop (Priority: P2)

On a terminal from 120×36 up to (but not including) 160×48, there is not enough room for the
window and the DSKY side by side. The cockpit shows one of them at a time, full width, and `tab`
swaps them. The instrument row is shorter. The header names the view shown.

**Why this priority**: laptops at normal font sizes often give about 120×36. It needs the full
layout's panels (US1) first.

**Independent Test**: draw at 120×36; only one main view is visible; after `tab`, the other one
is; the four instrument panels and the footer are still there.

**Acceptance Scenarios**:

1. **Given** a 120×36 terminal, **When** the simulator starts, **Then** the window view fills the
   main area and the DSKY is not drawn.
2. **Given** the compact layout, **When** the player presses `tab`, **Then** the DSKY view
   replaces the window view, and the next press brings the window back.
3. **Given** a terminal of 159×48 or 160×47, **When** drawn, **Then** the compact layout is used.
4. **Given** the player switched to the DSKY in compact mode, **When** the terminal grows to
   160×48, **Then** the full layout shows both, with the focus on the DSKY.

---

### User Story 3 - A clear message when the terminal is too small (Priority: P3)

Below 120×36, the cockpit cannot be drawn readably. The player sees a centred message instead. It
gives the current size, the minimum (120×36), the size for the full layout (160×48), and says
how to quit.

**Why this priority**: it avoids a garbled screen, but most players will be above the minimum.

**Independent Test**: draw at 100×30; the message names 100×30, 120×36 and 160×48; `q` still
quits.

**Acceptance Scenarios**:

1. **Given** a 100×30 terminal, **When** drawn, **Then** the screen says the terminal is too
   small, shows "100×30", the minimum "120×36" and the full size "160×48".
2. **Given** the too-small screen, **When** the player presses `q`, **Then** the simulator quits.
   Time keeps running, and `space`, `+`/`-` and `t` keep working.
3. **Given** the too-small screen, **When** the terminal is resized to 120×36, **Then** the compact
   cockpit is drawn on the next frame.
4. **Given** a tiny terminal (1×1 or 0 rows), **When** drawn, **Then** nothing panics.

### Edge Cases

- A size exactly at a threshold (120×36, 160×48) uses the larger layout.
- Width above a threshold but height below it (200×40): both dimensions must reach a threshold,
  so 200×40 is compact.
- Resizing while paused redraws immediately in the new layout.
- `tab` on the too-small screen still switches the view that will be shown.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The screen MUST use the full layout when the terminal is at least 160×48, the compact
  layout when it is at least 120×36 but not 160×48, and the too-small screen otherwise.
- **FR-002**: The full layout MUST place:
  - a one-row header at the top;
  - a one-row footer at the bottom;
  - an instrument row 11 rows high above the footer, split into FDAI (34), ALT · ALT RATE (34),
    PROPULSION (36) and MISSION LOG (the rest);
  - between header and instruments, the window (the rest of the width) and the DSKY (61 columns).
- **FR-003**: The compact layout MUST place:
  - the same header and footer;
  - an instrument row 9 rows high, split into four panels of 28, 30 and 30 columns plus the rest;
  - the selected main view (window or DSKY) over the full width between them.
- **FR-004**: `tab` MUST toggle the main view between window and DSKY. In compact mode it changes
  which view is drawn; in full mode it changes which panel has the focus.
- **FR-005**: The too-small screen MUST show the current size, the minimum size and the full-layout
  size, and keep every key working.
- **FR-006**: Layout regions MUST never overlap and MUST stay inside the terminal, for any size.
- **FR-007**: The header MUST show the application name, the main view in compact mode, the run
  state, the time warp, the flavor and the MET. The footer MUST list space, +/−, tab, t and q.
- **FR-008**: Panels not yet implemented MUST show a placeholder naming the roadmap epic that will
  fill them (DSKY: APS-20, FDAI and tapes: APS-60, propulsion: APS-40, mission log: APS-70).
- **FR-009**: The layout MUST be computed by a reusable function, so that later screens use the
  same regions.

### Key Entities

- **Layout mode**: Full, Compact or TooSmall, from the terminal size.
- **Main view**: Window or DSKY; toggled by `tab`.
- **Cockpit regions**:
  - header, footer and the four instrument panels;
  - the window and the DSKY, each present or absent depending on mode and view.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: At every size from 120×36 to 200×60, every cockpit region is inside the screen and no
  two regions overlap (checked exhaustively).
- **SC-002**: At 160×48 the regions match the mock-up cockpit: DSKY 61 columns wide, instruments
  11 rows high.
- **SC-003**: At every size below 120×36, including 0×0, the too-small screen is drawn without
  error and shows the three sizes whenever the screen has room for them.
- **SC-004**: After a resize, the new layout is on screen within one frame.

## Assumptions

- The pre-flight content (clock, state, theme, display) stays until real cockpit content arrives.
  The splash title and version move to the header and the pre-flight panel.
- The mock-up example keeps its own fixed 160×48 drawing; it is not rebuilt on the layout
  function here.
- The help overlay is APS-16; the footer is the only key reference here.
