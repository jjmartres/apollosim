# Feature Specification: Lunar environment and landing radar

**Feature Branch**: `aps-44-lunar-environment`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap story APS-44 (epic APS-40, depends on APS-41): "As the guidance computer, I want
gravity, terrain and radar measurements, so that navigation and display values are realistic."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The Moon pulls (Priority: P1)

The vehicle falls toward the Moon under its central gravity, with the gravitational parameter the
flight software used, 4.9027780 × 10¹² m³/s² [SRC-01 CONTROLLED_CONSTANTS, MUM]. Gravity adds to
whatever other forces act (the descent engine today, the RCS later), so any force model can be
flown "around the Moon".

The world is Moon-centred and does not rotate. Its X axis goes through the Apollo 11 landing site,
Z points downrange and Y cross-range, as in the computer's landing-site frame. The landing site
sits 1,735.0 km from the centre, the radius of the site loaded in LM-5's computer before launch
[SRC-26 table LM5/4.5.1-1, RLS].

**Why this priority**: without gravity there is no orbit, no descent and nothing for guidance to
fight; every later flight story needs it.

**Independent Test**: coast a vehicle in a circular orbit and on a straight drop, and compare with
the exact two-body answers.

**Acceptance Scenarios**:

1. **Given** a vehicle at the circular speed for its radius, **When** it coasts for one orbit,
   **Then** it comes back to its start, its radius never drifting by more than a metre.
2. **Given** a vehicle at rest 15 km above the landing site, **Then** it accelerates straight down
   at μ/r² (about 1.61 m/s²).
3. **Given** the engine firing as well, **Then** the acceleration is the engine's plus gravity's.

---

### User Story 2 - There is ground under the LM (Priority: P1)

The surface around the landing site has a height that varies: a sphere through the landing site,
roughened by craters of two sizes. There are small craters, tens to hundreds of metres across, and
rare large ones, a few kilometres across. Each crater is a bowl with a raised rim. A disc around the
landing site itself is left clear so a nominal landing stays possible.

The terrain is the same on every run with the same seed, and bit-identical on every platform. Any
part of the simulator can ask for the height at a point, including the future window renderer.

**Why this priority**: the radar measures the ground, and the window view and the touchdown
assessment will need the same ground.

**Independent Test**: sample heights along the ground track twice and on another seed; inspect the
clear disc, the crater depths and the value range.

**Acceptance Scenarios**:

1. **Given** the same seed, **When** the terrain is sampled at the same points, **Then** the
   heights are bit-identical; **Given** another seed, **Then** they differ somewhere along the track.
2. **Given** any point within the clear disc around the landing site, **Then** the height is
   exactly zero.
3. **Given** samples every 50 m along 400 km of ground track, **Then** heights stay within a few
   hundred metres of the reference sphere, and some samples fall inside craters (below zero).
4. **Given** a vehicle's position, **Then** its altitude above the terrain directly below it can be
   read.

---

### User Story 3 - The landing radar sees the ground (Priority: P1)

The landing radar, on the descent stage, measures the slant range along its altimeter beam and the
velocity relative to the surface on its three antenna axes [SRC-15 pp. 2–3; SRC-01 SERVICER].

- **Geometry**: the antenna has two positions, tilted as loaded in LM-5's computer [SRC-26,
  LRALPHA/LRBETA]:
  - position 1: 5°52.9′ about X, then 23°57.0′ about Y;
  - position 2: 5°49.2′ about X, then 0°2.9′ about Y.

  In the antenna frame, the altimeter beam points 20.38° off −X toward −Z [SRC-01
  CONTROLLED_CONSTANTS, HBEAMANT].
- **Antenna moves**: the computer commands position 2 (LR POSITION 2 COMMAND, channel 12 bit 13).
  The antenna takes about 5 s to get there; Apollo 11 entered P64 at 102:41:32 and the antenna
  reported position 2 at 102:41:37 [SRC-08 table 5-I]. The radar reports which position it is in
  (channel 33 bits 6 and 7), and neither while it moves.
- **Data good**: range data are good only when the altimeter beam meets the surface within
  44,000 ft. Velocity data are good within 28,000 ft. These are the slant ranges at which Apollo 11
  acquired them [SRC-08 §9.11].
- **Beam must see the ground**: Apollo 11's radar gave good data only after the face-up yaw
  [SRC-08 table 5-I, 102:37:51]. Here too, a beam that points away from the Moon sees nothing.
