# Research: Fast-forward to the next step

## R1. How fast can a flight run?

- **Measured** (release, one core, 30,000 cruise steps and 10,000 descent steps from the phase's
  start): cruise simplified 42,400 steps/s (×848), Comanche055 20,900 steps/s (×417); descent
  simplified 138,700 steps/s (×2774), Luminary099 30,000 steps/s (×599).
- **Decision**: no fixed rate: while a fast-forward runs, each frame runs steps until 24 ms of
  real time have passed (the rest of a 33 ms frame draws the screen), checking the clock only
  every 64 steps.
- **Rationale**: the speed then follows the machine and the computer, and the frame rate holds
  (constitution V). A 1 h coast takes about 4 s (simplified) to 9 s (Comanche055); the 20 h coast
  to MCC-2, 1.5 to 3 min.
- **Alternatives**: a ×1000 warp (would drop frames on the emulators and fall behind; the
  catch-up cap would silently slow it); a separate thread (the flight is not `Send` behind the
  AGC trait, and the gain is small).

- **After implementation** (release, one core, the attention compared after every step): lunar
  orbit simplified ×771 (1 h of coast in 4.7 s of steps), Comanche055 ×376 (9.6 s); descent
  simplified ×2550, Luminary099 ×547. With 24 ms of steps in a frame of about 28 ms, a fast-forward
  runs at about 85% of that.

## R2. What is a step?

- **Decision**: per phase, the times the player acts on or watches, already in the code:
  - Translunar: TLI ignition, each plan's PAD read-up and TIG (`PLANS`), the P52 at 24:02, the end.
  - Lunar orbit: LOI-1 ignition, LOI-2's read-up and TIG, AOS after LOI-2 (`AOS2`), the end.
  - Launch: the ΔAZ call (0:18:42), the night pass (0:45:00), the uplink (1:43:57), Go for TLI
    (2:26:38), the end (2:34:00).
  - Entry: CM/SM separation, entry interface.
  - Descent (11, 12, 14): PDI.
  - Ascent: TIG.
  - Rendezvous: each flown burn's TIG (CSI, CDH, TPI, MCC1, MCC2 from `mission`).
  - Undocking and DOI: the DOI PAD, DOI's TIG, AOS, the end.
  - Lunar surface: the stay's timeline (the jump list's times, each the moment before an event)
    and the end.
- The step is the first of these strictly more than 2:00 ahead; its stop time is step − 2:00.
- **Rationale**: "2 min before the step" means before the event itself, not before where `j`
  lands (which is often 15 min early).
- **Alternatives**: the jump target − 2:00 (stops 17 min before a TIG, and a second `>` would
  have nothing to do).

## R3. When is `>` refused?

- **Decision**: as `j` is, for the state (a burn, the boost, a P52 or P57, the end, an unflown
  burn that must come first such as LOI-1 or TLI's watch), and when no step is more than 2:00
  ahead. The refusal names the reason: "burning", "during the boost", "during P52", "flight
  over", "no step ahead".
- **Rationale**: the same situations where the player must act or watch.

## R4. What stops a fast-forward early?

- **Decision**: an attention snapshot taken after each step, compared with the one at the start:
  stop when a display starts flashing, the PROG light comes on or an alarm code is added, the
  engine lights, a PAD is read up (the count of PADs grows), or an outcome is set.
- **Rationale**: these need the player; a plain call (AOS, LOS, status) does not, and stopping
  on every call would make the fast-forward useless in lunar orbit.

## R5. Display

- **Decision**: the warp pill shows `▶▶ <step> −2:00 · <time left>` (time left to the stop point,
  GET format); `▶` is a plain Unicode glyph like the `×` of the warp, so no Nerd Font is needed;
  on arrival the notice reads "<step> in 2:00"; on an early
  stop "fast-forward stopped: <reason>"; on a refusal "no fast-forward now: <reason>".
- The NEXT hints that offer `j` add `· > fast-forwards`.
