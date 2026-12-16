# Data model

- **SourceLine** (rope):
  - bank and offset, and the words;
  - file, line and source text;
  - the label, derived from the text.
- **SourceMap** (rope): the files, the lines in address order, and the index from words to lines.
- **Location** (agc): a fixed-memory word (bank, offset), written as in the listing.
- **Computer** debug state (agc): breakpoints, whether halted, and the breakpoint being passed.
