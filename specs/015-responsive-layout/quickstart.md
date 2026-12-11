# Quickstart: Responsive layout

```sh
cargo build -p apollosim
tmux new -d -s l -x 160 -y 48 target/debug/apollosim   # full cockpit
tmux resize-window -t l -x 120 -y 36                    # compact, window view
tmux send-keys -t l Tab                                 # DSKY view
tmux resize-window -t l -x 100 -y 30                    # too-small screen, 100×30
tmux send-keys -t l q                                   # quits
cargo test -p apollosim-tui layout && cargo test -p apollosim
```

## Results (2026-12-11, Linux, tmux)

| Size / action | Screen |
| --- | --- |
| 160×48 | Full cockpit: header (APOLLOSIM, pre-flight, RUNNING, ×1, Mocha, MET); `◆ CDR window` with the pre-flight information; `● DSKY · LGC`; four instrument panels with "coming with APS-…"; footer keys |
| resize to 120×36 | Compact: header `… › WINDOW`, window over the full width, instruments 9 rows |
| `tab` | Header `… › DSKY`, `◆ DSKY · LGC` over the full width |
| resize to 100×30 | "Terminal too small", 100×30, "needs at least 120×36", "160×48 for the full cockpit", "q to quit" |
| resize to 160×48 | Full cockpit, `◆ DSKY · LGC` (the view chosen is kept), `● CDR window` |
| `q` | Quits |
