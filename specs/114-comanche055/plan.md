# Implementation Plan: Comanche055 and the command module (spike)

**Branch**: `aps-114-comanche055` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

## Summary

The spike brings Comanche055 into the workspace, proves that it runs on the existing emulator,
and records in ADR 0003 how the command-module side is built.

- **Rope** (`apollosim-rope`): `Rope::comanche055()` reads the embedded octal listing and
  `SourceMap::comanche055()` reads the map extracted from the yaYUL listing. Tests check the file
  checksum, the bank checksums, the image checksum and every map word.
- **Emulator** (`apollosim-agc`): a test boots Comanche055 on `Computer`, with no change to the
  CPU: alarm 1107, RSET, `V37E00E` gives P00, and `V16N36` shows the clock counting.
- **Decision** (`docs/adr/0003-command-module.md`), from research R1–R8. Records are updated in
  the sources registry, the roadmap, the crate READMEs and the CHANGELOG.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new

**Storage**: two embedded data files, 0.2 MB and 2.5 MB

**Testing**: cargo test (rope crate unit tests, an emulator test)

**Target Platform**: Linux, macOS, Windows

**Project Type**: Cargo workspace

**Performance Goals**: the rope loads in under 0.1 s, like Luminary099's

**Constraints**: the published crate stays under the crates.io size limit; no change to
Luminary099's behaviour

**Scale/Scope**: data, two constructors, tests, one ADR, documentation

## Constitution Check

- **I. Historical fidelity**: the rope is the flown program (SRC-40, new). The map comes from the
  Virtual AGC listing (SRC-04) and is checked against it. The CM facts quoted in the ADR come from
  SRC-02 (the Comanche055 source).
- **II. Layered architecture**: the data stays in the bottom crate. The ADR keeps the layering for
  the CM side: the vehicle in `apollosim-sim`, the computers in `apollosim-agc`, the widgets in
  `apollosim-tui`.
- **III. Determinism**: unchanged.
- **IV. Test-first**: the rope, map and boot tests are written before the constructors are used.
- **V. Performance**: the map is parsed lazily, once.
- **VI. Accessibility**: no UI change.
- **VII–XI**: the usual gates. The ADR and the docs are part of this pull request.

Gate: pass.

## Project Structure

```text
crates/apollosim-rope/data/Comanche055.binsource   (new, upstream file)
crates/apollosim-rope/data/Comanche055.map         (new)
crates/apollosim-rope/data/README.md
crates/apollosim-rope/src/{lib.rs,source.rs,tests.rs}
crates/apollosim-agc/src/emulator/tests.rs         (boot test)
docs/adr/0003-command-module.md                     (new)
docs/adr/README.md, docs/sources.md, docs/roadmap.md, CHANGELOG.md, READMEs
```

## Post-design Constitution Check

Pass: no CM phase is built, and no existing behaviour changes.
