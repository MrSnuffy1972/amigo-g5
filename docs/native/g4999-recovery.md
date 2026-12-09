# Game 4999 (Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04999). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (942672 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 95 raw-word lines |
| Functions named and described | pass, 434 of 434 named (0 author symbols), 434 of 434 described (212 by rule, 134 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1718 of 1718 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2048 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6473 of 6474 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 21619 |
| code | 43728 |
| data | 877321 |
| padding | 4 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf:bootblock | 1 | 23 | 1 |
| logged disk load from Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6451 | 433 |
| Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf bytes 12800-13824 (code never loaded by a reference run) | 1 | 0 | 0 |
| Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf bytes 28672-29184 (code never loaded by a reference run) | 1 | 0 | 0 |
| Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf bytes 45056-45568 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: the boot block reads 2560 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 1718 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: bytes 12800-13824 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: bytes 28672-29184 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: bytes 45056-45568 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: 4 logged loads cover 4608 bytes of the image
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: 67 track-loaded blocks found in recovered runtime segments and classified through them
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: blocks 7-24 (bytes 3584-12800) outside the filesystem hold data, not code (opcode density 0.037, entropy 5.21)
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: blocks 32-33 (bytes 16384-17408) outside the filesystem hold data, not code (opcode density 0.045, entropy 4.69)
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: blocks 38-41 (bytes 19456-21504) outside the filesystem hold data, not code (opcode density 0.047, entropy 3.20)
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: blocks 71-71 (bytes 36352-36864) outside the filesystem hold data, not code (opcode density 0.012, entropy 4.10)
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: blocks 74-74 (bytes 37888-38400) outside the filesystem hold data, not code (opcode density 0.023, entropy 4.79)
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: blocks 94-94 (bytes 48128-48640) outside the filesystem hold data, not code (opcode density 0.051, entropy 5.70)
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: blocks 103-104 (bytes 52736-53760) outside the filesystem hold data, not code (opcode density 0.041, entropy 4.90)
- Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL]/Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf: blocks 107-1759 (bytes 54784-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.08)
- 3 never-loaded region(s), 2048 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow Dancer (demo-playable) (1991)(U.S. Gold)[h CABAL].adf:bootblock

