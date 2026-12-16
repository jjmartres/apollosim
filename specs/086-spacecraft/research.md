# Research

- **Channels** (SRC-01 `INPUT_OUTPUT_CHANNEL_BIT_DESCRIPTIONS.agc`):
  - Channel 11 has ENGINE ON and OFF on bits 13 and 14.
  - Channel 12 has trim on bits 9–12, LR POS 2 on bit 13, and the error counter enables on bits 2
    and 6.
  - Channel 13 holds the radar select bits 1–3, the radar activity bit 4, and the RHC read bits 8
    and 9.
  - Channel 14 holds the drive bits: ALTM 3 (with bit 2 choosing the rate), THRUST 4, CDUS/T 11–12
    and CDUZ/Y/X 13–15.
  - Channel 16 carries DESCENT± on bits 6 and 7, with MARKRUPT.
  - Channels 30, 31 and 33 carry the crew and radar status, inverted.
- **Radar**:
  - Select codes 4–7 read LR VX, VY, VZ and altitude.
  - Velocities are biased by 12288 (LVELBIAS), scaled −0.644, 1.212 and 0.8668 ft/s a count.
  - Altitude is 1.079 ft a count on the low scale (HSCAL). The high-scale reading is doubled twice
    (LRSCK), so the program takes it as 4.316 ft a count. HISCALIM's comment ("460: 2481.7 FT")
    implies 5.395; the emulator follows the code.
  - A read takes nine TIME5 counts, then the activity bit drops and RADARUPT follows (Virtual AGC
    engine).
- **Throttle**: each pulse is FMAXPOS / 3467 = 12.5338 N. THROTTLE writes the change PIF into
  THRUST and sets channel 14 bit 4.
- **Landing analog displays**:
  - ALTM: altitude unsigned; rate with bit 15 set for a climb (LANDING_ANALOG_DISPLAYS DATAOUT).
  - X-pointer: CDUSCMD (forward) and CDUTCMD (lateral), with channel 14 bits 11–12.
- **RHC**: Q-RHCCTR is 042, P-RHCCTR 043, R-RHCCTR 044 (ERASABLE_ASSIGNMENTS). ZEROENBL sets
  channel 13 bits 8 and 9.
- **CDU rate**: 6,400 counts a second at the fast rate (Virtual AGC engine notes).
  - Queuing a 90° step at once would starve the processor and trip the rupt lock, so pulses are
    paced.
- **Apollo 11 jitter**: the rendezvous radar CDUs, fed from an unsynchronised 800 Hz reference,
  counted at their fastest rate on both axes. That took about 15% of the processor, the cause of
  the 1201/1202 alarms.
