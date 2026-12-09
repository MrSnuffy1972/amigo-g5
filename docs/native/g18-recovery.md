# Game 18 (Baal): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00018). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (937536 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 157 of 157 named (0 author symbols), 157 of 157 described (51 by rule, 84 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5039 of 5039 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8155 of 8155 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7902 |
| code | 26072 |
| data | 4433 |
| padding | 57 |
| unused | 899072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Baal.adf:bootblock | 1 | 17 | 1 |
| logged disk load from Baal.adf boot-block load | 1 | 124 | 4 |
| logged disk load from Baal.adf boot-block load | 1 | 18 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7996 | 150 |

## Cases handled

- Baal/Baal.adf: the boot block reads 1024 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- Baal/Baal.adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 5039 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 13 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 10 immediate, 1 branch displacement, 1 operand, 1 displacement
- Baal/Baal.adf: 2 logged loads cover 0 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Baal.adf:bootblock

- `init_structure_and_jump`: Initializes a structure pointed to by a1 with several fixed constants, calls two library functions, then reinitializes the same structure with different constants and jumps to a fixed address.

### logged disk load from Baal.adf boot-block load

- `tiny_sub`: Small routine of 1 instruction that subtracts d2 from d1.
- `store_four_word_entry`: Stores two input words from registers d0 and d1 into consecutive 16-bit slots of a buffer pointed to by a2, interleaving two fixed 16-bit constants, then returns the first input word increased by 256.
- `store_interleaved_words`: Stores two fixed words and two register values into consecutive 16-bit slots of a buffer pointed to by a2, then returns a register incremented by 512.
- `call_library_pair_twice`: Calls two library functions at fixed offsets from a base, alternating between them twice while passing the same register values to each call, then adds a constant to a register and returns.

### logged disk load from Baal.adf boot-block load

