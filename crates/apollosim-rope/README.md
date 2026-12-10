# apollosim-rope

The **core rope**: assembly or loading of the AGC fixed memory (Luminary099 for the LM,
Comanche055 for the CM) used by the emulator, from the original source code.

| | |
| --- | --- |
| Layer | bottom |
| May depend on | no other apollosim crate |
| Must never depend on | any other apollosim crate, `ratatui`, `ratatui-*`, `crossterm` |

The rule is enforced in CI by `scripts/check-layering.sh`. Placeholder until APS-81.
