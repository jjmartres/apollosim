# Feature Specification: LPD reticle and window geometry

**Feature Branch**: `aps-53-lpd-window`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-53 (epic APS-50): "As a commander, I want the LPD scale on the window to
match the angle shown on the DSKY, so that I can see where the computer is taking me."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Look through the commander's window (Priority: P1)

The player sees the surface through the outline of the commander's forward window, as from the
commander's design eye: about 10° above to 65° below the forward direction, and from about 13° right
to 80° left. Outside the outline is the cabin.

**Why this priority**: the frame every later view element sits in.

**Independent Test**: render the window and check which pixels are cabin and which are view.

**Acceptance Scenarios**:

1. **Given** the window rendered, **Then** directions inside the outline show the terrain or the sky,
   and directions outside it the cabin colour.
2. **Given** any area size, **Then** the whole outline fits in the area.

---

### User Story 2 - Read the LPD angle on the window (Priority: P1)

A vertical scale graduated in degrees below the forward direction (every 5°, labelled every 10°, 0 to
65°) and a horizontal line at the forward direction are drawn on the window. The designated site is
marked where it is seen. When the computer shows an LPD angle in N64, the marker sits at that angle on
the scale.

**Why this priority**: this is how the commander finds where the computer is taking him.

**Independent Test**: place the LM in a P64-like state with the site in its X-Z plane, compute the
computer's LPD angle, and compare with where the marker falls on the scale.

**Acceptance Scenarios**:

1. **Given** the site in the vehicle's X-Z plane, **Then** the marker lies on the vertical scale at the
   computer's LPD angle, within one graduation (and in fact within one pixel).
2. **Given** the site behind the vehicle or outside the window outline, **Then** no marker is drawn.

### Edge Cases

- A very small area: the scale's labels that do not fit are skipped; nothing is drawn outside the area.
- The site off the X-Z plane (during a yaw): the marker is off the scale, where it is seen.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The window outline MUST follow figure 25 of the LM structures study guide (SRC-29),
  in visual heading and elevation from the commander's design eye.
- **FR-002**: The view MUST be aimed at the window's centre with a field of view that fits the whole
  outline in the area; terrain, outline, scale and marker MUST share one projection.
- **FR-003**: The LPD angle of a direction MUST be its angle below the body Z axis in the X-Z plane
  (SRC-18); the vertical scale MUST be graduated in it every 5° from 0 to 65° (the window's lower
  edge, SRC-18), labelled every 10°.
- **FR-004**: A horizontal line at 0° elevation MUST be graduated every 5° of heading inside the
  window.
- **FR-005**: The designated site, given in the simulation frame, MUST be marked where its line of
  sight crosses the window; not at all when behind the vehicle or outside the outline.
- **FR-006**: The 100×36-cell window MUST render within 8 ms in release builds.

### Key Entities

- **Window outline**: a closed polygon in heading and elevation.
- **Camera**: the aim and field of view, shared by every layer.
- **LPD scale**: graduations, labels.
- **Site marker**: the designated site.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The marker lies on the scale at the computer's LPD angle within one pixel.
- **SC-002**: Outside the outline every pixel is the cabin colour; inside none is.
- **SC-003**: The window renders within 8 ms at the approach (benchmark).
- **SC-004**: Snapshots and screenshots unchanged.

## Assumptions

- The eye's offset from the body axes (about 0.5 m) is ignored: the window looks from the vehicle's
  origin like the terrain view (parallax under 0.1° beyond 300 m).
- The real reticle's exact graduations are not documented in the sources at hand: 5° graduations
  labelled every 10° are a documented placeholder.
- The window is not yet in the cockpit: it joins it with the descent scenario (APS-72).
