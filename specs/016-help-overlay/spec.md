# Feature Specification: Help overlay and key bindings

**Feature Branch**: `aps-16-help-overlay`

**Created**: 2026-12-11

**Status**: Draft

**Input**: Roadmap story APS-16 (epic APS-10, depends on APS-12): "As a new player, I want an
in-app help screen, so that I can learn the controls without leaving the simulator." Acceptance
criteria:
- `?` toggles an overlay listing every key binding by context;
- the footer bar always shows the most relevant bindings for the current screen.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Help without leaving the simulator (Priority: P1)

A new player presses `?`. A panel opens over the middle of the screen and lists every key the
simulator understands, grouped by context:
- **Mission**: pause, time warp;
- **View**: switch the main view, change the theme;
- **General**: help, quit.

Each line gives the key and what it does. Pressing `?` again, or `Esc`, closes it. The mission
clock keeps running underneath.

**Why this priority**: it is the story's core. Without it, the only reference is `--help`,
outside the simulator.

**Independent Test**: press `?`; the overlay shows the three headings and every key; press `?`
again and it is gone.

**Acceptance Scenarios**:

1. **Given** the cockpit, **When** the player presses `?`, **Then** an overlay titled "Help" shows
   the Mission, View and General headings and, under them, every key binding with its action.
2. **Given** the overlay open, **When** the player presses `?` or `Esc`, **Then** it closes. `Esc`
   does not quit the simulator while the overlay is open.
3. **Given** the overlay open, **When** the player presses `space`, `+`, `-`, `tab` or `t`, **Then**
   the action happens as usual underneath, and the overlay stays open.
4. **Given** the overlay open, **When** the player presses `q`, **Then** the simulator quits.
5. **Given** the overlay open, **When** time passes, **Then** the mission clock keeps advancing
   (unless paused).

---

### User Story 2 - The footer shows the keys that matter here (Priority: P2)

The footer bar at the bottom of the cockpit shows the most useful keys for the current screen,
always ending with `? help` and `q quit`. While the overlay is open, it shows how to close it.

**Why this priority**: the footer is the everyday reminder; the overlay is the full reference.

**Independent Test**: look at the footer on the cockpit, then with the overlay open; it changes
accordingly and always includes `? help` or `? close`.

**Acceptance Scenarios**:

1. **Given** the cockpit, **When** drawn, **Then** the footer lists `space pause`, `+/- warp`,
   `tab view`, `t theme`, `? help`, `q quit`.
2. **Given** the overlay open, **When** drawn, **Then** the footer lists `?/esc close` and
   `q quit`.
3. **Given** a terminal too narrow for every footer entry, **When** drawn, **Then** whole entries
   are dropped, lowest priority first, never cut in the middle, and `? help` is kept.

---

### User Story 3 - One list of keys everywhere (Priority: P3)

The keys described in the overlay, the footer and `apollosim --help` come from a single list.
Adding or changing a key in one place updates all three, so they never disagree.

**Why this priority**: a maintenance guarantee; players see the effect as consistent help.

**Independent Test**: every key in the list appears in the overlay and in `--help`. Every footer
entry is in the list. The keys the simulator reacts to are exactly the keys in the list.

**Acceptance Scenarios**:

1. **Given** the key list, **When** `--help` is printed, **Then** its Keys section has one line per
   binding, grouped as in the overlay.
2. **Given** each key in the list, **When** pressed in the simulator, **Then** it has a visible
   effect (or quits); keys outside the list do nothing.

### Edge Cases

- The overlay on the too-small screen: it opens, clipped to the screen, and nothing panics.
- The overlay on a compact layout: it fits within 120×36.
- `?` typed with Shift on layouts where `?` needs it: shifted key presses count the same.
- Key repeats of `?` toggle like presses; releases are ignored.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `?` MUST toggle a help overlay, centred, over the current screen.
- **FR-002**: The overlay MUST list every key binding, grouped under context headings (Mission,
  View, General), with the key in bold and the action in plain text.
- **FR-003**: While the overlay is open:
  - `?` and `Esc` MUST close it (`Esc` does not quit);
  - `q` MUST quit;
  - all other bindings MUST act as usual.
- **FR-004**: The overlay MUST fit inside the screen at 120×36 and be clipped, without errors, at
  any smaller size.
- **FR-005**: The footer MUST show the bindings marked for the footer in the current state, with
  `? help` and `q quit` always present. With the overlay open, it shows `?/esc close` and
  `q quit`.
- **FR-006**: When the footer does not fit, whole entries MUST be dropped, lowest priority first;
  `? help` and `q quit` MUST be the last to go.
- **FR-007**: The overlay, the footer and the Keys section of `--help` MUST be produced from one
  key-binding list.
- **FR-008**: The keys handled by the simulator MUST be exactly the keys in the list.

### Key Entities

- **Key binding**: keys as shown (e.g. `+ or =, -`), short footer label (e.g. `+/-`), action
  text, context, footer priority (if shown in the footer).
- **Context**: a named group of bindings (Mission, View, General; later DSKY and others).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the bindings in the list appear in the overlay and in `--help`.
- **SC-002**: The overlay opens or closes on the next frame after `?` (within 1/30 s).
- **SC-003**: At 120×36 and 160×48, the whole overlay is visible; at every smaller size down to
  0×0 it draws without error.
- **SC-004**: At any width from 40 to 200 columns, the footer contains only whole entries and
  includes `? help` whenever it has at least 20 columns.

## Assumptions

- Only the cockpit screen exists today, so "current screen" means cockpit or cockpit with the
  overlay open. Later screens (mission select, DSKY input) add their contexts and footer entries
  to the same list.
- The overlay does not pause the simulation; the player can pause with `space`.
- Mouse support is out of scope.
