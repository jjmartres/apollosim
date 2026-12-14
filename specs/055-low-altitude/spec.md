# Feature Specification: Low-altitude effects

**Feature Branch**: `aps-55-low-altitude`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-55 (epic APS-50): "As a commander, I want blowing dust and the LM shadow near
the ground, so that the final approach is as hard as in reality."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Blowing dust (Priority: P1)

Below about 100 ft, the descent engine blows a transparent sheet of dust radially outward, like a
thin ground fog, which grows denser as the LM descends and with more thrust: rocks and craters stay
visible through it, but the moving sheet makes the drift hard to judge (SRC-08 §4.10, §11.2.1;
SRC-06 debrief).

**Why this priority**: the defining difficulty of the last 100 ft.

**Independent Test**: render the view above and below 100 ft, at several thrusts and times.

**Acceptance Scenarios**:

1. **Given** the LM above 100 ft, **Then** the view is unchanged.
2. **Given** the LM below 100 ft, **Then** the ground is veiled, more with more thrust, and the
   ground is still visible.
3. **Given** two instants, **Then** the dust pattern has moved outward.

---

### User Story 2 - The LM's shadow (Priority: P1)

The LM's shadow lies on the ground where the Sun puts it: ahead, downrange, 10.9° below the
horizontal, gear and both stages distinguishable, as Aldrin saw it from about 260 ft (SRC-06).

**Independent Test**: render the view low over the site in the final-descent attitude, looking
downrange.

**Acceptance Scenarios**:

1. **Given** the LM low over the site, upright, **Then** the ground opposite the Sun is darkened in
   the LM's shape, and it is in the commander's window.
2. **Given** the LM high up, **Then** the shadow is smaller than a pixel and not drawn.

### Edge Cases

- No thrust: no dust, even low.
- Shadow points beyond the horizon: none drawn.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Dust MUST appear only below 100 ft above the ground and grow toward the ground.
- **FR-002**: Its opacity MUST be proportional to the thrust fraction and stay below full (ground
  visible).
- **FR-003**: The dust MUST move radially outward from under the LM with time, its streaks smaller
  than a pixel left out.
- **FR-004**: The LM's shadow MUST be cast from its outer shape (two stages, four legs, four
  footpads; overall dimensions from SRC-29 figure 1 and SRC-28) along the Sun's direction.
- **FR-005**: Shadowed ground MUST receive the ambient light only.
- **FR-006**: Both effects MUST be options of the views, passed through by the commander's window.
- **FR-007**: Deterministic; the 100×36 window within 8 ms.

### Key Entities

- **LM shape**: the outer volumes, body axes.
- **Dust**: thrust fraction and time.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Above 100 ft, images identical with and without dust.
- **SC-002**: Below, the image change at 90% thrust exceeds that at 30%.
- **SC-003**: The shadow darkens the ground downrange in the final-descent attitude, inside the
  window.
- **SC-004**: Window within 8 ms; snapshots and screenshots unchanged.

## Assumptions

- The dust's maximum opacity, radial reach, streak size and speed are placeholders (no measurement
  in the sources); the onset (100 ft) and the thrust proportionality are sourced.
- The split between descent and ascent stages and the ascent stage's depth are placeholders within
  the overall dimensions of SRC-29.
- The shadow falls on the reference sphere, as the view's rays do; the dust does not cast or receive
  it.
- The views are not yet in the cockpit (APS-72).
