# Research: verb/noun reference

## R1 · Single source of truth

- **Decision**: PINBALL looks a verb up in `VERBS`, a noun in `NOUNS` and a program in `PROGRAMS`,
  and lights OPR ERR when the lookup fails. `Lgc::reference()` returns the same slices.
- **Rationale**: removing an entry removes both the behaviour and the listing. A test sweeps every
  number from 0 to 99 to check that a verb is accepted exactly when it is listed.
- **Alternatives considered**: a separate documentation table checked against the behaviour by
  tests. Rejected: it is two sources.

## R2 · Names (Luminary099)

| Kind | Source |
| --- | --- |
| Verbs | VERBTAB comments: "VB01 DISPLAY OCT COMP 1 (R1)" … "VB37 CHANGE MAJOR MODE" |
| Nouns | NNADTAB comments, one per component: "60 HORIZONTAL VELOCITY / ALTITUDE RATE / COMPUTED ALTITUDE" |
| V57 | PERMIT LANDING RADAR UPDATES (LRON, extended verbs) |
| P00 | LGC IDLING |

## R3 · Key

- **Decision**: `/`, the usual search key.
- **Rationale**: free in both focuses, and not a DSKY key.

## R4 · Panel placement

- **Size**: 50 columns wide (less if the terminal is narrower), from row 1 to the row above the
  footer.
- **Rationale**: in the full cockpit it covers the instruments and keeps the DSKY visible.
