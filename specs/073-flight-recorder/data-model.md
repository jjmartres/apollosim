# Data model

- `Recording { options, seed, steps, acts: Vec<(u64, Act)> }`, `Act = Key(Input) | Crew(Crew)`.
- `Sample { get: f64 s, altitude: f64 ft, rate: f64 ft/s, fuel: f64 % }` every second.
- `Debrief { outcome: Option<Outcome>, distance: m, fuel: %, speed: ft/s, score: Option<u8> }`.
- Profile constants: `ALTITUDE`, `RATE`, `FUEL`: `[(GET s, value)]`.
