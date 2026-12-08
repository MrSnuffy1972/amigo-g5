# Game 2890 (BiplaneDuel v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02890). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (226559 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 351 of 351 named (0 author symbols), 351 of 351 described (170 by rule, 130 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4201 of 4201 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 31928 bytes, 66 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8929 of 8929 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 45780 |
| code | 30226 |
| data | 150502 |
| padding | 51 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| bip | 1 | 1731 | 42 |
| game.slave | 1 | 114 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1821 | 99 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1407 | 86 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 180 | 47 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1747 | 1 |
| OSEmu.400 (raw code file, load address unknown) | 1 | 1929 | 66 |

## Cases handled

- BiplaneDuel_v1.0/BiplaneDuel_v1.0.hdf: hard-disk image (AmigaDOS OFS, 224 blocks): its filesystem parses and all 7 files in it are byte-identical to the extracted tree BiplaneDuel_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 15 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 772 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 34 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1747 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- BiplaneDuel_v1.0/BiplaneDuel_v1.0_hdf/BiplaneDuel/OSEmu.400: raw code file no run loaded verbatim: recovered position-independently (load address unknown)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### bip

- `initialize_graphics`: Initializes graphics memory structures and sets up blitter parameters for DMA operations, configuring memory copying registers and waiting for channel availability before initiating transfers.
- `initialize_game_data`: Initializes game object data structures by copying values from tables, setting up memory layouts, and configuring hardware registers for display and audio.
- `update_audio_parameters`: Updates audio channel parameters based on input conditions and calculates values for sound output.
- `update_acceleration`: Processes velocity components to calculate and apply acceleration changes to position values, updating movement direction and speed based on input parameters and conditional flags.
- `update_velocity`: Processes velocity components and updates position values based on calculated acceleration.
- `check_flag_loop`: Loops through a global table checking for negative values at specific offsets, and returns early if any are found.
- `setup_audio_parameters`: Calculates and configures audio sample parameters including volume, period, and length values.
- `update_position`: Updates the position coordinates of an object based on velocity values and boundary checks, then stores the resulting coordinates back to the object structure.
- `update_orientation_state`: Updates orientation state values based on input conditions and bit operations, then calls two other routines to complete the processing.
- `apply_acceleration`: Applies acceleration calculations to velocity components using multiplication and bit shifting operations.
- `scan_bit_field`: Scans a 32-bit value for the first set bit starting from the most significant bit and performs arithmetic operations based on the result.
- `perform_division`: Executes a sequence of arithmetic operations including multiplication, subtraction, and division.
- `update_biplane_state`: Updates biplane state variables including position and animation frame, then configures audio DMA settings based on the biplane's current configuration.
- `decrement_and_update`: Decrements a counter value at a specific memory location and performs bit clearing operations when the counter reaches zero.
- `update_position_bounds`: Updates object coordinates with boundary checks and performs arithmetic operations on position values before storing the results back to memory.
- `update_biplane_position`: Updates biplane object coordinates with boundary checks and performs arithmetic operations on position values before storing the results back to memory.
- `frag_btst_bne`: Short code fragment that tests bit 5 of d0, then branches if the last result was not zero.
- `frag_addq_ori_st_rts`: Short code fragment that adds 1 to the memory at an offset from a5, then merges 36 into d0, then sets the memory at an offset from a5 to all ones, then returns.
- `frag_btst_bne_2`: Short code fragment that tests bit 13 of d0, then branches if the last result was not zero.
- `frag_addq_ori_bra`: Short code fragment that adds 1 to the memory at an offset from a5, then merges 9216 into d0, then jumps to another point in the code.
- `process_biplane_collision`: Tests collision conditions between two biplanes using bit flags and distance calculations, updates counters based on collision outcomes, and stores updated state information back to both biplane structures.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lsr.l, lsr.l) and then falls through into the code that follows, with no return of its own.
- `calculate_distance`: Calculates the distance between two points using bit shifting and subtraction, then compares the result against a threshold value to determine if they are close enough.
- `setup_dma_and_audio`: Configures DMA channels and audio parameters by setting up various hardware registers, updating global counters, and writing values to specific memory locations.
- `update_biplane_states`: Updates biplane state data including counters, positions, and color registers while managing game object lifecycle, then returns.
- `update_biplane_data`: Updates biplane position and state data from a table, then configures blitter registers for DMA transfer operations based on game timing conditions.
- `setup_blitter_dma`: Configures blitter registers for memory copying operations and waits for DMA channels to become available before setting up the transfer parameters.
- `frag_moveq_lea_move_swap_dbra_movea_rts`: Short code fragment that loads 15 into d0, then loads the address of the memory at an offset from a1 into a1, then copies a1 to d1, then copies the memory at a0 (advancing a0) to d2, then swaps the halves of d2, then copies d2 to the memory just below a1 (moving a1 down), then loops back while counting down d0, then copies d1 to a1, then returns.
- `clear_and_set_bits`: Clears a block of memory and then processes bit patterns from source data to set specific bits in destination memory locations.
- `copy_color_data`: Copies word values from a source table to two destinations, updating color register values and a global variable.
- `process_data_block`: Reads a byte from a buffer and processes it based on its value, either copying data directly or handling negative values with specific arithmetic operations, while updating a counter and checking against a threshold.
- `check_and_store_data`: Reads a bit from a structure, branches if set, compares a value with nine, and stores data at specific offsets in a structure.
- `copy_block_data`: Copies 32 blocks of 5 bytes each from one memory region to another, advancing pointers after each block copy operation.
- `copy_offset_data`: Calculates an offset based on input parameters and copies 2 blocks of 5 bytes each from a source to two destination locations with offset advancement.
- `process_dma_blocks`: Configures and executes multiple DMA transfer operations by calling another routine twice in sequence, then updates memory pointers and loops for six iterations.
- `setup_dma_transfer`: Configures DMA transfer parameters for blitter operations, sets up register values for multiple blitter channels, and waits for channel availability before initiating transfers.
- `frag_movem_move_eor_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d0, then copies a fixed memory address to d1, then exclusive-ors d1 into d0, then copies a fixed memory address to d1, then exclusive-ors d1 into d0, then copies d0 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `update_dma_control`: Decrements a global counter and branches to different code paths based on its value, ultimately configuring DMA control registers and performing memory management operations before returning.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (btst.l, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `initialize_render_loop`: Sets up loop parameters for rendering operations and calls another routine 12 times while incrementing a pointer address.
- `read_joystick_input`: Reads joystick input from a hardware port, processes the input to detect specific button states, and returns a combined state value after polling.
- `process_input_and_dma`: Processes joystick input, updates game state based on input conditions, and configures blitter DMA registers for memory transfers.

### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_game_and_dispatch`: Stores a library base from a0 into a global, calls an initialization function through that base at offset 28, then opens dos.library via exec.OpenLibrary and stores the result.
- `frag_move_bra`: Short code fragment that copies a0 to the memory at a1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d0 to the memory at a1 (advancing a1), then copies a0 to the memory at a1 (advancing a1), then copies d2 to the memory at a1, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies a0 to the memory at a4 (advancing a4), then copies a1 to the memory at a4 (advancing a4), then copies d4 to the memory at a4, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies d6 to the memory at a4 (advancing a4), then copies a2 to the memory at a4 (advancing a4), then copies d4 to the memory at a4, then jumps to another point in the code.
- `frag_move_nop_btst_bne_rts`: Short code fragment that copies a0 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then pauses for one no-operation step, then tests bit 6 of a fixed memory address (2 times in a row), then branches if the last result was not zero, then returns.
- `frag_movem_moveq_move_cmp_beq_dbra_rts`: Short code fragment that saves registers on the stack, then loads 10 into d1, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d1, then restores saved registers from the stack, then copies the memory at a2 to d1, then returns.
- `frag_movem_moveq_move_cmp_beq_dbra_rts_2`: Short code fragment that saves registers on the stack, then loads 2 into d1, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d1, then restores saved registers from the stack, then copies the memory at a2 to d1, then returns.
- `handle_cia_interrupt_request`: Checks bit 3 of the CIA interrupt control register and, if set, reads the CIA serial data register, sets bit 6 of the CIA Control Register A to begin a transfer, then compares the inverted-and-shifted-again data against a constant; if they match it skips the call to another routine and clears bit 6 of the CIA Control Register A.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `scan_string_for_colon_delimiter`: Checks a flag in a global structure accessed through the Exec base, and if nonzero scans a null-terminated string pointed to by a0 for a colon character.
- `frag_movem_movea_move_beq_cmpi_bne_rts`: Short code fragment that saves registers on the stack, then copies a0 to a1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then compares d0 with 58, then branches if the last result was not zero, then restores saved registers from the stack, then returns, then copies a1 to a0, then jumps to another point in the code.
- `frag_moveq_cmpi_bne_rts`: Short code fragment that loads 0 into d0, then compares d1 with an address, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `store_task_reference`: The routine calls another routine through a pointer stored in a global variable and, if a register value is zero or a table entry is negative, stores the register value into a field of the returned structure.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `patch_code_with_jsr_trampolines`: Allocates memory via a helper routine, then writes a series of 6-byte JSR instruction patches (opcode followed by a 24-bit absolute address) at negative offsets from the allocated base pointer, redirecting various code locations to either this routine itself or another shared trampoline.
- `frag_movem_moveq_lea_move_suba_jsr_dbra`: Short code fragment that saves registers on the stack, then loads 7 into d2, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then copies d2 to a fixed memory address, then subtracts a0 from a0, then calls another routine, then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `frag_move_movea_jmp`: Short code fragment that copies a1 to the stack, then copies a location in the code to a1, then copies the memory at an offset from a1 to a1, then copies a1 to a fixed memory address (2 times in a row), then copies the top of the stack to a1, then jumps to the address in a0.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_movea_clr_move_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a1 to a0, then copies the memory at an offset from a0 to a2, then clears the memory at a2, then copies d0 to the memory at an offset from a2, then copies d1 to the memory at an offset from a2, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a1 to a0, then copies the memory at an offset from a0 to a2, then copies 1 to the memory at a2, then copies d0 to the memory at an offset from a2, then copies d1 to the memory at an offset from a2, then restores saved registers from the stack, then returns.
- `frag_move_movea_addq_rts`: Short code fragment that copies a0 to the stack, then copies the memory at an offset from a1 to a0, then adds 6 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `clear_message_struct`: Invokes a helper routine at entry, then clears several fields of the structure in a0 at offsets 12 and 16, conditionally frees memory based on flags at offsets 20 and 8, and calls the helper routine again when those flags were set.
- `frag_move_rts`: Short code fragment that copies a1 to the memory at a0, then copies d0 to the memory at an offset from a0, then copies a0 to d0, then returns.
- `frag_move_asl_adda_clr_rts`: Short code fragment that copies a1 to the memory at an offset from a0, then copies a1 to the memory at a0, then copies d0 to the memory at an offset from a0, then shifts d0 left by 2, then adds d0 to a1, then copies a1 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then returns.
- `frag_movem_move_clr_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 8 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_clr_dbra_rts_4`: Short code fragment that saves registers on the stack, then copies 9 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then copies 36 to the memory at an offset from a0, then returns.
- `frag_add_rts`: Short code fragment that adds d0 to d0 (3 times in a row), then returns.
- `initialize_structure_with_defaults`: Fills a structure pointed to by a1 with default values: stores a pointer at offset 0, clears offsets 4 and 20 through 48, writes the sentinel value of all-ones-bytes at offsets 8, 12, and 16, stores specific bit patterns at offsets 24, 28, 52, 58, and 62, clears a word at offset 56 and a long at offset 66, and sets bytes at offsets 25 and 26 to 1 and 2 respectively.
- `frag_move_rts_3`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_4`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_5`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_6`: Short code fragment that copies d0 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then returns.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_move_clr_rts`: Short code fragment that copies a0 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then returns.
- `blit_bitplane_tile_data`: Iterates over a list of tile indices from a byte array, looks up each tile's source offset and bit-shift parameters from a table, extracts pixel data as a bitmask using shift-and-mask operations, then writes the result into one or more bitplane memory blocks with optional XOR, OR, or AND blending controlled by per-plane mask bytes.
- `initialize_sprite_descriptor_block`: Computes an aligned byte offset from d1 by adding 7, shifting right 3, and masking off the low bit, then stores it along with d2 at offsets 0 and 2 of the structure pointed to by a0.
- `configure_hardware_display_registers`: Links two structures bidirectionally through offset 8, then writes a sequence of values to hardware registers at offsets 142, 144, 146, 148, 256, 258, 264, and 266 by calling a register-write helper.
- `serialize_sprite_substructures`: Calls another routine with the value at offset 8 of the structure in a0, then conditionally calls it again with the value at offset 4 of the substructure pointed to by offset 20.
- `serialize_sprite_list_to_buffer`: Checks that d0 is nonzero, then reads a count from offset 28 of the structure in d0 and iterates over entries pointed to by offset 12.
- `frag_move_addq_subq_bne_movem_rts`: Short code fragment that copies d0 to the memory at a3 (advancing a3), then copies d1 to the memory at a3 (advancing a3), then adds 6 to a0, then subtracts 1 from d2, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_move_rts_7`: Short code fragment that copies d0 to the memory at an offset from a6, then copies d0 to a fixed memory address (2 times in a row), then returns.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6, then copies 19404 to the memory at an offset from a6, then copies the memory at an offset from a1 to the memory at an offset from a6, then returns.
- `frag_lea_move_subq_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_lsl_or_ext_lea_adda_move_rts`: Short code fragment that shifts d1 left by 4, then merges d2 into d1, then shifts d1 left by 4, then merges d3 into d1, then sign-extends d0, then loads the address of a fixed memory address into a1, then adds d0 to a1 (2 times in a row), then copies d1 to the memory at a1, then returns.
- `read_byte_from_table`: Computes an address from a table pointer at offset 4 of a0 scaled by an input value, then returns a byte formed by OR-ing the byte at that address with the next byte shifted left by four bits.
- `frag_move_lsr_andi_rts`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then masks d0 with 511, then returns.
- `test_bitmap_cell_occupancy_bits`: Validates that d0 and d1 are within bounds from the dimensions at offset 0 and 2 of the structure pointed to by offset 4 of a1, then computes a linear pixel index.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `toggle_bitmap_cell_bits_by_mask`: Similar to the occupancy test, it validates coordinates against dimensions from the structure at offset 4 of a1 and computes a pixel index.
- `frag_bclr_addq_cmp_bhi_move_movem_rts`: Short code fragment that clears bit d0 of an indexed entry from a1, then adds 1 to d2, then compares d4 with d2, then branches if the comparison was higher (unsigned), then copies d3 to d0, then restores saved registers from the stack, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_movem_bsr_moveq_move_not_rts`: Short code fragment that saves registers on the stack, then calls another routine, then loads 0 into d0, then loads 0 into d1, then copies 319 to d2, then loads 56 into d3, then inverts d3, then calls another routine, then restores saved registers from the stack, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `iterate_grid_toggling_cells`: Saves x and y coordinates from d0 and d1, then calls another routine to toggle bitmap cell bits.
- `frag_move_addq_cmp_bcc_bra`: Short code fragment that copies d7 to d0, then adds 1 to d1, then compares d1 with d3, then branches if the carry flag is clear, then jumps to another point in the code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bclr_add_lea_move_rts`: Short code fragment that clears bit d0 of the memory at an offset from a6, then adds d0 to d0 (2 times in a row), then loads the address of a location in the code into a0, then copies an address to an indexed entry from a0, then returns.
- `frag_tst_bmi_bset_bne_move_ext_rts`: Short code fragment that tests d0, then branches if the last result was negative, then sets bit d0 of the memory at an offset from a6, then branches if the last result was not zero, then copies d0 to the memory at an offset from a0, then sign-extends d0, then returns.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_cmp_beq_addq_bset_bne_bra`: Short code fragment that compares d0 with the memory at an offset from a6, then branches if the last result was zero, then adds 1 to d0, then sets bit d0 of the memory at an offset from a6, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_moveq_move_lsl_lea_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a1 to d0, then shifts d0 left by 2, then loads the address of a location in the code into a0, then copies a2 to an indexed entry from a0, then copies 32800 to a fixed memory address, then returns.
- `calculate_and_store_values`: Computes several values from the input registers and a pointer derived from offset 10 of the structure in a1, then writes four bytes to consecutive offsets of the resulting buffer.
- `frag_tst_btst_bne_rts`: Short code fragment that tests a fixed memory address (2 times in a row), then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (moveq, not.b) and then falls through into the code that follows, with no return of its own.
- `set_blitter_mask_and_copy`: Computes mask and size values from the input registers and a global variable, writes them to a global variable and to blitter chip registers, then waits for the DMA flag to clear.
- `set_blitter_copy_parameters`: Reads a word at offset 4 of the structure in a1, then computes blitter control words from the input registers and writes them to a global variable used for the blitter registers.
- `allocate_bitmap_planes_conditionally`: Checks that a flags value in d3 is below 256, validates a structure in a0 by comparing byte at offset 5 against d2 and word at offset 6 against 20572, then sets bit 2 of the flags.
- `call_library_vector_690`: Library stub: loads a library base from a global variable and calls the library function at offset minus 690 of that base, returning its result to the caller.
- `allocate_bitmap_planes_with_alignment`: Reads chip configuration bytes from offsets 237 and 236 of the graphics library base to determine bitplane alignment shift, aligns the width in d0 upward to a power-of-two boundary derived from that shift, stores height at offset 2 of the structure in a0, then checks whether chunky-to-planar conversion is available.
- `frag_movea_movem_bsr_moveq_rts`: Short code fragment that copies a3 to a0, then restores saved registers from the stack, then calls another routine, then loads 255 into d0, then returns.
- `allocate_bitmap_with_stride`: Computes a product from d0 and d2, stores it as a word at offset 0 of the structure in a0, stores d2 as a byte at offset 5, then calls a routine via the library at offset 420 of a6 to allocate memory.
- `fill_pointer_table_with_stride`: Decrements a counter in d2 and uses it as a loop bound to store d0 into successive longwords starting at offset 8 of the structure in a3, incrementing d0 by the value in d4 each iteration.
- `prepare_blitter_source_parameters`: Saves registers d2-d3, a2, and a6 on the stack, then reads the layer count from offset 5 of the structure in a0 into d2.
- `frag_movea_move_jsr_dbra_movem_rts_2`: Short code fragment that copies the memory at a2 (advancing a2) to a1, then copies d3 to d0, then calls another routine, then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `configure_blitter_for_aligned_tile_copy`: Aligns the tile-copy width in d4 to a 16-byte boundary by adjusting start offsets, computes blitter mask values from nibble-aligned source and destination positions, writes them along with modulo and control registers to the Amiga custom chip blitter registers, then loops over bitplanes calling a helper routine to set per-plane path pointers and blitter size.
- `configure_blitter_and_copy_tiles_3`: Aligns a tile-copy width to a 16-byte boundary and calls another routine twice to compute blitter masks from nibble offsets, storing the first mask into a global variable.
- `set_up_blitter_for_tile_copy`: Saves multiple registers, computes a blitter mask from d0 and d4 by shifting -1 right and left by nibble-aligned amounts, and pushes the result onto the stack as a 32-bit mask value.
- `configure_blitter_and_copy_tiles`: Computes blitter mask and size values from the input registers and writes them to a global variable and to blitter chip registers, then waits for the DMA flag to clear.
- `frag_move_rts_8`: Short code fragment that copies d0 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then returns.
- `check_fields_and_call_callback`: Checks that the structure in a0 is non-zero and that its fields at offsets 4 and 8 are non-zero, then calls the function pointer obtained from offset 420 of the table in a6.
- `initialize_audio_dispatch_table`: Checks a global variable; if already set it returns immediately, otherwise it allocates memory via another routine and fills a block of dispatch entries below the returned pointer with 68000 jump instructions (opcode 20217) targeting various handler addresses or this same routine.
- `open_audio_device_and_allocate_io`: Checks a global flag and if it is zero, opens an audio device via exec.OpenDevice using a stack-allocated structure, then allocates 65537 bytes of memory via exec.AllocMem.
- `process_audio_event_message`: Reads a type byte at offset 4 of the message in a0; for type 1 it calls a helper, fills a buffer with priority 1024 and width/height from the message, then sends it via PutMsg.
- `init_audio_channel_from_table`: Scans a table of 10 entries of stride 52 for one whose type byte at offset 8 is not yet 5, then initializes it by copying width and height words from a resource structure, storing a callback pointer, and calling an audio allocation function through the library.
- `frag_move_rts_9`: Short code fragment that copies a0 to the memory at an offset from a6, then returns.
- `dispatch_command_table_entries`: Saves registers d1-d7 and a0-a6, then checks whether a0 is zero; if so it loads a default table address from a PC-relative offset.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares d1 with an address, then branches if the last result was not zero, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares d1 with an address, then branches if the last result was not zero, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_3`: Short code fragment that compares d1 with an address, then branches if the last result was not zero, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bsr_movem_tst_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then tests d0, then returns.
- `allocate_and_fill_linked_node`: Allocates memory, fills 85 longs with a sentinel value, copies fields from the structure in a0 into the new node, initializes sub-nodes via helper calls, copies 10 words from offset 46 to offset 88 within the node, and links it into a doubly-linked list at offsets 56 and 60 of the structure in a6.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_lea_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies the memory at a0 to d0, then copies 1 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_lea_move_subq_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a1, then copies d0 to d1, then subtracts 1 from d1, then copies a0 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `frag_bsr_lea_move_subq_dbra_rts_2`: Short code fragment that calls another routine, then loads the address of a location in the code into a1, then copies d0 to d1, then subtracts 1 from d1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `open_system_configuration_device`: Opens the system-configuration device by name, trying a second name if the first open fails.
- `allocate_and_initialize_structure`: Allocates 100 bytes of memory, creates a message port, fills a structure with default values via a subroutine call, copies multiple fields from an input structure in a0, stores the result pointer in a global variable and links it into a doubly-linked list through the field at offset 46, then zeroes several byte and word fields.
- `clear_message_port_and_free_memory`: Clears a field in a structure pointed to by a0, then calls library routines through a global table to free memory, delete a message port, remove a port, and invoke two further methods.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts_10`: Short code fragment that copies a location in the code to the memory at a0, then copies a location in the code to the memory at a1, then returns.
- `frag_movea_lea_move_rts`: Short code fragment that copies the memory at an offset from a0 to a0, then loads the address of the memory at an offset from a0 into a0, then copies a0 to d0, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies a0 to d0, then returns.
- `tiny_moveq_rts_5`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_rts_11`: Short code fragment that copies the memory at an offset from a6 to d0, then returns.
- `invoke_library_functions`: Writes a computed value into a structure field at offset 34 and then calls three routines through pointers stored in a global table.
- `allocate_memory_blocks_from_table`: Reads a count and element size from a structure in a0, then loops allocating that many bytes of chip memory via AllocMem for each entry.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_seq_jmp`: Short code fragment that sets the memory at a0 (advancing a0) if the last result was zero, then jumps to another point in the code.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `call_dispatch_stub_repeatedly`: Calls the same absolute-address subroutine nineteen times in sequence, then jumps to an absolute address.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `run_main_game_loop`: Loads two global data pointers into a5 and a6, then enters an infinite loop that calls several update routines each iteration.
- `update_sound_effect_state`: Clears a distance-squared value at offset -12 of the structure in a5, then checks flag bits in the status byte at offset 15 of the entity structure in a0 and reads joystick movement from JOY0DAT.
- `update_biplane_velocity`: Reads two 16-bit velocity components from the structure in a0, stores their squared sum as a distance-squared value at offset -12 of the frame in a5, then adjusts those velocities based on a status byte at offset 15 using flag bits for direction and state.
- `apply_velocity_from_lookup_table`: Reads a 16-bit signed pair from a table indexed by d7, multiplies each component by a speed value derived from d5 and d2, applies conditional offsets based on the low two bits of the index, and adds the resulting fixed-point deltas to the two words at (a0) with an overflow check on the first component.
- `initialize_audio_channel_parameters`: Checks two flag bytes in a local table and returns early if either is negative.
- `start_audio_channels`: Computes two audio sample addresses by shifting a value right by a variable amount, optionally adjusting it with a subtraction of 41 from a base pointer, masks both to even alignment, then programs two Paula audio channels at consecutive offsets by writing the sample pointers, setting each length to 4265, copying a period value into both channel period registers, and setting both volumes to 63.
- `update_audio_channel_state`: Checks two flag bits in the channel status byte at offset 15 of the structure in a0, returning early if bit 2 is set or if bit 5 is clear.
- `adjust_speed_and_update_audio_state`: Reads a byte at offset 4 of the structure in a0, shifts it left by one, adds a global value, and masks with 3; if the result is zero and bits 1 and 9 of d0 are both set, it reads the byte at offset 5 as a speed index and increments or decrements it based on bit 2 of d0, clamping to 11 downward and wrapping from 12 to 0 upward.
- `scale_velocity_pair_by_factor`: Reads a byte from offset 4 of the structure in a0, conditionally adds 6 to it based on bit 8, checks that a global value in d6 is at least 8000 and the index is between 8 and 10, then clears bit 4 of the flags byte at offset 15.
- `compute_reciprocal_scaling_factor_2`: Scans a global variable for the highest set bit to determine a shift amount, then iterates four times computing a squared difference from a value in d6 and calling another routine that squares, subtracts, and divides.
- `compute_reciprocal_scaling_factor`: Squares d2 into d2, subtracts d1 from it, doubles d4 and forces it to 1 if zero, divides the squared result by d4, then subtracts that quotient from d6 and forces d6 to 1 if the result is zero.
- `spawn_sound_effect_slot`: Reads a state byte at offset 15 of the structure in a0, checks several guard conditions including a global flag and bits in that byte, then selects one or two adjacent 42-byte slots starting at offset 880 of the structure.
- `decrement_timer_and_reset_channel_state`: Decrements a word counter at offset 12 of the structure in a1 by one; if it is not yet zero, it calls a helper routine with d1 as argument and returns.
- `transform_and_bounds_check_coordinates`: Reads two word deltas and two long values from the structure pointed to by a1, applies different scaling shifts depending on whether a type field at offset 12 equals 299.
- `process_sprite_update_flags`: Reads a sprite state structure pointed to by a0, testing bit 0 of the first byte plus three (the frame counter) for parity, then branches on bits 29, 31, and 30 of the long word at offset 0 to select one of several update paths.
- `frag_btst_bne_3`: Short code fragment that tests bit 5 of d0, then branches if the last result was not zero.
- `frag_addq_ori_st_rts_2`: Short code fragment that adds 1 to the memory at an offset from a5, then merges 36 into d0, then sets the memory at an offset from a5 to all ones, then returns.
- `frag_btst_bne_4`: Short code fragment that tests bit 13 of d0, then branches if the last result was not zero.
- `frag_addq_ori_bra_2`: Short code fragment that adds 1 to the memory at an offset from a5, then merges 9216 into d0, then jumps to another point in the code.
- `process_biplane_combat_interactions`: Checks two biplane structures for proximity, processes collision or combat interactions based on status flags and bit patterns, updates hit counters at offsets 99 and 100 of the game state in a5, sets a flag at offset 101, and writes combined status bytes back to both biplane structures.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (lsr.l, lsr.l) and then falls through into the code that follows, with no return of its own.
- `check_proximity_within_threshold`: Shifts two long values right by a count in d2, subtracts corresponding words from d3 and d4 to compute absolute differences, and compares each against a threshold in d1.
- `start_audio_and_set_dma`: Selects a DMA control value of 3 or 12 based on a byte at offset 4 of the structure in a0 and writes it to DMACON, then calls an audio initialization routine.
- `update_sprite_list_and_check_timeouts`: When a global phase counter masked by 3 equals zero, increments a frame counter at offset 106 of the structure in a5, fills a 12-entry table (starting at an offset from a pointer at 10850) with sequential word values starting from a value loaded from 11024, and increments two bytes at a second table.
- `sync_vblank_update_sprites_audio`: Waits for CIA timer A high byte to reach 55 and for vertical retrace by polling a custom chip register until it equals -1, then stores the current beam position word into offset 84 of the game state.
- `free_memory_and_cleanup`: Frees three memory blocks of sizes 412, 51200, and 21722 bytes via the Exec FreeMem call, then jumps to a cleanup or exit routine.
- `decompress_and_load_sprite_data`: Decodes a run-length compressed data stream from a source buffer in a4 into a destination pointed to by a5, handling both literal runs (positive count byte) and repeated-byte runs (negative count byte with a single value byte), stopping when the output position reaches the limit in d5.
- `wait_dma_then_call_helper`: Waits until bit 4 of the DMA control register at offset 2 from a2 is clear, compares d0 against 9 and exits if not greater, otherwise calls a helper routine with a computed address.
- `copy_32_rows_to_bitmaps`: Copies 5 bytes per row for 32 rows from a source buffer at offset 644 into two chip-RAM bitmaps separated by 20480 bytes, advancing each destination by 40 bytes per row.
- `copy_2_rows_to_bitmaps`: Copies 5 bytes per row for 2 rows from a source buffer at offset 1028 into two chip-RAM bitmaps separated by 20480 bytes, with the destination base computed from an input index in d1.
- `decompress_sprite_blocks_in_loop`: Computes a source pointer from two global table addresses and an index in d0, then loops six times calling the decompression routine twice per iteration—once for each of two destination buffers separated by 20480 bytes—advancing both pointers by 40 bytes each pass.
- `blit_sprites_and_update_audio`: Sets up Blitter registers to copy sprite data between two chip-RAM regions offset by 20480 bytes, then updates audio positions and frequencies for two channels based on a direction flag and a countdown byte at offset 14.
- `compute_xor_from_timers`: Reads the CIA Time-of-Day low register and the custom chip vertical position byte, XORs both with a global variable, and stores the result at offset 103 of the structure in a5.
- `handle_countdown_and_cleanup`: Decrements a global countdown byte; when it reaches zero, copies a small triangular block of bytes from a code table into a buffer using nested loops, calls three subroutines in sequence, then writes a DMA control value combining 32768 with a global byte.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs three instructions (btst.l, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `clear_sprite_table_entries`: Loops 12 times, calling another routine with a5 set to a pointer into a global table at offset 336, advancing the pointer by 40 bytes each iteration and using 24 as a parameter in d5.
- `wait_joy1_button_release`: Reads the joystick 1 data port masked to bits 1 and 9, waits in a loop while both are set, then returns the combined shifted and original button state.
- `allocate_and_process_message_entries`: Allocates memory through a library dispatch table using a size derived from a byte at offset 0 of a data block, then iterates over entries in that block.
- `reset_blt_and_clear_screen`: Calls a subroutine, then conditionally stores 15 into a global byte and runs a multiply-accumulate loop over a counter in d1.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_5`: Short code fragment that calls another routine (3 times in a row), then jumps to another point in the code.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_28`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte_bra`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception, then jumps to another point in the code.
- `initialize_emulator_startup`: Stores a pointer from a0 into a global variable, calls two routines through a dispatch table at offset 28 and 36 of that structure, then opens the dos.library via Exec OpenLibrary using a string reference.
- `frag_move_bra_5`: Short code fragment that copies a0 to the memory at a1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies d0 to the memory at a1 (advancing a1), then copies a0 to the memory at a1 (advancing a1), then copies d2 to the memory at a1, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies a0 to the memory at a4 (advancing a4), then copies a1 to the memory at a4 (advancing a4), then copies d4 to the memory at a4, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies d6 to the memory at a4 (advancing a4), then copies a2 to the memory at a4 (advancing a4), then copies d4 to the memory at a4, then jumps to another point in the code.
- `frag_move_nop_btst_bne_rts_2`: Short code fragment that copies a0 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then pauses for one no-operation step, then tests bit 6 of a fixed memory address (2 times in a row), then branches if the last result was not zero, then returns.
- `wait_vpos_change_10_times`: Loops up to 10 times reading the vertical beam position byte from offset 6 of the custom chip registers, waiting each iteration until the value changes, then loads a word from a2 into d1 and returns.
- `wait_vpos_change_2_times`: Loops up to 2 times reading the vertical beam position byte from offset 6 of the custom chip registers, waiting each iteration until the value changes, then loads a word from a2 into d1 and returns.
- `handle_cia_interrupt_request_2`: Checks bit 3 of the CIA interrupt control register; if set, reads the CIA serial data register, sets bit 6 in the CIA CRA register, and compares the shifted inverted data against a global byte.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_move_addq_rts`: Short code fragment that copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_zeroed_data_table`: Contains no executable logic; every word in this range decodes as an ori.b #0 to a data register, which is a no-op, indicating these are zero-valued or near-zero data words rather than instructions.

### OSEmu.400 (raw code file, load address unknown)

- `build_rtb_exception_handler`: Allocates memory via a helper routine using the size in d0 and flags in d1, then fills the allocated block with a sequence of 6-byte RTS trap entries each containing a jump to a fixed address at offset 4540, followed by a long-word pointer to the original handler saved on the stack.
- `frag_bsr_movea_move_sf_lea_bra`: Short code fragment that calls another routine, then copies d0 to a1, then copies 9 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies a0 to the memory at an offset from a1, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `validate_and_process_bitplane_data`: Tests whether d0 is zero and returns immediately if so, then checks bit 1 of d1; if clear it calls a helper routine with d0 and d1 saved on the stack and propagates any nonzero result.
- `check_emulation_mode_and_call`: Tests a global long at address 1060; if zero and bit 2 of d1 is set, returns zero immediately.
- `parse_and_clear_bitplane_data`: Calls a helper routine then iterates over a data buffer pointed to by a0 up to an end address in a3, accumulating a 64-byte offset counter d4 for each non-255 byte.
- `frag_tst_beq_movem_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_tst_beq_movem_jsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `test_bit_range_with_base_offset`: Checks a global flag at 1060; if nonzero and the end address in a1 is at or above a global base pointer, it loads that base into a4 and calls a bit-testing routine.
- `test_and_clear_bit_ranges`: Takes a start offset in d0 and an end offset in a1, computes the byte range masked to 8-byte boundaries, then tests each bit in a bitmap pointed to by a4; if all bits are set it returns nonzero, otherwise it clears every bit in that range and returns zero.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `write_counter_via_library_call`: Saves registers d0-d2 and a0-a1, loads 7 into d2, sets up two PC-relative addresses in a1 and a2, stores d2 as a word at an absolute address, clears a0, then loops 8 times calling a routine through the operating system library base at offset -420 from a6 while decrementing d2 with dbra; finally it restores registers and returns.
- `frag_move_movea_jmp_2`: Short code fragment that copies a1 to the stack, then copies a location in the code to a1, then copies the memory at an offset from a1 to a1, then copies a1 to a fixed memory address (2 times in a row), then copies the top of the stack to a1, then jumps to the address in a0.
- `frag_movem_movea_clr_move_rts_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a1 to a0, then copies the memory at an offset from a0 to a2, then clears the memory at a2, then copies d0 to the memory at an offset from a2, then copies d1 to the memory at an offset from a2, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_rts_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a1 to a0, then copies the memory at an offset from a0 to a2, then copies 1 to the memory at a2, then copies d0 to the memory at an offset from a2, then copies d1 to the memory at an offset from a2, then restores saved registers from the stack, then returns.
- `frag_move_movea_addq_rts_2`: Short code fragment that copies a0 to the stack, then copies the memory at an offset from a1 to a0, then adds 6 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `clear_message_struct_2`: Invokes a helper routine at entry, then clears several fields of the structure in a0 at offsets 12 and 16, conditionally frees memory based on flags at offsets 20 and 8, and calls the helper routine again when those flags were set.
- `frag_move_rts_2`: Short code fragment that copies a1 to the memory at a0, then copies d0 to the memory at an offset from a0, then copies a0 to d0, then returns.
- `frag_move_asl_adda_clr_rts_2`: Short code fragment that copies a1 to the memory at an offset from a0, then copies a1 to the memory at a0, then copies d0 to the memory at an offset from a0, then shifts d0 left by 2, then adds d0 to a1, then copies a1 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then returns.
- `frag_movem_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then copies 8 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_clr_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 9 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then copies 36 to the memory at an offset from a0, then returns.
- `frag_add_rts_2`: Short code fragment that adds d0 to d0 (3 times in a row), then returns.
- `initialize_message_port_struct_2`: Initializes a message port structure pointed to by a1, setting the node type to a trap instruction, filling fields with sentinel values, and configuring priority bytes at offsets 25 and 26.
- `frag_move_rts_14`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_15`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_16`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_17`: Short code fragment that copies d0 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_move_clr_rts_2`: Short code fragment that copies a0 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then returns.
- `update_texture_mapping`: Iterates over a count of entries read from a byte list pointed to by a0, clamping each index against bounds stored at offsets 32 and 33 of a structure reached via offset 52 of the context in a1.
- `initialize_sprite_display_registers`: Writes a computed word value, a second word, a zero byte, and a low byte from d0 into the structure at a0, then fills seven eight-byte entries with the pattern 48059.
- `test_bitmask_at_grid_position`: Loads a descriptor pointer from offset 4 of a1, checks that the x coordinate in d0 (shifted right by 3) and y coordinate in d1 are within bounds stored at offsets 0 and 2 of the descriptor.
- `set_or_clear_bitmask_at_grid_position`: Loads a descriptor pointer from offset 4 of a1, validates x (d0 shifted right 3) and y (d1) against bounds at offsets 0 and 2.
- `frag_movem_bsr_moveq_move_not_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then loads 0 into d0, then loads 0 into d1, then copies 319 to d2, then loads 56 into d3, then inverts d3, then calls another routine, then restores saved registers from the stack, then returns.
- `iterate_grid_cells_with_callback`: Saves registers d2 through d7 and a2, stores input coordinates from d0 and d1 into d5 and d6, calls a helper routine with the descriptor in a1, then enters a loop that increments d0 by one and compares it against the bound in d2, branching back to repeat the call for each column until the bound is reached.
- `frag_bclr_add_lea_move_rts_2`: Short code fragment that clears bit d0 of the memory at an offset from a6, then adds d0 to d0 (2 times in a row), then loads the address of a location in the code into a0, then copies an address to an indexed entry from a0, then returns.
- `frag_tst_bmi_bset_bne_move_ext_rts_2`: Short code fragment that tests d0, then branches if the last result was negative, then sets bit d0 of the memory at an offset from a6, then branches if the last result was not zero, then copies d0 to the memory at an offset from a0, then sign-extends d0, then returns.
- `frag_moveq_move_lsl_lea_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a1 to d0, then shifts d0 left by 2, then loads the address of a location in the code into a0, then copies a2 to an indexed entry from a0, then copies 32800 to a fixed memory address, then returns.
- `calculate_and_store_values_2`: Computes several values from the input registers and a pointer derived from offset 10 of the structure in a1, then writes four bytes to consecutive offsets of the resulting buffer.
- `frag_tst_btst_bne_rts_2`: Short code fragment that tests a fixed memory address (2 times in a row), then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then returns.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs two instructions (moveq, not.b) and then falls through into the code that follows, with no return of its own.
- `set_blitter_mask_and_copy_2`: Computes mask and size values from the input registers and a global variable, writes them to a global variable and to blitter chip registers, then waits for the DMA flag to clear.
- `set_blitter_copy_parameters_2`: Reads a word at offset 4 of the structure in a1, then computes blitter control words from the input registers and writes them to a global variable used for the blitter registers.
- `allocate_chip_memory_for_bitmap`: Checks that d3 is less than 256, validates a pointer in a0 against expected values at offsets 5 and 6 (byte comparison with d2 and word constant 32860), then sets bit 2 of d3.
- `allocate_chip_memory_blocks`: Saves registers d2-d4, a2-a3, and a6 on the stack.
- `prepare_blit_source_parameters`: Saves registers d2-d3/a2/a6 on the stack, reads a count from byte offset 5 of the structure in a0 into d2, and checks whether a word at offset 6 equals 32860.
- `configure_aligned_blit_tiles`: Aligns the blit width in d4 down to a 16-pixel boundary by adjusting source and destination pointers, then computes blitter mask values from the low nibbles of d0 and d2.
- `configure_blitter_mask_and_copy_tiles`: Computes a blitter mask by shifting negative one right by the low nibble of d0, then left-shifting by the complement of that plus d4 masked to 16 bits.
- `configure_blitter_and_copy_tiles_2`: Computes blitter mask and size values from the input registers d0-d5 and writes them along with source and destination addresses to a global data area at chip address a fixed address.
- `frag_move_rts_18`: Short code fragment that copies d0 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then returns.
- `initialize_dispatch_table_and_cop_2`: Allocates a 666-byte structure in chip memory via a helper, stores its pointer into a global variable, then fills approximately 30 dispatch table entries at negative offsets from the structure base by writing a sentinel word followed by a code or data address.
- `open_input_device_and_send_io_request`: Checks a global flag to see if the input device is already open, then opens it by name using exec.OpenDevice.
- `dispatch_window_message_handler`: Checks the message type byte at offset 4 of the structure in a0: if it equals one, it calls a helper, sets up fields at offsets 20, 24, and 26 of the structure in a3 with values 1024 and two words from the source, then sends it via an Exec PutMsg call.
- `allocate_and_initialize_audiotrack_slot`: Scans up to 9 entries of 52 bytes each starting at a fixed global address, looking for one whose byte at offset 8 is not equal to 5.
- `dispatch_command_to_global_table`: Saves registers d1-d7/a0-a6, then uses a PC-relative address as a default target table if a0 is zero.
- `allocate_init_sprite_display`: Allocates 346 bytes of chip memory, fills it with sentinel values, copies sprite display parameters from a source structure into the new block, initializes sub-structures via helper routines, copies nine longwords between offsets within the block, and stores the result pointer into two global fields at offsets 56 and 60 of the base in a6.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_lea_move_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies the memory at a0 to d0, then copies 1 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_lea_move_subq_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then copies d0 to d1, then subtracts 1 from d1, then copies a0 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `frag_bsr_lea_move_subq_dbra_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a1, then copies d0 to d1, then subtracts 1 from d1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `load_view_with_fallback`: Saves all registers, then attempts to load a view with resource ID 1005 from one file name, and if that fails tries a second file name with the same resource ID. On success it loads the resulting view at address 29370 as 23 chunks of 256 bytes each, then releases the view structure.
- `initialize_message_port_struct`: Clears a block of memory, then fills a structure with values returned by two other routines and with fields copied from an input structure.
- `clear_message_port_and_free_memory_2`: Clears a field in a structure pointed to by a0, then calls library routines through a global table to free memory, delete a message port, remove a port, and invoke two further methods.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_lea_move_rts_2`: Short code fragment that copies the memory at an offset from a0 to a0, then loads the address of the memory at an offset from a0 into a0, then copies a0 to d0, then returns.
- `frag_lea_move_rts_moveq`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies a0 to d0, then returns, then loads 255 into d0, then returns, then copies the memory at an offset from a6 to d0, then returns.
- `invoke_library_functions_2`: Writes a computed value into a structure field at offset 34 and then calls three routines through pointers stored in a global table.
- `allocate_bitmap_planes_loop`: Reads width and height from offsets 0 and 2 of the structure in a0, multiplies them to get the plane size, reads a count from offset 5, then loops that many times calling AllocMem with MEMF_CHIP/MEMF_CLEAR (flags a fixed address) and storing each result pointer into successive longwords starting at offset 8.
