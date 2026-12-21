# Game 6409 (Pinball Fantasies (1992)(21st Century)[cr SP]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06409). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2707040 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 170 of 170 named (0 author symbols), 170 of 170 described (84 by rule, 78 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 485 of 485 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 8704 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3063 of 3063 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 102430 |
| code | 15976 |
| data | 1877464 |
| padding | 2 |
| unused | 711168 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf:bootblock | 1 | 5 | 1 |
| logged disk load from Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf boot-block load | 1 | 1998 | 114 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 103 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 884 | 39 |
| Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf bytes 318976-319488 (code never loaded by a reference run) | 1 | 21 | 1 |
| Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf blocks 35-50 (bytes 17920-26112) (code never loaded by a reference run, load address unknown) | 1 | 52 | 1 |

## Cases handled

- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: custom-format (non-DOS) disk, 1073 non-empty blocks: matched against track-loaded segments
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 2 of 3)[cr SP].adf: custom-format (non-DOS) disk, 1389 non-empty blocks: matched against track-loaded segments
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 3 of 3)[cr SP].adf: custom-format (non-DOS) disk, 1401 non-empty blocks: matched against track-loaded segments
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: the boot block reads 112640 bytes from disk offset 675840 to an address (found statically); recovered as a unit
- runtime segment an address: 35 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 450 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: bytes 318976-319488 look like code no run loaded: recovered position-independently (load address unknown)
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: 2 logged loads cover 113152 bytes of the image
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: 10 track-loaded blocks found in recovered runtime segments and classified through them
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: blocks 11-23 (bytes 5632-12288) hold ASCII text
- Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf blocks 35-50 (bytes 17920-26112) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 216 of 8192 bytes decode)
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: blocks 53-53 (bytes 27136-27648) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.32)
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: blocks 195-617 (bytes 99840-316416) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.17)
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: blocks 624-734 (bytes 319488-376320) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.98)
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: blocks 742-746 (bytes 379904-382464) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.39)
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: blocks 752-856 (bytes 385024-438784) outside the filesystem hold data, not code (opcode density 0.008, entropy 2.74)
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: blocks 978-1020 (bytes 500736-522752) outside the filesystem hold data, not code (opcode density 0.004, entropy 1.91)
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf: blocks 1180-1191 (bytes 604160-610304) hold ASCII text
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 2 of 3)[cr SP].adf: blocks 11-23 (bytes 5632-12288) hold ASCII text
- Pinball Fantasies (1992)(21st Century)[cr SP]/Pinball Fantasies (1992)(21st Century)(Disk 3 of 3)[cr SP].adf: blocks 11-23 (bytes 5632-12288) hold ASCII text
- 1 never-loaded region(s), 8192 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 1484288 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf:bootblock

- `frag_move_jsr_jmp`: Short code fragment that copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf boot-block load

