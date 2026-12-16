# Quickstart
1. `cargo package --workspace --exclude apollosim-rope`: four `.crate` files, each verified.
2. `scripts/check-binstall.sh`: the binstall address matches the release archives.
3. After the next release (with the token set): `cargo binstall apollosim`.
