# Implementation Plan: AGC self-check validation

**Branch**: `aps-85-self-check` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

Tests in `crates/apollosim-agc/src/emulator/computer_tests.rs` drive Luminary099 through the
DSKY: self-check option 10 for two passes, a corrupted rope caught by it, and SHOW-BANKSUM for all
36 banks. No production code changes.

## Constitution Check

- I (fidelity): the checks are the flight software's own (SRC-01 `AGC_BLOCK_TWO_SELF_CHECK.agc`).

Pass.
