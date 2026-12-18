# Game 294 (gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00294). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (907936 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 17 raw-word lines |
| Functions named and described | pass, 88 of 88 named (0 author symbols), 88 of 88 described (19 by rule, 23 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 638 of 638 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1352 of 1352 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2328 |
| code | 8822 |
| data | 834006 |
| padding | 828 |
| unused | 61952 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf:bootblock | 1 | 39 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 984 | 62 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 329 | 24 |

## Cases handled

- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: custom-format (non-DOS) disk, 1637 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 440 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 192 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: 10 track-loaded blocks found in recovered runtime segments and classified through them
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: blocks 2-8 (bytes 1024-4608) outside the filesystem hold data, not code (opcode density 0.057, entropy 5.51)
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: blocks 11-454 (bytes 5632-232960) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.97)
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: blocks 457-470 (bytes 233984-241152) outside the filesystem hold data, not code (opcode density 0.033, entropy 4.16)
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: blocks 510-1018 (bytes 261120-521728) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.77)
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: blocks 1020-1501 (bytes 522240-769024) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.90)
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: blocks 1505-1664 (bytes 770560-852480) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.04)
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: blocks 1672-1672 (bytes 856064-856576) outside the filesystem hold data, not code (opcode density 0.055, entropy 5.24)
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: blocks 1683-1684 (bytes 861696-862720) outside the filesystem hold data, not code (opcode density 0.047, entropy 4.22)
- gauntlet ii (1989)(u. s. gold)[cr qtx][t +4 subway - dream team]/Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf: blocks 1686-1693 (bytes 863232-867328) outside the filesystem hold data, not code (opcode density 0.059, entropy 6.18)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Gauntlet II (1989)(U. S. Gold)[cr QTX][t +4 Subway - Dream Team].adf:bootblock