- `copy_boot_bytes_to_high_memory`: Sets a7, copies bytes from a PC-relative source until a0 reaches the limit in a1, then jumps to the destination start.
- `frag_move_tst_beq_nop_jmp`: Short code fragment that copies 29588 to d0, then copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then copies 20081 to a fixed memory address, then pauses for one no-operation step (4 times in a row), then jumps to the address in a7.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_lea_clr_move_nop_bra`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then clears the memory at a0, then copies 255 to a fixed memory address, then copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then jumps to another point in the code.
- `initialize_cia_port_b`: Clears a byte at a global address, sets CIA port B data direction register to all outputs, writes two successive values to the port B data register, and performs a delay loop counting down from 45056 before returning.
- `load_chip_memory_from_disk`: Configures DMA for a chip memory load by setting DSKPTH to the work RAM address in a0, enabling DMA audio and disk channels via DMACON, and starting the drive.
- `frag_bclr_bset_bsr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bset_bclr_bsr_bra`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_input_with_counter`: Saves d0-d1, copies d0 into d1, and calls another routine that returns a value in d0.
- `wait_for_fire_button_release`: Reads CIA port A and tests bit 4; if set, it calls another routine that sets and clears bits at fixed memory addresses, then loops back to re-read the port.
- `frag_move_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 5000 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `frag_move_lea_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then copies 100 to the memory at an offset from a0, then copies 1 to the memory at a0, then copies the top of the stack to a0, then returns.
- `process_table_entry_with_color_fallback`: Reads a six-byte entry from a table in chip RAM indexed by d0 multiplied by 6, extracting a word flag and a long value.
- `frag_movem_lea_mulu_tst`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then multiplies d0 by 6 (unsigned), then tests an indexed entry from a1.
- `frag_beq_move_bsr_movem_rts`: Short code fragment that branches if the last result was zero, then copies an indexed entry from a1 to d0, then calls another routine (3 times in a row), then copies 6240 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movea_moveq_bra`: Short code fragment that copies a location in the code to a0, then loads 3 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_2`: Short code fragment that copies a location in the code to a0, then loads 6 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_3`: Short code fragment that copies a location in the code to a0, then loads 5 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_4`: Short code fragment that copies a location in the code to a0, then loads 4 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_5`: Short code fragment that copies a location in the code to a0, then loads 13 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_6`: Short code fragment that copies a location in the code to a0, then loads 14 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_7`: Short code fragment that copies a location in the code to a0, then loads 15 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bsr_adda_lea_bra`: Short code fragment that copies a location in the code to a0, then loads 16 into d0, then calls another routine, then copies a location in the code to a0, then copies a0 to a1, then adds 52928 to a1, then loads the address of a location in the code into a2, then jumps to another point in the code.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a location in the code into a0, then loads 9 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_8`: Short code fragment that copies a location in the code to a0, then loads 10 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_9`: Short code fragment that copies a location in the code to a0, then loads 11 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_10`: Short code fragment that copies a location in the code to a0, then loads 12 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_11`: Short code fragment that copies a location in the code to a0, then loads 17 into d0, then jumps to another point in the code.
- `frag_movea_moveq_bra_12`: Short code fragment that copies a location in the code to a0, then loads 18 into d0, then jumps to another point in the code.
- `frag_moveq_bra_tst_rts`: Short code fragment that loads 0 into d0, then jumps to another point in the code, then tests d0, then returns.
- `scan_data_for_marker_word_2`: Scans up to 14168 entries (counter in d3 initialized to 14200) of 16-bit data pointed to by a0, shifting each longword left through an inner loop of 15 iterations and comparing the upper word against the constant 17492.
- `scan_data_for_marker_word`: Iterates over a count in d3 of 16-bit entries pointed to by a0, shifting each entry left through an inner loop of 15 iterations while checking whether the upper 16 bits equal a specific marker value.
- `frag_subi_bmi_moveq_movem_rts`: Short code fragment that subtracts 6700 from d4, then branches if the last result was negative, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `tiny_move_movea_rts`: Small routine of 3 instructions that copies a0 to -(a7), then copies (a7)+ to a0, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads 5 into d0, then copies a0 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `update_crc_shift_register`: Performs a series of XOR and rotate operations on two consecutive bytes at a fixed memory location to compute a CRC-like value, shifts the 16-bit word left by one bit with carry, adds the computed parity byte into the low byte, and stores the result back.
- `update_countdown_timer_display`: Decrements a byte counter at a global address; when it reaches zero, updates a five-digit BCD-style display buffer by incrementing each digit position with carry propagation (wrapping at colon for most digits and at 6 for the ten-thousands place), then calls two rendering routines.
- `frag_move_lea_movea_rts_2`: Short code fragment that copies a0 to the stack, then copies 1920 to a fixed memory address, then loads the address of a location in the code into a0, then copies an address to the memory at a0, then copies 32783 to a fixed memory address, then copies the top of the stack to a0, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `setup_single_audio_dma_channel`: Performs a delay loop counting down from 120, then clears the volume register of an audio channel selected by d1, stores a pointer to a data table as its start address, sets its length to 1, and writes 255 into a byte in a global buffer indexed by the upper bits of d1.
- `frag_movem_moveq_lsr_lea_move_rts`: Short code fragment that saves registers on the stack, then loads 0 into d0, then shifts d1 right by 4, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_bra`: Short code fragment that saves registers on the stack, then loads 255 into d3, then jumps to another point in the code.
- `configure_audio_dma_channels`: Sets up audio DMA for a channel selected by d0 and d1: checks whether the sample descriptor at an offset computed from d0 is valid, writes the channel number to a global buffer, enables the DMA bit in DMACON, performs two delay loops of 120 iterations each, copies the sample pointer, length (halved), period, and volume from the descriptor into the custom chip audio registers, then enables DMA by setting bit 15.
- `setup_audio_channels`: Uses d0 masked with 7 as an index into a table of four-byte entries; if the entry is zero it returns -1, otherwise it stores a global pointer into a fixed memory location.
- `frag_lea_clr_move_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `poll_audio_channels_update_dma`: Increments a global counter and, when it reaches 6, resets it and calls four audio channel update routines for channels whose active flag at offset 3 of their descriptor is nonzero, passing the corresponding hardware DMA register address in a5.
- `dispatch_audio_command_byte`: Reads a command nibble from offset 2 of the structure in a6 and dispatches on it: for commands 1 and 2, calls another routine then adjusts a word pointer value by a nibble from offset 3 with clamping at 113 and 856; for command 0 copies a byte to offset 8 of the output structure; for command 15 stores a nibble into a global variable.
- `frag_bchg_rts_move_lea_moveq_andi_movea`: Short code fragment that flips bit 1 of a fixed memory address, then returns, then copies a0 to the stack, then loads the address of a location in the code into a0, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then copies d0 to the memory at a0, then copies the top of the stack to a0, then returns.
- `update_audio_channel_state`: Identifies which of four audio channel descriptors matches the pointer in a6, clears its state word, then computes a sample offset from a global index and calls a subroutine to program each of four hardware audio channels at fixed chip memory addresses.
- `activate_audio_channel_entry`: Reads a pointer from a table indexed by d1 into a6, extracts bits 4-7 of byte at offset 2 as a channel index, and if nonzero looks up a four-byte entry from a table scaled by that index.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (andi.w) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `initialize_chip_memory_pointers`: Stores the value in a0 into several global variables at fixed offsets, computing addresses by adding constants to a0 and multiplying a global word value by 8000.
- `frag_move_bra`: Short code fragment that copies 3855 to a fixed memory address, then jumps to another point in the code.
- `init_display_and_dma`: Fills two display tables with sequential addresses spaced 8000 bytes apart, sets BPLCON0 based on a mode variable, programs display window and DMA registers, then loads a coprocessor list address and enables DMA.
- `initialize_coprocessor_and_dma`: Writes a value from a table to offset 256 of the register base in a1, clears offsets 258, 264, and 266, then sets audio control registers at offsets 142 through 148 to specific constants.
- `frag_move_lea_tst_bne_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a location in the code into a0, then copies 1 to the memory at a0, then returns.
- `frag_bsr_lea_move_bra`: Short code fragment that calls another routine (2 times in a row), then loads the address of a location in the code into a0, then copies 1 to the memory at a0, then jumps to another point in the code.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49168 to a fixed memory address, then returns.
- `handle_cop_and_disk_interrupt`: Clears interrupt requests for bits 4, 5, and 6 in INTREQ. If a global flag is nonzero, it selects between two COP jumper addresses based on a secondary flag, loads the chosen address into the COP1 length register, triggers a COP reset via COPJMP1, and re-enables DMA. Then if a countdown byte reaches zero, it toggles CIA port B data register through three writes to pulse a disk drive.
- `tiny_move_rte`: Small routine of 2 instructions that copies (a7)+ to d0, then returns from the exception.
- `frag_movem_lea_andi_lsl_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then masks d0 with 4095, then shifts d1 left by 1, then copies d0 to an indexed entry from a0, then copies d0 to an indexed entry from a1, then restores saved registers from the stack, then returns.
- `frag_move_lea_lsl_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then shifts d0 left by 1, then copies an indexed entry from a0 to d0, then copies the top of the stack to a0, then returns.
- `copy_palette_to_hardware`: Copies 32 consecutive 16-bit words from the source buffer in a0 to both the custom chip color registers starting at offset a fixed address and to a global palette table, using a loop of 32 iterations.
- `frag_movem_movea_bra`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then jumps to another point in the code.
- `frag_movem_movea_bra_2`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then jumps to another point in the code.
- `frag_movem_movea_bra_move_mulu_subq_clr`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then jumps to another point in the code, then copies a location in the code to d0, then multiplies d0 by 2000 (unsigned), then subtracts 1 from d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `fade_palette_toward_target`: Runs an outer loop of 16 passes over 32 palette entries.
- `increment_color_registers`: Loops over 16 color registers, comparing each nibble of a global table against a source array and incrementing it when they differ, then writes the updated value to both the table and the COLOR00 hardware register.
- `frag_movea_move_mulu_subq_dbra_rts`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then copies a location in the code to d0, then multiplies d0 by 2000 (unsigned), then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_movea_bra`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then jumps to another point in the code.
- `copy_strided_word_blocks`: Reads a count from the parameter block in a2, optionally negates it for backward traversal, then copies blocks of words from a source matrix in a0 to a destination in a1 using a stride from a global variable and an element size derived from the second parameter.
- `configure_blitter_for_bitplane`: Computes bitplane pointer offsets from global variables, builds control words combining dimensions and shift values, then loops calling another routine to set up blitter registers for each plane iteration based on a bitmask in d0.
- `frag_bsr_move_clr_rts`: Short code fragment that calls another routine, then copies a0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1, then clears the memory at an offset from a1 (2 times in a row), then copies 256 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_move_andi_bset_or_bsr_rts`: Short code fragment that copies d1 to the stack, then copies the memory at a0 to d1, then masks the memory at a0 with 65504, then masks d0 with 31, then sets bit 7 of d0, then merges d0 into the memory at a0, then calls another routine, then copies d1 to the memory at a0, then copies the top of the stack to d1, then returns.
- `process_collision_data`: Reads collision parameters from a structure in a0 including source and destination pointers at offsets 14 and 10, width at offset 4, height at offset 6, and position/flags at offsets 2 and 8.
- `store_blitter_state_struct`: Calls a wait routine, then stores pointer and dimension arguments into fields of a structure pointed to by a6 at offsets 64 through 102, selecting color values from a global table based on bits 7 and 6 of a flags byte in the parameter block.
- `write_chip_registers_inline`: Increments d0 by one then clears it, writes d7 to an offset in the address register a2 via movep, writes d2 to an offset in a4 via movep, and begins loading a constant into d0 before falling through to subsequent code.
- `frag_ori`: Short code fragment that merges 0 into d1, then merges 196 into d1, then merges 42 into d4, then merges 154 into d5.
- `frag_ori_2`: Short code fragment that merges 154 into d6 (3 times in a row), then merges 154 into d7.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `combine_joystick_input_bits`: Reads JOY1DAT and CIAA_PRA, extracts and XOR-combines individual direction and fire-button bits from both registers into a single byte in d3, then stores the result to a global variable.
- `frag_move_andi_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 128, then returns.
- `initialize_keyboard_interrupt`: Disables CIA-A interrupts by writing 127 to CIAB_ICR at address a fixed address, clears a global word, stores a handler address into the interrupt vector table at offset 104, and enables custom interrupts via INTENA with value 49160.
- `handle_cia_keyboard_interrupt`: Clears the CIA interrupt request for bit 3, reads the keyboard serial data register, toggles CA2 via CIAA_CRA bit 6, pulses the clock low then high with a 40-iteration delay loop, stores the inverted rotated data to a global variable, and returns via rte.
- `frag_lea_move_clr_btst_beq_moveq_tst_rt`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to d0, then clears the memory at a0, then tests bit 7 of d0, then branches if the last result was zero, then loads 0 into d0, then tests d0, then returns.
- `render_character_bitmaps_to_screen`: Reads characters from a null-terminated string in a0, looks up 16-bit glyph patterns from a font table, then for each of 14 rows applies the pattern to four bitplane destinations at offsets 0, 8000, 16000, and 24000 by ANDing with the complement and ORing the pattern directly.
- `frag_movem_movea_bra_3`: Short code fragment that saves registers on the stack, then copies a location in the code to a3, then copies a location in the code to a4, then jumps to another point in the code.
- `frag_movem_movea_bra_4`: Short code fragment that saves registers on the stack, then copies a location in the code to a3, then copies a location in the code to a4, then jumps to another point in the code.
- `write_character_bytes_to_planes`: Reads characters from a null-terminated string in a0, looks up byte patterns from a font table, clears four bitplane locations at offsets 0, 8000, 16000, and 24000, then conditionally writes the pattern byte to each plane based on bits 0 through 3 of d3.
- `frag_movem_movea_bra_5`: Short code fragment that saves registers on the stack, then copies a location in the code to a3, then copies a location in the code to a4, then jumps to another point in the code.
- `frag_movem_movea_bra_6`: Short code fragment that saves registers on the stack, then copies a location in the code to a3, then copies a location in the code to a4, then jumps to another point in the code.
- `mask_or_character_bytes_planes`: Reads characters from a null-terminated string in a0, looks up byte patterns from a font table, ANDs the complement of each pattern into four bitplane locations at offsets 0, 8000, 16000, and 24000, then conditionally ORs the original pattern into those same planes based on bits 0 through 3 of d3.
- `process_password_input`: Searches a table of password entries for a match, shifts existing entries up if none matches, then renders text on screen using character drawing routines.
- `copy_block_with_offsets`: Loads two base pointers from global variables, adds an offset of 4000 to each, then copies three 32-bit values at fixed displacements (8000, 15616, 23996) from the source to the destination.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a3, then loads the address of a location in the code into a4, then copies 6399 to d7, then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a3, then loads the address of a location in the code into a4, then copies 6087 to d7, then jumps to another point in the code.
- `apply_bitwise_matrix_transforms`: Iterates over a table of 10-byte parameter blocks, first copying strided word data between source and destination regions using offsets from each block, then performing a multi-pass bitwise shift-and-accumulate transform on a global matrix using per-block dimensions and bit counts.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a1, then jumps to another point in the code.
- `accumulate_scaled_byte_values`: Reads bytes from a source table starting at a fixed address, multiplying each non-negative byte by 512 and adding the result to a running total.
- `build_key_index_tables_3`: Iterates through eight-byte table entries starting at a PC-relative data address, reading a 16-bit key from each entry.
- `build_key_index_tables_2`: Iterates through eight-byte table entries starting at a PC-relative data address, reading a 16-bit key from each entry.
- `build_key_index_tables`: Iterates through eight-byte table entries starting at a PC-relative data address, reading a 16-bit key from each entry.
- `build_key_index_table_entries_2`: Iterates through eight-byte table entries starting at a PC-relative address, reading a 16-bit key from each entry.
- `build_key_index_table_entries`: Walks through eight-byte table entries starting at a PC-relative address, reading a 16-bit key from each.
- `index_table_entries_by_key`: Walks through eight-byte entries in a PC-relative table, reading a 16-bit key from each entry.
- `index_unique_table_pointers_2`: Walks through a table of eight-byte entries starting at a PC-relative address, reading a 16-bit key from each entry.
- `index_unique_table_pointers`: Walks through a table of eight-byte entries starting at a global base, reading a 16-bit key from each; if the key is non-negative and differs from the previous key, it stores the entry pointer into a global lookup table indexed by the key shifted left by two.
- `store_unique_key_pointers_2`: Walks through a table of entries spaced 8 bytes apart starting at offset 8 from a global base, reading a 16-bit key from each entry.
- `store_unique_key_pointers`: Walks through a table of entries spaced 8 bytes apart starting at offset 8 from a global base, reading a 16-bit key from each entry.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `configure_blitter_sprite_list`: Writes to DMACON, calls a setup routine, then selects between two data tables and offsets based on global variables.
- `process_combined_input_bits`: Calls a joystick-reading routine to obtain combined input bits in d0, clears a four-byte flag table at a global address, then tests individual bits (bits 0 and 1 for fire buttons, bits 2 and 3 for directions) to set corresponding bytes in the flag table.
- `update_direction`: Updates directional movement values based on input conditions and boundary checks, modifying counters and flags accordingly.
- `update_screen_tiles`: Updates screen tile data by reading from a source table and writing modified values to a destination based on calculated offsets.
- `process_visible_map_objects`: Iterates over map object entries selected by a global mode flag, computing each object's screen position relative to camera coordinates and testing visibility bounds; for visible objects it stores computed offsets into a global structure and calls another routine in a loop.
- `check_entity_screen_bounds`: Iterates over an entity table selected by a global mode flag, computing each entity's screen position relative to camera globals and testing whether it falls within a horizontal range (derived from a global plus 37) and a vertical range (within 12 pixels of a computed boundary).
- `update_sprite_frame_and_collision`: Reads a global frame index and adjusts it by minus one or plus one depending on a direction flag, clamping at boundary values such as 20, 21, 25, 36, 96, and 100 by setting the direction flag to negative one.
- `update_input_state`: Reads a signed byte input value from a global variable; if negative, masks it to seven bits and adds it to a counter at offset 4 of another structure, otherwise subtracts the raw value from that counter.
- `update_game_state_and_input`: Manages game state transitions by decrementing a frame counter and updating map visibility masks across four vertical offsets spaced 8000 decimal apart, copying processed data to a secondary buffer.
- `spawn_map_objects_from_table`: Iterates over one or more object descriptor tables selected by a global flag, validates each entry's type index, width (between -1 and 18), and height (below 128), then computes screen-relative positions using precomputed offsets.
- `run_screen_transition_sequence`: Runs a multi-step screen transition by stepping a frame counter in one direction or the other depending on a global mode flag, calling subsystem routines each step until the counter reaches a boundary value.
- `update_sprite_animation_frame`: Checks whether a sprite animation should advance by comparing its current horizontal and vertical screen positions against expected ranges derived from camera offsets, then copies four frames of word-pair data from a source table into two destination buffers spaced 8000 bytes apart, increments an animation counter, adds to a global timer, and calls another routine with arguments two and sixteen.
- `update_screen_scroll_and_refresh`: Checks a global flag and a mode word, computes scroll offsets from camera coordinates and viewport dimensions, then iterates through a table of eight-byte entries to test whether any entry falls within the visible screen area.
- `check_map_object_screen_bounds`: Iterates through map object entries starting at offset 12 of a global structure, checking if each object's type, vertical position, and horizontal extent fall within screen boundaries relative to camera coordinates.
- `frag_moveq_bsr_move_andi_addi_or_bra`: Short code fragment that loads 10 into d0, then calls another routine, then copies d0 to d1, then masks d0 with 3855, then adds 32 to d1, then masks d1 with 240, then merges d1 into d0, then loads 10 into d1, then jumps to another point in the code.
- `update_bitplane_masks`: Reads a global flag; if bit 0 is set, computes three inverted 16-bit masks by OR-ing groups of four words from a source table at offset 5036 and negating each result.
- `update_display_and_mask`: If a global flag is nonzero, computes two decimal values from global variables, writes them as ASCII digit pairs into two display buffers, and calls a text-drawing routine for each.
- `clear_and_copy_tiles`: Clears tile data at multiple offsets (base, 8064, 15744, 23424) across an 8-by-4 grid in two memory regions separated by offset 6148, then conditionally copies four words per tile from a source table into both regions for up to five iterations based on a global variable.
- `update_typewriter_text_buffer`: Advances a typewriter-style cursor through a text source, copying characters one at a time into a 34-byte buffer at a fixed address while managing three state words (active flag, direction sign, and character index) to handle forward and backward scrolling.
- `store_dma_pointers_and_configure`: Stores the pointer from a0 into a global variable, and if a second global variable is zero also stores the same pointer there and calls another routine with d0 set to 11 and d1 set to 16 to configure audio DMA channels.
- `unpack_nibbles_to_buffer`: Extracts four nibbles from the low word of d0 by masking the low 4 bits and shifting right, uses each nibble as an index into a lookup table, and stores the resulting bytes into a buffer in reverse order via a loop of 4 iterations, then calls another routine.
- `increment_bcd_score_display`: Reads a 16-bit value from a global counter, adds it to a running total, converts the result into five ASCII digit characters stored in a display buffer with leading-space suppression and carry propagation, then decrements a delay counter and calls a text-rendering routine.
- `process_event_dispatch_table`: Reads a type field from a global event structure and dispatches through a jump table of up to seven cases, decrementing countdown timers on active entries, allocating new entries from a free-list pointer, and writing computed values into audio channel parameter tables at fixed offsets.
- `clear_bitmask_table_entries`: Stores the value 3 into a global word and sets an adjacent global word to all-ones, then loops four times writing all-ones (65535) at offsets 0, 40, and 80 bytes into two separate tables pointed to by global pointers, advancing each pointer by 2 bytes per iteration.
- `merge_and_store_pixels`: Merges pixel data from multiple sources using bitwise OR and AND operations, then stores the results to specified memory locations.
- `process_object_transition_timer`: Decrements a global timer byte and returns if nonzero; otherwise scans an object table for entries with type 5 whose computed screen position matches the camera, stores matched indices, sets transition speed values (20 or 24) based on a direction flag, then runs two loops of thirteen sub-calls each over a counter cycling through forty iterations to process the full scene transition.
- `update_entity_positions_and_audio`: Updates entity positions by reading direction flags and adjusting coordinates with offsets of 4 or 72, then configures audio DMA channels for each active entity by calling a setup routine with channel indices derived from entity data.
- `update_collision_data`: Updates position and status information for multiple collision entries by calculating offsets into data tables and storing results in structured records, then decrements a global counter with bit manipulation before processing additional entry types from separate table bases.
- `frag_moveq_bra_lea_move_tst_rts`: Short code fragment that loads 0 into d0, then jumps to another point in the code, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then tests d0, then returns.
- `advance_level_and_setup_viewports`: Advances a two-entry animation phase counter with wraparound at four, writes a command block of seven words including a frame index and a negative offset, then calls a viewport setup routine four times to configure scrolling regions by computing offsets from per-entry indices multiplied by stride constants (960, 480, 320) into two parallel data tables.
- `frag_move_bra_2`: Short code fragment that copies d0 to the memory at an offset from a0, then copies d4 to the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then copies a1 to the memory at an offset from a0, then copies a6 to the memory at an offset from a0, then jumps to another point in the code.
- `render_digit_counter_display`: Loops 49 times, incrementing a two-digit decimal counter stored in a global variable and resetting it when the ones digit reaches colon.
- `run_game_initialization_sequence`: Calls multiple setup routines in sequence, including audio channel setup and palette fade.
- `frag_moveq_bra_lea_move_tst_rts_2`: Short code fragment that loads 0 into d0, then jumps to another point in the code, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then tests d0, then returns.
- `initialize_game_state`: Clears global flags, copies an 8000-word block between two buffers, initializes multiple sprite or object tables by iterating entries with stride 4 and 8 bytes to set IDs or zero them out, sets default configuration values for audio channels and game parameters, then calls subroutines to load graphics palettes and configure hardware.
- `decode_disk_sector_data`: Sets up disk DMA parameters including channel enable, data source address at work RAM offset 768, sync value, and various hardware registers, then waits for a specific interrupt.
