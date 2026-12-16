# Data model: Lunar ascent and orbit insertion

- **Aps** (ascent engine): thrust 3,464 lbf; exhaust velocity from 309.4 s; `on`; `armed` (after
  staging). Burns `Masses::ascent`.
- **Staging**: `Simulation::stage()` — `Masses::dry` −= descent structure, `Masses::descent` = 0,
  the descent engine off for good; `staged: bool`.
- **Surface hold**: `on_surface: bool` until lift-off; release when the thrust lifts the vehicle.
- **FlightPhase**: `Descent | Ascent` in `Options` (saved `phase=ascent`).
- **AscentData** (mission): start 124:18:00, TIG 124:22:00, targets (5,534.9 ft/s, 32.2 ft/s,
  1.7 n.mi., 60,000 ft), masses (R1), Apollo 11's profile.
- **Insertion**: GET, altitude (ft), radial and horizontal velocity (ft/s), apolune and perilune
  (n.mi.), ascent propellant left (%).
- **Outcome**: gains `Orbit` and `NoOrbit`.
- **Callout**: Evans' calls (`AscentGo(u8)`, `LookingGood`, `MightyFine`, `CopyInsertion`).
