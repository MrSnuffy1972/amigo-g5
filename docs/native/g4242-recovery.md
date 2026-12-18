# Game 4242 (leonardo (1989)(starbyte)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04242). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903728 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 228 of 228 named (0 author symbols), 228 of 228 described (120 by rule, 106 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 241 of 241 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 22528 bytes, 191 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3347 of 3347 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3380 |
| code | 14186 |
| data | 821650 |
| unused | 64512 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Leonardo (1989)(Starbyte).adf:bootblock | 1 | 129 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 438 | 23 |
| Leonardo (1989)(Starbyte).adf bytes 382976-405504 (code never loaded by a reference run) | 1 | 2780 | 191 |

## Cases handled

- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: custom-format (non-DOS) disk, 1632 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 241 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: bytes 382976-405504 look like code no run loaded: recovered position-independently (load address unknown)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: 1 logged loads cover 22528 bytes of the image
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: 9 track-loaded blocks found in recovered runtime segments and classified through them
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 2-65 (bytes 1024-33792) outside the filesystem hold data, not code (opcode density 0.057, entropy 5.84)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 70-91 (bytes 35840-47104) outside the filesystem hold data, not code (opcode density 0.028, entropy 4.79)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 96-154 (bytes 49152-79360) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.58)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 506-676 (bytes 259072-346624) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.10)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 682-715 (bytes 349184-366592) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.83)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 726-726 (bytes 371712-372224) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.39)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 796-817 (bytes 407552-418816) outside the filesystem hold data, not code (opcode density 0.029, entropy 4.76)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 822-850 (bytes 420864-435712) outside the filesystem hold data, not code (opcode density 0.058, entropy 4.65)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 852-858 (bytes 436224-439808) outside the filesystem hold data, not code (opcode density 0.051, entropy 3.87)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 861-887 (bytes 440832-454656) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.11)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 890-890 (bytes 455680-456192) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.53)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 902-1006 (bytes 461824-515584) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.71)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 1012-1354 (bytes 518144-693760) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.87)
- leonardo (1989)(starbyte)/Leonardo (1989)(Starbyte).adf: blocks 1364-1726 (bytes 698368-884224) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.48)
- 1 packed track region(s), 169472 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_dma_controller` (bootblock): Sets a bit in a hardware register, calls two routines for initialization, performs division and conditional operations, and manages a loop with bit testing and clearing. Kind: disk hardware check. Pass path: The routine modifies CIAB_PRB to toggle bit 2 (0x4), and continues execution only if certain conditions on track numbers and loop counters are met. A successful pass would proceed through the loop without triggering early termination or err.
- `update_dma_counter` (bootblock): Updates a counter in a global variable by incrementing it through a loop, with conditional exits based on the counter's value, and performs bit manipulation on another global variable. Kind: disk hardware check. Pass path: The check passes when the CIAB_PRB bit 2 (0x4) is set correctly, allowing execution to continue through the loop and eventually return normally. If the bit is not set, u0__sub_017C() is called, likely triggering a trap or abort mechanism..
- `frag_clr_eori_btst_beq_bsr_bra` (bootblock): Short code fragment that clears d3, then exclusive-ors 4 into a fixed memory address, then tests bit 2 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code. Kind: disk hardware check. Pass path: branch where (bVar1 & 4) == 0, i.e. the else path of the if statement, or the call to u0__sub_017C() is skipped.
- `initialize_dma_channels` (bootblock): Sets up multiple hardware registers related to disk and DMA control, including enabling specific DMA channels and configuring data transfer parameters. Kind: disk track sync check. Pass path: The routine initializes DMA channels and waits for a specific interrupt (INTREQR & 2), which suggests it's checking for a valid disk sync pattern. If the check passes, the code continues execution normally, but if it fails, it would likely .
- `frag_move_nop_dbra_rts` (bootblock): Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d6, then loops back while counting down d6, then returns. Kind: disk hardware check. Pass path: CIAB_PRB writes and delay loop proceed normally, indicating successful hardware verification.
- `fall_through_entry` (bootblock): Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own. Kind: disk hardware check. Pass path: branch taken when CIAB_PRB check passes (likely the 'beq.b an address' path in sub_007E).
- `frag_bclr_bset_move_dbra_bsr_rts` (bootblock): Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 7096 to d6, then loops back while counting down d6, then calls another routine, then returns. Kind: disk hardware check. Pass path: bra.b an address.
- `frag_btst_beq_bset_bsr_bra` (bootblock): Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code. Kind: disk hardware check. Pass path: the loop continues until bit 4 of CIAA_PRA is clear, then returns normally.

## Functions


### Leonardo (1989)(Starbyte).adf:bootblock

- `frag_nop_lea_move_dbra_jmp`: Short code fragment that pauses for one no-operation step (3 times in a row), then loads the address of a location in the code into a0, then copies 1023 to d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `initialize_system`: Disables interrupts by setting a specific bit in a hardware register, enters supervisor mode, and performs two sequential initialization operations with distinct parameters before ending.
- `initialize_dma_controller`: Sets a bit in a hardware register, calls two routines for initialization, performs division and conditional operations, and manages a loop with bit testing and clearing.
- `update_dma_counter`: Updates a counter in a global variable by incrementing it through a loop, with conditional exits based on the counter's value, and performs bit manipulation on another global variable.
- `frag_clr_eori_btst_beq_bsr_bra`: Short code fragment that clears d3, then exclusive-ors 4 into a fixed memory address, then tests bit 2 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_dma_channels`: Sets up multiple hardware registers related to disk and DMA control, including enabling specific DMA channels and configuring data transfer parameters.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d6, then loops back while counting down d6, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_bclr_bset_move_dbra_bsr_rts`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 7096 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decode_data_block`: Processes a data block by comparing specific values, extracting and transforming byte data using bit manipulation operations, then stores the result to an output buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `manage_audio_counter`: Increments a global counter, clears it when reaching six, calls another routine, and manages audio channel updates for three channels.
- `frag_lea_moveq_movea_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 14 into d0, then copies the memory at a0 (advancing a0) to a1, then clears the memory at a1, then loops back while counting down d0, then returns.
- `frag_lea_st_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then sets a fixed memory address to all ones, then clears the memory at an offset from a0 (4 times in a row), then clears a fixed memory address (3 times in a row), then returns.
- `frag_lea_sf_clr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address, then clears the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then returns.
- `find_maximum_value`: Iterates through a data structure to find the maximum byte value, increments it by one, and multiplies the result by 1024 before returning.
- `update_position_bounds`: Updates position values based on bounds checking and conditional arithmetic operations, then stores the result in a global structure.
- `frag_clr_move_lsr_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `update_position_values`: Reads position-related values from memory, performs conditional arithmetic operations based on bit shifts and comparisons, then updates corresponding memory locations.
- `update_audio_dma`: Configures audio DMA channels by setting bit 15 of the DMA control register and performs a delay loop of 250 iterations before returning.
- `update_object_state`: Updates object state using lookup tables based on type and position, then writes computed values to a structure and modifies global DMA control registers.
- `decode_pattern_data_2`: Processes compressed pattern data by decoding bits and copying bytes to output buffers, handling various control codes and bit manipulation.
- `clear_and_compare`: Clears a byte at a memory location, decrements a counter, and compares addresses with conditional branches based on the comparison results.
- `frag_cmpa_bcs_adda_bra`: Short code fragment that compares a1 with a0, then branches if the carry flag is set, then adds a4 to a1, then jumps to another point in the code.
- `decode_pattern_data`: Processes compressed pattern data by decoding bits and copying bytes to output buffers, handling various control codes and bit manipulation operations during decompression.
- `clear_and_branch`: Clears a byte at a memory location, decrements a counter, and performs address comparisons with conditional branches based on the comparison results.
- `frag_cmpa_bcs_adda_bra_2`: Short code fragment that compares a1 with a0, then branches if the carry flag is set, then adds a4 to a1, then jumps to another point in the code.
- `frag_btst_beq_and_addq_move_dbra_bra`: Short code fragment that tests bit 6 of d0, then branches if the last result was zero, then masks d0 with 63, then adds 6 to d0, then copies the memory just below a1 (moving a1 down) to the memory just below a2 (moving a2 down), then loops back while counting down d0, then jumps to another point in the code.
- `frag_and_addq_moveq_move_dbra_bra`: Short code fragment that masks d0 with 63, then adds 6 to d0, then loads 0 into d3, then copies d3 to the memory just below a2 (moving a2 down), then loops back while counting down d0, then jumps to another point in the code.
- `frag_move_moveq_addq_dbra_bra`: Short code fragment that copies the memory just below a1 (moving a1 down) to d3, then loads 0 into d0, then copies the memory just below a1 (moving a1 down) to d0, then adds 6 to d0, then copies d3 to the memory just below a2 (moving a2 down), then loops back while counting down d0, then jumps to another point in the code.
- `frag_movem_lea_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a0, then copies a fixed memory address to the memory at a0, then copies 25092 to a fixed memory address, then copies 32776 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to a fixed memory address, then returns.
- `update_interrupt_handler`: Configures interrupt settings, copies data from one memory location to another while decrementing a counter, then restores interrupt configuration before returning.

### Leonardo (1989)(Starbyte).adf bytes 382976-405504 (code never loaded by a reference run)

- `read_joystick_input_state`: Checks a byte at a fixed memory address against four values and branches to different handlers for each match.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_tst_bne_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `frag_moveq_bra`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 255 into d1, then jumps to another point in the code.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 1 into d1, then returns.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 250 to d0, then pauses for one no-operation step (2 times in a row), then loops back while counting down d0, then returns.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `start_audio_dma_playback`: Calls another routine with d0 set to 1, enables DMA by writing 1 to DMACON, then loads AUD0LCH from a2 and writes the length, period, and volume from d2, d3, and d4 into the corresponding audio registers.
- `frag_lea_moveq_move_swap_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a fixed memory address into a2, then loads 7 into d7, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a2, then swaps the halves of d0, then copies d0 to the memory at a2, then adds 8 to a2, then loops back while counting down d7, then returns.
- `copy_word_data_to_buffers`: Loops 32 times copying words from a source table at one address into a destination buffer while clearing a parallel array of words to zero, then repeats the same operation for a second source and destination pair at different addresses.
- `set_conditional_flag_bytes`: Writes 72 to a byte at offset 1 of a structure pointed to by a1, then tests a global variable and clears that byte to zero if the variable is nonzero.
- `frag_move_rts`: Short code fragment that copies 69 to a fixed memory address, then returns.
- `frag_movea_clr_rts`: Short code fragment that copies a fixed memory address to a4, then clears the memory at an offset from a4, then returns.
- `process_two_objects_and_tick_counters`: Loads a pointer from a global variable into a0, sets a4 to a table address and d7 to 0, then calls another routine; repeats with a second global pointer, a different table address, and d7 set to 1.
- `check_sprite_collision_and_fill_table`: Checks a status word at offset 80 of the structure in a0 against value 128 and bit 7, then loads coordinate pairs from two global structures into d4-d5 and d2-d3.
- `frag_tst_bne_cmp_ble_moveq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then compares d4 with d2, then branches if the comparison was less or equal, then loads 255 into d0, then jumps to another point in the code.
- `frag_cmp_ble_moveq_bra`: Short code fragment that compares d2 with d4, then branches if the comparison was less or equal, then loads 1 into d0, then compares d5 with d3, then branches if the comparison was less or equal, then loads 255 into d1, then jumps to another point in the code.
- `resolve_collision_and_write_offsets`: Compares d3 with d5, conditionally setting d1 to 1, then computes an index into a byte array at a global address from coordinates in d4 and d5 by adding 16, shifting right by 5, and scaling by 15.
- `fill_coordinate_pair_table_conditionally`: Tests d1 and a byte at offset in a2 indexed by d3 or d0, conditionally zeroing d1 or d0 before looping 32 times to write pairs of 16-bit values (d0 and d1) into the buffer pointed to by a4.
- `process_tile_grid_interaction`: Reads joystick input via a subroutine call, converts a pixel coordinate at offset 8 of a global structure into tile-grid indices by dividing by 32, and looks up a tile-type byte in a table at 35868.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory just below a2 (moving a2 down), then branches if the last result was zero, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then jumps to another point in the code.
- `store_coordinates_and_call_handler`: Loads a pointer from a global variable, shifts d0 and d1 left by 5 bits, stores the results as words at offsets 8 and 10 of the pointed-to structure.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d7 with 23, then branches if the last result was not zero, then copies 69 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_bra_2`: Short code fragment that compares d7 with 20, then branches if the last result was not zero, then copies 66 to a fixed memory address, then jumps to another point in the code.
- `handle_keypress_grid_action_2`: When register d7 equals 57 (ASCII '9'), adds 1000 to a global counter, calls a text-drawing routine with fixed parameters, divides a coordinate by 15, stores the result into a grid byte array via pointer a3, saves both quotient and remainder to globals, then draws a tile at position d4 and jumps onward.
- `handle_keypress_grid_action`: When register d7 equals 57 (ASCII '9'), adds 1000 to a global counter, calls a text-drawing routine with fixed parameters, divides a coordinate by 15 to compute row and column, stores a byte from a global variable into a grid at that position, saves the coordinates in globals, then jumps to another routine.
- `check_grid_cell_value`: Computes a grid cell address at offset 8B76 from d0, d1, and coordinates stored at offsets 8 and 10 of the structure in a0, then tests a global flag; if set and the cell value equals 54 decimal, it clears that byte, stores the computed coordinates into globals at 8B24 and 8B28, increments a counter at 8B60 by 250, calls a drawing routine with fixed parameters, then branches to another routine.
- `process_grid_cell_interaction`: Tests the grid cell value at (a3) against sentinel values, then if a global object pointer is available and its position offset is zero, stores d4 and d5 scaled left by 5 into the object's coordinate fields at offsets 8 and 10, sets sprite table pointers at offsets 54 and 76, clears animation state, increments a global counter, and calls a delayed routine with parameters from a fixed data block.
- `spawn_object_from_grid_cell`: Computes a grid cell address by adding d0 and d1 times 15 to a3, checks that the cell is not marked as occupied or empty, then verifies preconditions on the structure in a2 and a global flag before calling a sub-routine with fixed parameters (size 80, screen dimensions 1428 by 1016, count 64).
- `spawn_object_and_fill_coordinate_buffer`: Checks that a field at offset 8 of the structure in a2 is zero, a global byte is zero, and a byte pointed to by a3 is not -1; if so it stores that byte into the global variable and clears the source.
- `write_header_and_init_object`: Writes a fixed sequence of words and a longword (including the ASCII bytes for 'CH') into a buffer pointed to by a1, then reads a byte from a global variable into d0 and calls another routine.
- `fill_scaled_coordinate_pair_table`: Doubles d0 into d5 and d1 into d6 by left-shifting each by one bit, then loops 16 times writing the doubled values as pairs of 16-bit words into a fixed buffer at address 28974.
- `frag_moveq_bra_4`: Short code fragment that loads 0 into d5, then loads 0 into d6, then jumps to another point in the code.
- `decode_stored_coordinates_to_grid`: Reads two words from offsets 8 and 10 of a structure pointed to by a global variable, shifts each right by 5 bits to recover the original values.
- `clear_sentinel_bytes_then_process_entries`: Loops 149 times over a byte array starting at a fixed address, replacing any byte equal to 255 or 254 with zero.
- `write_tile_if_empty`: Reads two words from offsets 8 and 10 of a structure in a1, adds 16 to each, shifts right by 5, then computes a linear index by multiplying the second value by 15 and adding the first.
- `frag_cmpi_bne_not_clr_rts`: Short code fragment that compares a fixed memory address with 80, then branches if the last result was not zero, then inverts a fixed memory address, then clears a fixed memory address, then returns.
- `frag_cmpi_bne_not_beq_move_rts`: Short code fragment that compares a fixed memory address with 77, then branches if the last result was not zero, then inverts a fixed memory address, then branches if the last result was zero, then copies 15 to a fixed memory address, then returns.
- `frag_cmpi_bne_not_rts`: Short code fragment that compares a fixed memory address with 83, then branches if the last result was not zero, then inverts a fixed memory address, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_lea_move_cmpi_beq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 149 to d0, then compares the memory at a1 (advancing a1) with 54, then branches if the last result was zero, then loops back while counting down d0, then copies 80 to a fixed memory address, then returns.
- `compose_bitmap_layer_overlays`: Sets up five destination pointers spaced 19200 bytes apart and computes a scroll offset from two global variables.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (3 times in a row), then does the same 3 steps again, then returns.
- `frag_lea_move_clr_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 189 to d0, then clears the memory at a0, then clears the memory at an offset from a0 (4 times in a row), then adds 4 to a0, then loops back while counting down d0, then returns.
- `format_score_display_strings`: Loops 10 times copying null-terminated strings from a table of pointers into display buffers, then converts a longword value to five ASCII digits stored in reverse order at another buffer.
- `frag_dbra_move_rts`: Short code fragment that loops back while counting down d7, then copies a fixed memory address to a fixed memory address, then returns.
- `frag_btst_beq_rts`: Short code fragment that tests bit 5 of the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 9999 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `reset_game_state_variables`: Stores 7500 into a global variable, checks if a byte equals 66 to conditionally store 2250 instead.
- `frag_moveq_move_addq_bra`: Short code fragment that loads 0 into d0, then copies d0 to a fixed memory address, then adds 1 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_clr_rts`: Short code fragment that compares a fixed memory address with 240, then branches if the last result was not zero, then copies 69 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_subq_bne_tst_move_bra`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then copies 84 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 69 to a fixed memory address, then jumps to another point in the code.
- `scan_table_for_marker_byte`: Checks a global variable against 7000, then scans up to 149 consecutive bytes starting at a fixed address looking for the value 20; if found it jumps to another routine, otherwise it increments a row counter every 15 columns and returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to d2, then copies d2 to the memory just below a1 (moving a1 down), then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then returns.
- `fill_first_buffer_increment_wrap`: Loads a buffer address into a1 and checks if d0 equals 1; if so, loads a global accumulator and loops 8 times storing each incremented value as a word through a1, resetting the accumulator to 11 when it reaches 22.
- `fill_sequence_with_upper_wrap`: Checks if d0 equals -1 and branches to another routine if not, otherwise loads a global accumulator into d6 and loops 8 times storing each incremented value as a word through a1, resetting the accumulator to 0 when it reaches 11.
- `generate_doubling_sequence_with_bounce`: When d1 equals 1 it loads a global accumulator, then loops 8 times doubling the accumulator each iteration.
- `double_values_with_boundary_bounce`: When d1 equals -1, loops 8 times doubling a global accumulator, negating the velocity when it reaches 29 or -34, storing each result as a word into the buffer pointed to by a1, and finally writing the last value back to the global.
- `fill_second_buffer_increment_wrap`: Loads a second buffer address into a1 and checks if d0 equals 1; if so, loads a separate global accumulator and loops 8 times storing each incremented value as a word through a1, resetting the accumulator to 11 when it reaches 22.
- `fill_second_sequence_wrap`: Checks if d0 equals -1 and branches to another routine if not, otherwise loads a second global accumulator into d6 and loops 8 times storing each incremented value as a word through a1, resetting the accumulator to 0 when it reaches 11.
- `generate_doubling_sequence_alt_bounds`: When d1 equals 1 it loads a different global accumulator, then loops 8 times doubling it each iteration.
- `double_values_with_extended_bounds`: When d1 equals -1, loops 8 times doubling a global accumulator, negating it at boundaries 29 or -50, storing each result as a word into the buffer in a1; then if d0 is nonzero and d1 is not -1, writes the constant 30010 to offset 54 of the structure pointed to by a global pointer and clears the word at offset 52.
- `copy_interleaved_longword_rows`: Computes a source address from d0 by dividing by 10 for row offset and using the remainder times 4 for column offset into a table, then loops 32 times copying five longwords per iteration at byte strides of 7680 from the source to a fixed destination buffer, advancing source by 40 bytes and destination by 4 bytes each pass.
- `frag_move_nop_dbra_rts_3`: Short code fragment that copies 16384 to d7, then pauses for one no-operation step, then loops back while counting down d7, then returns.
- `frag_move_nop_dbra_rts_4`: Short code fragment that copies 8192 to d7, then pauses for one no-operation step, then loops back while counting down d7, then returns.
- `load_paired_byte_color_values`: Reads a word from a global variable, uses it as an index into a lookup table via a PC-relative base to fetch a byte, then stores that byte at two separate global addresses and also stores the byte plus 8 at offset 2 of each address.
- `copy_interleaved_byte_columns`: Reads a byte from one global table indexed by d2, shifts it right by 1 into another global, then computes a source address from a second table using division by 10 and loops 19 times copying three bytes per iteration at byte strides of 3800 from the source to a fixed destination buffer, advancing source by 40 bytes and destination by 44 bytes each pass.
- `frag_movea_cmpa_beq_bsr_bra`: Short code fragment that copies the memory at a1 (advancing a1) to a0, then compares a0 with 0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_cmpa_beq_bsr_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to a0, then compares a0 with 0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_cmpa_beq_bsr_bra_3`: Short code fragment that copies the memory at a1 (advancing a1) to a0, then compares a0 with 0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_beq_bsr_add_bra`: Short code fragment that loads 0 into d1, then loads 0 into d2, then copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d2, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then adds a fixed memory address to d1, then jumps to another point in the code.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_beq_bsr_add_bra_2`: Short code fragment that loads 0 into d1, then loads 0 into d2, then copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d2, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then adds 29 to d1, then jumps to another point in the code.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `sum_table_entries_by_index`: Reads two bytes sequentially from the buffer in a0 into d1 and d2, then reads another byte as an index into a global table at address 7d2e, accumulating that table entry into d3; if the index byte is zero it branches forward to exit.
- `frag_add_sub_moveq_move_beq_bsr_bra`: Short code fragment that adds 256 to d1, then subtracts d3 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then adds a fixed memory address to d1, then jumps to another point in the code.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `copy_and_initialize_sprite_blocks`: Reads a byte from a table at offset 32046 and stores it as a word into a global variable, then computes a source address in a large data area by dividing an index by 10 and combining row and column offsets.
- `initialize_structure_fields_from`: Waits in a loop until bit 14 of the word at offset 2 of the structure in a5 is clear, then stores a0 and a1 into four pointer fields, writes the constant 34 into four word fields, sets a longword to a color value, copies d4 and d5 into two word fields, and stores 1219 into another word field.
- `frag_bsr_tst_beq_subq_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `advance_index_with_table_wrap`: Increments a global counter, compares it against another global; if the counter exceeds that value it clears the counter, then reads a byte from a pointer in a global address list, increments the pointer, and if the byte is zero resets the pointer to the start of the list before branching onward.
- `frag_cmpi_bne_move_addq_bra`: Short code fragment that compares the memory at a1 with 255, then branches if the last result was not zero, then copies the memory at an offset from a1 to a fixed memory address, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_ext_bsr_rts`: Short code fragment that sign-extends d2, then calls another routine (2 times in a row), then returns.
- `expand_bytes_to_scaled_words`: Loops 19 times reading a byte from a table pointed to by a global pointer, multiplies it by 17, and stores the result as a word into a fixed buffer advancing by 8 bytes each iteration; then increments the global pointer and wraps it back to the table start when it reaches the end address.
- `frag_moveq_lea_bsr_adda_dbra_rts`: Short code fragment that loads 4 into d0, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then calls another routine, then adds 1408 to a2, then adds 1408 to a3, then loops back while counting down d0, then returns.
- `initialize_state_with_pointers`: Tests bit 14 of the status byte at offset 2 in a5 and returns if set; otherwise stores a3 at offset 80 and a2 at offset 84 of the structure, clears two words at offsets 100 and 102, sets a global long to -1, writes 60000 at offset 64, clears offset 66, and stores 1238 at offset 88.
- `decrement_nibble_arrays_with_borrow`: Loops over two parallel arrays pointed to by a3 and a4, calling a nibble-decrement routine on each 16-bit word (skipping null pointers) and storing the result back, repeating for 32 entries per pass.
- `clear_and_increment_nibble_arrays`: First clears 16-bit words at two parallel pointer arrays (a0 and a1), skipping null pointers, looping d7+1 times.
- `increment_nibbles_with_carry`: Takes two 16-bit values in d1 and d2, compares their low nibbles (bits 0-3), high nibbles (bits 4-7), and next byte (bits 8-11) individually; if a pair differs it increments that portion by the corresponding power of 16, then ORs all three parts together and returns the result in d0.
- `decrement_nibbles_with_borrow`: Takes a 16-bit value in d1, checks each of its three nibbles (bits 0-3, 4-7, 8-11) for zero; if a nibble is nonzero it subtracts one from that portion, then ORs the three parts together and returns the result.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to the memory at a0, then copies 2308 to a fixed memory address, then copies 32800 to the memory at an offset from a5, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at a0 to a fixed memory address, then returns.
- `check_tile_alignment_and_dispatch`: Reads two object pointers from a global table at offset 31846, checks that words at offsets 8 and 10 of each are nonzero, adds 16 to each coordinate, shifts right by 5 to compute tile-grid positions, and if both objects share the same tile position calls a function pointer from the third table entry.
- `check_bounds_call_routine`: Compares d0 against d4 (must be less or equal), d2 against d4 (must be greater or equal), d1 against d5 (must be less or equal), and d3 against d5 (must be greater or equal); if all four comparisons pass it saves all registers, calls the routine pointed to by a3, restores registers, and returns.
- `frag_tst_beq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `check_byte_pattern_set_flag`: Loads two absolute addresses into a1 and a2, then checks whether bytes at offsets 0, 1, 14, and 29 from the first address all equal 2; if they do it stores the value 67 (letter C) to a global byte at an absolute address, otherwise it returns.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `process_map_coordinates_with_counter`: Saves all registers, loads two coordinate globals and exits early if either is zero, otherwise reads a byte from a third global into d2 and calls a map-offset routine.
- `process_second_map_pair_counter`: Saves all registers, loads two different coordinate globals and exits early if either is zero, otherwise calls a map-region lookup routine using those coordinates.
- `or_combine_five_map_layers`: Computes a base offset into a large map data area at offset an address by dividing two input coordinates and combining row/column strides.
- `initialize_state_with_offset_pointer`: Adds d1 to a0 to form a pointer, tests bit 14 of the status byte at offset 2 in a5 and returns if set; otherwise stores 37554 at offset 80, a2 at offset 76, the computed pointer at offsets 72 and 84, clears offset 100, writes 36 at offset 98, 56 at offsets 96 and 102, sets a long at offset 68 to -1, writes 4042 at offset 64, clears offset 66, and stores 2050 at offset 88.
- `compare_two_map_layer_regions`: Computes base addresses into the map data area at offset an address for two input coordinates by dividing each by 10 and combining row (times 1280) and column (times 4) offsets.
- `initialize_state_with_two_pointers`: Tests bit 14 of the status byte at offset 2 in a5 and returns if set; otherwise stores a2 at offset 80, a0 at offset 84, writes 36 at offsets 100 and 102, sets a long at offset 68 to -1, writes 2544 at offset 64, clears offset 66, and stores 2050 at offset 88.
- `or_combine_and_process_map_layers`: Computes a base offset into the map data area at offset an address from two input coordinates using divide-by-10 row/column arithmetic.
- `initialize_state_with_pointer_constant`: Tests bit 14 of the status byte at offset 2 in a5 and returns if set; otherwise stores 37554 at offset 80, a2 at offset 76, a0 at offsets 72 and 84, clears offset 100, writes 36 at offsets 98, 96, and 102, sets a long at offset 68 to -1, writes 4042 at offset 64, clears offset 66, and stores 2050 at offset 88.
- `lookup_and_process_map_region`: Computes a combined index from two input coordinates using multiply-by-1920 and multiply-by-15 arithmetic, then reads a byte from a lookup table at offset 35868 to derive a map base offset into the data area at offset an address.
- `initialize_state_with_computed_pointer`: Adds d1 to a0 to form a pointer, tests bit 14 of the status byte at offset 2 in a5 and returns if set; otherwise stores a2 at offset 80, the computed pointer at offset 84, writes 36 at offset 100, 56 at offset 102, sets a long at offset 68 to -1, writes 2544 at offset 64, clears offset 66, and stores 2050 at offset 88.
- `frag_lea_move_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 47999 to d7, then clears the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `frag_lea_move_clr_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then copies 4000 to d7, then clears the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `frag_cmpi_bhi_lea_not_beq_bra`: Short code fragment that compares a fixed memory address with 1500, then branches if the comparison was higher (unsigned), then loads the address of a fixed memory address into a1, then inverts a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_lea_moveq_move_adda_dbra_bra`: Short code fragment that loads the address of a fixed memory address into a2, then loads 17 into d0, then copies the memory at an offset from a2 to the memory at an offset from a1 (4 times in a row), then copies the memory at a2 (advancing a2) to the memory at a1, then adds 40 to a1, then loops back while counting down d0, then jumps to another point in the code.
- `initialize_display_and_render_map`: Clears and masks display control registers across 18 rows spaced 40 bytes apart in a hardware register block at offset an address, masking byte 0 with 252 and byte 4 with 63 while zeroing bytes 1 through 3.
- `frag_lsr_add_addq`: Short code fragment that shifts d0 right by 4, then shifts d1 right by 4, then adds 182 to d0, then adds 3 to d1.
- `set_bits_in_bitmap_planes`: Computes a base address in a planar bitmap at absolute address by multiplying d1 by 40 and adding d0 shifted right by 3, then loops 5 times: if bit 0 of d7 is set it sets the bit at position (7 minus low 3 bits of d0) in the current byte, advances the pointer by 1280 bytes to the next bitplane, shifts d7 right by one, and repeats.
- `frag_moveq_move_addq_lea_bsr_bra`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then adds 1 to d0, then loads 2 into d1, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then loads 36 into d1, then loads 6 into d2, then jumps to another point in the code.
- `initialize_display_parameters`: Loads a value from a global variable into d0, sets d1 to 8 and a0 to a table at offset 95ba, then calls another routine.
- `frag_move_divu_ext_moveq_lea_bsr_bra`: Short code fragment that copies a fixed memory address to d0, then divides d0 by 50 (unsigned), then sign-extends d0, then loads 3 into d1, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then loads 29 into d1, then loads 6 into d2, then jumps to another point in the code.
- `frag_subq_move_divu_swap_clr_dbra_rts`: Short code fragment that subtracts 1 from d1, then copies 255 to the memory at a0, then divides d0 by 10 (unsigned), then swaps the halves of d0, then copies d0 to the memory just below a0 (moving a0 down), then clears d0, then swaps the halves of d0, then loops back while counting down d1, then returns.
- `frag_moveq_move_cmp_beq_bsr_addq_bra`: Short code fragment that loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 255, then branches if the last result was zero, then calls another routine, then adds 1 to d1, then jumps to another point in the code.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `copy_interleaved_byte_blocks`: Copies 8 rows of bytes from a source table at offset 42014 to a destination at offset 45e98, using d0 as a source row offset and d1/d2 as destination indices.
- `process_event_queue_messages`: Walks a linked list of structures pointed to by a global variable at offset 85ce.
- `frag_movem_movea_jsr_addq_bra`: Short code fragment that saves registers on the stack, then copies an indexed entry from a1 to a4, then calls the routine whose address is in a4, then restores saved registers from the stack, then adds 4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subq_bset_bra`: Short code fragment that subtracts 4 from the memory at an offset from a0, then sets bit 7 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_clr_bset_bra`: Short code fragment that clears the memory at an offset from a0, then sets bit 7 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_bsr_bra_6`: Short code fragment that calls another routine, then jumps to another point in the code.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `scan_and_match_byte_arrays`: Loops 149 times over two parallel byte arrays at offsets 8b76 and 8c1c.
- `clamp_coordinates_and_compute_offsets`: Clamps d0 to the range 0-159 and d1 to the range 0-96, stores them in globals at offsets 8b3c and 8b3e.
- `iterate_grid_calling_map_routine`: Loads a pointer to a byte table and iterates over a grid of 16 columns by 10 rows, reading each byte from the table.
- `frag_movem_movea_moveq_add_move_bne_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies the memory at a0 to a0, then loads 0 into d0, then adds the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to a0, then copies a0 to d1, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `unlink_node_from_doubly_linked_list`: Saves all registers, then walks a linked list starting from a global pointer at offset 8560.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `fix_backward_link_in_list_node`: Saves all registers, then checks if a1 is non-null.
- `frag_suba_move_movem_rts`: Short code fragment that subtracts a1 from a2, then subtracts 12 from a2, then copies a2 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `frag_cmp_bne_clr_adda_move_movem_rts`: Short code fragment that compares d0 with the memory at an offset from a0, then branches if the last result was not zero, then clears the memory at an offset from a0, then adds 12 to a0, then copies a0 to d0, then restores saved registers from the stack, then returns.
- `split_linked_list_node_in_half`: Takes a node in a0 and a size in d0, creates a new node at a0+d0 by copying the original's data pointer (offset 4) into it.
- `frag_move_btst_bne_rts`: Short code fragment that copies 33792 to the memory at an offset from a6, then tests bit 6 of the memory at an offset from a6 (2 times in a row), then branches if the last result was not zero, then copies 1024 to the memory at an offset from a6, then returns.
- `frag_move_subq_clr_rts`: Short code fragment that copies a1 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0 (2 times in a row), then subtracts 1 from the memory at an offset from a0, then clears the memory at an offset from a0, then copies the memory at a1 to the memory at an offset from a0, then returns.
- `frag_tst_beq_add_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then adds d1 to d1, then adds d2 to d2, then adds d1 to the memory at an offset from a0, then adds d2 to the memory at an offset from a0, then returns.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a0 to d1, then copies the memory at an offset from a0 to d2, then returns.
- `frag_move_rts_4`: Short code fragment that copies d1 to the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then returns.
- `process_sprite_list_from_index`: Saves all registers, loads the custom chip base address into a6, then checks a global flag; if zero it exits.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_sprite_display_registers`: Checks three flag bits at offsets 88-89 of the structure in a0 and exits early if any are set.
- `scan_buffer_dispatch_entries`: Checks a global flag; if nonzero, scans forward through a buffer at a fixed address looking for a terminator byte of 255, then reads the byte just before it as an index.
- `scan_buffer_for_entry_and_dispatch`: Scans forward from a global address looking for a byte equal to -1, then reads the byte just before that terminator.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_object_from_structure`: Validates flag bits at offsets 88 and 89 of the structure in a0, clears negative coordinate fields at offsets 8 and 10, then selects between two data tables based on a global flag.
- `decrement_timer_and_unlink_node`: Tests a byte at offset 45 of the structure in a0; if nonzero it decrements that byte and returns.
- `search_linked_list_shift_buffer`: Walks a linked list by following pointers from a2 until it finds a node matching the address in a0 or reaches null.
- `clear_buffers_and_reset_objects`: Loops 100 times copying a long from the address in a2 back one slot each iteration to clear a buffer.
- `update_sprite_frame_pointers`: Reads flag bits at offset 88 of the structure in a0 to decide whether to proceed, then resolves sprite animation frame pointers from a pointer table indexed by a word at offset 20 and stores computed screen coordinates and animation state into fields of the structure in a6.
- `copy_sprite_data_and_tick_frame`: Copies 32 sprite entries of interleaved word data from four source buffers into destination rows, computes screen coordinates by subtracting global scroll offsets and adding camera position, then calls a blitting routine four times to draw the sprites.
- `clear_frame_check_sentinel_word`: Clears the word at offset 50 of the structure in a0, then loads a pointer from offset 54 and exits if it is null.
- `frag_cmp_bne_move_addq_bra`: Short code fragment that compares d0 with 65532, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a0, then adds 4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmp_bne_clr_bra`: Short code fragment that compares d0 with 65535, then branches if the last result was not zero, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmp_bne_move_clr_bra`: Short code fragment that compares d0 with 65531, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmp_bne_movem_movea_jsr_addq_bra`: Short code fragment that compares d0 with 65529, then branches if the last result was not zero, then saves registers on the stack, then copies the memory at an offset from a1 to a4, then calls the routine whose address is in a4, then restores saved registers from the stack, then adds 6 to the memory at an offset from a0, then jumps to another point in the code.
- `process_script_commands_and_move`: Stores d0 into offset 20 of the structure in a0, advances a frame counter at offset 52 by two, then checks a tick counter at offset 66 against a threshold at offset 64 (optionally double-incrementing when a global variable is nonzero).
- `frag_cmp_bne_clr_move_bra`: Short code fragment that compares d1 with 65533, then compares d1 with 65531, then branches if the last result was not zero, then clears the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmp_bne_clr_move_bra_2`: Short code fragment that compares d1 with 65530, then branches if the last result was not zero, then clears the memory at an offset from a0, then copies an indexed entry from a1 to d2, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmp_bne_movem_movea_jsr_addq_bra_2`: Short code fragment that compares d1 with 65529, then branches if the last result was not zero, then saves registers on the stack, then copies an indexed entry from a1 to a4, then calls the routine whose address is in a4, then restores saved registers from the stack, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `apply_directional_movement_deltas`: Stores d1 into offset 70 and a word from a table indexed by d0 into offset 68 of the structure in a0.
- `compute_structure_geometry_fields`: Reads a word from offset 4 of the structure in a0, extracts the upper nibble as a base count and checks the lower nibble for zero; if nonzero it increments the count by one.
- `decrement_linked_sub_entry_counter`: Saves registers d0 and a0-a1, then tests whether a0 is zero.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_lea_move_bsr_cmp_beq_bra`: Short code fragment that loads the address of a fixed memory address into a3, then copies 255 to the memory at a3 (advancing a3), then calls another routine, then compares d0 with 255, then branches if the last result was zero, then copies d1 to the memory at a3 (advancing a3), then jumps to another point in the code.
- `tiny_move_rts`: Small routine of 2 instructions that copies 255 to (a3), then returns.
- `scan_table_for_max_byte_value`: Loads address of a table at a fixed memory location into a0 and reads successive bytes from it.
- `frag_movea_subq_move_bra`: Short code fragment that copies a0 to a1, then subtracts 1 from a1, then copies d1 to d0, then jumps to another point in the code.
- `frag_clr_lea_suba_move_rts`: Short code fragment that clears the memory at a1, then loads the address of a fixed memory address into a0, then subtracts a0 from a1, then copies a1 to d1, then returns.
- `collect_linked_list_byte_values`: Loads a global pointer into a0 and sets a1 to a fixed output buffer address.
- `set_sprite_control_byte_fields`: Clears the lower 3 bits of the control byte at offset 3 of the structure in a1.
- `search_table_for_matching_entry`: Loads a table base address into a0 and iterates up to 11 entries of 8 bytes each.
- `insert_entry_into_sorted_table`: Takes an index from d0 and computes a position within a table at a fixed address, with each entry being 12 bytes.
- `frag_movem_lea_moveq_btst_beq_move_dbra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 3 into d2, then tests bit d2 of d0, then branches if the last result was zero, then copies d1 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `frag_lea_moveq_movea_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads 14 into d0, then copies the memory at a0 (advancing a0) to a1, then clears the memory at a1, then loops back while counting down d0, then returns.
- `frag_lea_st_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then sets a fixed memory address to all ones, then clears the memory at an offset from a0 (4 times in a row), then clears a fixed memory address (3 times in a row), then returns.
- `frag_lea_sf_clr_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address, then clears the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then returns.
