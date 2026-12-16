# Implementation Plan: Fly the descent with Luminary099

**Branch**: `aps-87-luminary-descent` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

`apollosim-agc::emulator::Luminary` wraps `Computer`: it starts Luminary099 from `apollosim-rope`
(now a dependency of the AGC crate), loads its DAP data with V48, then writes the pad load and the
uplinks from a `Descent`. After every step it adapts the landing site and the lunar rotation vector
to the simulation's still Moon. `apollosim-sim::scenario` gets `ComputerChoice` in `Options`, and
`Flight` holds either computer behind `Agc`; the application's mission select screen toggles it
with `c`.

Emulator changes the flight needed: EDRUPT's BRUPT, the throttle command's stop, a 20 ms
DOWNRUPT and paced keys.

## Constitution Check

- I (fidelity): the flight software runs unmodified; the erasable load is SRC-26; every adaptation
  (still Moon, no IMU compensation, CSM state) is documented in the module doc.
- II (layering): `apollosim-agc` depends on `apollosim-rope` (allowed); `apollosim-sim` reaches
  Luminary through `apollosim-agc` only.
- Quality: tests for the loader, the emulator fixes, the option and two full descents.

Pass.
