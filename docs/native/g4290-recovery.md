# Game 4290 (LordsOfChaos v1.0 1568): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04290). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2026736 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 267 of 267 named (0 author symbols), 267 of 267 described (147 by rule, 108 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 724 of 724 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3214 of 3214 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 408027 |
| code | 11426 |
| data | 1606871 |
| padding | 412 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 164 | 18 |
| disk.1:bootblock | 1 | 157 | 11 |
| logged disk load from disk.1 | 1 | 2868 | 225 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 13 |

## Cases handled

- LordsOfChaos_v1.0_1568/LordsOfChaos_v1.0_1568_hdf/LordsOfChaos/disk.1: custom-format (non-DOS) disk, 1698 non-empty blocks: matched against track-loaded segments
- LordsOfChaos_v1.0_1568/LordsOfChaos_v1.0_1568.hdf: hard-disk image (AmigaDOS OFS, 2176 blocks): its filesystem parses and all 5 files in it are byte-identical to the extracted tree LordsOfChaos_v1.0_1568_hdf, which is recovered file by file; no block outside the filesystem holds data
- 1 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- LordsOfChaos_v1.0_1568/LordsOfChaos_v1.0_1568_hdf/LordsOfChaos/disk.1: 1 logged loads cover 418336 bytes of the image
- LordsOfChaos_v1.0_1568/LordsOfChaos_v1.0_1568_hdf/LordsOfChaos/disk.1: blocks 1191-1759 (bytes 609792-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.73)
- 1 packed track region(s), 189952 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `patch_trap_vectors_and_jump`: Saves the incoming address register into a global pointer, calls a graphics library function at offset 40 with chip memory parameters, then patches several trap and exception vectors in low memory with NOP (opcode 20083), RTS (20085), and JSR instructions pointing to two local subroutines, and finally jumps to the patched vector at address 4096.
- `call_graphics_library_function`: Saves all registers, multiplies d2 by 512 into d0, sets d2 to 1, loads a library base from a global pointer into a2, and calls the function at offset 40 of that base.
- `patch_trap_handler_vectors`: Calls a subroutine via an absolute address, then writes opcode words (20217 or 20153) followed by the addresses of several handler routines into pairs of global memory locations at fixed offsets.
- `frag_move_andi_movea_movem_swap_rts`: Short code fragment that copies a0 to d1, then masks d1 with an address, then copies d1 to a0, then copies several registers to or from memory, then swaps the halves of d1, then returns.
- `frag_movem_move_andi_movea_rts`: Short code fragment that saves registers on the stack, then copies a0 to d1, then masks d1 with an address, then copies d1 to a0, then restores saved registers from the stack, then copies the memory at a0 (advancing a0) to the memory at a1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then returns.
- `frag_movea_jsr_rts`: Short code fragment that copies a location in the code to a2, then calls another routine, then returns.
- `frag_movea_jsr_rts_2`: Short code fragment that copies a location in the code to a2, then calls another routine, then returns.
- `frag_movea_jsr_rts_3`: Short code fragment that copies a location in the code to a2, then calls another routine, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `load_file_then_process_result`: Saves all registers, loads a directory path string address into a0, saves registers again, and calls a routine to open or load the file.
- `load_file_with_directory_path`: Saves all registers, loads a data structure address into a0, calls a helper routine, and stores d3 as a word at offset 2 of that structure.
- `load_file_with_server_path`: Saves all registers, loads a data structure address into a0, calls a helper routine, and stores d3 as a word at offset 2 of that structure.
- `conditionally_load_file_by_identifier`: Saves all registers and loads a directory path address into a0.
- `frag_movem_lea_bsr_move_movea_moveq_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then copies d3 to the memory at an offset from a0, then copies d0 to a1, then copies d1 to d0, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `frag_move_lsr_bsr_mulu_rts`: Short code fragment that copies d2 to d4, then shifts d2 right by 4, then calls another routine, then copies d2 to d3, then multiplies d3 by 256 (unsigned), then copies d4 to d2, then calls another routine, then copies d2 to d3, then returns.
- `frag_and_addi_cmpi_bcs_addq_rts`: Short code fragment that masks d2 with 15, then adds 48 to d2, then compares d2 with 58, then branches if the carry flag is set, then adds 7 to d2, then returns.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### disk.1:bootblock

- `initialize_boot_sequence`: Performs an I/O operation, calls another routine, sets up an I/O request with specific parameters, calls another routine twice, configures hardware registers, stores a routine address in a global variable, and executes a trap.
- `store_vectors_and_copy_table`: Calls three routines to store values, then copies a table of 18 words from a source location to a buffer at offset 7d000.
- `frag_lea_movea_move_dbra_jmp_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a5 to a2, then copies 2431 to d0, then copies the memory at a2 (advancing a2) to the memory at a0 (advancing a0), then loops back while counting down d0, then jumps to another point in the code, then copies 3840 to a fixed memory address, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `write_fat_marker_by_flag`: Writes one of two four-character text markers, FAT0 or FAT1, into a memory location, choosing FAT1 when a flag bit of a global value is set.
- `frag_movem_movea_lea_move_moveq`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a fixed memory address to a2, then loads the address of a location in the code into a1, then copies a1 to a fixed memory address (2 times in a row), then copies a7 to a1, then loads 0 into d0, then loads 0 into d1.
- `frag_movea_move_movem_swap_rts`: Short code fragment that copies a1 to a7, then copies a0 to a fixed memory address, then copies a2 to a fixed memory address, then restores saved registers from the stack, then swaps the halves of d0, then copies 17232 to d0, then swaps the halves of d0, then copies d0 to the memory at an offset from a5, then returns.
- `detect_refresh_rate_hz`: Resets the CIA-A and CIA-B port and timer registers, then reads a counter from two timer bytes and returns 50 or 60 depending on whether it is below a threshold.
- `wait_until_status_byte_clear`: Loops reading a status byte at a fixed offset from a base register until its top bit is clear, then returns minus one.
- `populate_data_structure`: Clears 171 bytes starting at a5, writes two four-character constants to offset 12, calls another routine twice to fill offsets 16 and 20, then enters a loop that writes a four-character constant and two values into a table for up to seven iterations.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (movea.l, movea.l) and then falls through into the code that follows, with no return of its own.
- `traverse_linked_list`: Checks if a pointer in a0 is null or if a specific bit in a word at offset 14 of the structure is set, otherwise it follows a pointer to the next node.

