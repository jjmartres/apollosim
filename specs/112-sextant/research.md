# Research: CM navigation — sextant, telescope and P52

## R1 · Optics geometry [SRC-02 `COMGEOM1` SXTNB, NB1NB2, SXTLOGIC]

- **Decision**: the star line of sight in navigation base (= body) axes is
  `NB1NB2 · (cos S sin T, sin S sin T, cos T)` with `NB1NB2 = [[c, 0, s], [0, 1, 0], [−s, 0, c]]`,
  `c = 0.8431756920`, `s = 0.5376381241` (the shaft axis 32.52° from +Z toward +X; at zero
  trunnion the line of sight is (0.5376, 0, 0.8432)). The telescope's field is centred on the
  same line (the SCT follows the shaft and the sextant's trunnion, research note below).
- CDU encoding: shaft `CDUS = S · 2^15 / 360°` (2's complement, a turn); trunnion `CDUT =
  (T − 19.775°) · 2^15 / 90°`, so that zeroed optics (`CDUT = −7199`) read T = 0 [ZEROPCDU,
  SXTLOGIC "CORRECT FOR 19.775 DEGREE OFFSET"].
- Limits: shaft ±270° (the code's 270DEG), trunnion 0–90° (alarm 404 past 90°, the auto optics
  stop at 50°, alarm 407).
- **Rationale**: the computer's own geometry, so both computers agree with the simulation.
- **Alternatives**: a handbook geometry — not sourced, and any mismatch would bias P52.

## R2 · Optics and gyro wiring [SRC-02 T4RUPT OPTDRIVE, MARKRUPT, IMU mode switching]

- Optics CDUs: CDUT 035, CDUS 036, counted toward the optics angles as the IMU CDUs are.
- Optics drive: CDUTCMD 053 and CDUSCMD 054, taken while channel 12 bit 2 (optics error
  counters enabled) and released by channel 14 bits 12 (CDUTCMD) and 11 (CDUSCMD); the same
  counters are TVCYAW/TVCPITCH when channel 12 bit 8 (TVC) is set. OPTDRIVE sends (desired −
  CDU)/4 a 0.48 s cycle, at most 165: one drive pulse is taken as 4 CDU counts (inference from
  the /4, like the coarse align's), so the optics reach the desired angle in one cycle when the
  error is small.
- Zeroing: channel 12 bit 1 zeroes the optics CDUs; the optics themselves go to zero at the
  mode switch's ZERO.
- Mode switch: channel 33 bits 4 and 5, active low: bit 5 low CMC, bit 4 low ZERO, both high
  MANUAL; ZERO for 32 samples (~15 s) runs ZEROPCDU.
- MARK channel 16 bit 6, MARK REJECT bit 7, KEYRUPT2 (vector 4030) → MARKRUPT latches CDUT,
  CDUS, the IMU CDUs and TIME.
- Gyro torquing: GYROCMD 047; channel 14 bit 6 power enable, bits 7–8 axis (X 1, Y 2, Z 3), bit
  9 negative, bit 10 activity; one pulse 2^-21 revolution (0.618″); the pulses are emitted at
  3200 a second; the hardware takes them from GYROCMD while bit 10 is set and turns the platform
  about that stable-member axis.
- Fresh start: OPTMODES bit 10 (optics zeroed) clear → alarm 120. **Decision**: the set-up holds
  the mode switch at ZERO for 16 s then sets it to CMC (the crew's ZERO OPTICS), as on board.

## R3 · Star catalogues and frame

- Navigation stars: `sky::CATALOGUE` (Luminary's table, identical to Comanche's CATLOG: 37 half
  unit vectors in the basic reference system, mean equator and equinox of 1969.5). Codes 01–45
  octal = stars 1–37.
- Background: the Yale Bright Star Catalogue, 5th revised edition (Hoffleit and Warren 1991,
  NASA ADC / CDS V/50, public domain) — new SRC-42. 287 stars to V = 3.5; the J2000 positions
  precessed to 1969.54 (Meeus eq. 21.4) and stored as unit vectors with the magnitude, generated
  by `scripts/bright-stars.py` into a Rust table. Proper motions ignored (under 0.01° for these
  stars over 30 years, except a handful near 0.03°).
- The cruise frame (mean equator of date, July 1969) and 1969.5 differ by under 0.001°: taken
  as the same.

## R4 · Platform drift (placeholder)

- **Decision**: a constant drift rate about each stable-member axis from the start of the phase
  (2:34:00), so that at 24:16:22 the torquing angles N93 equal Apollo 11's (−0.493°, −0.191°,
  −0.024°) [SRC-41 GET 024:16:22]: the platform has turned by minus those angles. About
  −0.023°/h in X: larger than a real IMU's (the real platform had been realigned at 5:35 and
  9:22, and a PTC REFSMMAT used), a placeholder chosen to reproduce the N93 the crew saw.
- The drift moves `world.platform`; the IMU's CDUs and PIPAs follow it, so a burn on the drifted
  platform is off by the misalignment (about 0.5°).

## R5 · The simplified P52

- Two marks: each gives the star's direction in stable-member axes from the optics angles (R1)
  and the IMU gimbal angles latched at the mark; the catalogue gives it in the reference frame
  (through REFSMMAT). Star angle difference = |angle between the two measured − angle between
  the two catalogue directions| (N05, 0.01° units).
- Torquing angles (N93): the small rotation taking the measured stable-member frame onto the
  REFSMMAT's (TRIAD on the two pairs), shown as X, Y, Z in 0.001°; PRO commands them as gyro
  torquing about the stable-member axes, at 3200 pulses a second of 0.618″.
- Auto optics (R52 simplified): with the switch at CMC the computer commands the optics toward
  the star's angles (inverse of R1, the star in body axes from the IMU angles) at the servo rate.

## R6 · Optics rates and fields (placeholders unless noted)

- Servo: up to 20°/s on the shaft and 10°/s on the trunnion (placeholder), nulling the optics
  error counters the computer's drive fills (Comanche's OPTDRIVE: a quarter of the error every
  480 ms, at most 165 counts); hand controller slow 0.05°/s and fast 2°/s per key press held
  half a second (placeholder, slowed from 0.1°/s while implementing so a star can be centred to
  0.005°; the real controller was proportional).
- Fields: sextant 1.8° at 28×, telescope 60° at 1× (CSM optics as commonly described; no SRC
  found yet, named placeholders in the source gaps table).
- Sun glare: stars within 15° of the Sun hidden (placeholder; Comanche's own constraint in
  P52/R56 rejects stars too near the Sun).

## R7 · P52 event and attitude

- Event at 24:02:00: a jump target before MCC-2's PAD read-up (25:49:20); CAPCOM McCandless'
  call; the spacecraft placed at roll 330.5, pitch 086.3, yaw 000.0 [SRC-41 GET 022:55:09],
  taken as the IMU gimbal angles (outer, inner, middle) on the drifted platform, rates zero.
  Vega and Nunki are codes 36 and 37 octal (catalogue stars 30 and 31; the AFJ quotes the DSKY
  codes) and must be in the sextant's reach from there. Implemented: Apollo 11's angles were on
  its PTC REFSMMAT, not the simulation's, so the attitude is computed instead: the shaft axis on
  the middle of the two stars (both then within 33°, inside the auto optics' 50° trunnion limit),
  rolled about it in 5° steps to keep the middle gimbal smallest.
- Calls: 24:02 Houston "ready for your P52"(adaptation), 24:16:58 "After you've completed P52,
  we'd like to uplink you a new state vector." [SRC-41].

## R8 · Keys (front-end)

- `e` cycles the view: map → telescope → sextant → map.
- `y` cycles the optics mode switch: ZERO → CMC → MANUAL.
- Optics hand controller (MANUAL): `B`/`N` shaft −/+ (`L` is the THC's, so `H`/`L` were not
  free), `G`/`T` trunnion −/+, `F` slow/fast.
- `M` MARK, `R` MARK REJECT.
