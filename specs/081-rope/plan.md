# Implementation Plan: Rope build strategy

**Branch**: `aps-81-rope` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

Embed `Luminary099.binsource` (public domain, pinned Virtual AGC commit) in `apollosim-rope` under
`data/`. Write `Rope::parse` (binsource format, ones'-complement bank sums), `Rope::luminary099()`,
`bank`, `word` and `image`. Tests check both SHA-256 values. Write ADR 0002 and source SRC-30.

## Constitution Check

- I (fidelity): the rope is the flown program, cited as SRC-30.
- II (layering): the rope crate depends on nothing in the workspace.
- Tests and gates as usual.

Pass.
