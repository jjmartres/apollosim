# Research: Descent propulsion system model

## R1. Thrust levels

- **Decision**: rated 10,500 lbf (46,706.3 N); minimum 10%; throttleable to 65%; FTP 92.5%
  (43,203.4 N). Requests above 65% go to the FTP, below 10% to 10%.
- **Sources**: SRC-13 p. 7 ("Maximum-rated thrust: 10 500 lb", "Throttling ratio: 10:1", "FTP was
  optimized at 92.5 percent of maximum-rated thrust"), p. 9 ("Thrust between 65 and 92.5 percent was
  considered a nonoperating region… The minimum-throttle point was 10 percent of the rated thrust").
  SRC-01 THROTTLE_CONTROL_ROUTINES: "THROTTLING IN THE REGION 10% - 94%… A STOP IN THE THROTTLE
  HARDWARE PROVIDES THE UPPER"; guidance throttles up to FMAXPOS when it wants more than the
  throttleable region.
- **Alternatives**: Luminary's FDPS 9,817.5 lbf as the FTP thrust (the guidance's estimate, 93.5%);
  kept for reference, the hardware figure is used.

## R2. Flow and specific impulse

- **Decision**: flow = thrust / 2,955.88868 m/s (DPSVEX, SRC-01 CONTROLLED_CONSTANTS), ≈ 301.4 s;
  constant over the throttle range. Split at the Apollo 11 mixture ratio of use 10,690 / 6,724
  (SRC-08 p. 9-32).
- **Rationale**: the flight software's value matches Luminary's own MDOTDPS (32.62 lb/s at
  9,817.5 lbf → 301 s); SRC-13's 305 s is a design requirement "end of duty cycle".
- **Consequence**: fuel (6,975 lb) runs out before oxidizer (11,209 lb), as on Apollo 11 where
  more oxidizer than fuel remained (SRC-08 p. 9-32: 251 lb fuel, 519 lb oxidizer).

## R3. Throttle response

- **Decision**: a pure 0.2 s delay (THROTLAG "TAU (TH) +1.99999999 E-1", "ENGINE'S RESPONSE LAG"),
  then travel at 32 increments/cs (FRATE) ÷ 0.0797959872 increments/N (SCALEFAC "BITPERF") =
  40,102 N/s.
- **Alternatives**: first-order lag (needs `exp` or a filter that changes with the step).

## R4. Gauges and low-level light

- **Decision**: four tanks, two per propellant, identical and in parallel, so each tank holds half;
  percentage relative to the Apollo 11 load; gauge reading = min(percentage, 95); the light latches
  when any tank is below 5.6%.
- **Sources**: SRC-13 p. 5 (four tanks, parallel feed), p. 6 (gauging 0–95%, low-level detector
  5.6% in any tank), p. 29 (the sensor latched a relay to the warning light).

## R5. Gimbal

- **Decision**: two axes: roll (the GDA along body Y; the thrust tilts toward ±Y) and pitch (the
  GDA along body Z; the thrust tilts toward ±Z), each limited to ±6° (tan 6° = 0.10510423526567647) and
  driven at 0.2°/s (0.003490658503988659 rad/s). Held as tangents s; a drive moves s by
  rate·(1 + s²)·dt, the exact derivative of tan θ, so no trigonometry is needed.
- **Sources**: SRC-13 p. 7 ("Gimbaling: ±6° in the Y and Z axes"); SRC-25 p. GN-3 ("Gimbal
  position +6° to −6° ±5%", "Gimbal rate 0.2°/sec ±10%"); SRC-11 §2.1.1.3.6 and §2.1.2.1 (GDAs
  along Y (roll) and Z (pitch) tilt the engine so the thrust goes through the c.g., which moves as
  fuel depletes).
- **Stand-in trim**: target slopes put the thrust line through the c.g.; drive Plus/Minus while
  the error exceeds half a step's travel, else Hold. Replaced by the LGC's GTS when the autopilot
  exists (SRC-01 TRIM_GIMBAL_CONTROL_SYSTEM).

## R6. Centre of gravity

- **Decision**: body positions (origin at the gimbal pivot, +X up) for dry mass, descent, ascent
  and RCS propellant; placeholders until SRC-17 is checked for LM-5. Descent propellant on the
  engine axis; dry and ascent masses slightly off axis so the c.g. moves sideways as propellant
  burns, giving the trim something to follow.

## R7. Commands to the model

- **Decision**: `Model::advance(&mut self, dt, &State, &Commands)` with an empty default; called by
  `Simulation::step` before `rk4`, with the commands of the previous computer step. The derivative
  stays a pure function of time and state.
