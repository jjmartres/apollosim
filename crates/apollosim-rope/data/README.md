# Core rope data

`Luminary099.binsource` is the octal listing of the Luminary 1A (build 099) core rope flown in
the Apollo 11 Lunar Module, transcribed and proofed by the Virtual AGC project from the page
images 1590–1733 of the original listing ([SRC-30](../../../docs/sources.md#src-30--luminary099-octal-rope-listing-virtual-agc)).

- **Upstream**: <https://github.com/virtualagc/virtualagc/blob/f5e749fa9e5b7b9ca65a859f8b4f1e7794107ad4/Luminary099/Luminary099.binsource>
- **Rights**: public domain, as the file's header states.
- **SHA-256**: `edad1f7d07f2ac9b35ac47a96b223cbbe96535c0ea1daf323e2e830a924abe93` (checked by the
  crate's tests).

The file is kept byte for byte as upstream.

`Luminary099.map` is the source map: for each listing line that assembles to rope words, the bank
and address, the words, the file, the line and the source text. It was extracted from the yaYUL
assembly listing of Luminary099 published by the Virtual AGC project
(<https://www.ibiblio.org/apollo/listings/Luminary099/>, [SRC-04](../../../docs/sources.md#src-04--virtual-agc-project)),
from the public-domain Apollo source. The crate's tests check each of its 36,539 words against
`Luminary099.binsource`. See [ADR 0002](../../../docs/adr/0002-rope-from-octal-listing.md).

`Comanche055.binsource` is the octal listing of the Colossus 2A (Comanche 055) core rope flown in
the Apollo 11 Command Module ([SRC-40](../../../docs/sources.md#src-40--comanche055-octal-rope-listing-virtual-agc)).

- **Upstream**: <https://github.com/virtualagc/virtualagc/blob/f5e749fa9e5b7b9ca65a859f8b4f1e7794107ad4/Comanche055/Comanche055.binsource>
- **Rights**: public domain, as the file's header states.
- **SHA-256**: `5a910b1d69cf9ef3b0f1ecc241271e0dd15f27e305d533028061ed2b71ffafcf` (checked by the
  crate's tests).

`Comanche055.map` is its source map, in the same format, extracted from the yaYUL assembly
listing published by the Virtual AGC project
(<https://www.ibiblio.org/apollo/listings/Comanche055/>): the 84 files in `MAIN.agc`'s include
order, 35,642 lines. The crate's tests check each of its 36,504 words against
`Comanche055.binsource`. See [ADR 0003](../../../docs/adr/0003-command-module.md).
