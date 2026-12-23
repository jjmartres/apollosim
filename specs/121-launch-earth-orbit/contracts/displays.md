# Contract: displays, keys and save word (phase 01)

## Computer displays (both computers)

| When | Display | Registers |
| --- | --- | --- |
| Before lift-off | P02 (program lights 02) | as Comanche shows gyrocompassing |
| From lift-off, P11 | V06N62, every 2 s | R1 inertial velocity, ft/s; R2 altitude rate, ft/s; R3 altitude above the pad radius, n.mi. (xxxx.x) |
| V82 ENTR | V16N44 (flashing; recomputed every 2 s in P11) | R1 apogee, R2 perigee, n.mi. (xxxx.x, above the pad radius); R3 time of free fall to 300,000 ft, mm:ss (−59:59 when none) |
| V75 ENTR before P11 | P11 starts | — |
| V37E00E | P00 | — |
| P52 | as APS-112 (option 3, REFSMMAT) | N71, N05, N93 |

## Keys (no new binding)

- DSKY keys as in every phase; `j` jumps to the next event (not during the boost or a P52);
  `e`, `y`, `B` `N` `G` `T` `F`, `M`, `R`: the optics, as in the cruise.

## Cockpit

- During the boost the window shows the boost panel: stage and engines, altitude, velocity,
  altitude rate, acceleration in g, the abort mode, the next event; after insertion the trajectory
  map, telescope or sextant (`e`) as in the cruise.

## Save word

- `phase launch` in the recording; acts as in the cruise.
