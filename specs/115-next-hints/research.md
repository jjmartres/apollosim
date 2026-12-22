# Research: Next-action hints

## R1 — Where the hints are computed

- **Decision**: A new module `apollosim_sim::hints` computes them as a pure function from a
  `Situation` to a `Hint`. `Flight::situation()` (LM phases) and `Cruise::situation()` (CM
  phases) build the situation, and `Situation::sandbox(&Display)` builds it for the DSKY sandbox.
- **Rationale**:
  - The situation needs the flight's events (PAD, jump target, burns, touchdown, separation),
    which live in the simulation crate. The simulation crate has no I/O (constitution II), and
    the front-end only draws a string.
  - Both kinds of computer expose the same `Display` through the `Agc` trait, so the same
    hints work on the simplified computers and the emulators (FR-003). The emulators expose
    nothing richer than the display.
- **Alternatives**:
  - Hints in the bin (`app.rs`): it would grow further, and the hints could not be tested next
    to the scripted crews.
  - Reading the simplified computers' internal stages: this is impossible for the emulators
    and would break FR-003.

## R2 — Memory between frames

- **Decision**: A `Guide` keeps the last hint and the few facts the display cannot show:
  - the last targeting program finished in the rendezvous, so a flashing V37 means "41E" after
    P32–P35 and "20E" after P41;
  - whether the P30 loads were keyed.

  The app holds one `Guide` per flight. The flight never reads it.
- **Rationale**: the crews in the tests carry the same memory, and it is the least state that
  makes the hints right. A saved flight resumes with a fresh `Guide`, whose default reading of a
  flashing V37 in P00 is "41E if a targeting program ran since the last burn, else 20E". This
  can be derived from `burns().len()` and the GET schedule, so a resumed flight gets the right
  hint.
- **Alternatives**: a fully stateless function. The V37 case would then be ambiguous.

## R3 — The texts

- **Decision**: One table per phase, matched in order (first match wins):
  1. a recovery case: OPR ERR lit; a program alarm (1201 or 1202: "the landing goes on"; any
     other alarm: V05N09E shows it, RSET clears it);
  2. the flight is over (`DONE`);
  3. the phase's flashing displays (verb, noun, R1), each answered as the scripted crew
     answers it;
  4. the phase's waits (what to watch, `+` to warp, `j` when `jump_target()` is set).

  Each text is at most about 110 characters and leads with the keys. Keys are named as the key
  bar names them: `p` PRO, `⏎` ENTR, `r` RSET, `v`/`n` VERB/NOUN. A load is written as the crew
  keys it (`V25N76E +55349E +00322E +00017E`), with the PAD's numbers read from the PAD in hand
  (P30's N33 and N81).
- **Per phase** (summary; the table is in [contracts/hints.md](contracts/hints.md)):
  - **Descent (Apollo 11, simplified)**: PRO at V99 (ignition) and at V06N64. P64: the arrows
    redesignate the landing site. P66: `a` (ATT HOLD), `]`/`[` for the rate of descent.
    Contact: `V37E68E` once at rest.
  - **Descent (Luminary099)**: adds PRO at V06N61, ENTR at V50N25 00014 (no fine align), and
    PRO then ENTR at V50N18 once the attitude is reached.
  - **Apollo 12**: the same, plus "Houston uplinks the site update after PDI (UPLINK ACTY)";
    before launch `u` turns it off.
  - **Apollo 14**: at the flashing V99 the hint says "let TIG pass, then V21N01E 1011E 107E,
    PRO". Once PROG reads 71 after ignition, it says "V25N07E 105E 400E 0E, then
    V21N01E 1011E 77E (P63 back), or P70 starts".
  - **Ascent**: PRO at V06N33; the N76 load, then PRO; at V99, `S` ABORT STAGE, then PRO. Then
    P12 flies to orbit.
  - **Rendezvous**:
    - P20 tracking, and the next targeting program at its GET (125:00 P32, 126:00 P33,
      126:35 P34, 126:58 and 127:13 P35);
    - V06 loads from the CSI PAD (the crew's `LOADS`);
    - V50N18: PRO, then ENTR once turned;
    - V37: `41E` or `20E`;
    - V16N85: "null the residuals with the THC". The hint names the key for the largest
      residual: R1 → `U`/`O`, R2 → `L`/`J`, R3 → `I`/`K`. Then PRO once all are under
      0.2 ft/s;
    - after the fifth burn: "brake on the radar to station-keeping with `I`/`K`".
  - **Translunar**:
    - before TLI cutoff: watch on V16N62E;
    - with no PAD: `j` to the next event;
    - with a PAD and P00: `V37E30E`;
    - at V06N33 and V06N81: the PAD's loads, then PRO;
    - at V37 after P30: `40E`;
    - at V50N18: PRO, then ENTR;
    - V99N40, V16N40, V16N85 and V50N25: PRO;
    - in the P52 (at the jump to `P52_EVENT`): `V37E52E`. V04N06 option 3: PRO, else `V22E3E`.
      V50N25 00015: ENTR; 00016: PRO; 00014: ENTR. V01N70: `y` CMC, then PRO if the star code
      is right, else `V21E<code>E`. V51: centre the star (`y` MANUAL, `B`/`N`, `G`/`T`, `F`),
      then `M`. V01N71, V06N05 and V06N93: PRO.
  - **Entry**:
    - at the start: `j` to 2 min before separation;
    - `V37E61E`;
    - flashing V06N61, N60 and N63: PRO, each with its meaning;
    - V50N25 00041: PRO separates the SM;
    - after separation: `j` to entry interface − 2 min;
    - P63: wait for 0.05 g;
    - P64–P67: hands off (`a` and `←`/`→` to roll by hand);
    - V16N67: guidance done, watch the parachutes;
    - after splashdown: `DONE`.
  - **Sandbox**: a rotating tip keyed on the display (`V16N36E` the clock, `V35E` the lamp test,
    `V06N43E`), never a procedure.
- **Rationale**: the crews prove that following these answers reaches the nominal outcome, which
  satisfies SC-001 and SC-002.

## R4 — Layout

- **Decision**: `layout::cockpit(area, next)` returns an optional `next` rect.
  - When `next` is set and `area.height > MIN or FULL height`, one `Length(1)` row is inserted
    above the footer. Main keeps at least the DSKY's rows, because the extra row comes out of
    the surplus.
  - At the exact minimum height, the footer row is split: the NEXT text gets the left part,
    up to 60% of the width, and `KeyHints::fitting` trims the bindings in the rest.
  - With `next` unset, the result is identical to today's (SC-003).
  - The sandbox layout gets the same option.
- **Rationale**: this keeps the documented minimum sizes (FR-012) and gives taller terminals a
  full row.
- **Alternatives**: raising the minimum to 37/49 rows, or shrinking the instruments by one row.
  Both change existing screens and documented sizes.

## R5 — Setting, flag and key

- **Decision**:
  - The setting is `hints = true|false` in `Settings`, `true` when absent, and parsed like
    `nerd_font`.
  - `Store::save` is generalised to write the settings (theme and hints) instead of the flavor
    alone. `Flow::Themed` becomes `Flow::Settings`.
  - The flag is `--no-hints`. It wins for the session and the toggle is not saved while it is
    set.
  - The key is `h` (`Action::Hints`, focus `Any`), also handled on the mission select screen,
    where the footer shows `h hints`. The keys test guarding collisions covers it.
- **Rationale**: this follows the pattern of `nerd_font`/`--no-nerd-font`. `h` is free in every
  focus and on the mission select screen.
- **Alternatives**: hints off by default (rejected by the user), or a key other than `h` (no
  better free key).