- `frag_lea_move_moveq_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at a0 to d1, then loads 29 into d0, then copies the memory at an offset from a0 to the memory at a0, then adds 4 to a0, then loops back while counting down d0, then copies d1 to the memory at a0, then returns.
- `update_display_and_parse_data`: Checks a global byte for value 25 and a flag bit at offset 22 of the structure in a5, then decrements a countdown word; when it reaches zero and another flag is clear, it writes display control values into offsets 80, 84, 100, 64, 68, and 88 of the structure.
- `fill_display_list_structure`: Checks a flag bit at offset 2 of the structure in a5, sets initial values at offsets 64, 98, and 102, then runs nested loops (21 outer by 8 inner) that read word entries from a table via an index global, compute addresses into a data area, and write them into offsets 68, 76, 80, 84, and 88 of the structure in a5 while rotating a bitmask register.
- `swap_pointer_and_init_table_entries`: Swaps two global pointers, stores the old first pointer into two adjacent globals, then loops 21 times writing a word from a lookup table (indexed by a counter) plus an offset into a structure at offset 84 and setting offset 88 to 3585, incrementing the base by 2 each iteration.
- `initialize_audio_and_input_state`: Sets up audio volume registers and initializes a table of pointers and values.
- `frag_moveq_lea_move_rts`: Short code fragment that loads 0 into d0, then loads the address of a fixed memory address into a0, then copies d0 to the memory at an offset from a0 (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `increment_counter_and_dispatch_audio`: Increments a byte at absolute address a fixed address, compares it against a threshold byte read from PC-relative memory, and clears the counter if the value has reached or exceeded the threshold.
- `update_audio_channel_periods`: Processes four audio channel event structures at fixed memory locations by calling two sub-routines for each, then computes an index from a global byte, looks up a period value from a table of entries spaced 72 bytes apart using a loop that scans until the current period is exceeded or the entry count is exhausted, and writes the resulting period to AUD3PER.
- `process_audio_channel_events`: Processes audio channel event structures pointed to by a6, looking up waveform data from tables indexed by channel type and writing DMA control values to the Custom chip at a fixed address for four channels, then dispatches on the low nibble of offset 2 in the structure to handle sub-events including frequency updates, volume changes, and loop position adjustments.
- `dispatch_flipper_control_events`: Dispatches on the low nibble of offset 2 in the structure in a6 to handle flipper control: type 0 looks up a threshold table for auto-fire position, types 1 and 2 adjust the word at offset 16 by a masked byte from offset 3 with clamping at 113 and 856 respectively, types 3 through 6 and others handle additional control operations.
- `lookup_flipper_threshold_table`: Reads the low 12 bits of the word at offset 0 of the structure in a6, then searches a table indexed by the byte at offset 18 multiplied by 74 for the first entry greater than that value.
- `clamp_position_against_threshold`: Reads a word at offset 24 of the structure in a6 as a threshold; if nonzero, adjusts the word at offset 16 by adding or subtracting the byte at offset 23 depending on a direction flag at offset 22, clamping the result to the threshold and clearing it.
- `process_input_control_events`: Reads a byte from offset 3 of the structure in a6 and dispatches through multiple branches to adjust values at offsets 19, 27, 28, 29, and 32 within that structure.
- `dispatch_input_control_events_2`: Dispatches on the low nibble of offset 2 in the structure in a6 to handle various control operations: reading and writing values at offsets 3, 19, 27, 28, 29, 30, 31, adjusting a word counter at offset 4 with multiplication by 128 or 256, toggling bit 1 of the CIAA_PRA register, and clamping values to bounds such as 64 and 855.
- `dispatch_input_control_events`: Reads a byte from offset 3 of the structure in a6, masks it with 15, and dispatches through multiple branches based on its value.
- `advance_ring_buffer_pointer`: Reads the upper nibble from offset 31 of the structure in a6, adds it to the byte at offset 35, and clears that byte to zero if the result has bit 7 set.
- `probe_chip_memory_and_init_cia`: Probes four chip memory addresses by writing known magic byte patterns and reading them back to detect which memory configurations are present, storing detected base addresses into a list at absolute address 256.
- `initialize_chip_and_clear_state`: Saves registers, sets DMACON to 33296, checks a global byte for value 255 and clears it if set, then calls another routine.
- `frag_lea_add_move_pea_moveq_rts`: Short code fragment that loads the address of a location in the code into a2, then adds d0 to d0, then copies an indexed entry from a2 to d0, then pushes the address of a location in the code onto the stack, then pushes the address of an indexed entry from a2 onto the stack, then loads 0 into d0, then returns.
- `frag_st_movem_unlk_rts`: Short code fragment that sets the memory at an offset from a1 to all ones, then restores saved registers from the stack, then removes the stack frame held in a0, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_tst_beq_bra`: Short code fragment that calls another routine, then tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine (3 times in a row), then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_beq_moveq_rts`: Short code fragment that compares d1 with 0, then branches if the last result was zero, then loads 0 into d0, then returns.
- `divide_and_store_fragment_fields`: Divides d1 by the unsigned word at offset -10 of a0, storing the quotient at offset -8 and the masked remainder at offset -6.
- `frag_move_clr_bsr_moveq_rts`: Short code fragment that copies d4 to the memory at an offset from a0, then clears the memory at an offset from a0, then calls another routine (3 times in a row), then loads 0 into d0, then copies 5 to the memory at an offset from a0, then calls another routine (2 times in a row), then returns.
- `save_registers_and_initialize_state`: Stores registers d1, d2, and d3 into longword fields at offsets -16, -20, and -28 of the structure in a0, then calls two sub-routines.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `divide_store_and_clear_flag_byte`: Stores -1 (byte value) at offset -30 of a0, divides d1 by the unsigned word at offset -10 storing quotient at offset -8 and masked remainder at offset -6, copies d2 to offset 22 of a1, then if d4 exceeds 3 stores it at offset -20 and calls another routine; otherwise falls through to call subhandlers and set the word at offset -12 to 5.
- `frag_move_bsr_moveq_rts`: Short code fragment that copies d4 to the memory at an offset from a0, then calls another routine (3 times in a row), then loads 0 into d0, then copies 5 to the memory at an offset from a0, then calls another routine (2 times in a row), then returns.
- `store_id_and_validate_fragment`: Stores d1 at offset -16 of a0, compares it against the four-byte constants for 'DISK' and 'ROOT', branching to a shared path if either matches.
- `store_value_and_run_subcalls`: Stores the word from d2 into the memory location two bytes before the pointer in a0, then calls another routine and tests the result.
- `check_display_word_and_call`: Tests d0 for nonzero, then reads a 16-bit value at offset negative twelve of the structure in a0; if zero it stores two into a global and calls another routine, otherwise loads a pointer from offset negative twenty-eight of the structure in a0 and copies a word from that pointer back to offset negative twelve.
- `dispatch_display_command_by_type`: Compares d2 against constants 8, 4, and 6 to branch to specialized handlers.
- `frag_move_bsr_rts`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then returns.
- `emit_repeated_display_commands`: Loads a pointer from offset -28 of the structure in a0, stores the value 8 at offset 22 of the structure in a1 and calls another routine twice.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `dispatch_via_jump_table`: Tests d0 for zero, then reads a word from offset -12 of the structure in a0 and compares it to 8; if below 8, it doubles the value as an index into a local jump table and uses pea and jmp to branch to the selected handler, pushing the return address onto the stack.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `process_fragment_display_state`: If the flag at offset -29 of the fragment structure in a0 is set, copies bytes one by one from a source pointer at offset -24 to a destination pointer at offset -28 for a count stored at offset 22 of the state structure in a1, decrementing that count each iteration.
- `frag_bsr_subq_bpl_rts`: Short code fragment that calls another routine (2 times in a row), then subtracts 1 from the memory at an offset from a1, then branches if the last result was not negative, then returns.
- `frag_move_rts`: Short code fragment that copies a2 to the memory at an offset from a0, then returns.
- `frag_moveq_movea_move_subq_bne_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then copies the memory at a2 (advancing a2) to the memory at a3 (advancing a3), then subtracts 1 from the memory at an offset from a1, then branches if the last result was not zero, then copies a2 to the memory at an offset from a0, then returns.
- `scan_chipmem_for_bitmask_pattern`: Scans chip memory starting at address an address for a repeating 16-bit pattern value, reading candidate words through a helper routine that applies a bitmask of a fixed address and shifts to extract interleaved bits.
- `copy_and_convert_chunk_data`: Advances a source pointer by an offset derived from d2, then loops copying 32-bit words from the source through a conversion routine, storing the high word first and then the low word into a destination buffer pointed to by a3, while adjusting two counters at offsets -6 from a0 and +22 from a1.
- `frag_adda_dbra_cmpi_bne_movea_move_move`: Short code fragment that adds 504 to a2, then loops back while counting down d0, then compares the memory at an offset from a0 with 5632, then branches if the last result was not zero, then copies a3 to a2, then copies the memory at an offset from a0 to a3, then copies a location in the code to the memory at an offset from a3, then loads 0 into d0, then returns.
- `frag_subi_moveq_rts`: Short code fragment that subtracts 5632 from the memory at an offset from a1, then loads 0 into d0, then returns.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `compare_memory_blocks`: Saves a2, advances it by 48 bytes, loads two words from memory into d2 and d7, calls another routine, then loops 256 times XORing successive longwords from memory into d6.
- `frag_and_asl_or_rts`: Short code fragment that masks d2 with d5, then masks d7 with d5, then shifts d2 left by 1, then merges d7 into d2, then returns.
- `frag_lsr_subq_moveq_move_eor_dbra_andi`: Short code fragment that shifts d6 right by 1, then subtracts 1 from d6, then loads 0 into d7, then copies the memory at a3 (advancing a3) to d5, then exclusive-ors d5 into d7, then loops back while counting down d6, then masks d7 with an address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 17545 to the memory at an offset from a0, then returns.
- `configure_blitter_display_registers`: Writes a series of values to offsets in the structure pointed to by a5: sets offset 32 to an address, offset 36 to 16384, writes two consecutive words to offset 158, copies a word from offset -4 of the pointer in a0 to offset 126, sets offset 156 to 2, calls another routine, then writes 40832 twice to offset 36.
- `frag_move_subq_bne_moveq_bra`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then loads 2 into d0, then jumps to another point in the code.
- `frag_move_btst_beq_moveq_bsr_rts`: Short code fragment that copies the memory at an offset from a5 to d2, then tests bit 1 of d2, then branches if the last result was zero, then loads 0 into d0, then copies 2 to the memory at an offset from a5, then copies 16384 to the memory at an offset from a5, then copies 1083 to d7, then calls another routine, then returns.
- `frag_btst_beq_bne_move_bsr_bra`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was zero, then tests bit 3 of the memory at an offset from a6, then branches if the last result was not zero, then copies the memory at an offset from a0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_moveq_btst_bne_bra`: Short code fragment that calls another routine, then loads 14 into d7, then calls another routine, then tests bit 3 of the memory at an offset from a6, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_moveq_bsr_rts`: Short code fragment that loads 9 into d0, then calls another routine, then returns.
- `frag_moveq_bra`: Short code fragment that loads 0 into d2, then jumps to another point in the code.
- `poll_hardware_and_loop`: Calls a routine, inverts the low byte of d2, calls another routine, then branches if d2 is zero.
- `frag_bsr_moveq_btst_bne_bra_2`: Short code fragment that calls another routine (3 times in a row), then loads 14 into d7, then calls another routine (2 times in a row), then tests bit 2 of the memory at an offset from a6, then branches if the last result was not zero, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `set_flags_and_poll_register`: Sets bits 2 and 1 of the byte at offset 256 of a6, then enters a loop that tests bit 4 at offset 4097 of a6.
- `frag_move_bsr_clr_st_rts`: Short code fragment that copies 15000 to d7, then calls another routine, then copies the memory at an offset from a0 to d6, then clears an indexed entry from a1, then sets the memory at an offset from a1 to all ones, then returns.
- `frag_move_cmp_beq`: Short code fragment that copies the memory at an offset from a0 to d3, then copies the memory at an offset from a0 to d6, then compares d3 with an indexed entry from a1, then branches if the last result was zero.
- `frag_pea_move_cmp_bhi_bcs_addq_bsr_rts`: Short code fragment that pushes the address of a location in the code onto the stack, then copies the memory at an offset from a0 to d6, then compares d3 with an indexed entry from a1, then branches if the comparison was higher (unsigned), then branches if the carry flag is set, then adds 4 to a7, then copies 15000 to d7, then calls another routine, then returns.
- `frag_move_btst_beq_bclr_bra`: Short code fragment that copies the memory at an offset from a0 to d6, then copies an indexed entry from a1 to d3, then tests bit 0 of d3, then branches if the last result was zero, then clears bit 2 of the memory at an offset from a6, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 2 of the memory at an offset from a6, then jumps to another point in the code.
- `decrement_counter_and_toggle_flag`: Reads a word from offset -2 of the pointer in a0 into d6, tests bit 4 at offset 4097 of the structure in a6; if set, it decrements a byte at index d6 in a table pointed to by a1, then checks bit 0 of that byte and toggles bits 0, 1, and 2 of the byte at offset 256 of the structure in a6 accordingly.
- `frag_bset_move_bsr_st_rts`: Short code fragment that sets bit 2 of the memory at an offset from a6, then copies 2500 to d7, then calls another routine, then sets the memory at an offset from a1 to all ones, then returns.
- `frag_bset_clr_st_rts`: Short code fragment that sets bit 2 of the memory at an offset from a6, then clears an indexed entry from a1, then sets the memory at an offset from a1 to all ones, then returns.
- `increment_counter_and_set_flags`: Reads a word from offset -2 of a0, increments the byte at that index in a table pointed to by a1, and tests bit 0 of the result.
- `frag_bclr_move_bsr_st_rts`: Short code fragment that clears bit 2 of the memory at an offset from a6, then copies 2500 to d7, then calls another routine, then sets the memory at an offset from a1 to all ones, then returns.
- `frag_move_addq_nop_bclr_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then adds 3 to d7, then copies 121 to the memory at an offset from a6, then pauses for one no-operation step (2 times in a row), then clears bit d7 of the memory at an offset from a6, then returns.
- `frag_move_addq_nop_bclr_bset_rts`: Short code fragment that copies the memory at an offset from a0 to d7, then adds 3 to d7, then copies 249 to the memory at an offset from a6, then pauses for one no-operation step (2 times in a row), then clears bit d7 of the memory at an offset from a6, then pauses for one no-operation step (2 times in a row), then sets bit d7 of the memory at an offset from a6, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `write_disk_registers_and_wait`: Writes value 127 to offset 3328 of a6, stores the low and high bytes of d7 into offsets 1024 and 1280 respectively, then writes 129 to offset 3328 and 17 to offset 3584.
- `frag_lea_cmpi_bne_beq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a5, then compares the memory at an offset from a5 with 160, then branches if the last result was not zero, then compares the memory at an offset from a5 with 160, then branches if the last result was zero, then loops back while counting down d7, then returns.
- `search_linked_table_for_match`: Loads two long values from offsets -16 and -20 of a0 into d1 and d2, then walks a table starting at a PC-relative address in a2.
- `frag_st_move_rts`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies the memory at an offset from a2 to the memory at an offset from a0, then returns.
- `search_device_name_table`: Loads a pointer to a table from a PC-relative address into a2, reads a longword at offset -16 of a0 into d1, and compares it against the constants for 'DISK' and 'ROOT'. If neither matches, it loops through the table comparing entries, advancing by 8 bytes each iteration, until a match is found or a zero terminator is reached.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a2, then copies a2 to the memory at an offset from a0, then loads the address of a location in the code into a2, then copies 256 to the memory at an offset from a1, then copies 5 to the memory at an offset from a0, then jumps to another point in the code.
- `compute_scaled_coordinate_values`: Loads a table pointer into a2, reads a word from offset -2 of a0, shifts it left by 2, and stores a computed address onto the stack.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a0 (2 times in a row), then returns.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_moveq_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads 3 into d0, then copies an address to d1, then copies the memory at an offset from a0 to d2, then calls another routine, then restores saved registers from the stack, then returns.
- `set_bits_conditionally`: Sets a byte at offset 51 of a1 to 1, then performs three sequential steps where it calls another routine with d6 set to 4, 5, and 6 respectively, increments a word at offset -2 of a0 after each call, and conditionally sets bits 1, 2, or 3 of the byte at offset 51 of a1 when the returned value in d1 equals -1.
- `poll_sixteen_input_bits`: Calls two subroutines, then loops 16 times using d2 as counter.
- `frag_addq_andi_move_btst_beq_rts`: Short code fragment that adds 1 to the memory at an offset from a0, then masks the memory at an offset from a0 with 3, then copies the memory at an offset from a0 to d2, then tests bit d2 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `reset_event_and_jump_forward`: Stores zero bytes at offsets 52 and 53 of the structure in a1, loads a long from offset -20 of a0 into d1, saves a0 on the stack, temporarily points a0 to a local address where it writes -3 as a sentinel, restores a0, clears the word at offset -2 of a0, and branches forward into another routine's code.
- `process_ball_event_and_update_slot`: Reads a 16-bit event index from offset -2 of a0, clears the corresponding bit in the status byte at offset 52 of the structure in a1, and zeroes the longword entry at offset 4 plus four times the index.
- `clear_ball_flag_and_reset_slot`: Calls several sub-routines including one with counter 14, then tests bit 2 of the flags byte at offset 4097 in a6; if clear, it reads a word from offset -2 of the pointer in a0 into d3, clears that bit position in the status byte at offset 52 of the structure in a1, shifts d3 left by 2 and zeroes the longword at offset 4 plus that index in the table in a1, then branches to another routine.
- `validate_and_store_root_pointer`: Reads a 16-bit index from the caller's stack, tests the corresponding bit in a status byte at offset 53 of the structure in a1, and branches away if set or if a lookup routine returns a value that does not match the longword at offset 4 plus four times the index.
- `frag_movem_move_moveq_bsr_rts`: Short code fragment that restores saved registers from the stack, then copies d1 to the memory at an offset from a1, then loads 10 into d0, then calls another routine, then returns.
- `frag_move_moveq_lea_movea_bsr_bra`: Short code fragment that copies d2 to the memory at an offset from a0, then loads 0 into d3, then copies a0 to the stack, then loads the address of a location in the code into a0, then copies an address to the memory at a0, then copies the top of the stack to a0, then calls another routine, then jumps to another point in the code.
- `run_looping_update_cycle`: Calls several subroutines in sequence, compares a word at offset -2 of a0 against d2, and on match tests a global byte for sign, calls another routine with a constant, increments the global byte, and conditionally branches.
- `frag_bsr_moveq_btst_bne_bra_3`: Short code fragment that calls another routine (3 times in a row), then loads 7 into d7, then calls another routine (2 times in a row), then tests bit 2 of the memory at an offset from a6, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies the memory at an offset from a0 to d0, then returns.
- `setup_pointers_and_call_handler`: Calls a routine, saves all data and address registers, loads a long from offset 30 of a1, and if negative clears bit 31 and adds the value at offset 42 to form a pointer in a2.
- `initialize_decompression_context`: Calls a helper routine, saves registers d0-d7 and a0-a6 on the stack, then loads pointers from a structure in a1 to set up source, destination, and parameter registers for a subsequent call to another routine at offset 39c6.
- `decompress_lz_record_block`: Reads a length byte from the source stream pointed to by a0, optionally calls a helper routine to obtain additional data, then stores the record size at offset 46 of the structure in a1.
- `dispatch_to_handler_address`: Pushes its own address on the stack, pops two pointers from a4 into a2 and a3, then checks if a2 equals 65535.
- `frag_addq_movea_adda_jmp`: Short code fragment that adds 4 to a7, then copies the top of the stack to a2, then adds the memory at an offset from a1 to a2, then copies a2 to a3, then adds the memory at an offset from a1 to a3, then jumps to the address in a6.
- `initialize_bit_mask_and_load_data`: Sets d6 to 3, d7 to 7, copies a3 into a2, initializes d5 to 1, then loads a long from offset -4 of a0 into d1.
- `copy_variable_length_records_2`: Calls a helper that may set carry to signal an error exit.
- `frag_lsr_beq_rts`: Short code fragment that shifts d5 right by 1, then branches if the last result was zero, then returns.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_beq_roxl_dbra_rts`: Short code fragment that loads 0 into d1, then shifts d5 right by 1, then branches if the last result was zero, then rotates d1 left through the extend flag by 1, then loops back while counting down d0, then returns.
- `frag_move_roxr_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `copy_variable_length_records`: Calls helper subroutines to read bytes from a table indexed by d1, compares d1 against d6 and d7 as loop bounds.
- `frag_bsr_move_addq_dbra_cmpa_bcs_lea_rt`: Short code fragment that calls another routine, then copies d1 to d3, then adds 1 to d2, then copies an indexed entry from a3 to the memory just below a3 (moving a3 down), then loops back while counting down d2, then compares a2 with a3, then branches if the carry flag is set, then loads the address of a location in the code into a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one word at a time, using a dbra loop counter, and returns.
- `handle_custom_interrupt_request`: Reads the interrupt request register and tests a global flag to decide which of two identical code paths to take.
- `frag_tst_beq_clr_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `frag_jsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `process_cia_keyboard_interrupt`: Checks whether the CIA-A serial port interrupt is pending and enabled; if so, reads the keyboard data from the serial data register into a global variable, disables further interrupts by setting bit 6 of the control register, clears the serial data register, calls another routine three times, re-enables interrupts, and acknowledges the CIA interrupt.
- `frag_moveq_move_beq_not_lsr_bcc_rts`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then branches if the last result was zero, then inverts d0, then shifts d0 right by 1, then branches if the carry flag is clear, then returns.
- `frag_move_cmpi_beq_rts`: Short code fragment that copies 1 to a fixed memory address, then compares d0 with 64, then branches if the last result was zero, then compares d0 with 80, then branches if the last result was zero, then compares d0 with 81, then branches if the last result was zero, then compares d0 with 95, then branches if the last result was zero, then returns.
- `frag_move_rts_5`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_6`: Short code fragment that copies an address to a fixed memory address, then copies 512 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies an address to a fixed memory address, then copies 560 to a fixed memory address, then returns.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_move_cmp_beq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the last result was zero, then returns.
- `compare_masked_coordinate_values`: Reads a word from offset 2 of the structure in a0 into d1 and a word from the pointer in a1 into d2, then masks both with 3840 and compares the results.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (sub.w, moveq, adda.w) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `initialize_audio_channel_table`: Clamps d0 to 64 if greater, stores it at offset 388 of the structure in a4, and clears bytes at offsets 389 and 390.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `initialize_audio_channel_records`: Stores per-channel values 1, 2, 4, and 8 as words at offsets 226, 272, 318, and 364 of a4, then stores the addresses of four hardware audio register blocks (a fixed address through a fixed address) at offsets 220, 266, 312, and 358.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a4 (2 times in a row), then returns.
- `frag_lea_tst_beq_bne_move_bra`: Short code fragment that loads the address of a location in the code into a4, then tests d1, then branches if the last result was zero, then tests the memory at an offset from a4, then branches if the last result was not zero, then copies the memory at an offset from a4 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_cmp_bcs_move_jsr_rts`: Short code fragment that compares d2 with the memory at an offset from a4, then branches if the carry flag is set, then copies d2 to the memory at an offset from a4, then copies d1 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4, then calls another routine, then returns.
- `frag_move_clr_jsr_rts`: Short code fragment that copies d2 to the memory at an offset from a4, then clears the memory at an offset from a4, then copies d0 to the memory at an offset from a4 (2 times in a row), then calls another routine, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a4, then copies d0 to the memory at an offset from a4, then copies d1 to the memory at an offset from a4, then returns.
- `update_dma_pattern_event`: Calculates an offset into a table based on the value in d3 multiplied by 46, stores a shifted value from d0 into a global variable, and clears a word at offset 192 of the structure in a4.
- `frag_lea_tst_bne_nop_rts`: Short code fragment that loads the address of a location in the code into a4, then tests the memory at an offset from a4, then branches if the last result was not zero, then pauses for one no-operation step, then returns.
- `tick_music_channel_state`: Checks a flag at offset 395 of a global state block in a4 and returns immediately if set; otherwise saves registers, increments a tick counter at offset 381, wraps it to zero when it reaches the value at offset 380, then calls a subhandler to process four music channels and write period, sample pointer, and length values into Amiga audio DMA registers for channels 0 through 3.
- `process_music_channel_tick`: Processes four music channels by calling a subhandler for each, then reads a command byte from the event stream at offset 168 of the state structure; if the high bit is clear it resets playback counters and selects a new pattern from a table at offset 160, loading four channel definitions into the hardware audio registers.
- `parse_and_activate_audio_channel`: Parses a three-byte command stream from the buffer in a0 into a channel structure pointed to by a6, decoding period, sample pointer, length, and control flags, then looks up instrument data from a table at an absolute address and populates the structure fields.
- `slide_byte_toward_target`: When a step-size byte at offset 389 of the structure in a4 is nonzero, moves the current byte at offset 388 toward a target byte at offset 390 by adding or subtracting the step size.
- `scale_volume_by_channel_level`: Reads a channel level byte from offset 388 of the structure in a4 and stores it as a word at offset 194.
- `dispatch_audio_subhandler_by_nibble`: Calls a subroutine, then reads a word at offset 2 of a6 masked to 16 bits; if zero it branches away.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `copy_position_word_to_output`: Copies the 16-bit word at offset 16 of the structure in a6 to offset 6 of the structure in a5 and returns.
- `lookup_table_entry_compare_position`: Uses a byte at offset 28 of the structure in a6 as an index into a table via a global base address, reads a word from that table (adjusting by minus two if bit 3 is set and the index is nonzero), and stores it at offset 34.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `advance_position_and_find_table_entry`: If a pending target word at offset 34 is nonzero, adds or subtracts a speed byte at offset 33 from the position word at offset 16 depending on a direction flag at offset 32, clamping to the target and clearing it when reached.
- `merge_nibbles_and_compute_offset`: Reads a byte at offset 3 of a6 and if nonzero merges its low nibble into the low nibble of the byte at offset 36 and its high nibble into the high nibble, storing the result back.
- `calculate_scaled_offset`: Extracts bits from bytes at offsets 37 and 40 of the structure in a6 to compute a scaled offset value using a lookup table or direct arithmetic, multiplies it by the low nibble of offset 36 divided by 128, adds or subtracts the result from the position word at offset 16 based on the sign bit of offset 37, and stores the final value at offset 6 of the structure in a5.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `compute_flippers_force_value`: Computes a force value for a flipper by combining nibbles from a control byte at offset 3 of the structure in a6 into offset 38, then reads a scaled difference from a lookup table indexed by bits from offsets 39 and 40.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `compute_scaled_difference_value`: Reads a byte from the table at a3 indexed by d0 into d2, multiplies it by the low nibble of the byte at offset 38 of a6, and shifts right by 6.
- `clamp_difference_value`: Subtracts a second value in d2 from the value in d0, clamps the result between zero and 64, and stores it as a word at offset 8 of the structure in a5.
- `adjust_level_and_handle_commands`: Copies the word at offset 16 of the structure in a6 to offset 6 of the output structure, then adjusts a level byte at offset 29 by adding or subtracting nibbles from offset 3, clamping between zero and 64.
- `dispatch_channel_command_byte`: Reads the low nibble of a command byte at offset 2 of the structure in a6 and dispatches to one of several handlers: type 9 performs pitch ramping on a channel frequency word, types 11 through 15 set or clear volume, pan, and sound-effect parameters in a shared state structure via a secondary jump table on the high nibble, and an unhandled type copies a position word to an output structure.
- `dispatch_low_nibble_command`: Reads the byte at offset 3 of the structure in a6, masks it to its low nibble, and dispatches through multiple branches based on that value.
- `advance_wave_table_pointer`: Adds a table value selected by the high nibble of a parameter byte at offset 41 to a per-channel counter at offset 45.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bchg.b) and then falls through into the code that follows, with no return of its own.

### Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf bytes 318976-319488 (code never loaded by a reference run)

- `program_audio_dma_channels`: When the zero flag is set and a modulo check against a global byte passes, writes a word from offset 30 of the structure in a6 to the DMACON register, programs two audio DMA channels by writing length and address pairs from offsets 4/8 and 10/14 into a work area pointed to by a5, calls an external routine twice between each channel setup, then re-enables DMA by setting bit 15 in DMACON before the final pair of calls.

### Pinball Fantasies (1992)(21st Century)(Disk 1 of 3)[cr SP].adf blocks 35-50 (bytes 17920-26112) (code never loaded by a reference run, load address unknown)

- `copy_word_block_forward`: Copies a block of words from the source buffer in a0 to the destination buffer in a1, advancing both pointers by one word per iteration.
