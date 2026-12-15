# Game 5239 (Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05239). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906336 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 63 of 63 named (0 author symbols), 63 of 63 described (30 by rule, 14 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1343 of 1343 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 308224 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1968 of 1968 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 232 |
| code | 6892 |
| data | 861272 |
| padding | 1588 |
| unused | 36352 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:theband | 1 | 89 | 3 |
| Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:Type | 2 | 117 | 2 |
| Disk-Validator | 1 | 386 | 1 |
| Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:game | 1 | 89 | 3 |
| Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 249 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 239 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 167 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 613 | 1 |
| Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:game#unpacked | 1 | 0 | 0 |

## Cases handled

- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 179 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 226 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 152 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 601 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:theband: TetraPack 2.1 (xfd) stream found by ancient scan (52172 -> 132096 bytes) but only 3 of 35 sampled windows are in reference RAM: not used
- Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:game: crunched executable unpacked with ancient scan (TetraPack 2.1 (xfd), 173220 -> 308224 bytes), 119 of 119 windows confirmed in reference RAM, loaded at an address: recovered as u10
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf: blocks 2-593 (bytes 1024-304128) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.43)
- Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf: blocks 1100-1693 (bytes 563200-867328) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.61)
- Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:theband: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band]/Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:game: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 308224 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:theband

- `decompress_bitstream_to_screen`: Reads a bitstream from a table via a bit-fetching subroutine, decoding either literal bytes or back-references (offset and length) into a work buffer at chip RAM offset a fixed address using variable-length codes of 1 to 8 bits.
- `read_byte_and_rotate_with_carry`: Reads a longword from the stack via pre-decrement of a0, extracts the low byte into d7 and stores it as a word through a global pointer in a5.
- `decompress_and_copy_to_memory`: Reads bytes from a source buffer pointed to by a1, checking for a marker byte of 119.

### Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Disk-Validator

- `format_counter_and_init_bitmask`: Formats a decimal counter into a character buffer by converting each digit, then initializes several global state fields including zeroing counters at offsets 480, 764 and 768.

### Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:game

- `decompress_bitstream_to_chip_memory`: Decodes a bit-compressed stream from a source table into chip memory by reading bits one at a time through a helper routine, building bytes either as literal 8-bit values or as back-references that copy previously decoded data.
- `fetch_bit_from_stream_buffer`: Reads a longword from the stack via pre-decrement of a0, extracts the low byte into d7, and stores it as a word through a pointer in a5.
- `decode_bitstream_literal_or_copy`: Reads bits from a stream in d0, calling a helper routine when the bit buffer is exhausted, and accumulates them into d2.

