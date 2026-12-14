# Feature Specification: Touchdown detection and landing assessment

**Feature Branch**: `aps-45-touchdown`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-45 (epic APS-40): "As a player, I want to know whether my landing was safe,
so that I can improve."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See LUNAR CONTACT and know the landing is safe (Priority: P1)

The player flies the last metres in P66. When one of the lunar-surface-sensing probes, which hang
5.6 ft below three of the four footpads, touches the ground, the LUNAR CONTACT light comes on and
stays on. A moment later the first footpad reaches the ground: the vehicle comes to rest and the
landing is assessed. A gentle landing like Apollo 11's (1.7 ft/s down, 2.1 ft/s sideways) on level
ground is nominal.

**Why this priority**: this is the end of every descent; without it the vehicle falls through the
surface.

**Independent Test**: fly the P66 landing from the pre-PDI orbit and check the light, the rest and
the nominal outcome.

**Acceptance Scenarios**:

1. **Given** a descent in P66, **When** a probe tip reaches the ground, **Then** LUNAR CONTACT is lit
   and stays lit.
2. **Given** LUNAR CONTACT lit, **When** the first footpad reaches the ground, **Then** the vehicle
   stops moving, the computer keeps running and the outcome is decided.
3. **Given** a touchdown at 1.7 ft/s down and 2.1 ft/s sideways, upright on level ground, **Then**
   the outcome is nominal.

---

### User Story 2 - Learn why a landing was not safe (Priority: P1)

The landing is judged against the landing gear's design limits: the touchdown velocity envelope, the
attitude and attitude rates, the slope under the footpads and the rocks or holes under them. Too
fast is a crash; too steep, too tilted or sliding too fast is a tip-over; outside the design
envelope but survivable is a hard landing.

**Why this priority**: the outcome only teaches if it tells why.

**Independent Test**: place the vehicle just above the ground in each condition and check the
outcome and its reason.

**Acceptance Scenarios**:

1. **Given** a touchdown at 14 ft/s down, **Then** the outcome is a crash.
2. **Given** a touchdown at 8 ft/s down and 3 ft/s sideways, **Then** the outcome is a hard landing.
3. **Given** a touchdown on a 15° slope, **Then** the outcome is a tip-over.
4. **Given** a footpad landing on a rock higher than 24 in, **Then** the outcome is at least a hard
   landing.

---

### User Story 3 - End without landing: abort or empty tanks (Priority: P2)

If the crew presses ABORT or ABORT STAGE before touchdown, the descent ends as an abort. If the
descent propellant runs out before touchdown, it ends as fuel exhausted.

**Why this priority**: the two other ways a descent ends; needed for a complete scoring later.

**Independent Test**: press ABORT in flight, or fly with an almost empty tank, and check the outcome.

**Acceptance Scenarios**:

1. **Given** a descent, **When** the crew presses ABORT, **Then** the outcome is abort.
2. **Given** a descent, **When** the descent propellant runs out above the ground, **Then** the
   outcome is fuel exhausted.

### Edge Cases

- The forward (+Z, ladder) leg has no probe: touching with it first does not light LUNAR CONTACT
  before touchdown.
- A probe touches a boulder before the ground: LUNAR CONTACT lights on the boulder.
- Once decided, the outcome never changes, even if the crew presses ABORT afterwards.
- Within the clear disc around the landing site there are no boulders, so a nominal landing stays
  possible.
- Far from the site (the far side of the Moon), the ground is the landing-site sphere.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The vehicle MUST have four footpads, on its forward (+Z), aft (−Z), right (+Y) and left
  (−Y) axes, 167.57 in from its long axis, below the descent engine [SRC-28].
- **FR-002**: Probes 5.6 ft long MUST hang below the aft, right and left footpads; none on the
  forward one (LM-5) [SRC-28].
- **FR-003**: LUNAR CONTACT MUST light when any probe tip reaches the ground (terrain plus boulders)
  and stay lit.
- **FR-004**: Touchdown MUST be the first step at which any footpad reaches the ground; the vehicle
  MUST then come to rest (velocity and rates zero, position and attitude held) while the computer
  keeps running.
- **FR-005**: At touchdown the landing MUST be assessed from the vertical and horizontal velocity,
  the tilt of the long axis from the local vertical, the body rates, the effective slope of the
  plane through the four footpads' ground points (boulders included) and the boulder under each
  footpad.
- **FR-006**: The outcome MUST be the first that applies: crash above 1.35 × 10 ft/s down; tip-over
  above 12° effective slope, above 12° tilt or above 1.35 × 4 ft/s sideways; hard landing outside
  the 10-7-4 envelope (up to 7 ft/s down with up to 4 ft/s sideways, from 7 to 10 ft/s down with
  up to 4/3 × (10 − down) ft/s sideways), above 5.7° tilt, above 6°/s pitch or roll rate or with a
  boulder above 24 in under a footpad; otherwise nominal [SRC-28].
- **FR-007**: Pressing ABORT or ABORT STAGE before touchdown MUST end the descent as an abort.
- **FR-008**: The descent propellant running out before touchdown MUST end the descent as fuel
  exhausted.
- **FR-009**: The outcome MUST NOT change once decided; the assessment MUST report the measured
  values with it.
- **FR-010**: The terrain MUST include boulders 0.2 to 1.5 m high, a pure function of the seed and
  the position, identical on every platform, none within the clear disc around the site.
- **FR-011**: Boulders MUST NOT change the landing radar or the terrain height used elsewhere, so the
  runs pinned before this story stay bit-identical.
- **FR-012**: The crew's controls MUST be settable on the simulation, so a scenario can press ABORT.

### Key Entities

- **Landing gear**: four footpads, three probes, their positions on the vehicle.
- **Touchdown**: the LUNAR CONTACT light, the outcome once decided and the values it was decided on.
- **Outcome**: nominal, hard landing, tip-over, crash, abort, fuel exhausted.
- **Boulders**: rocks on the terrain, felt by the footpads and probes only.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The P66 landing from the pre-PDI orbit ends nominal, LUNAR CONTACT lit before
  touchdown with the probe at the ground, and the vertical rate at touchdown below 3 ft/s.
- **SC-002**: Each of the six outcomes is reached by its scenario: crash at 14 ft/s, hard landing at
  8 ft/s down and 3 ft/s sideways, tip-over on a 15° slope, abort, fuel exhausted, nominal at
  1.7 ft/s down and 2.1 ft/s sideways.
- **SC-003**: No boulder within the clear disc around the site; boulder heights between 0.2 and
  1.5 m; the same values on every platform.
- **SC-004**: The pinned P63 high-gate and P65 low-gate runs stay bit-identical; runs stay
  deterministic; screenshots are unchanged.

## Assumptions

- The footpad depth below the engine gimbal pivot is a placeholder: the 19 in skirt clearance
  [SRC-28] plus a nozzle exit 1.5 m below the pivot (a gap, like the mass layout).
- The vehicle comes to rest at touchdown: no strut stroke, sliding or toppling motion is simulated;
  the outcome describes what would happen.
- The 1.35 ultimate safety factor of the gear [SRC-28] sets the crash and sliding tip-over limits;
  the 3σ touchdown conditions (5.69° pitch, 5.72° roll, 6°/s) set the hard-landing attitude limits;
  the 12° effective slope sets the tip-over limit.
- Velocities are relative to the non-rotating Moon of the simulation.
- The light and the outcome are made available to the screens; showing them is for the instrument
  and scenario stories (APS-64, APS-72, APS-73).
- The APS-36 P66 run now stops at touchdown; its final state pin changes with that reason.
