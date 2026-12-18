# Game 6388 (pick'n pile (1990)(ubi soft)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06388). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903040 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 21 of 21 named (0 author symbols), 21 of 21 described (2 by rule, 13 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 497 of 497 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 491420 bytes, 7 functions |
| Independent decoder cross-check (Ghidra against capstone) | 796 of 796 instructions identical in start and length, 0 mismatches |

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
| Pick'n Pile (1990)(UBI Soft)[cr].adf:load#unpacked | 1 | 113 | 7 |

## Cases handled

- runtime segment an address (play-lgpwide): 95 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 230 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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

- `init_blt_list_and_sort_entries`: Calls another routine, sets BltApth to a chip address and BltSize/Bltdmod for a 1024x80 bitmapped display, then builds a linked list of 280 entries in a table at a fixed address with incrementing bitplane pointers and word values from a source table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_music_sample_table`: Searches a 127-byte table for the smallest value, then builds a pointer table of 30 zeroed entries linked to sample start addresses indexed from a second table.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `advance_lgpwide_playback_tick`: Increments a global tick counter, resetting it to zero on overflow, then selects one of four audio channels based on the counter value modulo three and extracts a 12-bit type field from a command entry table.
- `process_lgpwide_command_entry`: Reads a 4-byte command entry from a table indexed by a counter, extracts a 12-bit type field from the high nibbles of bytes 0 and 2, looks up a descriptor from a table at offset 84 using that type, and populates fields in the entry structure including pointer, width, and height values from a secondary data table.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `dispatch_lgpwide_subcommand`: Reads a 12-bit field at offset 2 of the structure in a6; if zero it copies the word at offset 16 to offset 6 of the output structure in a5, otherwise it dispatches on the low nibble of that field through cases 0 to 4 and B to F.

### Pick'n Pile (1990)(UBI Soft)[cr].adf:load#unpacked

- `modify_joystick_input`: Modifies joystick input bits by setting and clearing specific flags in hardware registers, then performs bit testing operations on another register to check for specific conditions.
- `frag_ori_andi_rts`: Short code fragment that merges 248 into a fixed memory address, then masks a fixed memory address with 135, then merges 248 into a fixed memory address, then returns.
- `configure_blt_size_and_paths`: Loads the blitter base address, stores a4 and a5 into the blitter path registers, writes -1 and a fixed address to two control fields, clears a 32-bit field at offset 12, then computes BLTSIZE from bits 1-5 of d6 (shifted left by 5 plus 1) or from bits 2-7 of d6 (masked with 65472 and ORed with 32), polling bit 6 of DMACONR after each write until it clears.
- `frag_move_btst_beq_rts`: Short code fragment that copies 32 to a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then returns.
- `init_music_sample_table_2`: Scans a byte table starting at offset 952 from a base address for the largest value across up to 128 entries, then builds a pointer table of 30 zeroed longword entries linked by offsets read from a secondary structure, sets bit 1 in CIAA_PRA, stores 6 into a global byte, and clears all four audio channel volume registers plus several other global variables.
- `modify_joystick_input_2`: Modifies joystick input bits by setting and clearing specific flags in hardware registers, then performs bit testing operations on another register to check for specific conditions.
- `set_blt_size_and_wait`: Stores the blt apt and dpt pointers from a4 and a5 into the custom chip, sets dmcon to all-ones, writes a fixed address to blin1whit, clears clrpend, then computes a bltsize value from bits of d6 (shifting masked bits left by 5 and adding 1 for the low range, or OR-ing with 32 for the high range) and writes it to the bltsize register, polling bit 6 of dmcon between each write.
