# Feature Specification: P64 approach and Landing Point Designator redesignation

**Feature Branch**: `aps-35-p64-approach`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-35 (epic APS-30): "As a commander, I want to read the LPD angle on the DSKY
and redesignate the landing site with the hand controller, so that I can avoid hazardous
terrain."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Read the landing point designator (Priority: P1)

At high gate the computer enters P64 and flashes V06N64. R1 shows the time left for
redesignation and the LPD angle. R2 shows the altitude rate and R3 the altitude. The commander
reads the angle on the window's LPD scale to see where the computer is taking the LM. Through
the approach the computer keeps the window turned toward the site.

**Why this priority**: the LPD is how the crew sees the landing site the computer has chosen.

**Independent Test**: fly from the pre-PDI state through high gate and read N64 against the
geometry of the LM and the site.

**Acceptance Scenarios**:

1. **Given** high gate, **When** P64 starts, **Then** V06N64 flashes. After PRO it is shown,
   steady, at each guidance pass.
2. **Given** P64, **When** the passes go by, **Then** the redesignation time counts down from 99
   and reaches 0 two passes before the frame freezes. The LPD angle lies between 25° and 65°, and
   the site lies within 2° of the line that angle defines through the window.
3. **Given** the braking phase, **When** guidance points the thrust, **Then** the window faces
   up. In the approach it turns toward the site.

---

### User Story 2 - Redesignate the landing site (Priority: P1)

After PRO at V06N64, each hand-controller click moves the landing site until the redesignation
time runs out: 2° in azimuth per roll click and 0.5° in elevation per pitch click (forward is
farther). Guidance then flies to the new site, and the LPD angle follows it.

**Why this priority**: this is the story itself: avoiding the boulder field.

**Independent Test**: during P64, give five right clicks and measure the site's bearing change
as seen from the LM.

**Acceptance Scenarios**:

1. **Given** P64 after PRO, mode AUTO, **When** five +roll clicks come, **Then** the site moves
   10° in azimuth (±0.2°) as seen from the LM, and guidance heads for it.
2. **Given** a −pitch (forward) click, **Then** the site moves 0.5° farther in elevation.
3. **Given** ATT HOLD, or before PRO, or once the redesignation time is zero, **When** clicks
   come, **Then** the site does not move.
4. **Given** a click that would put the line of sight near the horizon, **Then** the line is held
   at least slightly below the horizon.

---

### User Story 3 - Landing radar in position 2 (Priority: P2)

About 6 s before high gate the computer commands the radar antenna to position 2. It ignores the
radar while the antenna moves, then uses the position-2 beam. After high gate it rejects altitude
data that differ from its own by more than 200 ft plus an eighth of the altitude.

**Independent Test**: watch the antenna command, the radar position and the altitude updates
around high gate.

**Acceptance Scenarios**:

1. **Given** the run, **When** the time to go passes −68 s in the braking phase, **Then**
   position 2 is commanded and reached within 22 s, and updates resume.
2. **Given** after high gate, **When** ΔH exceeds 200 ft + H/8, **Then** no update is made.

---

### User Story 4 - P65 at low gate (Priority: P2)

At the end of the approach phase (time to go −12 s) the computer enters P65 and shows V06N60. It
nulls the velocity toward a 3 ft/s descent with a 10 s time constant.

**Acceptance Scenarios**:

1. **Given** the nominal run, **When** the approach ends, **Then** P65 starts 140–190 s after P64
   at an altitude of 20–120 m. The ground speed is below 10 m/s and the LM is within 300 m of the
   site.
2. **Given** P65, **When** 20 s pass, **Then** the velocity is within 0.5 m/s of 3 ft/s straight
   down.

### Edge Cases

- No PRO at V06N64: no redesignation, and the display keeps flashing until the time runs out,
  after which it is shown steady.
- The crew's P66 selection (attitude-hold switch, ROD clicks) is APS-36; touchdown is APS-45.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: On entering P64, the time to go MUST be increased by 110 s (DELTTFAP) beyond the
  braking phase's end.
- **FR-002**: The guidance MUST give the autopilot a window direction: up in the braking phase,
  and in the approach a blend of downrange and the line of sight to the site (EXNORM). The
  autopilot MUST turn the window toward it about the thrust axis.
- **FR-003**: N64 MUST show the redesignation time (clamp(−TTF − 34 s, 0, 99)) and the LPD angle
  (arcsin of the line of sight on the thrust axis, in degrees, rounded) in R1, the altitude rate
  in R2 and the altitude in R3. V06N64 MUST flash until PRO, then be shown steady each pass.
- **FR-004**: Clicks MUST move the site as REDESIG does: 2° azimuth per roll click and 0.5°
  elevation per pitch click. Clicks count only in AUTO, after PRO and while time is left. The
  line of sight MUST stay at least 0.02 below the horizontal, and the site MUST stay at its radius.
- **FR-005**: At braking time to go −68 s, LR position 2 MUST be commanded. Radar readings with
  the antenna moving MUST be ignored. After high gate the reasonableness test MUST apply.
- **FR-006**: At approach time to go −12 s, P65 MUST start with V06N60 and velocity nulling
  toward V2FG with TAUVERT.
- **FR-007**: Runs MUST be bit-identical, and the default player run MUST be unchanged.

### Key Entities

- **Landing site**: moves with redesignation.
- **Redesignation**: enabled flag, time left, pending azimuth and elevation increments.
- **Window direction**: the attitude reference about the thrust axis.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In the closed loop, position 2 is reached within 22 s of the command, and updates
  resume in position 2.
- **SC-002**: The P64 time to go starts within 2 s of −172 s. N64's time counts down from 99 to
  0. The LPD angle stays within 25–65°, with the site within 2° of the LPD line.
- **SC-003**: Five azimuth clicks move the site 10° ± 0.2° in bearing from the LM. Clicks in ATT
  HOLD, before PRO or after the time runs out move nothing.
- **SC-004**: P65 starts 140–190 s after P64, at 20–120 m altitude, below 10 m/s ground speed and
  within 300 m of the site. Twenty seconds later the velocity is within 0.5 m/s of V2FG.
- **SC-005**: Runs are bit-identical. The braking-phase run still meets APS-34's ranges (re-pinned),
  and the screenshots are unchanged.

## Assumptions

- The flight software's step sizes are followed (azimuth 2°, elevation 0.5°). The roadmap states
  them the other way round.
- HIGATASK's moment is taken as the braking time to go passing −68 s (6 s before −62 s).
- P66 selection and its law are left to APS-36. The ENTER recycle and V34 at N64 are not
  modelled.
- The Moon does not rotate. The LPD scale on the window is the angle of the line of sight from the
  thrust axis.
