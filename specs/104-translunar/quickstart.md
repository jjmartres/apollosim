# Quickstart: Translunar injection

1. `cargo test -p apollosim-sim --test translunar`: both computers fly TLI, the evasive burn and
   MCC-2, and reach the Moon on course (50–75 n.mi.).
2. `cargo test -p apollosim-sim ephemeris earth csm cruise`: the unit checks pass.
3. `cargo run --release`, then the mission select → Apollo 11 → 02 Translunar injection.
4. Wait for the S-IVB's ignition at 2:44:16 and watch V16N62 and the EMS counter.
5. After cutoff, press `j` to jump to the evasive burn. Then:
   - key V37E30E and PRO through the PAD values;
   - key V37E40E, PRO at V50N18, and PRO at V99.
6. Press `j` to jump to MCC-2 and fly it the same way, then `j` to the end. The debrief should
   show "On course" with a pericynthion near 61.5 n.mi.
