# Feature Specification: Sky, Earth and lighting

**Feature Branch**: `aps-54-sky-earth`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-54 (epic APS-50): "As a player, I want the sky and the Earth in the right place
when the LM is windows-up, so that the yaw-around is meaningful."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The Earth where it was (Priority: P1)

After the yaw-around to windows-up, the commander sees the Earth in his window, as Aldrin reported
("We've got the Earth right out our front window", SRC-06): high in the western sky of the landing
site, two-thirds lit, at its real apparent size.

**Why this priority**: the point of the story.

**Independent Test**: compute the sky for the touchdown time; put the LM windows-up in the braking
attitude; check where the Earth appears.

**Acceptance Scenarios**:

1. **Given** touchdown time, **Then** the Earth stands about 59° high in the west, about 67% lit.
2. **Given** the LM windows-up in the braking phase, **Then** the Earth is inside the window outline.
3. **Given** the Earth in view, **Then** its side toward the Sun is lit and the other dark.

---

### User Story 2 - One Sun for everything (Priority: P1)

The Sun lighting the craters comes from the same ephemeris as the Earth, the one the flown computer
used.

**Independent Test**: compare the computed Sun elevation with the mission report's.

**Acceptance Scenarios**:

1. **Given** touchdown and the start of the EVA, **Then** the Sun's elevation is within 0.5° of the
   values derived from the mission report (11.1°, 14.5°).

---

### User Story 3 - Stars when the surface is out of view (Priority: P2)

Looking away from the sunlit surface, the 37 navigation stars of the computer's catalogue appear;
when any ground is in view, the eye is adapted to it and no star shows.

**Independent Test**: render a view of pure sky and a view with ground.

**Acceptance Scenarios**:

1. **Given** a view with only sky, **Then** the stars in it are drawn.
2. **Given** a view with ground, **Then** no star is drawn.
3. **Given** the commander's window, **Then** only the window's own pixels decide.

### Edge Cases

- The Earth behind the vehicle or below the horizon: not drawn.
- A star behind the Earth: hidden by it.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Sun and Earth directions MUST follow the flown computer's ephemeris (LSPOS) and
  lunar orientation (MOONMX) with their 1969–1970 constants (SRC-01), at the mission time counted
  from the launch epoch of the pad load (SRC-26).
- **FR-002**: The Earth MUST be placed at the mean Earth–Moon distance and drawn at its apparent size
  from the site, lit on the Sun's side; its phase (lit fraction) MUST be given.
- **FR-003**: The 37 navigation stars (SRC-01) MUST be drawn as single bright pixels only when no
  ground is in view, and not where the Earth is.
- **FR-004**: The view's Sun MUST be the ephemeris Sun at touchdown.
- **FR-005**: Everything MUST be deterministic (exactly rounded operations, the computer's trig).
- **FR-006**: The 100×36 window MUST still render within 8 ms.

### Key Entities

- **Sky**: Sun and Earth directions at the site, Earth phase and angular radius.
- **Star catalogue**: the 37 directions.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Sun elevation within 0.5° of 11.1° at touchdown and of 14.5° at the start of the EVA.
- **SC-002**: Earth about 59° high, azimuth west, 67% lit, inside the window when windows-up.
- **SC-003**: Stars drawn in a pure-sky view, none with ground in view.
- **SC-004**: Window within 8 ms; snapshots and screenshots unchanged.

## Assumptions

- The Moon's physical libration (pad-loaded vector 504LM) and the Sun's parallax are left out, as the
  computer's own ephemeris leaves out the latter; the Earth is at the mean distance.
- The simulation frame is X up, Y north, Z west at the site, as the simulation already assumes.
- The views are not yet in the cockpit (APS-72).
