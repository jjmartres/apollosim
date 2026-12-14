# Feature Specification: Procedural lunar terrain in perspective

**Feature Branch**: `aps-52-terrain-view`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-52 (epic APS-50): "As a commander, I want to see the surface and its craters
move as I descend, so that I can pick a landing site visually."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See the surface from the LM (Priority: P1)

Through the commander's window, the player sees the lunar surface as the LM sees it, from its
position and attitude: black sky above a horizon that drops lower the higher the LM flies, and the
ground with its craters below. The ground is the same one the landing radar measures.

**Why this priority**: the window view of the epic starts here.

**Independent Test**: render the view from known positions and attitudes and check where the
horizon falls.

**Acceptance Scenarios**:

1. **Given** the LM level at 100 m, 2 km or 15 km, **When** the view is rendered, **Then** the
   horizon lies below the window's centre line by the dip for that altitude, within one pixel.
2. **Given** the LM pitched 45° forward at 2 km, **Then** the ground fills the lower part of the
   window and the sky the upper part.
3. **Given** the horizon crossing a pixel, **Then** that pixel blends sky and ground (a smooth
   horizon edge).

---

### User Story 2 - Read the relief from the sunlight (Priority: P1)

Craters are lit as on 20 July 1969: the Sun low (about 11°) in the east, behind the LM flying west.
Walls facing the Sun are bright, walls facing away are dark, and flat ground is mid-grey.

**Why this priority**: low-sun shading is how the crew read the terrain.

**Independent Test**: render a crater from above and compare its two inner walls.

**Acceptance Scenarios**:

1. **Given** a crater seen from above, **Then** its inner wall facing the Sun (its far, western
   wall, lit from the east) is brighter than its eastern wall.
2. **Given** flat ground, **Then** it shows a mid-grey of the theme's ramp.

---

### User Story 3 - Fly over West crater (Priority: P2)

As on Apollo 11, a fresh crater 180 m across, with a field of boulders up to a few metres,
lies on the ground track 400 m before the landing site.

**Why this priority**: the landmark of the Apollo 11 landing, a hazard to avoid.

**Independent Test**: query the terrain around the site.

**Acceptance Scenarios**:

1. **Given** the terrain, **Then** a crater of 90 m radius lies 400 m uprange of the site, seen by
   the landing radar.
2. **Given** the ground from its rim to 200 m beyond, **Then** boulders up to 2.5 m stand there, and
   none in the clear disc around the site.

### Edge Cases

- Looking above the horizon (pitched up, or at high altitude): only sky.
- Pixels far away cover more ground than the small craters: those craters are left out, so they do
  not flicker (aliasing control).
- The LM below the landing-site sphere (a test's default state): only ground or only sky, no failure.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The view MUST be rendered from the LM position and attitude: looking along the
  vehicle's forward axis, its up axis up, with a 70° horizontal field of view (placeholder until
  APS-53 sets the window geometry).
- **FR-002**: The ground MUST be the landing-site sphere, so the horizon dip follows from altitude;
  relief shades the ground but does not hide it (no cast shadows, no occlusion).
- **FR-003**: Each displayed pixel MUST take the shading of the ground point its centre sees; pixels
  crossed by the horizon MUST blend sky and ground by the share of four sub-rays that hit.
- **FR-004**: Shading MUST follow the terrain's slope against the Sun direction (Lambert), with a small
  ambient for slopes facing away, flat ground at the Sun's elevation giving a mid-grey, in the theme's
  void-to-glow ramp; the sky MUST be the theme's void.
- **FR-005**: The Sun MUST stand at the Apollo 11 landing elevation (11.1°, derived from SRC-08 §11) in the east.
- **FR-006**: The terrain MUST give its height and slope prefiltered for a footprint: craters and
  boulders smaller than the footprint are left out; at zero footprint the height MUST equal the
  terrain height plus the boulders within 1e-9 m. The view MUST use the pixel's footprint (distance ×
  pixel angle / cosine of incidence).
- **FR-007**: The terrain MUST include West crater (radius 90 m, 400 m uprange of the site) in its
  height, and a boulder field of heights 0.3 to 2.5 m from its rim to 200 m beyond, none in the clear
  disc.
- **FR-008**: Everything in the terrain MUST stay a pure function of seed and place, built from
  exactly rounded operations.
- **FR-009**: Runs whose radar sees West crater MUST be re-pinned, with that reason; others MUST stay
  bit-identical.
- **FR-010**: The 100×36-cell view MUST render within 8 ms in release builds at the P64 approach and at
  150 m.

### Key Entities

- **Camera**: the LM position and attitude, the field of view.
- **Sun**: its direction at the site.
- **Surface sample**: height and slope at a place, prefiltered for a footprint.
- **West crater**: centre, radius, boulder field.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The horizon falls on the expected row within one pixel at 100 m, 2 km and 15 km.
- **SC-002**: A crater's sunward wall renders brighter than its opposite wall.
- **SC-003**: Where the footprint exceeds the small craters, the prefiltered height equals the large
  craters' height; at zero footprint it equals the full height within 1e-9 m.
- **SC-004**: West crater and its boulders are where FR-007 says; no boulder in the clear disc.
- **SC-005**: The view renders in under 8 ms at the approach and at 150 m (benchmark); snapshots and
  screenshots unchanged; runs deterministic.

## Assumptions

- The Sun's azimuth is due east (the site is 0.7° from the equator); the Moon does not turn during a
  run.
- The window geometry (eye point, field of view, mask, LPD scale) comes with APS-53; the view is not
  yet in the cockpit, which keeps its pre-flight window until the descent scenario (APS-72).
- West crater is placed relative to the site as it lay relative to Apollo 11's landing point
  (SRC-06); the real target lay near it, the simulated target keeps its clear disc.