- **Zero Doppler**: velocity data drop out when the speed relative to the surface is almost zero.
  Apollo 11 lost the tracker briefly at 240 and 75 ft [SRC-08 §9.11].
- **Low scale**: below 2,500 ft the range low-scale bit is set [SRC-15 table I; SRC-08 table 5-I].
- **Noise**: readings carry noise, drawn from the simulation's seeded generator, so a run stays
  reproducible.

**Why this priority**: the guidance computer needs radar data to correct its altitude and velocity
(P63 after V57, APS-34); the displays will show them.

**Independent Test**: place the vehicle at chosen positions, attitudes and velocities above the
terrain and read the radar.

**Acceptance Scenarios**:

1. **Given** the LM 10,000 ft above flat ground, its +X axis vertical and the antenna in position
   2, **Then** the slant range is the altitude divided by the cosine of the beam's angle from
   vertical. It is within the noise and flagged good, and the low-scale bit is clear.
2. **Given** the same at 2,000 ft, **Then** the low-scale bit is set.
3. **Given** the beam pointing away from the Moon (the LM face-down, beam above the horizon),
   **Then** neither range nor velocity is good.
4. **Given** a slant range of 40,000 ft, **Then** range is good but velocity is not. **Given**
   50,000 ft, **Then** neither is.
5. **Given** a known velocity relative to the surface, **Then** the three axis velocities are its
   projections on the antenna axes, within the noise.
6. **Given** a hover with almost no velocity, **Then** velocity data are not good, and range data
   still are.
7. **Given** position 1 and the position 2 command, **Then** for about 5 s neither position is
   reported and nothing is good. After that, position 2 is reported and data are good again.
8. **Given** the same seed and the same flight, **Then** the radar readings are bit-identical.

---

### User Story 4 - The computer gets the radar every step (Priority: P2)

Each step, the simulation hands the computer the radar part of its sensor data and passes the
computer's position 2 command to the antenna. The computer interface grows accordingly:
- an output: LR POSITION 2 COMMAND;
- inputs: the antenna position bits and the range low-scale bit.

The interface record (ADR 0001) notes the addition.

**Why this priority**: the plumbing that lets P63 (APS-34) use the radar; nothing visible yet.

**Independent Test**: step a simulation above the terrain with a recording computer and inspect the
sensor data it receives.

**Acceptance Scenarios**:

1. **Given** a simulation above the landing site with the beam on the ground, **When** it steps,
   **Then** the computer receives good range data matching the radar's reading.
2. **Given** the computer commanding position 2, **Then** the antenna moves and the computer sees
   the position bits change.
3. **Given** the application's default simulation (at the origin), **Then** the radar sees nothing:
   no radar data is good, so nothing changes for the player.

### Edge Cases

- **Vehicle at the origin or inside the Moon**: gravity at the origin is defined as zero, not
  infinite. The radar reports nothing good.
- **Grazing beam**: the beam skims the surface beyond 44,000 ft. Range is not good, and the search
  for the ground stops at a bounded distance.
- **Beam meets a crater rim before the sphere**: the slant range is to the first surface met.
- **Antenna commanded back to position 1**: not done by the flight software in descent. The
  antenna stays in position 2 once there.
- **Noise near zero**: readings may come out slightly negative near zero velocity. Values are
  reported as measured.
- **Huge altitudes or far off the landing site**: the terrain is defined only on the near
  hemisphere. Beyond it the height is zero (the sphere).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Central gravity uses μ = 4.9027780 × 10¹² m³/s² [SRC-01] and acts on the vehicle in
  addition to any other force model. At the origin it is zero.
- **FR-002**: The simulation frame is Moon-centred and non-rotating, with X through the landing
  site, Z downrange and Y cross-range. The landing site radius is 1,735,016.74 m, the norm of LM-5's
  loaded RLS [SRC-26].
- **FR-003**: The terrain height is a pure function of the surface point and the seed: the same
  inputs give bit-identical heights on every platform.
- **FR-004**: The terrain has small craters (tens to hundreds of metres across, in 1 km cells) and
  large, sparse ones (a few km across, in 10 km cells). Each is a bowl with a rim. Heights are
  exactly zero within a clear disc of 200 m around the landing site.
- **FR-005**: The altitude of the vehicle above the terrain below it, and the terrain height at any
  point, are available to the rest of the simulator.
