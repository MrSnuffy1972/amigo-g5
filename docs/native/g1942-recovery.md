# Game 1942 (kick off 2 - return to europe v2.1e (1991)(anco)[cr skr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01942). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 10 of 10 named (0 author symbols), 10 of 10 described (2 by rule, 1 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 16 of 16 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 169 of 169 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 71875 |
| code | 564 |
| data | 822617 |
| unused | 6144 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr SKR].adf:bootblock | 1 | 57 | 3 |
| logged disk load from Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr SKR].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr SKR].adf boot-block load | 1 | 83 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 3 |

## Cases handled

- kick off 2 - return to europe v2.1e (1991)(anco)[cr skr]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr SKR].adf: custom-format (non-DOS) disk, 1746 non-empty blocks: matched against track-loaded segments
- kick off 2 - return to europe v2.1e (1991)(anco)[cr skr]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr SKR].adf: the boot block reads 11264 bytes from disk offset 822272 to an address (found statically); recovered as a unit
- kick off 2 - return to europe v2.1e (1991)(anco)[cr skr]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr SKR].adf: the boot block reads 61440 bytes from disk offset 833536 to an address (found statically); recovered as a unit
- runtime segment an address: 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- kick off 2 - return to europe v2.1e (1991)(anco)[cr skr]/Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr SKR].adf: 2 logged loads cover 72704 bytes of the image
- 1 packed track region(s), 821248 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr SKR].adf:bootblock

- `boot_alloc_absolute_and_io`: Boot block that calls the exec library to allocate memory at a fixed address and to run an I/O request through DoIO, and writes the colour, DMA and interrupt control registers.
- `copy_block_to_low_memory`: Copies longwords in a counted loop from one fixed memory area to another fixed low memory address, then calls one other routine.
- `set_dma_control_bits`: Five-instruction routine reached through an address-taken reference from one caller.

### logged disk load from Kick Off 2 - Return to Europe v2.1e (1991)(Anco)[cr SKR].adf boot-block load

- `check_tag_then_unpack`: Returns at once unless the first longword of a source pointer equals the four-character tag PP20.
- `return_after_empty_bit_test`: Tests whether a data register has any bits above its lowest bit, then returns in both cases without changing anything.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `shift_bits_from_longword_stream`: Loops a counted number of times, shifting bits out of a register and refilling it from a longword read at a pointer that steps backwards, with the previous bit placed at the top.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_conditions`: Reads a word value from a global pointer and checks if it's positive, then compares it with bytes in registers d1, d2, d3, and d4 sequentially.
- `write_bytes_and_poll_hardware`: Stores two bytes from its arguments, calls a subroutine, then writes three control bytes to a hardware register block 120 times, waiting for a status bit to clear after each set of writes.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
