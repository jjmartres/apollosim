# apollosim

[![CI](https://github.com/jjmartres/apollosim/actions/workflows/ci.yml/badge.svg)](https://github.com/jjmartres/apollosim/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/jjmartres/apollosim?include_prereleases)](https://github.com/jjmartres/apollosim/releases)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

A graphical **terminal** simulator of the Apollo missions, written in Rust, built
around the **Apollo Guidance Computer (AGC)**.

> **Status:** pre-flight. The project is being bootstrapped; see the roadmap below.

## Preview

> Mock-ups of the target interface, rendered by `cargo run --example mockup`
> (regenerate the images with `scripts/screenshots.sh`).

![Powered descent, P64 approach with the Landing Point Designator](assets/screenshots/02-descent-p64.png)

| Mission select | 1202 program alarm |
| --- | --- |
| ![Mission select](assets/screenshots/01-mission-select.png) | ![1202 alarm during P63](assets/screenshots/03-alarm-1202.png) |

## Vision

- **DSKY** — a fully interactive Display & Keyboard: seven-segment registers,
  status lights, VERB/NOUN entry from your keyboard.
- **LM window** — the commander's window with the **Landing Point Designator (LPD)**
  reticle and its degree graduations, the lunar surface rendered in Unicode braille.
- **Flight instruments** — FDAI attitude ball, altitude / altitude-rate tapes,
  fuel, thrust, mission event timer.
- **Real flight software** — the long-term goal is to run the original
  *Luminary099* (LM) and *Comanche055* (CM) programs on an AGC emulator, using the
  source published in [jjmartres/Apollo-11](https://github.com/jjmartres/Apollo-11).

## Install

Pre-built binaries for Linux, macOS and Windows are attached to each
[GitHub release](https://github.com/jjmartres/apollosim/releases).

From source:

```sh
cargo install --git https://github.com/jjmartres/apollosim
```

A terminal with true-color and Unicode braille support is recommended
(e.g. kitty, WezTerm, Alacritty, Ghostty, Windows Terminal).

## Development

```sh
cargo run                    # launch the simulator
cargo run --example mockup   # browse the UI mock-ups (←/→, q)
cargo test                   # run the test suite
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Releases are produced by pushing a `vX.Y.Z` tag; the release workflow builds
binaries for every supported target and attaches them, with SHA-256 checksums,
to the GitHub release.

## Credits

The AGC source code is the work of the MIT Instrumentation Laboratory, digitised by
the [Virtual AGC](https://www.ibiblio.org/apollo/) project and published in the
[chrislgarry/Apollo-11](https://github.com/chrislgarry/Apollo-11) repository.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
