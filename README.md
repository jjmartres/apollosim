# apollosim

[![CI](https://github.com/jjmartres/apollosim/actions/workflows/ci.yml/badge.svg)](https://github.com/jjmartres/apollosim/actions/workflows/ci.yml)
[![Supply chain](https://github.com/jjmartres/apollosim/actions/workflows/supply-chain.yml/badge.svg)](https://github.com/jjmartres/apollosim/actions/workflows/supply-chain.yml)
[![Coverage](https://raw.githubusercontent.com/jjmartres/apollosim/badges/coverage.svg)](https://github.com/jjmartres/apollosim/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/jjmartres/apollosim?include_prereleases)](https://github.com/jjmartres/apollosim/releases)
[![Website](https://img.shields.io/badge/website-apollosim-cba6f7)](https://jjmartres.github.io/apollosim/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

A graphical **terminal** simulator of the Apollo missions, written in Rust, built
around the **Apollo Guidance Computer (AGC)**.

## Preview

![A saved flight resumed in P64, landed by the computer at ten times real time, then the debrief against Apollo 11](assets/demo.gif)

![Powered descent, P64 approach with the Landing Point Designator](assets/screenshots/descent-p64-mocha.png)

| Mission select | 1202 program alarm during P63 |
| --- | --- |
| ![Mission select](assets/screenshots/mission-select-mocha.png) | ![1202 alarm](assets/screenshots/alarm-1202-mocha.png) |

![Debrief: the flight against Apollo 11's altitude, altitude rate and propellant](assets/screenshots/debrief-mocha.png)

### Themes

The UI ships with the four [Catppuccin](https://catppuccin.com) flavors — press `t` to switch.

| Latte | Frappé |
| --- | --- |
| ![Latte](assets/screenshots/descent-p64-latte.png) | ![Frappé](assets/screenshots/descent-p64-frappe.png) |
| **Macchiato** | **Mocha** |
| ![Macchiato](assets/screenshots/descent-p64-macchiato.png) | ![Mocha](assets/screenshots/descent-p64-mocha.png) |

## Vision

- **DSKY** — a fully interactive Display & Keyboard: seven-segment registers,
  status lights, VERB/NOUN entry from your keyboard.
- **LM window** — the commander's window with the **Landing Point Designator (LPD)**
  reticle and its degree graduations, the lunar surface rendered in Unicode braille.
- **Flight instruments** — FDAI attitude ball, altitude / altitude-rate tapes,
  fuel, thrust, mission event timer.
- **Real flight software** — the LM can be flown with the original *Luminary099* and the CM with
  *Comanche055*, both running on an AGC emulator, built from the source published in
  [jjmartres/Apollo-11](https://github.com/jjmartres/Apollo-11).
- **Traceable to the record** — values, procedures and alarms come from primary sources (flight
  software, mission report, LM handbooks, Lunar Surface Journal), listed in
  [`docs/sources.md`](docs/sources.md).

## Install

Pre-built binaries for Linux (x86_64, ARM64), macOS (Intel, Apple Silicon) and Windows (x86_64)
are attached to each [GitHub release](https://github.com/jjmartres/apollosim/releases), with
SHA-256 checksums. Extract the archive and run `apollosim` in a terminal: it opens the mission select
screen (`apollosim dsky` for the DSKY sandbox, `apollosim --help` for options, `apollosim --version` for the version).

Linux packages are attached too: `.deb` (Debian, Ubuntu) and `.rpm` (Fedora, openSUSE) for
x86_64 and ARM64, for example `sudo apt install ./apollosim_<version>-1_amd64.deb`.

With Homebrew (macOS, Linux), from the first stable release published to the tap:

```sh
brew install jjmartres/tap/apollosim
```

With Cargo, from the first release published on crates.io:

```sh
cargo binstall apollosim   # the release's pre-built binary (cargo-binstall)
cargo install apollosim    # built from source
```

From the repository:

```sh
cargo install --git https://github.com/jjmartres/apollosim
```

A true-color terminal and a [Nerd Font](https://www.nerdfonts.com) are recommended
(e.g. kitty, WezTerm, Alacritty, Ghostty, Windows Terminal). Without them, the simulator stays
readable:

- **No Nerd Font**: `apollosim --no-nerd-font`, or `nerd_font = false` in the
  [settings file](#settings), draws labels with plain half-block ends instead of the rounded Nerd
  Font glyphs.
- **256 colours**: the colour depth is detected from the environment. 24-bit colour is used when:
  - `COLORTERM` is `truecolor` or `24bit`;
  - you are in Windows Terminal;
  - or the terminal is iTerm2, WezTerm, VS Code, Ghostty, kitty, Alacritty or foot.

  Otherwise every colour is mapped to the nearest entry of the 256-colour palette. Force a mode
  with `--colors truecolor`, `--colors 256` or `colors = "256"` in the settings file.

No state is shown by colour alone:
- lit DSKY lights are bold, unlit ones dim;
- the focused panel's title starts with `◆`;
- the clock state is written (RUNNING, PAUSED).

## Controls

The simulator starts on the mission select screen: `↑`/`↓` (or `k`/`j`) choose a phase of
Apollo 11 and `Enter` launches it; every phase of Apollo 11 can be flown (Apollo 12 and 14 fly
their descents, their other phases are marked "coming soon"). Before launching it, `a` turns the Apollo 11 program alarms on or off,
`b` the boulder fields around the site, `f` cycles the fuel margin (Apollo 11's load, 300 lb
or 600 lb less), and `c` chooses the computer: the simplified one, or *Luminary099*, the Apollo 11
flight software itself, on the AGC emulator.

`m` chooses the mission: Apollo 11, or Apollo 12 and its pinpoint landing by Surveyor III in the
Ocean of Storms. Apollo 12's descent starts at GET 110:10:38, ten minutes before PDI, from the
Apollo 12 mission report's PDI state and LM-6's masses. The computer's navigation is 4,200 ft off
downrange, as it was on the day; at 110:22:27 Houston uplinks the landing site update that
corrects it, and the LM lands by the Surveyor (Intrepid landed 163 m from it). `u` turns the
update off, to see the landing fall about 1.3 km short. Apollo 12 flew Luminary116, whose crew
keyed the update as Noun 69; Luminary099 has no Noun 69, so here the ground uplinks it to either
computer. The debrief charts the flight against Apollo 12's and gives the distance to
Surveyor III.

`m` again chooses Apollo 14 and its descent to Fra Mauro, from GET 107:52:26 with the Apollo 14
mission report's PDI state and LM-8's masses. Antares' ABORT switch is failed: it sends its
discrete to the computer by itself. If nothing is done, the computer starts P70 at ignition and
the descent ends as an abort. The crew keyed a workaround on the DSKY; here it is adapted to
Luminary099 and works with either computer:

1. At the flashing V99, let TIG pass without PRO, key `V21N01E 1011E 107E` (the mode register
   says P71, so the abort check lets the discrete pass), then PRO: ignition comes a few seconds
   late, the throttle-up still at TIG + 26 s.
2. After ignition, `V25N07E 105E 400E 0E` (LETABORT reset: no aborts from the switch).
3. Then `V21N01E 1011E 77E` (P63 back in the mode register).

`V25N07E 105E 400E 1E` asks for aborts again, and with the switch still failed the computer
starts P70. Apollo 14 flew Luminary178, where Mitchell keyed MODREG at 1010 before ignition,
pushed the throttle up by hand and set ZOOMFLAG; Luminary099 has neither ZOOMFLAG nor the same
addresses, and it schedules the throttle-up and the guidance at TIG only if the program is still
63, so the first entry waits for TIG. CAPCOM reads the keys up, and Houston uplinks the
+2,800 ft landing site update at 108:04:49.8 (`u` turns it off). The debrief charts the flight
against Apollo 14's.

Phase 07 of Apollo 11, the ascent to orbit, starts at Tranquility Base at GET 124:18:00, four
minutes before the time of ignition, the LM at rest with the ascent stage's masses and the
computer in P12. PRO the flashing V06N33 (TIG 124:22:00); at the flashing V06N76 load the PAD's
insertion targets, `V25N76E +55349E +00322E +00017E` (5,534.9 ft/s, 32.2 ft/s up, 1.7 n.mi.
crossrange), and PRO; the DSKY blanks 35 s before TIG and shows the countdown on V06N74; at the
flashing V99 press ABORT STAGE (`S`) and PRO, as Aldrin did. Staging leaves the descent stage on
the surface and arms the ascent engine, which has no throttle. P12 rises vertically to 40 ft/s,
pitches over and steers to 60,000 ft; at insertion the engine cuts off and the debrief gives the
insertion and the orbit against Apollo 11's (60,300 ft, 32 ft/s, 5,537 ft/s; 47.3 by 9.5 n.mi.).
Without ABORT STAGE the ascent engine stays disarmed and the LM stays on the surface.

Phase 01 of Apollo 11, the launch and the Earth orbit, starts at GET 000:00:00 on pad 39A with
the CMC in P02 (Comanche055 runs its own prelaunch programs, P01 then P02). The Saturn V flies
itself: at lift-off, 0.6 s, the computer starts P11 and shows V06N62 (speed, altitude rate,
altitude) every 2 s; the window shows the boost (the stage, the acceleration, the abort mode, the
next event) as the S-IC, the S-II and the S-IVB burn at the flight evaluation report's times to
the insertion at 11:49, 103.2 n.mi. and 25,568 ft/s. CAPCOM's and the crew's calls follow the
Flight Journal ("Tower's gone", Go for staging, Mode IV, "SECO. We are showing…"). In orbit
`V82E` shows V16N44, the apogee, the perigee and the time of free fall; `j` jumps to the ΔAZ call
at 0:18:30 and to the night pass at 0:45:00, where the spacecraft is turned for the P52: realign
the platform, which kept the gyrocompassing's error (about 0.16°), on Menkent (30) and Nunki
(37) as Apollo 11 did, then `j` jumps to the state vector uplink, Go for TLI and phase 02's start
at 2:34:00, where the debrief compares the insertion and the P52 with Apollo 11's.

Phase 02 of Apollo 11, translunar injection, starts at GET 2:34:00 in the parking orbit, Columbia
and Eagle on the S-IVB. Key V16N62 to watch the TLI: the S-IVB lights at 2:44:16 and burns six
minutes to 35,570 ft/s. Then the stack is Columbia docked to Eagle, coasting; `j` jumps to the
next event (the ground uplinks the state vector). CAPCOM reads up each burn's PAD (the evasive
burn at 4:40:01, MCC-2 at 26:44:58): key P30 (`V37E30E`), load the TIG on V06N33 and the ΔV on
V06N81 (`V25E` and three registers, local vertical, ft/s in tenths), PRO through N42; then P40
(`V37E40E`): PRO at V50N18 to turn to the burn attitude, PRO the flashing V99N40 at TIG − 5 s, and
the SPS burns until the computer cuts it off; PRO V16N40 and V16N85. The phase ends at the time
of lunar orbit insertion: on course when the pericynthion is between 50 and 75 n.mi., as Apollo
11's 61.5. The cockpit draws the trajectory between the Earth and the Moon. With Comanche055
(`c` on the mission select screen) the DSKY asks what the real one asked: also PRO V16N45 in
P30; at V50N18 PRO, then ENTR once turned, PRO V50N25 (the gimbal test option).

The platform drifts on the way, half a degree by 24:16 as Apollo 11's did; at 24:02:00 (a `j`
target) Houston stops the passive thermal control roll and the spacecraft is placed for P52, the
alignment from two stars. `e` turns the window to the telescope, then the sextant: the stars are
labelled with their DSKY codes (octal: Vega is 36, Nunki 37). Key P52 (`V37E52E`); at V04N06 load
option 3 if R2 does not show it (`V22E3E`) and PRO; at V50N25 00015 ENTR (your own stars); at
V01N70 load the star code (`V21E36E`) and PRO. With the optics switch at CMC (`y`) the computer
drives the sextant to the star (V06N92); switch to MANUAL, centre the star in the reticle with
`B`/`N` (shaft) and `G`/`T` (trunnion), `F` for the fast rate, and MARK (`M`; `R` rejects); PRO
V50N25 00016 and V01N71. After the second star PRO the star angle difference (V06N05) and the
torquing angles (V06N93): the gyros turn the platform back, and ENTR at V50N25 00014 ends P52.
Comanche055 asks for a program afterwards (flashing V37). MCC-2 flown on a platform left
unaligned misses its attitude by half a degree.

Phase 03 of Apollo 11, lunar orbit insertion, starts at GET 75:35:00 as Columbia and Eagle,
docked, swing around the Moon; CAPCOM has read up the LOI-1 PAD. Load it in P30 and fly it in P40
as in phase 02: the SPS lights at 75:49:50 behind the Moon, out of radio contact (the log says
when the signal is lost and acquired), and burns about six minutes to an orbit of about
169.7 × 60.0 n.mi. There is no jump before LOI-1. Then `j` jumps to the LOI-2 PAD, read up at
78:58:58 with a fresh state vector, and to 15 minutes before its TIG at 80:11:36; the 17-second
burn brings the orbit to about 66.1 × 54.5 n.mi., and `j` jumps to the next acquisition of
signal, which ends the phase. The computer navigates about the Moon: N42 shows the apolune and
the perilune. The cockpit draws the orbit seen from its pole, the Moon to scale; the debrief
compares both burns and orbits with Apollo 11's. Without LOI-1 the spacecraft swings past the
Moon ("No LOI").

Phase 04 of Apollo 11, undocking and DOI, starts at GET 100:12:00 in the lunar module: Eagle has
just undocked and Columbia floats 40 ft away (the header gives its range and the throttle).
`j` jumps to CAPCOM's DOI PAD, read up at 100:20:32 with the state vectors: load it in P30
(`V37E30E`, TIG on V06N33, ΔV on V06N81, PRO through V06N42 and V16N45, `00E` at the flashing
V37), then `j` jumps to 15 minutes before TIG. Fly it in P40 (`V37E40E`): PRO at V50N18 turns
Eagle to the burn attitude and ENTR accepts it; V06N40 counts down, PRO at V99 enables the
descent engine, which lights at TIG at 10%: 15 seconds later `]` raises the throttle to 40%, as
Apollo 11's crew did (`[` lowers it). After the 30-second burn, behind the Moon, null V16N85's
residuals with the translation controller and PRO. The orbit is then about 57 by 8.5 n.mi.;
`j` jumps to the acquisition of signal and to the end at 102:23:05, ten minutes before PDI,
where phase 05 starts. The debrief compares the burn with Apollo 11's (76.4 ft/s, 30 s) and
gives the distance and speed from phase 05's start. Without DOI Eagle stays in Columbia's orbit
("No DOI").

Phase 06 of Apollo 11, the lunar surface, starts at GET 102:46:00 in the lunar module, Eagle at
rest at Tranquility Base just after touchdown. CAPCOM calls Stay for T1 and T2; `j` jumps to each
next event. Align the platform in P57 (`V37E57E`): option 3 on V04N06 (`V22E3E`), technique 2 on
V05N06 (two stars), then for each star key its code at V01N70 and read R59's aid on V06N79. `e`
turns the window to the alignment optical telescope: `y` turns it to the next detent (six, at 45°
elevation), `B`/`N` turn the reticle's cursor line and `G`/`T` its spiral (`F` coarse or fine) until
both cross the star, then `M` marks (MARK X; `Y` is MARK Y, `R` rejects). Load the cursor and spiral
in V06N79 with `V24E`, PRO, and after the second star V06N05 gives the star angle difference and
V06N93 the torquing angles: PRO torques the gyros, ENTR at V50N25 ends. Apollo 11 marked Rigel and
Navi. `j` then jumps over the moonwalk and the rest to the drift check: technique 3, one star
(Capella) and gravity, which shows the gyros' drift of about 0.7° per axis. Last, option 4 aligns
the platform to the lift-off orientation at TIG 124:22:00. The phase ends at 124:18:00, where phase
07 starts: ready for lift-off within 0.1° of that orientation. The debrief shows each P57 beside
Apollo 11's.

Phase 09 of Apollo 11, the entry, starts at GET 194:40:00 on the coast home (the transearth
injection and coast are not flown), Columbia's CSM on the state that reaches table 7-VII's entry
interface. `j` jumps to two minutes before Apollo 11's CM/SM separation. Key P61 (`V37E61E`) and
PRO through the Entry PAD's displays: V06N61 (the splash target 13.32°N 169.15°W, lift up),
V06N60 (max g, entry speed and flight-path angle) and V06N63 (range to go, VIO, time to entry).
P62 flashes V50N25 00041: PRO separates the service module. PRO V06N61, and the CM turns to the
entry attitude (V06N22); `j` then jumps to two minutes before entry interface. P63 waits for
0.05 g; P64 steers the lift (V06N74: roll command, speed, g), finds the up-control solution and
goes to P65 (V16N69), then P67 to the end of steering at 1,000 ft/s (flashing V16N67). The
drogues open at 24,000 ft, the mains at 11,000 ft, and the CM lands at 32 ft/s. The cockpit shows
the Entry PAD, the entry monitor system (g-meter from 0.05 g, range to go, speed), altitude,
speed, flight-path and bank angles, the peak g and the SM SEP, BLACKOUT, DROGUE, MAIN and SPLASH
lights, and the ground track to the target; CAPCOM (Evans) and the crew speak Apollo 11's words.
`a` switches the CM to ATT HOLD and the RHC's roll keys roll it by hand. Both computers fly it:
with Comanche055 the CM lands about 1.6 n.mi. from the target at a peak of 6.4 g, with the
simplified CMC about 1.0 n.mi. (Apollo 11:
1.69 n.mi., 6.56 g). The debrief gives the splashdown's time and place, its miss from the target
and from Apollo 11's, the peak load and the drogues' time; the score rewards a splashdown within
2 n.mi. of the target and a peak below 10 g.

Phase 08 of Apollo 11, the rendezvous, starts in lunar orbit at GET 124:51:00: Eagle on its
47.3 by 9.5 n.mi. orbit, Columbia 160 n.mi. ahead on its 62.4 by 56.6, both coasting, the
computer in P00. Key P20 (`V37E20E`): the computer turns the LM's +Z axis toward Columbia (at
V50N18, PRO to manoeuvre, ENTR once turned), the rendezvous radar locks on and the tapes show its
range and range rate (RNG, RNG RT). Then the coelliptic sequence from the CSI PAD: P32 (load N11
125:19:34.70, N55 one apsis and 26.6°, N37 126:57:00) computes CSI, P33 CDH, P34 TPI on the
elevation angle, P35 the midcourse corrections, each 15 minutes after it starts. Each burn is
flown in P41 with the RCS: translate with the THC (`U`/`O` up and down, `L`/`J` right and left,
`I`/`K` forward and aft, half a second a press) until the computer's N85 is near zero. After the
last midcourse, brake on the radar's range and range rate, as Armstrong did, down to
station-keeping: within 200 ft of Columbia, under 1 ft/s. The flight misses if it is not there by
128:15:00 or the RCS runs dry. `+` warps time up to ×100 over the long coasts. Columbia shows in
the window, a dot growing as it nears; CAPCOM speaks Ron Evans' calls and Michael Collins calls
from Columbia; the debrief charts the range and range rate against the crew's call-outs and lists
the burns beside Apollo 11's.

With Luminary099 the computer asks what the real one asked. PRO the flashing V06N61 (landing
site and time); at V50N25 R1 00014, ENTR skips the fine alignment (the platform is perfect); at
V50N18, PRO lets the computer turn the LM to the ignition attitude, then ENTR accepts it; PRO the
flashing V99 to ignite. P64 and P65 fly themselves; ATT HOLD and a rate-of-descent click start
P66, where the hand controller holds the attitude. Once down, V37E68E selects P68. With the alarms
on, the rendezvous radar steals the computer's time, as on Apollo 11: key V16N68 in P63 and the
1202 alarms follow.

The descent starts at GET 102:23:05, ten minutes before powered descent initiation, on the
mission report's orbit, with LM-5's masses and the computer in P63. Answer PRO (`p`) when the
computer asks to ignite (flashing V99), and again at the flashing V06N64 in P64: the computer
then flies the LM down to the target. Or take over: in P64 the hand controller moves the landing
point, in P65 ATT HOLD and a rate-of-descent click start P66. Ten seconds after the LM comes to
rest, the debrief opens: altitude, altitude rate and propellant against Apollo 11's, and a score
out of 100; `r` replays the flight exactly, `Esc` goes back to it (`d` opens it at any time).
`w` saves the flight; on the mission select screen, `l` resumes it exactly where it was saved, to
practise a phase again and again. `Esc` leaves the flight for the mission select screen.

A **NEXT** line above the key bar suggests what to do next, with the exact keys: `p (PRO) at the
flashing V06N61`, `Load the ascent PAD: V25N76E +55349E +00322E +00017E`, `j jumps to the next
event`. It covers every phase on every computer, reads only what you see (the DSKY, the program,
the PAD in hand), and never touches the flight. When OPR ERR lights it says how to recover, and at
the end of a flight it points to the debrief. `h` hides or shows it, and the choice is saved. At
the minimum terminal size it shares the key bar's row; one row more gives it its own.

In the cockpit:

| Key | Action |
| --- | --- |
| `space` | Pause or resume the mission clock |
| `+` (or `=`) / `-` | Time warp up or down: ×1, ×2, ×5, ×10, ×50, ×100 (when the window has the focus) |
| `t` | Next colour theme: Latte → Frappé → Macchiato → Mocha |
| `h` | NEXT hints on or off, remembered for the next start |
| `tab` | Window or DSKY: which one is shown (compact layout) or focused (full layout) |
| `?` | Show or hide the help: every key, by context. `Esc` closes it |
| `v` `n` `0`–`9` `Enter` `c` `p` `k` `r` | DSKY keys: VERB, NOUN, digits, ENTR, CLR, PRO, KEY REL, RSET |
| `+` / `-` (DSKY focused) | DSKY sign keys |
| Mouse click | Presses the DSKY key under the pointer |
| `/` | Verb, noun and program reference, drawn from the computer's own tables: type to filter, arrows and page keys to scroll, `Esc` to close |
| `g` | AGC debugger, with Luminary099: halted or running, the registers and banks, the listing around the instruction about to run (file and line). `s` single-steps, `space` halts or runs, `b` sets or removes a breakpoint on the current instruction, `:` one at an address (`32,2776`, `4020`) or a label (`P63LM`), `x` clears them, `Esc` closes and lets the computer run. A halted computer holds the flight still; a breakpoint opens the debugger |
| `a` | Mode control: AUTO or ATT HOLD |
| `e` | In the cruise, the window: map, telescope or sextant; on the lunar surface, the window or the AOT |
| `y` / `F` | Optics mode (ZERO, CMC, MANUAL) / hand rate; on the lunar surface, the AOT's next detent / coarse or fine steps |
| `B` `N` / `G` `T` | Optics shaft / trunnion in MANUAL; on the lunar surface, the AOT's cursor / spiral |
| `M` / `Y` / `R` | MARK (MARK X in P57) / MARK Y / MARK REJECT |
| `j` | Jump to the next event: in the cruise, in lunar orbit, in undocking and DOI, on the lunar surface and in the entry |
| `>` | Fast-forward, in every flight: the flight itself runs as fast as the machine allows (CAPCOM's calls, the computer, the log) to two minutes before the next step (an ignition, a PAD, a call, the entry interface), then back to ×1 with a notice naming the step. It stops sooner when the computer flashes a display or raises an alarm, a PAD is read up, an engine lights or the flight ends; `space`, `+`, `-`, `>` or `j` stop it. The header shows the step and the time left |
| `]` / `[` | Rate-of-descent switch: one DESCENT+ (1 ft/s slower) or DESCENT− click; in undocking and DOI, the throttle up or down 10% |
| arrows, `,` `.` | Hand controller clicks: pitch, roll, yaw (in P64 they move the landing point) |
| `U` `O` / `L` `J` / `I` `K` | THC translation, half a second a press (repeat to hold longer): up/down (±X), right/left (±Y), forward/aft (±Z) |
| `m` / `x` / `o` | MODE SEL (LDG RADAR, PGNCS, AGS), X-POINTER SCALE (HI, LO), PRPLNT QTY MON (DES 1, DES 2, OFF) |
| `A` / `S` | ABORT / ABORT STAGE |
| `w` / `l` | Save the flight (one slot) / resume it, on the mission select screen |
| `d` | Debrief: the flight against Apollo 11 and a score; there `r` replays it, `Esc` returns |
| `q` or `Esc` | Quit (`Esc` leaves a flight first) |

The DSKY runs a simplified Lunar Guidance Computer that speaks the flight software's verbs and
nouns:
- `VERB 16 NOUN 36 ENTR` (`v16n36⏎`): monitor the computer clock;
- `VERB 35 ENTR`: test the lights;
- `VERB 37 ENTR 00 ENTR`: select P00.

An invalid sequence lights OPR ERR; RSET (`r`) clears it.

To practise without the cockpit, run `apollosim dsky`. This opens a full-screen DSKY on the same
computer:
- the DSKY always has the focus, so `+` and `-` are its sign keys;
- `space` pauses, and the panel title then says PAUSED;
- it needs 61×36 for the full DSKY, or 120×26 for the side-by-side one.

To re-live the Apollo 11 program alarms, add `--apollo11-alarms` (on the mission select screen,
the alarms option then starts on), for example `apollosim dsky --apollo11-alarms`. The computer then carries the descent workload, and the
rendezvous radar steals 15% of its time, as it did on Apollo 11:
1. COMP ACTY flickers, and the load fits.
2. Key a monitor verb, as Buzz Aldrin did: `VERB 16 NOUN 68 ENTR`.
3. Within seconds, the computer runs out of core sets. It lights PROG and restarts, and the restart
   stops the monitor.
4. Key `VERB 05 NOUN 09 ENTR` to read the alarm code: 1202.
5. RSET clears the code and the lamp.

The screen adapts to the terminal size:

| Size | Layout |
| --- | --- |
| 160×48 or more | Full cockpit: window and DSKY side by side, instruments below |
| 120×36 or more | Compact cockpit: the window or the DSKY (`tab` swaps), instruments below |
| smaller | A message giving the current size and the size needed; keys keep working |

Today the window panel holds the pre-flight information (mission clock, theme, display). The other
panels name the epic that will fill them.

Simulated time advances in fixed 20 ms steps, independently of how fast the terminal draws, and the
screen redraws about 60 times per second.

## Settings

The theme you pick with `t` and the hints turned on or off with `h` are remembered. It is saved in `settings.toml` in your configuration
folder:

| System | File |
| --- | --- |
| Linux | `$XDG_CONFIG_HOME/apollosim/settings.toml`, or `~/.config/apollosim/settings.toml` |
| macOS | `~/Library/Application Support/apollosim/settings.toml` |
| Windows | `%APPDATA%\apollosim\settings.toml` |

The file is plain text, and you can edit it by hand:

```toml
theme = "latte"   # latte, frappe, macchiato or mocha
nerd_font = false # plain glyphs, for fonts without Nerd Font symbols
colors = "256"    # auto (detected, the default), truecolor or 256
hints = false     # no NEXT line (h shows it again)
```

- `apollosim --theme <flavor>` (or `--theme=<flavor>`) uses a flavor for one session without
  saving it. `--no-nerd-font`, `--colors <mode>` and `--no-hints` also win over the file.
- `t` only writes `theme` and `h` only `hints`; you set `nerd_font` and `colors` by hand.
- Without a file, the theme is Mocha.
- A damaged file is ignored, with a warning after you quit.
- Saving keeps any other key in the file, but not its comments.

A saved flight (`w`) is `flight.txt` in the same folder: the options, the seed and the crew's
inputs by step. Resuming flies them again, so the flight comes back exactly as it was.

## Development

```sh
cargo run                    # launch the simulator
cargo run --example mockup   # browse the UI mock-ups (←/→ scene, t theme, q;
                             # --no-nerd-font, --colors 256 to preview the fallbacks)
cargo test                   # run the test suite
cargo clippy --all-targets -- -D warnings
cargo fmt --check
scripts/check-layering.sh    # verify the crate layering
cargo deny check             # dependency policy: advisories, licences, bans, sources
scripts/coverage.sh --html   # line coverage (must stay above 90%) + HTML report
```

### Workspace layout

The code is a Cargo workspace whose crates follow a strict layering (constitution principle II):

```text
crates/
├── apollosim        application: the `apollosim` executable, wiring and terminal lifecycle
├── apollosim-tui    front-end: layout, widgets, Catppuccin theme, input (ratatui)
├── apollosim-sim    simulation: flight dynamics, environment, scenarios (no I/O)
├── apollosim-agc    Apollo Guidance Computer: `Agc` trait and implementations
└── apollosim-rope   AGC core rope assembly / loading
```

Dependencies only point downwards. The simulation, computer and rope crates never depend on the
front-end or on a terminal library; `scripts/check-layering.sh` enforces it in CI.

Releases are produced by pushing a `vX.Y.Z` tag; the release workflow builds
binaries for every supported target and attaches them, with SHA-256 checksums,
to the GitHub release.

## Contributing

Contributions are welcome. Read the [contribution guide](CONTRIBUTING.md) — one roadmap story per
branch and worktree, spec-driven with [spec-kit](https://github.com/github/spec-kit) — and pick a
story from the [roadmap](docs/roadmap.md). Every change follows the project
[constitution](.specify/memory/constitution.md). Design decisions are recorded in
[`docs/adr/`](docs/adr/README.md).

## Credits

The AGC source code is the work of the MIT Instrumentation Laboratory, digitised by
the [Virtual AGC](https://www.ibiblio.org/apollo/) project and published in the
[chrislgarry/Apollo-11](https://github.com/chrislgarry/Apollo-11) repository.

The colour palette is [Catppuccin](https://github.com/catppuccin/catppuccin) (MIT).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
