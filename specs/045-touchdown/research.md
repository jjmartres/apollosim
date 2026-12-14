# Research: Touchdown detection and landing assessment

## Landing gear geometry

- Decision: footpads on ±Y and ±Z body axes, 167.57 in (4.256 m) from X; 5.6 ft probes on −Z, +Y,
  −Y footpads, none on +Z [SRC-28 p. 6–8]. Footpad bottom 1.5 m + 19 in (1.983 m) below the gimbal
  pivot.
- Rationale: TN D-6850 gives the tread radius, the probes and the 19 in skirt clearance; the nozzle
  exit depth below the pivot is not in the inventory (gap, placeholder like `MassLayout`).
- Alternatives: footpad depth from the LM overall height (22.9 ft) needs the pivot station, also
  missing.

## Assessment limits

- Decision: crash above 1.35 × 10 ft/s vertical (ultimate safety factor 1.35 on the 10 ft/s design
  limit); tip-over above 12° effective slope, 12° tilt or 1.35 × 4 ft/s horizontal; hard landing
  outside the final 10-7-4 envelope, above 5.7° tilt (3σ pitch 5.69°, roll 5.72°), above 6°/s
  pitch or roll rate (3σ), or a boulder above 24 in under a footpad; otherwise nominal
  [SRC-28 p. 3–4, 10–11].
- Rationale: the design envelope bounds what the gear absorbs; the 1.35 factor bounds what the
  structure survives; the 12° effective slope is the stability specification.
- Alternatives: simulating strut stroke and toppling dynamics (APS-43's rigid body with contact
  forces): far larger, kept for a later fidelity story.

## Boulders

- Decision: one boulder per 25 m cell with probability 1/3, height 0.2 + 1.3·u² m, a dome of radius
  equal to its height; none whose dome reaches the clear disc. Not added to `Terrain::height`.
- Rationale: keeps the radar and every pinned run unchanged; the radar beam averages rocks out.
- Alternatives: adding them to `height` re-pins every run for no guidance effect.

## Rest at touchdown

- Decision: from touchdown the state is held (no integration), velocity and rates zero; the
  computer keeps running and the IMU then measures the surface's support.
- Rationale: the simplest model consistent with "the vehicle comes to rest".

## Crew controls on the simulation

- Decision: `Simulation` keeps a `Crew` passed in the sensors each step (`crew_mut`).
- Rationale: the abort buttons are read by the touchdown logic and the computer alike.