- `initialize_dma_transfer`: Allocates memory using the exec library and sets up DMA transfer parameters in a structure, then calls another routine to perform the transfer operation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_data`: Processes sprite rendering parameters and manages memory allocation for sprite display lists.
- `blitter_setup_and_render`: Restores registers from stack, loads address from a3 to a2, loads word from a5 to d5, copies d1 to d3, adjusts d3 value, branches if positive, adds d3 to d7, branches if negative, negates d3, multiplies d5 by d3, adds result to a2, initializes d1 to 0, then performs multiple blitter register operations and jumps to final routine.
- `blitter_render_loop`: Loads immediate value 1 into d0, stores a2 at offset 80 of a5, stores a1 at offsets 72 and 84 of a5, stores d7 at offset 88 of a5, adjusts a1 by adding 48, adjusts a2 by adding d3, decrements d0 and loops back if not zero, then branches to another routine.
- `setup_blitter_parameters`: Configures blitter registers including control words, address masks, and modulo values based on input parameters, then performs multiple blitter operations using these settings.
- `process_pixel_pairs`: Processes pairs of bytes from input buffer and maps them through a lookup table to output buffer, advancing pointers and decrementing a counter until it reaches zero.
- `process_pixel_quads`: Processes quads of bytes from input buffer and maps them through a lookup table to output buffer with different pointer adjustments compared to the first routine, decrementing a counter until it reaches zero.
- `process_pixel_sextuplets`: Processes sextuplets of bytes from input buffer and maps them through a lookup table to output buffer with varying pointer adjustments, decrementing a counter until it reaches zero.
- `process_pixel_octets`: Processes octets of bytes from input buffer and maps them through a lookup table to output buffer with larger pointer adjustments, decrementing a counter until it reaches zero.
- `frag_move_bsr_movea_clr_rts`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address, then calls another routine (2 times in a row), then copies a location in the code to a2, then calls another routine, then clears a fixed memory address, then calls another routine, then copies a location in the code to a fixed memory address, then returns.
- `frag_move_bsr_movea_bra`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address, then calls another routine (2 times in a row), then copies a location in the code to a2, then calls another routine, then jumps to another point in the code.
- `frag_move_lea_add_dbra_movea_rts`: Short code fragment that copies a0 to the stack, then copies a location in the code to d0, then loads the address of the memory at an offset from a0 into a0, then copies a0 to d1, then adds d1 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then copies the top of the stack to a0, then returns.
- `copy_structure_data_fields`: Copies data from a source structure pointed to by a0 (offset 64) into two destination areas: a longword and a zeroed longword are written sequentially at a global table base, while bytes at offsets 4 and 5 of the source plus the low bytes of words at offsets 8 and 10 are written to a second destination starting at offset 16384 from the same table.
- `process_tile_data`: Reads tile rendering information from a source buffer and writes transformed data to a destination, handling both masked and unmasked modes based on a flag bit.
- `copy_structure_data`: Copies data from a source buffer to multiple destination locations using indexed addressing, updating pointers and counters during the process.
- `initialize_memory_table`: Fills a memory table with sequential addresses and clears a secondary table with zero values, then sets up pointers for subsequent operations.
- `initialize_object_slot`: Initializes a new object slot by clearing its memory and linking it into a doubly-linked list structure.
- `release_object_slot`: Removes an object slot from a linked list and updates the neighboring entries to maintain list integrity.
- `initialize_memory_table_2`: Fills a memory table with sequential addresses and clears a secondary table with zero values.
- `setup_blitter_operation`: Configures blitter registers for a graphics operation with specific addressing and size parameters based on input values.
- `update_sprite_data`: Updates sprite positioning parameters in a structure when both input coordinates are positive, storing modified values and pointer data.
- `update_animation_counter`: Increments a counter and updates related state variables, then performs blitter operations for sprite rendering.
- `decrement_animation_state`: Decrements a counter and updates related state variables, then performs blitter operations for sprite rendering.
- `advance_scroll_position`: Updates scroll position and performs blitter operations for tile rendering when a specific condition is met.
- `increment_scroll_position`: Increments scroll position and performs blitter operations for tile rendering with specific addressing calculations.
- `blit_sprite_rows_to_bitmap`: Configures the Amiga blitter for a single-line copy with full word masks and modulo 40, then loops up to 20 times copying one row per iteration from a source address derived from a global offset into a destination plane, advancing both pointers by 2688 bytes each row and wrapping via saved stack pointers when the inner counter reaches zero.
- `setup_blitter_operation_2`: Configures blitter registers for a second graphics operation with different parameters and address calculations using shift operations.
- `setup_blitter_operation_3`: Configures blitter registers for a third graphics operation with specific addressing and size parameters using shift operations.
- `setup_blitter_operation_4`: Configures blitter registers for a fourth graphics operation with different addressing and size parameters, including a final setup after loop completion.
- `update_animation_parameters`: Updates animation-related parameters by reading from memory tables, performing calculations, and storing results in various global variables.
- `compute_scroll_tile_offsets`: Clears three global words at offsets 574, 572, and 570, then computes a combined vertical offset from two global position values by shifting each right by 4 bits, multiplying one by a global stride value, and adding them.
- `coordinate_update_and_process`: Loads word from memory, compares with another value, clamps result, calculates difference, stores difference in memory, decrements d1 and loops back if not zero, then calls other routines while processing data structure elements.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_word_pairs`: Copies word values from one memory location to another in pairs, updating pointers and performing loop iterations.
- `update_input_state`: Reads joystick input from a hardware register, updates movement direction flags in a global variable, and processes color data based on the input state.
- `handle_cia_keyboard_interrupt`: Checks the CIA-A interrupt control register for bits 4 and 3, reads the keyboard serial data register when triggered, stores a rotated complement of that byte into a global variable, configures timer A low/high and control registers, then busy-waits in a loop of 1000 iterations checking bit 0 of the interrupt control register before clearing the control register and acknowledging interrupt request bit 3.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies a location in the code to d1, then copies a location in the code to a fixed memory address, then copies d1 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_cmp_beq_bcc_clr_add_rts`: Short code fragment that copies a location in the code to d1, then compares d1 with a location in the code, then branches if the last result was zero, then compares d0 with a location in the code, then branches if the carry flag is clear, then clears a fixed memory address, then copies a location in the code to d1, then adds d1 to d1, then copies a location in the code to a fixed memory address, then returns.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 2304 to the memory at an offset from a5, then clears the memory at an offset from a5 (2 times in a row), then copies a location in the code to the memory at an offset from a5, then copies 51224 to the memory at an offset from a5, then returns.
- `copy_color_palette_entries`: Copies 8 consecutive longwords from the source buffer in a0 into three destinations: the COLOR00-BK color register block starting at offset 0, the COLOR16-BGCOLL block starting at offset 32, and a table beginning at a PC-relative address.
- `frag_move_st_rts`: Short code fragment that copies a0 to a fixed memory address, then copies d0 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `initialize_table_pointers`: Writes a fixed value to a memory location and sets up multiple pointers in a table to point to various memory addresses.
- `initialize_global_table`: Initializes a table of global variables by writing the same address pointer to each table entry, repeating this process four times.
- `color_setup_and_update`: Calls two routines, tests bit 0 of global variable, branches if clear, loads value from memory to d0, performs bitwise AND with 2, branches if result is zero, stores values to COLOR27 and COLOR28 registers, then tests another global variable and branches if clear.
- `invoke_linked_handler_chain`: Loads a base address from a PC-relative table, reads a pointer from it, then calls the function at offset 14 of that structure; after the call returns it reads offset 26 to check for a next pointer and branches back if non-null, forming a linked-list traversal loop, with an outer counter of 1 iteration controlled by dbra.
- `update_object_velocity`: Updates object velocity and position flags based on timer and collision states, clamps velocity to predefined limits, and modifies object state flags accordingly.
- `toggle_bit_and_clear`: Toggles bit 6 of a structure pointed to by a0, then clears four bytes starting at offset 8 of the same structure.
- `initialize_and_process`: Clears a long word at offset 8 of the structure in a0, then processes a loop of word values from the stack, decrementing a counter and calling routines based on conditional checks.
- `frag_tst_bmi_bsr_movea_move_lea_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then calls another routine, then copies a fixed memory address to a0, then copies 4 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `check_object_coordinate_bounds`: Tests a global flag byte and returns zero if it is clear; otherwise compares the word at offset 4 of the structure in a0 against 384 and the signed word at offset 2 against -64 and 200.
- `frag_bchg_rts`: Short code fragment that flips bit 6 of the memory at a0, then returns.
- `frag_bsr_bne_move_rts_clr_btst`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then returns, then clears the memory at an offset from a0, then tests bit 3 of the memory at a0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 3 of the memory at a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to the memory at an offset from a0, then returns.
- `update_object_state_5`: Tests activation flags and global conditions to update object state bytes and position coordinates, then calls routines to finalize processing.
- `frag_move_add_bgt_bchg_lea_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a0, then branches if the comparison was greater, then copies 32 to the memory at an offset from a0, then flips bit 4 of the memory at a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_timer_value`: Updates a timer value at offset 8 of a structure, increments it by eighteen, checks if it exceeds seventy, and sets a flag byte at offset 13 when the timer is within range and specific bits are clear.
- `frag_tst_beq_bmi_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was negative, then jumps to another point in the code.
- `frag_bset_tst_bmi_bclr_bra`: Short code fragment that sets bit 4 of the memory at a0, then tests the memory at an offset from a0, then branches if the last result was negative, then clears bit 4 of the memory at a0, then jumps to another point in the code.
- `frag_move_tst_bmi_rts`: Short code fragment that copies 2 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was negative, then returns.
- `update_status_flags`: Loads a value from a global variable, tests specific bits of a memory location, and updates flags based on the results.
- `frag_moveq_bsr_bne_lea_bra`: Short code fragment that loads 16 into d3, then calls another routine, then branches if the last result was not zero, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_clr_btst_bne_move_lea_bra`: Short code fragment that clears a fixed memory address, then tests bit 1 of a fixed memory address, then branches if the last result was not zero, then copies 4 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `validate_and_process_2`: Tests a global variable and another memory location's bit 7, then conditionally executes further operations including setting specific byte values and calling another routine with a constant parameter.
- `frag_btst_beq_clr_move_bra`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was zero, then clears the memory at an offset from a0, then copies 65520 to the memory at an offset from a0, then jumps to another point in the code.
- `handle_object_collision`: Processes collision handling for an object by checking bit flags, updating state values, and managing velocity parameters.
- `frag_move_bclr_rts`: Short code fragment that copies 24 to the memory at an offset from a0, then clears bit 3 of the memory at a0, then returns.
- `check_and_set_flag`: Tests a bit in a global variable, branches if clear, tests another global variable, branches if non-zero, sets that variable to one, loads zero into a data register, and calls a routine.
- `clear_timer_flag`: Clears a byte at a fixed memory location and sets a word value to zero at an offset from the input pointer, then tests a word value at another offset and branches if it's less than or equal to zero.
- `update_timer_and_flags`: Tests specific bits in memory locations, updates timer values, compares against limits, and sets or clears flags based on conditions.
- `frag_btst_beq_move_st_rts`: Short code fragment that tests bit 3 of a fixed memory address, then branches if the last result was zero, then copies 8 to the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then returns.
- `check_object_flags`: Tests a specific bit flag in memory and branches based on its state, then performs conditional storage operations and calls another routine with a predefined value.
- `reset_object_properties`: Clears specific memory locations, tests conditional flags and branches based on their states, updates object properties with predefined values, and calls another routine with a pointer to code data.
- `frag_move_lea_bra`: Short code fragment that copies 4 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `clear_and_update_flags`: Clears a byte at a fixed offset and updates word values based on conditional tests of bit flags in memory, then returns.
- `frag_btst_beq_move_st_rts_2`: Short code fragment that tests bit 3 of a fixed memory address, then branches if the last result was zero, then copies 32 to the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then returns.
- `frag_bsr_move_btst_bne_clr_bclr_rts`: Short code fragment that calls another routine, then copies 8 to the memory at an offset from a0, then tests bit 5 of the memory at an offset from a0, then branches if the last result was not zero, then copies 20 to the memory at an offset from a0, then clears the memory at an offset from a0, then clears bit 3 of the memory at a0, then returns.
- `frag_tst_bne_btst_beq_move_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then tests bit 2 of a fixed memory address, then branches if the last result was zero, then copies 65504 to the memory at an offset from a0, then jumps to another point in the code.
- `update_object_state_3`: Checks multiple bit flags and conditional states in memory, updates object properties based on these conditions, and calls other routines to finalize the state changes.
- `frag_moveq_bsr_bne_lea_bra_2`: Short code fragment that loads 255 into d3, then calls another routine, then branches if the last result was not zero, then loads the address of a location in the code into a1, then calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies 4 to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `initialize_object_state`: Clears a byte flag at a fixed memory location, tests bit flags in memory and branches based on their states, sets a word value at an offset from the input pointer, and updates object properties before calling another routine.
- `set_and_initialize_object`: Tests a bit flag, branches if clear, sets a byte value and initializes object properties before calling another routine.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `update_object_timer`: Calls another routine to update timer values, sets a word value at an offset from the input pointer, tests bit flags in memory and branches based on their states, and updates object properties with predefined values.
- `frag_tst_bne_btst_beq_move_bra_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then tests bit 2 of a fixed memory address, then branches if the last result was zero, then copies 65520 to the memory at an offset from a0, then jumps to another point in the code.
- `modify_object_flags`: Tests multiple bit conditions in memory, clears a byte flag at an offset from the input pointer, sets specific values at various offsets, and calls another routine to update object properties before returning.
- `frag_moveq_bsr_bne_lea_bra_3`: Short code fragment that loads 16 into d3, then calls another routine, then branches if the last result was not zero, then loads the address of a location in the code into a1, then calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_move_clr_rts_2`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies 8 to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `update_object_properties`: Clears a byte flag, tests multiple bit conditions, updates object memory with calculated values and returns.
- `copy_and_lookup_attributes`: Loads a pointer from a global variable into a2, copies a byte from offset 0 of the source to offset 0 of the destination in a0, copies a longword from offset 2 to offset 2, then reads the word at offset 6.
- `process_object_activation`: Iterates through object pointers, tests activation flags, updates object state and position data, then calls other routines to finalize processing.
- `validate_object_condition`: Tests a bit flag at a specific offset in the input structure, performs conditional operations based on the result, and calls two routines before returning.
- `update_object_state_2`: Decrements a counter at offset 47 of the input structure, and if the result is zero, copies position and status data from the input structure to another structure, updates a function pointer, and sets multiple bits in the status byte.
- `frag_btst_bne_beq_bsr_rts_bset`: Short code fragment that tests bit 0 of the memory at a0, then branches if the last result was not zero, then tests bit 3 of the memory at a0, then branches if the last result was zero, then calls another routine, then returns, then sets bit 0 of the memory at a0, then returns.
- `process_object_collision_2`: Compares object type values with predefined constants, clears specific bit flags, and updates position and state data based on collision conditions.
- `check_and_update_object`: Compares the byte at offset 13 of a structure with several constants, clears a bit flag in memory, and conditionally updates object state data based on these comparisons.
- `handle_object_movement`: Compares object type values with specific constants, calls multiple routines for processing, and updates object properties when movement conditions are met.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 0 into d7, then returns.
- `frag_movea_moveq_bsr_lea_exg_move_rts`: Short code fragment that copies a0 to a3, then loads 4 into d0, then calls another routine, then loads the address of a location in the code into a1, then calls another routine, then exchanges a3 and a0, then copies the memory at an offset from a0 to the memory at an offset from a3, then copies the memory at a0 to the memory at a3, then copies 98336 to the memory at an offset from a3, then returns.
- `frag_tst_beq_bsr_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `validate_collision_data`: Clears a bit flag in memory, tests global flags, and processes collision data from multiple sources before calling other routines to complete the operation.
- `check_rectangle_overlap_bounds`: Computes a horizontal distance by adding 16 to the word at offset 4 of the structure in a1 and subtracting d0; if the result is non-negative it compares against d2, otherwise it negates and compares against 32.
- `frag_movea_lea_moveq_addq_clr_dbra_rts`: Short code fragment that copies a fixed memory address to a2, then loads the address of the memory at an offset from a2 into a2, then loads 15 into d7, then adds 4 to a2, then clears the memory at a2 (advancing a2), then loops back while counting down d7, then returns.
- `modify_object_state`: Sets bit flags in memory, updates object coordinates based on global values, and modifies object properties depending on conditional checks.
- `frag_andi_rts`: Short code fragment that masks the memory at an offset from a0 with 32767, then returns.
- `frag_addq_bset_bra`: Short code fragment that adds 4 to a7, then sets bit 5 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_clr_movea_bra`: Short code fragment that adds 4 to a7, then clears the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_addq_bset_move_movea_bra`: Short code fragment that adds 4 to a7, then sets bit 5 of the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_addq_clr_tst_bne_lea_bra`: Short code fragment that adds 4 to a7, then clears the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies 24 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `compare_and_modify`: XORs bytes from two memory locations, tests bit 4 of the result, then calls multiple routines and modifies object data based on conditional branches and arithmetic operations.
- `frag_bsr_bmi_rts`: Short code fragment that calls another routine (2 times in a row), then branches if the last result was negative, then returns.
- `frag_bsr_bclr_bra`: Short code fragment that calls another routine, then clears bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_move_eor_btst_beq_rts`: Short code fragment that copies the memory at a1 to d0, then copies the memory at a0 to d1, then exclusive-ors d1 into d0, then tests bit 4 of d0, then branches if the last result was zero, then tests bit 3 of the memory at a0, then branches if the last result was zero, then returns.
- `frag_clr_movea_bra`: Short code fragment that clears the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `adjust_object_parameters`: Updates a byte value at an offset, compares memory against a constant, and modifies object data based on the comparison result.
- `frag_clr_move_movea_cmpi_bne_subi_bra`: Short code fragment that clears the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then compares the memory at an offset from a0 with 99324, then branches if the last result was not zero, then subtracts 13 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_movea_move_bsr_bra`: Short code fragment that copies the memory at an offset from a5 to a1, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies 8 to the memory at an offset from a0, then calls another routine, then jumps to another point in the code.
- `check_collision_flags`: Compares two bytes from different memory locations, checks a specific bit flag, and based on the result either sets a value and jumps to another routine or continues execution with further conditional logic.
- `frag_bsr_cmpi_beq_bne_btst_rts`: Short code fragment that calls another routine, then compares the memory at an offset from a0 with 99376, then branches if the last result was zero, then compares the memory at an offset from a0 with 99116, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then tests bit 3 of the memory at a0, then branches if the last result was zero, then returns.
- `frag_move_tst_bne_bsr_bra`: Short code fragment that copies 1 to the memory at an offset from a0, then tests the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `update_collision_timer`: Decrements a byte value at offset 44 of a structure pointed to by a0, and if the result is zero, rotates a 16-bit value at offset 20 of the same structure and stores its high byte back to the timer.
- `frag_cmpi_bne_lea_bra`: Short code fragment that compares the memory at an offset from a0 with 2, then branches if the last result was not zero, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_bsr_bne_btst_beq_rts`: Short code fragment that clears the memory at an offset from a0, then calls another routine, then branches if the last result was not zero, then tests bit 3 of the memory at a0, then branches if the last result was zero, then returns.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a5 to a1, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies 8 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_movea_bra_2`: Short code fragment that copies 4 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `compare_and_branch`: Compares bytes from two memory locations, tests a specific bit of the result, and branches conditionally based on the bit value.
- `frag_bsr_clr_bne_tst_beq_rts`: Short code fragment that calls another routine, then clears the memory at an offset from a0, then calls another routine, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_move_subq_bmi_tst_bne_movea_bra`: Short code fragment that copies 1 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a5 to a4, then jumps to another point in the code.
- `validate_object_coordinates`: Compares a value at an offset from a memory location with several fixed constants, branches based on comparison results, and calls another routine when conditions are met.
- `update_object_coordinates`: Calls another routine to update object data, sets specific values at various offsets from two pointers, and updates object properties based on conditional tests before returning.
- `clear_and_link_object`: Clears a byte at offset 12 of the structure in a0, initializes object memory, updates linked list pointers, and sets specific object fields before returning.
- `frag_move_movea_bra_3`: Short code fragment that copies 4 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_bsr_bne_rts`: Short code fragment that calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then returns.
- `frag_clr_move_cmpi_bne_addi_movea_bra`: Short code fragment that clears the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 99324, then branches if the last result was not zero, then adds 13 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `process_object_state`: Validates object coordinates, performs collision checks, updates state flags and position data, and modifies object properties based on conditional logic.
- `increment_and_check_position`: Increments word values at an offset, clamps them to a maximum limit, and sets flags based on position and bit state conditions.
- `frag_move_movea_bra_4`: Short code fragment that copies 24 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `handle_collision_event`: Processes collision detection by comparing object states, updating memory fields, and setting specific bit flags in the object structure before returning.
- `frag_bsr_bmi_rts_2`: Short code fragment that calls another routine (2 times in a row), then branches if the last result was negative, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_object_state_6`: Updates object state flags and position data based on collision checks and bit flag evaluations, then sets specific memory fields and calls a rendering routine.
- `update_object_collision`: Handles collision processing by validating data, clearing object position values, and setting state flags based on conditional comparisons.
- `modify_object_flags_2`: Updates object state based on bitwise comparisons, clears specific flags, and modifies position values according to conditional branches.
- `copy_and_modify_object_data`: Copies object data from one location to another, updates position coordinates, and modifies flags based on conditional tests.
- `frag_move_addi_movea_bsr_bset_clr_exg_r`: Short code fragment that copies 32 to the memory at an offset from a0, then adds 32 to the memory at an offset from a0, then copies a4 to a1, then calls another routine, then copies the memory at a3 to the memory at a0, then sets bit 2 of the memory at a0, then clears the memory at an offset from a0, then copies an address to the memory at an offset from a0, then exchanges a0 and a3, then returns.
- `frag_move_cmp_bcc_moveq_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with 400, then branches if the carry flag is clear, then copies the memory at an offset from a0 to d0, then compares d0 with 192, then branches if the carry flag is clear, then loads 15 into d0, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_cmpi_beq_move_bra`: Short code fragment that copies the memory at an offset from a0 to a3, then compares the memory at an offset from a3 with 8, then branches if the last result was zero, then copies an address to the memory at an offset from a0, then jumps to another point in the code.
- `adjust_object_velocity`: Modifies object velocity and position data by negating values, updating counters, and performing conditional operations based on coordinate comparisons.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares the memory at an offset from a0 with 56, then branches if the last result was not zero, then copies 1 to the memory at an offset from a3, then jumps to another point in the code.
- `check_object_state`: Compares object properties using bitwise operations and conditional branches, calling other routines based on the results.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `validate_object_position`: Performs validation checks on object position coordinates and timer values, returning early if conditions are met.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `update_object_position_2`: Updates object position values, performs collision detection, modifies state flags, and calls routines to handle different object behaviors.
- `frag_move_tst_bne_rts`: Short code fragment that copies 20 to the memory at an offset from a3, then copies 47 to the memory at an offset from a3, then copies 65424 to the memory at an offset from a3, then tests the memory at an offset from a3, then branches if the last result was not zero, then copies 32 to the memory at an offset from a3, then returns.
- `frag_move_rts_3`: Short code fragment that copies 65504 to the memory at an offset from a3, then returns.
- `handle_object_collision_2`: Processes object collision behavior based on state flags and position data, updating object properties and triggering specific actions through a jump table.
- `update_position_and_branch`: Updates a word value in a structure through a pointer, adds a word value from another structure to it, and performs conditional branching based on comparison results with a constant.
- `frag_move_bra`: Short code fragment that copies 65488 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bpl_move_bclr_bra`: Short code fragment that branches if the last result was not negative, then copies 65488 to the memory at an offset from a0, then clears bit 4 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_bmi_move_bclr_bra`: Short code fragment that branches if the last result was negative, then copies 48 to the memory at an offset from a0, then clears bit 4 of the memory at an offset from a0, then jumps to another point in the code.
- `process_object_collision`: Updates object position values based on input parameters, performs collision detection with boundaries, modifies state flags, and calls routines to handle different object behaviors based on conditional tests.
- `update_distance_threshold`: Calculates the difference between a value in a structure and a passed parameter, stores the absolute value in a global variable if certain conditions are met, and updates another global variable with the address of the passed parameter.
- `frag_bsr_tst_beq_subq_bra`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then subtracts 3 from the memory at an offset from a0, then calls another routine, then jumps to another point in the code.
- `frag_moveq_move_movea_jmp`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `update_object_state`: Adjusts object position coordinates based on memory differences, updates state flags, and processes a counter loop before returning.
- `frag_bsr_bne_addq_move_andi_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then adds 8 to the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then masks d0 with 127, then branches if the last result was not zero, then copies 8 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_subq_bra`: Short code fragment that copies 12 to the memory at an offset from a0, then clears the memory at an offset from a0, then subtracts 8 from the memory at an offset from a0, then jumps to another point in the code.
- `setup_object_properties`: Initializes object properties by copying data from a source structure, performing bit manipulation on status bytes, and setting up position coordinates with calculated values.
- `frag_move_movea_bra_5`: Short code fragment that copies an address to the memory at an offset from a0, then copies a3 to a0, then jumps to another point in the code.
- `frag_bsr_bclr_bne_rts`: Short code fragment that calls another routine, then clears bit 7 of the memory at an offset from a0, then calls another routine, then branches if the last result was not zero, then returns.
- `frag_subq_move_addq_clr_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies 12 to the memory at an offset from a0, then adds 8 to the memory at an offset from a0, then clears the memory at an offset from a0, then loads 255 into d0, then returns.
- `frag_lea_moveq_move_movea_btst_beq_bset`: Short code fragment that loads the address of a location in the code into a5, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies an indexed entry from a5 to a5, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then sets bit 6 of the memory at a5, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 6 of the memory at a5, then jumps to another point in the code.
- `frag_ori_moveq_move_movea_jmp`: Short code fragment that merges an address into the memory at a6 (advancing a6), then merges an address into the top of the stack, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `frag_ori_lea_bsr_addi_bra`: Short code fragment that merges 236 into d1, then merges 2 into d1, then merges 48 into d1, then merges 80 into d1, then merges 28 into d1, then loads the address of a location in the code into a6, then calls another routine, then adds 160 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_addq_beq_subq_bra`: Short code fragment that adds 4 to the memory at an offset from a0, then branches if the last result was zero, then subtracts 2 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_beq_addq_bra`: Short code fragment that adds 16 to the memory at an offset from a0, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 16 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_beq_bra`: Short code fragment that adds 16 to the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `clear_object_flag_and_update`: Clears a flag byte in an object structure, updates position coordinates by subtracting calculated values, and performs a loop to process multiple object entries.
- `frag_addq_bne_move_bra`: Short code fragment that adds 2 to the memory at an offset from a0, then branches if the last result was not zero, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_cmpi_bne_bra`: Short code fragment that loads the address of a location in the code into a5, then compares the memory at an offset from a0 with 12, then branches if the last result was not zero, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_bsr_movea_moveq_beq_subq_bra`: Short code fragment that calls another routine, then copies a location in the code to a1, then loads 64 into d0, then calls another routine (2 times in a row), then branches if the last result was zero, then subtracts 4 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_moveq_move_movea_jmp_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a1 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `set_object_flags_and_exit`: Sets specific bit flags in an object's memory structure, then exits the routine after processing a conditional branch based on a comparison result.
- `frag_move_rts_4`: Short code fragment that copies 8 to the memory at an offset from a1, then returns.
- `frag_move_add_rts`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a0, then adds the memory at an offset from a1 to d0, then adds the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_move_tst_beq_sub_bgt_clr_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts d1 from d0, then branches if the comparison was greater, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_add_cmp_blt_move_rts`: Short code fragment that adds d1 to d0, then compares d0 with 72, then branches if the comparison was less, then copies 1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then returns.
- `copy_and_flag_object`: Copies data from one object structure to another, specifically copying the word at offset 2 and the long at offset 8 from the source to the destination.
- `update_object_position`: Updates an object's position coordinates by adding calculated values from a source structure to its current position, then sets up object properties and flags.
- `update_enemy_state`: Updates enemy animation flags and counters, modifies collision handling state, and manages enemy movement parameters based on conditional checks.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a location in the code to a6, then calls the routine whose address is in a6, then jumps to another point in the code.
- `frag_ori_addq_cmpi_bge_rts`: Short code fragment that merges 8 into d1, then merges 30 into d1, then merges 72 into d1, then merges 228 into d1, then merges 22 into d1, then merges 150 into d1, then adds 2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 336, then branches if the comparison was greater or equal, then returns.
- `frag_move_rts_5`: Short code fragment that copies 4 to the memory at an offset from a0, then returns.
- `frag_cmpi_beq_blt_subq_bra`: Short code fragment that compares the memory at an offset from a0 with 336, then branches if the last result was zero, then branches if the comparison was less, then subtracts 2 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_subq_bmi_rts`: Short code fragment that adds 2 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then returns.
- `frag_move_lea_bra_2`: Short code fragment that copies 8 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_beq_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `initialize_object_with_position`: Initializes an object with specific properties including position coordinates, performs bit manipulation on flags, and sets up memory pointers for object data.
- `frag_tst_beq_bsr_bne_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine (2 times in a row), then branches if the last result was not zero, then returns.
- `frag_bclr_move_not_beq_bra`: Short code fragment that clears bit 6 of the memory at a0, then copies 4 to the memory at an offset from a0, then inverts the memory at an offset from a0, then branches if the last result was zero, then copies 87 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_lea_bra_3`: Short code fragment that copies 39 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `update_animation_state`: Updates animation state by modifying flags and counters, then calls collision handling routines based on conditional checks.
- `frag_move_lea_bra_4`: Short code fragment that copies 16 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_bsr_addq_cmpi_bge_rts`: Short code fragment that calls another routine, then adds 4 to the memory at an offset from a0, then compares the memory at an offset from a0 with 250, then branches if the comparison was greater or equal, then returns.
- `frag_move_rts_6`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_bsr_movea_moveq_move_jmp`: Short code fragment that calls another routine, then copies a location in the code to a1, then loads 0 into d0, then copies the memory at an offset from a1 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `update_object_position_3`: Updates a position counter in a structure, clamps it to a maximum value, and modifies related data fields including a word-sized offset and a pointer to another routine.
- `frag_move_addq_bpl_clr_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then copies the memory at an offset from a0 to a fixed memory address, then adds 1 to a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then calls another routine, then copies the top of the stack to a0, then returns.
- `update_object_coordinates_and_process`: Updates object coordinate values by performing arithmetic operations on position data, then processes a loop to handle multiple object entries with specific conditions.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d7, then returns.
- `frag_movea_move_bclr_beq_bra`: Short code fragment that copies the memory at a6 (advancing a6) to a1, then copies the memory at a5 (advancing a5) to d0, then clears bit 13 of d0, then branches if the last result was zero, then copies an address to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bclr_beq_bset_bra`: Short code fragment that copies an address to the memory at an offset from a1, then clears bit 14 of d0, then branches if the last result was zero, then sets bit 0 of the memory at a1, then jumps to another point in the code.
- `frag_bclr_move_add_rts`: Short code fragment that clears bit 0 of the memory at a1, then copies d0 to the memory at an offset from a1, then copies the memory at a5 (advancing a5) to d0, then adds d5 to d0, then copies d0 to the memory at an offset from a1, then copies the memory at a5 (advancing a5) to d0, then adds d6 to d0, then copies d0 to the memory at an offset from a1, then returns.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine (2 times in a row), then clears the memory at an offset from a0, then returns.
- `frag_bsr_clr_beq_movea_bset_rts`: Short code fragment that calls another routine (2 times in a row), then clears the memory at an offset from a0, then calls another routine, then branches if the last result was zero, then copies a fixed memory address to a4, then sets bit 7 of the memory at an offset from a4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (nop, nop) and then falls through into the code that follows, with no return of its own.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `process_object_collision_and_flags`: Processes object collision detection and flag updates based on coordinate comparisons, calls a function table entry, and modifies object properties including position and state flags.
- `frag_andi_rts_2`: Short code fragment that masks the memory at an offset from a0 with 32767, then returns.
- `frag_ori_bra`: Short code fragment that merges 22 into d1, then merges 158 into d1, then merges 214 into d1, then merges 224 into d1, then merges 254 into d1, then merges 8 into d1, then merges 40 into d1, then merges 6 into d1, then jumps to another point in the code.
- `frag_move_movea_bra_6`: Short code fragment that copies 65408 to the memory at an offset from a0, then copies 4 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `update_object_timer_and_position`: Updates an object's timer value and position coordinates based on comparison results, with conditional branches that modify memory values before returning.
- `frag_subi_move_movea_bra`: Short code fragment that subtracts 16 from the memory at an offset from a0, then copies 8 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_move_tst_bne_bra`: Short code fragment that copies 65408 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 48 to the memory at an offset from a0, then jumps to another point in the code.
- `set_object_collision_flags`: Sets collision detection flags in an object structure based on multiple condition checks, then stores specific values to object memory locations and calls a handler routine.
- `frag_move_movea_bra_7`: Short code fragment that copies 12 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_tst_beq_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_movea_bsr_bra`: Short code fragment that copies a fixed memory address to a3, then calls another routine, then jumps to another point in the code.
- `update_collision_flags`: Updates collision-related flags and values based on bitwise comparisons between structure bytes, then stores specific byte values at offsets 8 and 9 of the structure in a0.
- `frag_bsr_bne_beq_subq_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then subtracts 1 from d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 3 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq_rts`: Short code fragment that tests bit 3 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then subtracts 4 from the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_not_neg_rts`: Short code fragment that inverts the memory at an offset from a0, then negates the memory at an offset from a0, then returns.
- `frag_move_eor_btst_bne_bsr_tst_bra`: Short code fragment that copies the memory at a1 to d0, then copies the memory at a0 to d1, then exclusive-ors d1 into d0, then tests bit 4 of d0, then branches if the last result was not zero, then calls another routine, then tests the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_subq_beq_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then calls another routine, then subtracts 2 from d7, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then returns.
- `process_collision_data_2`: Compares bytes from two memory locations, tests a specific bit flag, and based on the comparison result, calls other routines to handle collision processing.
- `frag_bsr_bne_subq_beq_move_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then calls another routine, then subtracts 2 from d7, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then returns.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a0, then copies 24 to the memory at an offset from a0, then returns.
- `compare_and_update_flags`: Compares bytes from two memory locations, tests a specific bit in the result, and conditionally calls multiple routines based on the comparison outcome.
- `initialize_object_with_calculated`: Initializes object data by copying position information, setting up a function pointer, and calculating a new position value using bit shifting and addition operations.
- `frag_tst_beq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `process_object_state_and_call_handler`: Processes object state flags through conditional checks, calls a function table entry based on a lookup value, and modifies object properties including bit flags and position data.
- `frag_andi_rts_3`: Short code fragment that masks the memory at an offset from a0 with 32767, then returns.
- `frag_st_movea_not_neg_rts`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies a fixed memory address to a1, then inverts the memory at an offset from a1, then negates the memory at an offset from a1, then returns.
- `frag_tst_bne_addi_move_lea_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then adds 16 to the memory at an offset from a0, then copies 12 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_lea_bra_5`: Short code fragment that copies 4 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_bne_move_addi_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies 16 to the memory at an offset from a0, then copies 4 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then adds 16 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subi_bra`: Short code fragment that subtracts 16 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `compare_and_subtract`: Compares bytes from two memory locations, performs bitwise AND with a constant, and conditionally subtracts values based on the comparison result.
- `frag_bsr_move_clr_lea_bra`: Short code fragment that calls another routine, then copies 8 to the memory at an offset from a0, then clears the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_beq_bsr_bne_subq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then subtracts 1 from d7, then branches if the last result was zero, then jumps to another point in the code.
- `frag_subi_bsr_addi_beq_movea_tst_bne_rt`: Short code fragment that subtracts 16 from the memory at an offset from a0, then calls another routine, then adds 16 to the memory at an offset from a0, then calls another routine, then branches if the last result was zero, then copies a fixed memory address to a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then returns.
- `copy_and_process_data`: Copies data between memory locations in a loop structure, processes byte values, and handles conditional execution based on global variable states.
- `initialize_object_slots`: Sets bit 0 of four global variables and then sets bit 6 of three other global variables, followed by clearing bit 6 of those same three variables.
- `set_sprite_parameters`: Loads a global address into a register, stores a word value at an offset from that address, checks for zero value, and stores another word value if the check passes.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `update_and_clear_flags`: Updates specific memory locations with predefined values when certain conditions are met, and clears flags based on global variable comparisons.
- `frag_asr_ori`: Short code fragment that shifts d4 right by 7, then merges 216 into d1, then merges 67 into d1, then merges 28 into d1, then merges 69 into d1, then merges 168 into d1.
- `frag_lea_movea_bra`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_lea_movea_bra_2`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `process_data_loop_2`: Processes data in a loop structure, calling other routines while decrementing counters and handling conditional branches based on memory values.
- `process_data_with_counter`: Processes data with a decrementing counter, calling other routines and handling conditional execution based on global variable states.
- `clear_memory_blocks`: Clears multiple memory blocks by setting their contents to zero through a loop that iterates 16 times, clearing three separate data areas.
- `calculate_and_process_values`: Performs mathematical calculations on game data including multiplication, addition, and subtraction operations while managing loops and conditional branches.
- `update_game_counters`: Updates various game counters through mathematical operations and loop structures, handling conditional execution based on value comparisons.
- `set_bit_patterns`: Sets specific bit patterns in registers through a series of OR operations without any conditional branches or calls.
- `frag_ori`: Short code fragment that merges 8 into d1, then merges 24 into d0, then merges 12 into d1, then merges 24 into d0, then merges 70 into d1, then merges 24 into d0.
- `frag_lea_movea_bra_3`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `process_word_data`: Loads pointers to code data into registers, calls another routine to process word data, and then loads another pointer to code data and calls the same routine again with different parameters.
- `frag_bsr_moveq_lea_movea_move_bra`: Short code fragment that calls another routine, then loads 0 into d0, then calls another routine, then loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a6, then calls another routine, then copies 150 to d0, then jumps to another point in the code.
- `process_game_data`: Processes byte data through loops with decrementing counters, calls various routines, and handles conditional execution based on bit tests.
- `frag_move`: Short code fragment that copies 3 to a fixed memory address, then copies 0 to a fixed memory address (3 times in a row).
- `decrement_and_update_counters`: Decrements multiple counters and updates memory values based on comparison results, handling conditional branches and calling other routines while managing loop structures.
- `setup_and_branch`: Initializes a global variable with the value 6, loads data from memory locations, performs a bitwise AND operation, and conditionally branches to different code sections based on the result.
- `frag_lea_bsr_moveq_bra`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_lea_bsr_moveq_bra_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads 8 into d0, then jumps to another point in the code.
- `update_object_attributes`: Initializes a counter register, tests bit flags in memory and branches based on their states, updates object properties with calculated values, and calls another routine to process data before returning.
- `frag_moveq_move_addq_dbra_rts`: Short code fragment that loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 4 to a0, then loops back while counting down d7, then returns.
- `copy_and_or_bytes`: Copies pairs of bytes from a source buffer to a destination, performs bitwise OR operations between consecutive bytes, and stores the results at specific offsets in the destination.
- `mask_and_or_byte_planes`: Loops over d7 iterations, reading two bytes from a0.
- `initialize_and_store_byte_pair`: Loops over d7 iterations, reading two bytes from a0.
- `perform_bitwise_and_or_operations`: Processes pairs of bytes from source buffer, performs OR and NOT operations on them, then applies AND and OR operations with destination values at multiple offsets.
- `frag_move_asl_add_sub_lea_adda_moveq_ad`: Short code fragment that copies d0 to d1, then shifts d0 left by 4, then adds d1 to d1, then subtracts d1 from d0, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 6 into d7, then adds 2 to a1, then returns.
- `mask_or_word_data_planes`: Loops over d7 iterations, reading two words from a0.
- `apply_word_mask_partial_set`: Loops over d7 iterations, reading two words from a0, computing their inverted OR as a mask, ANDing it into offsets 0, 24, 48, and 72 of the structure in a1, then ORing the first word into offsets 24 and 48 and the second word into offset 72, leaving offset 0 masked but unset, advancing a1 by 96.
- `combine_and_mask_word_data`: Reads word pairs from a source buffer, performs OR and NOT operations between them to create a mask, then applies this mask through AND and OR operations to update values at specific offsets in a destination buffer.
- `process_byte_data_with_shifts`: Processes byte data by calling a subroutine that rotates bits, combines results with OR operations, and applies bitwise AND and OR operations to update values at multiple offsets in a destination buffer.
- `frag_move_asl_sub_lea_adda_moveq_addq_r`: Short code fragment that copies d0 to d1, then shifts d0 left by 6, then shifts d1 left by 2, then subtracts d1 from d0, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 14 into d7, then adds 2 to a1, then returns.
- `apply_byte_mask_set_two_fields`: Loops over d7 iterations, reading two bytes from a0, computing their inverted OR as a mask, ANDing it into four byte fields at offsets 0, 48, 96, and 144 of the structure in a1, then ORing the first byte into offsets 0 and 48 and the second byte into offset 96, advancing a1 by 192 each iteration.
- `frag_bsr_move_addq_dbra_rts`: Short code fragment that calls another routine, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `apply_bitwise_operations`: Processes bytes from a source buffer through multiple routine calls, performs bitwise OR, NOT, and AND operations on word values, stores results at specific offsets in a destination buffer, and iterates through a loop using a decrementing counter.
- `frag_asl_lea_adda_moveq_addq_rts`: Short code fragment that shifts d0 left by 5, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 15 into d7, then adds 2 to a1, then returns.
- `count_set_bits_in_byte`: Loops eight times testing each bit of d0 against a rotating mask in d5, accumulating a bitmask in d2 where each set bit position contributes the corresponding value from a doubling mask in d6, effectively counting or encoding the set bits of the input byte, then restores d5 through d7 and returns.
- `frag_moveq_roxr_dbra_rts`: Short code fragment that loads 7 into d5, then rotates d0 right through the extend flag by 2, then rotates d2 right through the extend flag by 1, then loops back while counting down d5, then returns.
- `update_graphics_mask`: Processes bitplane data using rotation and masking operations to update graphics display patterns, then configures hardware registers for bitmap transfer operations.
- `initialize_structure_fields`: Sets multiple fields in a data structure including pointers and a word value, then advances pointers and loops through a counter.
- `frag_lea_move_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then copies an address to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_2`: Short code fragment that loads the address of a location in the code into a1, then copies an address to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_3`: Short code fragment that loads the address of a location in the code into a1, then copies 10000 to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_4`: Short code fragment that loads the address of a location in the code into a1, then copies 1000 to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_5`: Short code fragment that loads the address of a location in the code into a1, then copies 100 to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_6`: Short code fragment that loads the address of a location in the code into a1, then copies 10 to d2, then jumps to the address in a2.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a0)+, then returns.
- `frag_moveq_sub_bmi_addq_bra`: Short code fragment that loads 0 into d1, then subtracts d2 from d0, then branches if the last result was negative, then adds 1 to d1, then jumps to another point in the code.
- `frag_move_add_jmp`: Short code fragment that copies d1 to the memory at a0 (advancing a0), then adds d2 to d0, then jumps to the address in a1.
- `compute_shifted_value`: Computes a shifted value by subtracting d2 from d0, then increments d1 if the result was negative, and stores the final byte value in memory at address a0.
- `process_byte_data`: Loads a byte from memory, processes it in a loop with a decrementing counter, and calls another routine while advancing pointers.
- `frag_moveq_move_bmi_jsr_movea_rts`: Short code fragment that loads 0 into d0, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was negative, then copies a1 to the stack, then calls the routine whose address is in a6, then copies the top of the stack to a1, then returns.
- `frag_moveq_bsr_addq_cmp_ble_rts`: Short code fragment that loads 0 into d4, then calls another routine, then loads 0 into d0, then calls another routine, then adds 1 to d4, then compares d4 with 39, then branches if the comparison was less or equal, then returns.
- `frag_moveq_bsr_subq_bge_rts`: Short code fragment that loads 39 into d4, then calls another routine, then loads 0 into d0, then calls another routine, then subtracts 1 from d4, then branches if the comparison was greater or equal, then returns.
- `copy_memory_blocks`: Copies data between memory locations using word-sized operations, advances pointers by calculated amounts, and repeats the process for a fixed number of iterations.
- `process_data_loop`: Loads bytes from memory, processes them in a loop with a decrementing counter, and calls another routine while advancing pointers.
- `fill_memory_pattern`: Calculates an address offset, copies bytes from a source to destination with specific pattern filling, and advances the destination pointer through a loop.
- `transfer_word_data`: Transfers word values between memory locations in a structured pattern, advances pointers, and repeats the process for a fixed number of iterations.
- `frag_movea_adda_lea_bra`: Short code fragment that copies a fixed memory address to a1, then adds 36874 to a1, then loads the address of a location in the code into a5, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `update_and_check_value`: Increments a value with an offset, clamps it to a maximum limit, checks sign and bit flags, and returns early if conditions are not met.
- `frag_bsr_bne_move_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then returns.
- `clear_object_fields`: Clears a 32-bit field at offset 8 of the structure in a0, checks a bit flag at offset 0, and if set, returns immediately; otherwise sets bit 0 and processes linked list entries.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `calculate_and_set_flags`: Computes differences between word values, sets flags based on comparison results, and configures memory fields with specific values depending on the calculated differences.
- `frag_movea_move_sub_bmi_st_bra`: Short code fragment that copies a fixed memory address to a1, then copies the memory at an offset from a1 to d0, then subtracts the memory at an offset from a0 from d0, then branches if the last result was negative, then sets the memory at an offset from a0 to all ones, then jumps to another point in the code.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a0, then returns.
- `copy_and_modify_object`: Copies object data from one location to another, updates object properties based on a lookup table value, and modifies flags and position coordinates depending on the value.
- `update_object_links`: Updates linked list pointers for an object by modifying the previous and next entries in the list, and stores the object pointer in a global stack.
- `compare_and_modify_flags`: Compares coordinate differences between two structures, modifies flags based on comparison results, and sets bits in structure fields according to conditional logic.
- `frag_movea_move_btst_beq_clr_bra`: Short code fragment that copies a fixed memory address to a3, then copies the memory at an offset from a3 to d0, then tests bit 15 of d0, then branches if the last result was zero, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_st_tst_beq_clr_subq_rts`: Short code fragment that sets the memory at an offset from a0 to all ones, then tests the memory at an offset from a0, then branches if the last result was zero, then clears the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then returns.
- `initialize_enemy_object`: Initializes a new enemy object by clearing memory, setting up linked list pointers, configuring object properties like position and status flags, and linking it into global object lists.
- `update_camera_scroll_position`: Updates global horizontal and vertical scroll positions based on an entity's coordinates, clamping the values to specific ranges.
- `initialize_game_loop`: Initializes game loop variables, performs a counted loop of routine calls, and manages a global counter before entering a conditional execution block.
- `frag_lea_moveq_bsr_bra`: Short code fragment that loads the address of a location in the code into a7, then loads 25 into d7, then calls another routine (5 times in a row), then jumps to another point in the code.
- `initialize_game_state`: Initializes global game state variables by incrementing a counter and setting specific values in memory, then performs a series of operations that update table entries and process data based on loop counters.
- `frag_moveq_bsr_dbra_rts`: Short code fragment that loads 0 into d0, then calls another routine, then loops back while counting down d7, then returns.
- `adjust_movement_bounds`: Adjusts movement parameters based on bit flags in a global variable, clamps values to specific ranges, and manages animation state transitions through conditional checks.
- `frag_clr_bra_2`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `frag_ori_2`: Short code fragment that merges 149 into d1, then merges 150 into d2, then merges 147 into d2, then merges 145 into d0.
- `set_bit_and_compare`: Sets a bit flag at offset 0 of the structure in a0, performs comparisons against specific values from memory, and updates fields based on comparison results.
- `frag_move_bra_4`: Short code fragment that copies 144 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bclr_subi_rts`: Short code fragment that copies 146 to the memory at an offset from a0, then clears bit 0 of the memory at a0, then copies the memory at an offset from a1 to d0, then subtracts 64 from d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_lea_moveq_movea_btst_bne_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a3, then loads 5 into d7, then copies the memory at a3 (advancing a3) to a2, then tests bit 0 of the memory at a2, then branches if the last result was not zero, then loops back while counting down d7, then loads 1 into d7, then returns.
- `copy_fields_and_call_handler`: Clears bit 0 of the byte at (a2), copies a longword from offset 2 of a0 to offset 2 of a2, copies a word from offset 4 of a0 to offset 56 of a2, stores 30 at offset 44 of a2, then swaps a0 and a2 on the stack and calls another routine before restoring a0 and returning with d7 set to zero.
- `frag_btst_bne_subq_bmi_bsr_bra`: Short code fragment that tests bit 0 of the memory at a0, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `frag_bset_rts`: Short code fragment that sets bit 0 of the memory at a0, then returns.
- `push_and_test_bit`: Pushes a word value onto the stack, loads an address from a table, tests bit 0 of the memory at that address, and branches based on the result.
- `frag_addq_bset_move_addi_movea_bra`: Short code fragment that adds 2 to a7, then sets bit 0 of the memory at a1, then copies 24 to the memory at an offset from a0, then adds 150 to a fixed memory address, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `initialize_object_data`: Initializes object data by copying values from a lookup table, updating counters, and linking the object into a doubly-linked list structure.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `calculate_interpolated_value`: Uses a lookup table to calculate an interpolated value and performs arithmetic operations to determine a final result stored in memory.
- `configure_blitter_loop`: Configures blitter registers with specific values, performs nested loops that call another routine, and manages counter updates for graphics operations.
- `initialize_blitter`: Configures multiple blitter registers with specific values for graphics operations, then performs nested loops that call another routine with incrementing parameters.
- `initialize_blitter_registers`: Sets up blitter register values by storing address pointers and a fixed word value in memory locations relative to a register.
- `process_graphics_data`: Processes graphics data by copying memory regions, performing bitwise operations on byte values, and managing loop counters for structured data processing.
- `frag_lea_movea_bra_4`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a location in the code into a6, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `frag_addq_bsr_move_or_lea_dbra_rts`: Short code fragment that adds 2 to a1, then calls another routine, then copies the memory at a0 (advancing a0) to d0, then merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `frag_addq_bsr_move_lea_dbra_rts`: Short code fragment that adds 2 to a1, then calls another routine, then copies the memory at a0 to the memory at a1, then copies the memory at a0 to the memory at an offset from a1 (2 times in a row), then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `copy_and_modify_pattern_data`: Copies data from one memory location to another in a structured pattern, then modifies the copied data by rotating bits and applying bitwise operations.
- `frag_lea_mulu_adda_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then multiplies d0 by 12 (unsigned), then adds d0 to a0, then loads 11 into d7, then returns.
- `copy_and_shift_pattern_data`: Copies data between memory locations with offset calculations, performs bit shifting operations on source data, and stores the results in destination locations.
- `frag_lea_move_lsr_eor_rts`: Short code fragment that loads the address of a location in the code into a6, then copies the memory at a6 to d1, then shifts d1 right by 1, then copies d1 to d0, then shifts d0 right by 7, then exclusive-ors d1 into d0, then copies the memory at a6 to the memory at an offset from a6, then copies d0 to the memory at a6, then returns.
- `decrement_word_pointer`: Decrements the word value pointed to by a4 by 2, then returns.
- `loop_until_flag_set`: Repeatedly calls other routines in a loop until a specific bit flag in a global variable is set, then performs additional processing steps before returning.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine, then loads 0 into d0, then calls another routine, then returns.
- `update_rendering_parameters`: Updates rendering parameters by copying data between memory locations, performing comparisons and swaps on longword values, and managing tile data processing.
- `execute_nested_loops`: Executes nested loops with decrementing counters, calls other routines during loop iterations, and returns immediately when a specific bit flag is set.
- `frag_lea_moveq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 1 into d0, then calls another routine (2 times in a row), then returns.
- `copy_and_process_tile_data`: Copies tile data from one memory location to another, then processes bit flags and updates global variables based on conditional checks, looping until a specific condition is met.
- `initialize_rendering_loop`: Sets up a loop for rendering operations by loading addresses from memory, copying data to a specific location, and then processing that data through another routine.
- `update_animation_frame`: Loads a byte from a table at offset 24 of a structure, uses it as an index to load another pointer, then copies data from multiple locations in the table to global variables while performing arithmetic operations on word values.
- `frag_move_bsr_and_cmp_bge_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then masks d0 with d2, then compares d0 with d1, then branches if the comparison was greater or equal, then returns.
- `decrement_and_reload_timer`: Reads a word at offset 40 of the structure in a0; if zero, it clears bit 3 of the byte at offset 0 and returns.
- `frag_move_bset_rts`: Short code fragment that copies a1 to the memory at an offset from a0 (2 times in a row), then copies the memory at an offset from a1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then sets bit 3 of the memory at a0, then returns.
- `validate_and_process`: Checks two global values against thresholds and returns immediately if they do not meet conditions, otherwise continues with further processing.
- `collision_detection_loop`: Processes collision data in a loop, adjusts pointer based on global values, tests bits in memory locations, combines results with OR operations, and returns specific values based on conditions.
- `frag_moveq_addq_asl_rts`: Short code fragment that loads 0 into d0, then adds 2 to d1, then shifts d1 left by 7, then returns.
- `check_collision_bit`: Increments a counter and decrements another value, performs bit tests on memory locations, combines results with OR operations, and returns a specific value when certain conditions are met.
- `frag_moveq_addq_asl_rts_2`: Short code fragment that loads 0 into d0, then adds 2 to d1, then shifts d1 left by 7, then returns.
- `validate_collision_flags`: Tests bits in memory locations, combines results using OR operations, adjusts a pointer based on a global value, and returns a specific value when certain bit conditions are satisfied.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_moveq_move_addi_asl_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d1, then adds 16 to d1, then shifts d1 left by 3, then returns.
- `collision_processing`: Calculates offset from global values, tests bit 4 of memory at a0, branches if clear, adjusts d5 value, decrements d5 until negative, adds global value to a4 pointer, tests bits in memory locations, combines results with OR operations, and returns specific values based on conditions.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `process_collision_data`: Decrements a counter, adjusts a pointer by adding a global value, performs bit tests on memory locations, combines results with OR operations, and returns a specific value when certain bit conditions are satisfied.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `update_position_and_collision`: Updates object position coordinates based on velocity and performs collision detection with terrain, modifying object state flags according to collision results.
- `calculate_height_offset`: Reads a word from memory at offset 6 of the input structure, masks it with 511, uses the result as an index to access a table, reads three bytes from that table location, and calculates a height value based on the third byte and the first byte of the table entry.
- `calculate_distance_difference`: Compares bytes from two structures using XOR operation, checks a specific bit, performs arithmetic operations on word values, and returns early if certain comparison conditions are met.
- `tiny_moveq_moveq_rts`: Small routine of 3 instructions that loads 255 into d4, then loads 0 into d7, then returns.
- `update_position`: Loads a word value from a structure, performs bit masking and arithmetic to calculate an offset, uses the result to index into a table, then updates position data based on comparisons with threshold values.
- `validate_object_properties`: Processes object data by comparing memory values, performing bit operations on flags, and conditionally setting bits in a structure.
- `initialize_object_properties`: Loads a byte value, tests bits in it, initializes object memory with specific values, adjusts object coordinates based on global data, sets bit flags, and jumps to a function pointer based on computed offset.
- `frag_clr_rts_3`: Short code fragment that clears the memory at an offset from a0, then returns.
- `frag_cmpi_bge_bra`: Short code fragment that compares a fixed memory address with 224, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_blt_bge_bra`: Short code fragment that compares a fixed memory address with 224, then branches if the comparison was less, then compares a fixed memory address with 512, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_blt_bra`: Short code fragment that compares a fixed memory address with 512, then branches if the comparison was less, then jumps to another point in the code.
- `frag_cmpi_bge_bra_2`: Short code fragment that compares a fixed memory address with 224, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_blt_bge_bra_2`: Short code fragment that compares a fixed memory address with 224, then branches if the comparison was less, then compares a fixed memory address with 512, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_blt_bra_2`: Short code fragment that compares a fixed memory address with 416, then branches if the comparison was less, then jumps to another point in the code.
- `frag_cmpi_blt_move_bra`: Short code fragment that compares a fixed memory address with 912, then branches if the comparison was less, then copies 316 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bge_bra_3`: Short code fragment that compares a fixed memory address with 240, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_ble_bra`: Short code fragment that compares a fixed memory address with 128, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_cmpi_bgt_bra`: Short code fragment that compares a fixed memory address with 128, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_cmpi_ble_bra_2`: Short code fragment that compares a fixed memory address with 128, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_cmpi_bgt_bne_clr_bra`: Short code fragment that compares a fixed memory address with 128, then branches if the comparison was greater, then compares a fixed memory address with 4, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_move_rts_7`: Short code fragment that copies 1 to the memory at an offset from a0, then returns.
- `frag_move_rts_8`: Short code fragment that copies 3 to the memory at an offset from a0, then returns.
- `frag_move_rts_9`: Short code fragment that copies 127 to the memory at an offset from a0, then returns.
- `frag_move_rts`: Short code fragment that copies 1 to the memory at an offset from a0 (2 times in a row), then copies 8224 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a0, then returns.
- `frag_move_rts_2`: Short code fragment that copies 2 to the memory at an offset from a0, then copies 8224 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a0, then returns.
- `frag_btst_beq_move_st_bra`: Short code fragment that tests bit 4 of the memory at a6, then branches if the last result was zero, then copies 65344 to the memory at an offset from a0, then copies 87 to the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then jumps to another point in the code.
- `frag_bclr_jmp`: Short code fragment that clears bit 7 of the memory at an offset from a4, then jumps to another point in the code.
- `frag_st_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then jumps to another point in the code.
- `frag_lea_jsr_jmp`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `frag_movea_move_bra_2`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 199 to d7, then jumps to another point in the code.
- `frag_move_lea_asl_movea_jmp`: Short code fragment that copies a location in the code to d0, then loads the address of a location in the code into a0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `initialize_objects_from_spawn_table`: Clears a global counter byte, then loops from index 7 down to 0 reading word entries from a PC-relative table indexed by a global value.
- `update_object_state_4`: Updates object state flags based on bit comparisons and conditional logic, modifies object properties including position and collision data, and sets specific bits in memory locations depending on object attributes and terrain interactions.
- `frag_bclr_tst_beq_subq_bra`: Short code fragment that clears bit 6 of the memory at a0, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 4 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_jmp`: Short code fragment that adds 1000 to a fixed memory address, then jumps to another point in the code.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `configure_multiple_objects`: Configures multiple object instances by calling an initialization routine several times with different parameters, setting specific values in each object's memory structure including width, height, and animation data pointers.
