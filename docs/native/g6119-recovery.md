# Game 6119 (chip's challenge (1990)(u. s. gold)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06119). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (945200 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 40 raw-word lines |
| Functions named and described | pass, 300 of 300 named (0 author symbols), 300 of 300 described (79 by rule, 150 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3891 of 3891 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7632 of 7632 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 10780 |
| code | 28740 |
| data | 6575 |
| padding | 33 |
| unused | 899072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Chip's Challenge (1990)(U. S. Gold)[cr CSL].adf:bootblock | 1 | 281 | 13 |
| logged disk load from Chip's Challenge (1990)(U. S. Gold)[cr CSL].adf boot-block load | 1 | 99 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6630 | 255 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 599 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |

## Cases handled

- chip's challenge (1990)(u. s. gold)[cr csl]/Chip's Challenge (1990)(U. S. Gold)[cr CSL].adf: the boot block reads 5632 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- runtime segment an address: 3419 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 449 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 23 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 11 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 11 immediate
- chip's challenge (1990)(u. s. gold)[cr csl]/Chip's Challenge (1990)(U. S. Gold)[cr CSL].adf: 1 logged loads cover 0 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Chip's Challenge (1990)(U. S. Gold)[cr CSL].adf:bootblock

- `branch_to_decode_and_trap`: Branches unconditionally to another routine in the boot block, then stores the value in a0 into an absolute address at 128 and executes a software trap instruction number 0.
- `initialize_system_and_start_task`: Disables all DMA and interrupts by writing 32767 to DMACON and INTENA, raises the interrupt priority level, sets a stack pointer, calls a video initialization routine, fills sixteen color registers with white, loads eight copper list commands into chip memory, installs an exception handler vector, and triggers a trap to start the main task.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_video_registers`: Writes video register values to a memory area at chip memory in a loop of four iterations, incrementing the source address by 8000 each time.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_move_bsr_moveq_lea_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 3 to a fixed memory address, then calls another routine, then loads 2 into d6, then copies 128 to d7, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_lea_mulu_move_movem_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then multiplies d0 by 12 (unsigned), then copies an indexed entry from a1 to d6, then copies an indexed entry from a1 to d7, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `adjust_disk_motor_speed`: Updates a disk motor control register in CIAB based on an input value in d6, adjusts a global counter at chip memory by incrementing or decrementing it depending on comparison, and waits briefly with a delay loop while toggling bits in the same hardware register.
- `frag_lea_bset_bclr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then sets bit 6 of the memory at a5, then sets bit 5 of the memory at a5, then sets bit 4 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `wait_for_joystick_ready`: Calls another routine, sets bit 1 in CIAB port B, then tests bit 4 of CIAA port A in a loop.
- `frag_lea_bset_bclr_rts_2`: Short code fragment that loads the address of a fixed memory address into a5, then sets bit 3 of the memory at a5, then sets bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `process_disk_dma_blocks_loop`: Calls a setup routine, computes a target address by adding d7 shifted left by 2 to a base pointer in a0, and stores it into a global variable at a fixed address.
- `decode_disk_track_data`: Configures the floppy disk controller by setting DMA, audio, sync, pointer, length, and interrupt registers, then waits for drive readiness via the user port.

### logged disk load from Chip's Challenge (1990)(U. S. Gold)[cr CSL].adf boot-block load

- `pop_data_byte_and_shift`: Pops a 32-bit value from the stack pointed to by a0, stores its low byte through the pointer in a5, sets the full extend flag in the condition code register, rotates that value right by one bit through the extend flag, and returns.
- `count_set_bits_in_word`: Loops d1 times, shifting a 32-bit value in d0 right by one each iteration and rotating the carry into d2 to accumulate a count of set bits.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_level_and_reset_state`: Initializes game state by resetting multiple global variables to zero, building a random maze graph, decoding sprite data into chip memory at two bitmap addresses, copying word pairs to destination tables, and computing decimal digit representations for display values.
- `update_game_state_flags`: Checks two global bytes for specific conditions; if the first byte is zero and the second is non-zero, it calls a coordinate-and-string update routine, sets several global bytes to fixed values (one to -1, others to 0), then calls a data-copy routine before setting the first global byte to zero and returning.
- `frag_movea_moveq_move_jsr_rts`: Short code fragment that copies an address to a1, then copies an address to a0, then loads 7 into d6, then copies 288 to d7, then calls another routine, then returns.
- `frag_movea_moveq_move_jsr_rts_2`: Short code fragment that copies an address to a1, then copies an address to a0, then loads 7 into d6, then copies 288 to d7, then calls another routine, then returns.
- `validate_entries_and_trigger_action`: Checks a global counter and returns if positive, otherwise loops through 128 entries in a table at a fixed address, comparing each entry's word against four computed offsets derived from a global coordinate value.
- `update_coordinates_and_select_string`: Tests a global word for positive; if not positive, reads two 16-bit values from globals, adds fixed offsets of 32 and 28 respectively, and stores the results into two other globals.
- `process_joystick_input_and_dispatch`: Reads joystick port data via a VBL wait routine, extracts directional bits to select a movement direction (stored in d2) and an action key value (in d1), then checks these against multiple lookup tables of valid key-to-action mappings before conditionally clearing the selected bit from the input mask.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `frag_bsr_move_jsr_rts`: Short code fragment that calls another routine, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `handle_button_zero_input`: Tests a global busy flag and calls an external routine if set, then checks bit 0 of the input value to conditionally write 8 to a control variable.
- `handle_button_one_input`: Checks a global busy flag and an external routine, then tests bit 1 of the input value to conditionally write 8 to a control variable.
- `handle_button_three_input`: Tests a global busy flag and calls an external routine if set, then checks bit 3 of the input value to conditionally write 8 to a control variable.
- `handle_button_two_input`: Checks a global busy flag and an external routine, then tests bit 2 of the input value to conditionally write 8 to a control variable.
- `process_input_event`: Selects different data based on which of four low bits is set in d0, updates a global pointer with the address of that data and stores an index in d2.
- `validate_and_update_state`: Loads a pointer from a global variable and reads a word value through it, then scans a byte table starting at a fixed address looking for a matching entry.
- `toggle_direction_bit_two_state`: Tests a global byte for nonzero and exits if set; otherwise stores 16 to a global word, loads a direction byte from a global, tests bit 2 of it, and calls another routine with value 2 or 8 depending on the result.
- `toggle_direction_bit_three_state_four`: Tests a global byte for nonzero and exits if set; otherwise stores 17 to a global word, loads a direction byte from a global, tests bit 3 of it, and calls another routine with value 2 or 4 depending on the result.
- `frag_move_bsr_tst_bne_rts`: Short code fragment that copies 4 to d0, then calls another routine, then tests d7, then branches if the last result was not zero, then copies 2 to d0, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `frag_andi_move_rts`: Short code fragment that masks d0 with 6, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `toggle_direction_bit_three_state_one`: Tests a global byte for nonzero and exits if set; otherwise stores 18 to a global word, loads a direction byte from a global, tests bit 3 of it, and calls another routine with value 1 or 4 depending on the result.
- `frag_move_bsr_tst_bne_rts_2`: Short code fragment that copies 4 to d0, then calls another routine, then tests d7, then branches if the last result was not zero, then copies 1 to d0, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `frag_andi_move_rts_2`: Short code fragment that masks d0 with 5, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `toggle_direction_bit_two_state_one`: Tests a global byte for nonzero and exits if set; otherwise stores 19 to a global word, loads a direction byte from a global, tests bit 2 of it, and calls another routine with value 1 or 8 depending on the result.
- `handle_directional_input_selection`: Checks a global state variable for value 61 and tests two other globals for values 4 or 144 with specific sub-conditions, adjusting coordinate globals at offsets from the base and writing direction bytes.
- `process_directional_input_and_validate`: Reads directional input flags from a global variable, applies corresponding offsets of 144 or 4 to coordinates, and validates movement by checking against a table at absolute address 59b7c and a list of entries.
- `frag_dbra_bra`: Short code fragment that loops back while counting down d7, then jumps to another point in the code.
- `check_key_against_table`: Adds d4 to d3 to form an index, reads a longword from a table at absolute address 59b7c indexed by that value, rotates it right by 7 bits, then scans a null-terminated byte string loaded via PC-relative LEA comparing each byte against the low byte of the rotated value; branches to a handler on match or continues scanning until the terminator.
- `frag_move_lea_cmp_beq_dbra_bra`: Short code fragment that copies 127 to d0, then loads the address of a fixed memory address into a1, then loads the address of the memory at an offset from a1 into a1, then compares d3 with the memory at a1, then branches if the last result was zero, then loops back while counting down d0, then jumps to another point in the code.
- `frag_lea_clr_move_beq_cmp_bne_bra`: Short code fragment that loads the address of a location in the code into a5, then clears d6, then copies the memory at a5 (advancing a5) to d6, then branches if the last result was zero, then compares d6 with d5, then branches if the last result was not zero, then jumps to another point in the code.
- `check_item_table_and_reposition`: Scans a null-terminated table at a PC-relative address for a matching entry by comparing against d5, then masks the next data byte with a global flag and branches away if nonzero.
- `frag_st_bsr_clr_jsr_rts`: Short code fragment that sets a fixed memory address to all ones, then calls another routine (2 times in a row), then clears a fixed memory address, then calls another routine, then returns.
- `frag_st_bsr_clr_jsr_rts_2`: Short code fragment that sets a fixed memory address to all ones, then calls another routine (2 times in a row), then clears a fixed memory address, then calls another routine, then returns.
- `frag_st_bsr_clr_jsr_rts_3`: Short code fragment that sets a fixed memory address to all ones, then calls another routine (2 times in a row), then clears a fixed memory address, then calls another routine, then returns.
- `frag_st_bsr_clr_jsr_rts_4`: Short code fragment that sets a fixed memory address to all ones, then calls another routine (2 times in a row), then clears a fixed memory address, then calls another routine, then returns.
- `check_and_execute_action`: Tests whether a global byte is zero and compares a word at a fixed address against the value 38.
- `frag_move_bsr_jsr_rts`: Short code fragment that copies 128 to d7, then calls another routine, then copies 15 to a fixed memory address, then calls another routine, then returns.
- `frag_cmpi_beq_addq_rts`: Short code fragment that compares a fixed memory address with 48, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns.
- `frag_cmpi_beq_move_st_rts`: Short code fragment that compares a fixed memory address with 57, then branches if the last result was zero, then copies 2 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_cmpi_beq_move_jsr_rts`: Short code fragment that compares a fixed memory address with 67, then branches if the last result was zero, then copies 13 to a fixed memory address, then calls another routine, then returns.
- `frag_cmpi_beq_move_jsr_bsr_rts`: Short code fragment that compares a fixed memory address with 75, then branches if the last result was zero, then copies 13 to a fixed memory address, then calls another routine, then copies a location in the code to d5, then calls another routine, then returns.
- `frag_addq_bsr_clr_jsr_rts`: Short code fragment that adds 1 to a fixed memory address, then calls another routine (2 times in a row), then clears a fixed memory address, then calls another routine, then returns.
- `frag_addq_bsr_clr_jsr_rts_2`: Short code fragment that adds 1 to a fixed memory address, then calls another routine (2 times in a row), then clears a fixed memory address, then calls another routine, then returns.
- `frag_addq_bsr_clr_jsr_rts_3`: Short code fragment that adds 1 to a fixed memory address, then calls another routine (2 times in a row), then clears a fixed memory address, then calls another routine, then returns.
- `frag_addq_bsr_clr_jsr_rts_4`: Short code fragment that adds 1 to a fixed memory address, then calls another routine (2 times in a row), then clears a fixed memory address, then calls another routine, then returns.
- `decrement_and_process_countdown`: Decrements a word counter at a global variable, and if it was nonzero, loads the new value into d0 with a pointer to a nearby data table and calls another routine to divide and store decimal digits.
- `frag_bsr_move_jsr_rts_2`: Short code fragment that calls another routine, then copies 11 to a fixed memory address, then calls another routine, then returns.
- `frag_tst_beq_subq_bsr_move_jsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then calls another routine (2 times in a row), then copies 2 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_jsr_bsr_rts`: Short code fragment that copies 1 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_tst_beq_subq_bsr_move_jsr_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then calls another routine (2 times in a row), then copies 2 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_jsr_bsr_rts_2`: Short code fragment that copies 1 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_tst_beq_subq_bsr_move_jsr_bra_3`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then calls another routine (2 times in a row), then copies 2 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_jsr_bsr_rts_3`: Short code fragment that copies 1 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_tst_beq_bsr_move_jsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine (2 times in a row), then copies 2 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_jsr_bsr_rts_4`: Short code fragment that copies 1 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_tst_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was zero.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a5, then copies an indexed entry from a5 to d0, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `frag_st_clr_jsr_rts`: Short code fragment that sets a fixed memory address to all ones, then clears a fixed memory address, then calls another routine, then returns.
- `frag_tst_bne_move_jsr_st_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 8 to a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then sets d6 to all ones, then copies 5 to a fixed memory address, then jumps to another point in the code.
- `check_flags_and_initialize_state`: Tests a global byte flag and branches if nonzero, then writes value 10 to a global word and calls another routine.
- `initialize_game_state_variables_2`: Sets a global variable to 7, calls a routine at an absolute address, then loads two word values from PC-relative offsets, adds corresponding values from adjacent memory locations, and adds 32 and 28 respectively before calling a table-lookup routine.
- `frag_move_bsr_tst_bne_rts_3`: Short code fragment that copies a location in the code to d5, then calls another routine, then tests d7, then branches if the last result was not zero, then copies d0 to d5, then copies a location in the code to d0, then branches if the last result was not zero, then copies d5 to d0, then returns.
- `frag_move_beq_clr_rts`: Short code fragment that copies d0 to a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then copies 6 to a fixed memory address, then clears d0, then returns.
- `frag_move_andi_cmp_beq_jsr_rts`: Short code fragment that copies d0 to d1, then masks d0 with 7, then compares d1 with d0, then branches if the last result was zero, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `frag_move_andi_cmp_beq_jsr_rts_2`: Short code fragment that copies d0 to d1, then masks d0 with 13, then compares d1 with d0, then branches if the last result was zero, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `frag_move_andi_cmp_beq_jsr_rts_3`: Short code fragment that copies d0 to d1, then masks d0 with 5, then compares d1 with d0, then branches if the last result was zero, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `check_flags_and_branch_accordingly`: Tests two global bytes at fixed addresses; if the first is nonzero it branches away, and if the second is zero it also branches away.
- `frag_btst_beq_move_addi_bra`: Short code fragment that tests bit 1 of d0, then branches if the last result was zero, then copies a location in the code to d1, then adds 144 to d7, then jumps to another point in the code.
- `frag_btst_beq_move_addi_bra_2`: Short code fragment that tests bit 2 of d0, then branches if the last result was zero, then copies a location in the code to d1, then adds 65532 to d7, then jumps to another point in the code.
- `check_collision_against_object_table`: Tests bit 3 of d0; if set, loads a table index from a global and adds 4 to d7, then looks up a byte in a local table.
- `frag_clr_move_rts`: Short code fragment that clears d0, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `find_minimum_and_spawn_entry`: Searches a table of 16-bit values starting at a fixed memory location for the minimum value within a range, storing the best pointer in a global variable.
- `handle_game_control`: Processes different control inputs based on a value in d1 matching constants 49 through 52, decrementing the corresponding byte counter in a global variable for each case.
- `frag_bclr_rts`: Short code fragment that clears bit d2 of d0, then returns.
- `update_memory_blocks`: Iterates 1297 times through four memory blocks spaced 5184 bytes apart starting at chip memory address 59b7c.
- `frag_move_bsr_rts`: Short code fragment that copies a location in the code to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then calls another routine, then copies a location in the code to a fixed memory address, then returns.
- `frag_movea_move_rts`: Short code fragment that copies a location in the code to a1, then copies d7 to the memory at a1, then copies d7 to the memory at an offset from a1 (3 times in a row), then returns.
- `frag_movea_clr_rts`: Short code fragment that copies a location in the code to a1, then clears the memory at a1, then clears the memory at an offset from a1 (3 times in a row), then returns.
- `frag_rol_move_movea_lea_clr_rts`: Short code fragment that rotates d2 left by 1, then copies a location in the code to d4, then copies a location in the code to a1, then loads the address of an indexed entry from a1 into a1, then clears the memory at a1, then clears the memory at an offset from a1 (3 times in a row), then returns.
- `frag_rol_move_movea_lea_rts`: Short code fragment that rotates d2 left by 1, then copies a location in the code to d4, then copies a location in the code to a1, then loads the address of an indexed entry from a1 into a1, then copies d7 to the memory at a1, then copies d7 to the memory at an offset from a1 (3 times in a row), then returns.
- `process_horoscope_input_display`: Processes input by comparing against three string tables (referencing horoscope texts like 'SAGITTARIANS MAKE BETTER LOVERS'), then clears a screen area, converts four sets of 3979 word values via a subroutine into separate output buffers, and updates the copper list at chip base plus 384 in a loop of 29992 iterations to display results.
- `process_bit_fields`: Tests bits 7 down to 0 of d0 in a loop, setting corresponding bits in d1 and incrementing a counter.
- `initialize_text_and_display_data`: Calls several initialization routines in sequence, sets a global flag byte to 255, then loads six different text string pointers with corresponding decimal lengths and calls another routine for each.
- `frag_subq_tst_bne_cmp_rts`: Short code fragment that subtracts 1 from d7, then tests a fixed memory address, then branches if the last result was not zero, then compares d7 with 0, then branches if the last result was not zero, then returns.
- `run_level_main_loop`: Initializes global data, clears a 54-word table starting at a local buffer, then repeatedly loads sprite data from two source tables with vertical-blank synchronization.
- `load_offsets_and_test_condition`: Adds 2 to a pointer in a3, then adds three successive words from the address in a4 into registers d0, d1, and d2 while advancing a4.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of an indexed entry from a1 into a1, then calls another routine, then jumps to another point in the code.
- `frag_cmp_bgt_bra`: Short code fragment that compares d6 with a fixed memory address, then branches if the comparison was greater, then jumps to another point in the code.
- `initialize_and_run_main_loop`: Displays two command streams of 183 bytes each with vertical-blank synchronization, initializes game state and variant parameters, then enters a main loop that waits for vertical blank, copies animation frame data, decrements a word counter at offset 7688 by 2 (resetting to zero when it exceeds 63744), and copies an input string from the buffer at offset 7690.
- `frag_sf_st_lea_bsr_move_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then sets a fixed memory address to all ones, then loads the address of a location in the code into a0, then calls another routine, then copies an address to a fixed memory address, then returns.
- `initialize_game_state`: Sets multiple fields in a structure pointed to by a6 to specific fixed values: stores -1 at offset 68, clears offset 70, stores 2544 at offset 64, clears offset 66, stores an absolute address at offset 84, copies a global long word to offset 80, stores -2 at offsets 100 and 102, and stores a fixed value at offset 88.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a location in the code to a1, then copies 3999 to d7, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d7, then returns.
- `frag_move_rts`: Short code fragment that copies 2544 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then copies a location in the code to the memory at an offset from a6, then copies 65534 to the memory at an offset from a6 (2 times in a row), then copies 51221 to the memory at an offset from a6, then returns.
- `copy_animation_frame_data`: Decrements a global countdown counter and, when it reaches zero, resets it to 5 and advances a frame index by 4 (wrapping at 36).
- `decompress_tile_data_to_chip_memory`: First copies 12288 bytes from a packed source table in Chip RAM to a destination buffer at address 61400.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_sf_st_lea_bsr_bra`: Short code fragment that clears a fixed memory address (2 times in a row), then sets a fixed memory address to all ones, then loads the address of a location in the code into a0, then calls another routine, then jumps to another point in the code.
- `process_command_byte_stream_2`: Reads bytes sequentially from a lookup table, comparing each byte against a global variable and advancing an offset by four per iteration.
- `copy_memory_blocks_and_load`: Calls several setup routines, then copies 32000 bytes from offset 128 of a global buffer to its start using a byte loop.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `frag_move_bsr_moveq_lea_rts_2`: Short code fragment that copies 255 to a fixed memory address, then copies 3 to a fixed memory address, then calls another routine, then loads 2 into d6, then copies 128 to d7, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_lea_mulu_move_movem_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then multiplies d0 by 12 (unsigned), then copies an indexed entry from a1 to d6, then copies an indexed entry from a1 to d7, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `adjust_disk_motor_speed_2`: Compares the value in d6 against 165 and returns if greater.
- `frag_lea_bset_bclr_rts_3`: Short code fragment that loads the address of a fixed memory address into a5, then sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then sets bit 6 of the memory at a5, then sets bit 5 of the memory at a5, then sets bit 4 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `wait_for_disk_ready`: Calls another routine, sets bit 1 of CIAB PRB (drive motor on), then tests bit 4 of CIAA PRA (disk ready or track zero).
- `frag_lea_bset_bclr_rts_4`: Short code fragment that loads the address of a fixed memory address into a5, then sets bit 3 of the memory at a5, then sets bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `process_disk_dma_blocks_in_loop`: Calls a setup routine, computes an end address by shifting d7 left by 2 and adding it to the result from a0, then stores that end address in a global variable.
- `verify_disk_track_checksums`: Reads ten disk tracks into a DMA buffer at a fixed address, searching for the sync pattern 17545 on each track to extract its sector number and checksum.
- `update_state_from_global_value`: Loads a global word value, falling back to another global if nonzero, then compares it against 75.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a location in the code to d0, then calls another routine, then returns.
- `initialize_alternating_buffer_pair`: Selects between two memory regions based on whether a global pointer equals a specific address, swaps the alternate pointer in another global, then clears four blocks of five longwords each at the chosen region and stores the end pointer in a global variable.
- `compare_two_word_arrays`: Loads pointers to two word arrays from globals and iterates 39 elements from each.
- `initialize_second_buffer_pair`: Selects between two memory regions based on whether a global pointer equals a specific address, stores the chosen region into two globals, then clears four blocks of five longwords each at that region using a loop with counter d7.
- `check_table_for_zero_entry`: Loops through up to 39 consecutive 16-bit words starting at a global pointer in a0, checking each for zero or equality with the value in d5.
- `calculate_and_display_accumulated_value`: Multiplies a global variable by 500, then iterates a loop subtracting the doubled result from itself for a count read from another global variable.
- `frag_move_bra`: Short code fragment that copies 6 to d7, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 4 to d7, then jumps to another point in the code.
- `frag_move_addi_dbra_rts`: Short code fragment that copies 3 to d7, then copies the memory at a1 to d0, then adds 48 to d0, then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `compute_and_store_sprite_position`: Checks three global flags and exits early if any are nonzero.
- `store_four_rotated_values`: Reads four long values from offsets -144, 4, 144, and -4 relative to pointer a1, calls a rotation subroutine on each, and stores the resulting words into four consecutive global variables starting at offset 14222.
- `load_and_rotate_table_entry`: Loads a base address from a fixed location, adds two word offsets d1 and d2 to form an index, reads a long value from that computed address, calls a rotation subroutine on it, pushes the result onto the stack, calls another routine, then retrieves the rotated word from the stack and returns.
- `rotate_and_store_indexed_values`: Computes an address by adding d2 to a base table pointer, reads five long values from that address and offsets -144, 4, 144, and -4 relative to it, calls a rotation subroutine on each, stores four results into consecutive globals starting at offset 14230, and returns the first rotated value in d0.
- `frag_ror_rts`: Short code fragment that rotates d0 right by 7, then returns.
- `update_eight_sprite_positions`: Saves registers d0 through d3, initializes d0 to 216 and d1 to 139 as starting coordinates, loads a base address into a3, and sets up a loop counter of 7 in d6.
- `clear_and_populate_index_table`: Clears 39 longwords at a global table address, then iterates 1297 entries of a source array checking for sentinel values 8576 and 8448.
- `validate_entry_against_table`: Checks a global word against constants 57 and 107, setting d7 to -1 immediately if either matches.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 19 to d7, then copies 1001 to the memory at a0 (advancing a0), then clears the memory at a0 (advancing a0), then loops back while counting down d7, then copies 1000 to the memory at a0, then returns.
- `find_and_store_entry_in_table`: Walks through an array of three-word entries starting at a fixed address, comparing the first word against 1000.
- `process_data_entries_with_type_dispatch`: Calls a setup routine, then loads a data pointer at a fixed address and reads a type word from it.
- `copy_word_pairs_to_destinations`: Loads a pointer from a global variable, advances it by offset 1122 to form a source address, sets two fixed destination pointers in a4 and a5, and calls a copy subroutine.
- `copy_spread_words_to_destinations`: Copies one word each from four source pointers spaced 8000 bytes apart into two destination pointers a4 and a5, advancing both destinations by two words per iteration.
- `copy_blocks_with_alternate_handler`: Loads a pointer from a global variable, adds offset 1122 to form a source address, loads two fixed destination addresses into a4 and a5, and calls a copy subroutine.
- `copy_four_blocks_fixed`: Copies 144 words from two source pointers into four destination locations spaced 32768 bytes apart, advancing each destination pointer by 40 (40 decimal) bytes per iteration and looping 144 times.
- `wait_vpos_then_copy_sprite_data`: Reads byte at the VHPOSR hardware register address and loops until it equals -1 (255 unsigned).
- `decrement_counter_reset_ten`: Tests a global flag byte and exits if zero; otherwise decrements a global word counter, resets it to 10 when it reaches zero, and calls another routine if the counter is between 4 and 5 inclusive, or sets a separate global byte to 1 if the counter exceeds 5.
- `frag_lea_bsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a3, then loads the address of a location in the code into a4, then calls another routine, then copies 224 to d0, then copies 41 to d1, then calls another routine, then returns.
- `frag_lea_bsr_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a3, then loads the address of a location in the code into a4, then calls another routine, then copies 224 to d0, then copies 73 to d1, then calls another routine, then returns.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a3, then loads the address of a location in the code into a4, then calls another routine, then copies 224 to d0, then copies 120 to d1, then calls another routine, then returns.
- `frag_bsr_lea_move_rts_2`: Short code fragment that calls another routine, then loads the address of a location in the code into a3, then loads the address of a location in the code into a4, then calls another routine, then copies 224 to d0, then copies 120 to d1, then calls another routine, then returns.
- `frag_move_bra_3`: Short code fragment that copies an address to d1, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 10000 to d1, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 1000 to d1, then jumps to another point in the code.
- `divide_and_store_decimal_digits`: Divides the value in d0 by 100 using unsigned division, stores the quotient byte at the address in a0 and advances the pointer.
- `frag_or_ori`: Short code fragment that merges the memory just below a0 (moving a0 down) into d3, then merges 16 into d0, then merges 232 into d0, then merges 100 into d0, then merges 10 into d0, then merges 1 into d0.
- `subtract_value_loop`: Repeatedly subtracts the value in d1 from d0 as long as the result remains non-negative, incrementing a counter in d2 each iteration, and returns with d0 holding the final difference or restores the original d0 if the result went negative.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a5, then copies the memory at a4 (advancing a4) to d2, then calls another routine, then copies the memory at a4 (advancing a4) to d2, then calls another routine, then copies the memory at a4 (advancing a4) to d2, then calls another routine, then returns.
- `frag_andi_rol_lea_move_rts`: Short code fragment that masks d2 with 255, then rotates d2 left by 7, then loads the address of an indexed entry from a3 into a1, then copies a1 to the memory at a5 (advancing a5), then returns.
- `frag_movea_bsr_addi_rts`: Short code fragment that copies a location in the code to a1, then calls another routine, then adds 16 to d0, then copies a location in the code to a1, then calls another routine, then adds 16 to d0, then copies a location in the code to a1, then calls another routine, then returns.
- `copy_four_blocks_computed_offset`: Computes a byte offset from two input values using arithmetic right shift by 3, left shift by 5 and 3, and addition, then copies 16 words from a source pointer into four destination locations spaced 32768 bytes apart, advancing each destination by 40 (40 decimal) bytes per iteration.
- `iterate_nested_loop_with_rotation`: Initializes two counters and iterates through a nested loop structure, reading a byte from the pointer in a1, rotating it left by 7 bits, using the result as an index into a table pointed to by a5, and calling another routine with a count of 15 or 7 depending on the outer counter.
- `copy_four_blocks_rotated_offset`: Performs rotate-left operations on two input values to compute a byte offset into a base table pointer, then copies words from a source in a0 into four destination locations spaced 32768 bytes apart, advancing each by 40 (40 decimal) bytes per iteration controlled by d7.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 3 into d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `set_color_registers_from_table`: Copies 16 words from a global table into the Amiga custom color registers starting at offset 32 (COLOR16 through COLOR31) and also stores each word sequentially into a separate global variable area, looping 16 times.
- `convert_nibbles_via_lookup_table`: Processes 16 input words by extracting three 4-bit nibbles from each, looking up each nibble in a byte table, combining the results with shifts and additions to form an output word, and storing the converted values sequentially into a global destination.
- `frag_sf_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `handle_timer_interrupt_and_countdown`: Saves all registers, calls another routine, increments a global byte counter, reads two words from offsets 10 and 12 of the structure in a6 via helper routines, and stores results into global bytes.
- `wait_fire_button_restore_dma`: Waits until bit 6 of the CIA PRA port is set, saves d7 on the stack, then loops up to 512 times writing a decrementing counter to the custom chip color register while polling bit 7 of CIA PRA. When bit 7 becomes set it restores all DMA channels and interrupts by writing 32767 to both the DMA control and interrupt enable registers.
- `restore_registers_enable_dma_interrupts`: Pops d7 from the stack, writes 32767 to both the DMA control and interrupt enable registers to re-enable all DMA channels and interrupts, executes a trap instruction, then modifies d7 with an OR immediate before falling through.
- `frag_ori_move_clr_rts`: Short code fragment that merges 0 into d0, then copies 16384 to the memory at an offset from a6, then copies 69796 to a fixed memory address, then copies 136 to a fixed memory address, then copies 32776 to the memory at an offset from a6, then copies 1 to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies 49152 to the memory at an offset from a6, then returns.
- `process_keyboard_serial_data`: Reads the keyboard serial data from CIAA_SDR, inverts it with exclusive OR, stores it via two subroutines, then clears the serial data register and acknowledges the interrupt.
- `update_keyboard_bitmap_bit`: Rotates the input byte, derives a byte index and bit index, then sets the selected bitmap bit for a press or clears it for a release before returning.
- `frag_ror_bmi_lea_andi_btst_bne_move_rts`: Short code fragment that rotates d0 right by 1, then branches if the last result was negative, then loads the address of a location in the code into a0, then masks d0 with 127, then tests bit 7 of d0, then branches if the last result was not zero, then copies an indexed entry from a0 to a fixed memory address, then returns, then clears a fixed memory address, then returns.
- `read_joystick_fire_buttons`: Reads bit d1 of the CIA parallel register to detect a fire button state, tests bits 9 and 1 of an input word in d0 to set result bits 2 and 3, then shifts and XORs d0 to test edge-detect bits for setting result bits 0 and 1, returning the combined byte in d0.
- `copy_word_pairs_with_counter`: Loops d6 times, reading a long from the source buffer pointed to by a1 and writing four words to the destination buffer at a0: the counter in d7, the upper half of the source word, the counter plus 2, and the lower half of the source word.
- `update_bit_shift_registers`: Reads two global bytes, performs a multi-step bit manipulation involving shifts right by 2 and 1 with carry propagation via roxl and roxr across the two values, then writes the results back to the same two global byte locations.
- `clear_buffers_and_decode_sprite_data`: Clears two global memory regions (1280 bytes and 280 bytes) by storing zeros in a loop.
- `compute_sprite_coordinate_values`: Extracts the lower 2 bits and upper 6 bits from d0 as a direction index, stores them at offsets 4 and 5 of the structure in a3, then reads two bytes from offsets 127 and 255 of the structure in a0.
- `frag_clr_move_bsr_rts`: Short code fragment that clears the memory at a1 (advancing a1) (2 times in a row), then clears the memory at a1, then copies d3 to d0, then copies d4 to d1, then calls another routine, then returns.
- `frag_clr_lea_move_dbra_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a4, then copies 79 to d7, then clears the memory at a4 (advancing a4), then loops back while counting down d7, then returns.
- `set_directional_offset_value`: Tests the lower two bits of d1 and branches accordingly: value 0 subtracts 144 from d5 and stores negative 144 in a global word; value 2 adds 144 to d5 and stores 144; value 1 adds 4 to d5 and stores 4; value 3 subtracts 4 from d5 and stores negative 4.
- `process_object_frame_update_2`: Loops through ten-byte object records starting at an absolute address, reading a type byte, direction byte, and four coordinate words per record.
- `compute_directional_offset`: Based on the lower bits of d1 selecting one of four cardinal directions, loads a global word into d5 and adjusts d4 by subtracting or adding 144 for vertical directions or by 4 for horizontal directions.
- `process_object_directional_collision`: Checks if an object's movement vector collides with any entry in a global table of ten-byte records, then processes directional collision responses by adjusting the object's facing direction and velocity components based on which side was struck.
- `process_object_animation_frame_data`: A large routine that reads a word from a global, adds it to another global as an index into a table in a3, then loads a long value from a data structure via a1 and rotates it.
- `process_object_frame_update`: Increments a frame counter at offset negative two of the structure in a0, looks up an animation entry via a table indexed by direction and frame, then applies horizontal and vertical offsets from that entry to coordinates in d3 and d4 before calling a drawing routine.
- `compute_position_and_dispatch`: Clears a word at offset minus 2 of the structure in a0, masks d3 and d4 to clear their lower 4 bits, and stores them at offsets minus 6 and minus 4.
- `process_chip_move_update_state_3`: Calls a routine that sums word entries from a table into a global accumulator until an entry equals 99 or a counter reaches zero, then stores the low byte of the result at offset negative 9 of a structure.
- `process_chip_move_update_state_2`: Loops over a table of word entries summing their values into a global accumulator until an entry equals 99 or a counter reaches zero, then loads a direction long from a second table indexed by the accumulated value, stores its low byte at offset negative 9 of the structure in a0, and updates fields at offsets negative 8, negative 4 and negative 2 before indexing into further lookup tables.
- `process_chip_move_update_state`: Iterates over a table of word entries summing their values into a global accumulator until an entry equals 99 or a counter reaches zero, then stores a direction value derived from a shift at offset negative 9 of the structure in a0.
- `process_chip_move_and_update_state`: Iterates over a table of word entries checking for value 99, accumulates values into a global variable, then updates fields at offsets negative 8, negative 4, and negative 2 of the structure in a0 with computed differences and increments.
- `accumulate_directions_and_validate`: Calls a helper routine, then reads 16-bit values from a table indexed by d1, accumulating each into a global counter at offset 20442 until a terminator value of 99 is found.
- `frag_move_rol_bra`: Short code fragment that copies the memory at an offset from a0 to d1, then rotates d1 left by 2, then jumps to another point in the code.
- `accumulate_direction_and_update_counter`: Loops reading 16-bit values from a table, accumulating them into a register until a terminator is found or a special value of 99 is encountered, storing the low byte shifted left by 2 at offset negative 9 of the structure in a0.
- `frag_ror_move_rol_bra`: Short code fragment that rotates d1 right by 2, then copies d1 to the memory at an offset from a0, then rotates d1 left by 2, then jumps to another point in the code.
- `frag_move_rol_bra_2`: Short code fragment that copies the memory at an offset from a0 to d1, then rotates d1 left by 2, then jumps to another point in the code.
- `frag_ori_move_rol_lea_bra`: Short code fragment that merges 100 into d1, then merges 114 into d1, then merges 128 into d1, then merges 142 into d1, then copies a location in the code to d1, then copies d1 to the memory at an offset from a0, then rotates d1 left by 2, then loads the address of a fixed memory address into a4, then jumps to another point in the code.
- `search_table_match_entry`: Adds a word value indexed by d1 to a global accumulator, then scans 128 entries of a table at an absolute address in 16-byte strides comparing each entry's first word against a global value; if no match is found it restores registers and branches to a continuation routine.
- `frag_cmpi_bne_movem_bra`: Short code fragment that compares the memory at an offset from a2 with 28, then branches if the last result was not zero, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_bsr_tst_bne_lea_bra`: Short code fragment that calls another routine, then tests d2, then branches if the last result was not zero, then loads the address of a fixed memory address into a4, then jumps to another point in the code.
- `load_direction_and_branch`: Reads a long from a table indexed by d1 into d1, stores its low byte at offset negative 9 of the structure in a0, rotates d1 left by 2 bits, and branches to one of two paths that load a fixed address into a4 before jumping to shared code further along.
- `check_flag_and_call_subroutines`: Tests a byte at a global address; if it is non-zero, stores zero to that byte, complements a word two bytes later, and if that word is non-zero calls another routine.
- `resolve_direction_and_store`: Calls a validation routine; if it succeeds, loads a direction index from a table using a global offset, calls another lookup routine, and on success stores the low byte of the rotated direction value at offset negative 9 of the structure in a0 before restoring the original rotation.
- `frag_sf_cmp_bgt_beq_st_move_addi_bra`: Short code fragment that clears d2, then compares d4 with a fixed memory address, then branches if the comparison was greater, then branches if the last result was zero, then sets d2 to all ones, then copies 8 to d1, then adds 144 to a fixed memory address, then jumps to another point in the code.
- `frag_st_move_subi_rts`: Short code fragment that sets d2 to all ones, then copies 0 to d1, then subtracts 144 from a fixed memory address, then returns.
- `frag_sf_cmp_bgt_beq_st_move_addq_bra`: Short code fragment that clears d2, then compares d3 with a fixed memory address, then branches if the comparison was greater, then branches if the last result was zero, then sets d2 to all ones, then copies 4 to d1, then adds 4 to a fixed memory address, then jumps to another point in the code.
- `frag_st_move_subq_rts`: Short code fragment that sets d2 to all ones, then copies 12 to d1, then subtracts 4 from a fixed memory address, then returns.
- `validate_identifier_against_tables`: Rotates the value in d5 right by 7 bits and searches a word table for a match, then applies a byte mask from another lookup table indexed by d1.
- `frag_move_lea_rts`: Short code fragment that copies the memory at an offset from a0 to d2, then loads the address of an indexed entry from a1 into a4, then copies the memory at an offset from a4 to a fixed memory address (4 times in a row), then returns.
- `frag_sub_move_andi_bne_subi_bra`: Short code fragment that subtracts d6 from d4, then copies d4 to d6, then masks d6 with 15, then branches if the last result was not zero, then subtracts 144 from the memory at an offset from a0, then copies d4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_add_move_andi_bne_addi_bra`: Short code fragment that adds d6 to d4, then copies d4 to d6, then masks d6 with 15, then branches if the last result was not zero, then adds 144 to the memory at an offset from a0, then copies d4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_sub_move_andi_bne_subq_bra`: Short code fragment that subtracts d6 from d3, then copies d3 to d6, then masks d6 with 15, then branches if the last result was not zero, then subtracts 4 from the memory at an offset from a0, then copies d3 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_add_move_andi_bne_addq_bra`: Short code fragment that adds d6 to d3, then copies d3 to d6, then masks d6 with 15, then branches if the last result was not zero, then adds 4 to the memory at an offset from a0, then copies d3 to the memory at an offset from a0, then jumps to another point in the code.
- `update_tile_data`: Calls a routine via a jump table, sets a global flag to one, then loops over 128 entries of a 10-byte-per-entry tile table.
- `iterate_position_update_loop`: Loops 19 times over a structure starting at an absolute address with stride 14 bytes.
- `process_level_data_and_copy_strings`: Iterates over a 1024-byte buffer counting bytes equal to 37 and replacing each byte via a lookup table, then stores the count in a global variable.
- `initialize_memory_blocks`: Fills 180 consecutive longwords in a global buffer with the value 128, then builds a nested structure in a second buffer by reading bytes from a source table at address 71100 decimal, multiplying each byte by 128 to produce a longword, writing 32 such computed entries per row followed by 3 filler longwords of 128 across 32 rows, and finally appending 144 more longwords of 128 at the end.
- `frag_lea_move_bsr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a3, then loads the address of a fixed memory address into a2, then copies 78 to d7, then calls another routine, then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d7, then returns.
- `copy_tile_attributes`: Loops 16 times, copying four consecutive words from a source pointed to by a3 into four destination slots spaced 32 bytes apart starting at the address in a2, then advances the destination pointer by 2 bytes each iteration.
- `update_global_variables`: Increments eleven global word-sized table indices by four, looks up the corresponding long value from each indexed table via PC-relative base addresses, and resets the index to zero with a fallback to the first entry when the looked-up value is negative.
- `update_animation_data`: Updates animation-related data including position calculations, bit manipulation for visual effects, and populates structured data for rendering.
- `initialize_parameters_normal_mode`: Clears a global byte variable to zero and writes specific 16-bit values to multiple memory locations, including setting the value at offset 32 of the data structure to 16, offsets 40 and 72 to 176, offset 64 to 12, offset 72 to 171, offset 90 to 48, offsets 102 and 112 to 32, and offsets 118, 130, and 154 to 176.
- `initialize_global_data_table`: Sets a global byte variable to 255 and writes specific 16-bit values to multiple memory locations in a data table, including negative 16, 320, 199, and 16 as initial constants.
- `initialize_parameters_variant_mode`: Sets a global byte variable to 255 and writes specific 16-bit values to multiple memory locations, similar to another initialization routine but with the value at offset 64 of the data structure set to negative 8 instead of negative 16.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `process_data_blocks_with_complement`: Uses nested loops to read 16-bit words from a source region, conditionally applying a bitwise NOT when an outer counter equals 4, and writes results sequentially to a fixed buffer at address a fixed address; then copies 80 words from that buffer back into the source region starting at an adjusted pointer offset.
- `update_position_data`: Processes position and orientation parameters to calculate and store updated coordinates and movement data in a structure, with conditional logic based on input values and global state flags.
- `update_byte_table`: Processes 16 input words through a lookup table using bit masking and rotation operations, then stores the results in another location.
- `build_random_maze_graph`: Clears a 256-byte table at chip RAM offset a fixed address, then repeatedly generates random edges using a pseudo-random number routine.
- `tiny_move_rts`: Small routine of 2 instructions that copies (a6)+ to d0, then returns.
- `search_pattern_in_grid`: Loops up to 149 times over a memory area at absolute address, comparing four bytes at offsets 0, 256, 512, and 768 of each row against a four-byte pattern from a table.
- `transform_byte_blocks_with_swaps`: Applies bitwise transformations and value substitutions to blocks of bytes at a fixed memory address, conditionally swapping and transforming paired byte sequences across two regions offset by 992 bytes with a stride of 32, then inverts bit patterns and negates values in subsequent 128-byte regions depending on flags in a global variable.
- `transform_bytes_in_place`: Loops 32 times reading bytes from a source pointer in a1 and writing transformed results into a destination buffer pointed to by a3, filling it backwards.
- `frag_movea_lea_move_dbra_rts`: Short code fragment that copies a1 to a2, then loads the address of a fixed memory address into a3, then copies 31 to d6, then copies the memory at a3 (advancing a3) to the memory at a2 (advancing a2), then loops back while counting down d6, then returns.
- `lookup_table_entry_by_counter`: Searches a table of word entries for one matching a global counter value, advancing by 4 bytes per entry.
- `calculate_offset_pointer`: Reads a global counter, substituting another global if nonzero, and adjusts it when greater than 74 by subtracting 74 and switching to an alternate table.
- `copy_and_store_bytes`: Uses a global counter minus 1 as an index into a memory area at absolute address, reading four bytes at offsets 0, 256, 512, and 768 from that indexed row into a local buffer.
- `read_config_and_compute_offsets`: Reads a byte from a data block at address a fixed address, and if it is between 4 and 7 inclusive, uses it as an index into a small table to store a value into a global variable.
- `frag_cmp_bge_clr_beq_subq_addi_bra`: Short code fragment that compares d0 with 0, then branches if the comparison was greater or equal, then clears a fixed memory address, then compares d0 with 65520, then branches if the last result was zero, then subtracts 4 from d0, then adds 16 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears d0, then jumps to another point in the code.
- `frag_cmp_ble_subi_ror_move_bra`: Short code fragment that compares d0 with 92, then branches if the comparison was less or equal, then subtracts 92 from d0, then rotates d0 right by 1, then copies a location in the code to a fixed memory address, then copies 92 to d0, then jumps to another point in the code.
- `frag_cmp_bge_clr_beq_subi_addi_bra`: Short code fragment that compares d1 with 0, then branches if the comparison was greater or equal, then clears a fixed memory address, then compares d1 with 64960, then branches if the last result was zero, then subtracts 144 from d1, then adds 16 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears d1, then jumps to another point in the code.
- `divide_and_store_values`: If a value in d1 exceeds 3312, subtracts 3312 from it, divides by 144, rotates the quotient left by 1 bit, and uses that result as a word offset into a table to store a value in a global variable.
- `copy_input_string_to_buffer`: Reads bytes from a source pointer in a5 and copies them into a buffer pointed to by a0 until encountering the value 254 or a null terminator, then stores a null byte at the end of the copied string.
- `process_command_byte_stream`: Validates that the value in d1 is between -8 and 199, then iterates over a null-terminated byte stream from a0.
- `process_command_byte_stream_3`: Reads a sequence of command bytes from a buffer pointed to by a0, initializing hardware parameters via several subroutines on first entry.
- `frag_move_movem_sf_rts`: Short code fragment that copies 16 to a fixed memory address, then copies 176 to a fixed memory address, then copies 48 to a fixed memory address, then copies 176 to a fixed memory address, then restores saved registers from the stack (2 times in a row), then clears a fixed memory address, then returns.
- `copy_word_pairs`: Copies word data from two source regions pointed to by a1, each consisting of a 5-by-4 grid with 16-byte row strides, into a destination buffer starting at a PC-relative address.
- `compute_and_store_data`: Computes a chip memory address from two input coordinates using rotations and shifts, stores that address and an offset of 32000 into a global pointer structure.
- `copy_data_blocks`: Reads two destination pointers, a column count, a row stride, and a plane count from a data block at absolute address.
- `frag_bset_ori_bclr`: Short code fragment that sets bit d0 of the memory just below a0 (moving a0 down), then merges 99 into d0, then clears bit d2 of the memory just below a0 (moving a0 down), then merges 99 into the memory just below a3 (moving a3 down), then merges 960 into the memory just below a3 (moving a3 down).
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.l, ori.l) and then falls through into the code that follows, with no return of its own.
- `initialize_display_string_data`: Sets bit 99 in a global variable, stores 255 to another global byte, then repeatedly loads three different PC-relative string addresses into a5 with a length of 32 and calls sub-routines to copy them into a buffer pointed to by a0.
- `initialize_level_and_reset_state_2`: Clears a global byte to 255, then performs three identical sequences: copies a 32-byte string from a PC-relative source into a buffer, waits for vertical blank and copies sprite data, converts nibbles via a lookup table at a fixed address, and runs two short post-processing fragments.
- `frag_tst_beq_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_movea_sf_dbra_rts`: Short code fragment that copies 820 to a fixed memory address, then copies a location in the code to a0, then copies 31999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `initialize_game_state_variables`: Calls multiple setup routines, sets a global byte to 255, loads string data and calls sub-routines with d6 set to 1, then checks a global counter against 4.
- `process_menu_input_and_dispatch`: Processes joystick or keyboard input by reading direction bits from a lookup table and updating a character selector (A-Z) and a menu index (0-3) in a global buffer with wrap-around, then dispatches to different game modes based on the selected four-character code: one mode loads sprite data and initializes display parameters, another resets state variables and returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a0, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 7 to d7, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `clear_memory_blocks`: Takes two parameters in d0 and d1, computes an offset into a table from a global pointer using d0 multiplied by 40, then clears words to zero across four planes spaced 8000 bytes apart.
- `frag_move_rol_add_movea_lea_bsr_rts`: Short code fragment that copies d6 to d5, then rotates d5 left by 4, then adds d5 to d0, then copies 148 to d1, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then calls another routine, then returns.
- `call_position_update_repeatedly`: Tests a condition in d6 to choose an initial x-coordinate of 104 or 184, then calls a position-update routine twice against a structure at offset 6880 from a global pointer, incrementing the x-coordinate by 16 between calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_5`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_6`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_7`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_8`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_four_data_entries`: Sets bit 1 of the CIAA PRA register, then calls two sub-routines and clears a flag byte at offset 119 of a structure in a3.
- `silence_audio_channels_and_clear`: Clears the state of four audio channels and writes silent volume and control values to the sound hardware.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a3, then copies 1 to the memory at an offset from a3 (4 times in a row), then returns.
- `configure_audio_hardware`: If a global byte is non-zero, it sets a hardware register to 255, performs a loop to set bits in a register, writes that register to another hardware register, and sets a global byte.
- `frag_lea_move_rts_bra`: Short code fragment that loads the address of a location in the code into a3, then copies 3 to the memory at an offset from a3 (2 times in a row), then returns, then jumps to another point in the code, then returns.
- `update_audio_channel_parameters`: Iterates over up to four audio channel structures indexed by d7, reading frequency and pointer data from tables and writing position (offset 160), length (offset 164), period (offset 168), and volume (AUDVOL at a fixed address) into the custom chip registers.
- `advance_audio_channel_offset`: Reads a word offset from the structure in a0, adds it to a pointer loaded from offset 8 of that structure, and tests the resulting word at a3 plus that address; if nonzero it branches away.
- `frag_clr_move_bset_bra`: Short code fragment that clears the memory at an offset from a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then sets bit 1 of the memory at an offset from a0, then jumps to another point in the code.
- `stop_dma_channels_and_clear_flags`: Copies a word from offset 28 to offset 30 in the structure pointed to by a0, stores a1 into offset 4 of that same structure, then if a global byte is zero writes a value from a constant table into offset 160 of the structure in a6 and sets the word at offset 164 to 32.
- `frag_move_bra_6`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_st_move_clr_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_sf_bra`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then copies 0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then sign-extends d0, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then copies a location in the code to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_ext_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then sign-extends d0, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `initialize_data_structure`: Checks a flag byte at offset 117 of the structure in a3; if zero, it reads four entries from a table, each containing a long offset and a word divisor.
- `initialize_object_table_entries`: If a flag at offset 118 of the structure in a3 is clear, loops 20 times reading variable-length records from a source table pointed to by a0 and writing scaled values into an 18-byte-per-entry destination table: a byte computed as (word * 50) / divisor at offset 14, a pointer stored at offset 0, a half-shifted size at offset 8, and a reciprocal constant divided by another word at offset 10.
- `initialize_chip_data`: Initializes chip data based on input parameters in d0 and d1, updates global variables at offsets 902 and 903 of the structure in a3, clears one of four sub-structures depending on the value of d1, then branches on whether d0 is non-negative or negative.
- `count_down_delay_loop`: Loads a 16-bit counter with 128, decrements it in a loop until it reaches minus one, then returns; the routine also calls a decrement routine and accesses the custom chip registers for disk and serial I/O.
- `update_timers_and_scroll_position`: Decrements a countdown byte at offset 18 of the structure in a1, and when it reaches zero clears a flag at offset 26, writes to DMACON with bit 15 set, and clears a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_and_dispatch_pending_action`: Compares a global variable with another value and checks a flag; if both conditions match it restores d5 and returns immediately.
