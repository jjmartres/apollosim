# Data model: Lunar surface

## Platform (sim, `imu`)

- `basic`: the stable member's orientation against the basic reference frame (quaternion);
  `None` outside phase 06 (the stable member is the simulation frame).
- `drift`: gyro drift rates, rad/s, stable-member axes (R3).
- Behaviour: orientation in the simulation frame = `Local(t)·basic`; the drift turns `basic` by
  `drift·dt`; the computer's torquing turns it by the commanded angles. CDUs and PIPAs read
  against it.

## Aot (sim, `aot`; geometry in agc `simplified::aot`)

- `detent`: 1–6; azimuth and elevation from Luminary's pad load (R4).
- `cursor`, `spiral`: the reticle's angles, degrees, 0–360, steps of 0.01° (fine) or 1° (coarse).
- Field: the stars within 30° of the optic axis, each with its cursor and spiral.
- Marks: MARK X, MARK Y, MARK REJECT presses, as crew acts.

## Surface alignment (sim, `surface`)

- `option` (3 or 4), `technique` (2 or 3), `stars` (codes), `n05` (degrees), `n93` (degrees ×3),
  `at` (GET of the torquing).
- Apollo 11's three (R1): two stars Rigel and Navi; Capella and gravity (N05 0.07°, N93 −0.699,
  +0.695, −0.628); landing site, one star and gravity (torquing about 0.09°).

## Ground (sim, `surface`)

- Timeline events: GET, kind (call, event, PAD, alignment window, end), text, jump target.
- Done events (bits), the alignments flown, the end.

## Outcome (sim, `touchdown::Outcome`)

- `ReadyForLiftOff`, `NotAligned`, with the final misalignment (degrees) and the score (R7).

## LGC P57 state (agc, `simplified::p57`)

- Stage (option, technique, TALIGN, gravity, star request, acquisition aid, detent, mark, reticle
  load, N05, N93, N89), option, technique, star codes, measured star vectors (SM), gravity (SM),
  the Moon's turn (landing site in the basic frame at an epoch, the Moon's spin vector) from the
  scenario.
