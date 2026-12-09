# Game 2780 (AztecChallenge v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02780). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (522901 top-level bytes in 24 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 19 of 19 units identical (bytes and relocations), 121 raw-word lines |
| Functions named and described | pass, 582 of 582 named (0 author symbols), 582 of 582 described (452 by rule, 107 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3907 of 3912 (99.87%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5325 of 5408 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 10923 |
| code | 20732 |
| data | 491152 |
| padding | 94 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 856 | 66 |
| AztecChallenge | 1 | 187 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 337 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 682 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 398 | 336 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 52 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 155 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 151 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 628 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 336 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 37 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 319 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 294 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 45 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 237 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 555 | 33 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 114 | 1 |

## Cases handled

- AztecChallenge_v1.0/AztecChallenge_v1.0.hdf: hard-disk image (AmigaDOS OFS, 512 blocks): its filesystem parses and all 5 files in it are byte-identical to the extracted tree AztecChallenge_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 292 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 470 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 186 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- AztecChallenge_v1.0/AztecChallenge_v1.0.hdf: 137 executed PCs whose RAM was overwritten before any snapshot match its bytes 146528-146992: recovered as a unit run at an address
- AztecChallenge_v1.0/AztecChallenge_v1.0.hdf: 6 executed PCs whose RAM was overwritten before any snapshot match its bytes 192160-192592: recovered as a unit run at an address
- AztecChallenge_v1.0/AztecChallenge_v1.0.hdf: 6 executed PCs whose RAM was overwritten before any snapshot match its bytes 192528-192640: recovered as a unit run at an address
- 2117 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 10 first-run image unit(s) in 1 version group(s); 3822 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- AztecChallenge_v1.0/AztecChallenge_v1.0_hdf/AztecChallenge/data/AztecChallenge: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `open_dos_load_and_run`: Opens a library by name from a global pointer, then calls its function at offset 8 with a filename string and a flag of 1, passing the saved library base as an additional argument.
- `frag_movea_adda_move_bsr_jmp`: Short code fragment that copies a location in the code to a4, then adds an address to a4, then copies a4 to the memory at an offset from a5 (2 times in a row), then adds an address to a4, then calls frag_move_addi_rts, then jumps to the address in a5.
- `frag_movea_jmp`: Short code fragment that copies an address to a3, then jumps to the address in a5.
- `frag_move_andi_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 65423, then returns.
- `frag_move_addq_rts`: Short code fragment that copies the top of the stack to a fixed memory address, then adds 2 to a7, then returns.
- `push_return_address_and_set_a3`: Makes room on the stack, moves the saved return address and a3 into the new slots, loads a3 with the address of the code at 3196, sets d0 to zero and d1 to a2, then returns.
- `set_bit1_in_a1_offset_e`: Pops the return address into d1, pushes the address of the code at 3196, pushes d1 back, sets bit 1 of the byte at offset 14 from a1, and returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a6, then copies d0 to the memory at a6, then loads the address of a fixed memory address into a6, then returns.
- `frag_move_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_cmpi_beq_rts`: Short code fragment that loads 4 into d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then loads 1 into d0, then returns.
- `init_two_minus2_words_and_pointer_fields`: Writes minus two as a longword at a3, advances a3, stores the new a3 into fields of a4 and a2, writes minus two again, clears a word at a4 offset 386, skips the return address and returns.
- `copy_node_offsets_to_a3_fields`: Reads two pointers from offsets four and eight of the structure at a1; if non-null, copies the longword at offset four of each pointed node into offsets 50 and 54 of a3, then pops the return address.
- `clear_three_longwords_before_a3`: Advances a3 by twelve bytes, then writes the longword value minus one three times at descending addresses using dbra, clearing three longwords, and returns.
- `compute_scaled_time_into_a2_offset`: Loads a pointer from pc-relative memory, multiplies its first longword by 1440, adds the second, scales by 60, adds the third divided by 50, stores the result at offset 198 of a2 and restores registers.
- `evaluate_state_and_set_action_code`: Reads an index byte from offset 67 of the structure in a3 and clears the action byte at offset 31 of the structure in a1.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `frag_move_addi_rts_3`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `toggle_flag_and_increment_counter`: Reads a bit index from offset 67 of the structure in a3, clears that bit in a global byte at a PC-relative address, and if the cleared bit was previously set it sets bit 1 of the byte at offset 40 of a3.
- `frag_movem_andi_lea_movea_jsr_move_bset`: Short code fragment that saves registers on the stack, then masks d0 with 3, then loads the address of a location in the code into a0, then copies a fixed memory address to a6, then calls another routine, then copies d1 to an indexed entry from a0, then sets bit d0 of the memory at a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_bra`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a3, then copies a3 to the memory at an offset from a3, then loads the address of a location in the code into a3, then copies a3 to d1, then returns.
- `open_expansion_library`: The routine allocates memory, opens the expansion.library, and sets up message structures by calling library functions and manipulating global variables.
- `frag_lea_jsr_movea_jmp`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `initialize_dos_library`: Opens the dos.library and sets up a message port for system communication, then waits for and processes incoming messages.
- `frag_bsr_move_lsr_bne_bra`: Short code fragment that calls initialize_dos_library, then copies d7 to d0, then calls another routine, then copies d7 to d1, then copies the memory at an offset from a4 to d2, then calls another routine, then shifts d0 right by 2, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_move_moveq_bra`: Short code fragment that calls initialize_dos_library, then copies d7 to d0, then calls another routine, then loads 255 into d0, then jumps to another point in the code.
- `open_dos_library_and_reply`: Calls three helper subroutines to build a path string, then calls a function at offset 88 of a structure in a2 with the resulting pointer.
- `frag_bsr_movea_move_moveq_tst_bne_bra`: Short code fragment that calls initialize_dos_library, then copies d7 to a0, then copies the memory at an offset from a0 to d1, then loads 0 into d0, then loads 254 into d2, then calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `copy_disk_message_and_dispatch`: Calls a helper to obtain a pointer in d7, then calls another helper that returns a result in a0.
- `print_message_via_library`: Calls a library routine through offset 78 of the dispatch table in a2 with a zero long word on the stack and the value in d7 as argument, then copies bytes one at a time from a local message table into memory starting at eight bytes past the address in d7, continuing until a zero byte is copied.
- `frag_bsr_movea_jsr_lea_bra`: Short code fragment that calls initialize_dos_library, then copies d7 to a0, then calls another routine, then copies d7 to a1, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `build_dos_open_packet_in_buffer`: Copies d7 into a0 as a write pointer, then stores a sequence of zero longwords followed by the decimal constants 82, 1757, 879, 512, and the ASCII string 'DOS\0' into consecutive longwords at that address.
- `extract_directory_from_path_string`: Calls a helper and checks for zero; if nonzero it reads a pointer at offset 4 of the structure in d7 and scans forward counting characters until a null byte.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then loads 0 into d1, then jumps to another point in the code.
- `fill_disk_read_buffer`: Fills a disk read buffer by copying bytes from the current file position, using a 10000-byte circular pre-read buffer as source when available, and calls the DOS dispatch function at offset 76 of the IOStdReq structure to perform actual disk reads when more data is needed.
- `copy_bytes_into_ring_buffer`: Advances a global counter at offset 20 of a structure pointed to by a4, updates a high-water mark at offset 148, then copies bytes from a source buffer (pointer in d5) into a ring buffer allocated via an indirect call through a6 with size 10000.
- `frag_move_movea_jsr_bra`: Short code fragment that copies d6 to d0, then copies d7 to d1, then copies the memory at an offset from a0 to a0, then copies d5 to a1, then calls initialize_dos_library, then copies the memory at an offset from a4 to d0, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 254 into d2, then jumps to another point in the code.
- `open_file_and_store_handle`: Sets d2 to -1 and calls a helper to open a file, then calls another helper with the file info in d7, then calls a third routine (the allocate-and-initialize entry) with the same pointer.
- `open_file_via_dos`: Calls three helper routines to build a file path, then if the result is nonzero copies it into a buffer and calls an OpenSysResource-style function through a library offset.
- `free_file_entry_buffers_2`: Loads a pointer from offset 20 of the structure in a4, reads a size at offset 256 and returns if zero.
- `frag_movea_move_beq_bmi_add_bra`: Short code fragment that copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to d2, then copies the memory at an offset from a4 to d1, then branches if the last result was zero, then branches if the last result was negative, then adds the memory at an offset from a0 to d2, then jumps to another point in the code.
- `frag_add_cmp_bhi_move_bra`: Short code fragment that adds the memory at an offset from a0 to d2, then compares d2 with the memory at an offset from a0, then branches if the comparison was higher (unsigned), then copies the memory at an offset from a0 to d0, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_moveq_not_bra`: Short code fragment that loads 255 into d0, then loads 36 into d1, then inverts d1, then jumps to another point in the code.
- `frag_move_lsl_rts`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_2`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_3`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `shift_string_left_and_store_length`: Copies bytes from a0 forward one position until a zero byte, then writes the byte count into the slot before the shifted string and returns.
- `allocate_and_populate_file_entry`: Calls a helper to obtain a file path string, then allocates 264 bytes of memory via an OS library call at offset -198 in the base register.
- `free_file_entry_buffers`: Frees memory associated with a file entry structure pointed to by d0, then frees the structure itself if it is valid.
- `allocate_and_concatenate_path_strings`: Counts the length of a null-terminated string from a pointer stored at offset 4 of the structure in d0, then scans a second string (length-prefixed byte in d1) backwards for a colon character to split it into two parts.
- `verify_file_path_against_patterns`: Calls a comparison helper routine twice to check two file path strings against expected patterns stored at PC-relative addresses.
- `frag_move_cmpm_bne_tst_movea_rts`: Short code fragment that copies a0 to the stack, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `wait_for_vpos_bit_low_then_high`: Polls bit zero of the custom chip register at offset five until it reads low, then polls again until it reads high, then returns.

### AztecChallenge

- `frag_jsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `decode_and_process_data`: Decodes data through multiple conditional branches, performs arithmetic operations, handles loops with decrementing counters, and manages memory addressing for data processing.
- `load_and_shift_data`: Loads data from memory, performs bit operations, stores results to a register, and executes a return instruction.
- `process_bit_data`: Processes bit manipulation operations including shifts, conditional branches, subroutine calls, and loop control for data handling.
- `enable_interrupts_and_copy`: Enables interrupts by setting bit 15 of a hardware register, then copies data from one memory location to another using address pointers and performs a conditional jump based on a comparison between two address pointers.
- `frag_move_lea_cmpi_bcs_lsr_subq_bne_jmp`: Short code fragment that copies a0 to d0, then loads the address of a fixed memory address into a1, then compares d0 with 78848, then branches if the carry flag is set, then shifts d7 right by 1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d7, then branches if the last result was not zero, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_amiga_custom_chip_registers`: Reads DMACONR, INTENAR, and INTREQR into global variables at offsets 1526, 1528, and 1530, then disables all DMA and interrupts by writing 32767 to DMACON, INTENA, and INTREQ.
- `init_state_and_wait_input`: Stores several constants into global variables at offsets 152, 158, 164, 160, and 420 with associated word values, sets a pointer and clears a word in the structure at a6+132 and a6+138.
- `frag_move_cmpi_bhi_bsr_addq_rts`: Short code fragment that copies a location in the code to d0, then compares d0 with 256, then branches if the comparison was higher (unsigned), then calls another routine, then adds 8 to a fixed memory address, then returns.
- `frag_move_beq_bsr_subq_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then calls another routine, then subtracts 8 from a fixed memory address, then returns.
- `scale_color_component_table_entries`: Loops 6 times reading 16-bit color component values from a source table and scaling each of the three nibble fields (bits 0-3, 4-7, and 8-11) by multiplying with a scale factor in d0 using fixed-point arithmetic (multiply then shift right by 8), writing the scaled results into a destination table at 4-byte stride.
- `update_transformed_vertex_buffer`: Swaps two global pointers, applies a 3D rotation matrix to 180 vertices stored in a table at offset 2048 using fixed-point arithmetic, and then projects them onto a bitmap buffer by setting individual bits based on the calculated screen coordinates.
- `decode_keyboard_scan_codes`: Reads the CIAA keyboard serial data register, toggles the CIAA control register to strobe and reset the keyboard interface, then restores it.
- `update_sprite_animation_frame`: Waits until bit 6 of the byte at offset 2 of the structure in a6 is clear, then initializes several fields of that structure including two longword pointers and a word value of 534.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_clr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then returns.
- `parse_module_header_tables`: Calls a helper to reset custom chip registers, clears several global variables, then checks whether a module header at offset 26 of a data block matches the identifier 'V54' and version byte 51.
- `update_sprite_positions_and_dma`: Updates four sprite entries by advancing their positions, calculating vertical offsets based on a divisor if present, and assigning sound channels via a subroutine.
- `process_entity_command_bytes`: Loops over four entity slots, reading command bytes from a data table indexed by level and entity number.
- `initialize_object_from_template`: Reads an object type index from offset 3 of the structure in a2, looks up a template entry (stride 24 bytes) in a global table, and populates the output buffer at a1 with a graphics pointer, dimensions, and animation parameters.
- `frag_lea_ext_asl_move_rts`: Short code fragment that loads the address of a location in the code into a4, then sign-extends d4, then shifts d4 left by 1, then copies an indexed entry from a4 to the memory at an offset from a1, then copies an indexed entry from a4 to the memory at a0, then returns.
- `process_sprite_animation_channels_2`: Loops four times over a table of 36-byte entries starting at a PC-relative address, checking byte 27 of each entry.
- `process_sprite_animation_channels`: Processes multiple animation channels indexed by a sprite slot computed from offset 3 of the state structure in a2 shifted left by 5.
- `unavailable_routine_data`: No disassembly or pseudo-code was provided for this routine; it occupies 16 instructions in the runtime segment and its address is taken as a data reference.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_20`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_21`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_23`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_24`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_25`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_26`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_27`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_28`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_29`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_30`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_31`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_32`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_33`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_34`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_35`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_36`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_37`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_38`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_39`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_40`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_41`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_42`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_43`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_44`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_45`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_46`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_47`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_48`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_49`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_50`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_51`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_52`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_53`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_54`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_55`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_56`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_57`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_58`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_59`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_60`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_61`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_62`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_63`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_64`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_65`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_66`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_67`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_68`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_69`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_70`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_71`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_72`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_73`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_74`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_75`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_76`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_77`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_78`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_79`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_80`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_81`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_82`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_83`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_84`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_85`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_86`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_87`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_88`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_89`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_90`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_91`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_92`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_93`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_94`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_95`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_96`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_97`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_98`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_99`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_100`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_101`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_102`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_103`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_104`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_105`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_106`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_107`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_108`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_109`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_110`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_111`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_112`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_113`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_114`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_115`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_116`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_117`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_118`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_119`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_120`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_121`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_122`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_123`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_124`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_125`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_126`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_127`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_128`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_129`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_42`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_43`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_44`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_45`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_46`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_47`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_48`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_49`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_50`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_51`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_52`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_53`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_54`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_55`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_56`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_57`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_58`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_59`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_60`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_61`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_62`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_63`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_64`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_65`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_66`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_67`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_68`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_69`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_70`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_71`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_72`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_73`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_74`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_75`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_76`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_77`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_78`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_79`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_80`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_81`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_82`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_83`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_84`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_85`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_86`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_87`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_88`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_89`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_90`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_91`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_92`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_93`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_94`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_95`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_96`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_97`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_98`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_99`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_100`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_101`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_102`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_103`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_104`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_130`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_105`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_106`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_107`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_108`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_109`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_ori_andi_jmp`: Short code fragment that merges 196 into d7, then masks an indexed entry from a6 with 0, then jumps to another point in the code.
- `jump_vector_entry_110`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_111`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_112`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_113`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_114`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_115`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_116`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_117`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_118`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_119`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_120`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_121`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_122`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_123`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_124`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_125`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_126`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_127`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_128`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_129`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_130`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_131`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_132`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_133`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_134`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_135`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_136`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_137`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_138`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_139`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_140`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_141`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_142`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_131`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_143`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_144`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_145`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_146`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_147`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_148`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_149`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_150`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_151`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_152`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_153`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_154`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_155`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_156`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_157`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_158`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_159`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_160`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_161`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_162`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_163`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_164`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_165`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_166`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_167`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_168`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_169`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_170`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_171`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_172`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_173`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_moveq_bra_3`: Short code fragment that loads 237 into d0, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 238 into d0, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 239 into d0, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 240 into d0, then jumps to another point in the code.
- `frag_moveq_bra_8`: Short code fragment that loads 241 into d0, then jumps to another point in the code.
- `frag_moveq_bra_9`: Short code fragment that loads 242 into d0, then jumps to another point in the code.
- `frag_moveq_bra_10`: Short code fragment that loads 243 into d0, then jumps to another point in the code.
- `frag_moveq_bra_11`: Short code fragment that loads 244 into d0, then jumps to another point in the code.
- `frag_moveq_bra_12`: Short code fragment that loads 113 into d0, then jumps to another point in the code.
- `frag_moveq_bra_13`: Short code fragment that loads 109 into d0, then jumps to another point in the code.
- `frag_moveq_bra_14`: Short code fragment that loads 245 into d0, then jumps to another point in the code.
- `frag_moveq_bra_15`: Short code fragment that loads 246 into d0, then jumps to another point in the code.
- `increment_a6_offset_20_and_return_a6`: Executes a no-operation, branches past the following instructions, then increments the word at offset 32 of a6, moves a6 into d0 and returns.
- `decrement_word_at_offset`: The routine decrements a 16-bit value located at a fixed positive offset from a base pointer register and then returns a zero value.
- `jump_vector_entry_174`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_175`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_176`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_177`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `dispatch_jump_table_entries`: Begins with an indirect jump through a long-word pointer at a fixed absolute address, then contains five identical sequences each of which subtracts 8 from the stack pointer, pushes a different fixed memory address onto the stack, and branches to a shared continuation point.
- `frag_subq_pea_bra`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_move_lea_rts`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code, then copies a5 to the memory at an offset from a7, then loads the address of a location in the code into a5, then copies a5 to the memory at an offset from a7, then loads the address of a location in the code into a5, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `jump_vector_entry_178`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_rendering_data`: Processes rendering data through multiple conditional branches, performs bit operations, and manages memory copying with various offset calculations.
- `shift_and_store`: Reads a long word from a pointer, extracts its low byte, stores it as a word in another location, shifts the long word right by one bit, and returns.
- `process_bit_data_2`: Processes binary data through bit shifting and conditional operations while managing a loop counter and calling other routines for additional processing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_and_shift_word_2`: Loads a long word from a pointer, extracts its low byte, stores it as a word at another location, then shifts the original long word right by one bit.
- `load_and_shift_word`: Loads a long word from a pointer, extracts its low byte, stores it as a word at another location, then shifts the original long word right by one bit and returns.
- `copy_word_data`: Copies a 16-bit value from a source address to a destination address and increments both pointers by two bytes.
- `frag_move_cmp_bne_moveq_beq`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then compares d0 with d7, then branches if the last result was not zero, then loads 0 into d1, then copies the memory at a1 (advancing a1) to d1, then branches if the last result was zero, then copies the memory at a1 (advancing a1) to d0.
- `frag_addq_move_dbra_cmpa_blt_jmp`: Short code fragment that adds 1 to d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then copies d0 to the memory at a5, then copies d0 to the memory at a0 (advancing a0), then compares a1 with a2, then branches if the comparison was less, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_byte_sequence`: Processes a sequence of bytes by comparing them with a fixed value, copying bytes to a destination buffer when conditions are met, and updating pointers until reaching a specific memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_lea_move_dbra_rts`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then copies 138 to d0, then copies the memory at a0 (advancing a0) to the memory at an offset from a0, then loops back while counting down d0, then returns.
- `update_audio_channel`: Updates audio channel parameters by reading from a table, performing bit operations on values, and writing modified data to audio hardware registers while clearing certain flags.
- `update_audio_dma`: Updates audio DMA settings by modifying hardware registers and clearing a global variable, then returns.
- `update_audio_register`: Reads a value from a global variable at offset 12 and writes it to the AUD0LCH hardware register, then returns.
- `parse_and_store_input`: Parses input bytes, performs bitwise operations, and stores results in memory locations based on parsed values while updating game state variables.
- `initialize_rendering_data`: Initializes rendering data structures by clearing memory locations, copying values from lookup tables based on index calculations, and setting up various parameters for display processing.
- `update_audio_channels`: Updates audio channel registers by copying data from tables and incrementing pointers in a loop that runs three times, then returns.
- `update_animation_state`: Manages animation state by decrementing counters, reading from lookup tables to update frame data, performing arithmetic operations on coordinates, and handling conditional state transitions based on comparison results.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_system`: Initializes display-related hardware registers including DMA control, interrupt enable, and custom chip settings while reading joystick status from a hardware register.
- `frag_beq_cmpi_bra`: Short code fragment that branches if the last result was zero, then compares a fixed memory address with 82, then branches if the last result was zero, then compares a fixed memory address with 64, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies 9 to a fixed memory address (2 times in a row), then copies 40 to d7.
- `frag_move_bsr_dbra_rts_bra`: Short code fragment that copies 44 to d0, then calls another routine, then copies 60 to d0, then calls another routine, then loops back while counting down d7, then returns, then calls another routine, then jumps to another point in the code.
- `increment_counter`: Increments a word-sized counter located at a fixed memory address and checks if it equals 400, then sets another memory location to 15 if the condition is met.
- `update_joystick_status`: Reads the current joystick and fire button status from a hardware register, stores it in a global variable, and updates a game state counter.
- `update_game_state`: Updates various game state variables based on a counter value stored at a fixed address, performing conditional operations and setting specific values in memory depending on comparison results.
- `load_and_process_data_2`: Loads a value from a global variable at offset 44, stores it in a register, then calls another routine twice with this value to process data and update memory locations accordingly.
- `frag_bsr_move_bra`: Short code fragment that calls another routine (2 times in a row), then copies 2 to a fixed memory address, then calls another routine (6 times in a row), then jumps to another point in the code.
- `load_and_process_data`: Loads a value from a global variable at offset 44, stores it in a register, then calls another routine twice with this value.
- `frag_move_bsr`: Short code fragment that copies 44 to d0, then calls another routine (2 times in a row).
- `frag_move_tst_bne_clr_rts`: Short code fragment that copies 255 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `frag_tst_beq_add_ori_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then adds d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then merges 0 into d0, then returns.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `handle_sprite_animation`: Manages sprite animation states by checking conditions and updating memory locations related to sprite rendering, with multiple conditional branches based on internal counters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_rendering_2`: Initializes rendering parameters by setting up memory locations with specific values and performing comparisons against fixed addresses to determine rendering state.
- `initialize_rendering`: Initializes rendering parameters by setting up memory locations with specific values and performing comparisons against fixed addresses to determine rendering behavior.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_display_buffer`: Updates display buffer contents by copying data from one memory location to another, with conditional logic that depends on the value of a counter stored at a fixed address.
- `frag_lea_move_lsl_movea_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `validate_game_input`: Validates game input by comparing values against fixed addresses and performing bit tests on a register, returning early if conditions are not met.
- `frag_cmpi_beq_rts`: Short code fragment that compares a fixed memory address with 31, then branches if the last result was zero, then returns.
- `manage_collision_detection_2`: Manages collision detection logic by performing arithmetic operations on coordinates and testing bits in the results to determine collision status, updating memory locations based on comparison outcomes.
- `manage_collision_detection`: Manages collision detection logic by performing arithmetic operations on coordinates and testing bits in the results to determine collision states.
- `frag_lea_bsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine (2 times in a row), then copies an address to a fixed memory address, then copies 150 to a fixed memory address, then copies 9 to a fixed memory address, then returns.
- `frag_move_cmpi_beq_bne_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 1, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was not zero, then calls another routine (2 times in a row), then returns.
- `process_audio_data`: Processes audio data by reading from memory locations and updating buffer pointers, with conditional logic that depends on bit tests and counter values.
- `frag_lea_movem_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies several registers to or from memory, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `calculate_coordinates`: Calculates coordinate values by performing arithmetic operations on register contents and testing specific bits in the results to determine final coordinate states.
- `initialize_game_state`: Clears a word-sized global variable at offset an address, compares it with value 2, and branches to label if equal.
- `update_position_2`: Tests word at offset 6 of a0, branches to label if zero, then performs position updates and memory operations based on the test results.
- `update_position`: Tests word at offset 6 of a0, branches to label if zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_game_state`: Sets up game state by loading addresses into registers, calling routines with specific parameters, storing fixed values in memory locations, and updating various game configuration variables.
- `frag_bsr_move_lsl_lea_movea_jmp`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `frag_rts_addi_bra_move_movea_cmpi_bhi_a`: Short code fragment that returns, then adds 17 to a fixed memory address, then jumps to another point in the code, then copies 5 to a fixed memory address, then copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then compares a fixed memory address with 192, then branches if the comparison was higher (unsigned), then adds 1 to a fixed memory address, then returns.
- `frag_move_cmpi_bhi_addq_rts`: Short code fragment that copies 6 to a fixed memory address, then compares a fixed memory address with 238, then branches if the comparison was higher (unsigned), then adds 4 to a fixed memory address, then returns.
- `update_display_parameters_2`: Updates display-related parameters based on comparison results, modifies values in memory locations, and handles conditional branching for different display modes.
- `update_display_parameters`: Updates display-related parameters based on comparison results, modifies values in memory locations, and handles conditional branching for different display states.
- `decrement_and_copy`: Decrements a word value at a fixed memory location and copies bytes from a buffer to two different memory locations, then updates the buffer pointer and calls another routine.
- `frag_move_lsl_lea_movea_jmp`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `validate_coordinates`: Compares global variable with value 2, branches to label if less or equal.
- `check_game_mode`: Compares global word with value 174, branches if less.
- `frag_sub_addi_btst_bne_cmpi_bhi_bra_rts`: Short code fragment that subtracts d0 from d1, then adds 10 to d1, then tests bit 15 of d1, then branches if the last result was not zero, then compares d1 with 20, then branches if the comparison was higher (unsigned), then jumps to another point in the code, then returns.
- `frag_cmpi_bne_lea_move_bsr`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then loads the address of a fixed memory address into a5, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then calls another routine, then copies a fixed memory address to d1, then calls another routine, then copies a fixed memory address to d1.
- `frag_move_sub_addi_btst_bne_cmpi_bhi_br`: Short code fragment that copies d1 to d2, then subtracts d0 from d1, then adds 10 to d1, then tests bit 15 of d1, then branches if the last result was not zero, then compares d1 with 20, then branches if the comparison was higher (unsigned), then copies d2 to a fixed memory address, then jumps to another point in the code, then returns.
- `dispatch_input_handler`: Compares a value with 7, checks another condition, and uses a table lookup to jump to a specific handler based on input state.
- `process_input_buffer`: Loads address from memory into a0, compares word at that location with -1, branches to label if not equal.
- `frag_bsr_clr_move_bra`: Short code fragment that calls another routine, then clears a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies 62 to d5, then jumps to another point in the code.
- `frag_bsr_move_bra_2`: Short code fragment that calls another routine, then copies 1 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies 65 to d5, then jumps to another point in the code.
- `frag_move_bsr_lea_bra`: Short code fragment that copies 2 to a fixed memory address, then calls another routine, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `setup_rendering_data`: Sets global word to 3, calls another routine, loads address from memory into a1, clears word at offset 17750, loads address from memory into a0, sets loop counter to 2, copies words from a1 to a0 with offset, increments a0 by 12, decrements loop counter and branches if not zero.
- `frag_move_bra_3`: Short code fragment that copies 62 to d5, then copies 61 to d6, then jumps to another point in the code.
- `manage_object_list`: Sets d5 to 65 and d6 to 66, tests word at offset 17284, branches to label if zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_cmpi_bne_ori_move_rts`: Short code fragment that copies a fixed memory address to a0, then compares the memory at a0 with 65535, then branches if the last result was not zero, then merges 0 into d0, then compares the memory at a0 (advancing a0) with 51, then branches if the last result was not zero, then copies a0 to a fixed memory address, then returns.
- `update_frame_counter`: Loads address from memory into a0, increments word at that location, compares result with value 25, branches to label if not equal.
- `increment_frame_counter`: Loads address from memory into a0, increments word at that location, compares result with value 25, branches to label if not equal.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_adda_tst_bne_suba_move_rts`: Short code fragment that copies a fixed memory address to a0, then adds 7 to a0, then tests the memory at a0, then branches if the last result was not zero, then subtracts 21 from a0, then copies a0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_rendering_loop`: Sets global word to 1, loads address into memory, clears word at offset 2, loads address from memory into a0, loads address from offset 12 of a0 into a1, tests word at offset 17632, branches if not zero.
- `check_condition_and_copy`: Tests a word value at a specific memory location and branches based on its comparison with the value two, then performs memory operations including copying data from one address to another and updating pointers.
- `initialize_data_block`: Initializes a data block by setting up pointers and performing conditional operations based on a word value in memory before returning.
- `frag_cmpi_bne_ori_clr_rts`: Short code fragment that compares a fixed memory address with 25, then branches if the last result was not zero, then merges 0 into d0 (4 times in a row), then clears a fixed memory address, then returns.
- `set_interrupt_flags`: Sets interrupt request flags in hardware registers and performs bit manipulation operations on a global variable before returning.
- `frag_andi_lsl_move_cmp_bne_rts`: Short code fragment that masks d0 with 65535, then shifts d0 left by 8, then copies the memory at an offset from a6 to d1, then masks d1 with an address, then compares d0 with d1, then branches if the last result was not zero, then returns.
- `frag_move_ori_not_ror_andi_rts`: Short code fragment that copies a fixed memory address to d0, then merges 64 into a fixed memory address, then inverts d0, then rotates d0 right by 1, then masks a fixed memory address with 191, then copies d0 to a fixed memory address, then returns.
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one longword at a time, using a dbra loop counter, and returns.
- `copy_and_process_data`: Copies memory blocks between different addresses, processes data using a subroutine, and updates several memory locations with values from a specific address before returning.
- `set_multiple_bits`: Sets multiple bits in a byte variable based on conditions derived from comparisons and bit tests of various data values, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies 7 to d2, then calls another routine, then copies d4 to a fixed memory address, then returns.
- `frag_lea_bsr_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then copies d5 to a fixed memory address, then returns.
- `compute_and_set_flags`: Computes differences between byte values, performs bit tests, and sets specific bits in a word variable based on the results before returning.
- `generate_checksum_bits`: Performs bitwise operations including shifts, exclusive ORs, and bit tests on word values to generate a checksum result stored in a word variable before returning.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `load_and_process_table_data`: Loads data from a table using an index, processes it through another routine, and copies specific word values to memory locations before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_bra_4`: Short code fragment that copies an address to d0, then jumps to another point in the code.
- `frag_move_lea_moveq_bra`: Short code fragment that copies an address to d0, then copies 320 to d1, then loads the address of a fixed memory address into a0, then loads 2 into d7, then jumps to another point in the code.
- `fill_memory_with_pattern`: Fills memory locations with a pattern of words by copying data from a source address to multiple destinations using a loop counter before returning.
- `frag_move_lea_bra`: Short code fragment that copies an address to d0, then loads the address of a fixed memory address into a0, then copies 8000 to d1, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then copies 11616 to d1, then jumps to another point in the code.
- `frag_move_lea_bra_2`: Short code fragment that copies 65494 to a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_move_lea_moveq_dbra_rts`: Short code fragment that copies 6 to a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 7 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `copy_and_clear_data_blocks`: Clears and copies data between memory blocks, performs multiple memory operations including clearing specific locations and copying longword values from one block to another before returning.
- `decrement_counter`: Decrements a word value at a memory location and returns immediately if the value was zero, otherwise continues execution.
- `load_and_clear_memory`: Loads a fixed memory address into a0, copies the value 8 into d7, then clears the memory at a0 while advancing the pointer, and finally calls another routine to update game coordinates.
- `frag_move_dbra_adda_bra`: Short code fragment that copies 87 to d7, then copies 6 to d6, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then copies the memory at an offset from a0 to the memory at an offset from a1, then loops back while counting down d6, then adds 34 to a1, then loops back while counting down d7, then jumps to another point in the code.
- `process_buffer_data`: Processes data from a buffer by performing division and multiplication operations to calculate addresses, then copies bytes from one location to another using calculated offsets.
- `update_position_loop`: Updates position values in a loop structure that iterates a specific number of times, modifying coordinates based on input data and performing arithmetic operations.
- `initialize_variables`: Initializes several variables with fixed values and performs basic arithmetic operations to prepare for subsequent processing steps.
- `read_joystick_status`: Reads joystick input status from a hardware register and stores the result in a global variable, then calls another routine to process the data.
- `handle_joystick_input`: Reads joystick or mouse fire button status from a hardware register and processes input data using a lookup table.
- `load_and_copy_data`: Loads a fixed memory address into a0, copies the value an address to d0, then copies the value 11616 to d1, and finally jumps to another routine.
- `copy_and_convert_numbers`: Converts two word values to string representations and copies the resulting data to specific memory locations.
- `convert_number_to_string`: Converts a number into a string representation by performing division and modulo operations, storing the result in memory with specific formatting.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 5 to d7, then jumps to another point in the code.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 8 to d7, then clears the memory at a0 (advancing a0) (2 times in a row), then copies 23 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 47 to d7, then copies an address to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `copy_and_modify_data`: Copies data between memory locations while modifying values based on indexed access to another table, with conditional branching based on comparison results.
- `frag_lea_clr_move_mulu_adda_bra`: Short code fragment that loads the address of a fixed memory address into a3, then clears d0, then copies a fixed memory address to d0, then multiplies d0 by 12 (unsigned), then adds d0 to a3, then copies an address to a fixed memory address, then jumps to another point in the code.
- `update_game_coordinates`: Performs arithmetic operations on coordinate data, stores results in multiple memory locations, and updates DMA registers with calculated values.
- `update_dma_registers`: Loads register values from memory, calls other routines to update DMA configuration, and stores updated values back to specific memory locations.
- `frag_add_bsr_move_rts`: Short code fragment that adds d0 to d3, then adds d0 to d4, then calls another routine, then copies d3 to the memory at an offset from a6, then copies d4 to the memory at an offset from a6, then copies 1348 to the memory at an offset from a6, then returns.
- `calculate_and_store_coordinates`: Performs arithmetic calculations on coordinate data, stores results in multiple memory locations, and calls other routines to handle additional processing steps.
- `frag_add_addi_bsr_move_rts`: Short code fragment that adds d0 to d3, then adds 168 to d5, then calls another routine, then copies d3 to the memory at an offset from a6, then copies d5 to the memory at an offset from a6, then copies d6 to the memory at an offset from a6, then copies d3 to the memory at an offset from a6, then copies 1348 to the memory at an offset from a6, then returns.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6 (3 times in a row), then copies 15 to the memory at an offset from a6, then copies 65535 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then returns.
- `configure_audio_dma`: Sets up audio DMA channels by writing specific values to audio control registers and enabling DMA functionality through bit manipulation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_block`: Copies a block of data from one memory location to another using a byte counter and loop, then stores the final byte value in a global variable and writes it to a memory address.
