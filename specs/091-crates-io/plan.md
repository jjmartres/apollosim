# Implementation Plan: Publish to crates.io and cargo-binstall

**Branch**: `aps-91-crates-io` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

`cargo publish --workspace` (Cargo ≥ 1.90 publishes the members in dependency order and waits
for each to be indexed) in a `publish-crates` job of the release workflow, after the smoke tests,
gated on `CARGO_REGISTRY_TOKEN`. `apollosim-rope` gets `publish = false`. The application gets
`[package.metadata.binstall]` with the archive address of `upload-rust-binary-action`
(`apollosim-v{version}-{target}.tar.gz`, `.zip` on Windows, binary at the archive root). CI gets
a `Package` job (`cargo package --workspace`, which verifies each crate from its packaged
sources). A script checks the binstall template against the workflow's archive pattern.

## Constitution Check

Release engineering only; no simulation change. Pass.

## Project Structure

```text
.github/workflows/{release,ci}.yml
crates/apollosim/Cargo.toml, crates/apollosim-rope/Cargo.toml
scripts/check-binstall.sh
README.md, CONTRIBUTING.md, CHANGELOG.md
```
