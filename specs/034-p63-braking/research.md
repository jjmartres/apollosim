# Research: P63 braking phase guidance

## Lead-time scaling (QUADGUID)

- **Decision**: q = (TTF + 2.2 s)/TTF (TTF negative, q clamped ≥ 0); coefficients VG 2q²−q,
  RDG−RG 3q²−2q, VDG 4q²−3q, ADG 6q²−6q+1;
  ACG = c_A·ADG + 6(c_V·VDG + c_G·VG)/TTF + 12·c_R·(RDG−RG)/TTF².
- **Rationale**: derived instruction by instruction from QUADGUID. TTF/8's high word, TENDBRAK
  and LEADTIME (−220 cs) share one scale (TENDBRAK 62 s is compared with it in EXTLOGIC), so
  LEADTIME adds 2.2 s to TTF. With q = 1 the published equation is recovered.
- **Alternatives**: the published equation without lead: rejected (fidelity).

## Time to go

- **Decision**: solve J*t³ + A*t² + (V* + 6·VGz)t + 24(RDGz − RGz) = 0 by Newton from the last
  TTF advanced by the elapsed time (TTFINCR), −600 s at the first pass; the starred pad
  coefficients already hold the factors (ABRFG* = 6·ABRFGz, VBRFG* = 18·VBRFGz).
- **Rationale**: TTF/8CL table A(0)…A(3) rescaled; ROOTPSRS is a Newton iteration.

## Guidance frame

- **Decision**: X = unit(LAND); Y = unit((LAND − R) × LAND); Z = X × Y; frozen once
  TTF > −TCGF (30 s) of the phase.
- **Rationale**: CGCALC adds GAINBRAK·TTF·ANGTERM to LAND − R; the term only bends the frame
  toward the predicted crossrange and the scaling is ambiguous; dropping it keeps the frame
  well defined in-plane (documented simplification). Moon not rotating: WM = 0.

## Thrust limit and throttle

- **Decision**: AFC = ACG − g; if |AFC| > HIGHESTF/MASS, the downrange (Z) component is cut to
  √((HIGHESTF/m)² − AFCx² − AFCy²) keeping its sign (0 if negative); HIGHESTF = 4.34546769
  B-12 → 43,454.68 N. FCOMP = m·|AFC|: FTP state while FCOMP > LOWCRIT, throttleable below
  LOWCRIT (5,985 lbf) and back to FTP above HIGHCRIT (6,615 lbf); command FTP as 1.0 (the
  engine's stop), throttleable as FCOMP/(10,500 lbf), at least 0.1.
- **Rationale**: AFCCALC and THROTTLE_CONTROL_ROUTINES; rated thrust as in the sim's DPS.

## Ignition algorithm

- **Decision**: from a first guess (now + 600 s, clamped to now + 26 s), coast the navigation
  state with the average-G integrator to TDEC1, form RGU, VGU in the frame, then
  TDEC1 += [RIGNZ − RGz + KIGNY·RGy² + KIGNX(RGx − RIGNX) + KIGNV(|VG| − VIGN)] / (VGz − KIGNX·VGx)
  until |step| < 0.08 s (DDUMCRIT) or 8 iterations; TIG = TDEC1 − 26 s. The burn direction is
  the guidance AFC at TDEC1 (R60VSAVE).
- **Rationale**: IGNALG and DDUMCALC; TLAND is not meaningful in our clock, hence the guess.

## LR altitude update

- **Decision**: after V57, at each navigation cycle with range data good: slant range along
  the position-1 beam (HBEAMANT from LRALPHA, LRBETA1, same vector as the sim), rotated to the
  stable member; H_LR = −slant·(beam·unit R); ΔH = H_LR − HCALC; if HCALC < 50,000 ft,
  R += ΔH·0.35·(1 − HCALC/HMAX)·unit R.
- **Rationale**: POSUPDAT. Velocity updates and reasonableness test not modelled (spec).

## Sequencing

- **Decision**: absolute clock events from TIG: −35 blank (5 s), −30 V06N62 refreshed each
  1 s, −7.6 ullage (TIG−30 + 22.4 s), −5 V99N62 flashing; PRO sets the go-ahead; ignition at
  TIG if go-ahead else at PRO; ullage off 0.5 s later; FTP at TIG + 26 s; then V06N63 each
  guidance pass. V34 while V99 or in the countdown: P00, ullage off, engine off.
- **Rationale**: BURN_BABY_BURN tables (P63TABLE DEC 2240, ZOOMTIME pad 26 s).
