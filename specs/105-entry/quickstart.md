# Quickstart: Entry and splashdown

1. `cargo test -p apollosim-sim --test entry --release` — both computers: P61–P67 (no P66),
   splashdown within 5 n.mi. of 13.30°N 169.15°W, peak g 5.5–7.5, drogues 195:11:00–195:13:30,
   splashdown 195:16:30–195:20:30.
2. `cargo test -p apollosim-sim atmosphere entry` — atmosphere, aerodynamics, landing system.
3. `cargo test -p apollosim-agc entry` — the simplified guidance phases and the wiring.
4. Manual: `cargo run --release`, phase 09, `V37E61E`, PRO ×3, PRO at V50N25 00041, watch the
   entry panel to splashdown; `a` and the RHC roll keys to fly by hand.
