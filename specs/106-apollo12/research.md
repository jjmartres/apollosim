# Research: Apollo 12 pinpoint landing

## R1 · Sources

- **Decision**: register three sources: the Apollo 12 Mission Report (MSC-01855, March 1970),
  the ALSJ Apollo 12 landing page and the LROC 2016 coordinates of human artifacts.
- **Rationale**: the mission report is the primary source for the trajectory (table 5-III), the
  masses (table A-I, section 8.13), the event times (table 4-I) and the update (section 4.2.1).
  The ALSJ gives the air-to-ground words. LROC gives modern positions of the LM and Surveyor III.
- **Alternatives**: the press kit gives planned values only, with inconsistent map grids, so it
  is used for the planned touchdown time only.

## R2 · Update mechanism

- **Decision**: a ground uplink at 110:22:27 GET, the time the crew entered the update on Apollo
  12, applied to either computer.
- **Rationale**: Apollo 12's Noun 69 (DLAND, `LUNAR_LANDING_GUIDANCE_EQUATIONS.agc` in
  Luminary116) does not exist in Luminary099, where noun 69 is SPARE. A ground write of LAND is
  the closest Luminary099 equivalent, since the landing site was an uplinked quantity anyway.
  The simplified computer mirrors Luminary099's nouns, so it gets the same uplink rather than a
  Noun 69 that Luminary099 lacks.
- **Alternatives**:
  - Add Noun 69 to the simplified computer only. Rejected: the two computers would behave
    differently.
  - Patch the Luminary099 rope. Rejected: the constitution keeps the flight software unmodified.

## R3 · Navigation error

- **Decision**: the computers get the true state, and their landing site starts 4,200 ft uprange
  of the target (a rotation about the orbit normal, the simulation's Y axis). Guidance flies the
  LM relative to its site, so this is the same error as believing the LM 4,200 ft further
  downrange: without the update the LM lands about 1.2–1.3 km short. The +4,200 ft site update
  moves the site back onto the target.
- **Rationale**: the mission report gives a 4,200 ft downrange error, corrected by moving the site
  +4,200 ft downrange. Holding the error in the site keeps the computer's altitude exact.
- **Alternatives**: rotating the state vector given to the computers. Tried first and rejected:
  the believed position, coasted on its own arc, drifted below the truth (about 100 m by P64,
  growing), so P65 started high and the LM ran out of propellant hovering. On Apollo 12 the
  landing radar corrected the altitude; apollosim's crew bot does not incorporate it. A
  translation along +Z distorts altitude at PDI's 470 km range.

## R4 · Masses

- **Decision**:
  - total 33,719.3 lb (table A-I, DOI cutoff);
  - descent propellant 18,429 lb loaded, less the DOI burn (33,971.8 − 33,719.3 = 252.5 lb), so
    18,176.5 lb;
  - ascent 5,236 lb; RCS 634 lb, split over the two systems as Apollo 11's load is;
  - dry = the remainder.
- **Rationale**: these are direct table values, with no rocket-equation estimate needed.
- **Fuel percentages**: computed against the mission's own loaded descent propellant.

## R5 · PDI state and landing time

- **Decision**:
  - PDI at 110:20:38;
  - altitude 8.0 n.mi. (48,610 ft), with the press kit's planned 49,235 ft rejected for the
    flown value;
  - 5,566 ft/s; flight-path angle −0.02°;
  - PDI point 6.76° S 7.82° W, placed on the arc to Surveyor III (LROC 3.0162° S 23.4180° W);
  - TLAND = PDI + 716 s, the press kit's planned touchdown 11:56 after ignition.
- **Check**: the flown burn lasted 717 s, which agrees with the arc and the plan.
- **Caveat**: if the arc puts the landing outside 200 m with the nominal guidance, the spec's 6.76
  digit is the first suspect. Record any adjustment as a placeholder.

## R6 · CAPCOM script (ALSJ, Carr)

| Trigger | Delay | Words |
| --- | --- | --- |
| update uplinked (110:22:27) | 0 | "Intrepid, Houston. Landing site update, plus 04200, uplinked." (adapted) |
| burn 116 s, 195 s, 241 s, 363 s, 480 s | — | "Looking good at 2." … "You're Go at four. And Go past five." … |
| P64 selected | 6 s | "Roger. Copy P64." |
| P64 selected | 34 s | "Intrepid, Houston. Go for landing." |
| low-level light | 9 s / 28 s | "Low level." / "30 seconds." |
| contact | 0 s | "Roger. Copy Contact." |
| shutdown | 128 s | "Intrepid, Houston. You're stay for T1." |

The alarm answers stay Apollo 11's: Apollo 12 had no executive alarms. They apply only when the
alarms option is on.

## R7 · Debrief profile

- **Decision**: Apollo 12's points:
  - PDI at 110:20:38 (48,610 ft);
  - the crew's altitude call-outs from the ALSJ (44,700 ft at 110:23:10 and later ones);
  - P66 at 110:30:50 (368 ft, −8.8 ft/s);
  - contact at 110:32:36;
  - fuel: 5.6% at 110:31:59.6, then 1,175 / 18,429 lb at contact.
