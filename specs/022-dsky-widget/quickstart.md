# Quickstart: DSKY widget

```sh
cargo run -p apollosim-tui --example mockup           # the DSKY of the P64 and 1202 scenes
cargo run -p apollosim-tui --example mockup -- --html /tmp/after   # diff against main's export
cargo run -p apollosim                                 # 160×48: DSKY with PROG 00 and keypad
# 120×36, tab: the compact DSKY view
scripts/screenshots.sh                                 # regenerate the README screenshots
```

## Results (2026-12-11, Linux, tmux)

| Check | Result |
| --- | --- |
| Mock-up HTML export vs main | Only the 14 lamps differ (real labels, 2 cells wider); the mission-select scene is identical |
| Screenshots | Cockpit scenes: about 600 pixels changed each (the lamps); mission select unchanged |
| 160×48 | DSKY panel with lamps, display (PROG 00) and keypad, as in the mock-up |
| 120×36, `tab` | Compact DSKY: lamps, display with PROG/VERB/NOUN in one row, keypad side by side |
| Draw time (release) | 442 µs per draw of the full arrangement |
