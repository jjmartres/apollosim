# Data Model: Application loop

## SimClock (`apollosim-sim`)

| Field | Type | Rule |
| --- | --- | --- |
| `steps` | `u64` | Steps since mission start; only ever increases by 1 per `step()` |

- Derived: elapsed simulated time = `steps × STEP`; display as `hhh:mm:ss`.
- `STEP` = 20 ms (constant).

## Warp (`apollosim-sim`)

Enum `X1 | X2 | X5 | X10`, with `factor()` returning 1, 2, 5 or 10.

- `faster()` saturates at `X10`; `slower()` saturates at `X1`.
- Default is `X1`.

## TimeControl (`apollosim-sim`)

| Field | Type | Rule |
| --- | --- | --- |
| `paused` | `bool` | Starts `false`; `toggle_pause()` flips it |
| `warp` | `Warp` | Starts `X1` |
| `backlog_us` | `u64` | Simulated µs not yet stepped; always `< STEP` after `advance` |

`advance(real: Duration) -> u64`:
- If paused, return 0 and keep the backlog.
- Otherwise:
  - `real_us = min(real, MAX_CATCH_UP)` in µs, with `MAX_CATCH_UP` = 250 ms;
  - `backlog_us += real_us × factor`;
  - `n = backlog_us / STEP_us`; `backlog_us %= STEP_us`;
  - return `n`.

State transitions: Running ⇄ Paused (space). The warp is independent of the run state.

## App state (`apollosim` binary)

`clock: SimClock`, `time: TimeControl`, and `frames: u64` (drawn frames, reported for tests).