- `bootblock_setup_dma`: Loads a list of addresses into a register, copies six of them into a table in a loop, and then jumps to a fixed address where it configures the DMA channels.
- `wait_vblank_configure_dma`: Waits for the vertical-blank counter to reach specific values while decrementing a timer, then programs four DMA channel descriptors in a structure via a6, clears a region of memory, and finally disables all DMA channels.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_cia_serial_interrupt`: Reads CIA-A interrupt-control flags: when bit zero is clear and bit three is set, it writes a rotated, inverted byte to the serial data register and sets a flag, and when bit zero is set it clears that flag.
- `frag_subq_move_rte`: Short code fragment that subtracts 1 from a fixed memory address, then copies 16 to a fixed memory address, then returns from the exception.
- `service_interrupt_request_bits`: Reads the interrupt request status and, for each of four request bits, decrements a per-source counter and acknowledges the request by writing its bit back to the interrupt request register when the counter goes negative.
- `frag_move_rte`: Short code fragment that copies 6144 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 8192 to a fixed memory address, then returns from the exception.
- `frag_move_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a location in the code, then branches if the last result was zero, then returns.
- `update_joystick_status_2`: Tests bits in the CIAA and CIAB registers, uses a table to map these bits to values, and calls another routine three times to store results in a table.
- `update_joystick_status`: Tests bits in d1 and the CIAA_PRA register to set various bits in d0, then stores d0 into a memory location pointed to by a value in a pointer at a specific address.
- `perform_math_and_store`: Performs a series of arithmetic operations involving swaps and subtractions on values derived from a constant, then stores the result into a memory location pointed to by a value at a specific offset.
- `xor_word_pairs_into_memory`: XORs one pair of words from fixed memory addresses into a destination word, then does the same for a second pair, and returns.
- `xor_state_words_with_keys`: XORs two state words with one key word and two more with a second word, stores one result into a structure, and calls one routine before returning.
- `clear_color_registers`: Clears all 32 color registers by writing zero to each word starting at the hardware color register base, looping 32 times with a counter in d0 and a pointer in a1, then returns.
- `frag_moveq_bra`: Short code fragment that loads 31 into d0, then jumps to another point in the code.
- `transform_source_words_by_count`: Doubles each source word, adds 273, keeps the low twelve bits and stores each result, repeating for a count passed in a register.
- `frag_lea_move_andi_bne_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies the memory at an offset from a6 to d0, then masks d0 with 16384, then branches if the last result was not zero, then returns.
- `frag_jsr_jmp`: Short code fragment that calls another routine (4 times in a row), then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `call_four_routines_only`: Calls four other routines in sequence and returns, with no other code.
- `frag_moveq_jsr_jmp`: Short code fragment that loads 7 into d0, then calls another routine (2 times in a row), then loads 8 into d0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `call_three_routines_only`: Calls three other routines in sequence and returns, with no other code.
- `frag_lea_movea_jsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a1, then calls another routine, then returns.
- `frag_subq_jsr_move_rte`: Short code fragment that subtracts 1 from a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns from the exception.
- `wait_port_bit_run_loop`: Waits for a fixed delay and then, while a CIA-A port bit stays clear, waits for it to be set before writing 240 to a global control word.
- `frag_move_lea_jsr_movea_rts`: Short code fragment that copies a1 to the stack, then loads the address of a location in the code into a1, then calls another routine (2 times in a row), then loads the address of a location in the code into a0, then copies the top of the stack to a1, then calls another routine, then returns.
- `step_palette_toward_target`: Performs the same palette stepping as its neighbour: sixteen copied words, then sixteen passes that move each colour word one unit toward its target in each four-bit component.
- `decode_run_length_into_planes_2`: Is the same run-length decoder as its neighbour, writing 200 rows across four planes of 40 bytes each, repeating bytes for negative counts and copying bytes for positive counts.
- `frag_subq_bpl_lea_dbra_rts`: Short code fragment that subtracts 1 from d5, then branches if the last result was not negative, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d4, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d3, then returns.
- `run_200_row_call_loop`: Sets a pointer and makes two calls, then calls eight routines for each of 200 rows, makes one more call, and ends in an endless loop of five calls per pass.
- `call_routines_in_fixed_loop`: Stores one constant, calls a routine, then runs a counted loop of ten passes that each call five routines.
- `swap_eight_word_pairs`: Swaps eight pairs of words between two regions, one advancing by four bytes per pass and the other by two, and then returns.
- `frag_or_ori`: Short code fragment that merges d0 into d2, then merges 128 into d7, then merges 192 into d7, then merges 0 into d7.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies an address to the memory at an offset from a6, then clears the memory at an offset from a6, then copies 33664 to the memory at an offset from a6, then returns.
- `wait_then_start_copper_dma`: Calls one routine repeatedly until a stored word equals 1793, then points the copper list register at a fixed list, strobes the copper jump register and enables master, bitplane and copper DMA. Those writes match the previous routine.
- `copy_table_words_with_wrap`: Advances a table index by two, resets it when it goes negative, then copies 98 words from the table into a destination array with a stride of eight bytes.
- `setup_blitter_masks_modulos`: Enables blitter DMA through the DMA control register, sets the first and last word masks to all ones, and zeroes the blitter modulo and control registers.
- `queue_four_blit_parameter_sets`: Sets the DMA control register with bits 15 and 10 set, writes pointer and size values to the blitter registers for each of four calls, and clears bit 10 of the DMA control register at the end.
- `setup_blitter_masks_modulos_2`: Performs the same blitter setup as its neighbour, but writes 28 to the blitter modulo registers instead of zero.
- `queue_four_fixed_blit_sets`: Sets the DMA control register and blitter pointers, then fills four sets of blitter registers with fixed destination addresses and a constant size, calling a blit routine for each set before clearing the DMA control register.
- `setup_blitter_masks_modulos_3`: Performs the same blitter setup as its neighbours, but writes 34 to the blitter modulo registers instead of zero.
- `queue_four_blits_clamped`: Returns unless a register holds a value between 39 and 199, then computes a size from that value, sets the DMA control register and blitter pointers, and fills four sets of blitter registers with increasing destination addresses before calling a blit routine for each and clearing the DMA control register.
- `set_two_audio_channel_registers`: Writes a sample pointer, a length, a volume of 64 and a period of 729 into two channel blocks sixteen bytes apart, one block for each of two channels.
- `start_audio_channel_on_index`: When the index equals 128 it enables audio channel zero, and when it equals 122 it enables channel one, each with a DMA control write and an interrupt-enable write that set bit 15.
- `copy_rows_of_sample_data`: Copies bytes from a source table into a destination buffer in rows of 512 bytes, moving to the next of eleven segments each time a row fills, until the destination end is reached.
- `frag_cmpi_bra`: Short code fragment that compares a fixed memory address with 4, then jumps to another point in the code.
- `start_disk_read_dma`: Starts a disk read like its neighbour: for a counter below eight it uses a fixed buffer and an alternate length, otherwise it uses the standard buffer and sync setup.
- `decode_disk_sector_with_checksum`: Decodes raw sector data from alternate bit pairs, checks the decoded sector number and a checksum over 128 longs, and returns the data pointer on success.
- `scan_track_for_sync_matches`: Scans a raw track buffer for a matching sync value, records up to six positions, shifts each recorded block to align its bits, and copies it into one of six output slots spaced 2080 bytes apart.
- `copy_aligned_records_to_slots`: Processes recorded positions from a list, takes a slot number from each one, and copies about 1032 words into the matching output slot spaced 2080 bytes apart.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_disk_drive_ports_2`: Sets a disk length register and writes fixed values to the disk and CIA port registers to prepare the drive, then calls three routines.
- `wait_for_interrupt_request_bit`: Waits until bit one of the interrupt request read register is set, then acknowledges it by writing two to the interrupt request register and returns that bit.
- `process_input_byte`: Toggles bit 2 of the CIA-B port based on bit 0 of the input byte, then adjusts a bit in that port depending on whether a computed difference is negative, pulses bit 0 in a nested delay loop, and finally stores the input byte into a global byte.
- `step_disk_head_one_track`: Increments the current track counter and, while it stays below 160, pulses the head step line with a fixed delay on even steps and clears it on odd steps, then returns the new count.
- `pulse_disk_line_while_flag`: Sets a control bit on a CIA-B port, then pulses another bit with a fixed delay for as long as a flag bit in a global word stays set.
- `set_port_control_bits`: Sets bits three and seven of a port control register while leaving its other bits unchanged, then returns.
- `set_port_bits_four_seven`: Sets bits four and seven of a CIA-B port register while leaving its other bits unchanged, then returns.
- `frag_lea_bset_bclr_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a4, then sets bit 3 of the memory at an offset from a4, then clears bit 7 of the memory at an offset from a4, then clears bit 3 of the memory at an offset from a4, then calls another routine, then returns.
- `frag_lea_bset_bclr_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a4, then sets bit 4 of the memory at an offset from a4, then clears bit 7 of the memory at an offset from a4, then clears bit 4 of the memory at an offset from a4, then calls another routine, then returns.
- `frag_moveq_jsr_dbra_rts`: Short code fragment that loads 4 into d0, then calls another routine, then loops back while counting down d0, then returns.
- `poll_ciab_bit4_pulse`: Waits for CIAB port A bit 4 to read low, then waits for it to read high again, so it returns after one full pulse on that line.
- `sum_words_checksum`: Adds consecutive 16-bit words starting at the address register, with the count taken from the data register, and returns the 16-bit total.
- `scan_for_disk_sync_marker`: Steps forward one 16-bit word at a time until it reaches the standard Amiga disk sync marker value, leaving the pointer just past it.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_system_and_display`: Initializes the system by opening a library, clearing a memory region, starting the graphics and font systems, computing sizes from stored addresses, and then configuring display and DMA registers before returning.
- `store_routine_addresses`: Loads thirteen routine addresses into a table and stores each longword into consecutive slots, then returns.
- `set_flag_bits`: Sets specific bits in three global variables using bitwise OR operations with immediate values.
- `set_more_bits_in_d7`: Sets bits 142, 192, 222, 252, 26 and 34 of the byte register d7 in sequence, then returns.
- `decrement_and_format_counter`: Reads a 16-bit counter at offset 374 of the structure in a5 and, when it is nonzero, decrements that counter and stores the previous value divided and modulo by ten as two ASCII digits at offsets -2 and -1 of a table, then returns.
- `clear_and_store_bytes_r4`: Clears the 16-bit value at offset 376 of the structure in a5 and stores the three bytes 32, 78 and 79 at offsets -3, -2 and -1 of a table, then returns.
- `clear_and_store_bytes_r5`: Clears the 16-bit value at offset 378 of the structure in a5 and stores the three bytes 32, 78 and 79 at offsets -3, -2 and -1 of a table, then returns.
- `clear_and_store_bytes_r6`: Clears the 16-bit value at offset 380 of the structure in a5 and stores the three bytes 32, 78 and 79 at offsets -3, -2 and -1 of a table, then returns.
- `store_one_at_offset_382`: Stores the value one into the 16-bit value at offset 382 of the structure in a5, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `increment_and_format_counter`: Reads a 16-bit counter at offset 374 of the structure in a5, and when it is not 98 increments that counter and stores the value plus two divided and modulo by ten as two ASCII digits at offsets -2 and -1 of a table, then returns.
- `store_one_and_bytes_r9`: Stores the value one into the 16-bit value at offset 376 of the structure in a5 and stores the three bytes 89, 69 and 83 at offsets -3, -2 and -1 of a table, then returns.
- `store_one_and_bytes_r10`: Stores the value one into the 16-bit value at offset 378 of the structure in a5 and stores the three bytes 89, 69 and 83 at offsets -3, -2 and -1 of a table, then returns.
- `store_byte_sequence`: Stores the value 1 at offset 380 of the structure in a5, then writes the bytes 89, 69 and 83 into the three bytes preceding the pointer in a0, and returns.
- `set_flag_offset_382`: Stores the value 1 at offset 382 of the structure in a5, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `dispatch_on_button`: Decrements a 16-bit counter at offset 894 of the structure in a5 and returns when it is nonzero, otherwise checks a fire button in the joystick port and dispatches to a routine selected from a jumptable by a scaled difference of two counters.
- `adjust_button_state`: Reads the vertical blank counter and the current button state, then adjusts the stored button state by the change since the last frame while keeping it non-negative and clamped to the previous value, and finally adds the button delta divided by 40 to the value at offset 1730.
- `update_table_entries`: Clears a flag at offset 384, then loops over ten entries of a table writing the value 4095 to two fields of each and copying the stored value into those fields when the entry index matches a counter, adds an increment to a running value and negates it when it reaches 3584 or 3806.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `store_scaled_block_bytes`: Reads a byte from a pointer in a1 and advances that pointer by that value, then loops a number of times equal to 40 minus the byte.
- `setup_blitter_and_increment`: Initializes a set of blitter registers with fixed source, mask, destination and size values around a wait call, then increments a counter in a structure and returns either the counter value or a value from another routine when the counter is divisible by eight.
- `copy_block_data`: Loops over a number of blocks copying 48 bytes from a source table into a destination area, scaling each block by subtracting 32 from a source index and advancing the pointers by fixed amounts each iteration.
