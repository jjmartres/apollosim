# Data model: Touchdown

- **Leg** (`Forward` +Z, `Aft` −Z, `Right` +Y, `Left` −Y): body offset of its footpad; `has_probe`
  false for `Forward`.
- **Outcome**: `Nominal`, `HardLanding`, `TipOver`, `Crash`, `Abort`, `FuelExhausted`.
- **Assessment**: `outcome`, `vertical` (m/s, positive down), `horizontal` (m/s), `tilt` (rad),
  `slope` (rad), `rates` (body, rad/s), `boulder` (largest under a footpad, m).
- **Touchdown**: `armed` (every footpad has been above the ground), `contact` (LUNAR CONTACT, latched), `landed` (at rest), `assessment`
  (`Option`, set once, never changed).

State transitions: flying → (probe at ground) contact lit → (footpad at ground) landed, assessed
if not yet decided. Abort or empty tanks while flying decide the outcome without landing; a later
touchdown still brings the vehicle to rest.
