# Quickstart: Help overlay

```sh
cargo build -p apollosim
tmux new -d -s h -x 160 -y 48 target/debug/apollosim
tmux send-keys -t h '?'      # overlay: Mission, View, General; footer "?/esc close  q quit"
tmux send-keys -t h Space    # pauses underneath, overlay stays
tmux send-keys -t h Escape   # closes the overlay, does not quit
tmux resize-window -t h -x 120 -y 36; tmux send-keys -t h '?'   # fits
tmux send-keys -t h q        # quits
target/debug/apollosim --help   # Keys section grouped by context
```

## Results (2026-12-11, Linux, tmux)

| Step | Screen |
| --- | --- |
| `?` at 160×48 | "◆ Help" centred over the cockpit: Mission, View, General headings; footer `?/esc close   q quit` |
| `space` | PAUSED shown underneath; the overlay stays open |
| `Esc` | Overlay closed, simulator still running; footer `space pause   +/- warp   tab view   t theme   ? help   q quit` |
| `?` at 120×36 | The whole overlay is visible |
| resize to 60×36 | The overlay is clipped to the screen; no error |
| `q` | Quits |
| `--help` | Keys section grouped by Mission, View and General, generated from the binding table |