- **FR-006**: The radar antenna geometry follows the loaded values: position 1 and position 2 rotations
  [SRC-26] and the altimeter beam [SRC-01 HBEAMANT].
- **FR-007**: The slant range is the distance along the altimeter beam to the first point where it
  meets the terrain. The velocity is the vehicle's velocity relative to the surface, projected on
  the three antenna axes.
- **FR-008**: Range data are good only when the beam meets the terrain within 44,000 ft; velocity
  data only within 28,000 ft and when the speed relative to the surface is above the zero-Doppler
  threshold. Nothing is good while the antenna moves.
- **FR-009**: The range low-scale bit is set below 2,500 ft slant range, when the range is good.
- **FR-010**: The antenna starts in position 1. The position 2 command moves it there in 5 s,
  during which neither position bit is set. Once in position 2 it stays there.
- **FR-011**: Readings carry noise from the simulation's seeded generator, drawn once per step
  outside the integrator. A run stays bit-identical for a given seed.
- **FR-012**: The computer interface gains the LR POSITION 2 COMMAND output (channel 12 bit 13) and
  the LR POS1, LR POS2 (channel 33 bits 6, 7) and LR RANGE LOW SCALE (bit 9) inputs. The interface
  ADR records them. Their defaults stay neutral.
- **FR-013**: The simulation fills the radar sensor data every step and passes the computer's
  position 2 command to the antenna.
- **FR-014**: Gravity, terrain and radar use only exactly rounded arithmetic (+, −, ×, ÷, √), floor
  and comparisons, like the rest of the simulation (APS-41).
- **FR-015**: Nothing changes for the player. The application's default simulation sits at the
  origin, where the radar sees nothing.

### Key Entities

- **Moon**: gravitational parameter, landing-site radius, the simulation frame.
- **Terrain**: seed; crater populations; height at a surface point; clear disc.
- **Landing radar**: antenna position (1, moving, 2) and transit time; beam geometry; operating
  limits; noise; the reading it produces (slant range, three axis velocities, data-good bits,
  position bits, low scale).
- **Radar reading (computer interface)**: what the computer receives each step.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A circular orbit at 15 km altitude closes after one period with a radius error below
  1 m.
- **SC-002**: Terrain heights and radar readings are bit-identical between two runs with the same
  seed, on Linux, macOS and Windows (pinned values checked in CI).
- **SC-003**: Over flat ground, the slant range matches the geometric value within 3 standard
  deviations of the noise in at least 99% of 1,000 readings.
- **SC-004**: The data-good flags switch at the documented limits (44,000 ft range, 28,000 ft
  velocity, 2,500 ft low scale) within one step's motion.
- **SC-005**: The antenna reports position 2 between 5.0 s and 5.1 s after the command.
- **SC-006**: One radar reading takes less than 1 ms in a release build, so a 20 ms step keeps up
  in real time.
- **SC-007**: All existing tests keep passing, and the application looks the same (screenshots
  identical).

## Assumptions

- **Moon rotation**: neglected. Over a 12-minute descent it would shift the surface by about 3 km
  and add 4.6 m/s at the equator; the computer and the world share the same frame, so landing
  stays consistent. Documented as a simplification.
- **Gravity**: a sphere, no mascons or harmonics (the roadmap asks for central gravity).
- **Terrain**: procedural, not the real Apollo 11 site. The LROC terrain model [SRC-24] is the
  later fidelity upgrade. Tangent-plane coordinates around the landing site distort distances by a
  few percent at PDI range, which is harmless since every part of the simulator uses the same
  function.
- **Radar accuracy**: the LM handbook's accuracy figures are a documented gap. The noise is
  assumed at 1% of the reading plus a floor (1.5 m in range, 0.15 m/s in velocity), and the
  zero-Doppler threshold at 0.3 m/s (1 ft/s).
- **Antenna transit**: the 5 s transit is read from the Apollo 11 event times; the hardware rate
  is not documented in the sources at hand.
- **Navigation base and body axes**: taken as aligned.
- **Lock-on**: the radar has no acquisition delay or lock hysteresis. It is good whenever the
  conditions hold.
- **Reflectivity**: ignored, apart from the limits.
- **Radar power**: always on.
- **Velocity beams**: the three Doppler beams are not modelled individually; the radar's own
  conversion to antenna axes is taken as exact.
