# Install

apollosim is a single executable with no runtime dependency. Pre-built archives are attached to
every [GitHub release](https://github.com/jjmartres/apollosim/releases), each with a SHA-256
checksum file.

> [!NOTE]
> Releases are currently **pre-releases** (`0.1.0-rc.n`): they open a splash screen while the
> simulator is being built. GitHub lists them under *Pre-release*.

## Pick your archive

| Platform | Archive |
| --- | --- |
| Linux x86_64 | `apollosim-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64 | `apollosim-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| macOS Apple Silicon | `apollosim-<version>-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `apollosim-<version>-x86_64-apple-darwin.tar.gz` |
| Windows x86_64 | `apollosim-<version>-x86_64-pc-windows-msvc.zip` |

Each archive holds the `apollosim` executable (`apollosim.exe` on Windows), the README, the
changelog and both licences. Download the archive and its `.sha256` file, with your browser or
the [GitHub CLI](https://cli.github.com):

```sh
gh release download v0.1.0-rc.1 --repo jjmartres/apollosim \
  --pattern 'apollosim-v0.1.0-rc.1-x86_64-unknown-linux-gnu.*'
```

## Verify the checksum

Run this in the folder holding both files; it must print `OK`.

- **Linux**

  ```sh
  sha256sum -c apollosim-v0.1.0-rc.1-x86_64-unknown-linux-gnu.sha256
  ```

- **macOS**

  ```sh
  shasum -a 256 -c apollosim-v0.1.0-rc.1-aarch64-apple-darwin.sha256
  ```

- **Windows** (PowerShell): compare the computed hash with the first word of the `.sha256` file.

  ```powershell
  (Get-FileHash apollosim-v0.1.0-rc.1-x86_64-pc-windows-msvc.zip -Algorithm SHA256).Hash
  Get-Content apollosim-v0.1.0-rc.1-x86_64-pc-windows-msvc.sha256
  ```

## Extract and run

- **Linux / macOS**

  ```sh
  tar -xzf apollosim-v0.1.0-rc.1-x86_64-unknown-linux-gnu.tar.gz
  ./apollosim --version
  ./apollosim
  ```

  Move `apollosim` to a folder on your `PATH` (e.g. `~/.local/bin`) to run it from anywhere.

- **Windows**: extract the zip (Explorer or `Expand-Archive`), then in Windows Terminal run
  `.\apollosim.exe`.

The binaries are not signed. On macOS, an archive downloaded with a browser is quarantined:
if macOS refuses to open the program, run `xattr -d com.apple.quarantine apollosim` once. On
Windows, SmartScreen may ask for confirmation (*More info → Run anyway*).

## Build from source

With Rust **1.89** or newer ([rustup](https://rustup.rs)):

```sh
cargo install --git https://github.com/jjmartres/apollosim --tag v0.1.0-rc.1
```

Drop `--tag …` to build the development version from `main`.

## Terminal requirements

apollosim draws its interface with colors and box-drawing characters, so the terminal matters:

- **True color** (24-bit): the Catppuccin palette needs it. kitty, WezTerm, Alacritty, Ghostty,
  iTerm2, GNOME Terminal, Konsole and Windows Terminal support it; macOS Terminal.app does not.
- **A [Nerd Font](https://www.nerdfonts.com)** set as the terminal font (e.g. JetBrainsMono Nerd
  Font) for the icons.
- **Size**: the mock-ups are drawn at 160 × 48 characters; the minimum supported size will be
  set by the responsive layout ([APS-15](roadmap.md#aps-15--story-responsive-layout-and-minimum-terminal-size)).
