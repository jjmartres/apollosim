# Data model: Entry and splashdown

- **Atmosphere** (sim): `at(altitude) -> Air { density, pressure, temperature, sound }`.
- **Trim aero** (sim `entry::aero`): `coefficients(mach) -> (cl, cd)`; `REFERENCE_AREA`;
  `TRIM_ALPHA`.
- **Stage** (sim `csm`): `Sivb`, `Docked`, new `Csm` (CSM alone), new `Cm { chutes: Chutes }`.
- **Chutes** (sim `entry::els`): `None`, `Drogues { since }`, `Mains { since }`; `drag_area(t)`;
  events at 24,000 ft and 11,000 ft (pressure altitude); `landed`.
- **Entry state** (sim world): `separated_at`, `ei_at`, `g` (sensed, body −X, in g), `peak_g`,
  `blackout: bool`, `ems: Ems { started, speed, range }`, `splashdown: Option<(SimClock, lat,
  lon)>`.
- **Entry result** (flight): `peak_g`, `drogues`, `mains`, `splashdown`, `latitude`,
  `longitude`, `miss_target`, `miss_apollo` (n.mi.).
- **Outcome**: + `Splashdown { miss_target, miss_apollo }`, `Lost`.
- **Entry guidance** (simplified CMC): `phase: Init | InitRoll | Huntest | UpControl | Kepler |
  Final | Done`; `rollc`, `headsup`, `lad`, `lod`, `target`, `rtgo`, `vl`, `q7`, `d0`.
- **Pad load** (Comanche set-up): `ladpad`, `lodpad`, `alfapad`, `emsalt`, `lat_spl`,
  `lng_spl`.
- **Act** (recording): + `Rhc roll` held (manual roll), `SpacecraftControl` (CMC/SCS), as the
  cruise's acts.
