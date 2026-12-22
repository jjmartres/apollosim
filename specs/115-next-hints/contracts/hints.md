# Contract: hints, key, setting and layout

## Player-facing

- `h` toggles the NEXT line in flight, in the sandbox and on the mission select screen, whose
  footer shows `h hints`. The help overlay lists `h` under General: "Next-action hints on or
  off (saved)". The same text appears in `--help`.
- `--no-hints` turns hints off for the session. It appears in `--help`'s options.
- The settings file accepts `hints = true` or `hints = false`. When absent, it means `true`.
- Line format: `NEXT` (or `FIX`, `DONE`) badge, one space, the text. A text that does not fit
  is cut with `…`.

## Situations (first match wins, per phase)

Keys: `p` PRO, `⏎` ENTR, `r` RSET, `v`/`n` VERB/NOUN. A load is written as keyed, for example
`V37E30E`.

| # | Phase | Situation | Hint (kind: text, abridged) |
| --- | --- | --- | --- |
| 1 | all | OPR ERR lit | FIX: "OPR ERR: keys rejected — r (RSET), then key again" |
| 2 | descent | alarm 1201/1202 | FIX: "Alarm 1202: overloaded but flying — 'We're go on that alarm'. V05N09E shows it, r clears PROG" |
| 3 | all | other alarm | FIX: "Program alarm NNNN: V05N09E shows it, r (RSET) clears it" |
| 4 | all | flight over | DONE: "d debrief · Esc mission select" |
| 5 | descent | flashing V99 (Apollo 11/12) | NEXT: "p (PRO) at the flashing V99 — go for powered descent, the engine lights at TIG" |
| 6 | descent | flashing V06N61 | NEXT: "p (PRO) — accept the landing site" |
| 7 | descent | flashing V50N25 00014 | NEXT: "⏎ (ENTR) — no fine alignment needed" |
| 8 | descent | flashing V50N18 | NEXT: "p (PRO) to manoeuvre to the ignition attitude, ⏎ once there" |
| 9 | descent | flashing V06N64 / P64 | NEXT: "p (PRO) — P64: ↑↓←→ move the landing site (LPD)" |
| 10 | descent | P64 steady | NEXT: "↑↓←→ redesignate the site · a (ATT HOLD) then ]/[ for P66" |
| 11 | descent | P66 | NEXT: "]/[ rate of descent ±1 ft/s, arrows tilt — land before the fuel runs out" |
| 12 | descent | landed, at rest | NEXT: "V37E68E — P68 confirms the landing" |
| 13 | descent | P63 steady | WATCH: "P63 braking: watch the tapes and the DSKY, + warps (window focus)" |
| 14 | Apollo 12 | before the uplink | WATCH: "Houston uplinks a 4,200 ft site update after ignition (UPLINK ACTY)" |
| 15 | Apollo 14 | flashing V99 | NEXT: "Let TIG pass, then V21N01E 1011E 107E and p — the ABORT switch is failed" |
| 16 | Apollo 14 | burning, PROG 71 | NEXT: "V25N07E 105E 400E 0E, then V21N01E 1011E 77E — or P70 starts" |
| 17 | ascent | flashing V06N33 | NEXT: "p (PRO) — TIG 124:22:00" |
| 18 | ascent | flashing V06N76 | NEXT: "Load the PAD: V25N76E +55349E +00322E +00017E, then p" |
| 19 | ascent | flashing V99 | NEXT: "S (ABORT STAGE), then p — the ascent engine fires" |
| 20 | ascent | burning | WATCH: "P12 steers to 60,000 ft — no throttle, watch the insertion" |
| 21 | rendezvous | P00/P20, next program due | NEXT: "V37E32E — CSI targeting (due 125:00:00)" |
| 22 | rendezvous | P20/P00, not due | WATCH: "P20 tracks Columbia — next V37E3xE at hh:mm:ss, + warps" |
| 23 | rendezvous | flashing V06Nnn with a PAD load | NEXT: "V25E +00125E +00019E +03470E — the CSI PAD's TIG" |
| 24 | rendezvous | flashing V50N18 | NEXT: "p to turn to the burn attitude, ⏎ once there" |
| 25 | rendezvous | flashing V37 | NEXT: "41E — fly the burn in P41" or "20E — back to tracking" |
| 26 | rendezvous | flashing V16N85 | NEXT: "Null R1 +12.3 with U (THC +X) · all under 0.2 ft/s, then p" |
| 27 | rendezvous | five burns flown | NEXT: "Brake on the radar: I/K along the line of sight, closing speed under the gates" |
| 28 | translunar | TLI not over | WATCH: "Watch the S-IVB's TLI: V16N62E shows it · j jumps to the next event after cutoff" |
| 29 | translunar | no PAD, jump available | WATCH: "j jumps to the next event · + warps" |
| 30 | translunar | PAD in hand, P00 | NEXT: "V37E30E — load CAPCOM's PAD in P30" |
| 31 | translunar | flashing V06N33 | NEXT: "V25E +000hhE +000mmE +0ssccE, then p — the PAD's TIG" |
| 32 | translunar | flashing V06N81 | NEXT: "V25E ±xxxxxE ±yyyyyE ±zzzzzE, then p — the PAD's ΔV" |
| 33 | translunar | flashing V37 after P30 | NEXT: "40E — fly the burn in P40" |
| 34 | translunar | flashing V50N18 / V99N40 / V16N40 / V16N85 / V50N25 | NEXT: PRO (or ENTR at a repeated V50N18), each with its meaning |
| 35 | translunar | P52 due | NEXT: "V37E52E — align the platform on Vega and Nunki" |
| 36 | translunar | P52 displays (N06, N25 codes, N70, V51, N71, N05, N93) | NEXT: per R3 |
| 37 | entry | before separation, jump available | NEXT: "j jumps to 2 min before separation, then V37E61E" |
| 38 | entry | P00 | NEXT: "V37E61E — entry targeting" |
| 39 | entry | flashing V06N61 / N60 / N63 | NEXT: "p — splash target / entry data / range to go" |
| 40 | entry | flashing V50N25 00041 | NEXT: "p (PRO) separates the service module" |
| 41 | entry | separated, before EI | NEXT: "j jumps to 2 min before entry interface · watch V06N64" |
| 42 | entry | P63 | WATCH: "Waiting for 0.05 g — + warps" |
| 43 | entry | P64–P67 | WATCH: "The computer steers the lift — hands off (a ATT HOLD, ←→ roll by hand)" |
| 44 | entry | flashing V16N67 | WATCH: "Guidance done — drogues at 24,000 ft, mains at 11,000 ft" |
| 45 | sandbox | any | NEXT: rotating tip (V16N36E, V35E, V06N43E) |

## Layout

`layout::cockpit(area, next: bool)`:
- `next == false`: the same rects as today.
- `next == true` and `area.height` above the minimum: a 1-row `next` rect directly above the
  footer, taken from the surplus.
- `next == true` at the minimum height: `next` is the left part of the footer row (at most 60%
  of the width), and the footer keeps the rest.
