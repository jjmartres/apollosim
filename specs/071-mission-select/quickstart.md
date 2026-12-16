# Quickstart: Mission select screen

1. `cargo run` — the mission select opens with 05 Powered descent chosen and its briefing
   (difficulty ●●●○○, 12 min, alarms 1201 · 1202).
2. Press ↓ — 06 Lunar surface, "coming soon", briefing without pills; Enter does nothing.
3. Press ↑ then Enter — the pre-flight cockpit opens, MET 000:00:00 then running.
4. Resize below 160 columns — the art goes; below 120×36 — "Terminal too small".
5. `cargo run -- dsky` — the DSKY sandbox, directly.
6. Gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `CI=true cargo test`,
   `scripts/coverage.sh`, `scripts/screenshots.sh` (mock-up screenshots unchanged).
