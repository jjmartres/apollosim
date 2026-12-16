# Research

- **Listing**: the Virtual AGC yaYUL HTML listing of Luminary099 (SRC-04) gives each assembled
  line as `BB,AAAA` (or `AAAA` in fixed-fixed), its octal words and the source text. 35,831 lines
  carry 36,539 words, all equal to `Luminary099.binsource`. The rest of the rope is unused words
  and bank sums.
- **Map format**: plain text, one line per listing line; about 2.7 MB. It is parsed once
  (`OnceLock`), and a word-to-line index is kept per bank.
- **Location**: B holds the instruction fetched from Z − 1, so the next instruction is located
  there. After an interrupt entry that is the vector, for example 4020 for T4RUPT.
- **Passing a breakpoint**: the computer records the instruction count and location it was
  released at, and ignores that breakpoint until an instruction has run.
- **Keys**: `g` (free in flight); the panel captures keys as the reference does.
