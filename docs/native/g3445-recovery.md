# Game 3445 (DragonScape v1.1): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03445). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1412470 top-level bytes in 59 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 63 of 63 named (0 author symbols), 63 of 63 described (38 by rule, 22 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 653 of 653 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 67338 bytes, 9 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1443 of 1443 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 479955 |
| code | 4582 |
| data | 927928 |
| padding | 5 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 80 | 9 |
| Dragonscape | 1 | 94 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 607 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 50 | 26 |
| Scape (raw code file, load address unknown) | 1 | 602 | 9 |
| tile3.dat (raw code file, load address unknown) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 2 |

## Cases handled

- DragonScape_v1.1/DragonScape_v1.1.hdf: hard-disk image (AmigaDOS OFS, 1632 blocks): its filesystem parses and all 54 files in it are byte-identical to the extracted tree DragonScape_v1.1_hdf, which is recovered file by file; no block outside the filesystem holds data
- 8 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 493 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- DragonScape_v1.1/DragonScape_v1.1_hdf/DragonScape/data/Scape: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- DragonScape_v1.1/DragonScape_v1.1_hdf/DragonScape/data/tile3.dat: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 54 bytes, added as run-time units
- 2 never-loaded region(s), 67338 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_game_structure`: Initializes game data structures by copying pointers to memory locations, calling initialization routines, setting up hardware registers, and configuring jump table entries.
- `setup_jump_table_entries`: Initializes jump table entries by copying predefined values to memory locations, sets up data structures for audio processing, and configures global variables.
- `wait_for_vblank`: Waits for vertical blank by polling the vertical position register until it changes twice, then returns the original value in d0.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_move_bra`: Short code fragment that copies d6 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movem_movea_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_jsr_rts`: Short code fragment that copies a location in the code to a2, then calls another routine, then returns.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies d0 to (a2)+, then copies a3 to (a2), then returns.

### Dragonscape

- `initialize_system`: Initializes system hardware by setting interrupt and DMA control registers to enable interrupts and DMA channels, then executes a trap instruction.
- `decode_bits`: Reads bits from a compressed data stream using a bit buffer and refills the buffer when needed, handling the packed data format for decompression.
- `write_decrementing_global_until_wrap`: Writes a 16-bit countdown into a global variable on each pass, looping until the counter wraps back to its starting value, then returns minus one.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `update_audio_parameters_2`: Reads audio channel data from a lookup table using a counter value, stores results to global variables, and updates audio volume registers for all four channels.
- `update_audio_channel`: Updates audio channel parameters by reading from a lookup table based on a counter value, storing results to global variables, and setting up audio DMA registers.
- `clear_audio_volumes`: Clears audio volume registers for all four audio channels and resets corresponding memory locations to zero.
- `frag_bsr_clr_rts_2`: Short code fragment that calls another routine, then clears the memory at an offset from a4 (2 times in a row), then returns.
- `update_audio_parameters`: Updates audio parameter values by copying data from a lookup table, performs bit manipulation on a global variable, and sets end markers in a destination buffer.
- `update_audio_settings`: Copies audio parameter values from a lookup table to various offsets in the input structure, and calls another routine to update audio parameters when a condition is met.
- `setup_audio_channel`: Configures an audio channel by loading parameters from a lookup table, setting up length and period registers, and copying data to audio hardware registers.
- `copy_audio_settings`: Copies audio period settings from a lookup table to two different memory locations using an index from the input structure.
- `configure_audio_dma`: Sets up audio DMA channels by copying period values to hardware registers, configuring DMA control bits, and updating volume settings for all audio channels.
- `memory_copy_operations`: Performs multiple memory copy operations with various addressing modes and bit manipulation on data stored in different memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### Scape (raw code file, load address unknown)

- `parse_form_header`: Parses a FORM header structure, reads data fields, calculates values, and processes chunks of data while setting up memory locations for further processing.
- `process_compressed_data`: Processes compressed data by reading values from a table, updating counters, and calling other routines to handle audio parameters and playback control.
- `clear_audio_registers`: Clears audio volume registers for all four audio channels and resets several global variables to zero.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears the memory at an offset from a4 (2 times in a row), then returns.
- `copy_and_shift_data`: Copies data from one location to another while shifting bits, updates a counter, and sets a termination marker after processing eight bytes.
- `copy_byte_values`: Copies byte values from a table using an index offset to various memory locations, and calls another routine when a condition is met.
- `load_audio_parameters`: Loads audio parameters from a table based on an index, calculates a multiplier, and writes values to hardware registers for audio playback control.
- `copy_word_values`: Copies word-sized values from a table using an index offset and stores them at two different memory locations.
- `setup_audio_dma`: Configures audio period registers for all four channels, modifies DMA control settings, and sets volume registers for audio output.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_move_movem_rte`: Short code fragment that pauses for one no-operation step (5 times in a row), then copies 8 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_bset_rts`: Short code fragment that sets bit d2 of an indexed entry from a0, then returns.
