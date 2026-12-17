# Game 5956 (International Soccer (1993)(Zeppelin Platinum)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05956). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908624 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 20 raw-word lines |
| Functions named and described | pass, 73 of 73 named (0 author symbols), 73 of 73 described (17 by rule, 38 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 690 of 690 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 29696 bytes, 3 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1889 of 1889 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 22516 |
| code | 9166 |
| data | 873870 |
| unused | 3072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| International Soccer (1993)(Zeppelin Platinum).adf:bootblock | 1 | 26 | 1 |
| logged disk load from International Soccer (1993)(Zeppelin Platinum).adf boot-block load | 1 | 752 | 47 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 756 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 54 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 227 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 3 |
| International Soccer (1993)(Zeppelin Platinum).adf bytes 543744-555008 (code never loaded by a reference run) | 1 | 0 | 0 |
| International Soccer (1993)(Zeppelin Platinum).adf bytes 558592-576512 (code never loaded by a reference run) | 1 | 39 | 2 |
| International Soccer (1993)(Zeppelin Platinum).adf bytes 585216-585728 (code never loaded by a reference run) | 1 | 7 | 1 |

## Cases handled

- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: custom-format (non-DOS) disk, 1722 non-empty blocks: matched against track-loaded segments
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: the boot block reads 18944 bytes from disk offset 25600 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-lgpwide): 242 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 54 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 103 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 19 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: bytes 543744-555008 look like code no run loaded: recovered position-independently (load address unknown)
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: bytes 558592-576512 look like code no run loaded: recovered position-independently (load address unknown)
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: bytes 585216-585728 look like code no run loaded: recovered position-independently (load address unknown)
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: 4 logged loads cover 48640 bytes of the image
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: 11 track-loaded blocks found in recovered runtime segments and classified through them
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: blocks 2-49 (bytes 1024-25600) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.70)
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: blocks 821-1060 (bytes 420352-543232) outside the filesystem hold data, not code (opcode density 0.029, entropy 6.92)
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: blocks 1130-1142 (bytes 578560-585216) outside the filesystem hold data, not code (opcode density 0.050, entropy 5.58)
- International Soccer (1993)(Zeppelin Platinum)/International Soccer (1993)(Zeppelin Platinum).adf: blocks 1145-1759 (bytes 586240-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.86)
- 3 never-loaded region(s), 29696 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 373760 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### International Soccer (1993)(Zeppelin Platinum).adf:bootblock

- `allocate_and_execute_boot_code`: Allocates memory of size 65538 with fast memory required, and if successful populates the structure pointed to by a1 with the allocated address at offset 40, a start address of 18944 at offset 36, a size of 25600 at offset 44, and a flag of 2 at offset 28.

### logged disk load from International Soccer (1993)(Zeppelin Platinum).adf boot-block load

