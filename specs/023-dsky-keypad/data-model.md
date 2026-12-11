# Data model: DSKY keypad input

| Entity | Fields / values | Rules |
| --- | --- | --- |
| `Key` (agc) | `Verb`, `Noun`, `Plus`, `Minus`, `Digit(u8)`, `Clr`, `Pro`, `KeyRel`, `Entr`, `Rset` | `Digit` is 0–9; `ALL` holds 19 keys |
| `Input` (agc) | `Keycode(u8)` (5 bits), `Pro` | `Key::input()` |
| `Focus` (binary) | `Any`, `Window`, `Dsky` | A binding applies when its focus is `Any` or equals the current view |
| `App.pressed` | `Option<(Key, Duration)>` | Shown while `elapsed − t < 150 ms` |
| `App.area` | `Rect` | The last frame's area, for hit tests |
