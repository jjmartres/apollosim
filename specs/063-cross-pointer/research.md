# Research: Cross-pointer horizontal velocity indicator

## Computer output

- **Decision**: on every 250 ms R10 pass, VHY = V·UHYP, VHZ = V·UHZP; lateral = VHY cos OG +
  VHZ sin OG, forward = VHZ cos OG − VHY sin OG; counts = round(v / 0.5571 ft/s) limited to ±359;
  `Commands::cross_pointer: Option<CrossPointerDrive { forward, lateral }>`.
- **Rationale**: SRC-01 `LANDING_ANALOG_DISPLAYS.agc` (SPEEDRUN runs on every pass, LATFWDV,
  VMONITOR, MAXVBITS 547₈ = 359 = 199.9989 ft/s "at 0.5571 FPS/BIT", VELCONV); `T4RUPT_PROGRAM.agc`
  GPMATRIX: M22 = sin(CDUX) = sin OG, M32 = cos OG.
- **Alternatives**: the incremental meter drive (VMONITOR's tracking of FORVMETR/LATVMETR through
  CDUTCMD/CDUSCMD) is replaced by the counter content it converges to.

## Axes

- **Decision**: UHYP = unit(V × R) of the LM, latched when the displays come on; UHZP =
  unit(R) × UHYP on every pass from the last navigation position; V = the navigation's velocity
  now (last cycle + pulses since + gravity).
- **Rationale**: SERVICER.agc: UHYP = UNIT(V(CSM) × R(CSM)) once; UHZP = UNIT/R/ × UHYP per cycle;
  R10 updates VVECT from the accelerometers each pass. The LM has no CSM state here: its own orbit
  plane before the burn stands in (simplification).

## Sources and scales

- **Decision**: shared `ModeSelect`; radar forward = velocity on antenna Z (Vza), lateral = on
  antenna Y (Vya), when velocity data good; `PointerScale { Hi (200 ft/s, X10), Lo (20 ft/s) }`.
- **Rationale**: SRC-10 §2.1: LR VDG discretes gate lateral (Vya) and forward (Vza) velocities to the
  X-pointer; X-POINTER SCALE HI MULT 200 ft/s with the X10 placard, LO MULT 20 ft/s; PGNS through
  the CDU's RR error counters (DID mode).

## Face

- **Decision**: forward pointer horizontal, moving up for forward; lateral pointer vertical, moving
  right; ticks at tenths of full scale; antialiased pointers; placeholder styling (gap).
