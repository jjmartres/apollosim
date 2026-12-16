# Research

- **cargo-deb 3.8.0**: `cargo deb --no-build --target <t>` packages `target/<t>/release/<bin>`;
  pre-release `-rc.1` becomes `~rc.1`.
- **cargo-generate-rpm 0.21.1**: assets from `[package.metadata.generate-rpm]`; `--target`.
- **Homebrew**: a tap is a GitHub repository named `homebrew-<name>`; a binary formula uses
  `on_macos`/`on_linux` with `on_arm`/`on_intel` blocks and `bin.install`.
