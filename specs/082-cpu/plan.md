# Implementation Plan: AGC CPU core

**Branch**: `aps-82-cpu` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

New module `apollosim-agc::emulator`:
- `word.rs`: ones'-complement helpers.
- `cpu.rs`: `Cpu` with registers, banked memory, channels, the B register (next instruction,
  INDEX), interrupt entry and RESUME, and both instruction sets with their cycle counts.
- `tests.rs`: a tiny octal assembler and one test per instruction family.

The rope comes in as `Box<Fixed>`. `apollosim-rope` is only a path dev-dependency, so
`apollosim-agc` stays publishable.

## Constitution Check

- I (fidelity): the semantics are cited from SRC-04; one deliberate difference from yaAGC
  (interrupts after INDEX) follows the hardware.
- II (layering): the agc crate depends on nothing at run time.
- Tests first, gates.

Pass.
