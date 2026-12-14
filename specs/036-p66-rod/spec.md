# Feature Specification: P66 rate-of-descent and P68 landing confirmation

**Feature Branch**: `aps-36-p66-rod`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-36 (epic APS-30): "As a commander, I want to take manual control in P66 and
land, so that I can fly the final metres like Armstrong did."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Take over in P66 with the ROD switch (Priority: P1)

During the automatic landing (P63, P64 or P65), the commander switches the mode control to
ATT HOLD and clicks the rate-of-descent (ROD) switch. At the next guidance pass the computer
enters P66. It holds the altitude rate it had when P66 started. Each further click changes that
rate by 1 ft/s: DESCENT+ slows the descent and DESCENT− speeds it up. The throttle follows the
commanded rate, and V06N60 shows the horizontal velocity, altitude rate and altitude every second.

**Why this priority**: this is the story itself, Armstrong's landing.

**Independent Test**: fly to P65, switch to ATT HOLD, click, then check P66 and the altitude rate.

**Acceptance Scenarios**:

1. **Given** P65 in ATT HOLD, **When** one DESCENT− click comes, **Then** P66 starts within one
   pass and the commanded rate is the rate at entry minus 1 ft/s.
2. **Given** P66, **When** five DESCENT+ clicks come, **Then** the commanded rate rises by exactly
   5 ft/s. Ten seconds after each change, the altitude rate is within 0.3 m/s of the new rate.
3. **Given** P65 in ATT HOLD without a click, or ROD clicks in AUTO, **Then** P65 continues.

---

### User Story 2 - Fly the attitude with the hand controller (Priority: P1)

In ATT HOLD, deflecting the hand controller turns the LM at a commanded rate: 20°/s at full
deflection, finer near the centre. Releasing the controller holds the new attitude.

**Independent Test**: deflect pitch fully for 1 s, release, and measure the attitude change.

**Acceptance Scenarios**:

1. **Given** ATT HOLD, **When** pitch is fully deflected for 1 s, **Then** the attitude turns
   20° (±2°). After release it holds within the deadband.

---

### User Story 3 - Confirm the landing with P68 (Priority: P2)

After touchdown, the crew keys V37E68E. The computer ends the landing guidance and shuts the
engine. It holds the attitude with the 5° deadband and flashes V06N43: the latitude and
longitude of the landing point in degrees, and the altitude. PRO steadies the display, and V34
goes to P00.

**Acceptance Scenarios**:

1. **Given** the LM on the surface near the nominal site, **When** V37E68E is keyed, **Then**
   V06N43 flashes latitude 0.71° and longitude 23.71° (±0.05°), with an altitude below 0.1 nmi.
2. **Given** the flashing V06N43, **When** PRO is pressed, **Then** the display is steady.
   **When** V34 is keyed instead, **Then** the computer goes to P00.

### Edge Cases

- ROD clicks before ATT HOLD are dropped at each pass.
- Clicks in P66 count in any mode.
- P67 (auto throttle off) is not modelled.
- Touchdown detection and the LUNAR CONTACT light belong to APS-45.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: At each landing guidance pass in P63, P64 or P65, if the mode control is at ATT
  HOLD and ROD clicks came since the last pass, P66 MUST start. The commanded altitude rate MUST
  be the current altitude rate plus the clicks. Redesignation and steering MUST stop. Otherwise
  the clicks MUST be dropped.
- **FR-002**: In P66, each ROD click MUST change the commanded altitude rate by 1 ft/s.
- **FR-003**: Every second, P66 MUST command the thrust that brings the altitude rate to the
  commanded rate. This follows the flight software (RODCOMP): the time constant is 1.5 s, the
  thrust lag is compensated, the force stays between 980 and 6300 lbf, and V06N60 is refreshed.
- **FR-004**: In ATT HOLD, a hand-controller deflection MUST turn the attitude at the commanded
  rate of the flight software's linear/quadratic law, 20°/s at 42 counts.
- **FR-005**: V37E68E MUST start P68 from P63, P64, P65 or P66, as LANDJUNK does: guidance ends,
  the engine is off, the deadband is 5° and the attitude is held. V06N43 MUST flash until PRO,
  and V34 MUST go to P00.
- **FR-006**: Runs MUST be bit-identical. The APS-35 pinned states and the screenshots MUST be
  unchanged.

### Key Entities

- **Commanded altitude rate**: set at P66 entry, then moved by ROD clicks.
- **Hand-controller deflection**: counts per axis, ±42 at full deflection.
- **Landing point**: the latitude and longitude shown by N43.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: P66 starts within one pass of ATT HOLD and a click. Its commanded rate is the
  entry rate minus 1 ft/s.
- **SC-002**: Five DESCENT+ clicks raise the commanded rate by exactly 5 ft/s. Ten seconds after
  each change, the altitude rate is within 0.3 m/s of the commanded rate.
- **SC-003**: A full pitch deflection held for 1 s turns the LM 20° ± 2°, and the attitude then
  holds within the deadband.
- **SC-004**: The LM reaches the surface descending slower than 1 m/s. V06N43 then shows
  latitude 0.71° and longitude 23.71° (±0.05°), with an altitude below 0.1 nmi.
- **SC-005**: Without a click, or with clicks in AUTO, P65 continues. Runs are bit-identical,
  and the APS-35 pins and the screenshots are unchanged.

## Assumptions

- The latitude and longitude come from the Apollo 11 landing site (RLS on the pad), with the
  guidance frame's across axis taken as north and downrange as west. Apollo 11 approached flying
  west.
- The lag compensation is read as /AFC/ = A + LAG/TAU·(A − measured acceleration).
- The hand-controller rate command works in ATT HOLD only.
- The crew keys V37E68E after touchdown, because contact detection is APS-45.
