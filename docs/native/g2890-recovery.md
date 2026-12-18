# Game 2890 (BiplaneDuel v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02890). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (226559 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 505 of 505 named (0 author symbols), 505 of 505 described (252 by rule, 197 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4216 of 4216 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 31928 bytes, 242 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8692 of 8692 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 45812 |
| code | 40096 |
| data | 140629 |
| padding | 22 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| bip | 1 | 1731 | 42 |
| game.slave | 1 | 114 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1679 | 86 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1460 | 86 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 115 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1747 | 1 |
| OSEmu.400 (raw code file, load address unknown) | 1 | 5185 | 242 |

## Cases handled

- BiplaneDuel_v1.0/BiplaneDuel_v1.0.hdf: hard-disk image (AmigaDOS OFS, 224 blocks): its filesystem parses and all 7 files in it are byte-identical to the extracted tree BiplaneDuel_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 15 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 774 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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
- `patch_code_with_jsr_trampolines`: Allocates memory via a helper routine, then writes a series of 6-byte JSR instruction patches (opcode followed by a 24-bit absolute address) at negative offsets from the allocated base pointer, redirecting various code locations to either this routine itself or another shared trampoline.
- `frag_movem_moveq_lea_move_suba_jsr_dbra`: Short code fragment that saves registers on the stack, then loads 7 into d2, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then copies d2 to a fixed memory address, then subtracts a0 from a0, then calls another routine, then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `frag_move_movea_jmp`: Short code fragment that copies a1 to the stack, then copies a location in the code to a1, then copies the memory at an offset from a1 to a1, then copies a1 to a fixed memory address (2 times in a row), then copies the top of the stack to a1, then jumps to the address in a0.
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
- `frag_move_clr_rts`: Short code fragment that copies a0 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then returns.
- `blit_bitplane_tile_data`: Iterates over a list of tile indices from a byte array, looks up each tile's source offset and bit-shift parameters from a table, extracts pixel data as a bitmask using shift-and-mask operations, then writes the result into one or more bitplane memory blocks with optional XOR, OR, or AND blending controlled by per-plane mask bytes.
- `initialize_sprite_descriptor_block`: Computes an aligned byte offset from d1 by adding 7, shifting right 3, and masking off the low bit, then stores it along with d2 at offsets 0 and 2 of the structure pointed to by a0.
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
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_zeroed_data_table`: Contains no executable logic; every word in this range decodes as an ori.b #0 to a data register, which is a no-op, indicating these are zero-valued or near-zero data words rather than instructions.

### OSEmu.400 (raw code file, load address unknown)

- `frag_tst_beq_pea_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then pushes the address of a location in the code onto the stack, then copies a location in the code to the stack, then returns.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `build_rtb_exception_handler`: Allocates memory via a helper routine using the size in d0 and flags in d1, then fills the allocated block with a sequence of 6-byte RTS trap entries each containing a jump to a fixed address at offset 4540, followed by a long-word pointer to the original handler saved on the stack.
- `frag_bsr_movea_move_sf_lea_bra`: Short code fragment that calls another routine, then copies d0 to a1, then copies 9 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies a0 to the memory at an offset from a1, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_movem_cmpm_bne_tst_moveq_rts`: Short code fragment that saves registers on the stack, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `frag_btst_beq_bne_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `push_task_and_enable_interrupts`: Enables interrupts by writing to the INTENA register, increments a nesting counter at offset 294 of the structure in a6, then swaps two linked-list nodes through pointers from a0 and a global variable at offset 276.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_move_rts`: Short code fragment that saves registers on the stack, then copies an indexed entry from a1 to d1, then copies d0 to an indexed entry from a1, then copies d1 to d0, then restores saved registers from the stack, then returns.
- `frag_move_trap_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 6362 to a fixed memory address, then raises software trap 15, then returns.
- `frag_move_jmp`: Short code fragment that copies a fixed memory address to a fixed memory address, then jumps to the address in a5.
- `open_library_and_restore_stack`: Saves a5 into a0, loads a new base address into a5 from a fixed memory location, and jumps through library offset negative 30.
- `allocate_and_initialize_intern_msg`: Pops a return address from the supervisor stack, restores the user stack pointer from USP and d0, clears interrupt priority bits in the status register, and jumps to the popped address.
- `frag_move_beq_moveq_movea_jmp`: Short code fragment that copies a0 to d0, then branches if the last result was zero, then loads 255 into d0, then copies d0 to the memory at a0, then copies d0 to the memory at an offset from a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a0 to a1, then jumps to another point in the code.
- `manage_port_and_message_nodes`: Allocates an Exec message of size 34 via library offset negative 198, initializes its type field to 4 and node fields as a self-linked list entry, and stores a signal function result at offset 15.
- `frag_cmpi_beq_movea_move_bclr_rts`: Short code fragment that compares d0 with 255, then branches if the last result was zero, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to d1, then clears bit d0 of d1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_movea_move_and_not_or_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the stack, then masks d0 with d1, then inverts d1, then masks d1 with the memory at an offset from a0, then merges d0 into d1, then copies d1 to the memory at an offset from a0, then copies the top of the stack to d0, then returns.
- `frag_move_addq_rts`: Short code fragment that copies 16384 to a fixed memory address, then adds 1 to the memory at an offset from a6, then returns.
- `frag_subq_bge_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the comparison was greater or equal, then copies 49152 to a fixed memory address, then returns.
- `frag_addq_rts`: Short code fragment that adds 1 to the memory at an offset from a6, then returns.
- `frag_subq_bpl_tst_bclr_beq_bra`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was not negative, then tests the memory at an offset from a6, then branches if the last result was not negative, then clears bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_cmpi_bne_move_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to a1, then compares the memory at an offset from a1 with 2, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `allocate_and_link_new_task`: Calls library offset negative 258 to allocate a task using a template at offset 406 of the structure in a6.
- `frag_pea_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `dispatch_by_task_type_field`: Reads byte at offset 15 of the structure pointed to by a global variable at offset 280 in a6.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `check_and_clear_exception_flag`: Loads the Exec base from absolute location 4.w, sets bit 7 of a byte at offset 298 in the Exec library, then tests a signed byte at offset 295; if non-negative it returns.
- `frag_move_tst_bne_movea_rts`: Short code fragment that copies a1 to the stack, then tests the top of the stack, then branches if the last result was not zero, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then returns.
- `create_and_initialize_message_pool`: Computes a total size from a count at offset 14 of the structure in a0 by shifting left 3 and adding 16, then allocates that many bytes via library offset negative 198.
- `copy_bytes_backward_in_place`: If d0 is zero it returns immediately; if a1 is not above a0 it also returns.
- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `copy_longs_backward_in_place`: If d0 is zero it returns immediately; if a1 is not above a0 it also returns.
- `frag_move_subq_bne_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 4 from d0, then branches if the last result was not zero, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then returns.
- `frag_cmpa_bne_rts`: Short code fragment that compares a1 with an address, then branches if the last result was not zero, then returns.
- `frag_cmpi_bcc_cmpa_pea_bra`: Short code fragment that compares d0 with an address, then branches if the carry flag is clear, then compares a1 with 32952, then branches if the carry flag is clear, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `validate_address_in_range`: Tests a global long variable for zero and returns if set, then checks whether a1 is below a base address loaded from a PC-relative constant.
- `set_bits_in_bitmask_table`: Loads a base address from a global variable at 32952 into a0, then loops to set individual bits in a byte-per-entry table indexed by a value from d0 and a bit position derived from the low 6 bits of a1.
- `frag_movem_bra`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.
- `frag_addq_movem_cmpi_bcs_st_subq_bra`: Short code fragment that adds 1 to a0, then restores saved registers from the stack, then compares d0 with 8, then branches if the carry flag is set, then sets the memory at a0 (advancing a0) to all ones, then subtracts 8 from d0, then jumps to another point in the code.
- `frag_tst_beq_subq_bset_bra`: Short code fragment that tests d0, then branches if the last result was zero, then subtracts 1 from d0, then sets bit d0 of the memory at a0, then jumps to another point in the code.
- `frag_movem_bra_2`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.
- `check_address_in_memory_range`: Compares address a1 against a base stored at offset 62 of the structure pointed to by a6 and returns early if below it, then compares a1 against two bounds loaded from PC-relative globals (a start address and an end address formed by adding a size).
- `frag_cmpa_bcs_moveq_movea_rts`: Short code fragment that compares a1 with 4096, then branches if the carry flag is set, then loads 2 into d0, then copies the top of the stack to a0, then returns.
- `allocate_and_store_pointer`: Adds 4 to d0, calls another routine to allocate or look up a block of that size, and if the returned pointer in d0 is nonzero, stores the original size-plus-4 value at offset 0 of the allocated block.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `validate_and_process_bitplane_data`: Tests whether d0 is zero and returns immediately if so, then checks bit 1 of d1; if clear it calls a helper routine with d0 and d1 saved on the stack and propagates any nonzero result.
- `check_emulation_mode_and_call`: Tests a global long at address 1060; if zero and bit 2 of d1 is set, returns zero immediately.
- `frag_pea_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `parse_and_clear_bitplane_data`: Calls a helper routine then iterates over a data buffer pointed to by a0 up to an end address in a3, accumulating a 64-byte offset counter d4 for each non-255 byte.
- `frag_tst_beq_movem_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_tst_beq_movem_jsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bsr_tst_rts`: Short code fragment that calls frag_tst_beq_movem_jsr_rts, then calls frag_tst_beq_movem_jsr_rts_2, then calls test_bit_range_with_base_offset, then tests d0, then returns.
- `test_bit_range_with_base_offset`: Checks a global flag at 1060; if nonzero and the end address in a1 is at or above a global base pointer, it loads that base into a4 and calls a bit-testing routine.
- `test_and_clear_bit_ranges`: Takes a start offset in d0 and an end offset in a1, computes the byte range masked to 8-byte boundaries, then tests each bit in a bitmap pointed to by a4; if all bits are set it returns nonzero, otherwise it clears every bit in that range and returns zero.
- `frag_lea_nop_movem_movea_tst_beq_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then pauses for one no-operation step, then saves registers on the stack, then copies a0 to a2, then tests the memory at an offset from a2, then branches if the last result was zero, then copies the memory at an offset from a2 to a2, then jumps to another point in the code.
- `frag_tst_beq_movea_bsr_bra`: Short code fragment that tests the memory at a2, then branches if the last result was zero, then copies the memory at a2 to a2, then copies the memory at an offset from a2 to a0, then calls frag_movem_cmpm_bne_tst_moveq_rts, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_movem_tst_rts`: Short code fragment that copies a2 to d0, then restores saved registers from the stack, then tests d0, then returns.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `unlink_node_from_doubly_linked_list`: Follows a chain of nodes via the pointer at offset 4 until reaching a node whose offset-4 field is zero, then removes the node in a2 from a doubly linked list by comparing its key at offset 8 against the head.
- `frag_movem_movea_move_beq_exg_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a1, then copies the memory at a1 to d0, then branches if the last result was zero, then copies d0 to the memory at a0, then exchanges d0 and a1, then copies a0 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `frag_movem_addq_move_exg_rts`: Short code fragment that saves registers on the stack, then adds 4 to a0, then copies the memory at an offset from a0 to d0, then copies a1 to the memory at an offset from a0, then exchanges d0 and a0, then copies several registers to or from memory, then copies a1 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_beq_exg_addq_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a0 to a1, then copies the memory at an offset from a1 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a0, then exchanges d0 and a1, then copies a0 to the memory at a1, then adds 4 to the memory at a1, then restores saved registers from the stack, then returns.
- `link_nodes_and_check_interrupt`: The first part unlinks and relinks two nodes through pointers in a0 and a1.
- `frag_lea_dbra_move_movem_rte`: Short code fragment that loads the address of the memory at an offset from a2 into a2, then loops back while counting down d2, then copies 4 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_movem_move_andi_beq_pea_movea_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then masks d0 with 8, then branches if the last result was zero, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then jumps to another point in the code.
- `dispatch_interrupt_handler`: Writes 8 to INTREQ to clear a pending interrupt, restores registers from the stack, and returns via rte.
- `update_frame_and_configure_coprocessor`: Disables blitter interrupts, calls three subroutines to compute timing values stored into global variables at offsets 1648 and 8628, then accumulates a constant into a global accumulator at offset 1640; when the accumulator exceeds an address it increments a frame counter at offset 1632, resets the accumulator, and reloads a value from a table.
- `handle_expansion_parallel_interrupt`: Checks a global pointer; if nonzero it calls a device initialization routine with argument 108, writes 32 to INTREQ for an expansion interrupt, restores all registers from the stack, and returns via rte.
- `frag_move_bra_5`: Short code fragment that copies 16 to a fixed memory address, then jumps to another point in the code.
- `frag_movea_cmpa_beq_move_rts`: Short code fragment that copies a location in the code to a0, then compares a0 with 0, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then branches if the last result was zero, then copies d0 to a fixed memory address (2 times in a row), then returns.
- `check_potgo_and_read_buttons`: Returns immediately if two global flags are nonzero.
- `read_timer_high_low`: Reads the CIAA_TBHI and CIAA_TBLO registers twice to compute a 16-bit timer value, shifting the high byte left by 8 and OR-ing with the low byte.
- `trigger_blitter_done_interrupt_2`: Sets bit 7 of the interrupt request register to trigger a blitter done interrupt, then clears bit 7 of a global byte in d6 and tests bit 8 of that same variable.
- `trigger_blitter_done_interrupt`: Writes bit 8 to the custom interrupt request register to trigger a blitter done interrupt, then tests bit 8 of a global flag in d6; if set, loads constant 512 into d1, pushes an address and the current task's saved program counter from offset 196 of the exec base, switches a1 to point at offset 192 of the exec base structure, and branches to another routine.
- `trigger_blitter_interrupt_dispatch`: Writes bit 9 to INTREQ to request a blitter interrupt, then tests bits 9 and 10 of d6.
- `handle_blitter_interrupt_request`: Serves as an Amiga interrupt handler entry point: clears the blitter done bit in INTREQ, restores saved registers from the stack, and returns via rte.
- `frag_move_movem_rte`: Short code fragment that copies 8192 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `process_exec_interrupt_dispatch`: A large interrupt dispatcher that first checks whether a message was passed on the stack; if so it walks a linked list via offset 18 of the message port and jumps through a handler pointer.
- `dispatch_and_run_message_handler`: Contains two dispatch paths: the first iterates a table of function pointers loaded PC-relative, calling a comparison routine on each entry until a match is found, then calls the matched handler via jsr.
- `initialize_mouse_device_entry_2`: Tests bit 6 of CIAA_PRA to detect a mouse, compares the result with a stored flag, and returns if unchanged.
- `initialize_mouse_device_entry`: Tests bit 2 of a global flag byte and compares it with a stored value, branching if unchanged.
- `read_mouse_delta`: Reads JOY0DAT, compares with a stored value, computes signed byte deltas for both axes with wraparound clamping at plus/minus 127, and stores them into a structure.
- `send_joystick_event_message`: Clears an event structure at a PC-relative address, sets its type byte to 1, quality to 0, and fills offsets 6 and 8 with two separate byte values loaded from global variables.
- `frag_move_pea_bra`: Short code fragment that copies d0 to d6, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_tst_beq_cmpi_bra`: Short code fragment that copies the memory at an offset from a1 to d0, then tests d0, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was zero, then jumps to another point in the code.
- `compute_timer_difference_value`: Checks if a word at offset 28 of the structure in a1 equals 10, then calls another routine to read a timer value and computes the difference from a stored baseline.
- `frag_cmpi_beq_bra`: Short code fragment that compares d0 with 10, then branches if the last result was zero, then compares d0 with 9, then branches if the last result was zero, then compares d0 with 5, then jumps to another point in the code.
- `copy_data_from_table_or_fill_buffer`: If the value at offset 36 of the structure in a1 exceeds 15, it copies 21 bytes from a fixed table into the buffer at offset 40 and returns; otherwise it clamps that count to 15, stores it back at offset 32, then copies that many bytes from offset 310 of the sub-structure at offset 20 into the same buffer, clears the byte at offset 31, and returns zero.
- `dispatch_event_code_selector`: Compares d0 against five event codes in sequence: 1, 9, 10, 14, and 16.
- `read_mouse_and_check_device_type`: Copies the JOY0DAT register to a global variable, saves a0 on the stack, and tests a global flag; if the flag is nonzero it loads a structure pointer from a table, compares the word at offset 18 against a constant, and branches to another routine if they differ; otherwise it stores the value at offset 40 of a1 into that global flag, calls another routine, stores again, restores a0, and returns zero.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_moveq_rts`: Short code fragment that copies the memory at an offset from a1 to a fixed memory address, then loads 0 into d0, then returns.
- `dispatch_event_code_table`: Compares d0 against a series of 16-bit event codes (2, 5, 32770, 9, 11, 12, 13, 14, 32778, 10, 32771, 3, 32772, 32773, 32777, 4) and branches to one of several handlers based on the match; if no code matches it falls through to another routine.
- `dispatch_int_handler_subroutines`: Tests a global flag, then either processes an event structure in a1 (clearing offset 31, adjusting a byte at a table by adding 49, and calling through a pointer from the structure) or converts a long integer to decimal string with sign handling and digit reversal.
- `toggle_interrupts_and_call_subroutine`: Enables interrupts via INTENA, increments a counter at offset 294 of a6, loads a pointer from offset 14 of a1, and if that pointer is null stores 6 into byte offset 8 of a1 or otherwise stores 7; then it saves registers, calls another routine with the address at offset 20 of the loaded pointer, restores registers, decrements the counter, and disables interrupts via INTENA if the counter drops below zero.
- `frag_move_jsr_lea_jmp`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then loads the address of the memory at an offset from a6 into a0, then calls another routine, then jumps to another point in the code.
- `frag_lea_cmpa_bne_move_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a1, then compares a1 with the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at a1 to d0, then returns.
- `frag_jsr_jmp_6`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr_pea_bra`: Short code fragment that calls frag_bsr_movea_move_sf_lea_bra, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `return_constant_7`: Returns the constant an address in d0 to the caller without any other effect.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `create_disk_resource_exception`: Checks a global variable for zero and returns immediately if nonzero.
- `tiny_moveq_rts_6`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_beq_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then returns.
- `create_misc_resource_exception`: Calls a handler-building routine with size 12 and type 4 using a name table, stores the returned pointer in a global variable, then fills two exception vector pairs within the structure with trap words and handler addresses for open and close operations.
- `frag_move_beq_rts_2`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then returns.
- `create_cia_timer_resource_exception`: Calls a handler-building routine with size 24 and type 44 using a name table, stores the result in a global variable, fills four exception vector pairs with trap words and handler addresses, sets offset 34 to a CIA hardware address, initializes interrupt mask fields at offsets 38 through 41, writes timer configuration values including 11014 into the structure, and stores 80 into two CIA timer high-byte registers.
- `frag_moveq_not_bset_move_bra`: Short code fragment that loads 127 into d1, then inverts d1, then sets bit d0 of d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_lsl_move_bne_rts`: Short code fragment that shifts d0 left by 2, then copies an indexed entry from a6 to d1, then branches if the last result was not zero, then copies a1 to an indexed entry from a6, then copies d1 to d0, then returns.
- `frag_moveq_bset_move_bra`: Short code fragment that loads 0 into d1, then sets bit d0 of d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_lsl_cmpa_bne_clr_rts`: Short code fragment that shifts d0 left by 2, then compares a1 with an indexed entry from a6, then branches if the last result was not zero, then clears an indexed entry from a6, then returns.
- `dispatch_cia_interrupt`: Reads CIAA or CIAB interrupt request register based on a table entry, tests bits 0 through 4 of offset 42 in the table to select one of five handler pointers, then calls the selected handler with the event structure and table entry as arguments.
- `set_interrupt_mask_with_enable_disable`: Tests bit 7 of d0 and returns if clear; otherwise enables interrupts via INTENA, stores d0 into byte offset 42 of a structure in a6, reads the old mask from offset 41, combines it with a byte at offset 3328 of a pointer loaded from offset 34 after clearing its bit 7, writes the new value back to that address, and disables interrupts via INTENA before returning.
- `set_interrupt_mask_and_execute`: Updates interrupt enable and request masks at offsets 38, 40, 41, and 43 of the structure in a6, writes them to the custom chip registers, then copies a string from the address in d1 into a local buffer.
- `frag_move_lsl_movea_addq_jmp`: Short code fragment that copies d3 to a fixed memory address, then shifts d1 left by 2, then copies d1 to a1, then adds 4 to a1, then jumps to the address in a1.
- `frag_move_rts_12`: Short code fragment that copies d1 to a fixed memory address, then copies d0 to d1, then returns.
- `frag_move_rts_13`: Short code fragment that copies a location in the code to d0, then copies d0 to d1, then returns.
- `frag_movea_bsr_jsr_move_rts`: Short code fragment that copies d1 to a0, then calls another routine, then copies a location in the code to a1, then calls another routine, then copies d1 to a fixed memory address, then copies d0 to d1, then returns.
- `dispatch_structure_command_codes`: Reads command codes from the structure in a4 and dispatches to different handlers via repeated calls to a validation routine with mode 4.
- `free_memory_block_from_table_entry`: Tests bits 30 and 31 of d0 to select an index of 2, 4, or returns immediately if neither is set; it then uses the index to look up a pointer in a table, computes the address of the preceding long word as a memory handle, calls another routine to free that memory block, and returns the base address of the selected entry.
- `allocate_file_handle_record`: Allocates memory for a file handle structure, copies the filename from the input path string into it at offset 44, and initializes fields including size, flags, and a sentinel value of negative one at offset 8.
- `clamp_and_call_offset_76`: Doubles d1 into a3, computes the difference between the value at offset 20 and the value at offset 16 of the structure in a3, takes its absolute value, and if that magnitude is less than or equal to d3 calls a routine via a pointer table at offset 76.
- `allocate_and_open_file_entry`: Checks for a sentinel value in d1, then doubles d1 twice to form a byte-pointer into a structure.
- `frag_cmpi_beq_rts`: Short code fragment that compares the memory at an offset from a1 with 1006, then branches if the last result was zero, then returns.
- `free_structure_and_sub_allocations`: Validates a sentinel in d1 and checks for zero; doubles d1 twice to form a pointer, shifts it right by 2 to recover the index.
- `update_structure_field_by_mode`: Doubles d1 twice to form a byte offset, moves it to a1, and calls two subroutines.
- `validate_structure_and_call_handler`: Checks whether the long at offset 12 of the structure in a1 equals 974; if so and the field at offset 28 is nonzero, it saves all registers, clears offsets 28 and 36 to zero, loads a library base from a global variable, calls the routine at offset 56 through that base, restores registers, and returns.
- `frag_tst_beq_bsr_subq_bne_rts`: Short code fragment that tests d1, then branches if the last result was zero, then calls frag_btst_beq_bne_rts, then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `create_filesystem_entry_from_path`: Measures a colon-separated path string in a loop starting at base size 44, rounds up to an 8-byte boundary, and allocates memory via the allocator.
- `allocate_copy_byte_string`: If d1 is nonzero it doubles d1 twice to get a byte count, allocates memory via another routine with that size, then copies bytes one at a time from the source pointed to by d1 into the allocated buffer using a dbra loop; if d1 was zero it calls the allocation routine instead and returns zero in d0.
- `concatenate_paths_with_separator`: Stores a null terminator at the destination buffer, then copies characters from the first source pointer until the terminator, inserting a slash if the last copied character is not a slash, and finally copies characters from the second source pointer until its terminator.
- `load_resource_into_sprite_node`: Doubles d1 twice for indexing, checks if offset 20 of the node equals 65534.
- `scan_path_string_for_colon`: Loads the Exec base from memory, reads a pointer at offset 276, then checks a long at offset 152 of that structure.
- `frag_movem_movea_move_beq_cmpi_bne_rts_2`: Short code fragment that saves registers on the stack, then copies a0 to a1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then compares d0 with 58, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_moveq_cmpi_bne_rts`: Short code fragment that loads 0 into d0, then compares d1 with an address, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `initialize_dispatch_table_and_cop`: Calls Exec FindTask to get the current task, then stores a pointer from d1 into offset 152 of the task structure if d1 is zero or its field at offset 20 is negative.
- `ensure_path_has_colon_suffix`: Calls the byte-string copy allocator, then scans the path stored at offset 44 of the returned structure for a null terminator.
- `tiny_clr_move_rts`: Small routine of 3 instructions that clears (a0), then copies d0 to d1, then returns.
- `frag_move_beq_rts_3`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then returns.
- `frag_moveq_lea_bsr_movea_move_rts`: Short code fragment that loads 10 into d0, then loads 2 into d1, then loads the address of a location in the code into a0, then calls frag_bsr_movea_move_sf_lea_bra, then copies d0 to a0, then copies d0 to a fixed memory address, then returns.
- `frag_move_beq_rts_4`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then returns.
- `initialize_nonvolatile_handler_table`: Calls a helper to allocate an 80-byte structure from a named table entry, stores the result in a global variable at offset 522, then writes four handler entries into the structure.
- `allocate_and_init_small_node`: Allocates 16 bytes in chip memory via the allocator.
- `frag_link_movem_lea_tst_beq_move_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then loads the address of the memory at an offset from a7 into a2, then tests the memory at a0, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then jumps to another point in the code.
- `frag_move_tst_beq_bra`: Short code fragment that copies 95 to the memory at a2 (advancing a2), then tests the memory at a1, then branches if the last result was zero, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2), then jumps to another point in the code.
- `allocate_and_copy_stack_frame`: Clears a byte, checks that the stack frame size exceeds 32 bytes (exits with an error if not), then calls a handler to get a size.
- `frag_move_beq_movea_bra`: Short code fragment that copies a0 to d0, then branches if the last result was zero, then copies the memory at an offset from a0 to a1, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `frag_link_movem_lea_tst_beq_move_bra_2`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then loads the address of the memory at an offset from a7 into a2, then tests the memory at a0, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then jumps to another point in the code.
- `frag_move_tst_beq_bra_2`: Short code fragment that copies 95 to the memory at a2 (advancing a2), then tests the memory at a1, then branches if the last result was zero, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2), then jumps to another point in the code.
- `populate_large_dispatch_table`: Allocates a large table of 1064 entries (each 4 bytes wide) and fills it with pairs of opcode word 20217 and handler addresses via repeated push-and-store sequences.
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
- `allocate_and_fill_word_table`: Doubles d0, adds 8 to it, and allocates that many bytes in fast memory.
- `update_dma_settings`: Saves the original value at address a2 on the stack, then uses a0 as a new base pointer.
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
- `frag_movem_movea_moveq_jsr_rts`: Short code fragment that saves registers on the stack, then copies a0 to a1, then loads 22 into d0, then copies a fixed memory address to a6, then calls another routine, then copies a location in the code to a6, then loads 0 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `open_input_device_and_send_io_request`: Checks a global flag to see if the input device is already open, then opens it by name using exec.OpenDevice.
- `dispatch_window_message_handler`: Checks the message type byte at offset 4 of the structure in a0: if it equals one, it calls a helper, sets up fields at offsets 20, 24, and 26 of the structure in a3 with values 1024 and two words from the source, then sends it via an Exec PutMsg call.
- `handle_window_move_message`: Checks that byte 4 of the message equals 2 and word 6 equals -1 (a move event).
- `set_message_port_fields`: Calls another routine and, if the result is zero, writes the constant 8 to the long field at offset 20 of the structure in a3, copies the word at offset 6 of the source pointer to the word field at offset 24, clears the word field at offset 26, and then calls a function through a pointer stored in a global variable.
- `frag_clr_bra`: Short code fragment that clears d1, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a2 to d1, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears d0, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `allocate_and_initialize_audiotrack_slot`: Scans up to 9 entries of 52 bytes each starting at a fixed global address, looking for one whose byte at offset 8 is not equal to 5.
- `initialize_audio_track_slot`: Stores d2 at offset 18 and byte value 5 at offset 8 of the structure in a3.
- `tiny_moveq_rts_7`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `dispatch_command_to_global_table`: Saves registers d1-d7/a0-a6, then uses a PC-relative address as a default target table if a0 is zero.
- `allocate_init_sprite_display`: Allocates 346 bytes of chip memory, fills it with sentinel values, copies sprite display parameters from a source structure into the new block, initializes sub-structures via helper routines, copies nine longwords between offsets within the block, and stores the result pointer into two global fields at offsets 56 and 60 of the base in a6.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_lea_move_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies the memory at a0 to d0, then copies 1 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_lea_move_subq_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then copies d0 to d1, then subtracts 1 from d1, then copies a0 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `frag_bsr_lea_move_subq_dbra_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a1, then copies d0 to d1, then subtracts 1 from d1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `load_view_with_fallback`: Saves all registers, then attempts to load a view with resource ID 1005 from one file name, and if that fails tries a second file name with the same resource ID. On success it loads the resulting view at address 29370 as 23 chunks of 256 bytes each, then releases the view structure.
- `initialize_message_port_struct`: Clears a block of memory, then fills a structure with values returned by two other routines and with fields copied from an input structure.
- `create_and_initialize_timer_device`: Checks a global pointer at address 26878; if zero, it allocates 56 bytes of fast memory via Exec AllocMem and stores the result in that global.
- `clear_message_port_and_free_memory_2`: Clears a field in a structure pointed to by a0, then calls library routines through a global table to free memory, delete a message port, remove a port, and invoke two further methods.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_lea_move_rts_2`: Short code fragment that copies the memory at an offset from a0 to a0, then loads the address of the memory at an offset from a0 into a0, then copies a0 to d0, then returns.
- `frag_lea_move_rts_moveq`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies a0 to d0, then returns, then loads 255 into d0, then returns, then copies the memory at an offset from a6 to d0, then returns.
- `invoke_library_functions_2`: Writes a computed value into a structure field at offset 34 and then calls three routines through pointers stored in a global table.
- `allocate_bitmap_planes_loop`: Reads width and height from offsets 0 and 2 of the structure in a0, multiplies them to get the plane size, reads a count from offset 5, then loops that many times calling AllocMem with MEMF_CHIP/MEMF_CLEAR (flags a fixed address) and storing each result pointer into successive longwords starting at offset 8.
- `frag_move_beq_movea_moveq_clr_dbra_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies d0 to a0, then loads 23 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `update_scroll_position_and_send_message`: Calls a helper routine, then stores values from registers d0, d1, d2, and d3 into offsets 74 through 81 of the structure in a0.
- `frag_move_beq_movea_jsr_movem_clr_rts`: Short code fragment that copies a6 to the stack, then copies a1 to the stack, then branches if the last result was zero, then copies the memory at an offset from a1 to d0, then copies the memory at an offset from a1 to a6, then calls another routine, then restores saved registers from the stack, then clears the memory at an offset from a1, then copies the top of the stack to a6, then returns.
- `update_audio_period_and_control`: Saves d1-d3, checks a word at offset 22 of a1 for zero to select between two audio channels (chip or Paula).
- `frag_tst_bne_moveq_rol_move_movea_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then loads 14 into d1, then rotates d1 left by 8, then copies 206 to d0, then copies the memory at an offset from a1 to a1 (2 times in a row), then jumps to another point in the code.
- `frag_moveq_rol_move_movea_and_rts`: Short code fragment that loads 15 into d1, then rotates d1 left by 8, then copies 142 to d0, then copies the memory at an offset from a1 to a1 (2 times in a row), then masks an indexed entry from a1 with d0, then returns.
- `tiny_moveq_rts_8`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_tst_beq_cmpi_moveq_bra`: Short code fragment that tests d0, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was zero, then loads 0 into d0, then jumps to another point in the code.
- `check_joystick_fire_buttons`: Initializes d0 with bit 28 set, tests bit 6 of the CIAA_PRA register and conditionally sets bits 16 and 17 in d0 based on a global word value.
- `read_joystick_and_configure_bits`: Starts with bitmask an address in d0, tests bit 7 of CIAA_PRA and conditionally sets bit 16.
- `frag_lea_moveq_movem_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then loads 6 into d1, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `set_bits_from_word_table`: Calls a helper routine with a table of six words, then iterates through the table reading each word.
- `frag_movem_move_btst_beq_bset_bra`: Short code fragment that saves registers on the stack, then copies the memory at a6 to d4, then copies d4 to d5, then tests bit 1 of d4, then branches if the last result was zero, then sets bit 0 of d0, then jumps to another point in the code.
- `frag_btst_beq_bset_lsr_eor_bra`: Short code fragment that tests bit 9 of d4, then branches if the last result was zero, then sets bit 1 of d0, then shifts d4 right by 1, then exclusive-ors d5 into d4, then tests bit 0 of d4, then branches if the last result was zero, then sets bit 2 of d0, then jumps to another point in the code.
- `frag_btst_beq_bset_movem_rts`: Short code fragment that tests bit 8 of d4, then branches if the last result was zero, then sets bit 3 of d0, then restores saved registers from the stack, then returns.
- `allocate_and_configure_device`: Allocates an IO request structure on the stack via exec, iterates over 8 entries checking bits in a bitmask table and writing zero or minus-one words to a pointer, then calls FindTask.
- `compare_two_signed_values`: Compares two signed bytes in d0 and d1, returning minus one if d1 is less than d0, plus one if d1 is greater, or zero if equal.
