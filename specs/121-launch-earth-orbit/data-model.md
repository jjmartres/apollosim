# Data model: Launch and Earth orbit

## Saturn (simulation, `saturn`)

- `stage`: S-IC, S-II, S-IVB (first burn), or Coast (after cutoff).
- `engines`: the stage's engines lit (5, 4 after the inboard cutoff of the S-IC or the S-II's
  centre cutoff, 0 after cutoff).
- `mixture_shifted`: whether the S-II's mixture ratio shift happened.
- `tower`, `interstage`: still attached (their masses counted).
- `guidance`: the linear-tangent coefficients (pitch and yaw), the last solution time.
- `target`: the insertion target state (position, velocity) at 0:11:49.3.
- `events`: the events passed, with their GET (for the cockpit, the log and the debrief).
- Validation: event times within 2 s of FER table 2-2 (timed events exactly; the S-IVB cutoff by
  guidance).

## Boost reading (simulation → panels)

- stage name, engines lit, altitude (ft and n.mi.), inertial velocity (ft/s), altitude rate,
  acceleration (g), the abort mode (I-A until 0:00:44, I-B, I-C from 0:01:58, II from the tower's
  jettison, III from 0:05:27, IV from 0:09:00), the next event and its time.

## Insertion (simulation)

- GET, altitude, inertial velocity, flight path angle, inclination, apogee and perigee (n.mi.).
- Apollo 11's: 0:11:49.3, 103.2 n.mi., 25,567.9 ft/s, 0.012°, 32.521°, 100.4 × 98.9 n.mi.

## Venting (simulation, `cruise::launch`)

- its start (the S-IVB's cutoff, GET s) and four inertial accelerations (m/s²), one per equal span
  from the start to 2:34:00, solved at the cutoff (least norm). Validation: each under 5 mm/s².

## Launch ground (simulation, `cruise::launch`)

- calls said (bits), stations' AOS/LOS, the ΔAZ correction, the uplink's done flag.
- jump targets (see research R7).

## Outcome (cruise `Outcome`)

- `ParkingOrbit { apogee, perigee }` (aligned within 0.1°) or `NotAligned { misalignment }`.
- score 0–100 (research R7).

## Lift-off input (computers)

- `Crew.on_pad: bool`: the lift-off discrete absent while true (until 0:00:00.6); false in every other phase.
- Comanche055: channel 30 bit 5; the simplified CMC reads the same field.
