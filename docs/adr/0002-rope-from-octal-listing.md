# ADR 0002 · The core rope comes from the proofed octal listing

- **Status**: Accepted (2026-12-16)
- **Story**: APS-81 (epic APS-80)
- **Spec**: [`specs/081-rope/`](../../specs/081-rope/spec.md)

## Context

The cycle-level emulator (APS-82 to APS-88) runs the Luminary 1A program (build 099) flown in the
Apollo 11 LM. It needs the core rope, the AGC's fixed memory: 36 banks (00 to 43 octal) of 1,024
15-bit words. Three ways to obtain it were compared.

| Option | What it takes | Licence | Reproducibility |
| --- | --- | --- | --- |
| **Assemble the source with yaYUL** (Virtual AGC, [SRC-04]) | Build a C program in CI, feed it the `.agc` files of [SRC-03] | yaYUL is GPL-2.0; the source is public domain | Depends on a tool outside the workspace; the output still needs a reference to compare with |
| **Write a Rust assembler** | A YUL/GAP assembler: two passes, banks, interpretive code, the `=` and `EQUALS` forms, hundreds of pseudo-operations | Ours | Months of work before one word runs; correctness only as good as a comparison with a known rope |
| **Use the published octal listing** (`Luminary099.binsource`, [SRC-30]) | Read eight octal words to a line; check each bank's sum | Public domain | The file is the transcription of the printed rope itself, proofed against the scans; every bank carries its own checksum |

What the Virtual AGC project does settles the question. Its build makes the known-good image from
the `binsource` file, then assembles the source with yaYUL and checks that the two are identical
(`Makefile.inc`, "a binsource is used to generate a known-good bin image, and the output of yaYUL
is compared against it"). The octal listing is therefore the reference. The assembled source agrees
with it, but is not the authority.

No other "published binary" was found. [SRC-03] holds only the `.agc` source.

## Decision

- **The rope**: `apollosim-rope` embeds `Luminary099.binsource` unchanged:
  - pinned at Virtual AGC commit `f5e749fa9e5b7b9ca65a859f8b4f1e7794107ad4`;
  - public domain;
  - SHA-256 `edad1f7d07f2ac9b35ac47a96b223cbbe96535c0ea1daf323e2e830a924abe93`.
- **The reader**: `Rope::parse` reads the listing.
  - It enforces the AGC self-check's rule: each bank's ones'-complement sum, overflow wrapped
    around, equals the bank number or its complement (the "bugger word").
  - All 36 banks pass.
- **The reader is ours**: it is written in Rust from the format's description. Virtual AGC's
  `oct2bin` (GPL) is neither used nor translated.
- **The reference rope**: `Rope::image()`, banks 00 to 43 in order, each word as big-endian `u16`
  (no parity bit).
  - Its SHA-256 is **`a6492da94fa33a106eb54a206a67d90fadc53b96446787ebcb640ee81e405181`**.
  - It was computed by the crate and, independently, by a separate reader during the spike.
- **Tests**: the crate's tests check both checksums.
- **Comanche055**: its listing was also checked: its 36 banks pass too. It joins the crate when a
  command-module phase needs it (APS-100).

## Consequences

- **Build**: the emulator gets its rope without any external tool, offline and in under 0.1 s.
- **Fidelity rests on the transcription**: the listing is proofed (its header lists the proofing
  passes), and the bank sums catch any single-word error.
  - Two errors in one bank that cancel out would pass. The yaYUL comparison upstream is the second
    safeguard.
- **Symbols**: addresses of labels such as `GOJAM` or `P63LM` are not in the octal listing. When a
  later story needs them (debug tools, APS-88), they come from the annotated source [SRC-01], not
  from an assembler.
- **Publication**: `apollosim-rope` stays unpublished until the emulator uses it (APS-87).

[SRC-01]: ../sources.md#src-01--luminary099-source-code-lm-apollo-11
[SRC-03]: ../sources.md#src-03--jjmartresapollo-11-project-copy-of-src-01-and-src-02
[SRC-04]: ../sources.md#src-04--virtual-agc-project
[SRC-30]: ../sources.md#src-30--luminary099-octal-rope-listing-virtual-agc
