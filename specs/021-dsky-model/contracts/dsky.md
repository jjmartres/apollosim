# Contract: `apollosim_agc::dsky`

```rust
pub struct Digit;                  // new(u8) -> Option<Self>, BLANK, value() -> Option<u8>, char()
pub struct Pair(pub [Digit; 2]);   // number(u8) -> Option<Self>, BLANK, text() -> String
pub enum Sign { Blank, Plus, Minus }
pub struct Register { pub sign: Sign, pub digits: [Digit; 5] }
                                   // from_value(i32) -> Option<Self>, BLANK, text() -> String
pub enum Light { UplinkActy, NoAtt, Stby, KeyRel, OprErr, Spare1, Spare2,
                 Temp, GimbalLock, Prog, Restart, Tracker, Alt, Vel }
                                   // ALL, label(), is_warning()
pub struct Display { pub prog: Pair, pub verb: Pair, pub noun: Pair, pub r: [Register; 3],
                     pub comp_acty: bool, pub flashing: bool, /* lights */ }
                                   // light(Light) -> bool, set_light(Light, bool), lit() iterator
```
