# Data model: DSKY display model

| Entity | Fields | Rules |
| --- | --- | --- |
| `Digit` | `Option<u8>` | 0–9 or blank; `Digit::new(n)` refuses n > 9 |
| `Pair` | `[Digit; 2]` | `Pair::number(n)` for n ≤ 99 |
| `Sign` | `Blank`, `Plus`, `Minus` | |
| `Register` | `sign`, `digits: [Digit; 5]` | `from_value(v)` for −99999 ≤ v ≤ 99999 |
| `Light` | 14 variants | `label()`, `is_warning()`, `ALL` in panel order (left column top-down, then right column) |
| `Display` | `prog`, `verb`, `noun: Pair`; `r: [Register; 3]`; lights; `comp_acty`; `flashing` | `Default` is all blank and dark |
