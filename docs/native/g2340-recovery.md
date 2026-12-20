# Game 2340 (blades of steel (1990)(novotrade)[cr pna][a3]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02340). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (927376 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 39 raw-word lines |
| Functions named and described | pass, 340 of 340 named (0 author symbols), 340 of 340 described (104 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3234 of 3234 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 13824 bytes, 57 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8701 of 8701 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 14610 |
| code | 54272 |
| data | 825718 |
| padding | 8 |
| unused | 32768 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf:bootblock | 1 | 31 | 1 |
| logged disk load from Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf boot-block load | 1 | 85 | 2 |
| logged disk load from Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf boot-block load | 1 | 424 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 241 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1650 | 55 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5131 | 199 |
| Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf bytes 11264-25088 (code never loaded by a reference run) | 1 | 1139 | 57 |

## Cases handled

- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: custom-format (non-DOS) disk, 1677 non-empty blocks: matched against track-loaded segments
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: the boot block reads 11264 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: the boot block reads 4096 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- runtime segment an address: 131 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1026 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2077 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: bytes 11264-25088 look like code no run loaded: recovered position-independently (load address unknown)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: 4 logged loads cover 30208 bytes of the image
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: 49 track-loaded blocks found in recovered runtime segments and classified through them
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 60-108 (bytes 30720-55808) outside the filesystem hold data, not code (opcode density 0.038, entropy 6.36)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 147-158 (bytes 75264-81408) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.58)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 160-180 (bytes 81920-92672) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.54)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 182-219 (bytes 93184-112640) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.26)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 221-235 (bytes 113152-120832) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.49)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 237-266 (bytes 121344-136704) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.81)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 268-282 (bytes 137216-144896) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.58)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 284-297 (bytes 145408-152576) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.84)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 299-369 (bytes 153088-189440) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.32)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 372-383 (bytes 190464-196608) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.71)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 387-482 (bytes 198144-247296) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.32)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 485-919 (bytes 248320-471040) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.74)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 922-934 (bytes 472064-478720) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.58)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 937-948 (bytes 479744-485888) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.40)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 952-964 (bytes 487424-494080) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.05)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 967-979 (bytes 495104-501760) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.14)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 982-1103 (bytes 502784-565248) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.30)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 1105-1119 (bytes 565760-573440) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.27)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 1121-1139 (bytes 573952-583680) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.46)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 1149-1168 (bytes 588288-598528) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.04)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 1178-1183 (bytes 603136-606208) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.06)
- blades of steel (1990)(novotrade)[cr pna][a3]/Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf: blocks 1193-1737 (bytes 610816-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.94)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `pulse_drive_control_bit` (Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf boot-block load +an address to an address (4096 bytes)): Sets bit seven and one bit selected by the input's low two bits in a control word, clears the selected bit after a delay loop, and sets the word to all ones. Kind: Boot-block disk check (motor-off / disk-presence verification). Pass path: Motor-off boot-block check: routine stops the disk motor, waits for it to settle, then re-reads the boot block from the hardware (CIAB_PRB / disk controller) to verify the disk is still present and correctly positioned. A successful check r.
- `manipulate_cia_registers` (Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf boot-block load +an address to an address (4096 bytes)): Performs bitwise operations on CIAB_PRB based on a value derived from D0, loops 256 times to clear a bit, and conditionally modifies CIAA_PRA and CIAB_PRB before calling another routine. Kind: disk hardware/timing check. Pass path: bmi.b an address.

## Functions


### Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf:bootblock

- `load_boot_image_via_doio`: Issues a chain of exec device I/O requests with DoIO to fetch the boot data, then writes the interrupt and DMA disable mask to the global control register and copies a 4 KB block of the loaded image to low memory.

### logged disk load from Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf boot-block load

