# Implementation Plan: AGC counters, timers and alarms

**Branch**: `aps-83-counters` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

In `apollosim-agc::emulator::cpu`:
- a scaler count advanced from the cycle count, whose phases queue the timer pulses and open and
  close the alarm windows;
- a queue of unprogrammed sequences (`Sequence`, `Cpu::count`), one served per step in a stolen
  memory cycle;
- the alarms' flags (`Alarm`), lowered by the instructions that prove the program sane, and GOJAM
  with channel 77 and the RESTART light.

The CPU was also checked against the Virtual AGC engine (SRC-31), and its differences were fixed.

## Constitution Check

- I (fidelity): timing and alarms from SRC-31, semantics from SRC-04; the one remaining deviation
  (an overflowing DV) is documented.
- II (layering): unchanged.
- Tests first, gates.

Pass.
