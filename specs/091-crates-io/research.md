# Research

- **Publishing order**: `cargo publish --workspace` (stable since Cargo 1.90) orders members by
  dependency and waits for the index; no third-party action needed.
- **Archive layout**: `taiki-e/upload-rust-binary-action` with `archive: $bin-$tag-$target`
  puts the binary at the archive root (the smoke test extracts `out/apollosim`), `.tar.gz` on
  Unix and `.zip` on Windows.
- **binstall**: `pkg-url` with `{ repo }`, `{ version }`, `{ target }`; `pkg-fmt` `tgz`, `zip`
  for Windows; `bin-dir = "{ bin }{ binary-ext }"`.
