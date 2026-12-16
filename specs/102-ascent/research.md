# Research: Lunar ascent and orbit insertion

## R1 — Masses

- **Decision**: at lift-off the ascent stage weighs 10,776.6 lb [SRC-08 table A mass properties]:
  ascent propellant 5,238 lb [SRC-08 §9.13.2], RCS 315 lb (placeholder: the amount left at ascent
  stage jettison [SRC-08 §9.13.3]; the RCS ran on the ascent tanks through the interconnect
  during the ascent), the rest ascent-stage dry (5,223.6 lb). Before staging the descent stage
  adds its propellant left at cutoff, 770 lb [SRC-08 §9.13.1], and its structure, 4,606.6 lb
  (placeholder: the landed LM, 16,153.2 lb, less the ascent stage at lift-off and the 770 lb).
- **Rationale**: the totals at lift-off (10,776.6) and insertion (5,928.6) are what the guidance
  and the debrief check.
- **Alternatives**: the LM weight of the ascent PAD (10,837 lb) — kept for the computer's mass
  load, as the crew had it.

## R2 — Ascent engine

- **Decision**: 3,464 lbf, specific impulse 309.4 s [SRC-08 table 9.9-I, predicted at 10 s],
  constant; on/off with the computer's ENGINE ON/OFF; no throttle and no gimbal; thrust along +X
  through the centre of gravity; inhibited until staging.
- **Rationale**: the spec's "no throttle"; the measured 3,439 lbf at 400 s is within 1%.
- **Alternatives**: the thrust offset torque SRC-08 describes (neglected: the DAP held it).

## R3 — Staging and the surface

- **Decision**: in the ascent phase ABORT STAGE stages (does not end the flight); the vehicle is
  held at rest while on the surface and its net vertical acceleration is not upward; after
  lift-off, the surface is a crash. The descent engine is safed in the ascent phase.
- **Alternatives**: a landing-gear contact model for lift-off (unneeded: the ascent stage lifts
  straight off).

## R4 — Inertia

- **Decision**: once staged, the rigid body uses Luminary099's ascent fits for the one-jet
  accelerations (`AOSTASK_AND_AOSJOB.agc`), as it uses the descent fits before.

## R5 — Simplified P12

- **Decision**: the displays and timings of Luminary099's P12 (V06N33, V06N76 loadable, BURNBABY's
  TIG−35 blank and TIG−5 V99, ENGINE ON at TIG); vertical rise until the radial rate exceeds
  40 ft/s (`P12.agc`, FLVR); then a two-axis explicit guidance: a linear radial acceleration law
  meeting the target altitude (60,000 ft above the site, `HINJECT`) and radial rate at the time to
  go, the rest of the thrust horizontal; the time to go from the velocity to be gained and the
  rocket equation; cutoff when the time to go falls below a step. The crossrange is steered out
  with the same law in the plane's normal.
- **Rationale**: Luminary's ascent guidance is of this form (`ASCENT_GUIDANCE.agc`: radial and
  crossrange "A + B·t" laws, horizontal velocity to be gained); the simplified computer keeps its
  intent, not its scaling.

## R6 — Luminary099 P12

- **Decision**: set up the computer for the surface as the descent set-up does for PDI: pad load,
  the LM state on the surface at the site, the CSM's 60 n.mi. state in the plane, the clock; P12
  keyed (V37E12E), the ascent PAD's TIG in N33 and targets in N76. The still-Moon rule (LAND on
  +X, WM zeroed) extends to P12. ABORT STAGE and ENGINE ARMED reach channel 30 bits 4 and 3; once
  staged, the engine commands drive the ascent engine.
- **Risk**: never exercised; validated by a spike test before the full flight.

## R7 — Scenario and saves

- **Decision**: `Options::phase` (`Descent`, `Ascent`), saved as `phase=ascent`; a missing key loads
  as the descent. The ascent starts at 124:18:00 at the descent scenario's target point.

## R8 — End and debrief

- **Decision**: the ascent ends at the first engine cutoff after lift-off: `Outcome::Orbit` if the
  perilune is above the surface, otherwise `Outcome::NoOrbit`; a crash ends it as `Crash`. The
  insertion (time, altitude, radial and horizontal velocity, apolune, perilune, propellant) is kept
  for the debrief, beside SRC-08's target and actual values. Charts: altitude, altitude rate and
  ascent propellant against Aldrin's call-outs [SRC-38] and the cutoff [SRC-08].

## R9 — CAPCOM

- **Decision**: Evans' calls at their times after lift-off [SRC-38]: 1 min, 2 min, 3 min, 4 min,
  5 min 10 s, 6 min 2 s, then "We copy. It's great. Go." after cutoff.
