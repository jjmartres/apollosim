# Research

- **Decision**: use the proofed octal listing. **Rationale**: the Virtual AGC build checks yaYUL's
  output against it, so it is the reference; it is public domain; every bank has its own checksum.
  **Alternatives**: yaYUL (GPL, a C toolchain in CI); a Rust assembler (large, and validated only by
  comparison with this listing). See ADR 0002.
- **Checksum rule**: the sum is ones'-complement over the 15-bit words, an overflow past ±37777 is
  wrapped around; it must equal the bank number or its complement. A prototype checked the 36 banks
  of Luminary099 and of Comanche055.
