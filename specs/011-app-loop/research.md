# Research: Application loop with fixed-rate simulation and rendering

## R1 — Fixed step with accumulator ("Fix your timestep")

**Decision**: each frame adds the real time elapsed since the previous frame to an accumulator,
after two adjustments: the elapsed time is clamped to 250 ms, then multiplied by the warp factor.
The loop takes `accumulator / STEP` steps and keeps the remainder. Everything is integer
microseconds.

**Rationale**:
- Integer arithmetic gives the same step count on every platform. Floats would make the result
  depend on how time was split into frames (constitution III).
- The clamp avoids the "spiral of death" after a stall: the simulation would otherwise try to
  replay minutes of steps.

**Alternatives**:
- Variable step (`dt` = frame time): breaks determinism.
- Floating-point accumulator: rounding depends on the split.
- Fixed sleeps without accumulator: drifts with frame cost.

## R2 — Step length 20 ms

**Decision**: 50 Hz, `STEP = 20 ms`.

**Rationale**:
- It divides 1 s exactly, so the clock shows exact seconds.
- It is fine enough for the LM dynamics to come. Real descent guidance ran every 2 s; the DSKY
  updated about once per second.
- At ×10 it means 500 steps per real second, cheap.

**Alternatives**: 10 ms (100 Hz) is possible later. The constant is one place to change, and tests
are written in steps and multiples of `STEP`.

## R3 — Frame pacing and non-blocking input

**Decision**:
- Target 60 FPS (`FRAME = 1/60 s ≈ 16.667 ms`; the deadline is kept in µs).
- After drawing, wait for input at most until the next frame deadline (`event::poll(timeout)`).
- After an event, drain the pending events with a zero timeout, then redraw immediately, so a key
  shows within one frame.
- If the loop falls behind, the deadline resets to `now + FRAME` instead of bursting frames.

**Rationale**: `poll` with a timeout is crossterm's non-blocking primitive and needs no thread. The
splash costs microseconds to draw.

**Alternatives**: an input thread with a channel adds synchronisation and is harder to test
deterministically; not needed yet.

## R4 — Injected clock and event source

**Decision**: `run(terminal, clock, events)` with:
- `clock: FnMut() -> Duration`, monotonic since start (in `main`, `Instant::elapsed`);
- `events: FnMut(Duration) -> io::Result<Option<Event>>` ("wait at most this long").

In `main`, the event source is `event::poll(t).and_then(|ready| ready.then(event::read).transpose())`,
which contains no branch. Tests share a `Cell<Duration>` between a fake clock and a fake event
source. When asked to wait `t`, the fake source jumps to the next scripted event if it falls within
`t`; otherwise it advances the time by `t` and returns `None`.

**Rationale**: no sleeping or real terminal in tests (FR-011); `main.rs` stays a branch-free wiring
file.

## R5 — Terminal restoration on panic

**Decision**: keep `color_eyre::install()` first, then `ratatui::init()`. As documented in ratatui
0.30 (`init.rs`), `init` installs a panic hook that restores the terminal and then calls the
previous hook (color-eyre's report). On error return, `main` calls `ratatui::restore()` as today.

**Rationale**: no new code is needed. The order matters and is documented with a comment in
`main.rs`.

**Verification**: manual, in quickstart. It uses a temporary local `panic!` in the loop, which is
never committed: a real terminal cannot be asserted in unit tests.

## R6 — Keys

**Decision**:
- `space`: pause/resume.
- `+` or `=`: warp up; `-`: warp down. The warp saturates at ×1 and ×10.
- `q`/`Esc`: quit.
- Releases are ignored; repeats count as presses.

**Rationale**: digits are reserved for the DSKY keyboard (APS-2x). `=` is the unshifted `+` key on
US layouts.

**Alternatives**: `[`/`]` are less discoverable; `PageUp`/`PageDown` are missing on many laptop
keyboards.

## Validation (T011, 2026-12-11)

All checks ran on Linux with the release binary in a real pseudo-terminal (tmux, `script`).

- **Clock**: after 5 s, `000:00:05 RUNNING ×1`.
- **Pause**: 3 s in pause, the clock still reads `000:00:05` and `PAUSED` is shown.
- **Warp**: after resuming with `+ + +`, 2 s at ×10 bring the clock to `000:00:25`.
- **Quit**: `q` gives exit 0, with `echo` and `icanon` restored.
- **Stall**: the process was stopped for 5 s with `SIGSTOP`/`SIGCONT`. About 1.6 s after
  resuming, the clock read `000:00:04` (from `000:00:02`), with no 5 s jump.
  - tmux sends `SIGCONT` to stopped pane processes, and `script` stops itself with its child, so
    the wrapper must be resumed as well.
  - Ctrl+Z cannot be used: in raw mode it reaches the program as a key.
- **Panic**: a temporary `assert!` in the loop (debug build, reverted) produced exit 101. The
  terminal was restored (`echo`, `icanon`) and the color-eyre report was readable (R5 confirmed).
