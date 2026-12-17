# Research: Rendezvous with Columbia

## R1 — Initial conditions at 124:51:00

- **Decision**: both orbits in the simulation's X–Z plane (orbit normal −Y, the plane of the
  ascent).
  - **Eagle**: 47.3 by 9.5 n.mi. above the landing-site radius [SRC-08 §5.6, SRC-39 124:31:00],
    perilune on the landing site's direction, phased so that Eagle is at its apolune at the CSI
    PAD's TIG, 125:19:34.7 [SRC-39 122:54:52].
  - **Columbia**: 62.4 by 56.6 n.mi. [SRC-08 §6, orbit at 126 h], perilune 240° from the site's
    direction, 9.232° of central angle ahead of Eagle at 124:51:00.
- **Rationale**: the coelliptic plan puts CSI at an apsis of the LM's orbit and CDH half an orbit
  later (Luminary's P32 takes TCDH as the NN-th apsis after CSI, NN = 1 on the PAD). A first
  calibration kept the insertion state (60,300 ft just past perilune at 124:29:17): Eagle was then
  past its apolune at TIG, the orbit after CSI nearly circular, its next apsis 27 minutes on
  instead of 58, and Luminary's P32 iterated to alarm 605. Placing the apolune at TIG puts the
  insertion at about 64,800 ft instead of 60,300: a modelling choice, the insertion being out of
  the phase. Columbia's perilune and lead were then fitted (two-body, scratch prototype) on the
  nominal solutions; both computers' full flights give:

  | Burn | Simplified | Luminary099 | Apollo 11 |
  | --- | --- | --- | --- |
  | CSI | 51.5 ft/s at 125:19:34 | 51.6 at 125:19:35 | 51.5 ft/s at 125:19:35 |
  | CDH | 13.3 at 126:17:43 | 12.3 at 126:17:44 | 19.9 at 126:17:46 |
  | TPI | 24.5 at 126:56:26 | 24.2 at 126:56:03 | 25.1 at 127:03:31.6 |
  | MCC1, MCC2 | 0.5, 0.6 | 1.1, none needed | 1.0, 1.3 |
  | Braking | 30.9 | 30.1 | — |

  CDH is smaller than Apollo 11's: the CSM's ellipticity gave Apollo 11 an 18.2 ft/s vertical
  component that the fitted geometry halves. TPI comes on the 26.6° elevation angle near the
  PAD's 126:57:00, not Apollo 11's 127:03:31 (6 min 39 s late after the CSI and CDH
  dispersions).
- **Alternatives**: chaining from the ascent's end state (rejected: phases start from their own
  sourced conditions); a circular CSM orbit (rejected: CDH would be zero, unlike Apollo 11);
  keeping the insertion altitude (rejected: Luminary's P32 does not converge, above).

## R2 — Masses

- **Decision**: the ascent stage at insertion, 5,928.6 lb [SRC-08 table A]: ascent propellant
  402 lb [SRC-08 §9.13.2, left at jettison, no later APS burn], RCS 251 lb (placeholder: the
  ascent's 315 lb at lift-off less what the ascent flights use, about 64 lb), the rest dry.
- **Rationale**: the rendezvous burns are RCS only; the total sets the jets' acceleration.

## R3 — Columbia

- **Decision**: a point mass integrated beside Eagle with the same RK4 step and the same central
  gravity; no attitude, no burns.
- **Rationale**: Collins made no burn in the nominal sequence; docking is out of scope.

## R4 — Rendezvous radar

- **Decision**:
  - **Antenna**: shaft and trunnion angles in the navigation base, with the line of sight
    (sin S cos T, −sin T, cos S cos T) [SRC-01 `LEM_GEOMETRY.agc` RRNB]. The modes and limits
    are the program's: mode 1 |T| ≤ 55°, S in −70° to 59° [SRC-01 `P20-P25.agc` RRLIMCHK].
  - **Slewing**: the antenna slews at the rate the computer commands: CDU error counter totals
    at 0.026°/s per pulse, ±384 pulses. This rate per pulse is inferred from RDESGAIN/RRSPGAIN.
  - **Lock-on**: when tracking is enabled (channel 12 bit 14) and Columbia is within 2° of the
    boresight, within 400 n.mi. and not behind the Moon, the radar locks on. While locked the
    antenna follows the line of sight, and data good is on.
  - **Range**: from 9.38 ft per bit, or 75.04 ft per bit on high scale (above 46 n.mi.).
  - **Range rate**: N = 17000 − ṙ/0.6278 ft/s.
  - **Power**: the RR mode switch is at LGC throughout (channel 33 bit 2). After any restart the
    CDUs zero, then count up to the antenna angles (turn-on, about 10 s).
- **Rationale**: these are the facts Luminary099's P20 reads and checks; the beam width is a
  placeholder for the lock-on cone.
- **Alternatives**: a full search and side-lobe model (out of scope); the simplified computer
  reads the same sensors in physical units.

## R5 — The thrust/translation controller

- **Decision**:
  - **Crew input**: a translation on each body axis: −1, 0 or +1.
  - **Simplified computer**: its DAP adds the jets whose thrust axis is the commanded direction
    to its attitude jets. There are 4 jets for ±X and 2 each for ±Y and ±Z.
  - **Emulator**: the translation goes on channel 31 bits 7–12 (active low) [SRC-01 channel
    descriptions], and Luminary099's DAP fires the jets.
  - **Player keys**: shifted letters, each press holding the translation for 0.5 s (a repeat
    extends it):
    - U / O: up / down (+X / −X);
    - J / L: left / right (−Y / +Y);
    - I / K: forward / aft (+Z / −Z).
- **Rationale**: terminals without key-release events still work; the crew nulled N85 with short
  pulses.

## R6 — The simplified computer's rendezvous programs

- **P20**:
  - **Pointing**: points +Z at Columbia with the DAP from the two state vectors. The crew keys
    PRO at V50N18 when the line of sight is more than 15° off.
  - **Radar**: designates the antenna to the computed line of sight and enables tracking.
  - **Lock check**: shows V50N72 (flashing, PRO to confirm the lock).
  - **Tracking display**: then V16N54 (range n.mi., range rate ft/s, angle θ).
  - **Marks**: counted every 30 s while locked. They are not incorporated, because the
    simplified computer's state vectors are exact; this is documented as a simplification.
- **P32 (CSI)**: V06N11 (TCSI), V06N55 (NN, E), V06N37 (TTPI), then V06N75 (ΔH, ΔT
  CSI→CDH, ΔT CDH→TPI), V06N81 (LV ΔV), V06N82 (CDH ΔV), V16N45 (marks, time to go, MGA), PRO
  (final) and PRO, then P00. The computation is a secant iteration on the horizontal CSI ΔV:
  1. CDH comes NN half periods of the post-CSI orbit after CSI, as in Luminary's near-circular
     branch [SRC-01 `P32-P35_P72-P75.agc` NTP/2].
  2. CDH makes the orbit coelliptic with Columbia: same semi-major axis less ΔH; radial rate
     scaled by (a_c/a)^{3/2}.
  3. The elevation angle at TTPI must equal E (26.6°).
- **P33 (CDH)**: V06N13 (TCDH), V06N75, V06N81, V16N45 ×2; the coelliptic ΔV from the state at
  TCDH.
- **P34 (TPI)**: V06N37 (approximate TTPI), V06N55 (E, central angle 130°); with E ≠ 0 TTPI is
  searched (bisection on the elevation angle) and V06N37 shown again. Then V06N58 (post-TPI
  perilune, ΔV TPI, ΔV TPF), V06N81 and V06N59 (LOS frame), V16N45 ×2. The intercept is a
  Lambert solution (universal variables) to Columbia's position after it has moved 130°.
- **P35 (midcourse)**: TIG = now + 15 min (ATIGINC); the same Lambert to the same intercept time;
  V06N81, V06N59, V16N45 ×2.
- **P41 (RCS thrusting)**:
  1. V50N18 (auto maneuver to the burn attitude; PRO maneuvers, ENTER ends it).
  2. V16N85, VG in body axes.
  3. The DSKY blanks at TIG−35 s.
  4. V16N85 flashes at TIG.
  5. VG falls with the PIPAs; PRO ends the burn and returns to P00.
- **Kepler propagation**: universal-variable Kepler in Rust. The burns use the simplified
  computer's state vectors.

## R7 — Luminary099 set-up for the rendezvous

- **Decision**: started like the ascent's set-up, plus:
  - Eagle's and Columbia's permanent state vectors at 124:51:00;
  - FLGWRD10 APSFLAG (ascent stage DAP), the mass, the clock;
  - SURFFLAG clear;
  - the radar pad loads already in the pad table (RMAX, VMAX, WRENDPOS…), and ATIGINC = 15 min;
  - the RR mode switch at LGC from the start.
  The REFSMMAT is the landing one, as Apollo 11's realignment in orbit kept the same orientation
  within degrees.
- **Reference frame** (found by the full flight): Luminary's Lambert routine INITVEL (P34, P35)
  does not take the direction of motion from the velocity: it takes the sign of the transfer
  plane's normal along the reference Z axis, lunar orbits about −Z (Apollo's were retrograde,
  near-equatorial) [SRC-01 `P34-35_P74-75.agc` INITVEL3, RTX1 −10 for the Moon]. With the
  simulation frame as reference the orbit's normal is −Y, its Z component zero, and P34 solved
  the long way round: a TPI of 10,500 ft/s. So for the rendezvous the reference frame is the
  simulation frame turned a quarter about X (normal on −Z): the state vectors are uplinked in it,
  and the REFSMMAT keeps the stable member on the simulation frame. The descent and the ascent,
  which use no Lambert solution, keep the identity.
- **Risk**: Luminary's orbit integration may add perturbations that the simulation does not
  model. If they appear (a few hundred metres over three hours), radar marks will correct them,
  as in flight. The full-flight test measures this.

## R8 — The scripted crew (tests) and braking

- **Decision**: the test crew keys the checklist:
  - V37E20E, then PRO at V50N18 and at V50N72; PRO at V06N49;
  - V37E32E, loading N11 125:19:34.70 and N37 126:57:00, PRO through, then V37E41E for the burn;
  - P33 at 126:00, P34 at 126:35, P35 at 126:58 and again at 127:13: both computers put the
    midcourse 15 minutes after P35 starts, so the crew calls it right after TPI and right after
    the first midcourse, as on Apollo 11 (TPI + 15 and + 30 min);
  - V25 loads, on a steady V06 only, for N11, N37 and N55 (N55: NN = 1, E = 26.6°, and 130° in
    P34, which P32 and P34 zero); PRO at R60's V50N18 to manoeuvre, ENTER once turned; presses
    spaced by 2 s, Luminary reading a key held 0.3 s later as held;
  - at each burn it nulls N85 with translations (each component above 0.2 ft/s gets a pulse);
  - once out of P41 after the second midcourse it brakes with the LM's +Z on the line of sight, on the gates:
    range-rate limits of 30 ft/s at 1.5 n.mi., 20 at 1 n.mi., 10 at 0.5 n.mi., 5 at 1,000 ft,
    2 at 500 ft, 0.5 at 150 ft. It also nulls the line-of-sight rate with Y/Z translations.
- **Rationale**: Armstrong's and Collins' call-outs (SRC-39 127:36:14, 127:41:21, 127:43:43,
  127:46:13) sit on these gates.

## R9 — Warp

- **Decision**: ×1, ×2, ×5, ×10, ×50, ×100.
- **Rationale**: three hours at ×100 is under two minutes. The emulator runs over 100 times
  faster than real time.

## R10 — Front-end

- **Tapes**: in the rendezvous the tapes show the RR range (n.mi./ft) and range rate, with OFF
  when there is no data good.
- **Window**: Columbia is drawn as a bright dot, then a small CSM shape whose size follows its
  angular size (11 m long) once it exceeds a cell.
- **Header**: "Apollo 11 · rendezvous · P20".

## R11 — CAPCOM and Columbia

- **Decision**: event- and time-driven calls from SRC-39:
  - "Got a good lock-on" is the crew's, so it is not used;
  - after the CSI burn: Evans' burn-report request (125:58:46);
  - before CDH: "For a warm feeling, we are agreeing with your CDH";
  - before TPI: "All your solutions look good to us";
  - Collins' one minute to TIG (127:02:32);
  - after TPI: Evans' "Aft Omni ... we'll see you at 127 plus 51";
  - Collins' closing calls on range (1.5 n.mi., 0.7 n.mi.);
  - at station-keeping: Evans' "Standing by".

## R12 — Debrief

- **Burns table**: CSI, CDH, TPI, MCC1, MCC2, each with GET and the ΔV actually flown (the
  PIPAs' sum during the burn), beside SRC-08's.
- **Charts**: range and range rate against time, with Apollo 11's call-outs; the RCS
  propellant.
- **Score**: 40 for station-keeping, plus 12 for each burn within tolerance (60), minus the RCS
  overuse.
