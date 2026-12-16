# Implementation Plan: Homebrew tap and Linux packages

**Branch**: `aps-92-packages` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

`[package.metadata.deb]` and `[package.metadata.generate-rpm]` in the application crate.
`scripts/linux-packages.sh <target> <binary>` builds both packages from a given binary
(`cargo deb --no-build`, `cargo generate-rpm`), so the packaged binary is the archived one. A
release job per Linux target downloads the release archive, builds, smoke-tests and uploads
them with `.sha256` files. `packaging/homebrew/apollosim.rb.in` is rendered by
`scripts/homebrew-formula.sh <version> <checksum dir>`; a release job (stable tags, token set)
downloads the checksums, renders the formula and pushes it to the tap. CI renders the formula
with dummy checksums and checks it (`ruby -c`, `brew style` where available).

## Constitution Check

Release engineering only. Pass.
