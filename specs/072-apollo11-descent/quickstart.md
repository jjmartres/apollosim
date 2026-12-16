# Quickstart: Apollo 11 powered descent scenario

1. `cargo run`, Enter: the cockpit at GET 102:23:05, P63.
2. `+` ×3 (×10), PRO (`p`) at V99: ignition at about 102:33:05; PRO at the flashing V06N64.
3. Touchdown about 102:45 within 1 km of the target; the log shows CAPCOM's calls.
4. `cargo run -- --apollo11-alarms`, Enter, then V16N68 (`v16n68⏎`) in P63: 1202.
5. Gates: fmt, clippy, `CI=true cargo test`, coverage, screenshots unchanged.
