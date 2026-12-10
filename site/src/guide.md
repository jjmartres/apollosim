# User guide

This guide describes **what works in the current release** and marks the rest
<span class="coming">coming</span> with the roadmap epic that brings it. It grows with every epic.

## Start and quit

```sh
apollosim             # open the simulator
apollosim --version   # print the version (also -V)
apollosim --help      # print usage (also -h)
```

Any other argument is rejected with a usage message (exit status 2).

| Key | Action |
| --- | --- |
| `q` or `Esc` | Quit |

The current release opens a splash screen; the screens shown on the [home page](index.md) are
mock-ups of what comes next.

## Coming next

| Feature | Status | Epic |
| --- | --- | --- |
| Theme switching with `t`, help overlay, settings | <span class="coming">coming</span> | [APS-10 TUI shell & design system](roadmap.md#aps-10--epic-tui-shell--design-system) |
| DSKY keyboard and display | <span class="coming">coming</span> | [APS-20 DSKY](roadmap.md#aps-20--epic-dsky) |
| Guidance computer programs (P63, P64, P66) | <span class="coming">coming</span> | [APS-30 Simplified Lunar Guidance Computer](roadmap.md#aps-30--epic-simplified-lunar-guidance-computer) |
| Lunar Module flight dynamics | <span class="coming">coming</span> | [APS-40 LM flight dynamics](roadmap.md#aps-40--epic-lm-flight-dynamics) |
| Out-the-window view and landing point designator | <span class="coming">coming</span> | [APS-50 Out-the-window view](roadmap.md#aps-50--epic-out-the-window-view) |
| Flight instruments | <span class="coming">coming</span> | [APS-60 Flight instruments](roadmap.md#aps-60--epic-flight-instruments) |
| Apollo 11 powered descent | <span class="coming">coming</span> | [APS-70 Powered descent scenario](roadmap.md#aps-70--epic-powered-descent-scenario) |
| Real flight software (Luminary099) | <span class="coming">coming</span> | [APS-80 AGC emulation](roadmap.md#aps-80--epic-agc-emulation-luminary099) |

## DSKY basics

The crew talked to the Apollo Guidance Computer through the **DSKY** (display and keyboard).
Every command is a **verb** (what to do) applied to a **noun** (what data), each a two-digit
number, keyed as `VERB nn NOUN nn ENTER`. The meanings below come from the flight program itself
[SRC-05 ASSEMBLY_AND_OPERATION_INFORMATION.agc].

| Keys | Meaning in Luminary099 |
| --- | --- |
| `V06` | Display decimal in R1, R1–R2 or R1–R3 |
| `V16` | Monitor decimal (display, refreshed every second) |
| `V35` | Test lights |
| `V37` | Change program (major mode), e.g. `V37 E 63 E` selects P63, the braking phase |
| `N36` | Time of AGC clock |
| `N68` | Slant range to landing site, time to go in braking phase, landing radar altitude difference |

So `V16 N68 ENTER` keeps the descent range, time to go and radar check on the display — the
crew's main monitor during the Apollo 11 braking phase. The DSKY itself is
<span class="coming">coming</span> in [APS-20](roadmap.md#aps-20--epic-dsky); sources are listed
on the [Historical sources](sources.md) page.
