# Implementation Plan: AGC I/O channels and DSKY wiring

**Branch**: `aps-84-dsky-wiring` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

- `emulator::cpu`: words written to channel 10 are queued for the display
  (`take_relay_words`); RSET's wire puts the RESTART light out (`put_out_restart_light`).
- `emulator::computer::Computer`: the CPU behind the `Agc` trait. `step` runs the cycles due for
  the mission time, then decodes the relay words and the light channels into `dsky::Display`;
  `key` loads channel 15 and requests KEYRUPT1, or presses PRO on channel 32.

## Constitution Check

- I (fidelity): relay rows, digit codes and light bits from SRC-04 and SRC-31 (yaDSKY2).
- II (layering): the computer lives in `apollosim-agc`; the rope is still passed in.

Pass.
