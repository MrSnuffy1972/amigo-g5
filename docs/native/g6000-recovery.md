# Game 6000 (Switchblade (1989)(Gremlin)[cr Trilogy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06000). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 95 raw-word lines |
| Functions named and described | pass, 227 of 227 named (0 author symbols), 227 of 227 described (76 by rule, 125 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 455 of 455 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8978 of 8978 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1166 |
| code | 72 |
| data | 3072 |
| padding | 298 |
| unused | 896512 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Switchblade (1989)(Gremlin)[cr Trilogy].adf:bootblock | 1 | 14 | 2 |
| logged disk load from Switchblade (1989)(Gremlin)[cr Trilogy].adf boot-block load | 1 | 8964 | 225 |

## Cases handled

- Switchblade (1989)(Gremlin)[cr Trilogy]/Switchblade (1989)(Gremlin)[cr Trilogy].adf: the boot block reads 340992 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- Switchblade (1989)(Gremlin)[cr Trilogy]/Switchblade (1989)(Gremlin)[cr Trilogy].adf: 1 logged loads cover 0 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Switchblade (1989)(Gremlin)[cr Trilogy].adf:bootblock

- `load_exception_table_and_trap`: Loads the address of a data table at offset 28 from the program counter into a6, stores that address into the exception table base at absolute address 128, then executes a supervisor trap instruction to enter the kernel.
- `set_up_exception_stack_frame`: Adjusts the supervisor stack pointer to a fixed address, writes values 2, 53400 decimal, 65536 decimal, and 11264 decimal into offsets 28, 36, 40, and 44 of the structure pointed to by a1, then calls DoIO through the Exec library base in a6 and jumps to an absolute address at chip RAM offset 65568.

### logged disk load from Switchblade (1989)(Gremlin)[cr Trilogy].adf boot-block load

- `frag_ori_jmp`: Short code fragment that merges 243 into d0, then merges 0 into d0, then merges 1 into d0, then merges 0 into d0 (2 times in a row), then merges 221 into d1, then merges 233 into d0, then merges 221 into d1, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `reset_audio_dma_state_2`: Clears a global byte flag, writes 15 to the DMACON register to enable DMA channels, sets all four audio channel period registers to 15 and all four volume registers to zero, then clears eight audio state bytes in a table before returning.
- `reset_audio_dma_state`: Sets the four audio channel volume and period registers to fixed values, clears the matching audio state bytes and a global, then returns.
- `update_audio_channel_timers`: Calls a timer decrement routine, loads the custom chip base address into a6, then sequentially loads pointers to three consecutive audio channel structures at offsets from the program counter and calls a shared update subroutine for each one.
- `decrement_timer_and_dispatch`: Returns if its flag is clear; otherwise it decrements a positive counter, calls a routine and a function pointer stored in the structure, then either clears the flag and a byte when the timer is zero or clamps a value and writes the sum of three fields to the output.
- `frag_tst_bpl_cmpi_bgt_lea_move_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not negative, then compares the memory at an offset from a3 with 1, then branches if the comparison was greater, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a3, then returns.
- `decrement_counter_store_pointer`: Reads a 16-bit value from the structure in a3, sets bit 15 of it, and writes the result to offset 150 of the structure in a6.
- `frag_move_add_rts`: Short code fragment that copies 32768 to the memory at an offset from a3, then copies the memory at an offset from a2 to d0, then adds d0 to the memory at an offset from a3, then returns.
- `update_audio_channel_timer`: If the word at offset 6 of the structure in a3 is negative, decrements it and writes the word at offset 0 ORed with bit 15 to offset 150 of the audio state in a6; if the counter reaches zero, instead writes the word at offset 2 to offsets 154 and 156.
- `decrement_counters_and_flip_sign`: Decrements two counters in a channel structure and accumulates other fields into a running total; it returns early while the first counter is still nonzero, and when the second counter expires it reloads it from another structure and flips the sign of a field.
- `mask_interrupt_status_bits`: Masks a global value with a fixed bit pattern, shifts it right seven bits and stores the result, then returns the input word unchanged; the listed facts also name the DMA and interrupt enable and request registers as touched.
- `decrement_timers_and_reset_audio`: Reads a 16-bit global value, branches if zero; otherwise decrements two separate 16-bit counters, branching if either is still nonzero.
- `initialize_sprite_from_template`: Reads a template entry indexed by a global value, computes position via fixed-point multiplication from source offsets, writes resulting coordinates and dimensions into a destination structure at offsets 354 through 378, sets custom chip registers INTENA and DMACON from the structure, configures CIAA_PRA-related fields, and stores a handler pointer.
- `process_sprite_script_frame`: Processes one frame of a sprite animation script: decrements a delay counter at offset 18, parses command bytes from the stream (delay values below 200, parameter sets via two-level lookup table, stop and global-variable commands), then executes the current action byte to update position offsets, collision flags, and scroll parameters stored at various offsets in the a4 structure.
- `process_script_command_byte`: Reads a command byte from the stream in a3 and dispatches on it: values below 136 select an entry from a lookup table via a two-level index into the structure pointed to by a4 at offset 14; values 192–198 toggle or set flags and copy operand bytes into fields at offsets 20, 31–34, 42–46, 56, and 66 of that structure.
- `frag_bne_move_bpl_andi_bclr_rts`: Short code fragment that branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then branches if the last result was not negative, then masks d0 with 63, then branches if the last result was not zero, then clears bit 7 of the memory at an offset from a4, then returns.
- `decrement_sprite_frame_counters`: Tests bit 6 of a byte at offset 64 of the structure in a4; if clear, decrements a byte counter at offset 62 and if that reaches zero decrements another counter at offset 63.
- `check_sprite_flag_and_set_bit`: Loads a PC-relative table address into a3, reads a byte from offset 64 of the structure in a4, shifts it left by 3 and masks to 8 bits to index into that table; if the indexed byte is non-negative and bit 6 of the byte at offset 64 is clear, it sets byte at offset 63 of the structure in a4 to 1 and returns.
- `clear_sprite_flags_and_advance_pointer`: The routine clears a bit in a byte at an offset from a pointer, writes two bytes derived from a byte register and a byte pointed to by a pointer, advances that pointer by one and stores it back, then returns twice the value of a signed byte at another offset from the pointer.
- `update_timer_counter`: When a timer flag is set, updates a slope value from a 16-bit delta when its sign bit is set and clears that bit; then either accumulates the value into an output short and decrements a byte counter, or decrements a second counter while it is nonzero.
- `advance_scroll_position`: Decrements a sub-frame counter at offset 48 and, when it reaches zero, decrements a frame counter at offset 51, reloads the sub-frame counter from offset 49, and advances a 16-bit scroll position stored at offset 54 by a velocity from offset 52 plus an acceleration value read through a pointer at offset 26.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `reset_audio_dma_parameters`: Checks two global words and if both are zero, writes 15 to DMACON and 1920 to INTENA, clears all four audio channel volume registers at offsets 168 through 216 of the custom chip region, clears four global bytes at scattered addresses, clears a global word, and clears four more global bytes before returning.
- `manage_audio_channel_allocation`: Checks two global words for zero; if both are zero it indexes a table by d0 multiplied by 8 to get a channel descriptor pointer in a0.
- `check_global_flags_dispatch`: Tests two global words and returns early if either is nonzero; otherwise saves registers, calls another routine, then checks a global flag byte and branches through nested conditions to call one of several sub-routines based on the state of additional global variables, including reading a byte from a global location into d0 with d1 set to 1 before calling two more routines.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then returns.
- `poll_audio_interrupt_flags`: Raises the supervisor interrupt mask, loads a pointer to an audio driver structure, reads the custom chip interrupt request register, and tests bit 7 for an audio interrupt.
- `process_audio_dma_interrupts`: Reads a pointer from offset 24 of the structure in a0, computes an event address by adding offsets from that sub-structure, stores it back at offset 14 and copies a word from offset 12 to offset 18.
- `initialize_channel_tables_from_index`: Sets DMA and interrupt registers, clears four global bytes, uses a value in d0 to index a table to set up three channel structures with pointers and flags, fills a buffer with an incrementing byte pattern, and writes initial values including a final byte.
- `check_and_set_audio_flag_byte`: Tests a global byte at a fixed address and branches if it is already nonzero.
- `store_byte_and_return`: Stores the immediate value 1 into the byte addressed by a0, then returns immediately.
- `process_audio_channel_command_stream`: Processes a command stream for an audio channel: decrements a repeat counter at offset 18, parses control bytes from the buffer at offset 2 (254 sets tempo at offset 19, 255 clears flag at offset 22 and returns, values below -64 set the repeat count, others write a byte into a table indexed by the low three bits), then looks up a note or pitch value via a jump table to compute frequency data.
- `parse_chip_command_byte`: Reads a command byte from the buffer in a0 and dispatches on its value: values below 136 are masked to three bits, used as an index into a lookup table, and the resulting pointer is stored at offset 14 of the structure in a4; 255 is written to offset 20; values between 192 and 255 exclusive have their low four bits stored at offset 24; value 194 branches to another routine; otherwise three bytes are skipped.
- `advance_audio_channel_sequence`: Reads a status byte at offset 32 of the structure in a4; if its sign bit is clear it returns immediately.
- `initialise_channel_record_fields`: Copies several fields from a source record into the channel record, sets two flag bits, and stores a handler pointer, then returns its input register.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6.
- `apply_blitter_dma_and_dispatch`: Checks bit 6 of the flags at offset 28 in a6, returning if clear; otherwise raises interrupt priority, copies blitter dimensions and source address from the parameter block into the custom chip registers at offsets 160 through 168 of the blitter base pointer, enables DMA and interrupts via DMACON and INTENA if not already active, decrements a repeat counter if valid, then jumps to a callback function pointer.
- `step_and_clamp_counter`: Adds a signed step to a byte counter.
- `step_counter_and_set_handler`: Adds the signed byte at offset 1 of the structure in a5 to the byte counter at offset 10 of the structure in a6, then compares the result against the bound at offset 2 of a5; if the counter is below the bound it loops back to add again, otherwise it clamps the counter to the bound value and stores the address of another routine into the callback pointer at offset 20 of a6 before returning.
- `frag_tst_bne_lea_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a6, then returns.
- `add_byte_and_clear_flag`: Adds a signed byte from offset 3 of the structure in a5 to a byte at offset 10 of the structure in a6, branching back if the result is negative or if bit 0 of the byte at offset 28 is set.
- `initialize_display_data_entries`: Calls another routine, then makes three calls to a shared subroutine with different coordinate pairs and data-table addresses; afterwards it enters a loop of 10 iterations that stores the word value 8224 at offset 10 of successive blocks advancing by 38 bytes each, calls the shared subroutine for each block, clears offset 10 back to zero, and increments a row counter by 2 per iteration.
- `process_joystick_input_build_code`: Searches a table of nine 38-byte entries for a matching pair of coordinates, shifts prior entries down on mismatch, then reads joystick port bits to adjust column and row counters within bounds of five and four respectively.
- `write_six_data_entries`: Computes column and row offsets by doubling registers d2 and d3 and adding constants 13 and 7, then makes six sequential calls to a shared subroutine, each time passing different coordinate pairs in d0 and d1 along with a distinct data-table address loaded into a0; the last call adds 14 to register d7 for its column argument.
- `frag_movem_movea_bsr_move_bchg_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then calls another routine, then copies a fixed memory address to d0, then flips bit 15 of d0, then copies d0 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `clear_memory_blocks`: Clears four blocks of memory starting at offsets 0, 8192, 16384, and 24576 from the address in a0 using a loop that runs 1000 times.
- `set_cia_interrupt_and_vector`: Stores the long immediate value at absolute address 104, then writes 127 and 137 to the CIA interrupt control register to acknowledge and enable interrupts, and returns.
- `handle_cia_keyboard_interrupt`: Saves d0, reads the CIAA interrupt control register and tests bit 3; if set it reads the serial data register, rotates right through carry and inverts the byte into a global variable, resets the CIAA control register to 73, sets timer low to 0 and timer high to 1, then clears the level-8 interrupt request in INTREQ and returns via rte.
- `frag_btst_beq_move_rte`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then copies 8 to a fixed memory address, then copies the top of the stack to d0, then copies 8 to a fixed memory address, then returns from the exception.
- `process_input_state`: Clears a word in a global variable, reads a byte from a global variable, and evaluates bits within hardware input registers to calculate and store new values into a routine address and a global byte.
- `frag_lea_btst_beq_rts_bset_bra`: Short code fragment that loads the address of a fixed memory address into a6, then tests bit 7 of the memory at a6, then branches if the last result was zero, then returns, then sets bit 7 of the memory at an offset from a6 (2 times in a row), then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code.
- `blit_display_list_entries`: Loops through an array of 44-byte display list entries starting at a global table, checking each entry's status flags for validity and skip conditions.
- `update_sprite_list_state`: Iterates through a linked list of sprite entries, advancing their positions based on velocity and managing animation frames via indexed lookups.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then returns.
- `update_input_and_script_state`: Increments a global byte counter, sets an adjacent global byte to 255, then checks two global words; if both are zero it calls another routine and conditionally calls a third routine based on a further global flag.
- `frag_move_clr_cmp_bgt_tst_beq_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then clears a fixed memory address, then compares d0 with a fixed memory address, then branches if the comparison was greater, then tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then copies the top of the stack to d0, then returns.
- `toggle_bit_seven_flags`: Pushes d0 on the stack, reads a byte from a global variable and decrements it, then compares against another global variable.
- `setup_blt_registers`: Writes several constant values to a series of registers and memory locations, including hardware registers for DMA and bitplane operations.
- `shift_color_data`: Iterates through a source table and stores the left-shifted values into a global variable array, affecting a color register.
- `transform_color_table`: Zeros out a table and then performs a multi-pass transformation on sixteen words by applying conditional increments based on bitmasks and shifting values.
- `copy_adjust_write_color_registers`: Copies sixteen words from a source table to a local buffer, then for each of eight iterations calls another routine and adjusts each of the sixteen words by subtracting 256, 16, or 1 depending on which bits are set.
- `clear_bits_and_set_pointers`: Performs a nested loop over 128 rows of 220 bytes each, clearing bits 14 and 15 of every word in the block starting at a global address.
- `set_bit_on_matching_words`: Reads a global word, masks it with decimal 1536 (bits 9 and 10), then iterates 220 times through words at the pointer stored in a global.
- `initialize_blt_attribute_tables`: Calls another routine to obtain a level index, retrying with reset parameters if the first result is negative one.
- `fetch_indexed_table_word`: Computes an address from a base table pointer plus a row index multiplied by 60 plus a column index multiplied by 2, then returns the word stored at that computed location.
- `execute_sequence_with_flag_toggle`: Checks whether a global byte equals 2; if not, calls another routine first.
- `queue_blt_transfers_with_offsets`: Clears BLTAMOD and BLTDMOD to zero, then four times sets BLTAPTH from a0, BLTDPTH from a1, and triggers a blit of size 11284 by writing to BLTSIZE, advancing both source and destination pointers by 8192 bytes each time.
- `initialize_pointer_with_fallback`: Calls another routine to obtain an index value and stores it in a global.
- `fill_table_and_copy_rows`: Fills 359 longwords starting at a global table with the value all-ones, then copies ten rows of nineteen words each from a source pointer into a second table, advancing the destination by sixteen bytes per row.
- `initialize_and_process_display_segments`: Sets several global variables to constants (3, 0, 31, 24) and stores a table address into a global pointer, then enters a loop that processes a linked list of segment descriptors.
- `load_parameters_from_indexed_table`: Checks a global flag and if zero calls another routine; then checks a status word and returns if it is zero.
- `initialize_and_wait_for_flag`: Calls two setup routines, stores a fixed address into a global longword, then tests bit 7 of a global byte to select one of two source addresses.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 999 to d0, then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0, then copies 255 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 255 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `process_buffer_rows_with_copy`: Selects one of two source buffers based on bit 15 of a global variable, then iterates over 24 rows of 39 bytes each.
- `iterate_pointer_table_with_loops`: Tests bit 7 of a global byte to choose between two source addresses, then loads a pointer from a table.
- `copy_bytes_through_pointer_list`: Walks a linked list of pointers terminated by all-ones; for each entry it reads a word offset, adds it to the destination in a1, then copies bytes from the source until it encounters a byte equal to 255, writing 254 at 1000 bytes before each copied position.
- `set_flag_and_call_copy_routine`: Tests bit 2 of a global variable and if set stores 1 into another global; otherwise tests bit 3 and if set stores 0.
- `initialize_global_data_table`: Stores a long sequence of constant values into consecutive global memory locations, including zeros, repeated byte patterns such as a fixed address and a fixed address, word values like 37008, and single bytes such as 255, filling the entire block in straight-line code with no loops or calls.
- `execute_six_display_calls`: Saves registers, then makes six consecutive calls to another routine, each time loading a different data address into a0 and a specific word constant into d0.
- `fill_buffer_with_pattern`: If a global flag byte is non-zero, clears it and checks another global byte; when that byte is zero it writes six space characters (decimal 32) into a buffer area, otherwise it computes a starting value from the byte multiplied by 6 minus 97 and fills five consecutive bytes with incrementing values in a loop.
- `transform_and_display_global_byte`: Reads a global byte, shifts it left by one bit, adds 97 (decimal for lowercase 'a'), stores the result at offset 0 of a two-byte buffer, increments by one and stores that at offset 1, then calls another routine with the buffer address and constant 7617.
- `frag_tst_beq_movem_lea_move_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 80 to d0, then calls another routine, then copies 0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `bcd_subtract_and_split_nibbles`: Stores d0 into a global longword, clears the V flag in CCR, then performs four BCD subtraction operations using abcd against a source table.
- `frag_tst_beq_movem_lea_move_bsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 7632 to d0, then calls another routine, then copies 0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `fill_buffer_with_control_codes`: Initializes two longwords to the value decimal an address, then reads a global byte and uses its upper three bits as a loop count to fill bytes with the value 20 (decimal) into a buffer.
- `conditional_double_call_and_clear`: Tests a global flag byte; if non-zero it calls another routine twice with different buffer addresses (constants 99 and 7600 in decimal), then clears the flag byte to zero before returning.
- `reset_timer_and_fill_buffer`: Checks a global word counter and, when it is zero or a second global byte is not positive, resets several globals to zero or four and calls another routine.
- `process_value_range_to_bytes`: Checks a global byte; if it is zero and another global equals 7, resets both globals, calls a routine, and stores the word 37008 into a two-byte location.
- `update_table_and_trigger_callback`: Takes an index in d0, computes the expected value as that index plus 128, and compares it against a byte in a table at a global base address.
- `update_second_table_and_callback`: Takes an index in d0, computes the expected value as that index plus 123, and compares it against a byte in a second table at a different global base address.
- `initialize_and_adjust_data`: Checks a global flag; if set, returns immediately.
- `initialize_global_data_on_countdown`: Checks a global byte; if nonzero, returns immediately.
- `decrement_bcd_until_negative`: Writes decimal 1792 into a hardware register, reads a global byte into d3, sets d2 to 1, clears the V flag, and performs a BCD subtract of 1 from d3.
- `reset_global_state_variables`: Sets bit 0 of two global bytes, copies two word values from one pair of globals into two other locations (adding 16 to one), then zeroes or assigns constants to approximately twenty additional global words, bytes, and longwords across several memory regions.
- `update_scrolling_and_player_state`: Updates two independent scrolling axes by wrapping their positions between -11 and 300, or -6 and 176, cycling through associated frame indices of 30 and 20 respectively.
- `dispatch_object_state_machine`: A large state machine that dispatches on a byte value in register d6 (comparing against decimal values 3, 5, 6, 11, 12, 7, and 8) to select different object behaviors.
- `dispatch_calls_by_type_range_2`: Compares a global word in d3 against 14; if less than 14, copies a0 to a1 and calls another routine.
- `dispatch_calls_by_type_range`: Compares d2 against 6; if less than 6 it calls another routine with the longword at offset 0 of a1.
- `frag_cmp_beq_btst_bne_move_bsr_rts`: Short code fragment that compares d0 with an address, then branches if the last result was zero, then tests bit 15 of d0, then branches if the last result was not zero, then copies d0 to a fixed memory address, then calls another routine, then copies 2 to a fixed memory address, then returns.
- `frag_move_lea_cmp_ble_bsr_rts`: Short code fragment that copies 187 to d0, then loads the address of the memory at an offset from a0 into a1, then compares d3 with 2, then branches if the comparison was less or equal, then loads the address of the memory at an offset from a0 into a1, then calls another routine, then returns.
- `frag_move_lea_cmp_ble_bsr_rts_2`: Short code fragment that copies 216 to d0, then loads the address of the memory at an offset from a0 into a1, then compares d3 with 2, then branches if the comparison was less or equal, then loads the address of the memory at an offset from a0 into a1, then calls another routine, then returns.
- `frag_move_lea_cmp_bge_bsr_rts`: Short code fragment that copies 216 to d0, then loads the address of the memory at a0 into a1, then compares d3 with 14, then branches if the comparison was greater or equal, then loads the address of the memory at an offset from a0 into a1, then calls another routine, then returns.
- `frag_move_lea_cmp_ble_bsr_rts_3`: Short code fragment that copies 216 to d0, then loads the address of the memory at an offset from a0 into a1, then compares d2 with 10, then branches if the comparison was less or equal, then loads the address of the memory at an offset from a0 into a1, then calls another routine, then returns.
- `frag_move_lea_cmp_bge_bsr_rts_2`: Short code fragment that copies 216 to d0, then loads the address of the memory at a0 into a1, then compares d2 with 6, then branches if the comparison was greater or equal, then loads the address of the memory at an offset from a0 into a1, then calls another routine, then returns.
- `validate_value_against_table_bounds`: Depending on whether d2 is less than 6 or greater than 10, selects one of three longwords from the table pointed to by a1.
- `validate_range_limits`: Checks if a value in d0 is within bounds defined by three different entries in the table pointed to by a1, selecting which entry to test based on the index in d3.
- `check_value_range`: Verifies that a 16-bit value extracted from offset 100 of the structure in a0 (masked with 511) falls within the range 180 to 190, but only when d2 is between 4 and 12.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 28 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies 0 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_move_andi_addi_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 65520, then adds 8 to d0, then copies d0 to a fixed memory address, then adds 16 to d0, then copies d0 to a fixed memory address, then copies 9 to a fixed memory address, then copies 5 to a fixed memory address, then returns.
- `frag_move_sub_andi_rts`: Short code fragment that copies 18 to d0, then subtracts d3 from d0, then masks d0 with 15, then copies d0 to a fixed memory address, then returns.
- `frag_move_add_andi_neg_rts`: Short code fragment that copies 2 to d0, then adds d3 to d0, then masks d0 with 15, then negates d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_sub_andi_rts_2`: Short code fragment that copies 26 to d0, then subtracts d2 from d0, then masks d0 with 15, then copies d0 to a fixed memory address, then returns.
- `frag_move_add_andi_neg_rts_2`: Short code fragment that copies 10 to d0, then adds d2 to d0, then masks d0 with 15, then negates d0, then copies d0 to a fixed memory address, then returns.
- `advance_table_pointer_wrap`: Reads a long word from a global table at the current index stored in a global variable, stores it to another global location, then increments the index by 4.
- `update_runtime_state_and_pointers`: Updates various global state variables and pointers based on conditional checks of register values and existing global flags.
- `fetch_object_attribute_data`: Calculates an offset into a data table based on a global index and retrieves various attributes including short integers and bytes.
- `manage_system_state`: Checks a state byte and, if not already set to 2, computes offsets into a table using two global word variables, reads a longword entry, and validates it by checking for -1, bit 8, and a minimum value of 216.
- `frag_tst_bne_bset_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then sets bit 0 of a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then copies 400 to a fixed memory address, then returns.
- `calculate_offset_and_call`: Calculates a value based on shifts and additions using registers d0, d1, and d2, then calls another routine.
- `traverse_linked_list_structure`: Iterates through a list of bytes, where each non-negative byte is used to calculate offsets for two consecutive calls to another routine, and returns when a byte is negative one.
- `copy_structured_data_loop`: Loops reading bytes from a buffer in a0 until a terminator byte of 255 is found.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_structured_data`: Copies a series of bytes from a source buffer to a destination buffer using a non-contiguous pattern of offsets.
- `initialize_global_values`: Stores two specific longword values into two consecutive global variables.
- `transform_two_word_global_pair`: Reads two consecutive 16-bit words from a global variable pair, stores the first word unchanged back to its original location, and writes a transformed value of the second word back: the second word is rotated left by three bits, decremented by seven, then XORed with the first word.
- `clear_data_table`: Iterates through two parallel tables (one with stride 28 bytes, the other with stride 44 bytes), zeroing out specific offsets within each entry until a termination marker of 254 is encountered at the first table.
- `process_data_list`: Iterates through a linked list of structures starting from a fixed table, advancing by 28 bytes per entry and 44 bytes for a parallel structure.
- `process_table_entries`: Scans a 20-by-11 grid of entries from a global data pointer, checking each for specific bit patterns (bit 14 set, bit 15 clear, bits 11-13 nonzero).
- `process_obfuscated_data`: Calculates an offset based on a global byte variable to access a word in a data table, performs bitwise checks (bit 15 set, bit 14 clear, bits 11-13 nonzero), then searches a parallel structure for a matching source pointer.
- `reset_object_and_check_activation`: Tests a byte at offset 42 of the structure in a6; if nonzero, clears a byte pointed to by a5, clears bit 0 of the byte at a6, zeroes words at offsets 38 and 40 of a6, then checks word 26 of the a5 structure.
- `initialize_object_slot_group_2`: Checks whether a word at offset 36 of the structure in a6 is less than or equal to 12, then calls another routine and tests the lower two bits of a global byte.
- `spawn_object_from_player_slot`: Initializes an object in a5 by setting its active flag, copying a type word from a player-slot table indexed by the lower three bits of a byte at offset 440 of a global pointer, computing and storing a pointer to a graphic or sprite entry from coordinate fields at offsets 2 and 4 of the structure in a6 into a hardware-related table, and setting a special flag at offset 18 when the type index equals 7.
- `frag_move_bset_rts`: Short code fragment that copies the memory at a4 to d7, then sets bit 8 of d7, then copies d7 to the memory at a4, then copies a4 to the memory at an offset from a5, then returns.
- `check_object_state_and_expire`: Tests byte at offset 18 of the object in a5; if zero it loads a pointer from offset 20, sets bit 8 in the pointed-to word, and calls another routine.
- `initialize_object_with_sprite_and_sound`: Stores the byte from d7 at offset 2 of the object in a5, computes a sprite descriptor address by shifting d7 left by 3 and adding it to a global base, then stores that address at offset 32 of the structure in a6.
- `initialize_object_and_set_sprite`: Compares byte at offset 0 of the object in a5 with zero; if nonzero it branches away.
- `tick_object_timer_and_finalize`: Sets the word at offset 10 of the object in a5 to 4, calls two subroutines (exiting early if the second sets carry), then checks whether the word at offset 24 equals -1 or the byte at offset 2 equals 25; if neither condition holds it decrements the timer at offset 24 and branches when it reaches zero.
- `initialize_new_projectile`: If the state byte at offset 0 of the object in a5 is zero, sets it to 7, sets bit 0 of the flags byte at a6, computes a template address from the type byte at offset 2 using a table stride of 32, copies width and height fields into offsets 38, 40 and 6 of a6 and a longword into offset 32, links the object into a list via pointer at offset 10 of a6, and clears several counters.
- `check_projectile_screen_bounds`: Loads a template pointer from offset 14 of the object in a5, tests bit 0 of the flags at offset 26 of the template and sets a global variable to -1 if set.
- `initialize_projectile_from_template`: Initializes a projectile object by copying position and velocity fields from a template structure pointed to by a3 into the object at a5, setting its type byte to 113, then applies flag-driven modifications from offset 26 of the template: sets a lifetime word to -1, a direction byte to -1, or ORs bit 14 into a linked sprite word.
- `initialize_object_from_template_loop`: Calls another routine with d0 set to 1 and d1 cleared, then clears a global word.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_bcc_cmpi_beq_tst_bra`: Short code fragment that calls another routine, then branches if the carry flag is clear, then compares the memory at an offset from a5 with 93, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `allocate_channel_and_set_volume`: Reads a word at offset 2 of the structure in a3, returns if it is zero, otherwise calls another routine to allocate an audio channel descriptor from that value.
- `activate_audio_channel_descriptor`: Initializes an audio channel descriptor by setting its active flag, linking it into a list, and loading frequency and volume parameters from a table indexed by a sound ID. If the associated sample data has bit 7 set, it calls a routine to load the sample.
- `frag_movea_cmpi_bne_tst_rts`: Short code fragment that copies the memory at an offset from a5 to a3, then compares the memory at a5 with 1, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_move_cmp_blt_bsr_rts`: Short code fragment that copies 0 to the memory at an offset from a5, then copies a fixed memory address to d7, then compares d7 with the memory at an offset from a6, then branches if the comparison was less, then copies 1 to the memory at an offset from a5, then calls another routine, then copies 8 to the memory at an offset from a5, then calls another routine, then returns.
- `dispatch_camera_state_machine`: Compares the state byte at offset 0 of the structure in a5 against 3; if equal, checks a flag at offset 42 of the structure in a6 and branches accordingly, otherwise falls through to handle states less than 3 or greater than 3.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies 8 to the memory at an offset from a5, then calls another routine, then returns.
- `update_camera_scroll_state`: Decrements a scroll counter at offset 12 of the structure in a5 by a global value, then branches based on whether it remains positive.
- `apply_scroll_offset_and_update`: Stores byte value 3 at offset 0 of the structure in a5, calls another routine, then sets word at offset 10 to 8 and copies word from offset 78 of the source structure in a3 into offset 8.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a6, then returns.
- `frag_cmpi_bne_tst_beq_bsr_bra`: Short code fragment that compares the memory at a5 with 2, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `compare_and_select_scroll_value`: Reads word at offset 36 of the structure in a6 and compares it with word at offset 58 of the source in a3, branching away if they differ or if the word at offset 40 of a6 is nonzero.
- `check_carry_set_audio_flag`: Adds the word at offset 2 of the structure in a6 to the word at offset 64 of the structure in a3 into d6, then calls another routine; if no carry is set it branches away.
- `frag_move_bra`: Short code fragment that copies 0 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_tst_bra`: Short code fragment that compares the memory at a5 with 6, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_clr_cmpi_bne_bra`: Short code fragment that copies 4 to the memory at a5, then clears the memory at an offset from a6, then compares the memory at an offset from a5 with 0, then branches if the last result was not zero, then copies 1 to the memory at an offset from a5, then copies the memory at an offset from a3 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 0 to the memory at an offset from a5, then copies the memory at a3 to the memory at an offset from a6, then jumps to another point in the code.
- `dispatch_scroll_type_and_call`: Compares the byte at offset 0 of the structure in a5 with value 5, branching away if not equal.
- `frag_move_add_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to d7, then adds the memory at an offset from a5 to d7, then copies d7 to the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_clr_move_bsr_beq_bra`: Short code fragment that compares the memory at a5 with 4, then branches if the last result was not zero, then clears the memory at an offset from a5, then copies 8 to the memory at an offset from a5, then calls another routine, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `check_threshold_and_update_state`: Calls two subroutines, then reads a global word, clears its bit 15, and compares the result against a value at offset 70 of the structure in a3; if not greater, it computes an offset from fields at offsets 4 and 60 of the structures in a6 and a3.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a6, then jumps to another point in the code.
- `update_type_and_copy_data`: Calls another routine to transform global data, reads a global word and clears its bit 15, then compares it against a value at offset 74 of the structure in a3.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a6, then returns.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_cmpi_ble_rts`: Short code fragment that compares a fixed memory address with 9, then branches if the comparison was less or equal, then returns.
- `update_conditional_fields`: Performs multiple range checks on structure fields in a6 and global variables against boundary values derived from globals at offsets 48414 and 48416.
- `frag_clr_move_bsr_cmpi_bne_rts`: Short code fragment that clears the memory at an offset from a5, then copies 4 to the memory at a5, then calls another routine, then compares the memory at an offset from a5 with 0, then branches if the last result was not zero, then copies the memory at a3 to the memory at an offset from a6, then returns.
- `frag_move_rts_5`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a6, then returns.
- `frag_clr_move_bsr_cmpi_bne_rts_2`: Short code fragment that clears the memory at an offset from a5, then copies 6 to the memory at a5, then calls another routine, then compares the memory at an offset from a5 with 0, then branches if the last result was not zero, then copies the memory at an offset from a3 to the memory at an offset from a6, then returns.
- `frag_move_rts_6`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a6, then returns.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6, then copies the memory at an offset from a3 to the memory at an offset from a6 (2 times in a row), then clears the memory at an offset from a6, then returns.
- `frag_tst_beq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_bne_bra`: Short code fragment that compares a fixed memory address with 10, then branches if the last result was not zero, then jumps to another point in the code.
- `check_dual_coordinate_bounds`: Checks that d6 falls within the range of a global value plus 10 to plus 21, and that d7 falls within the range of another global value plus 2 to plus 29.
- `frag_andi_rts`: Short code fragment that masks the condition codes with 254, then returns.
- `validate_bounds_and_reset_flag`: Tests a global byte for zero, then checks that two coordinate words at offsets 2 and 4 of the structure in a6 fall within bounds defined by global threshold values, with an additional check that offset 2 plus 15 does not exceed the upper bound.
- `frag_andi_rts_2`: Short code fragment that masks the condition codes with 254, then returns.
- `frag_cmpi_bne_bra_2`: Short code fragment that compares a fixed memory address with 10, then branches if the last result was not zero, then jumps to another point in the code.
- `check_bounds_set_flag`: Reads a word from a global variable, subtracts 6, and checks whether the result falls within a range defined by two words at offsets 2 and 4 of the structure in a6; then reads another global word, adds 2, subtracts the word at offset 6, and performs a similar range check against offset 4.
- `frag_andi_rts_3`: Short code fragment that masks the condition codes with 254, then returns.
- `validate_scroll_bounds_and_update`: Saves registers d0 through d7 and a3 through a4, then reads a word at offset 2 of the structure in a6 and checks it against bounds of minus 16 and 319.
- `advance_scroll_position_and_check`: Adds the word at offset 8 of the structure in a5 to the word at offset 2 of the structure in a6, adds 16, masks off the low 4 bits with an AND against -16, and stores the result back to offset 2 of a6.
- `frag_move_bsr_bcc_clr_movem_rts`: Short code fragment that copies 216 to d1, then calls another routine, then branches if the carry flag is clear, then clears the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `frag_movem_move_bclr_rts`: Short code fragment that restores saved registers from the stack, then copies 0 to the memory at a5, then clears bit 0 of the memory at a6, then returns.
- `scan_table_for_matching_entry`: Adds 32 to d6 and 20 to d7, then uses masked low nibbles of both values to compute a row count and column start index.
- `scan_table_for_threshold`: Iterates over a two-dimensional table pointed to by a4, advancing through rows spaced 96 bytes apart using d5 as the outer loop counter and d3/d4 as inner counters.
- `frag_ori_rts`: Short code fragment that merges 1 into the condition codes, then returns.
- `frag_cmpi_bne_bsr_bcc_move_ori_rts`: Short code fragment that compares the memory at an offset from a5 with 19, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is clear, then copies 21 to the memory at an offset from a5, then copies an address to the memory at an offset from a6, then merges 1 into the condition codes, then returns.
- `frag_cmpi_bne_bsr_bcc_move_ori_rts_2`: Short code fragment that compares the memory at an offset from a5 with 20, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is clear, then copies 22 to the memory at an offset from a5, then copies an address to the memory at an offset from a6, then merges 1 into the condition codes, then returns.
- `frag_cmpi_bne_beq_bra`: Short code fragment that compares the memory at an offset from a5 with 32, then branches if the last result was not zero, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies an address to the memory at an offset from a6, then jumps to another point in the code.
- `frag_cmpi_bne_beq_bra_2`: Short code fragment that compares the memory at an offset from a5 with 33, then branches if the last result was not zero, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies an address to the memory at an offset from a6, then jumps to another point in the code.
- `frag_cmpi_bne_beq_bra_3`: Short code fragment that compares the memory at an offset from a5 with 34, then branches if the last result was not zero, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `initialize_structure_fields`: Stores a long constant into offset 32 of the structure in a6, writes byte value 113 to offset 2 of the structure in a5, sets words at offsets 38 and 40 of the a6 structure to 1, clears the byte at offset 42, then loads a pointer from offset 4 of a5, reads the word it points to, sets bit 14 of that word, writes it back, and sets bit 0 of the condition codes.
- `frag_andi_rts_4`: Short code fragment that masks the condition codes with 254, then returns.
- `advance_pointer_set_byte_pairs`: Advances the pointer in a1 by the signed 16-bit value in d4, then stores ten pairs of bytes into consecutive memory locations addressed by d5: each pair consists of the constant 196 followed by one of the values 148, 156, 164, 172, 180, or 188.
- `write_bytes_to_d5_register`: Writes twelve bytes into register d5 using OR immediate operations, alternately setting the high byte to 196 and writing the low-byte values 100, 108, 116, 124, 132, and 140 in sequence.
- `build_third_byte_pair_set`: ORs pairs of byte constants into d5 in sequence: 196 paired with 52, then 196 with 60, then 196 with 68, then 196 with 76, and finally 196 with 92.
- `or_immediates_into_d5`: Performs twelve OR-immediate-byte operations on d5, each time ORing one of six even byte values (4, 12, 20, 28, 36, or 44) into the lower byte of d5, preceded each time by ORing the constant 18 into the lower byte of d5.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_tst_beq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then returns.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `conditionally_load_data_and_call`: Tests a global byte at an absolute address for zero; if nonzero it branches away and does nothing.
- `conditionally_load_second_data_block`: Tests the same global byte as the previous routine for zero; if nonzero it branches away.
- `process_blitter_data`: Performs eight blit operations using the Amiga custom blitter registers, copying data between chip RAM regions in 8192-byte increments with a transfer size of 12820 words each.
- `populate_data_structure`: Copies data from a source list pointed to by a0 into a series of five structured blocks starting at a global address, each block spaced 44 bytes apart.
- `frag_movem_move_lea_bclr_dbra_rts`: Short code fragment that saves registers on the stack, then copies 0 to a fixed memory address, then copies 5 to d0, then loads the address of a fixed memory address into a0, then clears bit 0 of the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `reset_global_variables`: Clears four consecutive bytes in a global area to zero, then clears bit 0 of twelve separate global variables spaced at regular intervals.
- `conditionally_clear_variables`: Tests four pairs of global bytes; for each pair, if the first byte is nonzero and the second byte in that group is also nonzero, it clears the first byte to zero and clears bit 0 of three associated global variables.
- `initialize_sprite_block`: Initializes one sprite block by writing position words from registers d0 and d1, zeroing velocity or animation fields, setting a status flag, and copying five longwords of configuration data from a table indexed by the lower 16 bits of d2 multiplied by 24.
- `initialize_object_slot_group`: Selects one of four object slot groups by testing a sequence of allocation flags, then initializes three sub-slots within that group.
- `copy_bytes_with_terminator_marker`: Reads a count from d0 and iterates through source bytes pointed to by a0, writing each byte into the buffer at a1.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 321 to d0, then loads the address of a fixed memory address into a0, then copies 255 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `check_global_state`: Tests a global word variable and a byte flag at offset 30 of a state area; if the word is nonzero and the flag is clear, it zeroes the word and calls another routine when a second word counter is zero.
