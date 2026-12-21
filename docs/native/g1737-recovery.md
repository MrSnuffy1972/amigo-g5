# Game 1737 (vroom - graphic and qwerty keyboard fix (1992)(yakoul)[req. vroom]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01737). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901225 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 28 raw-word lines |
| Functions named and described | pass, 183 of 183 named (0 author symbols), 183 of 183 described (64 by rule, 82 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 81 of 82 (98.78%) |
| Recovered without load address (counted in proof 1, flagged) | 522240 bytes, 144 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2459 of 2459 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 232 |
| code | 2286 |
| data | 107608 |
| padding | 1083 |
| unused | 790016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:VROOM.TXT | 2 | 25 | 2 |
| Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:BOOT | 1 | 559 | 33 |
| Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:VROOM#unpacked (raw code file, load address unknown) | 1 | 1855 | 144 |

## Cases handled

- vroom - graphic and qwerty keyboard fix (1992)(yakoul)[req. vroom]/Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:VROOM: Action Replay II (ARPF) Data Cruncher (xfd)-packed, unpacked with ancient (94022 -> 522240 bytes)
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 0)
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- vroom - graphic and qwerty keyboard fix (1992)(yakoul)[req. vroom]/Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:VROOM#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- 1 never-loaded region(s), 522240 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:VROOM.TXT

- `open_dos_library_then_close`: Opens a library through the system library table, and when the open fails the decompiled body ends in bad instruction data.
- `move_keyboard_data`: Copies longword values from multiple global variables and local memory locations onto the stack, then moves three values from the stack back to a register, and finally swaps the upper and lower words of that register.

### Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:BOOT

- `validate_and_launch_named_file`: Parses a file name from the command line, opens that file through the DOS library, and checks that its first four bytes match a fixed tag and that its size fits in memory.
- `disable_hardware_copy_loader`: Writes values that clear the DMA and interrupt enable bits, copies 2 KB of code into a low memory location and jumps there.
- `print_usage_message`: Writes the usage text 'aload filename' through the output library routine and returns zero.
- `copy_block_table_then_call`: Walks a table of destination pointers and byte counts, copying bytes from a source region into each destination until it reaches an end marker.
- `set_register_and_branch`: Sets register d0 to negative 256 and branches to another location.
- `copy_words_skipping_sentinel`: Walks a range of word offsets from a fixed start to a fixed end, skipping entries that equal a sentinel value and copying the other words through a helper.
- `relay_single_routine_call`: Calls one routine and returns.
- `do_nothing_return`: This routine contains no instructions and simply returns without modifying any data.
- `search_three_word_table`: Scans a table of three-word entries for the input word and returns on a match.
- `patch_shift_opcode_copy_blocks`: Chooses one of three instruction encodings, a no-operation or one of two shift instructions, based on a computed value, and stores it in a shared global.
- `swap_memory_blocks`: Swaps 486 longwords between two memory locations using a loop, then branches to another routine.
- `patch_shift_opcode_copy_blocks_2`: Chooses one of three instruction encodings, a no-operation or one of two shift instructions, based on a computed value, and stores it in a shared global.
- `unpack_backward_bitstream_block`: Decodes a packed block backwards from an end pointer using the bit-reader helpers.
- `decode_literal_bytes_backwards`: Decodes a count of literal bytes backwards by reading bits through the bit-reader helpers, then copies runs of earlier output in a loop until a final flag ends it.
- `decode_literal_bytes_entry`: Sets a count of eight, decodes that many bytes by reading eight bits each through the bit reader, and continues into the same literal and copy loop as its neighbour.
- `unpack_bitstream_control_step`: Decodes one control step of a bit-packed stream backwards, copying a run of earlier output or a literal byte through the bit-reader helpers.
- `unpack_packed_stream_entry`: Enters the packed-stream decoder after a run copy and continues the same control loop as its neighbour.
- `store_word_argument_to_global`: Stores its word argument into a shared global and returns.
- `execute_four_instructions`: This routine executes four instructions and then returns to its caller.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `unpack_and_patch_data`: Copies a block of data from one location to another using a loop, clears a global variable, calls unpack_backward_bitstream_block, writes several values to custom hardware registers, performs a 25-iteration loop to swap longwords between a table and another location, and finally jumps to an address from a table.
- `write_cia_register_bytes`: Copies table bytes into CIA register locations at a fixed stride, sets two interrupt control bits and a value, then sets a shared global to a fixed value and jumps through a pointer to a handler.
- `load_blitter_registers_from_globals`: Copies ten shared values into the blitter pointer, modulo, control and data registers.
- `poll_port_bit_set_flags`: Clears a flag bit in a shared port byte, then while an input bit is set, sets the flag and calls a helper.
- `wait_set_disk_control_flag`: Calls a helper repeatedly until it returns zero, then clears bit two in a shared byte and sets it again when a bit of a pointed-to byte is clear.
- `spin_forever_idle_loop`: The body is an infinite loop with no work, so once entered it never returns.
- `set_clear_control_bits_call`: Clears bits three and one of a control byte through a pointer, clears bit zero and then sets bits zero and three, and calls a helper routine.
- `set_control_bits_then_call`: Clears bit three of a control byte through a pointer, sets bit one, clears then sets bit zero, sets bit three, and calls a helper routine.
- `initialize_hardware_pointers`: Loads three addresses into registers a0, a1, and a5, then branches to another routine.
- `install_handler_and_fill_memory`: Copies a block of table words into fixed memory locations, stores a handler pointer, and sets the top bit on three custom chip registers.
- `enable_interrupt_then_fill_memory`: Sets the top bit on three custom chip registers to enable them, waits for a video frame flag, then fills a memory range with a constant word.
- `fill_range_and_restore_registers`: Fills a memory range with a constant word and then writes three saved values back into custom chip registers.

### Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.

### Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:VROOM#unpacked (raw code file, load address unknown)

- `configure_hardware_and_interrupts`: Sets several global pointers, configures hardware registers for display and DMA, populates a table with four 32-bit values, clears sixteen bytes starting at a hardware register through a loop, updates two global variables using the contents of a hardware register, stores six addresses into a table, and modifies the interrupt enable register.
- `configure_dma_interrupts`: Configures DMA and interrupt control registers (DMACON, INTENA, INTREQ) to set up hardware channels for audio or blitter operations.
- `copy_word_data_blocks`: Copies 19 words from five source blocks into a destination buffer pointed to by a4, advancing the source pointer by 6 bytes per word within each block and jumping between blocks at fixed offsets of 1120 bytes.
- `frag_lea_tst_bne_moveq_move_rts`: Short code fragment that loads the address of a location in the code into a5, then tests the memory at a5, then branches if the last result was not zero, then loads 2 into d0, then copies 1 to the memory at a5, then returns.
- `frag_lea_tst_bge_moveq_move_rts`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the comparison was greater or equal, then loads 4 into d0, then copies 1 to the memory at an offset from a5, then copies 4 to a fixed memory address, then copies 512 to a fixed memory address (2 times in a row), then returns.
- `frag_tst_bge_moveq_move_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the comparison was greater or equal, then loads 6 into d0, then copies 1 to the memory at an offset from a5, then copies 8 to a fixed memory address, then copies 1024 to a fixed memory address (2 times in a row), then returns.
- `frag_move_cmp_bge_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with the memory at an offset from a0, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `update_audio_period_tables`: Updates the audio period table at a fixed memory address based on a frequency index, then writes the resulting values to the AUD0PER hardware register.
- `update_audio_period_smoothly`: Loads a target pitch value from a global variable into d7, compares it with the current pitch at offset 2 of a structure pointed to by a3, and returns if they match.
- `frag_asr_sub_move_bra`: Short code fragment that shifts d7 right by 2, then subtracts d7 from d2, then copies d2 to the memory at an offset from a3, then does the same 2 steps again (2 more times), then jumps to another point in the code.
- `update_audio_channel_one_period`: Reads a target pitch from offset 2 of a structure in a3 and compares it with the current pitch at offset 4, shifting three words down within the structure if they differ.
- `frag_subi_add_move_bra`: Short code fragment that subtracts 72 from d7, then adds d7 to d7, then copies an indexed entry from a0 to a fixed memory address, then jumps to another point in the code.
- `update_audio_period_and_volume`: Tests a global flag; if zero it writes an indexed word from a0 into the AUD0PER register, otherwise it clears the flag, clamps an index in d7 to a minimum of 0, writes a period value from a table at a0 to AUD0PER and a volume value to a global variable, then sets INTREQ and INTENA registers.
- `frag_add_move_clr_rts`: Short code fragment that adds d7 to d7, then copies an indexed entry from a0 to a fixed memory address, then clears a fixed memory address, then returns.
- `update_audio_period_and_volume_registers`: Processes two parallel voice-envelope structures pointed to by PC-relative addresses, each containing a target pitch, current pitch, slide rate, and volume fields.
- `update_audio_channel_two_period_2`: Loads a data structure via PC-relative addressing into a3, clears d6, and compares the target pitch at offset 2 with the current pitch at offset 0.
- `frag_move_tst_beq_bra`: Short code fragment that copies d7 to the memory at an offset from a3, then tests d6, then branches if the last result was zero, then copies d7 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_sub_bge_subq_asr_addq_bra`: Short code fragment that copies d7 to the memory at an offset from a3, then copies d7 to d2, then subtracts the memory at an offset from a3 from d7, then branches if the comparison was greater or equal, then subtracts 1 from d7, then shifts d7 right by 2, then adds 1 to d7, then jumps to another point in the code.
- `frag_asr_sub_move_bra_2`: Short code fragment that shifts d7 right by 2, then subtracts d7 from d2, then copies d2 to the memory at an offset from a3, then does the same 2 steps again (2 more times), then jumps to another point in the code.
- `update_audio_channel_two_period`: Loads a data structure via PC-relative address into a3, clears d6, shifts three words within the structure when two fields differ, then if the first field is non-negative masks it to even and reads a period from a table at a fixed address into AUD2PER, and writes a volume computed as 40 minus a byte from the structure into AUD2VOL.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 1999 to a fixed memory address, then returns.
- `update_audio_channel_three_period_2`: Updates the audio channel three state by comparing a target pitch word at offset 0 of the structure in a3 with the current pitch at offset 2; when they differ it shifts three pitch words within the structure and sets a changed flag in d6.
- `frag_move_tst_beq_bra_2`: Short code fragment that copies d7 to the memory at an offset from a3, then tests d6, then branches if the last result was zero, then copies d7 to the memory at an offset from a3, then jumps to another point in the code.
- `store_and_adjust_index_value`: Stores d7 into offset 14 of the structure in a3, copies d7 to d2, subtracts the value at offset 8 of a3 from d7, and if the result is negative decrements d7 by 1 then shifts it right by 2 bits and adds 1 before branching onward.
- `frag_asr_sub_move_bra_3`: Short code fragment that shifts d7 right by 2, then subtracts d7 from d2, then copies d2 to the memory at an offset from a3, then does the same 2 steps again (2 more times), then jumps to another point in the code.
- `update_audio_channel_three_period`: Loads a data structure via PC-relative address into a3, clears d6, shifts three words within the structure when two fields differ, then if the first field is non-negative masks it to even and reads a period from a table at a fixed address into AUD3PER, and writes a volume computed as 40 minus a byte from the structure into AUD3VOL.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 1999 to a fixed memory address, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `handle_audio_dma_trigger`: Checks a global flag and if set, writes a value to the AUD0PER register and selects an audio sample offset from a table into the AUD2LCH register.
- `frag_movea_move_lea_movem_rte`: Short code fragment that copies an address to a0, then copies a location in the code to d0, then loads the address of a location in the code into a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then copies the memory at a1 to the memory at a0, then copies 1 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_lsr_lea_tst_bgt_move_movea_lsl_bra`: Short code fragment that shifts d0 right by 1, then loads the address of a location in the code into a0, then tests the memory at a0, then branches if the comparison was greater, then copies 1 to the memory at a0, then copies an address to a0, then shifts d0 left by 3, then copies a location in the code to an indexed entry from a0, then copies 50 to an indexed entry from a0, then jumps to another point in the code.
- `manage_interrupt_requests`: Manipulates the INTENAR and INTREQR registers to acknowledge or clear specific interrupt requests while preserving DMA state.
- `dispatch_blitter_interrupt_handler`: Saves registers d0-d1 and a0-a1 on the stack, reads INTENAR and tests bit 14; if set it ANDs with INTREQR, shifts right by 6 and masks to select one of four blitter interrupt bits, writes the corresponding single-bit mask to INTREQ to acknowledge, then computes an offset into a jump table and jumps to the handler via a0.
- `frag_movem_rte`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `frag_subi_bge_addi_rts`: Short code fragment that subtracts 148 from d6, then branches if the comparison was greater or equal, then adds 148 to d6, then returns.
- `compute_quadratic_expression_in_d6`: Preserves d0 on the stack, computes 730 minus d6 multiplied by d6 as an unsigned product, doubles it, rotates left by 6, masks to 6 bits, adds the result to d6 initialized to 112, then subtracts the high word of the product shifted left by 2 from d6, and restores d0 before returning.
- `frag_movem_lea_move_btst_beq_and_movea`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies a fixed memory address to d0, then tests bit 14 of d0, then branches if the last result was zero, then masks d0 with a fixed memory address, then tests bit 3 of d0, then branches if the last result was zero, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `frag_movem_rte_2`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `dispatch_blitter_bit_six_interrupt`: Saves d0 and a0 on the stack, reads INTENAR and tests bit 14; if set it ANDs with INTREQR and tests bit 6, and if that bit is also set it pushes a6, writes 64 to INTREQ to acknowledge the blitter interrupt, loads a pointer from a global address into a0, fetches a handler address through that pointer into a6, and jumps to it.
- `frag_btst_beq_lea_move_movea_jmp`: Short code fragment that tests bit 5 of d0, then branches if the last result was zero, then loads the address of a location in the code into a0, then copies 32 to a fixed memory address, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `frag_btst_beq_lea_move_movea_jmp_2`: Short code fragment that tests bit 4 of d0, then branches if the last result was zero, then loads the address of a location in the code into a0, then copies 16 to a fixed memory address, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `frag_movem_rte_3`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `restore_register_and_return`: Pops a 32-bit value from the stack into a register and returns.
- `process_cia_keyboard_input`: Reads the CIA keyboard data register, rotates the bits to decode the scan code, and updates a global key mapping table based on specific key comparisons.
- `handle_cia_keyboard_interrupt`: Reads the CIAA peripheral data register into d0, tests bit 3, and branches away if it is clear.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65 to the memory at an offset from a0, then copies 90 to the memory at an offset from a0, then copies 81 to the memory at an offset from a0, then copies 87 to the memory at an offset from a0, then copies 77 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 81 to the memory at an offset from a0, then copies 87 to the memory at an offset from a0, then copies 65 to the memory at an offset from a0, then copies 90 to the memory at an offset from a0, then copies 77 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_movea_move_cmpi_bne_bge_addq_bra`: Short code fragment that copies a location in the code to a0, then copies d0 to the memory at an offset from a0, then compares d0 with 78, then branches if the last result was not zero, then compares a fixed memory address with 3, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_tst_ble_subq_bra`: Short code fragment that compares d0 with 79, then branches if the last result was not zero, then tests a fixed memory address, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_bge_addq_bra`: Short code fragment that compares d0 with 76, then branches if the last result was not zero, then compares a fixed memory address with 3, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `handle_keyboard_m_key_interrupt`: Checks if the key code in d0 equals 'M' and decrements a global counter at offset 3a63e if it is positive, then clears the CIAA serial data register.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `dispatch_state_machine_action_handler`: Stores 4 into a global state variable and returns.
- `dispatch_indexed_jump_table_entry`: Reads an index from a global variable and branches if negative; otherwise stores -1 back to that variable, loads a long word from a table indexed by the value into another global, then conditionally assembles d1 from two consecutive 16-bit globals or copies a single global.
- `frag_move_blt_lea_moveq_bsr_rts_2`: Short code fragment that copies a location in the code to d1, then branches if the comparison was less, then loads the address of a location in the code into a1, then loads 3 into d0, then copies 8000 to d3, then calls convert_nibbles_to_bytes, then copies an address to a fixed memory address, then returns.
- `dispatch_state_handler`: Loads a function pointer from a jump table using a global state index stored in memory and performs an indirect jump to execute the corresponding handler.
- `frag_move_blt_lea_moveq_bsr_rts`: Short code fragment that copies a location in the code to d1, then branches if the comparison was less, then loads the address of a location in the code into a1, then loads 1 into d0, then copies 16000 to d3, then calls another routine, then copies an address to a fixed memory address, then returns.
- `dispatch_table_entry_callback`: Tests a global word at 34052 and skips if negative, otherwise increments a global long at 34048 by 2.
- `copy_pending_data_words_to_buffer`: Reads a global value into d1 and if non-negative calls a subroutine with d0 equal to 3, d3 equal to 8000, and a1 pointing to a PC-relative table, then clears that global to -1.
- `convert_nibbles_to_bytes`: Iterates through a source buffer of 16-bit words, extracts 4-bit nibbles, subtracts two from each, and packs them into bytes in a destination buffer using a loop.
- `clamp_nibble_values_in_loop`: Stores a fixed address into two global pointers, then loops 15 times reading 16-bit words from memory.
- `frag_move_bge_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then branches if the comparison was greater or equal, then copies the memory at an offset from a7 to a fixed memory address, then returns.
- `load_color_registers`: Loops fifteen times to read 16-bit color values from a source pointer, masks the lower three bits of each value, and writes them sequentially to the COLOR00 hardware register block.
- `copy_masked_palette_entries`: Reads a pointer from the stack argument area, then loops 16 times reading 16-bit words from that pointer.
- `load_disk_track_with_retry`: Writes a global value to a hardware register offset, sets Blitter control registers, tests bit 1 of a status byte, and if set calls a disk track loading routine with retry logic.
- `frag_movem_bsr_movea_move_dbra_rts`: Short code fragment that saves registers on the stack, then calls store_params_and_dispatch_callback, then copies an address to a0, then copies 512 to a1, then copies 22 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `poll_timer_flag_with_timeout`: Sets a countdown to nine and polls a status bit until it becomes set or the count runs out, then leaves the status variable at a fixed value.
- `initialize_disk_drive_and_load_track`: Clears two global variables, then configures the CIAB data direction register through a series of bitwise operations.
- `wait_for_joystick_button`: Enters a loop that checks bit 5 of the CIAA control register and returns when it is cleared, setting d0 to zero.
- `initialize_disk_drive_parameters`: Calculates disk geometry parameters by dividing a global value and writing the results to specific offsets in the DSKLEN and CIAB_PRB hardware registers.
- `frag_movem_sf_move_movea_add_cmpi_bcs_s`: Short code fragment that saves registers on the stack, then clears a fixed memory address, then copies a location in the code to d7, then copies a location in the code to a0, then copies a location in the code to d0, then adds a location in the code to d0, then compares d0 with an address, then branches if the carry flag is set, then subtracts an address from d0, then jumps to another point in the code.
- `compute_track_and_reset_disk_dma`: Subtracts 10664 from d0, divides by 5632, and stores the low byte into a global variable; then calls another routine, extracts the high word of d0, divides it by 512, and swaps the result into d1.
- `load_disk_track_data_with_retry`: Writes a global value to a hardware register offset, sets Blitter control registers, tests bit 1 of a status byte and if set calls a disk initialization subroutine that may branch back.
- `frag_st_bra`: Short code fragment that sets a fixed memory address to all ones, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `deinterleave_bitplane_data`: Processes chip memory in a loop, extracting alternating bits from two longwords using a mask, combining them into single bytes, and storing the result in an output table.
- `deinterleave_bitplane_chunks`: Calls a helper twice to obtain an index and a checksum, then loops 128 times shifting each of two interleaved 32-bit words left by one and OR-ing the extracted bits back, accumulating XOR parity.
- `frag_move_and_lsl_or_rts_movem`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_move_lea_bclr_bra`: Short code fragment that saves registers on the stack, then copies d0 to d6, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then clears bit 7 of the memory at a1, then jumps to another point in the code.
- `process_directional_input`: Tests a global byte at offset a fixed address for sign; if negative, checks bit 4 of the value in a2 and either calls a helper routine or clears the global byte to zero.
- `frag_bset_bclr_tst_bpl_btst_beq_bsr_bra`: Short code fragment that sets bit 3 of the memory at a1, then clears bit 3 of the memory at a1, then tests a fixed memory address, then branches if the last result was not negative, then tests bit 4 of the memory at a2, then branches if the last result was zero, then calls frag_bset_bra, then jumps to another point in the code.
- `frag_clr_move_lsr_cmp_beq_bcs_bsr_addq`: Short code fragment that clears a fixed memory address, then copies d6 to d0, then shifts d0 right by 1, then compares d0 with a location in the code, then branches if the last result was zero, then branches if the carry flag is set, then calls process_secondary_event_handler, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_subq_bra`: Short code fragment that calls frag_bset_bra, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `set_and_mask_byte`: Sets bit 2 in a byte at a pointer and may clear bit 2 in that same byte based on a bit test of d6, then restores registers and returns.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `process_secondary_event_handler`: A large 309-instruction routine called from two sites, structurally similar to another handler in the same code region.
- `load_track_and_decode_bitstream`: Initializes frequency-related globals (including setting one to 1000 and clearing two others), aligns a counter to even, calls process_directional_input, then reads a null-terminated header string from the input stream; if the header is empty it copies longwords into a destination buffer, otherwise it branches to another routine for further processing.
- `decode_bitstream_build_frequency_table`: Reads a header string of longwords terminated by -1 from the input stream pointed to by a4, then decodes a bit-packed run-length stream using a shift count and mask derived from a control byte, expanding runs into a 256-byte output buffer.
- `scan_and_store_max_byte`: Scans up to 256 bytes from the buffer pointed to by a1, tracking the largest non-zero byte value in d1; stores that maximum byte into the output buffer at a0, writes the scan position as a word into the table at a2, clears the corresponding entry at a3 indexed by position, increments the count in d5, and branches back to the outer loop.
- `build_and_sort_word_frequency_table_2`: Builds a word frequency table by storing bytes from the stack into global variables and saving the stack pointer, then sorts the table entries based on their frequency counts using an insertion sort algorithm.
- `build_and_sort_word_frequency_table`: Stores bytes from the stack into global variables and saves the stack pointer.
- `shift_entries_in_word_table`: Reads a count from a global variable, stores its double as a byte offset back into that variable, then shifts word entries downward within a 512-byte-stride table by copying each entry to the next slot and its companion at offset 512.
- `frag_cmpi_beq_rts`: Short code fragment that compares d2 with 65535, then branches if the last result was zero, then returns.
- `update_global_pointers`: Calculates an offset from a value in d0, clears two global longwords, copies two words from a table into two other global locations, and then performs a loop that adds values from the table to a pointer before storing the result in a global longword and returning.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `decode_arithmetic_run_lengths_2`: Decodes run-length-coded data from a bitstream buffer pointed to by a0, reading 16-bit words and rotating them left one bit at a time into d4 with a 16-bit refill counter in d5.
- `decode_arithmetic_run_lengths`: Reads 16-bit words from the bitstream buffer at a0, rotating them left one bit at a time into d4 with a 16-bit refill counter in d5, and decodes unary run lengths by walking two signed-offset tables (pointers restored from a5 and a6) until a non-negative entry is found.
- `decode_bitstream_write_output_bytes`: Reads 16-bit words from the bitstream buffer at a0, rotating them left one bit at a time into d4 with a 16-bit refill counter in d5, and uses signed run-length values fetched from the table at a3 to advance the position pointer a2.
- `rotate_long_and_advance_pointers`: Advances a2 by d3 words, rotates a 32-bit register left by one bit, decrements a counter with dbra, swaps halves of that register while loading two more words from separate source pointers via post-increment addressing, then conditionally branches backward or compares a loaded word against minus one to decide whether to branch forward.
- `store_params_and_dispatch_callback`: Stores d1, a0, and a1 into global variables, then compares d0 against a stored global value and returns if they match.
- `handle_input_dispatch_mechanism`: A 42-instruction routine reached by PC-relative address that is called from one unnamed routine.
- `frag_movem_move_lea_moveq_movea_cmpi_bn`: Short code fragment that saves registers on the stack, then copies an address to d7, then loads the address of a location in the code into a1, then loads 11 into d6, then copies a2 to a0, then copies a2 to a3, then compares the memory at a0 with 17545, then branches if the last result was not zero, then adds 2 to a0, then jumps to another point in the code.
- `deinterleave_bitplane_chunks_variant`: Calls a disk-track handler twice to get an index and checksum, validates the index is at most 10, then loops 128 times de-interleaving two 32-bit words by shifting left and OR-ing extracted bits while accumulating XOR parity.
- `load_disk_track_variant_handler`: Writes a global value to a hardware register offset, sets Blitter control registers, tests bit 1 of a status byte, and if set calls a variant disk track loading routine.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_bsr_movea_move_dbra_rts_2`: Short code fragment that saves registers on the stack, then calls store_params_and_dispatch_callback_2, then copies an address to a0, then copies 512 to a1, then copies 22 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `poll_timer_flag_with_timeout_2`: Sets a countdown to nine and polls a status bit until it becomes set or the count runs out, then leaves the status variable at a fixed value.
- `reset_disk_drive_hardware`: Clears two global variables, then configures the CIAB data direction register by setting bits 0, 3, 4, 5 and 7 while clearing bits 2 and 6.
- `wait_for_joystick_button_2`: Enters a loop that checks bit 5 of the CIAA control register and returns when it is cleared, setting d0 to zero.
- `configure_disk_geometry_and_blitter`: Sets bits in the CIA port B register at address a fixed address, then saves all registers, clears a global flag, computes a value by dividing a sum of two globals against constants an address or 16568, stores the quotient as a byte into a global variable, calls a disk initialization subroutine, divides again by 512, and writes four word values to offsets in the Blitter registers at a fixed address.
- `save_registers_and_compare_address`: Pushes all data and address registers onto the stack, clears a byte in a global variable, loads three values from PC-relative globals into d7, a0, and d0, adds one of those globals to d0, then compares the sum against an address decimal; if below it branches forward, otherwise subtracts an address decimal and falls through.
- `compute_track_and_reset_disk`: Computes a track number by subtracting 10664 from d0, dividing by 5632, and storing the quotient as a byte in a global variable, then calls another routine.
- `load_disk_track_data_variant`: Writes a global value to a hardware register offset, sets Blitter control registers, tests bit 1 of a status byte and if set calls a different disk initialization subroutine that may branch back.
- `frag_st_bra_2`: Short code fragment that sets a fixed memory address to all ones, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `deinterleave_bitplane_chip_memory`: Saves all registers, loads mask a fixed address into d7, then loops up to 12 times reading two longwords from chip memory separated by 512 bytes, masking each with the alternating-bit pattern, XORing them together for a parity check, combining them via shift and OR into a single longword written back to the first location.
- `deinterleave_bitplane_chip_memory_2`: Calls another routine twice to obtain an offset and a seed value, then loops 128 times reading pairs of longwords 512 bytes apart from the buffer in a0, masks each with d7, XORs them into a running parity accumulator, shifts one left by 1 bit and ORs the other into it, and writes the result back to the buffer.
- `frag_move_and_lsl_or_rts_movem_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_move_lea_bclr_bra_2`: Short code fragment that saves registers on the stack, then copies d0 to d6, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then clears bit 7 of the memory at a1, then jumps to another point in the code.
- `navigate_menu_selection_loop`: Tests a global byte at a fixed address for sign; if non-negative it clears the byte, then enters a loop that reads bit 4 of a register in a2 and compares half of d6 against the global counter.
- `frag_bset_bclr_tst_bpl_btst_beq_bsr_bra_2`: Short code fragment that sets bit 3 of the memory at a1, then clears bit 3 of the memory at a1, then tests a fixed memory address, then branches if the last result was not negative, then tests bit 4 of the memory at a2, then branches if the last result was zero, then calls frag_bset_bra_2, then jumps to another point in the code.
- `frag_clr_move_lsr_cmp_beq_bcs_bsr_addq_2`: Short code fragment that clears a fixed memory address, then copies d6 to d0, then shifts d0 right by 1, then compares d0 with a location in the code, then branches if the last result was zero, then branches if the carry flag is set, then calls process_large_event_handler, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_subq_bra_2`: Short code fragment that calls frag_bset_bra_2, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `set_and_mask_byte_2`: Sets bit 2 in a byte at a pointer and may clear bit 2 in that same byte based on a bit test of d6, then restores registers and returns.
- `set_repeated_bitmask_byte`: Reads a 16-bit word from a global variable and stores it into a global byte at address a fixed address, then applies seven successive OR-immediate operations to register d7 with the values 146, 210, 18, 82, 146, 210, and 18 in sequence, progressively setting bits in the low byte of d7.
- `frag_bset_bra_2`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `process_large_event_handler`: A large 309-instruction routine called from two sites that processes events or input data.
- `decode_bitpacked_key_frequency_table_2`: Reads an index byte from a global table using d0, stores the corresponding long from a jump table into a global variable, sets another global to 1000, clears two globals, rounds a0 up to even and stores it in a global pointer, then calls navigate_menu_selection_loop.
- `decode_bitpacked_key_frequency_table`: Copies a null-terminated string of up to four bytes from the parameter area pointed to by a4 into a global buffer, then reads a control byte whose low three bits give the shift amount and whose upper five bits give the number of entries.
- `scan_unique_byte_values`: Scans up to 256 bytes from the buffer in a1, tracking the maximum byte value in d1 and the count of non-zero bytes in d0, then stores the maximum as a byte into the output buffer in a0 and the count as a word into the table at a2, clears the corresponding entry in the array indexed by a3, increments the element counter in d5, and branches back to the outer loop.
- `build_sorted_key_frequency_table_2`: Reads two bytes from the parameter area pointed to by a4 into global variables, stores the current a4 value in another global, then fills a 256-entry frequency table by counting occurrences of each byte value relative to a base offset, and sorts the entries in descending frequency order using an insertion sort that swaps adjacent pairs of 16-bit counts and their associated indices.
- `build_sorted_key_frequency_table`: Reads two bytes from the parameter area pointed to by a4 into global variables, stores the current a4 value in another global, then fills a 16-entry word table at a local buffer with -1 as sentinel.
- `shift_word_entries_downward`: Reads a count from d2, stores its double as a byte offset into a global variable, then adjusts a pointer by that offset.
- `frag_cmpi_beq_rts_2`: Short code fragment that compares d2 with 65535, then branches if the last result was zero, then returns.
- `update_global_pointers_2`: Calculates an offset from a value in d0, clears two global longwords, copies two words from a table into two other global locations, and then performs a loop that adds values from the table to a pointer before storing the result in a global longword and returning.
- `frag_tst_bne_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `decode_arithmetic_coded_tokens_2`: Calls a menu selection routine, then decodes arithmetic-coded tokens by reading bits one at a time from a bitstream in a0 (refilling a 16-bit register every 16 bits), comparing each decoded value against cumulative frequency thresholds from two lookup tables to select symbols, and writing the resulting bytes sequentially into an output buffer pointed to by a global variable.
- `decode_arithmetic_coded_tokens`: Decodes arithmetic-coded tokens by reading bits one at a time from a bitstream at a0 (refilling d4 every 16 bits via d5), comparing each decoded value against cumulative frequency thresholds in the table pointed to by a3/a6, and writing the resulting symbol byte from a lookup table through a1 while decrementing the remaining count in d2.
- `decode_arithmetic_bitstream_tokens`: Reads 16-bit words from a bitstream at a0, extracting one bit per iteration via rotate-left through d4 with a 16-bit refill counter in d5.
- `rotate_and_load_words_loop`: Advances a pointer in a2 by d3, rotates d4 left by one bit, then loops via dbra on d5.
- `store_params_and_dispatch_callback_2`: Stores d1, a0, and a1 into global variables, then compares d0 against a stored global value and returns if they match.
