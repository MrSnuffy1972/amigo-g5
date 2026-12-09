# Game 6027 (american tag-team wrestling (1992)(zeppelin)[cr qtx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06027). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (927952 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 182 of 182 named (0 author symbols), 182 of 182 described (24 by rule, 120 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3526 of 3526 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6594 of 6594 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 6478 |
| code | 55462 |
| data | 850078 |
| padding | 62 |
| unused | 15872 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf:bootblock | 1 | 26 | 1 |
| logged disk load from American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf boot-block load | 1 | 685 | 52 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5883 | 129 |

## Cases handled

- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: custom-format (non-DOS) disk, 1724 non-empty blocks: matched against track-loaded segments
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: the boot block reads 10240 bytes from disk offset 491520 to an address (found statically); recovered as a unit
- runtime segment an address: 3526 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: 1 logged loads cover 10240 bytes of the image
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: 51 track-loaded blocks found in recovered runtime segments and classified through them
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 22-115 (bytes 11264-59392) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.26)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 167-326 (bytes 85504-167424) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.72)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 331-522 (bytes 169472-267776) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.22)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 525-527 (bytes 268800-270336) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.49)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 530-532 (bytes 271360-272896) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.68)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 535-537 (bytes 273920-275456) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.04)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 540-542 (bytes 276480-278016) outside the filesystem hold data, not code (opcode density 0.003, entropy 2.08)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 545-547 (bytes 279040-280576) outside the filesystem hold data, not code (opcode density 0.003, entropy 2.52)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 550-660 (bytes 281600-338432) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.07)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 662-666 (bytes 338944-341504) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.39)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 668-672 (bytes 342016-344576) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.38)
- american tag-team wrestling (1992)(zeppelin)[cr qtx]/American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf: blocks 674-674 (bytes 345088-345600) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.87)
- 3 packed track region(s), 549376 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf:bootblock

- `initialize_dma_transfer`: Allocates memory of 10240 bytes with clear and fast flags, initializes the I/O request structure fields including a data pointer, length of 10240, and command word of 2, then submits it via DoIO in a loop that repeats while the result byte at offset 31 is nonzero.

### logged disk load from American Tag-Team Wrestling (1992)(Zeppelin)[cr QTX].adf boot-block load