- `seek_track_find_sync`: Compares the requested track with the current track and, when they differ, steps the drive head toward it, then reads raw data until the disk sync marker appears.
- `copy_words_from_offset`: Copies a block of words from a source address made of a stored base plus an offset into the destination pointer, with the word count taken from the data register.
- `decode_mfm_sector_bits`: Decodes MFM-encoded data over ten passes.
- `skip_to_disk_sync_word`: Advances through raw disk data until the disk sync marker is found, then skips any further consecutive sync markers, leaving the read pointer on the first non-sync word.
- `step_head_to_track`: Steps the drive head one track at a time toward the target track, setting the direction bit in the disk control port before each step and updating the stored track count until the current track matches the target.
- `wait_disk_block_complete`: Polls the cached interrupt request value until the disk block complete flag is set, then clears that flag by writing it back to the interrupt request register.
- `wait_drive_ready_after_delay`: Runs a short countdown delay loop and then polls the disk ready bit of the CIA port until the drive reports ready.
- `recalibrate_head_to_track_zero`: Steps the drive head outward one track at a time while the track zero sensor bit in the CIA port is still set, then resets the stored track count to zero.
- `wait_disk_index_flag`: Polls the CIA B interrupt control register until its disk index flag bit is set, then returns the value passed in.
- `pulse_drive_select_bit`: Sets one bit of a CIA B port chosen from the low two bits of its input, holds it through a fixed delay loop, clears it, then calls a routine and clears a state word.
- `pulse_drive_control_bit`: Sets bit seven and one bit selected by the input's low two bits in a control word, clears the selected bit after a delay loop, and sets the word to all ones.
- `manipulate_cia_registers`: Performs bitwise operations on CIAB_PRB based on a value derived from D0, loops 256 times to clear a bit, and conditionally modifies CIAA_PRA and CIAB_PRB before calling another routine.
- `wait_for_vposr`: Loops until the value in the video beam position register equals 160, decrementing a counter for a total of 400 iterations before returning.
- `manage_disk_operations`: Checks a bit in CIAA_PRA and enters a loop that calls several routines to pulse drive bits, wait for status, select a drive, read a track, step the head, and pulse a control bit.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `search_table_for_value`: Calls another routine, loads a value from a buffer, and enters a loop to compare this value against entries in a table at an offset from a pointer in a1, potentially calling another routine if a match is found.
- `increment_and_check_global`: Loads a longword from a table using an offset, increments a register, and if a global variable is negative, calls another routine before returning the incremented value.
- `read_and_update_global`: Calculates a value based on a pointer at offset 1532, calls a routine to read a track, and updates a global variable if the new value is larger than the current one.
- `read_tracks_in_loop`: Calls another routine to select a drive and read a track, then enters a loop that calls another routine to copy words from an offset until a counter reaches zero.
- `stop_disk_motor_2`: Sets register d0 to zero and calls a routine to stop the disk motor.
- `load_long_value`: Loads a 32-bit value from a global variable into register d0 and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_and_manage_game_state`: Initializes several global variables and a structure in a4, then enters a loop that manages a sequence of three sub-states.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `update_input_table_and_status`: Reads a byte from a hardware register and uses it to either increment or clear a 16-bit word in a table at an offset calculated from a parameter.
- `check_input_status`: Calls another routine twice to retrieve bytes, stores them in a table, and if a specific bit pattern is found in the combined bytes, sets a byte at a specific offset to 255.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hunk_relocation_data`: Clears several 16-bit fields in a structure, populates a table with specific constants, and uses a counter to determine a dispatch value.
- `frag_clr_jsr_addq_bra`: Short code fragment that clears the stack, then calls another routine, then adds 2 to a7, then jumps to another point in the code.
- `frag_clr_move_jsr_addq_bra`: Short code fragment that clears the stack, then copies the memory at an offset from a4 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_jsr_addq_bra`: Short code fragment that copies 1 to the stack, then calls another routine, then adds 2 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_2`: Short code fragment that copies 1 to the stack, then copies the memory at an offset from a4 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_3`: Short code fragment that copies 2 to the stack, then calls another routine, then adds 2 to a7, then jumps to another point in the code.
- `update_fragment_state_and_dispatch`: Checks a 16-bit value at a negative offset from a4; if non-zero, it pushes the value 3 and a byte from a negative offset onto the stack to call another routine, then stores the result back to that offset; otherwise, it pushes the value 2 and the same byte to call another routine and stores the result.
- `dispatch_fragment_state_updates`: Updates a state variable by calling another routine and then executes a series of conditional calls to a dispatch table based on a counter and various flags in a structure pointed to by a4.
- `dispatch_state_dependent_function_calls`: Checks a byte at a specific offset in a structure to determine which function pointer to call from a table, using an index derived from adding a byte and a word from the structure.
- `frag_jsr_move_bra`: Short code fragment that calls another routine, then copies 65535 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_4`: Short code fragment that copies 3 to the stack, then calls another routine, then adds 2 to a7, then jumps to another point in the code.
- `increment_character_state`: Increments a 16-bit counter in a global structure and performs a jump table dispatch based on the counter's value.
- `update_character_state`: Increments a 16-bit counter in a global structure and performs a jump table dispatch based on the counter's value.
- `update_structure_state_and_dispatch`: Increments a 16-bit counter in a structure and uses its value to perform a jump table dispatch.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (subq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (subq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (subq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `frag_subq`: Short code fragment that subtracts 7 from the top of the stack (5 times in a row), then subtracts 7 from d0.
- `frag_subq_2`: Short code fragment that subtracts 7 from the top of the stack (5 times in a row), then subtracts 7 from d0.
- `update_fragment_interpolation`: Sets a bit in a status byte based on a parameter and performs interpolation between four 16-bit values retrieved from a table.
- `fall_through_entry_10`: Entry point part-way through straight-line code: runs one instruction (subq.b) and then falls through into the code that follows, with no return of its own.
- `parse_and_store_string_data_2`: Calculates an offset into a data table using a parameter, retrieves four 16-bit values, and stores two modified values and two raw values into a global structure.
- `initialize_shuffle`: Initializes a shuffle sequence by setting up a table with sequential values and updating global variables based on a random seed.
- `shuffle_bytes`: Shuffles bytes in a table using indices derived from a global word value, then updates multiple global variables with computed results based on bitwise operations.
- `update_fragment_state`: Increments a counter in a structure and updates status flags based on bitwise manipulations of input bytes.
- `fall_through_entry_11`: Entry point part-way through straight-line code: runs one instruction (subq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_12`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_13`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_14`: Entry point part-way through straight-line code: runs one instruction (subq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_15`: Entry point part-way through straight-line code: runs one instruction (subq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_16`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_17`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_18`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_19`: Entry point part-way through straight-line code: runs one instruction (subq.b) and then falls through into the code that follows, with no return of its own.
- `update_structure_offsets`: Checks a global variable and, if non-zero, performs arithmetic on values from a structure to update several 16-bit fields within that same structure using scaling and conditional offsets.
- `calculate_coordinate_offsets`: Calculates and stores coordinate values into a structure pointed to by a2 based on bit tests of a global variable and arithmetic involving values from a4 and a5.
- `parse_and_store_string_data`: Clears twelve bytes in a global structure and then parses strings from a data table into a secondary buffer using arithmetic offsets and multiplication.
- `process_bit_flags`: Performs a loop that checks bit flags in a byte from a4, updates a global variable, and calls another routine to perform memory operations or bitwise toggling.
- `clear_hunk_bits`: Loops 20 times to clear the most significant bit of 16-bit words at offsets within a table pointed to by a0.
- `frag_move_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a4, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_asl_move_jmp`: Short code fragment that shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then copies the memory at an offset from a5 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_cmp_bne_move_jsr_addq_bra`: Short code fragment that compares d4 with 6, then branches if the last result was not zero, then copies 12 to the stack, then calls another routine, then adds 2 to a7, then jumps to another point in the code.
- `set_hunk_bits`: Calls another routine and then loops to set the most significant bit of 16-bit words at offsets within a table pointed to by a0, finally storing a byte from a5 into a4.
- `update_structure_elements`: Writes four 16-bit values into a structure pointed to by a2 at specific offsets, using values from a5 and a4.
- `update_structure_elements_2`: Calculates two new 16-bit values by adding constants to values from a structure, stores them in the structure, and calls another routine twice with different parameters to update a second structure.
- `clear_table_entries`: Loops 120 times to clear 16-bit words at offsets within a table pointed to by a0.
- `call_other_routines`: If the input is not 1, it calls another routine and then calls it again, returning the result of the second call.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_conditional_jump`: Calls another routine, and if the result is not negative one, calls a second routine with three parameters before returning a value.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `copy_swapped_values`: Loops 8 times to copy and swap 16-bit values between two structures pointed to by a2 and a3 using a value from a4.
- `frag_movem_lea_move_dbra_pea_jsr_addq_r`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a4 into a0, then copies 15 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then pushes the address of the memory at an offset from a4 onto the stack, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then returns.
- `frag_jsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (6 times in a row), then returns.
- `perform_blitter_loop`: Iterates through a table to set up blitter parameters and calls a routine to perform transfers, then waits for a DMA bit to clear and writes a value to a hardware register.
- `sort_and_copy_data`: Performs complex data manipulation including a loop to add values to a table, a conditional loop to sort elements in a table, and a final loop to copy longwords from one table to another.
- `configure_blitter_parameters`: Iterates through a table of data to calculate and populate a blitter control structure, performing complex arithmetic to determine destination addresses, area sizes, and bitmask values based on entries in a secondary table.
- `frag_btst_bne`: Short code fragment that tests bit 6 of a fixed memory address (2 times in a row), then branches if the last result was not zero, then tests bit 6 of a fixed memory address (2 times in a row), then branches if the last result was not zero.
- `setup_blt_registers`: Copies various values from a structure pointed to by a2 into the hardware bitplane and block transfer registers.
- `update_graphics_mode_fields_2`: If a value in a global variable is non-negative, it calls two routines to initialize graphics fields, then enters a loop to call another routine and store its result in a global variable.
- `copy_table_entry_to_buffers`: Reads three 16-bit values from a table entry chosen by flag bits and stores them into two parallel buffers at an offset, substituting all-ones for one value when a flag bit is set.
- `advance_frame_counter_and_call`: Calls two routines, increments a 16-bit counter in a global variable, then calls a third routine.
- `write_longword_pairs_to_buffers`: Writes a pair of 32-bit values, as high and low words, into two parallel buffers, then writes a second pair eight and twelve bytes further on.
- `init_sprite_position_from_table`: Looks up a base value in a table indexed by a short entry, adds a second value from the same entry and stores the sum.
- `setup_paired_buffer_objects`: Initializes an object's fields with a size and an offset, computes two buffer addresses at fixed distances, and calls a routine twice to program them.
- `clamp_offset_adjusted_value`: Subtracts a stored offset from each of two values when the matching bit in a flag word is set.
- `write_sprite_control_bytes`: Computes a start value from an input and writes it and derived bytes into two control buffers.
- `setup_graphics_operation_fields`: Initializes a block of fields for a graphics operation, calls routines to compute an address and a size, and combines a shifted value with a constant into a size field before setting a mode field.
- `update_graphics_mode_fields`: Checks bits in a global variable to determine if it should update a graphics structure with a specific size field and call a routine, potentially adding an offset to a buffer address.
- `setup_and_run_blitter`: Calculates a destination address using values from a4, populates a structure at offset -26982 of a4 with blitter parameters, calls a routine to perform the transfer, and waits for a DMA bit to clear.
- `setup_and_run_blitter_alt`: Calculates a destination address using values from a4, populates a structure at offset -26982 of a4 with different blitter parameters, calls a routine to perform the transfer, and waits for a DMA bit to clear.
- `initialize_graphics_buffers`: If a value at a specific offset in a4 is non-negative, it sets a field in a structure, calls another routine to setup graphics fields, calls another routine to initialize sprite positions, and calls another routine to setup paired buffer objects.
- `write_longword_into_double_buffers`: Reads a 32-bit value through a pointer table and writes its high and low words into two parallel buffers at an offset computed from a stored position.
- `configure_cia_timer_and_interrupts`: Writes a sequence of constants to the CIA A timer and interrupt control registers and then to the interrupt enable register, with one call.
- `handle_cia_interrupt`: Reads a byte from the CIAA interrupt control register and checks a 16-bit value at an offset from a4 and a 16-bit value at another offset from a4.
- `handle_interrupt_and_update_state`: Checks a bit in the interrupt request register, then performs a series of conditional updates to various 16-bit and 8-bit values at offsets from a4, calls several other routines, and finally writes a value to the interrupt acknowledge register before returning via an exception return.
- `frag_tst_bra`: Short code fragment that tests the memory at an offset from a4, then jumps to another point in the code.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_tst_bmi_move_movem_bra`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was negative, then copies 0 to the memory at an offset from a4, then saves registers on the stack, then jumps to another point in the code.
- `copy_longword_chain_to_cop`: Moves several longwords from a stack-based chain to another location, stores one of these values into a cop register, and sets another cop register to zero if a condition is met.
- `compute_position_deltas_and_copy`: Computes the differences between current and previous coordinate fields, copies several fields into their companion fields, and clears a counter.
- `fill_column_cells_with_ff`: Computes a table address from a pair of 16-bit inputs, calls one routine, then writes all ones to eight bytes spaced 44 bytes apart in the table.
- `fill_cells_in_nested_loop`: Clears two 16-bit values in a4, then executes nested loops that call another routine to fill column cells, using values from a stack-based structure to control the iteration counts.
- `build_blitter_graphics_tables`: Populates several memory tables with interleaved coordinate or color data through multiple loops, then updates the copper list, clears the blitter control registers, and enables DMA channels.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `update_coordinate_and_status`: Clears two 32-bit values in a structure pointed to by a4, compares two 32-bit values formed by swapping two 16-bit words from that structure, and if they are not equal, updates a status field and potentially modifies a 16-bit value at an offset from a4 based on bit tests and comparisons.
- `frag_btst_beq_move_bra`: Short code fragment that tests bit 2 of d2, then branches if the last result was zero, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `update_cell_counter`: Tests a 16-bit word at offset -20736 from a4; if zero, it writes d0 to offset -20730 of a4, modifies d2 by masking with 3 and setting bit 2, writes 0 to a1 and 1 to offset 2 of a1, decrements a 16-bit value at offset -20748 of a4, and if the result is negative, sets that value to 0.
- `frag_btst_beq_andi_move_bra`: Short code fragment that tests bit 2 of d4, then branches if the last result was zero, then masks d2 with 3, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_btst_beq_move_bra_2`: Short code fragment that tests bit 3 of d2, then branches if the last result was zero, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `reset_cell_loop_then_mark_2`: Tests a 16-bit value at an offset from a4, and if zero, performs several 16-bit writes to a4 and a1, calls another routine, and then performs conditional 16-bit writes based on the results of swapping and comparing d0 and d1.
- `frag_andi_bset_move_tst_beq_bra`: Short code fragment that masks d2 with 12, then sets bit 1 of d2, then copies the memory at an offset from a4 to the memory at an offset from a4, then copies d2 to the memory at an offset from a4 (2 times in a row), then tests the memory at an offset from a4, then branches if the last result was zero, then copies 0 to the memory at an offset from a4, then jumps to another point in the code.
- `modify_offset_data`: Loads a 16-bit word from offset -20744 of a4 and checks if bits 2 and 3 are clear; if so, it loads a 16-bit word from offset -20728 of a4, clears that location, checks bit 2 of the loaded value, and if set, writes 0 to a1 and 1 to offset 2 of a1, decrements a 16-bit value at offset -20732 of a4 twice, and if the result is negative, sets that value to 0.
- `update_offset_values_2`: Tests bit 3 of d0, and if set, writes several 16-bit values to a1, calls another routine, and then performs conditional 16-bit writes to a4 based on the value of a global variable.
- `update_offset_values`: Checks a bit in a global variable and, if set, modifies a value in d2 by adding or subtracting 16, then stores the result in a global variable.
- `update_position_with_bounds`: Checks if a value is positive, then adjusts two 16-bit coordinates based on bitwise direction flags, clamps them to specific ranges, and stores a derived 16-bit value at a new offset before calling another routine.
- `reset_cell_loop_then_mark`: Clears a pending flag if set, computes a table index from position values, and calls two routines repeatedly until one returns zero.
- `program_blitter_three_rows`: Loops three times, waiting for the blitter to be idle each time, and writes the blitter control, mask, modulo, pointer and size registers.
- `program_blitter_three_rows_swapped`: Loops three times, waiting for the blitter to be idle each time, and writes the blitter control, mask, modulo, pointer and size registers.
- `calculate_address_offsets`: Calculates new values for a2 and a3 using d2, d3, d5, and d6 through multiplication, bit shifting, and addition with a global variable.
- `copy_32_bytes_strided_destination`: Copies 32 bytes from a source pointed to by a3 into a destination pointed to by a2, using fixed offsets for each byte that follow a strided pattern across two distinct memory regions.
- `write_four_positions_to_lists`: Writes four 32-bit positions into each of two output lists, each position being a base offset plus a stored value adjusted by a small amount.
- `wait_for_flag_then_clear`: Busy-waits until a state flag becomes nonzero, then clears it.
- `program_blitter_from_table_entry`: Loads a value from a table selected by its input, waits until the blitter is idle, then writes a set of blitter registers with constants and offsets.
- `copy_and_process_data`: Copies bytes from a source table to a destination table using a loop, then performs a second loop that copies words from a table to a destination while calculating a value based on division and multiplication.
- `copy_32_words_three_destinations`: Copies 32 words from an input block into three destinations: two state structures and a fixed table in the object.
- `frag_movem_movea_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to a0, then copies the memory at a0 to a0, then copies 29040 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `load_and_copy_structure`: Decrements a global counter and, if it reaches zero, calls another routine, then calculates an offset to copy three words from a table into a local structure and calls copy_32_words_three_destinations.
- `write_calculated_positions`: Copies several values from the stack to global variables, calculates a new value by shifting and masking a global word, and calls write_four_positions_to_lists.
- `frag_move_rts`: Short code fragment that copies 65535 to the memory at an offset from a4, then returns.
- `frag_move_rts_2`: Short code fragment that copies 0 to the memory at an offset from a4, then returns.
- `reset_state_fields_to_defaults`: Sets four longwords to all ones, clears several 16-bit fields in two tables and a state flag, and sets a counter to one.
- `read_timer_values`: Reads bytes from CIAA and CIAB timer registers to construct two 32-bit values, which are then stored in global variables.
- `process_keyboard_input`: Reads a byte from the keyboard serial register, performs bitwise operations to transform it, stores the result in a global variable, and toggles a bit in a CIAA control register.
- `test_key_and_set_flag`: Compares a word at an offset from a4 to a constant and checks a byte at an offset from a4, and if a specific byte in d0 matches a constant, stores a byte at an offset from a4.
- `calculate_and_copy_words_2`: Calls another routine to increment a counter in a4, and if the counter is not equal to a specific byte, executes a loop that copies 32 words from one location to another.
- `reset_counter_and_fill`: Checks if a 16-bit value at an offset from a4 is non-negative, and if so, sets it to negative one and executes a loop that calls another routine 15 times.
- `calculate_and_copy_words`: Runs a loop 31 times to calculate three scaled values from a word in a0 using another routine, stores them in a table at offset -20568 of a4, and then calls a routine to copy 32 words from that table.
- `frag_and_mulu_divu_lsl_or_rts`: Short code fragment that masks d1 with 15, then multiplies d1 by d7 (unsigned), then divides d1 by 15 (unsigned), then shifts d2 left by 4, then merges d1 into d2, then returns.
- `frag_movem_movea_lea_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a4 into a1, then copies 31 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `initialize_global_pointer_tables`: Calculates a base address and populates numerous global variables with various offsets and pointers derived from that base.
- `process_conditional_list_entries`: Computes a 16-bit value from two bytes at an offset of a pointer in a4, then checks a flag at offset 16 of a5 to conditionally call a routine twice with specific arithmetic offsets, calls four other routines, and if the flag is set, calls the same routine twice more with the same arithmetic offsets.
- `execute_conditional_sequence`: Calls a routine with a constant, then checks a 16-bit value at offset 8 of a5 to conditionally call another routine and a third routine, repeats this check, and calls three more routines before returning.
- `execute_multiple_subroutines`: Calls six different subroutines in sequence and then returns.
- `dispatch_audio_commands`: Iterates through a table, calls a subroutine to process each entry, and performs multiple conditional calls to various subroutines to update values in a structure.
- `frag_move_jsr_pea_addq_bra`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a4 (2 times in a row), then calls another routine, then pushes the address of the memory at an offset from a4 onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `fill_and_copy_data`: Calls two subroutines with specific parameters, copies two longwords to a destination, and then calls a third subroutine.
- `initialize_and_fill_structure`: Copies two words from a structure to the stack, calls a subroutine, copies two longwords to a destination, and calls another subroutine.
- `populate_data_table`: Executes a loop that calculates and writes several different word values into a table at specific offsets derived from a counter.
- `update_specific_table_entries`: Copies two longwords to a destination, calls a subroutine, and then calls another subroutine with two words on the stack.
- `process_audio_parameter_list`: Copies several longwords to a destination, calls multiple subroutines to perform bitwise OR operations on the results, and then calls a final subroutine.
- `frag_pea_jsr_addq_bra`: Short code fragment that pushes the address of the memory at an offset from a4 onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_jsr_addq_bra_2`: Short code fragment that pushes the address of the memory at an offset from a4 onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `execute_complex_sequence`: Calls several routines using offsets from a4, performs bitwise OR operations on the results stored in d4, stores two longwords from a4 into new locations, and calls several other routines with specific word constants on the stack before calling another routine with a value from a4.
- `frag_move_pea_jsr_addq_or_bra`: Short code fragment that copies 4 to the memory at an offset from a4, then copies the memory at an offset from a4 to the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then merges d0 into d4, then calls another routine, then jumps to another point in the code.
- `process_multiple_data_points`: Sets a word at an offset from a4 to 4, performs five consecutive calls to a routine using pointers from a4 and ORs the results into d4, calls another routine, and then calls two different routines with the constants 1 and 2 on the stack.
- `copy_table_and_dispatch`: Copies words from a source table to a destination table in a loop, then executes a jump table based on a value in a register.
- `copy_table_data`: Copies four 16-bit values from a table to a destination structure using offsets derived from two other values, then enters a loop to copy eight 16-bit values from a second table to the destination structure.
- `process_complex_command_sequence`: Copies words from a table to a destination using a loop, then executes a series of conditional branches to call various subroutines based on a command value from a structure.
- `update_flagged_byte_loop`: Copies a byte from an offset of a4 to the stack, then if a byte at another offset of a4 is non-zero, it sets that byte to all ones, calls a routine, and checks a bitmask against two bytes at offsets of a4 to conditionally clear them and loop back.
- `decrement_and_copy_blocks`: Copies a byte from a5 to a4, then decrements several 16-bit values at offsets from a4 and calls another routine if certain conditions are met.
- `initialize_display_and_run_main_loop`: Clears 32 word entries of a table at offset 13862 from a4 to 65535, copies that table via a helper routine, then issues four blitter setup commands with chip resource tags 24, 99, and 25 (decimal) before entering a main loop.
- `render_display_frames_in_loop`: Runs a repeating loop that dispatches audio parameter commands, configures blitter parameters twice with dimensions of 20 by 30 and depth 5, processes flagged list entries referencing data at offset negative 14774 from a4, copies a longword chain to COP, and copies 32 words to three destinations from offset negative 19048 from a4.
- `frag_subq_bra`: Short code fragment that subtracts 1 from d6, then jumps to another point in the code.
- `dispatch_commands_and_configure_blitter`: Tests a long value in d0, branching to different paths for zero or one, then calls a move helper, waits for a flag to clear, and invokes a jump vector through a4.
- `frag_pea_jsr_addq_movem_unlk_rts`: Short code fragment that pushes the address of the memory at an offset from a4 onto the stack, then calls frag_movem_movea_lea_move_dbra_rts, then adds 4 to a7, then calls reset_counter_and_fill, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `fill_grid_with_cell_values`: Computes starting column and row indices from two global values shifted right by 3 and offsets in the stack frame, then iterates over a rectangular region calling another routine to fill each cell from a table indexed by row and column.
- `frag_move_muls_add_bra`: Short code fragment that copies d5 to d0, then multiplies d0 by 104 (signed), then copies d0 to d6, then adds d7 to d6, then copies the memory at an offset from a5 to d4, then jumps to another point in the code.
- `fill_columns_with_cell_routine`: Loops over a column index in d4 and a row index in d5, pushing a word from a table indexed by d6, the row index d5, and the column index d4 onto the stack, then calls another routine to fill column cells.
- `prepare_and_call_fill_routine`: Calculates two 16-bit values by shifting bytes from a4 and stores them on the stack, pushes two constants and a longword from a4 onto the stack, and calls a routine twice using a nested routine to prepare arguments.
- `fill_cells_with_calculated_offsets`: Calculates several 16-bit values using arithmetic on a4 and a5, then executes nested loops that call another routine to fill cells using values from a stack-based structure.
- `process_input_and_update_display`: Calculates sprite dimensions and offsets, then enters a loop that processes character input from a global buffer, updates a text string, performs a numeric conversion for a comparison against a table, and calls routines to blit sprites, dispatch audio commands, and build display rows.
- `copy_16_words_then_call`: Copies sixteen 16-bit words from an input block into a fixed table in the object, then calls one routine on that table.
- `dispatch_audio_parameter_commands`: Reads a command value from a structure and executes a series of conditional branches that either call another routine with specific parameters or update two global variables with values from a table and a constant.
- `update_table_elements`: Performs a loop that modifies values in a table by decrementing them, conditionally sets table entries to all ones, and calls subroutines to update specific entries based on calculated values.
- `process_flagged_list_entries_2`: Loops over an input list of entries and, for each entry whose flag is negative, computes a position from table values and clamps a vertical value.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_bra`: Short code fragment that compares the memory at an offset from a4 with 65535, then branches if the last result was zero, then tests the memory at an offset from a4, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_jsr_addq_bra_5`: Short code fragment that copies 254 to the stack, then calls another routine, then adds 2 to a7, then copies 4 to the memory at an offset from a4, then jumps to another point in the code.
- `fetch_and_transform_string_byte`: Iterates through a data buffer using a global index until a non-zero byte is found, then either sets a global word to negative one if the byte is negative two or performs a transformation by adding 101 to the byte value and returning it.
- `update_index_and_value`: If a byte in d4 is negative two, it sets a global word to negative one; otherwise, it calculates an offset using a global word and a value from a table, updates a global word, and potentially sets d4 to 32, 64, or negative one based on the value read.
- `frag_move_ext_add_movem_unlk_rts`: Short code fragment that copies d4 to d0, then sign-extends d0, then copies d0 to d5, then adds 101 to d5, then copies d5 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `update_timer_and_decrement_counter_2`: Tests a 16-bit value at an offset from a5, and if zero, calls two routines and performs several 16-bit writes to a4 based on the results of subtractions.
- `update_timer_and_decrement_counter`: Checks if a word at offset 8 from a5 is negative; if not, it checks if a word at offset 48 from a4 is non-zero, then writes two calculated 16-bit values to a structure, increments a global word, and conditionally decrements the value at offset 48 from a4 and increments a global word if a specific bit is set and the value remains greater than one, before calling another routine.
- `increment_timer_and_counter`: If a word at an offset from a4 is non-zero, it writes two 16-bit values to a structure, increments a global word, and if a bit is set and a counter is greater than one, increments another global word.
- `decrement_timer_and_counter_2`: If a word at an offset from a4 is non-zero, it writes two 16-bit values to a structure, increments a global word, and if a bit is set and a condition is met, calls another routine.
- `decrement_timer_and_counter`: If a word at an offset from a4 is non-zero, it writes two 16-bit values to a structure, increments a global word, and if a bit is set and a counter is greater than one, decrements another global word.
- `calculate_sprite_offsets`: Calculates memory offsets and dimensions for two sets of sprite-like tiles based on values in a structure, then executes a loop that draws multiple blocks of data to a destination buffer.
- `build_rows_from_two_lists`: If a counter is non-zero, it initializes a set of position fields and calls another routine in a loop, advancing a stored address by a fixed stride each pass until the routine returns zero; it then repeats the same process for a second list if a second counter is also non-zero.
- `process_flagged_list_entries`: Loops over an input list of entries and, for each entry whose flag is negative, computes a position from table values and clamps a vertical value to a window.
- `copy_data_blocks_2`: Calculates an offset into a table using a value from a register and a global variable, then copies two sets of bytes from that table location.
- `copy_data_blocks`: Calculates an offset into a table using a value from a register and a global variable, then copies two sets of bytes from that table location to a destination buffer.
- `update_dual_tables_2`: Writes two 16-bit values to a4, calls another routine, writes a 32-bit value to a location pointed to by a2, calls another routine twice, and finally calls a third routine with three 32-bit values and a 16-bit value.
- `update_dual_tables`: Copies three 32-bit values from registers into two separate tables at offsets determined by a value from a global variable.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then copies the memory at an offset from a4 to d3, then copies 16 to d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then copies the memory at an offset from a4 to d3, then copies 16 to d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_tst_bpl_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not negative, then returns.
- `copy_nested_tables`: Performs a triple-nested loop to copy bytes from a source table into a destination table.
- `initialize_structure_from_list`: Clears several global variables, iterates through a list of pointers to clear the memory they point to, and then populates a structure with calculated values and offsets.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a4, then copies 65535 to the memory at an offset from a4, then copies 0 to a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 65535 to the memory at an offset from a4, then returns.
- `frag_tst_beq_movem_bsr_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `update_audio_and_dma_state`: Iterates through a table of three entries to update audio volume and channel parameters based on internal arithmetic, then manages DMA controller settings and a secondary loop to reset or update audio channel pointers and volume levels.
- `update_entity_state`: Loads an entity structure from a table based on an index, updates its position and hardware DMA settings, and modifies various global state variables.
- `update_audio_parameters`: Iterates through a table to compare a byte at offset 24 with 5, then performs arithmetic on values from a structure to update a 16-bit word at offset 8 of a destination and a word at offset 18 of the source.
- `process_interrupt_requests`: Calls another routine, then checks if bit 3 of the result of an AND operation between the interrupt mask and interrupt request registers is set.
- `copy_data_table`: Copies 19 words from one memory location to another using a loop, where the destination is a table and the source consists of two separate memory areas.
- `update_audio_parameter_and_call_handler`: Extracts a byte and a word from a structure, writes the byte to a global variable at a negative offset from a pointer, and calls another routine with the word passed on the stack.
- `update_audio_and_interrupt_settings`: Calculates an offset from a value on the stack to write a longword from a table into a memory location and writes a word zero to another location, then calls another routine.
- `frag_moveq_bset_move_asl_rts`: Short code fragment that loads 0 into d0, then sets bit d1 of d0, then copies d0 to a fixed memory address, then copies 128 to d0, then shifts d0 left by d1, then copies d0 to a fixed memory address (2 times in a row), then returns.
- `configure_audio_hardware`: Calculates an offset using bit manipulation on d0, loads a value from a table, and updates audio registers including a volume register and an interrupt request register.
- `frag_move_and_cmp_blt_addq_rts_asl_lea`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then masks d0 with 255, then compares d0 with 7, then branches if the comparison was less, then adds 1 to a1, then returns, then shifts d0 left by 2, then loads the address of the memory at an offset from a4 into a0, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `frag_move_beq_movea_bra_lea_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then branches if the last result was zero, then copies the memory at a1 to a1, then jumps to another point in the code, then loads the address of the memory at an offset from a4 into a0, then copies 1 to an indexed entry from a0, then returns.
- `transfer_audio_data`: Multiplies a byte from a buffer by 10, uses the result to index a table to load several values, and writes them to a destination structure and another table before calling another routine.
- `process_audio_buffer`: Loads a byte from a buffer, multiplies it by 10, and uses the result to index a table to update a destination structure and several entries in another table before calling another routine.
- `frag_moveq_move_and_lea_bra`: Short code fragment that loads 0 into d0, then copies the memory at a1 (advancing a1) to d0, then masks d0 with 255, then loads the address of the memory at an offset from a4 into a0, then copies d0 to an indexed entry from a0, then jumps to another point in the code.
- `frag_moveq_move_and_lea_subq_beq_asl_su`: Short code fragment that loads 0 into d0, then copies the memory at a1 (advancing a1) to d0, then masks d0 with 255, then loads the address of the memory at an offset from a4 into a0, then subtracts 1 from an indexed entry from a0, then branches if the last result was zero, then shifts d0 left by 1, then subtracts d0 from a1, then jumps to another point in the code.
- `frag_moveq_move_and_lea_tst_beq_asl_sub`: Short code fragment that loads 0 into d0, then copies the memory at a1 (advancing a1) to d0, then masks d0 with 255, then loads the address of the memory at an offset from a4 into a0, then tests an indexed entry from a0, then branches if the last result was zero, then shifts d0 left by 1, then subtracts d0 from a1, then jumps to another point in the code.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 1 to a1, then returns.
- `frag_move_asr_bra`: Short code fragment that copies d3 to d1, then shifts d1 right by 1, then jumps to another point in the code.
- `clear_memory_block`: Calls another routine, then fills a block of memory starting at a calculated address with zeros using a loop, and finally calls another routine via a jump.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `frag_link_movem_movea_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a0, then copies a fixed memory address to a1, then copies the memory at a1 to a1, then calls the routine whose address is in a1, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `execute_jump_vector`: Loads a function pointer from a structure and calls it.
- `frag_link_movem_move_movea_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d0, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to a1, then calls the routine whose address is in a1, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_link_movem_movea_jsr_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to a1, then calls the routine whose address is in a1, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `frag_jmp_8`: Short code fragment that jumps to another point in the code.
- `frag_jmp_9`: Short code fragment that jumps to another point in the code.
- `frag_jmp_10`: Short code fragment that jumps to another point in the code.
- `frag_jmp_11`: Short code fragment that jumps to another point in the code.
- `frag_jmp_12`: Short code fragment that jumps to another point in the code.
- `frag_jmp_13`: Short code fragment that jumps to another point in the code.
- `frag_jmp_14`: Short code fragment that jumps to another point in the code.
- `frag_jmp_15`: Short code fragment that jumps to another point in the code.
- `frag_jmp_16`: Short code fragment that jumps to another point in the code.
- `frag_jmp_17`: Short code fragment that jumps to another point in the code.
- `frag_jmp_18`: Short code fragment that jumps to another point in the code.
- `frag_jmp_19`: Short code fragment that jumps to another point in the code.
- `frag_jmp_20`: Short code fragment that jumps to another point in the code.
- `frag_jmp_21`: Short code fragment that jumps to another point in the code.
- `frag_jmp_22`: Short code fragment that jumps to another point in the code.

### Blades of Steel (1990)(Novotrade)[cr PNA][a3].adf bytes 11264-25088 (code never loaded by a reference run)

- `frag_ori_jmp`: Short code fragment that merges 0 into d0, then merges 132 into d1, then merges 0 into d0, then jumps to another point in the code.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `read_joystick_port_status`: Reads the joystick port data from the CIA parallel port register, masks it with a per-port bit derived from the argument shifted left by six, and sets or clears bit four of a 16-bit value loaded from a table indexed by twice the argument.
- `sets_bit_and_increments_counter`: Sets bit 4 of d5 then immediately tests it; if clear it branches to another routine.
- `checks_table_entry_and_branches`: Reads a 16-bit word from a global table at an index derived from d4; if zero it skips ahead.
- `clears_slot_and_builds_flags`: Clears a 16-bit word at an indexed offset in a global table using the index from d4, then initializes d6 to 16.
- `polls_inputs_and_decrements_timer`: Calls another routine twice with parameters 2 and 1, storing results into two global bytes.
- `compute_position_with_offset`: Reads byte values from multiple tables indexed by an entity index in d4, combines them with XOR and shifts to form a source index, then reads a word from a source table, adds a masked global value minus 32, and stores the result as a position; conditionally copies a second word from one of two alternate tables based on a flag.
- `copy_word_and_apply_offset`: Copies a 16-bit value from a source table indexed by d5 into a destination table indexed by d4, both scaled by 2.
- `search_table_and_build_result`: Searches a word table for an entry greater than a reference value with an index up to 5, optionally inverts the count if a global flag is set, clamps it to a maximum of 3, then performs a second search against another table with a threshold offset; combines the two results into a final value using additional global comparisons.
- `clamp_counter_and_search_table`: Tests a byte flag at an offset from a4; if nonzero it computes five minus d5 and clamps d5 to a maximum of 3.
- `frag_cmpi_bge_move_asl_and_or_bra`: Short code fragment that compares the memory at an offset from a4 with 10, then branches if the comparison was greater or equal, then copies d5 to d0, then shifts d0 left by 2, then copies d6 to d1, then masks d1 with 3, then copies d0 to d7, then merges d1 into d7, then jumps to another point in the code.
- `frag_cmpi_ble_moveq_bra`: Short code fragment that compares the memory at an offset from a4 with 150, then branches if the comparison was less or equal, then loads 16 into d0, then jumps to another point in the code.
- `frag_moveq_move_movem_unlk_rts`: Short code fragment that loads 17 into d0, then copies d0 to d7, then copies d7 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `copy_entity_slot_from_lookup_index`: Reads a word from offset -16368 of a4, toggles bit 0, uses the result as an index into a byte table at offset -16418 to fetch a lookup value into d5.
- `find_matching_entity_slot`: Reads a global word from offset negative 16368 of a4, toggles bit 0, then loops incrementing the value by 2 while it is less than 10 and the byte at the table indexed by that value does not match the byte at the table indexed by d4.
- `store_entity_type_and_offset`: Stores a byte from d6 into a table indexed by d4, then tests a flag at that index; if the flag is zero it uses an offset of negative 20, otherwise positive 20, adds this to a word from a position table indexed by d6, and stores the result along with copying another word from a second table.
- `store_offset_word_and_copy_entry`: Pops a return address from the stack, reads a 16-bit word from a table indexed by d1, subtracts 20, and stores the result at an offset in the structure pointed to by a0.
- `frag_move_bsr_addq_movem_unlk_rts`: Short code fragment that copies d4 to the stack, then calls another routine, then adds 2 to a7, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `compute_position_from_lookup_table`: Reads a global word from offset negative 16368 of a4, toggles bit 0, then uses the result as an index into a byte table at offset negative 16418 from a4, shifts it left by 1 to form a word index.
- `compute_combined_index_and_store`: Reads a byte from a table indexed by d4, XORs it with zero to form an index multiplied by 4, tests a flag masked to bit 0 of d4 to choose an offset of 0 or 8, then reads two words from source tables at the computed index, adds masked global values minus 32, and stores both results.
- `compute_offsets_and_update_state`: Reads a byte from a table indexed by d4, subtracts 1, adds the result to d5 to form an index, then copies two words from separate source tables adjusted by masked values of a global word (low 5 bits and high 5 bits minus 32) into two destination tables indexed by d4.
- `clear_slots_and_copy_coordinates`: Clears three separate byte arrays at fixed offsets from a4 indexed by d4.
- `update_puck_timer_and_direction`: Updates a global timer by calling a pseudorandom number generator twice, adding the second result to a stored value, and stores the first result separately.
- `frag_move_and_cmp_bne_bra`: Short code fragment that copies d4 to d0, then masks d0 with 1, then compares d0 with the memory at an offset from a4, then branches if the last result was not zero, then copies 1 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies 2 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then sign-extends d0, then jumps to another point in the code.
- `frag_cmp_bcc_asl_move_jmp`: Short code fragment that compares d0 with 4, then branches if the carry flag is clear, then shifts d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_lea_move_ext_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then copies an indexed entry from a0 to d0, then sign-extends d0 (2 times in a row), then jumps to another point in the code.
- `update_timer_and_set_direction_byte`: Increments a byte counter indexed by d4, then reads a signed byte from a table at offset -31828 from a4; if non-positive it computes a direction byte using bit tests on a global word and stores the result into an indexed entry of the buffer in a2, otherwise it selects between two values based on bit 6 of another global word.
- `frag_moveq_move_bra`: Short code fragment that loads 1 into d0, then copies d0 to an indexed entry from a2, then jumps to another point in the code.
- `mask_table_and_compute_byte`: Reads a word from a table indexed by a global index, ANDs it with another global word, and branches if the result is zero.
- `frag_btst_beq_moveq_sub_bra`: Short code fragment that tests bit 0 of the memory at an offset from a4, then branches if the last result was zero, then loads 2 into d0, then subtracts the memory at an offset from a4 from d0, then jumps to another point in the code.
- `increment_counter_and_test_threshold`: Stores 1 into a byte at the indexed position in a2, then reads a global word masked to bit 0 and adds it to that same byte.
- `frag_move_lea_clr_bra`: Short code fragment that copies 40 to an indexed entry from a3, then loads the address of the memory at an offset from a4 into a0, then clears an indexed entry from a0, then jumps to another point in the code.
- `frag_tst_beq_subq_movem_unlk_rts`: Short code fragment that tests d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `populate_sprite_display_attributes`: Reads a parity bit from a global value to compute a base offset multiplied by 112, tests a flag indexed by d4 to choose between two sources for a secondary offset, then copies bytes into display attribute tables and conditionally increments a counter and fetches additional data when the copied byte is negative.
- `populate_sprite_attribute_entries`: Computes an offset as 96 plus a masked global word added to d5, copies a byte from one table to a destination indexed by d4, then reads the next byte, adjusts it by subtracting a global value from 8, and stores it in a second destination.
- `advance_frame_counter_and_compute_offsets`: Increments a byte counter indexed by a global index, masks it with seven to wrap at eight, then uses the result as an offset into a table selected by another global word scaled by eight.
- `copy_word_and_compute_scaled_offset`: Copies a 16-bit word from one global table indexed by a global counter (scaled by two) into another global table indexed by the routine's parameter (also scaled by two).
- `compute_scaled_offset_sum`: Reads a global word masked to the low 5 bits and multiplies it by 1.
- `count_neighbors_and_initialize`: Reads a global value shifted right by 1 and branches on whether it equals 1 or 2; if so, iterates over paired entity indices comparing position words in a table to count how many neighbors satisfy a condition, then if the count is less than 3 clears three attribute bytes for the entity at index d4.
- `initialize_attributes_for_low_index`: If d7 is less than 3, clears a byte at one offset from a4 indexed by d4, writes the value 1 to a second byte array at the same index, and writes 128 to a third byte array at the same index; otherwise it returns without modifying anything.
- `check_conditions_and_copy_pair`: Reads a slot index from a global word, tests two byte flags and compares another global against 8.
- `frag_move_lea_clr_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then loads the address of the memory at an offset from a4 into a0, then clears an indexed entry from a0, then copies d5 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `clamp_index_to_threshold_range`: Starts d5 at 6 and loops downward while d5 is non-negative and a word in a table at offset negative 16282 from a4 indexed by d5 is less than or equal to a word at offset negative 31230 plus the argument doubled.
- `clamp_complement_to_maximum`: Increments d5 by 1, tests a byte flag indexed by d4; if nonzero it computes 7 minus d5 and stores the result back into d5, then clamps d5 to a maximum of 5 if it exceeds that value.
- `compute_direction_with_threshold`: Doubles d5 into d0, then checks whether a 16-bit word in a table indexed by d4 exceeds 150; if so it sets bit 0 of the result.
- `check_sprite_proximity_and_update`: Computes horizontal and vertical distances between two sprites using coordinate tables indexed by sprite ID, then checks if both distances are positive and less than 40 pixels.
- `compute_sprite_tile_offset_2`: Computes a tile offset for sprite index d4 by XORing two 16-bit values derived from tables indexed through pointers in a5, then selects between adding or subtracting a signed byte offset based on the parity of that result.
- `compute_sprite_tile_offset`: XORs two 16-bit values from a2 and a3, tests bit 0 of the result, and based on that parity either adds or subtracts a signed byte offset (looked up via a table indexed by d4) from a base sprite tile address loaded through a pointer at offset -18 from a5.
- `compute_sprite_tile_index`: Computes a combined position by adding a byte from a table indexed by a global value to a signed offset from a per-entity data structure, then calls another routine with two coordinate values and an entity index to look up a result.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `generate_pseudorandom_bit_sequence`: When a global state equals 1, calls another routine twice with values derived from two accumulators, sums the results, looks up a word in a table by that sum, computes a bitmask as (1 shifted left by the second result) minus 1, and stores these values.
- `shift_accumulator_and_add_values`: Shifts a 32-bit global value right by 1 bit and writes it back.
- `frag_link_movem_move_tst_beq_lsr_addq_b`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d4, then tests d4, then branches if the last result was zero, then shifts d4 right by 1, then adds 1 to d5, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
