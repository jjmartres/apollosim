# Research: Undocking and descent orbit insertion

Notes: `scratchpad/doi-notes.md` (session); sources SRC-08 (1971 edition) and SRC-48 (AFJ day 5).

## R1. Phase window and start
- **Decision**: start at 100:12:00 (undocking, SRC-08 event list), Eagle released with no relative
  velocity; end at 102:23:05 (phase 05's start).
- **Rationale**: the docked stack's dynamics add nothing to play; the undocking is logged.
- **Alternatives**: start docked at 100:00 (needs a docked LM model) — rejected.

## R2. Start state built backwards
- **Decision**: phase 05's start state (`initial_state`, 102:23:05, descent frame: site on +X,
  orbit in the X–Z plane) is coasted back to DOI's cutoff (101:36:44), DOI's ΔV is removed
  (Apollo 11's PAD direction, 76.4 ft/s, finite burn flown backwards), and the state is coasted
  back to 100:12:00. The masses are phase 05's plus the propellant DOI burns.
- **Rationale**: continuity by construction: a DOI flown as the PAD says ends on phase 05's
  start; check: the undocking state is compared with table 7-II (62.9 n.mi., 5,333.8 ft/s) within
  3 n.mi. and 15 ft/s.
- **Alternatives**: table 7-II's undocking state forward (no continuity guarantee).

## R3. Columbia and its separation
- **Decision**: Columbia is the simulation's target; at 100:39:52.9 it gains 1.4 ft/s radially
  down (SRC-08 table 7-V: 1.4 ft/s, 5.2 s; Apollo 11's separation was radial) over 5.2 s.
- **Rationale**: the separation and the growing range are visible; Columbia's orbit is not
  otherwise used.

## R4. The DOI PAD and the ground's solve
- **Decision**: Apollo 11's PAD (TIG 101:36:14.07, N81 −75.8, 0, +9.8 ft/s, HA 57.2, HP 8.5,
  attitude 000/293) is displayed with the ΔV solved by the ground: Newton on the three LV
  components over the finite burn (15 s at 10%, then 40%, cutoff on the ΔV) so that the coasted
  state at 102:23:05 reaches phase 05's start position. N42 shows the resulting apsides.
- **Rationale**: phases 02 and 03 solve on the simulation's trajectory; here the target is the
  continuity with phase 05.

## R5. LGC P30/P40 (simplified)
- **Decision**: new programs 30 and 40 in the simplified LGC, after Luminary's flow:
  - P30: V06N33 (TIG), V06N81 (ΔV LV), V06N42 (HA, HP, ΔV), then P00.
  - P40: V50N18 (attitude: +X along the ΔV, the DAP turns), V06N40 from TIG−30 (TGO, VG, ΔV
    measured; blank TIG−35), ullage from TIG−7.5, V99N40 at TIG−5 (PRO enables), ignition at 10%,
    VG reduced by the sensed ΔV, the thrust direction held along VG, cutoff when VG is spent,
    V16N85 (residuals in body axes) for trim; PRO ends to P00.
- **Rationale**: the DSKY flow is Luminary's (SRC-01 `P40-P47.agc`, `P30-P37.agc`), the burn
  logic is the CMC's (APS-104) and BURNBABY's DPS ignition (APS-72).

## R6. Luminary099
- **Decision**: `Luminary::apollo11_doi(&Coast)`: the LM and CSM states, the clock at GET, the LM
  mass (DPS), REFSMMAT on the descent frame, the undocked DAP. `Luminary::uplink(get, lm, csm)`
  writes both permanent states (and average-G's RN/VN if SERVICER runs), as Comanche's does.
  Luminary's own P30/P40 then run.
- **Risk**: P30/P40 have not run on the emulator yet; the full-flight test proves them.

## R7. The throttle
- **Decision**: `Crew.throttle` (0 to 1, the TTCA's throttle lever in manual), keys `[`/`]` by
  steps of 10%; the DPS takes the larger of the computer's command and the manual throttle, as the
  LM's throttle summing does.
- **Rationale**: Apollo 11's DOI: 15 s at 10%, then 40% by hand (SRC-48, the mission report's
  30.0 s).

## R8. Jumps
- **Decision**: `Flight::jump_target`/`jump` for phase 04, as the cruise has: targets the DOI PAD
  read-up (100:20:32), 15 min before DOI's TIG; after DOI, the AOS (102:16:00) and the end.
  None during a burn, none past an unflown DOI. Both spacecraft coast analytically; the computer
  receives the state vector (LGC `navigation.load` + clock; Luminary `uplink`). Recorded as
  `Act::Jump`.

## R9. Timeline (SRC-48, CAPCOM Charlie Duke)
| GET | Event |
| --- | --- |
| 100:12:00 | undocking (start) |
| 100:16:00 | AOS |
| 100:18:04 | "The Eagle has wings." |
| 100:18:09 | "If you'll give us P00 and Data, we've got some loads for you." (LM state vector uplink) |
| 100:20:32 | DOI PAD |
| 100:22:05 | PDI PAD |
| 100:33:47 | "You are Go for separation, Columbia." |
| 100:39:52.9 | Columbia's separation burn |
| 101:17:53 | "Eagle, Houston. You are Go for DOI." |
| 101:24:13 | "Twelve minutes 'til ignition." |
| 101:25:27 | "Three minutes to LOS. Both looking good going over the hill." |
| 101:28:00 | LOS |
| 101:36:14.07 | DOI TIG |
| 102:16:00 | AOS |
| 102:23:05 | end |

## R10. Outcome and score
- **Decision**: `Outcome::DescentOrbit` at the end (orbit and end-state miss in the debrief);
  `NoDoi` 10 min after TIG without DOI; `Crash` if the perilune is below the surface at the end.
  Score: 40 in orbit, up to 30 for the perilune (within 2 n.mi. of 8.5: 30, −5 per n.mi. beyond),
  up to 30 for the end state (within 2 km: 30, −3 per km beyond).
- **Mission select**: "LM · P30 P40", difficulty 3, 131 minutes.