- `initialize_hardware_and_load_palette`: Clears four audio volume registers, sets up the Exec kernel and library base via supervisor-mode traps, enables interrupts and DMA, acknowledges CIA-A interrupts, copies 16 longwords of palette data from chip RAM to the custom color registers in a loop, calls two initialization subroutines, then jumps to the main game loop at a fixed address.
- `copy_memory_block_and_init`: Copies 60 words from chip RAM address a fixed address to a fixed address using a loop, then stores the destination address in a global variable at offset 128 of the structure pointed to by a6 and initializes several hardware-related fields with fixed constant values including offsets 142 through 150 and 256 through 266.
- `load_disk_sector_data`: Sets up parameters (track 0, head 40, sector 63, byte count 0) and a source address in chip RAM, then calls a disk sector transfer routine to read data.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_moveq_move_lea_bsr_tst_bne_rts`: Short code fragment that loads 0 into d0, then copies 110 to d1, then copies 67 to d2, then copies 32768 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `frag_moveq_move_lea_bsr_tst_bne_rts_2`: Short code fragment that loads 0 into d0, then copies 180 to d1, then copies 762 to d2, then copies 32768 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `process_disk_sector_transfer`: Validates a track and sector request, divides the byte count by eleven to compute sector geometry, then loops calling a fetch routine to read data into a buffer pointed to by a0.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `initialize_disk_transfer_state`: Clears three 16-bit fields in the stack frame, then loops four times checking CIAA_PRA bit 2 for joystick input.
- `configure_disk_dma_retry`: Runs a retry loop up to 4 times that checks CIAA_PRA bit 3 for disk drive readiness, configures DSKLEN, DSKPTH, ADKCON, DMACON, and INTREQ registers for disk DMA operations, calls a sub-routine to perform the transfer, and exits early if the drive is not ready or the operation succeeds.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `validate_track_side_params`: Calls another routine and checks whether it returned zero and whether d1 matches a global variable at offset -18 of a6, then verifies that d2 and d3 are both less than 11 before decrementing d3 by 1 and storing the result along with a computed complement value into two global variables at offsets -12 and -10.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `update_object_collision_movement`: Computes an object pointer by indexing into a base array with a stride of 1088 bytes using a word from the stack frame, then calls multiple helper routines to check conditions including a long at offset 1088 being nonzero and comparing returned values against words at offsets -18 and -16 of the frame.
- `process_object_state_update`: Calls two helper routines with pointers derived from offsets 64 and 56 of a5, compares their results, and branches away if they differ.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 15 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_state_machine_handler`: Reads a global state variable and branches through a series of comparisons (values 1, 2, 3, and 5), calling a different initialization or update subroutine for each case.
- `frag_move_dbra_rts`: Short code fragment that copies 2559 to d0, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2) (4 times in a row), then loops back while counting down d0, then returns.
- `initialize_demonstration_mode`: Calls several initialization subroutines to set up chip registers and load data from address a fixed address, then stores a pointer computed from a base at a fixed address with stride 38 into a global.
- `initialize_display_timing_variables`: Checks if a global variable is less than 2, and when true stores three values (4096, an address, and 40928) into consecutive globals at offsets from a fixed address.
- `initialize_wrestling_data`: Initializes wrestling-related data structures including sprite tables and display variables, sets up DMA transfer parameters for graphics operations, and configures palette entries based on game state.
- `store_and_compute_addresses`: Stores a 32-bit value from d0 to a global variable, computes two source-destination address pairs by loading a base pointer from a global variable and adding fixed offsets of 28160/5122 and 28196/5118, calls another routine twice with each pair, and stores the second result to another global variable.
- `update_game_state_dispatch`: Checks two global flags and conditionally calls one or more subroutines in sequence, then loops back while a global state variable equals 5.
- `update_display_frame_parameters`: Stores -1 into a global word, increments a counter at a fixed address by 1, sets a global to 3, calls two routines with a fixed address in a1, then loops 39 times calling a routine and conditionally negating two global words when bit 2 of the loop counter is set.
- `initialize_display_buffers_layout`: Clears a memory region of 1023 words starting at a global pointer address using a dbra loop, then calls several initialization routines.
- `setup_display_buffers`: Clears a large memory region to zero, then configures multiple display entries by setting source addresses, dimensions, and calling a setup routine for each.
- `handle_keyboard_interrupt`: Reads CIAA interrupt control register and if bit 3 is set, toggles bit 6 of CIAA_CRA, waits via a delay loop of 288 iterations, reads the keyboard serial data register, inverts and rotates it right by 1 bit, stores the result to two global variables, and sets INTREQ bit 3 before returning from exception.
- `dispatch_global_byte_actions`: Reads a byte from a global variable and compares it against multiple constant values in a chain of conditional branches; when the value is 16 it stores 1 into a global word, when the value is 25 it stores 3 at offset 150 of the structure pointed to by a0, and when the value is 160 it writes 380 into two consecutive global words and 32 into another global word before returning.
- `dispatch_conditional_state_handlers`: Reads a 16-bit global variable at offset a fixed address and branches to one of two subroutines based on whether it is zero.
- `dispatch_wrestler_action_state_2`: Tests multiple global state variables against specific values and branches through conditional paths, calling various subroutines to handle wrestler actions, decrementing a counter when nonzero, checking bit 15 of a movement word, and setting a flag to 1 before calling three additional routines.
- `manage_animation_timer`: Decrements a countdown counter at a global variable if it is non-negative, then checks two other global flags for zero.
- `update_state_counters`: Checks a global state variable against values 3, 7, and 4, decrements a countdown counter and when it reaches zero copies one global word to another, clears two other globals, and conditionally stores the constant a fixed address into a global variable before resetting the state variable to zero.
- `compute_movement_parameters`: Compares a global counter against 150 and copies coordinate values into state variables, subtracting 59 from one.
- `dispatch_wrestler_action_state`: Checks whether a global word equals 1 and branches through several conditional paths.
- `validate_and_clamp_value`: Tests that a global variable is zero and another has bit 15 set, then checks the lower 2 bits of a third variable for nonzero, copies a value from one global to another, and clamps a fourth global variable to a maximum of 150 if it is below that threshold.
- `update_game_variables_on_condition`: Performs five conditional checks on global variables requiring one to be at least 17, another to be negative, a third no greater than 10, and two others to be zero, then clears a global word, copies two values between globals, negates another, writes 3 to offset 150 of the structure in a0, and sets a state variable to 7.
- `initialize_wrestling_state`: Checks a global state value equaling 32776 and a direction flag, then sets up move parameters by storing specific constants into global variables at offsets 36, 38, 32, and 40.
- `validate_movement_input`: Checks that a state flag at offset 52 is zero, a timer value is at least 40, and an input code equals 32772.
- `copy_position_data`: When a state flag at offset 52 is zero and an input code equals 32770, it sets the state flag to 2, copies three position words from offsets 3328, 3330, and 3332 into corresponding destination variables, clears a counter, stores animation pointers, and sets a timer value of 150.
- `setup_action_parameters`: When a state flag at offset 52 is zero and an input code equals 32769, it sets the state flag to 1, clears variables at offsets 3450 and 3366, stores animation data pointers, and initializes timer values of 50 and 150 in global variables.
- `select_animation_offset`: Checks that a state flag at offset 52 is zero and a word at offset 3340 is nonzero, then sets a variable at offset 66 to 2.
- `update_move_timing`: Tests an input code against 32769 and 32770 paired with direction flags of -1 and 1 respectively.
- `process_input_sequence_8004`: Checks whether a global word equals the constant 32772, then tests a direction flag for either 1 or -1.
- `set_animation_from_input_state`: Checks that a global flag is zero, then reads a 16-bit input state word and compares it against two specific values (32769 and 32770).
- `process_movement_sequence`: Validates that three state flags are zero and a position difference is between -5 and 5.
- `process_input_sequence_8008`: Checks whether a global word equals the constant 32776.
- `advance_frame_counter`: Increments a frame counter at offset 3616 and when it exceeds 2, resets it to zero.
- `update_direction_flags_from_bits`: Copies a 16-bit word from one global variable to another and clears a third global word to zero.
- `load_animation_data`: When a state flag at offset 66 is zero and an input code is also zero, it masks a counter with 15 and selects one of eight animation table base addresses by comparing the masked value against constants 1, 9, 8, 10, 2, 6, and 4.
- `select_address_from_bit_flags`: Tests four global word variables for non-zero and returns early if any is set.
- `validate_animation_preconditions`: Calls three routines in sequence, then tests whether three global words are all zero and the lower 4 bits of another global word are also zero.
- `update_wrestler_animation_state`: Reads a state counter at offset 100 of a global structure and dispatches through sequential comparisons for states one through nine, advancing animation frame indices from word tables, loading sprite data addresses from hardcoded table bases, setting velocity and timer fields, and calling helper routines to reset or finalize the animation sequence when thresholds are reached.
- `compute_pointer_from_frame_index`: Checks a global word for non-zero, then stores the value 3 at offset 150 of the structure in a0.
- `process_table_entry_and_update_state`: Reads a global word as an index, subtracts 2, and uses it as an offset into a table at a fixed address to load a signed word.
- `update_wrestler_collision_state`: Updates wrestler collision parameters by reading position and velocity values from global variables, performing arithmetic comparisons with thresholds derived from halved velocity, modifying animation table pointers based on comparison results, and clamping or zeroing state flags in global memory locations.
- `frag_move_add_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to a fixed memory address, then copies 0 to a fixed memory address, then copies a fixed memory address to d0, then adds d0 to a fixed memory address, then copies 0 to a fixed memory address, then copies a fixed memory address to d0, then adds d0 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `update_wrestling_state`: Updates wrestling state variables including counters and position values based on input conditions, then returns.
- `check_conditions_and_set_values`: Tests multiple global variables against specific values, branching to exit if any condition fails, including checking two values are below 241, ten flags are zero, and absolute-value range checks of 3 and between 14 and 20.
- `handle_wrestler_input_states`: Tests a mode variable against 1 and exits if equal; otherwise checks multiple global flags and conditionally calls subroutines.
- `decrement_counter_and_set_render_address`: Decrements a global counter and, when it reaches zero with two other global flags also zero, stores the value 2 at offset 150 of the structure in a0.
- `update_game_state_counters`: Checks a state variable at offset 68D34 against values 3, 7, and 4, decrements a counter at offset 68DA2, and branches based on results.
- `calculate_coordinates_and_update_globals`: Compares a global variable against 150 and computes coordinate values by subtracting 59 from one global word and adding 2 to another, storing results into offsets 0, 2, and 4 of the structure.
- `dispatch_wrestler_action_state_two`: Checks whether a global word equals 2 and branches through several conditional paths.
- `validate_and_update_values`: Tests that a global variable at offset 68D96 is zero and bit 15 of another variable at offset 68DF0 is set, then masks the lower two bits.
- `set_collision_vars`: Compares several global variables against thresholds: checks one is at least 17, another is non-negative, a third is at most 6, and a fourth is at least 243, while two flags must be zero.
- `process_movement_state`: Checks if a global variable equals -32760 and another equals 1 or -1, setting state variables and loading different long constants into offset 68D88 accordingly.
- `validate_input_conditions`: Tests that a flag at offset 68D96 is zero, a counter at offset 68D40 is at least 40, and a value at offset 68DF0 equals -32764.
- `copy_position_data_2`: Checks that a flag at offset 68D96 is zero and a value at offset 68DF0 equals -32766.
- `initialize_state_variables`: Checks that a flag at offset 68D96 is zero and a value at offset 68DF0 equals -32767.
- `select_animation_offset_2`: Checks that a flag at offset 68D96 is zero and a variable at offset 68D74 is nonzero.
- `update_move_timing_2`: Checks if a global variable equals -32767 and another equals -1, or if it equals -32766 and that other equals 1.
- `process_input_code_8004`: Checks whether a global input variable equals -32764 (decimal 8004 unsigned) and, if so, tests another global flag for value 1 or -1.
- `process_input_codes_8001_8002`: First checks that a global flag is zero, then reads a global input variable and branches on whether it equals -32767 (decimal 8001 unsigned) or -32766 (decimal 8002 unsigned).
- `validate_input_range`: Checks three global flags for zero and a signed value at offset from a fixed address against the range -5 to 5, then validates another signed value against bounds of 22 using sign-dependent checks on a direction flag.
- `process_input_code_8008`: Checks whether a global input variable equals -32760 (decimal 8008 unsigned) and if so stores 3 at offset 140 and zero at offset 142.
- `advance_frame_counter_2`: Increments a frame counter at a fixed address and when it exceeds 2, resets it to zero, reads a word offset from a pointer table at a fixed address, adds that offset to a base address in a fixed address, and stores the result into a global pointer at a fixed address.
- `update_character_position`: Copies a word from one global into another and clears a third, then tests bits 0 through 3 of d0 in sequence.
- `load_animation_data_2`: Checks a global flag at a fixed address and another at a fixed address before reading a nibble from a fixed address and selecting one of eight hardcoded source addresses based on its value.
- `update_animation_state`: Checks four global flags for zero, then reads a word from a fixed address and tests bits 3 down to 0 in sequence.
- `check_wrestler_action_preconditions`: Calls three sub-routines in sequence, then tests four global flags for zero and reads a word from a fixed address masking the lower 4 bits; if all five values are zero it calls one more sub-routine, otherwise it returns immediately.
- `update_wrestling_state_3`: Updates wrestling animation and position data based on a global state variable, performing calculations and table lookups to determine next values.
- `process_frame_data`: Checks a flag at a fixed address, stores 3 at offset 150 from a0, and adds four times a direction value to a position variable.
- `handle_collision_logic`: Reads a state variable at a fixed address, subtracts 2 to index into a table at a fixed address, and reads a word entry.
- `update_position_collision_state`: Computes combined position coordinates from global variables and an animation data pointer, then applies boundary clamping against thresholds of 58 and 229 to reset velocity globals.
- `apply_velocity_offsets`: Adds three pairs of global variables: the first velocity word at a fixed address into position a fixed address, the second at a fixed address into position a fixed address, and the third at a fixed address into position a fixed address.
- `frag_move_rts_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then copies 64 to the memory at an offset from a0, then copies a1 to the memory at an offset from a0, then copies 33281 to the memory at an offset from a0, then returns.
- `frag_move_rts_3`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then copies 64 to the memory at an offset from a0, then copies a1 to the memory at an offset from a0, then copies 33282 to the memory at an offset from a0, then returns.
- `evaluate_move_flags`: Processes signed 16-bit values from global variables to determine and set movement flags in d5, with conditional logic based on comparisons against thresholds and bit operations.
- `evaluate_move_flags_2`: Evaluates signed movement-related values from global variables by comparing their magnitudes against thresholds of 2, 15, 4, and 75, setting individual bit flags in a result word accordingly.
- `compute_half_difference_set_flags`: Tests a global variable for sign; if non-negative it loads one global word into d0, otherwise loads another global word into d0.
- `compute_half_difference_from_sign`: Tests a global variable at offset a fixed address for negative; if non-negative it loads the word at offset a fixed address into d0, otherwise it loads the word at offset a fixed address.
- `frag_bsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `copy_and_mask_structured_data`: Performs the same structured-data copy-and-mask operation twice on two different memory regions at offsets 28416 and 28452 from a global base pointer.
- `update_wrestling_state_2`: Updates wrestling state variables for two wrestlers by checking each one's current animation or move identifier against known values, comparing position thresholds derived from coordinate offsets, and measuring positional distance between paired coordinates.
- `frag_move_sub_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then subtracts d0 from d1, then copies d1 to a fixed memory address, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then subtracts d0 from d1, then copies d1 to a fixed memory address, then returns.
- `decrement_counters`: Decrements two pairs of 16-bit global counters by one each when their associated timer is nonzero and non-negative, with additional decrements on secondary counters when those exceed thresholds of 8 or 16 respectively.
- `increment_counters`: Increments two pairs of 16-bit global counters by 8 each when they are below 370 and their associated sign-check globals are non-negative, processing one pair per conditional block.
- `set_displaymode_call_subroutines`: Stores 33792 at offset 150 of the structure in a0, calls three subroutines (fill pattern buffer, fill reverse buffer, initialize wrestling data), then stores 1024 at the same offset and calls four more subroutines (update positions, update sprite data, initialize sprite data, wait for raster line).
- `fill_pattern_buffer`: Fills a region of the bitmap buffer with zero bytes at 160-byte row spacing, copies a byte from a lookup table to six positions per column, then fills the remaining region with 255 bytes; repeats this sequence for a second counter using a different buffer offset.
- `fill_reverse_buffer`: Fills a region of the bitmap buffer with 255 bytes at 160-byte row spacing, copies a byte from a lookup table to six positions per column, then fills the remaining region with zero bytes; repeats this sequence for a second counter using a different buffer offset and an inverted index computed as 48 minus the shifted counter.
- `frag_movea_adda_move_dbra_rts`: Short code fragment that copies a fixed memory address to a2, then copies a1 to a3, then adds d0 to a2, then copies 127 to d2, then copies the memory at a2 (advancing a2) to the memory at a3 (advancing a3) (2 times in a row), then adds 32 to a3, then loops back while counting down d2, then returns.
- `frag_movea_adda_move_dbra_rts_2`: Short code fragment that copies a fixed memory address to a4, then copies a1 to a3, then adds d0 to a4, then copies 127 to d2, then copies the memory at a4 (advancing a4) to the memory at a3, then copies the memory at a4 (advancing a4) to the memory at a2, then adds 40 to a2, then adds 40 to a3, then loops back while counting down d2, then returns.
- `initialize_wrestling_data_2`: Initializes wrestling-related data structures by setting multiple memory locations to specific values, including counter variables and pointer addresses.
- `update_wrestling_positions_2`: Updates wrestling position data by calling several subroutines that handle coordinate calculations, boundary checks, and collision updates.
- `update_sprite_data`: Updates sprite position and size data based on global variables, including calculating new coordinates and storing them in memory locations relative to a pointer.
- `initialize_sprite_data`: Stores 65535 at offset 70 of the structure in a0, then for three sprite slots sets vertical position to 2544, clears offsets 66, 100, and 102, assigns pointer values from two global base addresses plus fixed offsets into the structure at offsets 80, 84, and 88; finally loops 216 times copying 40-byte blocks of pattern data between two regions offset by a fixed amount within a global buffer.
- `update_wrestling_position`: Updates wrestling position data including coordinates and offsets based on input parameters and global state, then performs boundary checks and updates related structure fields accordingly.
- `update_wrestling_position_2`: Calculates and updates wrestling position coordinates based on movement parameters and stores the results at specific offsets within the structure pointed to by a0.
- `update_collision_data`: Updates collision-related coordinates and offsets based on calculated values from global variables and input parameters, then performs boundary checks before returning.
- `update_wrestling_positions`: Calculates and updates wrestling position coordinates based on input values stored in a global structure, performing multiplication, division by 16, and bit shifts to determine new positions.
- `select_wrestling_action_mode`: Checks if a global variable equals 1 and if so calls another routine.
- `initialize_wrestler_sprite_data`: Initializes a table of eight position coordinates at 1024-byte intervals and seven direction flags, clears a large buffer via a pointer from a global variable, then loops four times to set up sprite character data pointers and parameters for two wrestlers by calling helper routines.
- `setup_bitblt_dma_transfers`: Waits for the blitter to become idle by polling DMACONR bit 14, then configures blitter registers for two sequential transfers: sets first/last word masks to all-ones, BLTCON0 to 2544, zero moduli, source and destination pointers from global variables, and a size of 65500.
- `frag_movea_adda_move_dbra_rts_3`: Short code fragment that copies an address to a2, then adds 8 to a2, then copies 15 to d0, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2), then adds 2 to a2, then loops back while counting down d0, then returns.
- `frag_move_tst_beq_bsr_bra_rts`: Short code fragment that copies a fixed memory address to d0, then tests d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then calls another routine, then returns.
- `update_sprite_position_data`: Stores the constant 11393 into a global word, clears another global to zero, then copies two coordinate globals into position variables.
- `process_sprite_animation_state`: Sets a global flag to one, copies two coordinate globals into position variables, then checks an animation counter.
- `allocate_and_lock_chip_memory`: Calls three GraphicsLibrary functions through a library pointer: first allocates a chip memory block of size 1005 decimal and stores the result in a global variable, then locks that block with a mask of all-ones, saving the returned address in d6, and finally unlocks it.
- `decrement_palette_color_entries`: Loops over 16 rows, processing 16 palette entries per row from a table starting at offset 4 of a global array.
- `copy_sprite_character_data`: Selects a source character table pointer from either a global variable or a default address, then iterates reading character indices.
- `frag_move_rts_4`: Short code fragment that copies 0 to a fixed memory address (4 times in a row), then returns.
- `initialize_display_timing_parameters`: Clears a global word to zero, then sets two groups of three consecutive globals to timing and position values: the first group receives 370, 0, 370, 1 and the second group receives 380, 0, 380, 1.
- `initialize_display_state_variables`: Clears or initializes approximately 90 consecutive word and longword globals spanning two large data structures.
- `read_joystick_zero_direction`: Writes 43176 to JOYTEST to enable joystick reading, then reads JOY0DAT and compares it against nine specific directional patterns.
- `read_joystick_one_direction`: Writes 43176 to JOYTEST, then reads JOY1DAT and compares it against nine directional patterns identical to those in the port-zero routine.
- `frag_move_eor_andi_rts`: Short code fragment that copies a fixed memory address to d6, then copies a fixed memory address to d7, then exclusive-ors d7 into d6, then copies a fixed memory address to d7, then exclusive-ors d7 into d6, then copies a fixed memory address to d7, then exclusive-ors d7 into d6, then masks d6 with 255, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `initialize_game_data_structure`: Stores a base address into a global variable, then scans up to 128 bytes at offset 952 of that structure for the first value exceeding a running counter.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_clr_move_rts_bsr_bra`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns, then calls another routine, then jumps to another point in the code.
- `update_audio_channel_periods`: Updates four audio channel period registers by reading per-channel control bytes from a global state structure, computing target periods via pitch tables or additive/subtractive frequency sweeps with clamping, and writing results to the hardware period registers.
- `update_wrestler_animation_state_2`: Iterates over wrestler structures pointed to by a0, resolving each active entry's animation type and loading frame data (pointer, dimensions, speed) from a 30-byte-per-entry table indexed by the high nibble of byte 2.
- `dispatch_wrestler_animation_command`: Calls a helper routine, reads a 12-bit field at offset 2 of the structure in a6 as an animation command selector, and dispatches through cases 0 to 7, 10, and 14.
- `compute_wrestler_frame_offset`: Reads a 12-bit animation frame value from offset 16 of the structure in a6 and adjusts it by a nibble extracted from byte 3 of that structure, using a mask table selected by dividing another global byte by 3.
- `lookup_table_entry_by_index`: Saves a0, reads a 12-bit masked word from offset 0 of the structure in a6, then searches a table at a fixed address for the first entry greater than that value by scanning upward in 2-byte steps up to 72 bytes.
- `update_position_from_input_delta`: Reads a word at offset 24 of the structure in a6 and returns if it is zero.
- `process_input_state_machine`: A large multi-case routine that reads a byte at offset 3 of the structure in a6 as a case selector and dispatches to different processing blocks.
- `dispatch_wrestler_command_byte`: Calls a helper routine, then reads the low nibble at offset 2 of the structure in a6 as a command selector (cases 9, 11, 12, 13, 14, 15) and dispatches accordingly; for case 14 it further reads the high nibble at offset 3 to select from sub-cases 0 through 15.
- `dispatch_input_state_actions`: Reads the low nibble from offset 3 of the structure in a6 and dispatches through multiple cases: storing it at offset 18, managing a countdown at offset 34 with a value from offset 33, merging shifted nibbles into offsets 30 or 31, writing word values to chip memory at a fixed address via pointers from the structure, branching to other routines, and incrementing a global byte.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `handle_bitmask_interrupts`: Saves all registers, reads the custom chip interrupt request and interrupt enable registers at offsets 28 and 30 of the custom base, masks the result with 112 to isolate bits 4 through 6, and writes that value to offset 156 (custom DMA control).
- `parse_bitmap_header`: Reads and processes bitmap header data, extracting dimensions and color information, then advances the data pointer accordingly.
- `load_bitmap_color_tables`: Loops 256 times, in each iteration calling two subroutines four times (a table-copy helper followed by a decompression routine) and advancing the destination pointer in a1 by 40 bytes after each pair.
- `copy_table_to_array`: Copies twenty consecutive 16-bit values from a global table into a destination array pointed to by a1.
- `decompress_data_stream`: Processes a data stream by copying bytes and handling control characters to expand or repeat data into a destination buffer.