- `clear_colors_and_jump_to_chip`: Sets the stack pointer to a local area, calls an initialization routine, then clears 32 color registers starting at COLOR00 using a loop with counter 31 and DBRA. Loads four parameters (0, 1000, 169, 32768) into d0-d3, sets a0 to chip RAM at offset an address, loads a data table address into a1, calls another routine, then jumps to the code at that chip RAM location.
- `parse_ilbm_chunk_header`: Validates that the data at a0 begins with a FORM/ILBM four-character tag, then reads successive chunk IDs and dispatches: for a BMHD chunk it stores width, height, and other bitmap fields into global variables; for a CAMG chunk it decodes packed 3-bit pixels into 16-bit words at a2 in a loop of 32 rows; for a BODY chunk it calls another routine to continue processing.
- `parse_header_and_store_fields`: Reads a long offset from the data in a0 and pushes a computed address onto the stack, then sequentially stores four words, three sign-extended bytes, two more words, and one long into consecutive global variables starting at offset 748, before restoring a0 and branching onward.
- `decode_pack_pixels_to_bitmaps`: Reads a size from the data in a0, then loops 32 times decoding three packed bytes per iteration into one word stored at a2; each word is formed by shifting and masking the three source bytes to produce a 16-bit result; after the loop it advances a0 past the decoded chunk.
- `frag_subq_bmi_clr_dbra_bra`: Short code fragment that subtracts 1 from d7, then branches if the last result was negative, then clears the memory at a1 (advancing a1), then loops back while counting down d7, then jumps to another point in the code.
- `frag_move_bsr_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then calls another routine, then returns.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_repeated_structures_via`: Loops 256 times, each iteration calling two subroutines twice and advancing the pointer in a1 by 40 bytes per call pair, with an extra advance of 40 after the fifth pair.
- `copy_word_table_to_destination`: Copies twenty-one consecutive 16-bit values from a fixed memory location starting at offset 588 into consecutive addresses beginning at the pointer in a1, then adjusts the destination pointer backward by 40 bytes and returns.
- `copy_run_length_encoded_bytes`: Reads a signed count byte from the source buffer in a0; if non-negative it negates it to get the repeat count.
- `copy_bytes_with_outer_loop`: Copies a byte from the buffer in a0 to the destination in a2, decrements a counter in d1, and uses dbeq on d2 as an outer loop counter; if the inner counter reaches zero it branches back to an earlier address outside this routine, otherwise it returns.
- `frag_move_rte`: Short code fragment that copies 8192 to the top of the stack, then returns from the exception.
- `initialize_display_and_dma_registers`: Sets INTENA and DMACON to 32767 to enable interrupts and DMA, masks the CIA interrupt request register, clears two global variables, loads a coprocessor instruction list address into COP1LCH, configures DIWSTRT, DIWSTOP, DDFSTRT, and DDFSTOP for display geometry, sets BPLCON0 to 21248 for the display mode, sets BPL1MOD and BPL2MOD to 120, clears BPLCON1 and BPLCON2, and finally writes 34768 to DMACON to start DMA.
- `decode_intro_index_table`: The routine calculates an index from input registers using division and modulo arithmetic, then iterates through a table to accumulate a result while checking global flags.
- `validate_and_load_disk_track_data`: Loops up to five times, clearing three words at negative offsets from a6 each pass, then checks bit 2 of the CIAA_PRA register and branches out if clear.
- `configure_floppy_disk_dma_transfer`: Loops up to five times, checking bit 3 of CIAA_PRA for a drive-ready signal.
- `write_constant_and_compute_checksums`: Loops 11 times, each iteration writing a constant long value into chip memory at an offset from a0, then calls subroutines to compute a checksum over the buffer and perform additional processing with a counter of 40; advances the pointer by 16 bytes and decrements the loop counter each pass.
- `retry_disk_read_with_validation`: Loops up to 10 times calling a disk read routine and checking for completion; on success it validates that the returned word matches a value at offset minus 18 of the structure in a6, checks that two counters are below 11, then decrements one counter, stores it at offset minus 12, computes an offset from 11 minus that counter, and stores the result at offset minus 10.
- `process_frame_disk_operations`: Computes a buffer pointer from a base and a counter multiplied by 1088, then calls a disk read routine with validation.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `extract_high_byte_pair`: Calls another routine to get a 32-bit value from the structure at offset 8 of a5, splits its bytes into the low word, the second byte and the upper word fields in d1 to d3, and sets the condition codes from comparing the upper byte to 255.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `xor_accumulate_and_mask_alternating_bits`: Loops a number of times determined by dividing d1 by 4, XORing each 32-bit value read from the buffer in a0 into an accumulator in d0, then returns the result masked with a fixed address to select only alternating bits.
- `fill_memory_pattern`: Fills a block with an alternating-bit pattern, writing backwards from the end.
- `interleave_bits_from_two_buffers`: Loops 128 times, reading a 32-bit word from each of two source pointers (one at a0 and one at a0 plus 512), masking each with a fixed address to extract alternating bits, shifting the first masked value left by one bit, ORing them together, and storing the interleaved result as a 32-bit word at the destination pointed to by a1.
- `loop_bitwise_mix_with_flag_clearing`: Swaps a0 and a1, computes a loop count from d0 divided by 4 minus 1, then in each iteration calls a routine to clear a flag byte and another routine to mix and store a word derived from the data at a1.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `wait_for_disk_dma_completion`: Starts a timer, checks the disk interrupt bit and timeout result, returns zero or minus one in d0, then clears the interrupt and disk length registers.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_bra`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code.
- `update_table_entry_with_difference`: Reads a word from a global table indexed by a doubled value at offset negative 36 from a6; if that word is negative it calls a helper routine and may exit early.
- `clear_table_entry_on_input`: Tests bit 4 of the CIAA_PRA hardware register; if clear, it calculates an offset from a global variable doubled and clears a word in a table at that offset.
- `write_paddle_direction_to_ciab_port_b`: Calls a routine to build an input byte, checks if the result in d1 is negative; if not, clears bit 2 of the byte.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `mask_input_byte`: Builds a byte from the CIAB port B register, clears one bit selected by a word stored 36 bytes before a6, optionally clears bit 2 when a table entry is odd, and returns that byte combined with the high word of d0 and the low word of d1.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 7167 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `increment_frame_counter_check_team`: Registers all data and address registers on the stack, increments a global byte counter at offset 2a139, then compares two nearby global bytes; if the first is greater than or equal to the second it clears the counter.
- `update_audio_channels_and_sync_players`: Updates four audio channels by calling a channel-update routine for each, then reads a player index from a global variable to compute a team-based offset into a sound table and writes a result to a chip memory location.
- `process_entity_command_and_update`: Processes entity commands by reading command type from offset 2, looking up animation data from a table indexed by team number at offset 18, setting sprite position and DMA control registers, then dispatching subtype handlers for movement types 3, 5, 9, and 11.
- `dispatch_entity_command_subtype`: Calls a setup routine, reads the low nibble of byte 2 of the structure in a6 as a command subtype, and branches to one of several handlers indexed from 0 through 14, storing the position word at offset 16 into offset 6 of the structure in a5 before dispatching.
- `dispatch_entity_command_subtype_2`: Reads the low nibble of byte 2 of the structure in a6 as a command subtype and branches to one of several handlers, including copying word at offset 16 of the a6 structure to offset 6 of the a5 structure, adjusting offset 16 with a mask from a table, clamping it between decimal 113 and 856, or searching a table of 37 words for a matching entry.
- `find_table_entry_and_set_direction`: Searches a table of up to 36 word entries starting at a PC-relative address for the first value greater than the 12-bit field from offset 0 of the structure in a6.
- `update_entity_position_with_bounds`: Reads a displacement byte from offset 23 of the structure in a6 and adds or subtracts it from the position at offset 16 depending on a direction flag at offset 22.
- `process_entity_movement_commands`: A large dispatch routine that reads command bytes from offsets in the structure pointed to by a6.
- `dispatch_entity_command_subtypes`: Calls a setup routine, then reads the low nibble of byte 2 of the structure in a6 as a primary command type and branches to one of several handlers for types 9 through 15.
- `dispatch_entity_subcommands`: A large dispatch routine reading the low nibble of byte at offset 3 in the structure pointed to by a6.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decompress_rnc_packed_block`: Saves registers, parses the packed header at a0, expands the bitstream backwards into the buffer ending 256 bytes past the data, then copies the result over the header and zero-fills the remainder.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_2`: Short code fragment that copies 24702 to a fixed memory address, then returns.
- `read_joystick_one_input`: Reads the JOY1DAT register at custom offset 12, tests individual direction bits and edge transitions via shift-and-XOR to clear corresponding bits in a global byte initialized to 255.
- `read_joystick_zero_input`: Reads the JOY0DAT register at custom offset 10, tests direction bits and edge transitions similarly to the first routine, updating a separate global byte.
- `copy_sixteen_words_from_pointer`: Loops 16 times copying one word at a time from the address in a0 into consecutive words starting at a global variable location, incrementing both the source pointer and destination by 2 each iteration.
- `service_custom_interrupt_handler`: Saves all registers, reads INTENAR and INTREQR from the custom chips, masks with 112 to isolate bits 4-6, and writes the result to INTREQ at offset 156.
- `handle_cia_keyboard_interrupt`: Checks bit 3 of CIAA_ICR for a keyboard interrupt; if set, sets bit 6 of CIAA_CRA to start serial transfer, waits in a loop of 256 iterations, then clears bit 6.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 15 to d7, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_three_data_blocks`: Calls two subroutines sequentially with d7 set to 1 and 4 respectively, each time loading a base address from a global pointer and adding a fixed offset before calling.
- `frag_move_bsr_movea_jsr_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then calls another routine, then returns.
- `frag_add_lea_adda_move_bsr_rts`: Short code fragment that adds d7 to d7, then loads the address of a fixed memory address into a1, then adds d7 to a1, then copies the memory at a1 to d1, then copies the memory at an offset from a1 to d2, then copies 0 to d0, then copies 32768 to d3, then loads the address of a location in the code into a1, then calls another routine, then returns.

### International Soccer (1993)(Zeppelin Platinum).adf bytes 558592-576512 (code never loaded by a reference run)

- `copy_words_to_global_buffer`: Loops 16 times copying one word from the source buffer in a0 into consecutive word entries of a global table, incrementing both pointers by two bytes each iteration.
- `frag_dbra_bclr_move_not_ror_rte`: Short code fragment that loops back while counting down d0, then clears bit 6 of a fixed memory address, then copies a fixed memory address to d0, then inverts d0, then rotates d0 right by 1, then copies d0 to a fixed memory address, then copies 8 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.

### International Soccer (1993)(Zeppelin Platinum).adf bytes 585216-585728 (code never loaded by a reference run)

- `frag_move_addq_bclr_bset_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
