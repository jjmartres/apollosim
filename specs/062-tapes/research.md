# Research: Altitude and altitude-rate tapes

## Computer output (R10)

- **Decision**: `Commands::altitude_meter: Option<AltitudeMeter { altitude: u16, rate: i16 }>`;
  altitude counts of 2.345 ft, rate counts of 0.5 ft/s. A 250 ms pass alternates rate then
  altitude; the meter holds the other value. Output from the first pass that has sent both.
- **Rationale**: SRC-01 `LANDING_ANALOG_DISPLAYS.agc`: LANDISP runs 4×/s and alternates
  ALTROUT/ALTOUT (IMODES33 bit 7, rate first); ARCONV converts the rate to 0.5 ft/s bits; ALTSAVE in
  bits of 2.345 ft (`ASSEMBLY_AND_OPERATION_INFORMATION.agc`: "ALTITUDE ... 2.345 FEET"), extrapolated
  with ALTRATE between SERVICER updates (ARTOA), zeroed when negative (ZERODATA); unsigned output.
- **Alternatives**: a single combined value in metres (loses the interleaving and quantisation).

## Enabling

- **Decision**: active while the P63 burn has ignited and `Crew::mode_select_pgncs` is set; on
  disable, the state resets (rate first again) and nothing is output.
- **Rationale**: SRC-01 `BURN_BABY_BURN--MASTER_IGNITION_ROUTINE.agc` P63IGN sets SWANDISP;
  `SERVICER.agc` clears it when SERVICER ends; DISINDAT checks channel 30 bit 6 ("IS THE MODE SELECT
  SWITCH IN PGNCS?") and DISPRSET resets the interleave flags.
- **Alternatives**: the first-pass initialisation (DIDFLAG) and the cross-pointer share of R10 are
  left out (cross-pointer is APS-63).

## Extrapolation and rate

- **Decision**: altitude = computed altitude + computed rate × time since the last navigation
  update; rate = computed rate of the last navigation update.
- **Rationale**: R10 extrapolates altitude with its rate; its rate itself came from RUNIT·VVECT with
  VVECT updated from the accelerometers each pass. Simplification: the navigation's 2 s rate.

## Sources (MODE SEL)

- **Decision**: `ModeSelect { LandingRadar, Pgncs, Ags }`; radar: slant altitude when range data
  good, Vxa (velocity on antenna X) when velocity data good; PGNCS: the meter drive; AGS: none.
- **Rationale**: SRC-10 §2.1 ("The astronauts can select the LR, PGNS, or AGS as the source for the
  altitude and altitude rate"; LR self test: altitude rate Vxa to the ALT RATE indicator).
- **Alternatives**: AGS not simulated (gap).

## Tapes

- **Decision**: graduation every 6 pixel rows (3 cells); steps from a ladder: altitude
  10–10,000 ft (smallest ≥ altitude/8) up to 99,999 ft, then 1–50 nmi; rate 1–100 ft/s (smallest
  ≥ |rate|/5). Altitude held at 400 nmi; rate pinned at ±700 ft/s. Ticks antialiased over two pixel
  rows by their fractional position.
- **Rationale**: SRC-16 p. 14: tape ranges; the real markings and scale changes are not documented
  in the sources at hand: placeholder, gap row.
