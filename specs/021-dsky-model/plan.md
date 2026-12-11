# Implementation Plan: DSKY display model

**Branch**: `aps-21-dsky-model` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

## Summary

A new module `apollosim_agc::dsky` with:
- `Digit` (0–9 or blank);
- `Pair` (two digits);
- `Sign`;
- `Register` (sign and five digits; `from_value`, `text`);
- `Light` (14 positions, `label`, `is_warning`, `ALL`);
- `Display` (prog, verb, noun, r, lights, comp_acty, flashing; `light`/`set_light`).

The module is pure data, headless, and has no dependency.

## Technical Context

- **Language/Version**: Rust 2024, MSRV 1.89.
- **Primary Dependencies**: none.
- **Testing**: unit tests in the module, including an exhaustive round-trip from −99999 to +99999.
- **Target Platform**: all.
- **Project Type**: library module.
- **Constraints**: no terminal crate (constitution II, layering script).

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | PASS | Light names and order of the Apollo 11 LM DSKY (SRC-01, SRC-04); five-digit signed registers |
| II Layered architecture | PASS | In `apollosim-agc`, headless |
| III Deterministic simulation | PASS | Plain data |
| IV Test-first | PASS | |
| V–IX | PASS / N/A | |
| X Coverage | PASS | Target 100% for the module |
| XI Documentation | PASS | Crate README, CHANGELOG; nothing user-visible yet, so no site change |

## Project Structure

```text
crates/apollosim-agc/src/lib.rs    # pub mod dsky; crate doc updated
crates/apollosim-agc/src/dsky.rs   # the model (new)
```