### Batman - The Caped Crusader (1988)(Ocean)[cr Band][m bamcopy][t +1 Band].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movea_cmpa_blt_lea_bra`: Short code fragment that copies 32767 to a fixed memory address, then copies an address to a0, then copies 1024 to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a0 with an address, then branches if the comparison was less, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `find_max_byte_build_table`: Scans 128 bytes starting at offset 470 of a data block to find the largest value, then builds an array of 14 entries in global memory by walking through variable-sized records (each record's size read as a word and added twice to advance the pointer).
- `process_controller_input_commands`: Increments a global frame counter that wraps at 7, then polls four input device descriptors spaced 26 bytes apart; for each active device it calls a sprite-processing subroutine.
- `frag_moveq_and_add_jmp`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a2, then adds d0 to d0, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_moveq_and_move_rts`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a2, then copies d0 to a fixed memory address, then returns.
- `frag_moveq_and_add_andi_or_rts`: Short code fragment that loads 1 into d0, then masks d0 with the memory at an offset from a2, then adds d0 to d0, then masks a fixed memory address with 253, then merges d0 into a fixed memory address, then returns.
- `frag_move_add_jmp`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0, then jumps to another point in the code.
- `frag_move_moveq_and_sub_cmpi_bpl_rts`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 15 into d0, then masks d0 with the memory at an offset from a2, then subtracts d0 from d1, then compares d1 with 113, then branches if the last result was not negative, then copies 113 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a2, then returns.
- `frag_move_moveq_and_add_cmpi_bmi_rts`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 15 into d0, then masks d0 with the memory at an offset from a2, then adds d0 to d1, then compares d1 with 856, then branches if the last result was negative, then copies 856 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a2, then returns.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a5, then returns.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_moveq_and_bra`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_lsr_lea_cmp_bne_add_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then shifts d0 right by 4, then loads the address of a location in the code into a0, then copies the memory at an offset from a2 to d1, then compares d1 with the memory at a0 (advancing a0), then branches if the last result was not zero, then adds d0 to d0, then copies an indexed entry from a0 to the memory at an offset from a5, then returns.
- `parse_four_sprite_blocks`: Computes an index into a table by reading a byte from a global pointer, shifts it left by 4 to multiply by 16, and adds two other global offsets to form the final address.
- `parse_block_and_emit_sprite`: Reads a 32-bit value from the source pointer in a0 into the structure pointed to by a2, extracts the upper nibble of the byte at offset 2 as a type index, and uses it to look up data from two global tables (one word-offset table relative to a3 for sprite parameters, one longword table at a fixed address for a base value).
- `handle_cia_audio_interrupt`: CIA-A interrupt handler that acknowledges the custom interrupt request, reads CIA-A peripheral data register bit 0 (fire button), and if set, ORs a high-bit flag with a global word into DMACON to stop audio DMA, then checks four separate global variables for value 1 and clears each one while writing 1 to the corresponding audio channel length register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_load_config`: Sets the supervisor stack pointer, configures custom chip registers including DMA control and disk-related offsets, calls two sub-routines and a library routine at an absolute address, then raises the interrupt priority to level 4.
- `frag_eori_ori`: Short code fragment that exclusive-ors 7 into the memory at a1 (advancing a1), then exclusive-ors 7 into the memory just below a2 (moving a2 down), then exclusive-ors 7 into the memory at an offset from a3, then merges 123 into d7, then merges 131 into d7.
- `handle_vbi_int_request`: Sets bit 4 (INTREQ) in DMACONR to request a custom-chip interrupt, then programs five BPL1PTH through BPL5PTH registers with consecutive addresses spaced 8000 decimal apart based on a global base address.
- `frag_moveq_move_jmp`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `copy_blocks_and_decrement_counter`: Copies sixteen longwords from two source tables into two destination tables using a loop, then decrements a byte counter at offset 923 in chip RAM by 2.
- `init_cia_and_timer`: Disables both CIA interrupt lines, configures port directions and data registers on CIA-A and CIA-B, sets up CIA-A interval timer with a reload value of 87 and high word 2, stores two global pointers, then writes to two offsets in the structure pointed to by a6.
- `initialize_structure_and_clear_buffer`: Stores an address into a global variable, zeroes sixteen longwords starting at offset 382 of the structure in a6, then writes several fixed constants to offsets 254, 256, 262, 144, 140, and 126 of that structure before testing a word at offset 134.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_disk_playback_sequence`: Saves all registers, enables interrupts via the INTENA register, and calls three helper routines to set up playback parameters using a division by 5632.
- `frag_move_bsr_addq_dbra_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 1 to d0, then calls another routine, then loops back while counting down d1, then copies the top of the stack to a0, then returns.
- `frag_move_nop_rts_btst_bne`: Short code fragment that copies d3 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies d4 to a fixed memory address, then returns, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_bsr_tst_btst_beq_rts`: Short code fragment that copies 125 to d3, then copies 117 to d4, then calls another routine, then copies 8 to a fixed memory address, then tests a fixed memory address, then copies 255 to a fixed memory address (2 times in a row), then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_bsr_bra`: Short code fragment that copies 112 to d3, then copies 113 to d4, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 114 to d3, then copies 115 to d4, then jumps to another point in the code.
- `load_disk_tracks_with_bit_interleave`: Configures disk DMA by writing to custom chip registers for disk length, path, sync, and audio control, then waits for a DMA interrupt.
- `search_and_calculate_offset`: Searches a list for a specific word, performs bitwise manipulation on two longwords, and returns a calculated offset in a2.
- `frag_move_btst_beq_bsr_bra`: Short code fragment that copies a fixed memory address to d3, then tests bit 4 of d3, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code (2 times in a row).
- `frag_move_btst_beq_rts`: Short code fragment that copies 100 to a fixed memory address, then copies 8 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `adjust_motor_and_set_joystick_bit`: Reads or initializes a global byte at offset 574, then loops calling helper routines to increment or decrement it until it matches half of a value in d0.
- `enable_dma_channels_for_playback`: Enables DMA channels by writing to the DMACON hardware register and calls a routine to decompress a bitstream into a screen buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `misidentified_data_table`: This range contains no executable logic; every word decodes as an ori.b immediate-to-data-register instruction with a zero immediate, which is a no-op, indicating the bytes are actually a data table referenced by address from other code rather than instructions to be executed.