### logged disk load from disk.1

- `read_hardware_port_and_set_bit`: Reads a word from the hardware address in a3 into d4, sets the bit selected by d1 in the byte at a1, then reads another word from offset 28672 of the same hardware base into d4 and returns.
- `install_custom_trap_handler`: Loads the address of the next instruction after itself into a0, writes that address to the supervisor vector table at absolute address 132, and executes a supervisor call trap.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `initialize_chip_and_interrupts`: Sets up Amiga custom chip registers including blitter dimensions, COP1LC copper list pointer, DMA control, interrupt enables and disables, disk-related CIAA/CIAB parallel register values, and chip memory configuration at addresses in chip RAM.
- `frag_clr_move_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then returns.
- `initialize_game_and_cop`: Sets supervisor mode, installs a custom stack pointer, calls a routine to get a count and loops that many times calling another subroutine, then clears a global word and calls the subroutine again.
- `clamp_coordinate_globals_to_range`: Reads a global word value and if it is negative sets it to zero, then clamps it to a maximum of 319.
- `frag_lea_move_add_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d3, then adds d3 to d3, then copies a fixed memory address to d1, then jumps to another point in the code.
- `read_joystick_and_fire_buttons`: Reads the JOY0DAT register from chip memory and the CIAA_PRA register, then sets all bits in a global byte at a fixed address.
- `frag_bsr_rte`: Short code fragment that calls another routine, then returns from the exception.
- `handle_cia_timer_interrupt`: Saves all registers, reads the CIAA Interrupt Control Register, writes 8 to the custom INTREQ register to clear a pending interrupt, and ORs the CIA status into a global byte.
- `frag_movem_move_or_bclr_beq_bsr`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies 8192 to a fixed memory address, then merges d0 into a fixed memory address, then clears bit 0 of a fixed memory address, then branches if the last result was zero, then calls another routine.
- `frag_lea_bclr_beq_st_bsr_movem_rte`: Short code fragment that loads the address of a fixed memory address into a1, then clears bit 1 of a fixed memory address, then branches if the last result was zero, then sets a fixed memory address to all ones, then clears bit 2 of a fixed memory address, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `handle_vblank_interrupt_request`: Saves all registers, reads the INTREQR register and masks it with 5 into INTREQ. If bit 2 is set it increments a global counter and calls five subroutines; otherwise it stores POTGOR into a global variable and increments another counter.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_st_tst_bmi_move_rts`: Short code fragment that sets d0 to all ones, then tests a fixed memory address, then branches if the last result was negative, then copies a fixed memory address to d0, then sets a fixed memory address to all ones, then tests d0, then returns.
- `generate_sprite_data_from_tables`: Calls an initialization routine, then loops 16 times over a source index stored in a global variable.
- `copy_words_from_two_tables`: Stores the pointer from a0 into a global variable, then loops 16 times copying words from a table at offset 5C99E to the buffer in a0, advancing both pointers by 4 bytes each iteration.
- `frag_move_bra`: Short code fragment that copies an address to a fixed memory address, then jumps to another point in the code.
- `build_and_copy_sprite_word_table`: Stores a fixed table address into a global pointer, calls an initialization routine, then loops 16 times extracting nibble values via a subroutine call and storing each result as a word (advancing by 4 bytes) into the buffer at the global pointer.
- `fill_table_and_set_cop1`: Writes the 16-bit value from d0 into sixteen consecutive word entries of a table pointed to by a global pointer, then writes a combined byte and word value through the pointer in a1.
- `frag_addi_rol_move_rts`: Short code fragment that adds 44 to d0, then adds 44 to d1, then rotates d0 left by 8, then rotates d1 left by 8, then copies 1 to d0, then copies 1 to d1, then copies d0 to the memory at a0, then copies d1 to the memory at a1, then returns.
- `compute_scaled_difference`: Masks d4 with d3, subtracts d5 from the result, and branches on sign.
- `frag_swap_or_rts`: Short code fragment that swaps the halves of d3, then merges d4 into d3, then swaps the halves of d3, then returns.
- `frag_lea_movea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then loads 7 into d7, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_lea_movea_moveq_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then loads 15 into d7, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_clr_tst_beq_rts_2`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `fill_sprite_entries_from_source_data`: Stores a code address into a global variable, saves a0 in a6, calls an initialization routine, then loops 16 times reading words from the source data via a6 and calling a nibble-extraction subroutine.
- `generate_sprite_data_from_tables_2`: Loops 16 times, each iteration processing 32 entries from one table and 8 entries from another via a word-extraction subroutine, storing results into two output buffers, then calls a finalization routine before restoring the saved pointer.
- `convert_hex_digits_to_packed_nibbles`: Extracts three 4-bit fields from a 16-bit value in d0 by masking with 3840, 240, and 15.
- `frag_move_bra_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then jumps to another point in the code.
- `build_sprite_word_table`: Stores a fixed table address into a global pointer, saves the current sprite pointer, then loops sixteen times calling an initialization routine and within each iteration loops sixteen times extracting nibble values from word entries and storing results at four-byte intervals in the table.
- `frag_move_add_bcs_eori_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0, then branches if the carry flag is set, then exclusive-ors an address into d0, then adds a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_muls_addi_add_rts`: Short code fragment that copies a fixed memory address to d0, then multiplies d0 by 13849 (signed), then adds 23861 to d0, then adds a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_add_bcs_eori_rts_2`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0, then branches if the carry flag is set, then exclusive-ors an address into d0, then copies d0 to a fixed memory address, then returns.
- `install_exception_handler_on_stack`: Checks a global flag byte; if already set, returns immediately.
- `install_exception_handler_vector`: Reads the supervisor stack pointer from absolute address 132 into d7, pushes a0 onto the stack, loads the address of a handler routine into a0, writes it to absolute address 132 (the exception vector), pops a0 back, copies the stack pointer into d6, and executes a trap instruction.
- `frag_move_st_rts`: Short code fragment that copies d7 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `copy_stack_frame_and_search`: Computes the size of the current stack frame by subtracting a7 from d6 and stores it in a global variable.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 9000 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `start_timer_if_not_active`: Checks two global flags; if the first is zero and the second is also zero, it raises the interrupt priority to 7, calls a timer-writing subroutine with d1 set to 10, sets the second flag to 255, clears a third global variable, and restores the status register.
- `stop_or_restart_timer`: Checks two global flags; if the first is zero it returns.
- `write_cia_b_word_registers`: Keeps the top two bits of one CIA-B control byte while setting bit three, sets a global to 129, and writes the low and high bytes of a data register into two adjacent byte registers.
- `frag_tst_beq_move_movem_moveq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies the status register to the stack, then copies 9984 to the status register, then saves registers on the stack, then loads 1 into d1, then calls another routine, then restores saved registers from the stack, then copies the top of the stack to the status register, then returns.
- `frag_tst_beq_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 32769 to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_movem_lea_addq_addi`: Short code fragment that calls another routine, then saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then adds 2 to a0, then adds 16 to d0, then loads the address of a fixed memory address into a1.
- `update_sprite_position_and_bounds`: Compares a new pointer at offset 12 of the structure in a1 with the old one; if different, calls a cleanup subroutine.
- `build_bitmapped_entry_and_store`: Copies three words from the source in a1 into a table at offset 5BA02, then computes four bytes from d0 (offset by 128) and d1 (offset by 44) using shifts, rotates, and OR operations, storing them into the buffer pointed to by a0.
- `clear_active_flags_on_three_structures`: Loads the address of three consecutive global structures (each 22 bytes apart) into a0.
- `initialize_two_entry_table`: Clears the byte at offset 20 of the structure in a0, then reads a long from offset 4 and a pointer from offset 16.
- `blit_four_rows_to_screen`: Sets up the Amiga blitter to copy four rows of data: it configures BLTCON0, BLTCON1, BLTAMOD, and BLTDMOD registers, sets the source pointer from a0 and destination pointers derived from a field at offset 4 of a1.
- `frag_movem_moveq_lea_move_addq_dbra_rts`: Short code fragment that saves registers on the stack, then loads 15 into d0, then loads the address of a fixed memory address into a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then adds 2 to a0, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `reset_clock_and_interrupts`: Saves d0 and a6, then writes 128 to the CIA-B control register B at offset 3840 of the Kickstart ROM area, clears four time-of-day registers (offsets 2560, 2304, 2048, 3840), repeats the clear pass, sets the CIA-B interrupt control register to 132, clears a global word variable, and restores d0 and a6 before returning.
- `pulse_ciab_and_dispatch_handler`: Toggles bit 7 of the CIAB port register at offset 3840 off then on, clearing three byte fields at offsets 2560, 2304, and 2048 in between.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `initialize_audio_channels_and_dma`: Raises the interrupt mask to level 4, saves registers, calls a setup subroutine, and stores the returned pointer.
- `frag_movem_lea_clr_move_sf_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a5, then clears the memory at an offset from a5 (4 times in a row), then copies 15 to the memory at an offset from a5, then clears a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_bsr_tst_bne_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_sf_addq_cmp_blt_clr_bsr_rts`: Short code fragment that copies d0 to the stack, then clears a fixed memory address, then adds 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less, then clears a fixed memory address, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_st_bsr_move_rts`: Short code fragment that sets a fixed memory address to all ones, then calls another routine, then copies the top of the stack to d0, then returns.
- `initialize_audio_channels`: Computes an audio channel index from two global bytes, then sets up three or four audio channel descriptors by calling a descriptor initialization routine and a command dispatch routine for each, writing to hardware registers at offsets 0 through 15 of the audio DMA base.
- `enable_dma_when_idle`: Reads a global byte masked to its low 4 bits and checks whether it equals 15; if not, or if another global byte is zero, it reads a global word, sets bit 15, and writes the result to the DMACON register to enable DMA channels.
- `update_four_audio_channels`: After calling another routine and checking two guard flags, copies long-word and word values from four PC-relative data tables into the AUD0 through AUD3 length/period hardware registers at offsets a fixed address through a fixed address.
- `initialize_audio_channel_descriptor`: Loads a 4-byte entry from a table indexed by d1 into a6, then extracts a command type from the high nibbles of bytes at offsets 0 and 2 of the structure.
- `start_audio_playback_from_descriptor`: Adds d3 to a longword at offset 4 of the structure in a6 and stores the result at offset 10.
- `copy_audio_params_to_registers`: Copies a word from offset 0 of the structure in a6 to offset 16 masked with 4095, writes the word at offset 20 to DMACON, clears byte 27, then copies a long-word from offset 4 and two words from offsets 8 and 16 into the hardware register block pointed to by a5.
- `frag_move_andi_sf_cmp_beq_bge_st_rts`: Short code fragment that copies the memory at a6 to d2, then masks d2 with 4095, then copies d2 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then compares d2 with d0, then branches if the last result was zero, then branches if the comparison was greater or equal, then sets the memory at an offset from a6 to all ones, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `dispatch_low_nibble_command`: Reads byte 2 of the structure in a6, masks it with 15, and branches to one of five handlers based on whether the value is 14, 13, 11, 12, or 15; returns immediately if none match.
- `frag_tst_bne_bclr_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then returns.
- `frag_bset_rts`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_st_rts_2`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_move_subq_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_moveq_move_cmpi_ble_cmp_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then compares d0 with 64, then branches if the comparison was less or equal, then loads 64 into d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then copies a fixed memory address to d0, then copies d0 to the memory at an offset from a6, then returns.
- `frag_move_andi_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 31, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `configure_audio_channel_periods`: Saves registers, then for each of three audio channels loads a descriptor pointer into a6 and the corresponding AUD0LCH/AUD1LCH/AUD2LCH register address into a5, calls a subroutine to compute a period value, and stores it at offset 6 of the hardware register block.
- `frag_move_cmp_bge_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with the memory at an offset from a6, then branches if the comparison was greater or equal, then copies d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `dispatch_unit_command_type`: Reads the command type from the low nibble of the word at offset 2 of the structure in a6, first checking that the full 12-bit field is nonzero, then branches to one of six sub-handlers (types 0 through 4 and 10) based on that type.
- `frag_moveq_move_beq_cmpi_lsr_bra`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then copies a location in the code to d0, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then loads 0 into d2, then copies the memory at an offset from a6 to d2, then shifts d2 right by 4, then jumps to another point in the code.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d2, then copies the memory at an offset from a6 to d2, then masks d2 with 15, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then returns.
- `search_table_for_value`: Iterates through a table of words to find the first entry that is less than or equal to a value from a structure, returning that entry's value.
- `lookup_table_entry_by_nibble`: Reads a byte from a PC-relative table indexed by a global offset, then uses it to select a mode from another lookup table.
- `frag_moveq_move_andi_bra_2`: Short code fragment that loads 0 into d2, then copies the memory at an offset from a6 to d2, then masks d2 with 15, then jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then returns.
- `search_table_for_value_2`: Iterates through a table of words to find the first entry that is less than or equal to a value from a structure, returning that entry's value.
- `adjust_position_with_clamping`: If byte 3 of the structure in a6 is nonzero, copies it to offset 23 and clears byte 3.
- `frag_sub_move_cmp_blt_clr_rts`: Short code fragment that subtracts d0 from the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the comparison was less, then copies the memory at an offset from a6 to the memory at an offset from a6, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then returns.
- `calculate_and_adjust_value`: Copies byte 3 of the structure in a6 to offset 26 if nonzero, then computes a product by looking up a byte from a table indexed by bits of offset 27, multiplying it by the low nibble of offset 26, and shifting right by 6.
- `increment_and_clamp_counter`: Reads byte 3 of the structure in a6, shifts right by 4 to extract the high nibble, and if nonzero adds it to the word at offset 18.
- `frag_moveq_move_andi_sub_bpl_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at an offset from a6, then branches if the last result was not negative, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then returns.
- `clamp_and_modify_value`: Subtracts byte 3 of the structure in a6 from the word at offset 16, then checks whether the low 12 bits are below 113.
- `clamp_position_value`: Adds a signed byte from offset 3 of the structure in a6 to the word at offset 16, then checks whether the lower 12 bits exceed 856; if so it clamps those bits to 856 while preserving the upper 4 bits, and returns the resulting 12-bit value.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `advance_sprite_frame`: Advances a sprite animation frame counter (masked to 1-3), resets it to zero with a shifted value stored into a word, and calls a sub-routine up to three times with different mode values and pointer pairs selected by the current frame.
- `frag_addq_move_cmp_blt_sf_bra`: Short code fragment that adds 1 to the memory at a0, then copies the memory at a0 to d0, then compares d0 with a fixed memory address, then branches if the comparison was less, then clears the memory at a0, then jumps to another point in the code.
- `frag_move_bset_bra`: Short code fragment that copies a fixed memory address to d0, then sets bit d0 of a fixed memory address, then jumps to another point in the code.
- `configure_audio_channel_by_mode`: Checks a global mode word against values 1, 2, and 3; for each match it clears specific bits in a global bitmask, loads a channel descriptor pointer and audio command table address, then calls two subroutines to set up the audio channel.
- `frag_tst_beq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `update_audio_channel_registers`: Tests three bits of a global flags byte and, for each clear bit, loads the audio channel length from a data table into the corresponding AUDxLCH hardware register, calls another routine to process it, then increments a per-channel pointer by 16 and calls a third routine.
- `check_frame_counter_wrap`: Tests whether the lower 10 bits of the word at a5 are zero; if so it clears that word, increments a global byte counter masked to 0–127, compares it against a limit read from a pointer at offset 950 of a global structure, and clears the counter to zero when they match.
- `initialize_audio_descriptor_entry`: Loads a 4-byte descriptor entry from a table indexed by d1 into a6, extracts a command type from the high nibbles of bytes at offsets 0 and 2.
- `update_sprite_display_list_entry`: Computes a new position by adding a global offset to the structure's field at offset 4, stores it at offset 10, copies a word from an indexed table into offset 14, then checks whether the low 12 bits of the word at offset 0 are nonzero and whether the direction nibble equals 3; if both conditions hold it calls another routine to copy the sprite data to the hardware display list.
- `copy_sprite_to_hardware_list`: Copies the word at offset 0 of the structure in a6 into offset 16 masked to 12 bits, writes the word at offset 20 to the DMACON register, clears a byte at offset 27, copies a long pointer from offset 8 of the source into the destination pointed to by a5 along with two words and a 12-bit-masked coordinate, then ORs the word at offset 20 into a global variable.
- `compare_and_set_direction_flag`: Reads the word at offset 0 of the structure in a6, masks it to 12 bits, stores it at offset 24, then compares it against the word at offset 16; if they are equal it clears a byte at offset 22, otherwise if the masked value is greater it also clears that byte, and if less it sets bit 0 of that byte.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6, then returns.
- `dispatch_entity_action_type`: Reads the low nibble of byte 2 in the structure pointed to by a6 and branches on its value: type 14 toggles bit 1 of the CIAA PRA register, type 13 sets a global variable to all-ones, type 11 decrements a byte and sets a global to all-ones, type 12 clamps a speed byte against a maximum and stores it at offset 18, and type 15 stores a masked value into a global array.
- `frag_tst_bne_bclr_rts_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then returns.
- `frag_bset_rts_2`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_st_rts_3`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_move_subq_st_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `clamp_speed_to_maximum`: Reads a signed byte from offset 3 of the structure in a6, caps it at 64 if it exceeds that value, then further caps it against a global word variable and stores the result into offset 18 of the structure.
- `frag_move_andi_beq_lea_adda_sf_movea_rt`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 31, then branches if the last result was zero, then copies a0 to the stack, then loads the address of a location in the code into a0, then adds a location in the code to a0, then clears the memory at a0, then copies the top of the stack to a0, then copies d0 to a fixed memory address, then returns.
- `update_audio_channel_period`: Saves registers and checks a global flag; if zero, it selects one of three Amiga audio channels (AUD0, AUD1, or AUD2) by comparing a global channel number against 3 and 1, setting the corresponding base address in a5.
- `dispatch_unit_command_type_2`: Reads the command type from the low nibble of the 12-bit field at offset 2 of the structure in a6, then dispatches to one of several sub-handlers based on that value.
- `find_free_sprite_slot`: Loops through up to 64 entries of an 18-byte-per-entry table starting at a fixed address, checking whether the word at offset 16 of each entry is zero; on the first free slot it copies coordinate words and pointer data from the structure in a6 into that slot and returns.
- `iterate_and_count_display_entries`: Clears d0, calls a routine to find a free slot, increments a global counter, then clears another global word.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `match_and_process_sprite_entries`: Loads a table base address into a1, sets a counter of 63 in d7, reads a global word into d6, then loops: compares d6 against the word at offset 16 of the current entry, and if equal pushes registers, copies the entry pointer to a6, calls a sprite-transfer routine, restores registers; advances the table pointer by 18 bytes each iteration and decrements the counter until done.
- `scan_entity_table_for_matching_id`: Loads the address of a table of 64 entries (each 18 bytes) into a1, reads a global word as a target ID, and compares it against the word at offset 16 of each entry.
- `conditionally_invoke_entity_callback`: Calls another routine that returns a status word; if the result is nonzero, bit 4 of a global flags byte is clear, and a separate global byte at address 8037 is zero, it loads a function pointer from offset 12 of the structure in a6, calls it via jsr, and returns 1 in d0; otherwise it returns 0.
- `test_point_inside_box`: Computes a horizontal difference by adding two global words and subtracting the word at offset 0 of the structure in a6, checks it is non-negative and less than the unsigned word at offset 6, then performs the same check vertically using another pair of globals against offsets 2 and 4; returns 1 if both tests pass, otherwise 0.
- `find_matching_entity_by_index`: Loops over up to 64 entries in a table starting at a global address, comparing each entry's word at offset 16 against a global index value; when a match is found it calls another routine that returns nonzero if the entity is valid, and exits the loop early on success.
- `find_matching_sprite_entry`: Loops through up to 64 entries of an 18-byte table starting at a fixed address, comparing a global word against the word at offset 16 of each entry; if a match is found it sets a6 to point to that entry and returns, otherwise it resets a6 to the table base.
- `find_nearest_overlapping_entity`: Loops through up to 64 entries in a table, skipping inactive or self-referencing entries, tests whether each entry's bounding box (computed from doubled width/height fields) overlaps the rectangle defined by registers d0-d3, and among overlapping candidates tracks the one with the smallest squared distance to the entity pointed to by a5.
- `find_nearest_sprite_by_distance`: Computes the squared distance between two structures pointed to by a5 and a6 using doubled coordinates minus widths, then loops through up to 64 entries of an 18-byte table checking each active entry's bounding box against four coordinate registers in d0–d3; for entries whose boxes contain the point it computes their squared distance and tracks the minimum, storing the closest entry pointer in a6.
- `frag_movem_lea_moveq_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then loads 63 into d7, then clears a fixed memory address (2 times in a row), then clears the memory at an offset from a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `copy_memory_block`: Copies a block of memory (12 bytes, from the count loaded into d7) from the address in a6 to the address in a0 one byte at a time, using a dbra loop counter, and returns.
- `frag_move_movea_bsr_btst_beq_bra_lea`: Short code fragment that copies the top of the stack to d0, then copies a fixed memory address to a0, then calls another routine (2 times in a row), then copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then jumps to another point in the code, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `display_chaos_title_screen`: Pops a value from the stack, loads a global pointer into a0, and calls two subroutines.
- `frag_bsr_lea_bra`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `initialize_sprite_frame`: Calls another routine for a base address, stores it with an OR'd value at offsets 64 and 66 of the structure in a0, computes a count from a global variable into offsets 96 and 102, then loops that count times filling sprite fields at offsets 72 through 88 while polling bit 6 of DMACONR until clear.
- `blit_single_sprite_planes`: Computes a chip-memory address from a structure field, then programs the Amiga blitter for two sequential 4-plane sprite transfers of size 4 pixels wide by 1 line tall, using offsets of 512 bytes between bitplane pointers and waiting for each transfer to complete by polling DMACONR bit 6.
- `compute_address_from_struct`: Loads a base address from a global variable, then computes an offset by masking the low nibble of the word at offset 0 of the structure in a6 and shifting right by 3.
- `compute_address_from_registers`: Loads a base address from a global variable, then computes an offset from d0 by masking its low nibble and shifting right by 3.
- `blit_sprite_strip_96_byte_planes`: Computes a chip address from registers, performs two initial single-line blit passes with 96-byte bitplane offsets and size 2x6 pixels, then enters a loop that repeats (count minus 1) multi-line blits of size 3x6 pixels with increasing source pointers, computing vertical modulo from a global screen-height variable, and finishes by setting BLTALWM to all-ones.
- `blit_sprite_strip_512_byte_planes`: Computes a chip address from registers, performs two initial single-line blit passes with 512-byte bitplane offsets and size 4x1 pixels, then enters a loop that repeats (count minus 1) multi-line blits of size 5x1 pixels with increasing source pointers, computing vertical modulo from a global screen-height variable minus 10, and finishes by setting BLTALWM to all-ones.
- `blit_clipped_sprite_rectangle`: Validates that the sprite coordinates in d0 and d1 fall within the screen width from a global variable, clips the top edge if partially off-screen by adjusting the source pointer and pixel count, computes a chip address via another routine, then programs the blitter for a single transfer with the computed height in pixels (shifted left 6 plus 3) as the size field, waits for completion, and sets BLTALWM to all-ones.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a3, then copies a3 to the stack, then loads the address of a location in the code into a4, then copies 117 to d7, then copies the memory at a4 (advancing a4) to the memory at a3 (advancing a3), then loops back while counting down d7, then returns.
- `copy_longwords_loop_then_call`: Sets the supervisor stack pointer to chip RAM at address 80000 hex, raises the interrupt priority to level 3, and saves registers a0 through a2.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `decode_bitpacked_byte_stream`: Reads a 32-bit word from the stack pointed to by a0, XORs it with another word, and uses the resulting bit pattern to drive nested loops that shift bits right (with extension) into d2.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 7 into d1, then loads 8 into d4, then jumps to another point in the code.
- `dispatch_by_type_code`: Loads 1 into d1 and calls a subroutine, then compares d2 against 2 and 3 to select between two paths; one path loads 7 into d1 and calls the same subroutine again, while the other copies d2 into d3, loads 11 into d1, and branches to shared continuation code.
- `copy_words_backward_through_loop`: Initializes a counter from the constant 8 added to d2, then advances d2 by 2 each iteration.
- `frag_move_eor_roxr_bset_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then rotates d0 right through the extend flag by 1, then sets bit 31 of d0, then returns.
- `frag_clr_lsr_beq_addx_dbra_rts`: Short code fragment that clears d2, then shifts d0 right by 1, then branches if the last result was zero, then adds d2 and the extend flag to d2, then loops back while counting down d1, then returns.
- `frag_move_eor_roxr_bset_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then rotates d0 right through the extend flag by 1, then sets bit 31 of d0, then jumps to another point in the code.
- `initialize_from_data_block`: Copies two consecutive words from a data block at address 1f70 in chip RAM into global variables at offsets 1cba and 1cbc.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then copies 200 to d1, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_moveq_move_beq_movea_not_andi_add`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then branches if the last result was zero, then copies a fixed memory address to a5, then inverts d0, then masks d0 with 15, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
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
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `select_entity_and_update_state`: Checks a global flag, returning if set; otherwise calls a lookup routine, stores the entity pointer from a6 into a global variable, and conditionally updates a byte in another global after masking with 15, clearing a word when the result is zero.
- `compute_centered_offsets_from_struct`: Reads three words from the structure pointed to by a6, computes a horizontal offset as (word0 doubled plus word3) halved minus the global at 1cba, and a vertical offset as (word1 doubled plus word2) halved minus the global at 1cbc.
- `frag_moveq_move_bsr_tst_bne_sf_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then copies a fixed memory address to d2, then copies the memory at an offset from a5 to d3, then calls another routine, then tests d0, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `frag_moveq_move_add_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a5 to d1, then adds the memory at an offset from a5 to d1, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 0 into d0, then loads 0 into d1, then copies the memory at a5 to d2, then copies a fixed memory address to d3, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 0 into d0, then loads 0 into d1, then copies the memory at a5 to d2, then copies the memory at an offset from a5 to d3, then jumps to another point in the code.
- `frag_moveq_move_add_bra_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a5 to d1, then adds the memory at an offset from a5 to d1, then copies the memory at a5 to d2, then copies a fixed memory address to d3, then jumps to another point in the code.
- `frag_move_add_moveq_bra`: Short code fragment that copies the memory at a5 to d0, then adds the memory at an offset from a5 to d0, then loads 0 into d1, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then jumps to another point in the code.
- `frag_move_add_moveq_bra_2`: Short code fragment that copies the memory at a5 to d0, then adds the memory at an offset from a5 to d0, then loads 0 into d1, then copies a fixed memory address to d2, then copies the memory at an offset from a5 to d3, then jumps to another point in the code.
- `frag_move_add_bra`: Short code fragment that copies the memory at a5 to d0, then adds the memory at an offset from a5 to d0, then copies the memory at an offset from a5 to d1, then adds the memory at an offset from a5 to d1, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then jumps to another point in the code.
- `compute_offsets_from_structure_fields`: Increments a global counter, then computes two horizontal offsets by doubling and adding word fields at offsets 0 and 6 of the structure in a6, shifting right by 1, and subtracting a global base value; similarly computes two vertical offsets from fields at offsets 2 and 4.
- `compute_offsets_with_helper_call`: Computes horizontal and vertical offsets from the structure in a5 using the same doubling-and-halving formula as another routine, subtracting globals at 1cba and 1cbc respectively.
- `frag_sub_bpl_neg_bsr_rts`: Short code fragment that subtracts d2 from d0, then branches if the last result was not negative, then negates d0, then calls another routine, then negates d0, then returns.
- `frag_sub_bpl_neg_bsr_rts_2`: Short code fragment that subtracts d3 from d1, then branches if the last result was not negative, then negates d1, then calls another routine, then negates d1, then returns.
- `frag_mulu_lsr_rts`: Short code fragment that multiplies d0 by a fixed memory address (unsigned), then multiplies d1 by a fixed memory address (unsigned), then shifts d0 right by 4, then shifts d1 right by 4, then returns.
- `frag_st_lea_moveq_cmpi_bne_addq_dbra_rt`: Short code fragment that sets a fixed memory address to all ones, then loads the address of a fixed memory address into a0, then loads 1 into d7, then compares the memory at a0 with 255, then branches if the last result was not zero, then adds 1 to a0, then loops back while counting down d7, then returns, then copies the memory at a0 to a fixed memory address, then returns.
- `frag_movea_lea_move_add_rts`: Short code fragment that copies a0 to a1, then loads the address of the memory at an offset from a0 into a0, then copies a0 to d0, then adds d0 to the memory at an offset from a1 (5 times in a row), then returns.
- `iterate_rows_calling_subroutine`: Saves all data and address registers, sets a counter to 15, then loops that many times calling another routine.
- `frag_movem_addq_swap_jsr_jmp`: Short code fragment that saves registers on the stack, then adds 1 to d0, then adds 1 to d1, then swaps the halves of d2, then calls the routine whose address is in a2, then restores saved registers from the stack, then jumps to the address in a2.
- `frag_movem_addq_swap_bsr_bra`: Short code fragment that saves registers on the stack, then adds 1 to d3, then adds 1 to d4, then adds 1 to d1, then swaps the halves of d2, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_movem_moveq_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads 0 into d3, then copies a fixed memory address to d4, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to the stack (2 times in a row), then copies d3 to a fixed memory address, then copies d4 to a fixed memory address, then calls another routine, then copies the top of the stack to a fixed memory address (2 times in a row), then restores saved registers from the stack, then returns.
- `call_with_temporary_globals_swap`: Saves data registers d1 through d7 and address registers a0 through a6 on the stack.
- `save_registers_call_then_scan_buffer`: Saves data registers d0 through d7 and address registers a1 through a6, copies d4 to d0, stores a0 into a global at 1c20, and calls another routine.
- `frag_movem_bsr_bra`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_movem_move_lea_bsr_sub_bne_rts`: Short code fragment that saves registers on the stack, then copies d2 to d7, then loads the address of a fixed memory address into a5, then calls another routine, then subtracts d3 from d0, then copies the memory at a0 (advancing a0) to d2, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bra_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_move_lea_bne_rts`: Short code fragment that copies d2 to d7, then loads the address of a fixed memory address into a5, then copies the memory at a0 (advancing a0) to d2, then branches if the last result was not zero, then returns.
- `frag_movem_bsr_bra_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_movem_move_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies a0 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_move_lea_bsr_subq_bmi_bne_rt`: Short code fragment that saves registers on the stack, then copies d2 to d7, then loads the address of a fixed memory address into a5, then calls another routine, then subtracts 1 from d3, then branches if the last result was negative, then copies the memory at a0 (advancing a0) to d2, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_dbra_movea_add_tst_beq_a`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then loops back while counting down d3, then copies a fixed memory address to a1, then adds the memory at an offset from a1 to d1, then tests the memory at a0, then branches if the last result was zero, then adds 1 to a0, then jumps to another point in the code.
- `frag_movem_movea_andi_cmp_bcs_beq_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then masks d2 with 255, then compares d2 with the memory at an offset from a0, then branches if the carry flag is set, then compares d2 with the memory at an offset from a0, then branches if the carry flag is set, then branches if the last result was zero, then restores saved registers from the stack, then returns.
- `configure_blitter_layer_geometry`: Computes blitter geometry parameters including row count, shift values, and modulo masks from sprite dimensions stored at offsets 122, 124, and 130 of the input structure, writing results to a display structure at offsets 64 through 88.
- `compare_index_against_bounds`: Pushes registers d0-d1 and d7, loads the Amiga custom register base into a5, reads a structure pointer from a global variable, masks d2 with 255, then compares it against bytes at offsets 122 and 123 of that structure using unsigned-below and equal branches to select one of three outcomes before restoring registers and returning.
- `initialize_display_and_wait_blitter`: Calls a helper, computes chip memory layout offsets from d0 using nibble masking and table lookups, stores display parameters (offsets, dimensions, bitmasks) into fields of the structure at a5, then loops decrementing a counter while polling bit 6 of DMACONR until the blitter is free, advancing pointers by a global stride each iteration.
- `frag_movem_move_moveq_beq_bsr_addq_cmp`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then loads 0 into d3, then copies the memory at a0 (advancing a0) to d2, then branches if the last result was zero, then calls another routine, then adds 1 to d3, then compares d0 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `lookup_and_compute_byte_offset`: Checks that d2 and d3 are nonzero, then loops decrementing d3 while reading bytes from a buffer pointed to by a0 and calling a lookup routine, continuing until the byte at a0 is below 33.
- `frag_movem_moveq_move_beq_bsr_bra`: Short code fragment that saves registers on the stack, then loads 0 into d0, then loads 0 into d3, then copies the memory at a0 (advancing a0) to d2, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_move_movem_rts`: Short code fragment that copies d0 to d3, then restores saved registers from the stack, then returns.
- `frag_movea_andi_cmp_bcs_beq_rts`: Short code fragment that copies a fixed memory address to a1, then masks d2 with 255, then compares d2 with the memory at an offset from a1, then branches if the carry flag is set, then compares d2 with the memory at an offset from a1, then branches if the carry flag is set, then branches if the last result was zero, then returns.
- `frag_move_sub_add_movea_rts`: Short code fragment that copies d2 to the stack, then subtracts the memory at an offset from a1 from d2, then adds d2 to d2, then copies the memory at an offset from a1 to a1, then adds an indexed entry from a1 to d0, then copies the top of the stack to d2, then returns.
- `lookup_value_from_table_entry`: Loads a pointer from a global at 1c20 into a1, masks d2 to its low byte, and compares it against bytes at offsets 122 and 123 of the structure.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bne_subq_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then branches if the last result was not zero, then subtracts 1 from a1, then returns.
- `frag_move_rts_3`: Short code fragment that copies 5121 to a fixed memory address, then returns.
- `frag_lea_move_movea_moveq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 to d0, then loads 38 into d1, then calls another routine, then returns.
- `initialize_copper_lists_and_tables`: Sets up two word constants (104 and 120) and calls a routine to fill copper list entries from two data tables.
- `frag_move_addq_dbra_rts`: Short code fragment that copies d0 to the memory at a0, then adds 4 to a0, then loops back while counting down d2, then returns.
- `initialize_display_and_chipset_registers`: Reads display parameters from a data buffer via pointer a0, writes them to custom chip registers (BPLCON0 at offset 142, BPLCON2 at offset 144, DDFSTRT at offset 146, DDFSTOP at offset 148) and stores values into global variables.
- `frag_movea_move_jsr_rts`: Short code fragment that copies the memory at a0 (advancing a0) to a1, then copies a0 to the stack, then calls the routine whose address is in a1, then copies the top of the stack to a0, then returns.
- `load_display_config_and_init_registers`: Copies three longwords from the data buffer pointed to by a0 into consecutive global variables, then calls a validation or initialization routine.
- `configure_blitter_for_vertical_blanking`: Computes BLTSIZE width and height values from a global word by shifting right until bit 0 is set, doubling a counter each shift.
- `frag_movea_move_mulu_lsr_subq_bne_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies a fixed memory address to d0, then multiplies d0 by a fixed memory address (unsigned), then shifts d0 right by 3, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (2 times in a row), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `scale_palette_entries_and_copy_color`: First loop reads 16 words from a source table, masks each with 1911, doubles the result, and writes it back.
- `frag_bsr_lea_moveq_move_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads 0 into d0, then loads 0 into d1, then copies 8752 to a fixed memory address, then calls another routine, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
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
