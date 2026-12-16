# Data model

- **Cpu**: A (16), L (15), Q (16), Z (12), EB, FB, B (16), flags (extracode, indexed, inhibit, in interrupt), pending interrupts, erasable 8×256, fixed 36×1024, channels 512, cycle count.
- **Interrupt**: T6, T5, T3, T4, KEY1, KEY2, UPRUPT, DOWNRUPT, RADAR, HAND (priority order, vectors 4004–4050).
