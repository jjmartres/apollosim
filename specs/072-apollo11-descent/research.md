# Research: Apollo 11 powered descent scenario

## R1. Initial conditions (SRC-08, 1971 edition)

- PDI best estimate (table 5-III): 1.037°N, 39.371°E, 49,376 ft. Table 7-II: GET 102:33:05,
  space-fixed velocity 5,564.9 ft/s, flight-path angle 0.03°, heading −104.23°.
- Target (table 5-IV, "Lunar module target"): 0.691°N, 23.72°E.
- **Decision**: in the simulation frame (site on +X, Z downrange), put the PDI point in the orbit
  plane at the great-circle angle between the PDI point and the target, behind the site, altitude
  above the landing-site radius, velocity tilted by the flight-path angle; coast backwards 600 s
  (as the APS-34 tests did) to start at GET 102:23:05.
- **Rationale**: the frame is the computer's landing-site frame; the Moon does not rotate (APS-41).
- **Alternatives**: start at PDI (no time to prepare); full selenographic frame (no gain: the
  computer's frame is the site's).

## R2. Masses

- Table B-1: LM at transposition and docking 33,294.5 lb (unmanned, full). Loads: DPS 6,975 +
  11,209 lb (9-XIII), APS 5,238 lb (9-XIV), RCS 634 lb (9-XV).
- **Decision**: dry = 33,294.5 − 18,184 − 5,238 − 634 = 9,238.5 lb; DPS at PDI = 18,184 lb less the
  DOI propellant from the rocket equation with table 7-V's 76.4 ft/s and the engine's exhaust
  velocity; APS and RCS full; crew mass not added (gap).

## R3. Options

- Alarms: `Lgc::apollo11_alarms()` (APS-32) instead of `Lgc::new()`.
- Boulders: a terrain flag dropping both boulder fields (the plain one and West crater's).
- Fuel margin: offload 0, 300 or 600 lb of descent propellant at the mixture ratio.

## R4. GET

- **Decision**: `SimClock::at(GET)`; the simulation built at that time; the log and the header
  then read GET directly.

## R5. Crew controls

- **Decision**: the flight holds the switches in the simulation's `Crew`; clicks are one-shot,
  cleared after the step that carried them. Keys in the binding table under a "Crew" context, any
  focus; letters chosen away from the DSKY keys.
- **Alternatives**: deflection by held keys — impossible without key release events in most
  terminals.

## R6. No-input landing

- **Decision**: "no input" = no piloting: the test answers the computer's PRO requests (V99 before
  ignition, the flashing V06N64 at P64), as any crew must; the computer lands in P65.
