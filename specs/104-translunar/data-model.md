# Data model: Translunar injection

- **Body positions** (`ephemeris`): `moon(get) -> Vec3` and `sun(get) -> Vec3`, ECI metres. They
  are pure functions of GET.
- **CruiseGravity** (`cruise`): the Earth, the Moon and the Sun. `Model::gravity` reports their
  sum.
- **Stage** (`csm`): `Sivb { ignition, cutoff }` before TLI cutoff, then `Docked`.
- **Csm model** (`csm`):
  - SPS: on/off, gimbal (pitch, yaw), thrust, flow;
  - SM RCS jets;
  - inertia;
  - the masses' meaning is as in research R4.
- **CruiseEvent**: `Tli`, `Evasive`, `Mcc2`, `End`, each with a GET.
- **Pad**: `name`, `tig`, `dv_lv: Vec3` (m/s), `dvt`, `burn_time`, `read_up: GET`.
- **CruiseBurn**:
  - `name`, `tig`, `dv` (accumulated, m/s), `duration`, `residual`;
  - the historical values for the debrief.
- **Outcome**: `OnCourse { pericynthion, at }`, `OffCourse { pericynthion, at }` or `Impact`.
- **Cruise** (flight):
  - state: world, computer (simplified or Comanche), events, CAPCOM, options, recording,
    trace, burns, pads and outcome;
  - methods: `step`, `key`, `jump`, `display`, `get`, `trace`, `burns`, `outcome` and
    `recording`.
- **Recording**: `phase=translunar`, plus `jump` acts.
- **Commands.tvc** (`io`): `[f64; 2]`, the commanded gimbal pitch and yaw (radians).
