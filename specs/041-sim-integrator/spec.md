# Feature Specification: Simulation clock and deterministic integrator

**Feature Branch**: `aps-41-sim-integrator`

**Created**: 2026-12-13

**Status**: Draft

**Input**: Roadmap story APS-41 (epic APS-40, depends on APS-4): "As a developer, I want a
fixed-step, reproducible integrator, so that runs can be replayed and tested."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Reproducible runs (Priority: P1)

A developer sets up a vehicle state, a force model and a seed, then runs the simulation for a
number of steps. Running it again with the same starting state, model, seed and inputs gives
exactly the same result, bit for bit, on Windows, macOS and Linux. A bug seen in one run can be
replayed, and a golden test can pin the exact outcome of a reference run.

**Why this priority**: determinism is the reason for the story (constitution III); replays,
golden tests and bug reports depend on it.

**Independent Test**: run the same reference scenario twice, and on the three operating systems
of the CI matrix; compare the exact bits of the final state with a pinned value.

**Acceptance Scenarios**:

1. **Given** the same starting state, model, seed and inputs, **When** two runs take the same
   number of steps, **Then** every field of the final state is bit-identical.
2. **Given** a reference run whose final state bits are pinned in a test, **When** the test runs on
   Windows, macOS and Linux, **Then** it passes on all three.
3. **Given** two different seeds, **When** random numbers are drawn, **Then** the sequences differ;
   **Given** the same seed, **Then** the sequences are identical on every platform.

---

### User Story 2 - Accurate fixed-step integration of the vehicle state (Priority: P1)

The vehicle state holds position, velocity, attitude, angular rates and masses. A force model says,
for a time and a state, how the vehicle accelerates, how its rotation speeds up and how fast each
propellant is used. The simulation integrates the state over each fixed step with the classic
fourth-order Runge–Kutta method.

**Why this priority**: every later flight story (descent engine, RCS, gravity, radar, touchdown)
plugs a force model into this integrator.

**Independent Test**: integrate cases with known exact answers and compare.

**Acceptance Scenarios**:

1. **Given** a constant acceleration, **When** the state is integrated, **Then** position and
   velocity match the exact formulas to rounding.
2. **Given** a harmonic oscillator, **When** the step is halved, **Then** the error at a fixed time
   shrinks by about 16 (fourth order).
3. **Given** a constant spin about an axis, **When** the attitude is integrated, **Then** it matches
   the exact rotation, and stays a unit quaternion.
4. **Given** a constant propellant flow, **When** the state is integrated, **Then** the propellant
   drains linearly, stops at zero and never goes negative, while the other masses are unchanged.
5. **Given** the coast model (no forces), **When** the state is integrated, **Then** the vehicle
   moves in a straight line at constant velocity, keeps its spin rate and its masses.

---

### User Story 3 - One mission clock for every subsystem (Priority: P2)

The mission elapsed time (MET) is the single source of time. One simulation step advances the MET
by one fixed step, integrates the vehicle over that step and steps the guidance computer by the
same step. The application loop no longer keeps a clock of its own and no longer steps the computer
itself: it asks the simulation for steps.

**Why this priority**: it removes the risk of subsystems drifting apart in time, but it changes
nothing a player sees today.

**Independent Test**: after N steps, the MET equals N × step and the computer has received exactly
N steps of that length; the mission clock on screen shows the MET.

**Acceptance Scenarios**:

1. **Given** a new simulation, **When** it takes 50 steps, **Then** the MET reads one second and the
   computer has been stepped 50 times by 20 ms.
2. **Given** the application, **When** it runs, **Then** the mission clock shown is the simulation's
   MET and behaves as before (pause, time warp, bounded catch-up).

### Edge Cases

- A propellant flow that would empty a tank within a step: the mass stops at zero, never below.
- An attitude that drifts from unit length through rounding: it is renormalised after each step.
- A zero angular rate and acceleration: the attitude does not drift (beyond rounding).
- A state with zero mass: integration still works (the model, not the integrator, divides by mass).
- Random draws: made once per step outside the integrator stages, so the four stage evaluations of
  one step see the same inputs.
- Paused simulation: no step, so neither the MET nor the computer advances.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The vehicle state MUST hold position (m) and velocity (m/s) in a Moon-centred
  inertial frame, attitude as a unit quaternion from body to inertial, angular rates in the body
  frame (rad/s), and masses split into dry, descent propellant, ascent propellant and RCS propellant
  (kg), with their total.
- **FR-002**: A force model MUST return, for a time and a state, the inertial acceleration, the body
  angular acceleration and the flow of each propellant.
- **FR-003**: The simulation MUST integrate the state over one fixed step with the classic
  fourth-order Runge–Kutta method.
- **FR-004**: After each step the attitude MUST be renormalised to unit length and every propellant
  mass MUST be at least zero.
- **FR-005**: A coast model (no forces, no flow) MUST be provided; the application uses it until the
  engine, RCS and gravity stories.
- **FR-006**: The integration and the math it uses MUST rely only on operations that IEEE-754
  rounds exactly (addition, subtraction, multiplication, division, square root), so that results
  are bit-identical on every supported platform.
- **FR-007**: The simulation MUST own a seedable random generator, using a small, published,
  platform-independent algorithm; the same seed MUST give the same sequence everywhere.
- **FR-008**: The simulation MUST own the MET; one step MUST advance the MET by one fixed step,
  integrate the vehicle and step the guidance computer by that step, with sensor data from the
  state.
- **FR-009**: The application MUST drive time only through the simulation: no separate clock and no
  direct stepping of the computer. The mission clock shown MUST be the MET.
- **FR-010**: A test MUST pin the exact bits of the final state of a reference run, so that the
  three-platform CI checks cross-platform reproducibility.

### Key Entities

- **Vehicle state**: position, velocity, attitude, angular rates, masses.
- **Masses**: dry, descent propellant, ascent propellant, RCS propellant; total.
- **Force model**: gives the rates of change of the state for a time and a state.
- **Simulation**: MET, vehicle state, random generator, force model; advances everything by one
  step.
- **Random generator**: seeded, reproducible sequence of numbers.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Two runs of 10,000 steps with the same inputs and seed end in bit-identical states.
- **SC-002**: The pinned reference test passes on all three operating systems of the CI matrix.
- **SC-003**: Halving the step reduces the oscillator error by a factor between 14 and 18.
- **SC-004**: After a constant-spin run, the attitude differs from the exact rotation by less than
  1e-9 and its length from 1 by less than 1e-12.
- **SC-005**: A player sees no change: the mission clock, pause and time warp behave as before, and
  existing screenshots are unchanged.

## Assumptions

- The existing fixed 20 ms simulation clock (APS-4) becomes the MET; the step length does not change.
- Sensor data derived from the state are neutral for now (no IMU, radar or crew model yet); the
  computer's commands drive nothing until the descent engine story (APS-42).
- The starting state in the application is a placeholder; real initial conditions come with the
  scenario stories.
- No seed option on the command line yet; the application uses a fixed default seed. Input
  recording and replay are later stories.
- Out of scope: gravity, terrain and radar (APS-44), engine and RCS forces (APS-42, APS-43),
  touchdown (APS-45).
