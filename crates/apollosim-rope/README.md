# apollosim-rope

The **core rope**: the AGC fixed memory used by the emulator, 36 banks of 1,024 15-bit words.
`Rope::luminary099()` reads the proofed octal listing of the rope flown on Apollo 11
(`data/Luminary099.binsource`, public domain) and checks every bank's sum
([ADR 0002](../../docs/adr/0002-rope-from-octal-listing.md)).

`SourceMap::luminary099()` gives the listing line behind each word (`data/Luminary099.map`, made
from the Virtual AGC assembly listing, its words checked against the rope): file, line, label and
source text, for the emulator's debugger (APS-88).

`Rope::comanche055()` and `SourceMap::comanche055()` do the same for Colossus 2A (Comanche 055),
the command module's program on Apollo 11 (`data/Comanche055.binsource`, public domain, and
`data/Comanche055.map`; APS-114, [ADR 0003](../../docs/adr/0003-command-module.md)).

| | |
| --- | --- |
| Layer | bottom |
| May depend on | no other apollosim crate |
| Must never depend on | any other apollosim crate, `ratatui`, `ratatui-*`, `crossterm` |

The rule is enforced in CI by `scripts/check-layering.sh`.
