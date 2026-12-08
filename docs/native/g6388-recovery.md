# Game 6388 (pick'n pile (1990)(ubi soft)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06388). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903040 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 14 of 14 named (0 author symbols), 14 of 14 described (2 by rule, 10 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 474 of 474 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 491420 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 683 of 683 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 232 |
| code | 2370 |
| data | 268718 |
| padding | 936 |
| unused | 630784 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Pick'n Pile (1990)(UBI Soft)[cr].adf:load | 1 | 178 | 6 |
| Pick'n Pile (1990)(UBI Soft)[cr].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 110 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 385 | 6 |
| Pick'n Pile (1990)(UBI Soft)[cr].adf:load#unpacked | 1 | 0 | 0 |

## Cases handled

- runtime segment an address (play-rs-m1500): 95 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 207 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- pick'n pile (1990)(ubi soft)[cr]/Pick'n Pile (1990)(UBI Soft)[cr].adf:load: crunched executable unpacked with ancient scan (DefJam Cruncher 3.2 Pro (xfd), 249172 -> 491420 bytes), 156 of 156 windows confirmed in reference RAM, loaded at an address: recovered as u4
- pick'n pile (1990)(ubi soft)[cr]/Pick'n Pile (1990)(UBI Soft)[cr].adf:load: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 491420 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Pick'n Pile (1990)(UBI Soft)[cr].adf:load

- `frag_lea_moveq_move`: Short code fragment that loads the address of a fixed memory address into a6, then loads 0 into d7, then copies 32767 to d0, then copies d0 to the memory at an offset from a6 (4 times in a row), then copies 135 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `copy_boot_stub_and_jump`: Raises the interrupt priority to level 7, sets the stack pointer to chip RAM at address a fixed address, then copies 645 bytes from a local code table into chip RAM starting at a fixed address.
- `decode_data_stream`: Reads an encoded byte stream starting at a1, checking for a marker byte of 165 followed by a repetition count; when found, writes the next byte repeatedly into a buffer at absolute address 100, otherwise copies each byte directly.
- `decode_bitwise_compressed_block`: Decodes a bitwise-compressed data block into a destination buffer pointed to by a4, using a source pointer in a1 and a packed longword in d0.
- `read_bitwise_compressed_data_2`: Reads d1 bits from a packed longword in d0 into d2 by shifting right and calling a bit-fetch subroutine for each zero bit encountered.
- `read_bitwise_compressed_data`: Reads d1 bits from a packed longword in d0 into d2 by shifting right and calling a bit-fetch subroutine for each zero bit encountered.

### Pick'n Pile (1990)(UBI Soft)[cr].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_blt_list_and_score_display`: Calls another routine, sets BltApth to a chip address and BltSize/Bltdmod for a blit, then writes three groups of six-byte entries (address, stride 400, word from a template table) into a list at a fixed address terminated by -2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_music_sample_table`: Searches a byte table for the smallest value, then builds a pointer table by linking zeroed entries to sample start addresses indexed from a second table.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels_scroll`: Increments a global frame counter and wraps it at a limit, then selects one of four audio channels based on the counter divided by three modulo three.
- `process_display_command_entry`: Processes a display command entry by extracting a 12-bit value from two nibbles, looking up a descriptor from a table indexed by that value, computing scroll positions and dimensions into the entry structure, then writing DMA setup words to the custom chip registers at offsets 144 and 96.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `dispatch_scroll_command`: Reads a command nibble from offset 2 of the structure in a6 and dispatches on it: commands 1 through 4 adjust a 12-bit scroll position at offset 16 (clamped between 113 and 856) or a secondary counter at offset 18 (clamped to 0–64), writing results to offsets 6 and 8 of the output structure in a5.
