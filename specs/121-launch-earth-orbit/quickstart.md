# Quickstart: Launch and Earth orbit

## Automated

```sh
cargo test --release -p apollosim-sim --test launch   # full flight on each computer
cargo test --workspace
```

Expected: on each computer the events within 2 s of FER table 2-2, insertion within 1 n.mi.,
15 ft/s and 0.1°, the P52 with N05 under 0.05° and N93 within 0.05° of Apollo 11's, the end within
5 km and 5 m/s of phase 02's start, score at least 90.

## Manual (tmux, 160×48)

1. `apollosim`, choose `01 Launch & Earth orbit`, Enter.
2. Watch lift-off: the program becomes 11 and V06N62 counts up; the boost panel shows the stages
   and abort modes; the log carries McCandless's calls.
3. After insertion key `V82E`: V16N44 shows about 103 by 101 n.mi.; PRO.
4. `j` to the ΔAZ call, `j` to the night pass; fly P52 option 3 on 30 and 37 (`V37E52E`), torque.
5. `j` to the uplink, to Go for TLI, to the end; `d` opens the debrief.
6. Repeat with `c` (Comanche055) on the mission select screen.
