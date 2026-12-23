# Research: Lunar surface

Sources: the ALSJ surface pages (post-landing, EVA preparations, the EVA, closeout, rest, return
to orbit; SRC-49), the Mission Report (SRC-08), Luminary099 (SRC-01/SRC-02). Notes kept from the
survey: GETs are the ALSJ corrected transcript's, good to 2–3 s.

## R1. The timeline flown

- **Decision**: start 102:46:00 (touchdown 102:45:39.9, "The Eagle has landed" 102:45:58), the
  computer in P00. Calls and events: Stay for T1 102:47:06; Stay for T2 102:51:45; the first
  alignment flown by the player (Apollo 11's two-star P57: N05 at 103:47:19, N93 at 103:47:42);
  Stay for T3 104:21:16; depress 108:22:06; hatch open 109:07:33; first step 109:24:15; hatch
  closed 111:39:13; jettison and repress complete 114:18:27; rest 114:52:57 to the wake call
  121:40:36; drift check from 121:51 (Apollo 11: N93 at 122:17:07, −0.699/+0.695/−0.628°, N05
  0.07°); ascent PAD 122:51:36 (TIG 124:22:00, N76 55349, 00322, +0017); CSI PAD 122:54:52;
  lift-off alignment from 123:31:24 (N05 and N93 at 123:44:15, torquing about 0.09°); end
  124:18:00 (phase 07's start).
- **Rationale**: the three alignments a player can fly on the DSKY, the waits as jumps.
- **Alternatives**: the gravity-only P57 (103:05–103:14) and the Rigel-plus-gravity P57 (104:03 to
  104:16): left out (the first ended in recycles, the second duplicates the drift check's
  technique); the LM P22 at 122:20 (alarm 526 after three minutes): left out.

## R2. The platform: inertial against a turning site

- **Decision**: the simulation keeps its site-fixed frame and the LM at rest (APS-41: the bodies'
  Moon does not rotate). The LM's IMU gains a stable member whose orientation `B` (stable member
  to basic reference) is constant but for the gyro drift and the torquing; its orientation in
  the simulation frame is `Local(t)·B`, with `sky::Local` (Luminary's MOONMX and RLS). The CDUs
  are the gimbal angles of the body against that orientation; the PIPAs read the sensed velocity
  change in stable-member axes. In every other phase the stable member stays the simulation
  frame (identity), as today.
- **Rationale**: Luminary's P57 works in the basic frame (the catalogue) and the Moon-fixed frame
  (RP-TO-R, RLS): an inertial platform under the turning site is what it expects, and the AOT's
  sky (`sky::stars`) already turns with the site. Gravity's direction drifts in the stable member
  about 0.55° an hour, as on the Moon.
- **Alternatives**: freezing the sky at touchdown (inconsistent with Luminary's catalogue and
  WM); moving the LM with a rotating Moon (changes every LM phase).

## R3. Gyro drift and initial misalignment

- **Decision**: a constant drift rate per stable-member axis that reproduces Apollo 11's drift
  check: −torquing / 18.02 h (P57 #3's torquing at 104:16:08 to the drift check's at 122:17:07),
  i.e. about +0.0388, −0.0386, +0.0349 °/h (signs fixed by the test that flies the drift check).
  The landing orientation carries a small misalignment at the start (placeholder: 0.05°, −0.08°,
  0.03°, as no source gives the first P57's torquing).
- **Implementation note**: the REFSMMAT the computers start with is the lift-off orientation, the
  site's axes at TIG 124:22:00, and the platform starts on it turned by the misalignment. Table
  9.6-I supports it: the option 4 at 104:16 torqued 0.28°, the lift-off alignment only 0.09°, so
  the crew's platform was already near the lift-off orientation. A REFSMMAT on the site's axes at
  the start made the lift-off alignment's N93 about 12° (the Moon's turn in 21.5 h).
- **Rationale**: the drift check's numbers are the mission report's; the first alignment needs
  something to correct.
- **Alternatives**: a random drift (not reproducible against the source).

## R4. The AOT

- **Decision**: six detents with Luminary's pad-loaded azimuths and elevations (AOTAZ 0o65244,
  0o77762, 0o12476, 0o25247, 0o37771, 0o52510; AOTEL 0o07777, 0o10006, 0o10006, 0o10000,
  0o07772, 0o07771; CDU scaling, 0o40000 = 180°): about −60°, 0°, +60°, +120°, 180°, −120° at
  45°. The optic axis in navigation-base axes is OANB's (sin el, cos el sin az, cos el cos az),
  UYP = (0, cos az, −sin az), UXP = UYP × OA. The reticle's cursor and spiral follow R59 and
  SURFSTAR: for a star at angle `sep` from the axis, cursor = YROT (its polar angle from OANB's
  reference), spiral = YROT + 12·sep (mod 360°); SURFSTAR inverts them,
  sep = (360° + spiral − cursor)/12. The field is 60° wide (R59's 30° test). Stars: the 37
  catalogue stars and the bright stars (`stars::bright`) through `sky::Local`.
- **Correction (implementation)**: R59 measures the cursor as the polar angle of the normal
  OA × star, not of the star: cursor = star's polar angle + azimuth + 90°, and SURFSTAR inverts it
  with the same quarter turn. Luminary099's prefilled V06N79 differed from ours by 90.02° until the
  quarter turn was added (`QUARTER` in `simplified/aot.rs`).
- **Rationale**: the player then does what Aldrin did: turn the cursor and the spiral onto the
  star and read the counters; the computer turns the readings into a line of sight exactly as
  Luminary does. One geometry module serves the view, the simplified LGC and the tests (a round
  trip with R59's forward formula).
- **Alternatives**: a mark-when-centred telescope (not the LM's surface technique).

## R5. P57's display flow (Luminary099, checked on the emulator)

- **Decision**: P57 → V04N06 (R1 00001, R2 option, 3 by default; V22 loads 4) → PRO →
  V05N06 (R1 00010, R2 technique, R3 flag bits; V22 loads 2 or 3) → PRO → for option 4 V06N34
  (TALIGN; the lift-off alignment loads 124:22:00) → for technique 3 the gravity determination
  (V06N04: the gravity error angle) → per star: V01N70 (star code, V21), PRO, R59's V06N79
  acquisition aid (cursor, spiral, detent) when the star is in a detent, PRO, V01N71 (detent and
  star code), PRO, V54N71 (MARK X or Y), V06N79 (the crew loads cursor and spiral, V24), PRO →
  V06N05 (star angle difference, or for technique 3 the gravity-star check) → PRO → V06N93
  (torquing angles) → PRO torques → V06N89 (landing site) → PRO → P00. V32 recycles, V34
  terminates. The technique-0 run on the emulator showed V04N06 → V05N06 → V50N25 00014 → V06N05
  → V06N93; the technique-2 run showed V01N70 then V01N71.
- **As implemented (emulator runs)**: after V54N71's MARK a transient V06N71 shows, then V06N79
  flashes prefilled with R59's predicted counters (V24 loads them; pinball shows V21/V22 while
  loading); V06N93's PRO leads to V50N25 R1 00014 (P57POST: PRO aligns again through P57JUMP,
  ENTR finishes); after technique 2, V06N89 shows the landing site (garbage while GSAV is zero:
  the crew keys V34, as Apollo 11 did at 103:50:20), then V37 flashes and `00E` selects P00.
  Technique 3 goes through GVDETER, V06N04 and V06N22 before the first star. Luminary writes the
  registers over several steps, so the scripted crew reads only displays held steady. The
  simplified LGC follows the same flow (with V50N25 and N89); its gravity determination does not
  coarse-align the platform.
- **Rationale**: both computers present the same flow; the full-flight test drives both with one
  scripted crew.
- **Alternatives**: none.

## R6. Luminary099 on the surface

- **Decision**: `Luminary::apollo11_surface`: started, pad load (RLS, WM, AOTAZ/AOTEL as
  Apollo 11's), REFSMMAT = the real basic-to-stable-member turn at the start, SURFFLAG set, the
  LM's state vector in the basic frame at rest on the turning Moon, the CSM's, the mass, the
  clock. WM is not zeroed (no landing program runs). The LM's MARK X, MARK Y and MARK REJECT
  reach channel 16 bits 3, 4 and 5 with MARKRUPT; the gyro torquing pulses (GYROCMD, 3,200 a
  second) are counted for the LM as for the CM. Jumps set the clock (`set_get`).
- **As implemented**: a jump also uplinks fresh LM and CSM state vectors (`uplink_surface`):
  without them P00 integrates hours of orbit and refuses V37 for about 14 minutes. The CSM is a
  circular 60 n.mi. orbit in the site's up/west plane at TIG, heading west, so that Luminary's
  LSORIENT gives the site's axes; `set_tig` loads the ascent's TIG.
- **Rationale**: Luminary then runs its own P57 against the simulated platform and AOT.
- **Alternatives**: driving Luminary's P57 with the reference = simulation frame trick of the
  landing (breaks the catalogue's directions).

## R7. Outcome and score

- **Decision**: at 124:18:00 the platform's angle to the lift-off orientation (the site's frame at
  124:22:00 as an inertial orientation) gives "Ready for lift-off" within 0.1°, else "Not
  aligned". Score: 40, plus up to 30 for the alignments' star angle differences (full under
  0.1°), plus up to 30 for the final misalignment (full under 0.05°, nothing beyond 0.5°).
- **Rationale**: phase 07 starts with the platform on the site frame at TIG.
- **Alternatives**: scoring the CAPCOM calls (nothing for the player to do).

## R8. Jumps

- **Decision**: targets in order: T2 (102:51:40); after the first alignment: T3, depress, hatch
  open, first step, hatch closed, repress, rest, wake, drift check (121:51:00); after the drift
  check: ascent PAD (122:51:30), CSI PAD, lift-off alignment (123:31:00); after it: the end. No
  jump during a P57, nor past an alignment still to fly. A jump sets the clocks, turns the
  platform (drift integrated), and lets the calls between be logged.
- **Rationale**: the stay is 21.5 hours; the player flies the three alignments.
