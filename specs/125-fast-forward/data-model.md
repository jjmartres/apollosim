# Data Model: Fast-forward to the next step

## Step

- `at`: ground elapsed time of the step.
- `name`: short label for the header (e.g. "TIG MCC-2", "PDI", "Entry interface").
- Rule: the step chosen is the first with `at > now + 2:00`.

## Refusal

- One of: `Burning`, `Boost`, `Alignment` (P52/P57), `Over`, `NoStep`, plus a text for the notice.

## Attention

- `flashing: bool`, `prog: bool`, `alarms: usize`, `engine: bool`, `pads: usize`,
  `over: bool`.
- `needs_player(start, now)`: a rising edge on `flashing`, `prog`, `engine`, `over`, or a growth
  of `alarms` or `pads`; returns the reason.

## FastForward (app state)

- `step: Step`, `stop: Duration` (= `step.at − 2:00`), `start: Attention`.
- Transitions: `Idle → Running` on `>` when `next_step()` is `Ok`; `Running → Idle` when the clock
  reaches `stop` (rate ×1, notice "arrived"), on `needs_player` (×1, notice with the reason), on
  Space, `+`, `-`, `>`, `j`, Esc, the debrief or the end of the flight.
