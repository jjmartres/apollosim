# Contract: `apollosim_agc::Agc`

```text
trait Agc {
    fn key(&mut self, input: dsky::Input);
    fn display(&self) -> &dsky::Display;
    fn step(&mut self, dt: Duration, sensors: &io::Sensors) -> io::Commands;
}
```

- **Object safety**: `Box<dyn Agc>` and `&mut dyn Agc` compile.
- **`key`**: called once per press, in press order, at any time, including while paused. The
  computer reacts as to KEYRUPT1 (keycode) or to channel 32 bit 14 (PRO).
- **`display`**: the current display. It can be read at any time and is never stale by more than
  one call.
- **`step`**:
  - `dt` is the simulation step (20 ms in the application).
  - The sensors are those valid over the step. PIPA counts and clicks are accumulated over that
    step only.
  - Returns the commands to apply for the next step.
  - The caller never merges steps: a stall is caught up with several calls.
- **Units and logic**: see [data-model.md](../data-model.md). Signals use positive logic.

## `MockAgc`

- `key` appends the input to `keys` when `log` is set.
- `step` appends `Step { dt, sensors }` when `log` is set, and returns `commands`.
- `display` returns `&display`.
