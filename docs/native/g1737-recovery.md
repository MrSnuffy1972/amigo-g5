# Game 1737 (vroom - graphic and qwerty keyboard fix (1992)(yakoul)[req. vroom]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01737). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901225 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 28 raw-word lines |
| Functions named and described | pass, 80 of 80 named (0 author symbols), 80 of 80 described (16 by rule, 35 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 81 of 82 (98.78%) |
| Recovered without load address (counted in proof 1, flagged) | 522240 bytes, 41 functions |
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
| Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:VROOM#unpacked (raw code file, load address unknown) | 1 | 1855 | 41 |

## Cases handled

- vroom - graphic and qwerty keyboard fix (1992)(yakoul)[req. vroom]/Vroom - Graphic and Qwerty Keyboard Fix (1992)(Yakoul)[req. Vroom].adf:VROOM: Action Replay II (ARPF) Data Cruncher (xfd)-packed, unpacked with ancient (94022 -> 522240 bytes)
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 0)
- prefix run f100 ignored: it logged 75 PCs the canonical run never executed (not a prefix of it)
- prefix run f50 ignored: it logged 75 PCs the canonical run never executed (not a prefix of it)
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

- `configure_dma_interrupts`: Configures DMA and interrupt control registers (DMACON, INTENA, INTREQ) to set up hardware channels for audio or blitter operations.
- `update_audio_period_tables`: Updates the audio period table at a fixed memory address based on a frequency index, then writes the resulting values to the AUD0PER hardware register.
- `update_audio_period_and_volume_registers`: Processes two parallel voice-envelope structures pointed to by PC-relative addresses, each containing a target pitch, current pitch, slide rate, and volume fields.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `handle_audio_dma_trigger`: Checks a global flag and if set, writes a value to the AUD0PER register and selects an audio sample offset from a table into the AUD2LCH register.
- `frag_movea_move_lea_movem_rte`: Short code fragment that copies an address to a0, then copies a location in the code to d0, then loads the address of a location in the code into a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then copies the memory at a1 to the memory at a0, then copies 1 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_lsr_lea_tst_bgt_move_movea_lsl_bra`: Short code fragment that shifts d0 right by 1, then loads the address of a location in the code into a0, then tests the memory at a0, then branches if the comparison was greater, then copies 1 to the memory at a0, then copies an address to a0, then shifts d0 left by 3, then copies a location in the code to an indexed entry from a0, then copies 50 to an indexed entry from a0, then jumps to another point in the code.
- `manage_interrupt_requests`: Manipulates the INTENAR and INTREQR registers to acknowledge or clear specific interrupt requests while preserving DMA state.
- `process_cia_keyboard_input`: Reads the CIA keyboard data register, rotates the bits to decode the scan code, and updates a global key mapping table based on specific key comparisons.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `dispatch_state_machine_action_handler`: Stores 4 into a global state variable and returns.
- `dispatch_state_handler`: Loads a function pointer from a jump table using a global state index stored in memory and performs an indirect jump to execute the corresponding handler.
- `frag_move_blt_lea_moveq_bsr_rts`: Short code fragment that copies a location in the code to d1, then branches if the comparison was less, then loads the address of a location in the code into a1, then loads 1 into d0, then copies 16000 to d3, then calls another routine, then copies an address to a fixed memory address, then returns.
- `dispatch_table_entry_callback`: Tests a global word at 34052 and skips if negative, otherwise increments a global long at 34048 by 2.
- `copy_pending_data_words_to_buffer`: Reads a global value into d1 and if non-negative calls a subroutine with d0 equal to 3, d3 equal to 8000, and a1 pointing to a PC-relative table, then clears that global to -1.
- `convert_nibbles_to_bytes`: Iterates through a source buffer of 16-bit words, extracts 4-bit nibbles, subtracts two from each, and packs them into bytes in a destination buffer using a loop.
- `frag_move_bge_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then branches if the comparison was greater or equal, then copies the memory at an offset from a7 to a fixed memory address, then returns.
- `load_color_registers`: Loops fifteen times to read 16-bit color values from a source pointer, masks the lower three bits of each value, and writes them sequentially to the COLOR00 hardware register block.
- `load_disk_track_with_retry`: Writes a global value to a hardware register offset, sets Blitter control registers, tests bit 1 of a status byte, and if set calls a disk track loading routine with retry logic.
- `initialize_disk_drive_parameters`: Calculates disk geometry parameters by dividing a global value and writing the results to specific offsets in the DSKLEN and CIAB_PRB hardware registers.
- `load_disk_track_data_with_retry`: Writes a global value to a hardware register offset, sets Blitter control registers, tests bit 1 of a status byte and if set calls a disk initialization subroutine that may branch back.
- `deinterleave_bitplane_data`: Processes chip memory in a loop, extracting alternating bits from two longwords using a mask, combining them into single bytes, and storing the result in an output table.
- `frag_move_and_lsl_or_rts_movem`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `frag_movem_move_lea_bclr_bra`: Short code fragment that saves registers on the stack, then copies d0 to d6, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then clears bit 7 of the memory at a1, then jumps to another point in the code.
- `process_directional_input`: Tests a global byte at offset a fixed address for sign; if negative, checks bit 4 of the value in a2 and either calls a helper routine or clears the global byte to zero.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `process_secondary_event_handler`: A large 309-instruction routine called from two sites, structurally similar to another handler in the same code region.
- `store_params_and_dispatch_callback`: Stores d1, a0, and a1 into global variables, then compares d0 against a stored global value and returns if they match.
- `handle_input_dispatch_mechanism`: A 42-instruction routine reached by PC-relative address that is called from one unnamed routine.
- `load_disk_track_variant_handler`: Writes a global value to a hardware register offset, sets Blitter control registers, tests bit 1 of a status byte, and if set calls a variant disk track loading routine.
- `configure_disk_geometry_and_blitter`: Sets bits in the CIA port B register at address a fixed address, then saves all registers, clears a global flag, computes a value by dividing a sum of two globals against constants an address or 16568, stores the quotient as a byte into a global variable, calls a disk initialization subroutine, divides again by 512, and writes four word values to offsets in the Blitter registers at a fixed address.
- `load_disk_track_data_variant`: Writes a global value to a hardware register offset, sets Blitter control registers, tests bit 1 of a status byte and if set calls a different disk initialization subroutine that may branch back.
- `deinterleave_bitplane_chip_memory`: Saves all registers, loads mask a fixed address into d7, then loops up to 12 times reading two longwords from chip memory separated by 512 bytes, masking each with the alternating-bit pattern, XORing them together for a parity check, combining them via shift and OR into a single longword written back to the first location.
- `frag_move_and_lsl_or_rts_movem_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `frag_movem_move_lea_bclr_bra_2`: Short code fragment that saves registers on the stack, then copies d0 to d6, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then clears bit 7 of the memory at a1, then jumps to another point in the code.
- `navigate_menu_selection_loop`: Tests a global byte at a fixed address for sign; if non-negative it clears the byte, then enters a loop that reads bit 4 of a register in a2 and compares half of d6 against the global counter.
- `set_repeated_bitmask_byte`: Reads a 16-bit word from a global variable and stores it into a global byte at address a fixed address, then applies seven successive OR-immediate operations to register d7 with the values 146, 210, 18, 82, 146, 210, and 18 in sequence, progressively setting bits in the low byte of d7.
- `frag_bset_bra_2`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `process_large_event_handler`: A large 309-instruction routine called from two sites that processes events or input data.
- `store_params_and_dispatch_callback_2`: Stores d1, a0, and a1 into global variables, then compares d0 against a stored global value and returns if they match.
