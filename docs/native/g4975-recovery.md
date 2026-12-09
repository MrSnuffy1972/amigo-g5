# Game 4975 (Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04975). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (952224 top-level bytes in 71 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 106 raw-word lines |
| Functions named and described | pass, 415 of 415 named (0 author symbols), 415 of 415 described (181 by rule, 186 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3554 of 3554 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4096 bytes, 9 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7309 of 7309 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 61759 |
| code | 49462 |
| data | 770859 |
| unused | 70144 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf:bootblock | 1 | 36 | 1 |
| logged disk load from Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf boot-block load | 1 | 99 | 5 |
| logged disk load from Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7053 | 400 |
| Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf bytes 10240-11264 (code never loaded by a reference run) | 1 | 0 | 0 |
| Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf bytes 12800-13824 (code never loaded by a reference run) | 1 | 121 | 9 |
| Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf bytes 28672-29184 (code never loaded by a reference run) | 1 | 0 | 0 |
| Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf blocks 22-24 (bytes 11264-12800) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: custom-format (non-DOS) disk, 1621 non-empty blocks: matched against track-loaded segments
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: the boot block reads 14336 bytes from disk offset 849920 to an address (found statically); recovered as a unit
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: the boot block reads 16384 bytes from disk offset 833024 to an address (found statically); recovered as a unit
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: the boot block reads 2560 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 3554 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: bytes 10240-11264 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: bytes 12800-13824 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: bytes 28672-29184 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: 6 logged loads cover 35840 bytes of the image
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: 83 track-loaded blocks found in recovered runtime segments and classified through them
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf blocks 22-24 (bytes 11264-12800) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 1536 bytes decode)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 32-33 (bytes 16384-17408) outside the filesystem hold data, not code (opcode density 0.041, entropy 4.71)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 38-41 (bytes 19456-21504) outside the filesystem hold data, not code (opcode density 0.048, entropy 3.18)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 71-71 (bytes 36352-36864) outside the filesystem hold data, not code (opcode density 0.031, entropy 4.52)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 73-73 (bytes 37376-37888) outside the filesystem hold data, not code (opcode density 0.047, entropy 5.20)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 93-93 (bytes 47616-48128) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.31)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 102-102 (bytes 52224-52736) outside the filesystem hold data, not code (opcode density 0.059, entropy 4.05)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 113-114 (bytes 57856-58880) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.02)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 122-123 (bytes 62464-63488) outside the filesystem hold data, not code (opcode density 0.025, entropy 3.28)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 126-1575 (bytes 64512-806912) hold 69 packed streams (BK: ByteKiller, C: Compact) found by scanning, 92% of the bytes
- Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf: blocks 1659-1659 (bytes 849408-849920) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.48)
- 3 never-loaded region(s), 3072 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf:bootblock

- `load_chip_segments_via_disk_io`: Sets up an IORequest structure and issues three DoIO calls to read chip memory segments at addresses a fixed address, a fixed address, and a further region into a freshly allocated buffer of 2560 bytes.

### logged disk load from Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf boot-block load

- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `decompress_bitstream_to_chip_memory`: Decompresses a packed bitstream into chip RAM starting at address a fixed address using a variable-length coding scheme.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_list_update_blitter`: Iterates over a linked list of sprite descriptors, performing on-screen bounds checks against a 320-pixel horizontal limit and vertical limits derived from per-sprite configuration tables.
- `store_pointers_and_branch`: Stores a value of 1, two pointer values from a1, and a word from d7 into consecutive offsets of the structure pointed to by a5.
- `configure_blt_sprite_copper_list`: Computes Blitter modulo values from a sprite width, sets first/last word masks, then writes copper move instructions for source pointer, destination pointers, and size into a display buffer at offsets 64 through 88, repeating the four-register write block multiple times with control words differing in bits 10 and 11.
- `pack_bytes_with_stride_two`: Loops d7 times, each iteration reading two byte indices from the buffer in a1, looking them up as offsets into the table pointed to by a4, and pushing both resulting bytes onto the stack via a2.
- `pack_bytes_with_stride_four`: Loops d7 times, each iteration reading four byte indices from the buffer in a1, looking them up as offsets into the table pointed to by a4, and pushing all four resulting bytes onto the stack via a2.
- `pack_bytes_with_stride_six`: Loops d7 times, each iteration reading six byte indices from the buffer in a1, looking them up as offsets into the table pointed to by a4, and pushing all six resulting bytes onto the stack via a2.
- `pack_bytes_with_stride_eight`: Loops d7 times, each iteration reading eight byte indices from the buffer in a1, looking them up as offsets into the table pointed to by a4, and pushing all eight resulting bytes onto the stack via a2.
- `frag_move_bsr_movea_clr_rts`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address, then calls another routine (2 times in a row), then copies a location in the code to a2, then calls another routine, then clears a fixed memory address, then calls another routine, then copies a location in the code to a fixed memory address, then returns.
- `frag_move_bsr_movea_bra`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address, then calls another routine (2 times in a row), then copies a location in the code to a2, then calls another routine, then jumps to another point in the code.
- `frag_move_lea_add_dbra_movea_rts`: Short code fragment that copies a0 to the stack, then copies a location in the code to d0, then loads the address of the memory at an offset from a0 into a0, then copies a0 to d1, then adds d1 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then copies the top of the stack to a0, then returns.
- `copy_fragment_data_to_display_buffer`: Loops a number of times specified by a global word, copying from each 64-byte source structure in a0 into two parallel destination areas: an 8-byte entry (a longword plus a zeroed longword) at a global table base, and a 5-byte compact record (two bytes, then the low byte of each of two words) starting at offset 16384 from that same base.
- `process_tile_data`: Processes tile rendering data by reading from a source buffer and writing transformed values to a destination, handling both masked and non-masked modes based on bit 15 of a control word.
- `copy_structure_data`: Loops a count from a global variable, copying two longwords from a source buffer and one longword from a second source buffer offset by 16384 bytes into destination structures via indexed pointers.
- `initialize_memory_table_2`: Fills a table of 256 entries with sequential addresses starting from a global base pointer, incrementing by 64 bytes each time.
- `initialize_object_slot`: Dequeues a free slot from a global free-list by popping the head pointer, then clears 16 longwords in that slot.
- `release_object_slot`: Pushes the object pointer in a0 back onto the global free-list by decrementing the free-list pointer and storing it.
- `initialize_memory_table`: Fills a table of 64 entries with sequential addresses starting from a global base pointer, incrementing by 64 bytes each time.
- `configure_blitter_and_transfer_data`: Sets blitter control registers for full word masks and a specific mode, then checks two flag bits in global variables before computing source and destination addresses from coordinate values.
- `update_sprite_data`: When both input coordinates in d5 and d7 are positive, computes two offset values by subtracting d5 from constants 21 and 24 respectively, doubling each result, and stores them at offsets 100 and 102 of the structure in a5.
- `advance_frame_and_blit_strip`: Decrements a frame counter masked to 14, returning early if not zero.
- `rewind_frame_and_blit_strip`: Increments a frame counter masked to 14, returning early if not zero.
- `decrement_timer_and_blit_backward`: Decrements a timer value at offset 62, wrapping to 207 if negative.
- `increment_timer_and_blit_forward`: Increments a timer value at offset 62, wrapping to 0 when it reaches 208.
- `setup_blitter_primary`: Configures blitter control registers for a single-line transfer of size 4097 with full word masks.
- `setup_blitter_dual_transfer`: Configures blitter registers for two single-line transfers of size 1025 per iteration, using a destination buffer offset by 8736 from the primary.
- `setup_blitter_strip_transfer`: Configures blitter registers for repeated single-line transfers of size 4097, looping up to 21 times.
- `setup_blitter_strip_dual`: Configures blitter registers for repeated single-line transfers of size 1025 in a loop of up to 21 iterations, with source addresses computed by rotating right by 3 and masked to 16352, clamped against a global maximum.
- `update_animation_parameters`: Reads a global pointer and stores it into one or two entries of a table depending on bit 1 of a flags byte, advancing by 34944 between entries.
- `clear_variables_and_loop_calls`: Clears three word-sized global variables at offsets 60, 62, and 64, then computes a value from two globals using right-shift-by-4 and multiply operations, storing intermediate results.
- `clamp_coordinates_and_update_structures`: Clamps two signed coordinate globals to zero or a maximum from separate globals, computes the differences from their previous values, and calls blitting routines in loops for each difference count (negating the count if negative).
- `frag_lea_bsr_moveq_move_bra`: Short code fragment that loads the address of a location in the code into a7, then loads the address of a location in the code into a0, then calls another routine (2 times in a row), then loads 0 into d0, then calls another routine, then copies an address to a fixed memory address, then jumps to another point in the code.
- `setup_interrupts_and_vectors`: Writes to the interrupt request and DMA control registers, calls two sub-routines, stores three handler addresses into global vector variables at offsets 108, 104, and 8, then sets the status register to supervisor mode with interrupts masked.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_word_pairs_from_stride_table`: Copies word pairs from a source table into a destination structure, storing the high word at offset 2 and the low word at offset 6 of each 8-byte entry.
- `load_and_store_consecutive_words`: Reads consecutive long words from a source pointer and stores their high word at offset 2 and low word at offset 6 of each 8-byte entry in a destination structure.
- `handle_interrupts_update_joystick_colors`: Amiga custom-chip interrupt handler that checks the interrupt request register for bits 6, 5, and 4.
- `handle_keyboard_input`: Reads CIAA interrupt register, checks bits 4 and 3, reads serial data from CIAA_SDR, configures timer and serial communication parameters, stores a rotated inverted byte to a global variable, then waits for bit 0 of the interrupt register in a loop before clearing CIAA_CRA and setting INTREQ bit 3.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies a location in the code to d1, then copies a location in the code to a fixed memory address, then copies d1 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_cmp_beq_bcc_clr_add_rts`: Short code fragment that copies a location in the code to d1, then compares d1 with a location in the code, then branches if the last result was zero, then compares d0 with a location in the code, then branches if the carry flag is clear, then clears a fixed memory address, then copies a location in the code to d1, then adds d1 to d1, then copies a location in the code to a fixed memory address, then returns.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 2304 to the memory at an offset from a5, then clears the memory at an offset from a5 (2 times in a row), then copies a location in the code to the memory at an offset from a5, then copies 51224 to the memory at an offset from a5, then returns.
- `copy_color_palette_entries`: Copies 8 consecutive longwords from the source buffer in a0 into three destinations: the COLOR00-BK color register block starting at offset 0, the COLOR16-BGCOLL block starting at offset 32, and a table beginning at a PC-relative address.
- `frag_move_st_rts`: Short code fragment that copies a0 to a fixed memory address, then copies d0 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `initialize_dispatch_table_pointers`: Writes the constant value 32800 to a global word variable, then fills six consecutive longword entries in a table at a PC-relative address with hardcoded code addresses pointing to different memory locations within the same segment.
- `frag_move_lea_moveq_dbra_rts`: Short code fragment that copies 32 to a fixed memory address, then loads the address of a location in the code into a0, then loads 5 into d7, then copies 93468 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `run_level_sequence_loop`: Initializes level state by clearing 24 words starting at an offset from a global base, loading scene data for index zero, resetting a level counter, a score accumulator, and several countdown timers to eight, two, one, and five respectively.
- `set_background_color_registers`: Calls two subroutines, then tests a global byte flag; if nonzero it reads a global word and checks bit 1 to select between two color pairs, writing one pair to the background color registers at offset 38 of the custom chip register block and another pair to the color registers at offsets 54 and 56.
- `invoke_object_method_chain`: Loads a pointer from a global table and iterates through a linked structure: for each non-null object it calls the function pointer stored at offset 14 of the object, then follows the pointer at offset 26 to the next object.
- `update_object_state`: Dispatches through a jump table indexed by a type byte at offset 13 of the object in a0, calls another routine, then conditionally processes collision or state changes.
- `toggle_flag_or_reset_scene`: If the input byte in d1 is not 1, it toggles bit 6 of the byte at a0 and returns; otherwise it clears bytes 8 through 11 of the structure in a0, iterates over a descriptor table in a6 calling two sub-routines per entry, sets several global variables to fixed values, and initializes fields of a global object including setting bit 3 of its first byte.
- `reset_scene_and_configure_state`: Clears a longword at offset 8 of the structure in a0, calls a sub-routine, then loops over a descriptor table in a6 calling two sub-routines per entry while handling negative word values by rewinding the pointer.
- `frag_tst_bmi_bsr_movea_move_lea_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then calls another routine, then copies a fixed memory address to a0, then copies 4 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `check_object_coordinate_bounds`: Tests a global flag byte and returns zero if it is clear; otherwise compares the word at offset 4 of the structure in a0 against 384 and the signed word at offset 2 against -64 and 200.
- `frag_bchg_rts`: Short code fragment that flips bit 6 of the memory at a0, then returns.
- `frag_bsr_bne_move_rts_clr_btst`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then returns, then clears the memory at an offset from a0, then tests bit 3 of the memory at a0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 3 of the memory at a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to the memory at an offset from a0, then returns.
- `update_shadow_dancer_state`: Processes an object's state machine by reading direction flags from a global input variable, setting velocity at offsets 8 and 10, animation frame at offset 13, and sprite flags in the object structure pointed to by a0.
- `frag_move_add_bgt_bchg_lea_bra_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a0, then branches if the comparison was greater, then copies 32 to the memory at an offset from a0, then flips bit 4 of the memory at a0, then loads the address of a location in the code into a1, then jumps to another point in the code, then returns.
- `update_object_state_machine`: Checks a global mode variable against 4 and branches accordingly.
- `handle_shadow_dancer_state`: Processes an object's state by reading input flags from a global variable, setting animation frame at offset 13, adjusting velocity at offsets 8 and 10, toggling direction bit 4, spawning effects via a free-slot allocator, and checking vertical bounds (48 to 332) before clearing the jump flag and resetting velocity.
- `update_object_state_flags`: Retrieves an object pointer, then tests bit 7 of a global variable to decide whether to set a pending flag and call a transfer routine or clear the flag.
- `update_object_state_variant`: Retrieves an object pointer and tests bit 7 of a global variable similarly to R1 but passes d3=8 instead of 0.
- `update_object_state_machine_2`: Updates an object's state machine by reading flags from a global variable at offset 1954 and the object's own flag byte at offset 1.
- `update_object_state_flags_2`: Calls another routine, stores 8 at offset 8 of the object in a0, then tests bit 5 of byte 1 to branch.
- `copy_and_lookup_attributes`: Loads a pointer from a global variable into a2, copies a byte from offset 0 of the source to offset 0 of the destination in a0, copies a longword from offset 2 to offset 2, then reads the word at offset 6.
- `transfer_object_to_free_slot`: Scans up to 4 entries in a global pointer table for one whose flags byte has bit 0 clear.
- `process_object_direction_flags`: Tests bit 0 of the byte at offset 0 of the object in a0, exiting if set.
- `spawn_object_from_source`: Checks that a global mode variable equals 1 and that the word at offset 10 of the source object in a0 is non-negative.
- `frag_btst_bne_beq_bsr_rts_bset`: Short code fragment that tests bit 0 of the memory at a0, then branches if the last result was not zero, then tests bit 3 of the memory at a0, then branches if the last result was zero, then calls another routine, then returns, then sets bit 0 of the memory at a0, then returns.
- `check_object_type_and_respond`: Loads a global object pointer into a1 and compares the byte at offset 13 against constants 40, 44, 48, and 28, branching to an exit if any match.
- `check_object_type_and_transform`: Loads a global object pointer into a1 and compares byte 13 of that object against four type constants (40, 44, 32, 28), exiting on any match.
- `handle_close_object_interaction`: Compares byte 13 of the object in a1 against constants 40 and 44, exiting on match.
- `frag_movea_moveq_bsr_lea_exg_move_rts`: Short code fragment that copies a0 to a3, then loads 4 into d0, then calls another routine, then loads the address of a location in the code into a1, then calls another routine, then exchanges a3 and a0, then copies the memory at an offset from a0 to the memory at an offset from a3, then copies the memory at a0 to the memory at a3, then copies 98336 to the memory at an offset from a3, then returns.
- `frag_tst_beq_bsr_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `process_object_flags_and_collide`: Clears bit 7 of the byte at offset 1 of the object in a0, exiting if it was already clear.
- `check_rectangle_overlap_bounds`: Computes a horizontal distance by adding 16 to the word at offset 4 of the structure in a1 and subtracting d0; if the result is non-negative it compares against d2, otherwise it negates and compares against 32.
- `initialize_object_and_dispatch`: Sets bit 3 of a status byte, then branches on whether it is clear.
- `frag_andi_rts`: Short code fragment that masks the memory at an offset from a0 with 32767, then returns.
- `frag_divs_ori_bsr_bra`: Short code fragment that divides d3 by the memory just below a0 (moving a0 down) (signed), then merges 224 into d1, then merges 122 into d1, then merges 126 into d1, then merges 182 into d1, then merges 198 into d1, then merges 142 into d1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `test_object_flags_and_process`: XORs the flag bytes of two objects pointed to by a0 and a1, tests bit 4, and branches away if set; otherwise it calls four subroutines in sequence, decrements a counter in d7, and branches based on whether the counter reaches zero or the last subroutine returned zero.
- `initialize_object_state`: Calls two subroutines and branches on the result; if the first call returns zero it exits early.
- `frag_move_bra`: Short code fragment that copies 65504 to the memory at an offset from a0, then copies 65440 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_tst_beq_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_move_tst_bne_movea_bra`: Short code fragment that copies 1 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a5 to a4, then jumps to another point in the code.
- `frag_movea_moveq_bsr_move_bne_bra`: Short code fragment that copies the memory at an offset from a5 to a4, then copies a0 to a3, then loads 4 into d0, then calls another routine, then copies the memory at an offset from a3 to the memory at an offset from a0 (2 times in a row), then branches if the last result was not zero, then copies 65472 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_movea_bsr_exg_rts`: Short code fragment that copies 64 to the memory at an offset from a0, then copies a4 to a1, then calls another routine, then copies the memory at a3 to the memory at a0, then exchanges a0 and a3, then copies 65408 to the memory at an offset from a3, then copies 98960 to the memory at an offset from a3, then returns.
- `frag_tst_bne_bsr_beq_move_lea_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (2 times in a row), then branches if the last result was zero, then copies 99030 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_ori`: Short code fragment that merges 166 into d4, then merges 167 into d4, then merges 168 into d4, then merges 169 into d0, then merges 166 into d4, then merges 167 into d4, then merges 168 into d4, then merges 169 into d0.
- `frag_tst_bne_addq_beq_movea_bsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 4 to the memory at an offset from a0, then branches if the last result was zero, then copies a fixed memory address to a1, then calls another routine, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `process_object_state_dispatch`: If the state byte at offset 13 of the object in a0 is not 16, it zeroes velocity fields and sets the state to 16 with a timer from a global value.
- `frag_addq_bset_bra`: Short code fragment that adds 4 to a7, then sets bit 5 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_clr_movea_bra`: Short code fragment that adds 4 to a7, then clears the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_addq_bset_move_movea_bra`: Short code fragment that adds 4 to a7, then sets bit 5 of the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_addq_clr_tst_bne_lea_bra`: Short code fragment that adds 4 to a7, then clears the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies 24 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `process_object_pair_flags`: XORs the flag bytes of two objects in a0 and a1, tests bit 4, and if set calls three subroutines before branching based on the result.
- `frag_bsr_bmi_rts`: Short code fragment that calls another routine (2 times in a row), then branches if the last result was negative, then returns.
- `frag_bsr_bclr_bra`: Short code fragment that calls another routine, then clears bit 3 of the memory at a0, then jumps to another point in the code.
- `process_object_collision_response`: XORs the flags bytes of two objects in a0 and a1 and tests bit 4; if clear it clears byte 13 of the object in a0 and loads a pointer from offset 2 of a5 to call another routine.
- `process_object_collision_response_2`: Tests bit 4 of the XOR of the flag bytes at offset 0 of two objects; if set, it sets byte 13 of the first object to 4 and loads a pointer from an offset in a5.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a5 to a1, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies 8 to the memory at an offset from a0, then jumps to another point in the code, then copies 4 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `process_object_collision_response_3`: Tests bit 4 of the XOR of the flag bytes at offset 0 of two objects; if set it jumps away, otherwise it calls three subroutines and decrements a counter in d7.
- `frag_bsr_bne_rts`: Short code fragment that calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then returns.
- `frag_clr_move_cmpi_bne_addi_movea_bra`: Short code fragment that clears the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 99280, then branches if the last result was not zero, then adds 13 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `dispatch_object_state_handler`: If the state byte at offset 13 of the object in a0 equals 12, it dispatches through a jump table indexed by that byte, then calls three subroutines and sets or clears bit 15 of the word at offset 6 based on the byte at offset 12.
- `increment_value_and_clamp`: Checks if a signed word at offset 8 of the structure in a0 is non-negative, setting bit 4 of the first byte and writing 4 to offset 13 if so.
- `frag_move_movea_bra_2`: Short code fragment that copies 24 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `check_collision_and_transform_object`: XORs the type bytes of two objects in a0 and a1, tests bit 4 to branch between two paths, calls several sub-routines for collision checks, decrements a counter in d7, and on exhaustion sets byte 13 of the object in a0 to 4.
- `evaluate_object_state_transitions`: Evaluates the state of an object pointed to by a0 by checking bit 5 at offset 1, comparing type bytes with another object, and calling several sub-routines for collision or proximity checks.
- `check_collision_and_reset_object`: XORs type bytes of two objects in a0 and a1, tests bit 4 to select a branch, calls sub-routines for collision processing, then clears the long word at offset 8 of the object in a0 and sets byte 13 to 8.
- `check_collision_and_clear_type`: XORs type bytes of two objects in a0 and a1, tests bit 4 to branch, calls several sub-routines including one that decrements d7 by 2, then checks bit 3 at offset 0 of the object in a0 and returns if set.
- `initialize_object_from_source`: Copies properties from a source object structure in a3 to a newly allocated destination object, adjusts the horizontal coordinate at offset 4 by a signed value from a global word and sets the vertical speed at offset 10 to plus or minus 32 depending on the direction byte at offset 12.
- `frag_move_cmp_bcc_moveq_bra_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with 400, then branches if the carry flag is clear, then copies the memory at an offset from a0 to d0, then compares d0 with 192, then branches if the carry flag is clear, then loads 2 into d0, then jumps to another point in the code, then returns.
- `frag_movea_cmpi_beq_move_bra`: Short code fragment that copies the memory at an offset from a0 to a3, then compares the memory at an offset from a3 with 8, then branches if the last result was zero, then copies an address to the memory at an offset from a0, then jumps to another point in the code.
- `update_object_timer_and_release`: Reads the word at offset 4 of the object in a0, subtracts 28, and if the result is below 336 checks bits 5 and 6 of the byte at offset 1; when set it negates the speed at offset 10, computes a countdown value from 56 minus the byte at offset 44 into that byte, clears the status byte at offset 1, and increments the counter.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares the memory at an offset from a0 with 56, then branches if the last result was not zero, then copies 1 to the memory at an offset from a3, then jumps to another point in the code.
- `check_object_flags_and_release`: Loads a global object pointer into a1, XORs its first byte with the first byte of the object in a0, and tests bit 4; if clear it calls a collision routine.
- `check_object_timer_and_release`: Loads a global object pointer into a1, XORs its first byte with the first byte of the object in a0, and tests bit 4; if clear it calls a collision routine.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `process_object_transition`: Copies position and type data from a global object pointer into the current object when a threshold is met and a flag bit is set, then dispatches through a jump table indexed by offset 13.
- `initialize_structure_fields`: Sets a byte at offset 13 of the structure in a3 to 20, calls another routine with d0 set to 7, then writes word values 47 and -112 at offsets 6 and 8.
- `update_enemy_state_dispatch`: Checks bit 4 of d3 to decide whether to query another routine for a new object type or load a global pointer into a3, then compares horizontal positions between two objects to set a threshold value in d4.
- `update_object_velocity_animation`: Updates an object's velocity by adding a delta value to its horizontal speed at offset 4, clamping it between -8 and 7, then selects animation frame data from a table based on the object's flags and state byte at offset 44, writing the result into offsets 6 and 8-11 of the structure in a0.
- `frag_bpl_move_bclr_bra`: Short code fragment that branches if the last result was not negative, then copies 65488 to the memory at an offset from a0, then clears bit 4 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_bmi_move_bclr_bra`: Short code fragment that branches if the last result was negative, then copies 48 to the memory at an offset from a0, then clears bit 4 of the memory at an offset from a0, then jumps to another point in the code.
- `process_object_transition_and_animation`: Subtracts d4 from d0 and branches based on whether the result is less than or equal to zero or greater than or equal to 8, copying a word from offset 4 of a3 into offset 4 of a0 or setting velocity at offset 10.
- `update_projectile_state_machine`: Updates a projectile object's state machine: if a global mode equals 4, sets offset 40 to 1 and returns when the sign flag at offset 2 is negative; otherwise increments a counter at offset 8 by 18 clamped to 112, toggles bit 4 of the flags byte at offset 0, calls a state-update routine, and on transition copies animation data from offset 18 into offset 13 or loads a pointer table and tail-calls a spawn routine.
- `frag_move_add_bgt_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a0, then branches if the comparison was greater, then jumps to another point in the code (2 times in a row).
- `update_object_state_machine_3`: Processes an object's state machine by reading flag bits at offset 1 of the structure in a0 to select among multiple branches: it sets velocity fields, decrements and reloads timers from animation tables, performs collision checks via two subroutine calls, or transitions to a new state.
- `frag_movea_cmpi_bne_addq_bra`: Short code fragment that copies the memory at an offset from a0 to a1, then compares the memory at an offset from a1 with 24, then branches if the last result was not zero, then adds 4 to a7, then jumps to another point in the code.
- `frag_bsr_bne_rts_move_clr_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then returns, then copies 38 to the memory at an offset from a0, then clears the memory at an offset from a0, then clears a fixed memory address, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_distance_threshold`: Computes the difference between a word at offset 4 of a global structure and a word at offset 4 of the structure in a0, negating it when negative.
- `frag_bsr_tst_beq_subq_bra`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then subtracts 3 from the memory at an offset from a0, then calls another routine, then jumps to another point in the code.
- `frag_moveq_move_movea_jmp`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `update_sprite_state_and_loop`: Calls another routine, then conditionally decrements a byte at offset 46 of the structure in a0 and sets bytes at offsets 13 and 18 to specific values when it reaches zero, clears offset 45.
- `frag_bsr_bne_addq_move_andi_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then adds 8 to the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then masks d0 with 127, then branches if the last result was not zero, then copies 8 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_subq_bra`: Short code fragment that copies 12 to the memory at an offset from a0, then clears the memory at an offset from a0, then subtracts 8 from the memory at an offset from a0, then jumps to another point in the code.
- `spawn_object_with_transform`: Reads bits 6-7 of the byte at offset 46 in a0, looks up a value from a small table, and stores it at offset 45.
- `frag_move_movea_bra_3`: Short code fragment that copies an address to the memory at an offset from a0, then copies a3 to a0, then jumps to another point in the code.
- `frag_bsr_bclr_bne_rts`: Short code fragment that calls another routine, then clears bit 7 of the memory at an offset from a0, then calls another routine, then branches if the last result was not zero, then returns.
- `frag_subq_move_addq_clr_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies 12 to the memory at an offset from a0, then adds 8 to the memory at an offset from a0, then clears the memory at an offset from a0, then loads 255 into d0, then returns.
- `frag_lea_moveq_move_movea_btst_beq_bset`: Short code fragment that loads the address of a location in the code into a5, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies an indexed entry from a5 to a5, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then sets bit 6 of the memory at a5, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 6 of the memory at a5, then jumps to another point in the code.
- `frag_ori_moveq_move_movea_jmp`: Short code fragment that merges an address into the memory at a6 (advancing a6), then merges an address into the top of the stack, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `frag_ori_lea_bsr_addi_bra`: Short code fragment that merges 194 into d1, then merges 216 into d1, then merges 6 into d1, then merges 38 into d1, then merges 242 into d1, then loads the address of a location in the code into a6, then calls another routine, then adds 160 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_addq_beq_subq_bra`: Short code fragment that adds 4 to the memory at an offset from a0, then branches if the last result was zero, then subtracts 2 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_beq_addq_bra`: Short code fragment that adds 16 to the memory at an offset from a0, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 16 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_beq_bra`: Short code fragment that adds 16 to the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `loop_subroutine_and_adjust_position`: Loads a count from offset 44 of the structure in a0 and loops calling another routine that many times using dbra.
- `frag_addq_bne_move_bra`: Short code fragment that adds 2 to the memory at an offset from a0, then branches if the last result was not zero, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_cmpi_bne_bra`: Short code fragment that loads the address of a location in the code into a5, then compares the memory at an offset from a0 with 12, then branches if the last result was not zero, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_bsr_movea_moveq_beq_subq_bra`: Short code fragment that calls another routine, then copies a location in the code to a1, then loads 64 into d0, then calls another routine (2 times in a row), then branches if the last result was zero, then subtracts 4 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_moveq_move_movea_jmp_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a1 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `loop_set_type_and_call_handler`: Contains a conditional branch at entry.
- `frag_move_rts_4`: Short code fragment that copies 8 to the memory at an offset from a1, then returns.
- `frag_move_add_rts`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a0, then adds the memory at an offset from a1 to d0, then adds the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_move_tst_beq_sub_bgt_clr_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts d1 from d0, then branches if the comparison was greater, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_add_cmp_blt_move_rts`: Short code fragment that adds d1 to d0, then compares d0 with 72, then branches if the comparison was less, then copies 1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then returns.
- `copy_and_flag_object`: Allocates a new object slot using type 4, copies a longword from offset 2 of the source in a0 to offset 2 of the new object, loads a longword from the pointer in a6 into offset 8 and a word into offset 56, stores a behavior pointer at offset 14, then sets bits 0 and 2 of the status byte.
- `update_object_position`: Allocates a new object slot using type 4, copies a longword from offset 2 of the source in a0 to offset 2 of the new object, then adds two successive words read from the pointer in a6 to offsets 2 and 4 of the destination respectively.
- `decrement_timer_and_branch`: Decrements a byte at offset 47 of the object in a0 by 3, then branches unconditionally to another routine.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a location in the code to a6, then calls the routine whose address is in a6, then jumps to another point in the code.
- `frag_ori_addq_cmpi_bge_rts`: Short code fragment that merges 238 into d1, then merges 4 into d1, then merges 46 into d1, then merges 206 into d1, then merges 6 into d1, then merges 128 into d1, then adds 2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 336, then branches if the comparison was greater or equal, then returns.
- `frag_move_rts_5`: Short code fragment that copies 4 to the memory at an offset from a0, then returns.
- `frag_cmpi_beq_blt_subq_bra`: Short code fragment that compares the memory at an offset from a0 with 336, then branches if the last result was zero, then branches if the comparison was less, then subtracts 2 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_subq_bmi_rts`: Short code fragment that adds 2 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then returns.
- `frag_move_lea_bra`: Short code fragment that copies 8 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_beq_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `spawn_object_with_sound`: Sets the byte at offset 13 in a0 to 20, allocates a new object slot using type 0, copies position data from the source, and if the byte at offset 18 is nonzero subtracts 24 from the y-position, sets a behavior pointer, sets bit 2 of the status byte, writes -64 as a word at offset 10, then jumps to another routine that configures audio hardware registers and plays a sound effect.
- `frag_tst_beq_bsr_bne_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine (2 times in a row), then branches if the last result was not zero, then returns.
- `frag_bclr_move_not_beq_bra`: Short code fragment that clears bit 6 of the memory at a0, then copies 4 to the memory at an offset from a0, then inverts the memory at an offset from a0, then branches if the last result was zero, then copies 87 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_lea_bra_2`: Short code fragment that copies 39 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `advance_object_and_check_state`: Stores 12 at offset 13 of the object in a0, loads a table address into a1, calls another routine, then increments the word at offset 4 by 4 and decrements the byte at offset 47 by 1.
- `frag_moveq_bsr_move_lea_bra`: Short code fragment that loads 7 into d0, then calls another routine, then copies 16 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_bsr_addq_cmpi_bge_rts`: Short code fragment that calls another routine, then adds 4 to the memory at an offset from a0, then compares the memory at an offset from a0 with 250, then branches if the comparison was greater or equal, then returns.
- `frag_move_rts_6`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_bsr_movea_moveq_move_jmp`: Short code fragment that calls another routine, then copies a location in the code to a1, then loads 0 into d0, then copies the memory at an offset from a1 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `adjust_object_position_and_copy`: Clears bit 0 of the byte at offset 0 of the object in a0, increments the byte at offset 44 by 2, and clamps it to 46 if it exceeds 45.
- `frag_move_addq_bpl_clr_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then copies the memory at an offset from a0 to a fixed memory address, then adds 1 to a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then calls another routine, then copies the top of the stack to a0, then returns.
- `adjust_position_and_call_subroutine`: Loads a count from offset 44 of the structure in a0 into d7, adjusts position fields at offsets 56 and 20 by subtracting coordinate differences derived from offset 52, saves a long at offset 14 on the stack, calls another routine, then restores the saved value and copies offset 2 to offset 52.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d7, then returns.
- `frag_movea_move_bclr_beq_bra`: Short code fragment that copies the memory at a6 (advancing a6) to a1, then copies the memory at a5 (advancing a5) to d0, then clears bit 13 of d0, then branches if the last result was zero, then copies an address to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bclr_beq_bset_bra`: Short code fragment that copies an address to the memory at an offset from a1, then clears bit 14 of d0, then branches if the last result was zero, then sets bit 0 of the memory at a1, then jumps to another point in the code.
- `frag_bclr_move_add_rts`: Short code fragment that clears bit 0 of the memory at a1, then copies d0 to the memory at an offset from a1, then copies the memory at a5 (advancing a5) to d0, then adds d5 to d0, then copies d0 to the memory at an offset from a1, then copies the memory at a5 (advancing a5) to d0, then adds d6 to d0, then copies d0 to the memory at an offset from a1, then returns.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine (2 times in a row), then clears the memory at an offset from a0, then returns.
- `frag_bsr_clr_beq_movea_bset_rts`: Short code fragment that calls another routine (2 times in a row), then clears the memory at an offset from a0, then calls another routine, then branches if the last result was zero, then copies a fixed memory address to a4, then sets bit 7 of the memory at an offset from a4, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (nop, nop) and then falls through into the code that follows, with no return of its own.
- `frag_lea_bra_4`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `update_object_and_dispatch_behavior`: Checks a global variable against another global; if they match, compares the word at offset 4 of the object in a0 against 384 and tests bit 1 of the byte at offset 1, releasing the object to the free list on failure.
- `frag_andi_rts_2`: Short code fragment that masks the memory at an offset from a0 with 32767, then returns.
- `frag_ori_bra`: Short code fragment that merges 24 into d1, then merges 160 into d1, then merges 216 into d1, then merges 126 into d1, then merges 0 into d1, then merges 10 into d1, then merges 42 into d1, then merges 218 into d1, then jumps to another point in the code.
- `frag_move_movea_bra_4`: Short code fragment that copies 65408 to the memory at an offset from a0, then copies 4 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `compare_long_and_adjust_word`: Compares a long at offset 14 of the structure in a0 against two constants, branching away on either match.
- `frag_subi_move_movea_bra`: Short code fragment that subtracts 16 from the memory at an offset from a0, then copies 8 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_move_tst_bne_bra`: Short code fragment that copies 65408 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 48 to the memory at an offset from a0, then jumps to another point in the code.
- `set_word_and_check_global_flags`: Sets a word at offset 10 of the structure in a0 to -48, then loads a global pointer into a1 and tests bytes at offsets 47 of that structure and at a separate global address.
- `frag_move_movea_bra_5`: Short code fragment that copies 12 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_tst_beq_rts_3`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_movea_bsr_bra`: Short code fragment that copies a fixed memory address to a3, then calls another routine, then jumps to another point in the code.
- `process_shadow_dancer_entity`: Clears a word at offset 8 of the object in a0, then checks bit 5 of its flags byte at offset 1; if set, it compares direction bits between two objects via XOR and branches accordingly.
- `frag_bsr_bne_beq_subq_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then subtracts 1 from d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 3 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq_rts`: Short code fragment that tests bit 3 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then subtracts 4 from the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_not_neg_rts`: Short code fragment that inverts the memory at an offset from a0, then negates the memory at an offset from a0, then returns.
- `frag_move_eor_btst_bne_bsr_tst_bra`: Short code fragment that copies the memory at a1 to d0, then copies the memory at a0 to d1, then exclusive-ors d1 into d0, then tests bit 4 of d0, then branches if the last result was not zero, then calls another routine, then tests the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_subq_beq_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then calls another routine, then subtracts 2 from d7, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then returns.
- `check_pair_flags_and_collide`: XORs the flag bytes of two objects in a0 and a1, tests bit 4, and branches away if set.
- `frag_bsr_bne_subq_beq_move_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then calls another routine, then subtracts 2 from d7, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then returns.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a0, then copies 24 to the memory at an offset from a0, then returns.
- `process_pair_flags_and_transform`: XORs the flag bytes of two objects in a0 and a1, tests bit 4, and branches away if set.
- `copy_and_scale_position`: Allocates a new object slot using type 4, copies a longword from offset 2 of the source in a0 to offset 2 of the destination, stores a behavior pointer at offset 14, then reads the word at offset 10 of the source, arithmetic-shifts it right by 2, and adds the result to the word at offset 4 of the destination.
- `frag_tst_beq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `dispatch_object_update_handler`: Calls a bounds-checking routine on a global address; if the result is nonzero it branches away.
- `frag_andi_rts_3`: Short code fragment that masks the memory at an offset from a0 with 32767, then returns.
- `frag_st_movea_not_neg_rts`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies a fixed memory address to a1, then inverts the memory at an offset from a1, then negates the memory at an offset from a1, then returns.
- `frag_tst_bne_addi_move_lea_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then adds 16 to the memory at an offset from a0, then copies 12 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_lea_bra_3`: Short code fragment that copies 4 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_bne_move_addi_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies 16 to the memory at an offset from a0, then copies 4 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then adds 16 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subi_bra`: Short code fragment that subtracts 16 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `compare_bytes_and_distances`: Reads bytes from the addresses in a0 and a1, XORs them, and tests bit 4; if set it returns.
- `frag_bsr_move_clr_lea_bra`: Short code fragment that calls another routine, then copies 8 to the memory at an offset from a0, then clears the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_beq_bsr_bne_subq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then subtracts 1 from d7, then branches if the last result was zero, then jumps to another point in the code.
- `frag_subi_bsr_addi_beq_movea_tst_bne_rt`: Short code fragment that subtracts 16 from the memory at an offset from a0, then calls another routine, then adds 16 to the memory at an offset from a0, then calls another routine, then branches if the last result was zero, then copies a fixed memory address to a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then returns.
- `process_game_state_byte`: Compares a global byte against 25 and returns if not equal.
- `reset_scene_and_spawn_object`: Sets bit 0 on four objects from a pointer table, toggles bit 6 on three global blitter control structures while calling sprite-list update and object initialization routines twice (once with each state), then clears bit 6 and re-runs the same sequence.
- `store_descriptor_and_branch`: Loads a global base pointer into a0, stores a word from the structure pointed to by a6 into offset 6 of that object, then branches based on whether the stored word was zero.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `process_sprite_frame_data`: Checks a global flag and compares it to the character '@'; if both conditions hold, it clears the flag, stores 44 at offset 13 in a0, zeroes the words at offsets 6 and 40 of the structure, then decrements a global counter by 1 and calls another routine if that counter was nonzero.
- `frag_rol_ori`: Short code fragment that rotates d4 left by d5, then merges 170 into d1, then merges 59 into d1, then merges 238 into d1, then merges 61 into d1, then merges 122 into d1.
- `frag_lea_movea_bra`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_lea_movea_bra_2`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `load_sprite_pair_data`: Loads a data descriptor into a5 from a local table, loads a global pointer into a1 offset by 32, loads a second descriptor into a6, saves registers a5-a6 on the stack, calls a byte-processing routine, restores them, then repeats with a different global base pointer also offset by 32 and tail-calls the same processing routine.
- `load_sprite_pair_data_alt`: Loads a data descriptor into a5 from a local table, loads a global pointer into a1 offset by 24, loads a second descriptor into a6, calls a byte-processing routine, then reloads the same descriptor into a5 with a different global base pointer also offset by 24 and a different second descriptor in a6, and tail-calls the processing routine.
- `clear_memory_blocks`: Calls a byte-processing routine twice using two different global pointers each offset by 24 with a shared descriptor.
- `dispatch_bitmask_by_index`: Reads a word index from a global variable, doubles it, and uses it to look up a signed offset in a jump table.
- `calculate_and_initialize_game_data`: Reads a byte from a global variable, multiplies by 10000, adds the result to a global accumulator, and stores it.
- `or_immediates_to_d0_d1`: Decrements the long pointer in a1 by four bytes, then applies a sequence of immediate OR operations to d0 and d1 using constants 8, 167 (decimal), 172 (decimal), 181 (decimal), and 32 (decimal) in alternating pairs.
- `frag_ori_2`: Short code fragment that merges 218 into d1, then merges 24 into d0, then merges 222 into d1, then merges 24 into d0, then merges 62 into d1, then merges 24 into d0.
- `frag_lea_movea_bra_3`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `process_two_descriptor_tables`: Loads a data descriptor table and a destination pointer offset by 15368 bytes into a large structure, selects a handler routine, and calls the shared processing routine.
- `frag_bsr_moveq_lea_movea_move_bra`: Short code fragment that calls another routine, then loads 0 into d0, then calls another routine, then loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a6, then calls another routine, then copies 150 to d0, then jumps to another point in the code.
- `process_data_blocks_with_input_check`: Copies a byte from a global variable into a local buffer, stores 9 as a counter, calls another routine, then loops 6 times processing table entries via dbra.
- `frag_move`: Short code fragment that copies 3 to a fixed memory address, then copies 0 to a fixed memory address (3 times in a row).
- `cascade_timers_and_update_state`: Decrements four cascading byte counters in global variables; when each reaches negative it reloads with a preset value (50, 9, 5) and decrements the next.
- `initialize_and_process_six_bytes`: Calls a setup subroutine with a value from a global variable, stores 6 as a count byte in a descriptor table, loads a destination pointer offset by 6 into another structure, tests bit 1 of a global flags word to choose between two handler routines, and tail-calls the shared processing routine.
- `frag_lea_bsr_moveq_bra`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_lea_bsr_moveq_bra_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads 8 into d0, then jumps to another point in the code.
- `conditionally_copy_sprite_frames`: Initializes d0 to 0 and checks bit 1 of a global word at an absolute address; if clear it exits with d0 as 0.
- `frag_moveq_move_addq_dbra_rts`: Short code fragment that loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 4 to a0, then loops back while counting down d7, then returns.
- `copy_and_or_byte_pairs`: Loops over d7 iterations, reading two bytes from the source buffer in a0 each pass.
- `mask_and_or_byte_planes`: Loops over d7 iterations, reading two bytes from a0.
- `initialize_and_store_byte_pair`: Loops over d7 iterations, reading two bytes from a0.
- `apply_mask_or_all_planes`: Loops over d7 iterations, reading two bytes from a0.
- `frag_move_asl_add_sub_lea_adda_moveq_ad`: Short code fragment that copies d0 to d1, then shifts d0 left by 4, then adds d1 to d1, then subtracts d1 from d0, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 6 into d7, then adds 2 to a1, then returns.
- `mask_or_word_data_planes`: Loops over d7 iterations, reading two words from a0.
- `mask_or_word_cross_planes`: Loops over d7 iterations, reading two words from a0.
- `mask_or_word_combined_plane`: Loops over d7 iterations, reading two words from a0.
- `rotate_then_mask_byte_planes`: Loops over d7 iterations, reading two words from a0 and passing each through another routine that returns a result in d2.
- `frag_move_asl_sub_lea_adda_moveq_addq_r`: Short code fragment that copies d0 to d1, then shifts d0 left by 6, then shifts d1 left by 2, then subtracts d1 from d0, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 14 into d7, then adds 2 to a1, then returns.
- `mask_or_byte_split_planes`: Loops over d7 iterations, reading two bytes from a0.
- `frag_bsr_move_addq_dbra_rts`: Short code fragment that calls another routine, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `apply_bitwise_operations_to_planes`: Loops over iterations controlled by d7, reading two bytes from a source buffer via a0 and passing each through a helper that produces mask values in d2.
- `frag_asl_lea_adda_moveq_addq_rts`: Short code fragment that shifts d0 left by 5, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 15 into d7, then adds 2 to a1, then returns.
- `test_bits_accumulate_mask`: Saves registers d5 through d7 on the stack, then loops eight times testing each bit of d0 against a rotating mask in d5.
- `frag_moveq_roxr_dbra_rts`: Short code fragment that loads 7 into d5, then rotates d0 right through the extend flag by 2, then rotates d2 right through the extend flag by 1, then loops back while counting down d5, then returns.
- `initialize_blt_copper_lists`: Reads 8-byte entries from a table pointed to by a PC-relative address, rotates each pair of words right by a shift amount derived from subtracting a global value from 15, and writes the resulting mask-and-OR pairs into four interleaved sets of BltCon0/BltCon1 register positions within a copper list structure at offset 8 of the base pointed to by a global pointer plus an offset.
- `initialize_structure_fields_2`: Stores a pointer from a0, pointers from a1 and a2, and a word value from d7 into fields at offsets 80, 76, 72, 84, and 88 of the structure in a5, repeating this four times while advancing a1 by 48 bytes each iteration.
- `frag_lea_move_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then copies an address to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_2`: Short code fragment that loads the address of a location in the code into a1, then copies an address to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_3`: Short code fragment that loads the address of a location in the code into a1, then copies 10000 to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_4`: Short code fragment that loads the address of a location in the code into a1, then copies 1000 to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_5`: Short code fragment that loads the address of a location in the code into a1, then copies 100 to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_6`: Short code fragment that loads the address of a location in the code into a1, then copies 10 to d2, then jumps to the address in a2.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a0)+, then returns.
- `frag_moveq_sub_bmi_addq_bra_move_add_jm`: Short code fragment that loads 0 into d1, then subtracts d2 from d0, then branches if the last result was negative, then adds 1 to d1, then jumps to another point in the code, then copies d1 to the memory at a0 (advancing a0), then adds d2 to d0, then jumps to the address in a1.
- `count_and_store_byte`: Counts how many times a value in d0 can be reduced by subtracting d2 before becoming negative, stores the count as a byte through a0, and writes -1 if the count is zero.
- `process_byte_data_loop`: Reads a count byte from memory via a5 into d6, then loops that many times calling another routine while advancing a1 by 1 each iteration.
- `frag_moveq_move_bmi_jsr_movea_rts`: Short code fragment that loads 0 into d0, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was negative, then copies a1 to the stack, then calls the routine whose address is in a6, then copies the top of the stack to a1, then returns.
- `frag_moveq_bsr_addq_cmp_ble_rts`: Short code fragment that loads 0 into d4, then calls another routine, then loads 0 into d0, then calls another routine, then adds 1 to d4, then compares d4 with 39, then branches if the comparison was less or equal, then returns.
- `frag_moveq_bsr_subq_bge_rts`: Short code fragment that loads 39 into d4, then calls another routine, then loads 0 into d0, then calls another routine, then subtracts 1 from d4, then branches if the comparison was greater or equal, then returns.
- `copy_memory_blocks`: Computes source and destination pointers from two global variables adjusted by an offset derived from d4, then copies 200 blocks of four bytes each at offsets 0, 48, 96, and 144 within a 192-byte stride.
- `initialize_data_blocks_loop`: Loops 24 times, each iteration loading a pointer from a table via a4 and calling another routine with that pointer and the current destination address in a1.
- `fill_memory_pattern`: Calculates a source address from a table using d0 shifted left by 4, then copies two consecutive bytes into offsets 0 and 48 of the destination in a1 while filling offsets 60 and 90 with -1.
- `transfer_word_data`: Copies four words from source a0 into four slots at offsets 0, 48, 96, and 144 of the destination in a1, repeating for 20 blocks per outer iteration.
- `frag_movea_lea_bra`: Short code fragment that copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a5, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `update_and_check_value`: Adds 18 to a word at offset 8 of the structure in a0, clamps it to a maximum of 112 if it exceeds that value, then checks whether the result is non-negative and bit 5 of the byte at offset 1 is set.
- `release_object_to_freelist`: Calls a check routine; if it returns zero, stores 2 at offset 40 of the object in a0 and returns.
- `calculate_and_set_flags`: Subtracts a word at offset 4 of the structure in a0 from the same offset in a1, sets a flag byte at offset 12 based on the sign, and stores either 32 or -32 into offset 10 depending on direction.
- `frag_movea_move_sub_bmi_st_bra_clr_rts`: Short code fragment that copies a fixed memory address to a1, then copies the memory at an offset from a1 to d0, then subtracts the memory at an offset from a0 from d0, then branches if the last result was negative, then sets the memory at an offset from a0 to all ones, then jumps to another point in the code, then clears the memory at an offset from a0, then returns.
- `copy_and_transform_object`: Looks up a type value from a table indexed by the word at offset 6 of the source object in a0, then copies the status byte, longword at offset 2, and the looked-up type into a destination object obtained via a helper call.
- `release_object_and_unlink_links`: XORs the status byte at offset 0 of the object in a0 with a global state byte and tests bit 4; if set, it calls two sub-routines and then sets bit 7 of the byte at offset 1 of the structure pointed to by offset 52 of the object.
- `compare_and_modify_flags`: Compares word values at offsets 2 and 4 of two structures in a0 and a1 against thresholds of 64 and 56, then conditionally sets bit 5 in the first byte of one or both structures.
- `set_flag_and_decrement`: Reads bit 15 from a word at offset 6 of a global structure pointed to by a3, then sets or clears the byte at offset 12 of the structure in a0 accordingly.
- `initialize_level_objects`: Allocates several objects via a slot allocator, sets their properties including update function pointers at offset 14, assigns one as the player object by copying data from a level descriptor table indexed by a global counter, and spawns four additional objects in a loop.
- `adjust_game_parameters_and_clamp`: Loads a global object pointer into a0 and reads the word at offset 4.
- `initialize_level_scene_objects`: Initializes the scene by calling setup subroutines, loading a base pointer offset by 24580 bytes, and looping 60 times to process entries with index zero.
- `frag_lea_moveq_bsr_bra`: Short code fragment that loads the address of a location in the code into a7, then loads 25 into d7, then calls another routine (5 times in a row), then jumps to another point in the code.
- `initialize_display_state`: Loads a data table address into a7, clears 26 words at that location via a subroutine, then calls three additional subroutines.
- `frag_moveq_bsr_dbra_rts`: Short code fragment that loads 0 into d0, then calls another routine, then loops back while counting down d7, then returns.
- `update_scroll_and_timer_state`: Tests bit 2 of a global flags variable to conditionally decrement a word at offset 4 of the structure in a0, clamping it to a minimum of 64; then tests bit 3 to increment the same word, clamping it to a maximum of 320.
- `frag_clr_bra_2`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `frag_ori_3`: Short code fragment that merges 149 into d1, then merges 150 into d2, then merges 147 into d2, then merges 145 into d0.
- `dispatch_state_by_type_code`: Loads the address of a global structure into a1 and compares the word at offset 6 of that structure against two type codes (145 and 149).
- `frag_move_bra_4`: Short code fragment that copies 144 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bclr_subi_rts`: Short code fragment that copies 146 to the memory at an offset from a0, then clears bit 0 of the memory at a0, then copies the memory at an offset from a1 to d0, then subtracts 64 from d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_lea_moveq_movea_btst_bne_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a3, then loads 5 into d7, then copies the memory at a3 (advancing a3) to a2, then tests bit 0 of the memory at a2, then branches if the last result was not zero, then loops back while counting down d7, then loads 1 into d7, then returns.
- `copy_fields_and_call_handler`: Clears bit 0 of the byte at (a2), copies a longword from offset 2 of a0 to offset 2 of a2, copies a word from offset 4 of a0 to offset 56 of a2, stores 30 at offset 44 of a2, then swaps a0 and a2 on the stack and calls another routine before restoring a0 and returning with d7 set to zero.
- `frag_btst_bne_subq_bmi_bsr_bra`: Short code fragment that tests bit 0 of the memory at a0, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `frag_bset_rts`: Short code fragment that sets bit 0 of the memory at a0, then returns.
- `iterate_objects_check_bit_zero`: Calls another routine, loads a global pointer into a3, then loops 6 times.
- `frag_addq_bset_move_addi_movea_moveq_bs`: Short code fragment that adds 2 to a7, then sets bit 0 of the memory at a1, then copies 24 to the memory at an offset from a0, then adds 150 to a fixed memory address, then copies the memory at an offset from a5 to a1, then loads 3 into d0, then calls another routine, then jumps to another point in the code.
- `initialize_object_from_template`: Reads a global index, shifts it left by 2, uses it to look up a template pointer from a table, then calls an allocation routine with d0 equal to 4.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `calculate_interpolated_value`: Reads a byte at offset 44 of the structure in a0, doubles it to index a lookup table, and stores the fetched word into offset 2.
- `cycle_index_and_configure_blitter`: Decrements a global word counter by one and resets it to eleven when it goes negative, then selects a pointer from a small table using bits two and three of another global value.
- `configure_blitter_and_initialize_objects`: Sets Blitter control registers BLTCON0 to 2544, BLTAFWM and BLTALWM to 65535, BLTAMOD to 0, and BLTDMOD to 40 at the custom chip base.
- `initialize_scene_objects_and_blitters`: Stores two pointer arguments into offsets 84 and 80 of a structure in a5 and sets a control word at offset 88 to a fixed value before returning.
- `load_and_transfer_display_data`: Calls a routine to copy 199 blocks of data from a source buffer in a0 to a destination in a1, then processes compressed data at offset 6154 using a decompression routine.
- `frag_lea_movea_bra_4`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a location in the code into a6, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `frag_addq_bsr_move_or_lea_dbra_rts`: Short code fragment that adds 2 to a1, then calls another routine, then copies the memory at a0 (advancing a0) to d0, then merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `frag_addq_bsr_move_lea_dbra_rts`: Short code fragment that adds 2 to a1, then calls another routine, then copies the memory at a0 to the memory at a1, then copies the memory at a0 to the memory at an offset from a1 (2 times in a row), then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `copy_and_modify_pattern_data`: Copies four words from a global source table into a destination buffer in a repeating pattern of stride 192 bytes across 16 rows.
- `frag_lea_mulu_adda_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then multiplies d0 by 12 (unsigned), then adds d0 to a0, then loads 11 into d7, then returns.
- `copy_and_shift_pattern_data`: Copies four words from a global source table (indexed by d0 shifted left by 7) into a destination buffer in a stride-192 pattern across 16 rows.
- `initialize_level_and_sort_table`: Stores a value of 150 into a global variable, calls several sub-routines for initialization, then loops four times loading entries from a table via a4 to set up pointers in a5, a1, and a6 and calling another routine each iteration.
- `execute_nested_wait_loops`: Runs an outer loop of 10 iterations containing an inner loop of 20 iterations.
- `frag_lea_moveq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 1 into d0, then calls another routine (2 times in a row), then returns.
- `copy_and_process_tile_data`: Copies tile data from one memory location to another using a loop, then processes bit flags at specific offsets.
- `initialize_rendering_loop`: Calls another routine, then loads a base address from a global pointer and adds an offset of 9218 bytes.
- `frag_movea_lea_moveq_addq_clr_dbra_rts`: Short code fragment that copies a fixed memory address to a2, then loads the address of the memory at an offset from a2 into a2, then loads 15 into d7, then adds 4 to a2, then clears the memory at a2 (advancing a2), then loops back while counting down d7, then returns.
- `frag_tst_bmi_jmp_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then jumps to another point in the code, then returns.
- `frag_jsr_clr_rts`: Short code fragment that calls another routine, then clears a fixed memory address, then returns.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `decrement_and_reload_timer`: Reads a word at offset 40 of the structure in a0; if zero, it clears bit 3 of the byte at offset 0 and returns.
- `frag_move_bset_rts`: Short code fragment that copies a1 to the memory at an offset from a0 (2 times in a row), then copies the memory at an offset from a1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then sets bit 3 of the memory at a0, then returns.
- `dispatch_object_handler`: Checks if a global state equals 5 and another value is less than 480; if so, returns negative one.
- `process_bit_flags_and_calculate`: Checks a global variable for equality with 4 to select between two main paths.
- `evaluate_collision_conditions`: Computes a remaining distance by multiplying a global value by 4 and subtracting d4.
- `update_position_and_collision`: Updates position coordinates at offsets 2 and 4 of the object structure in a0 by adding velocity values from offsets 8 and 10 (shifted right by 3), then computes a tile-map address using a global base pointer, row stride, and column offset derived from the new position.
- `calculate_height_offset`: Reads a word from offset 6 of the input structure in a0, masks it with 511, and uses the result as an index into a table via a global pointer scaled by 4.
- `perform_collision_check`: XORs bytes from pointers a0 and a1, then tests bit 4 of the result; if set it exits immediately.
- `check_object_collision`: Calculates a byte offset from a value at offset 6 of the structure in a1 by masking with 511 and scaling by 4.
- `validate_object_properties`: Combines two 16-bit globals by shifting each right by 4 bits into a packed 32-bit value stored in a global variable, then iterates over a table of 12-byte object entries pointed to by a global pointer.
- `initialize_spawned_object`: Reads a type byte from offset 10 of the source structure in a4 and tests bit 6 to select an initialization code.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.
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
- `process_object_state_transition`: XORs the status byte at offset 0 of the object structure with a global state byte; if bit 4 matches, it decrements a global counter and triggers a transition routine that updates velocity, performs tile collision detection against map data, and sets new behavior flags.
- `frag_bclr_tst_beq_subq_bra`: Short code fragment that clears bit 6 of the memory at a0, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 4 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_jmp`: Short code fragment that adds 1000 to a fixed memory address, then jumps to another point in the code.
- `configure_multiple_objects`: Calls an object initialization routine four times in sequence.
- `frag_move_moveq_lea_bra`: Short code fragment that copies 1632 to a fixed memory address, then loads 9 into d7, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_moveq_jsr_move_dbra_rts`: Short code fragment that loads 4 into d0, then calls another routine, then copies the memory at a6 (advancing a6) to the memory at an offset from a0 (2 times in a row), then copies 92258 to the memory at an offset from a0, then loops back while counting down d7, then returns.
- `frag_lea_bsr_move_rts`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then copies the memory at an offset from a0 to a fixed memory address (3 times in a row), then returns.
- `frag_move_jsr_bsr_bne_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine (2 times in a row), then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `frag_bra_4`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then copies a fixed memory address to the memory at an offset from a0, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_andi_beq_bsr`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then calls another routine, then copies the top of the stack to d0.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_audio_parameters`: Saves registers, then loops 32 times copying audio sample descriptors from a structure at offset 42 of the input in a0 into a global table starting at a PC-relative address.
- `frag_move_clr_rts`: Short code fragment that copies 15 to a fixed memory address, then clears a fixed memory address (4 times in a row), then returns.
- `update_shadow_dancer_state_2`: Updates animation state by reading from a table using index values, storing results in object memory, and performing conditional operations.
- `update_animation_state`: Extracts an animation index from bytes in a5 and compares it to the value at offset 6 of the object in a0.
- `update_animation_frame`: Stores d0 at offset 8 of the structure in a0, looks up a word from a table indexed by that value via a4, and stores it at offset 10.
- `play_audio_channels`: Reads a bitmask from offset 34 of the structure in a6 and writes it to DMACON. Based on bits 0, 1, and 2 being set, it configures AUD0LEN/LCH, AUD1LEN/LCH, and AUD2LEN/LCH registers from successive entries in a global table.

### Shadow Dancer (1991)(U.S. Gold)[cr FLT][f AGA DLT].adf bytes 12800-13824 (code never loaded by a reference run)

- `wait_for_disk_signal`: Tests bit 1 at offset 31 of the structure in a1 and calls another routine if clear, looping until the bit is set.
- `update_io_bits`: Writes d1 to the CIAB parallel register B at hardware address a fixed address, then reads a word from offset -36 of the structure in a6, adds 3 to it, and uses that value as a bit index to clear then set a specific bit in d1, writing each intermediate result back to the same hardware register before returning.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts_3`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
