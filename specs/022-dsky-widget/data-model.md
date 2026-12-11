# Data model: DSKY widget

- **Input**: `apollosim_agc::dsky::Display` (APS-21) and `blink_on: bool`.
- **Constants**:
  - `FULL = 59×33`;
  - `COMPACT = 118×23`.
- **`blink_on(elapsed)`**: true when `elapsed mod 2/3 s < 1/3 s`.
- **Arrangement**:
  - full when the area is at least `FULL`;
  - else compact when it is at least `COMPACT`;
  - else full, clipped.
