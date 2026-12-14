# Contract: P66 and P68

- **Sensors**:
  - `crew.rod_clicks`: R13 in ATT HOLD selects P66, and in P66 the clicks move VDGVERT.
  - `crew.rhc` deflection counts: the rate command in ATT HOLD.
- **DSKY**:
  - PROG 66 with V06N60 each second.
  - V37E68E: PROG 68 with V06N43 flashing. PRO steadies it, and V34 goes to P00.
- **Commands**: the thrust from the ROD law; the engine is off at P68.
