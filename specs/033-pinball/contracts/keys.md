# Contract: keying the simplified computer

The DSKY is driven through the `Agc` trait only (`key`, `step`, `display`).

| Sequence | Result |
| --- | --- |
| `V nn N mm ENTR` | Executes verb nn on noun mm |
| `N mm V nn ENTR` | Same |
| `V nn ENTR` | Verbs without a noun: 32, 33, 34, 35, 36, 37, 57 |
| `ENTR` alone | Re-executes the last pair |
| Load: `± ddddd ENTR` | Decimal value |
| Load: `ddddd ENTR` | Octal value |
| `CLR` | Blanks the register being loaded |
| `RSET` | OPR ERR off |
| `KEY REL` | Releases the DSKY: a waiting program display appears; a crew monitor ends |
| `PRO` | During a load: proceed without data |

Verbs: 01–06, 11–16, 21–25, 32–37, 57. Nouns: 09, 36, 60, 63, 64, 68. Any other verb or noun
lights OPR ERR.
