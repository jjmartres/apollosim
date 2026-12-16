# Data Model: Apollo 14 abort-switch workaround

## Mission (sim)

- `Apollo14`: name "Apollo 14", date "February 1971", LM "Antares", word `apollo14`; `next` cycles
  Apollo 11 → 12 → 14 → 11.

## Descent (sim)

- New field `abort_fault: bool` (true only for Apollo 14).
- Apollo 14: `pdi` 108:02:26.5, altitude 7.8 n.mi., speed 5,565.6 ft/s, flight path +0.08°,
  `pdi_point` (−7.38, −1.57), `target` from R5, `target_name` "Fra Mauro target",
  `masses` AfterDoi{total 34,067.8, descent_loaded 18,417.2, doi_burned 0, ascent 5,225.2,
  rcs 634}, `landing` 763 s, `update` SiteUpdate{108:04:49.8, +2,800 ft}, `profile` APOLLO14.

## Simulation (sim)

- `abort_fault: bool`: the ABORT discrete is sent to the computer each step; the crew's switch is
  unchanged, so `Touchdown` does not end the flight for it.

## Simplified Lgc (agc)

- `erasable: BTreeMap<u16, u16>`: words loaded by N01/N07 that are not modelled.
- `let_abort: bool`: FLAGWRD9 bit 400.
- `Burn::zoom_armed: Option<bool>`: decided at TIG-0 (`Some(program == 63)`).
- Reads/writes: 1011 ↔ `program` (binary; 107 octal = 71); 105 ↔ bit 400 of `let_abort`, other
  bits kept in the map.

## Callouts (sim)

- Apollo 14: `GoForFraMauro`, `GoAt(n)`, `ThrottleDownAt`, `AntaresGoForLanding`,
  `WorkaroundBeforeTig`, `WorkaroundAfterIgnition`; reuses `LowLevel`, `Fuel(60)`.
