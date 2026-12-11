# Contract: DSKY keypad input

| Key | DSKY | Input |
| --- | --- | --- |
| `v` | VERB | 21 |
| `n` | NOUN | 37 |
| `0`–`9` | 0–9 | 20, 01–11 |
| `+` / `=` (DSKY focus) | + | 32 |
| `-` (DSKY focus) | − | 33 |
| `Enter` | ENTR | 34 |
| `c` | CLR | 36 |
| `p` | PRO | `Pro` |
| `k` | KEY REL | 31 |
| `r` | RSET | 22 |

```rust
// apollosim-agc
pub enum Key { .. }  // ALL, label(), input()
pub enum Input { Keycode(u8), Pro }
// apollosim-tui
impl Dsky { pub fn pressed(self, Option<Key>) -> Self }
pub fn key_at(area: Rect, column: u16, row: u16) -> Option<Key>;
// binary
pub fn run(terminal, look, save, keypad: impl FnMut(Input), now, next_event)
```
