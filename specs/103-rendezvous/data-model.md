# Data model: Rendezvous with Columbia

- **Target** (sim): Columbia's `State` (position, velocity), integrated each step.
- **RendezvousRadar** (sim): `shaft`, `trunnion` (rad), `locked: bool`; `advance(dt, drive)` slews
  or tracks; `measure(lm, target) -> io::RendezvousRadar`.
- **io::RendezvousRadar** (sensors): `shaft`, `trunnion` (rad), `range` (m), `range_rate` (m/s,
  positive opening), `data_good`, `high_scale`, `auto` (mode switch at LGC).
- **io::RadarDrive** (commands): `error_counters: bool` (channel 12 bit 2), `shaft_rate`,
  `trunnion_rate` (rad/s), `track: bool` (channel 12 bit 14), `zero: bool` (channel 12 bit 1).
- **io::Translation** (crew): `x`, `y`, `z` in {−1, 0, 1}; on `Crew::thc`.
- **FlightPhase**: gains `Rendezvous` (saved `phase=rendezvous`).
- **RendezvousData** (mission): start 124:51:00, the two orbits and the lead (R1), masses (R2),
  the PAD (TCSI 125:19:34.70, TTPI 126:57:00), Apollo 11's burns (SRC-08), the profile.
- **BurnRecord** (sim): name, GET, ΔV flown in local vertical axes (ft/s).
- **Outcome**: gains `StationKeeping` and `MissedRendezvous`.
- **Callout**: Evans' and Collins' rendezvous calls.
- **Rendezvous** (simplified computer): Columbia's state vector, the sequence's targets (TCSI,
  TCDH, TTPI, NN, E, central angle), the burn (TIG, ΔV in stable-member axes), mark count.
