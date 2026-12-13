# Research: PINBALL subset

All the citations below are from Luminary099 (SRC-01).

## R1 · Noun formats

- **Decision**: one format per component, from NNTYPTAB, IDADDTAB and the SF constant codes:

  | Noun | R1 | R2 | R3 |
  | --- | --- | --- | --- |
  | N09 | octal | octal | octal |
  | N36 | hours | minutes | seconds as 0XX.XX |
  | N60 | VEL3 | VEL3 | COMP ALT |
  | N63 | VEL3 | VEL3 | COMP ALT |
  | N64 | 2INT | VEL3 | COMP ALT |
  | N68 | POS7 | MIN/SEC | COMP ALT |

  - **Units**: VEL3 is XXXX.X ft/s, COMP ALT is XXXXX. ft and POS7 is XXXX.X nmi.
  - **MIN/SEC**: MM, blank, SS; the value is limited to 59 59.
  - **2INT**: D1D2, blank, D4D5.
- **Conversions**: 1 ft = 0.3048 m and 1 nmi = 1852 m, both exact. Values are rounded half away
  from zero to the last digit, and limited to ±99999.
- **2INT sign**: PINBALL shows decimal data with a sign, so 2INT shows "+". This is an assumption:
  the sign position is not documented separately.

## R2 · Noun attributes

- **Decision**:
  - N09: octal only, loadable (component code 00010).
  - N36: decimal only, loadable. All three words must be loaded ("ALL 3 WORDS MUST BE LOADED, OR
    ALARM"), so only V25 can load it.
  - N60, N63, N64 and N68: decimal only and no load. Their component codes have bits 5 and 4 set.
- **Derived rules**:
  - An octal verb (V01–V05, V11–V15) on a decimal-only noun lights OPR ERR.
  - A decimal verb (V06, V16) on an octal-only noun lights OPR ERR.

## R3 · Loads

- **Decision**:
  - **Sign**: the first character decides the base. A sign means decimal and needs exactly five
    digits. A digit means octal (1 to 5 digits, 8 and 9 rejected).
  - **Fewer than five decimal digits**: OPR ERR, and the load stays on the same register, still
    flashing ("ALARM IF L/ 5 CHAR IN FOR DATA, BUT LEAVE REQRET AND FLASH ON").
  - **Out-of-range values** (checked when the load completes): OPR ERR and the load recycles from
    its first register, as ALMCYCLE does.
  - **Extra characters**: ignored past the fifth digit.
  - **CLR**: blanks the register being loaded.
  - **V32**: recycles the pending load.
  - **V33 or PRO**: end the load without data.
  - **V34**: terminates the load.

## R4 · Monitors and V35

- **Monitor**: shows at once, then refreshes each time a whole second of computer time has passed
  since it started (MONDEL "1 SEC MONITOR INTERVALS").
- **V35**: lights every labelled lamp, all 8s, three + signs and flashing. After 5 s (SHOLTS) it
  turns off everything except KEY REL. The 8s and the flashing stay (VBTSTLTS, TSTLTS3, TSTCON1
  to TSTCON3).

## R5 · KEY REL

- **The crew has the DSKY** after keying VERB, NOUN, a digit, a sign, ENTR or CLR. This is
  PINBALL's DSPLOCK.
- **KEY REL releases it**:
  - a waiting program display appears, and the KEY REL lamp goes out;
  - a crew monitor ends.
- **A program display request** while the crew has the DSKY waits, with KEY REL lit. This is used
  from APS-34 on.

## R6 · V37 and V36

- **V37** (MMCHANG): blanks NOUN and flashes. Two digits and ENTR give the program. Fewer than two
  digits, or a program the computer lacks, light OPR ERR. Accepted now: 00.
- **V36** (fresh start, SLAP1):
  - P00, PROG 00, the rest blank;
  - the lamps and the flashing off;
  - the alarm codes cleared, radar updates inhibited.
  - Kept: the clock, which is hardware TIME2, and the guidance quantities.

## R7 · Alternatives considered

- **A table-driven interpreter of the real NNTYPTAB words**: rejected. It is too indirect for a
  subset, and its scale-factor arithmetic belongs to the emulator (APS-80).
