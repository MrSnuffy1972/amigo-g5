# Game 4087 (joe blade (1988)(smash 16)[cr df]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04087). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 30 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 13 raw-word lines |
| Functions named and described | pass, 152 of 152 named (0 author symbols), 152 of 152 described (87 by rule, 59 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 10 of 10 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7242 of 7244 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 231902 |
| code | 26110 |
| data | 154123 |
| padding | 21529 |
| unused | 467456 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Joe Blade (1988)(Smash 16)[cr DF].adf:players | 2 | 341 | 11 |
| Joe Blade (1988)(Smash 16)[cr DF].adf:JOE | 2 | 83 | 3 |
| Joe Blade (1988)(Smash 16)[cr DF].adf:COPYRIGHT | 1 | 6810 | 137 |
| Joe Blade (1988)(Smash 16)[cr DF].adf:bootblock | 1 | 10 | 1 |

## Cases handled

- joe blade (1988)(smash 16)[cr df]/Joe Blade (1988)(Smash 16)[cr DF].adf: file          (header 297 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- joe blade (1988)(smash 16)[cr df]/Joe Blade (1988)(Smash 16)[cr DF].adf:m0: high-entropy data file (7.72 bits/byte), classified as packed data
- joe blade (1988)(smash 16)[cr df]/Joe Blade (1988)(Smash 16)[cr DF].adf:m1: high-entropy data file (7.70 bits/byte), classified as packed data
- joe blade (1988)(smash 16)[cr df]/Joe Blade (1988)(Smash 16)[cr DF].adf:JOE: ByteKiller 1.3 (xfd) stream found by ancient scan (38072 -> 159744 bytes) but only 0 of 27 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 20 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 20 immediate
- joe blade (1988)(smash 16)[cr df]/Joe Blade (1988)(Smash 16)[cr DF].adf: blocks 11-21 (bytes 5632-11264) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.90)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Joe Blade (1988)(Smash 16)[cr DF].adf:players

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_player_state`: Clears several fields (offsets 212, 216, 224, 232, 236, 240, 252, 256, and 988) in the structure pointed to by a2, then queries animation or sprite data indexed by a player index stored at offset 136 of that structure.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `dispatch_event_code_72_78`: Computes an index into a table pointed to by a0 using the shift value at offset 216 and frame counter at offset 220 of the structure in a1, reads a byte from that table, then calls through a5 with function code 236 and the base address at offset 300 of a2.
- `advance_frame_counter_check_limit`: Increments the longword at offset 220 of the structure in a1, then reads a byte from a table indexed by the value at offset 216 of a1 (shifted left by 2) and compares it against the incremented counter; if the counter is greater or equal it branches away.
- `initialize_player_state_fields`: Stores 1 at offset 616 of the structure in a2 and at offset 208 of the structure in a1, then repeatedly calls through a5 with d0 set to 228 and a4 loaded from various offsets of a2 (216, 220, 148, 248, 292) or derived from a4 plus an offset.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 228 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### Joe Blade (1988)(Smash 16)[cr DF].adf:JOE

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Joe Blade (1988)(Smash 16)[cr DF].adf:COPYRIGHT

- `initialize_memory`: Sets a global memory address to a specific value and then executes a system trap, followed by two unconditional bitwise OR operations on a register that do not affect the processor flags.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_20`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_21`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_23`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_24`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_25`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_26`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_27`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_28`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_29`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_30`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_31`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_32`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_33`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_34`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_35`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_36`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_37`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_38`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_39`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_40`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_41`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_42`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_43`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_44`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_addq_rts`: Short code fragment that adds 1 to a fixed memory address, then returns.
- `frag_move_clr_rts`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then returns.
- `clear_memory_block`: Writes zero values to a memory block of 64 words starting at the address loaded from a global variable, repeating this process 1000 times.
- `copy_memory_block_2`: Copies data between two memory blocks of 64 words each, performing 1000 iterations of the copy operation.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `frag_lea_move_add_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 15 to d0, then copies the memory at a0 (advancing a0) to d1, then adds d1 to d1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `bit_operations`: Performs a series of bit tests and changes on various memory locations using register values as offsets and masks.
- `copy_memory_block`: Copies a block of memory from the address in a4 to the address in a3 one byte at a time, using a dbra loop counter, and returns.
- `word_data_transfer`: Transfers word values from one memory location to multiple destinations in a structured pattern, repeating this process 256 times.
- `frag_move_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then returns, then copies d1 to a fixed memory address, then returns.
- `process_tile_data`: Iterates through a series of tile processing operations, clears memory areas, calculates tile addresses based on bit manipulation, and copies processed tile data to destination buffers.
- `frag_move_bsr_asr_bra`: Short code fragment that copies d4 to the stack, then copies d4 to d0, then calls another routine, then copies the top of the stack to d0, then shifts d0 right by 8, then jumps to another point in the code.
- `frag_move_asr_bsr_bra`: Short code fragment that copies d4 to the stack, then shifts d4 right by 8, then copies d4 to d0, then calls another routine, then copies the top of the stack to d0, then jumps to another point in the code.
- `initialize_game_variables`: Initializes multiple game state variables and clears memory blocks.
- `frag_movea_adda_move_lea_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then adds a3 to a0, then copies 7 to d0, then copies 0 to the memory at an offset from a0 (3 times in a row), then copies 65535 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `initialize_data_block`: Initializes a large data block with zero values and then performs character-by-character copying operations from another source.
- `initialize_data_block_2`: Initializes a large data block with zero values, sets up global variables, and performs multiple operations including table copying and conditional updates.
- `frag_move_asr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 4, then calls another routine, then copies the top of the stack to d0.
- `frag_andi_addi_bra`: Short code fragment that masks d0 with 15, then adds 48 to d0, then jumps to another point in the code.
- `update_counters`: Updates two counter variables based on bit test results, incrementing or decrementing them according to specific conditions.
- `copy_tile_data_4`: Copies tile data from a source table to a destination buffer in multiple passes, processing 32 words per pass and advancing through 4 rows of data.
- `frag_cmpi_bcs_subi_bra`: Short code fragment that compares a fixed memory address with 2, then branches if the carry flag is set, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `validate_and_set_flag`: Validates input values against certain thresholds and sets a flag when conditions are met, otherwise returning immediately.
- `frag_sub_bcs_cmp_rts_eori`: Short code fragment that subtracts d2 from d0, then branches if the carry flag is set, then compares d0 with 40, then returns, then exclusive-ors 1 into the condition codes, then returns.
- `process_conditionals`: Reads a byte value from a memory location, checks if it's zero or exceeds seven, and if not, loads additional values from memory locations, calls another routine with these values, stores the result back to a memory location, and then repeats the same process with different memory addresses.
- `check_condition_and_call`: Checks a condition based on two byte values and calls another routine if the condition is met, then returns a byte value.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a3, then calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a3, then calls another routine, then jumps to another point in the code.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `adjust_character_values`: Adjusts character values in a loop by adding another value, then performing adjustments based on comparison results.
- `copy_and_transform_data`: Copies a fixed number of bytes from one memory area to another using a loop, then performs multiple operations including conditional calls to other routines, memory block copying with byte swapping, and complex pointer manipulations with repeated decrements.
- `compare_and_advance`: Compares byte values at two memory locations and advances both pointers when the values match, repeating this process six times.
- `frag_rts_movea_ori`: Short code fragment that returns, then copies the top of the stack to a3, then copies the top of the stack to a4, then merges 1 into the condition codes, then returns.
- `process_input_loop`: Processes input data through a loop that reads bytes from a table, performs bitwise operations on a global variable, and branches based on bit tests until a specific condition is met.
- `align_and_update_coordinates`: Aligns coordinate values to specific boundaries by masking and adding offsets, then updates corresponding memory locations with the results.
- `clear_tile_data_buffer`: Clears memory areas in a tile data buffer by writing zero values to multiple memory locations across different offsets, then calls two routines to process the cleared data.
- `copy_tile_data`: Copies tile data from a source buffer to multiple destination locations, processing 8 rows of data with 32 words per row and handling 8 different tile types.
- `process_tile_data_2`: Processes tile data rows by calling another routine a fixed number of times, then conditionally calls it again based on bits in a global variable, and finally returns a value based on another global variable's state.
- `copy_tile_row`: Copies a single row of tile data from a source buffer to a destination location, processing 16 words with specific offsets for each word in the row.
- `copy_tile_data_2`: Copies tile data from a source buffer to multiple destination locations, processing 8 rows of data with 32 words per row and handling 8 different tile types, using a different addressing mode than the first routine.
- `parse_command_stream`: Reads bytes from a memory stream, processes different command types based on byte values, and updates memory locations with word-sized data extracted from the stream.
- `bitwise_tile_merge`: Performs bitwise AND and OR operations on tile data from a source buffer with destination data, merging bits based on a conditional test and processing 8 tile rows.
- `initialize_game_state`: Initializes various game state variables and performs setup operations including clearing memory blocks, copying data between memory regions, and configuring hardware registers.
- `dispatch_operations`: Reads a word value from a global variable, clears that variable, compares it against specific constants, and based on the comparison result, calls different sequences of routines with varying parameters and memory operations.
- `copy_tile_data_3`: Copies 64 bytes of tile data from a source pointer to four different offsets in a destination buffer, with each byte written at addresses separated by 32768 bytes.
- `update_pixel_data`: Processes pixel data by reading values from a source table, applying bitwise AND and OR operations with values from two other tables, and storing the results in a destination buffer at multiple offsets.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 2 to d7, then clears the memory at an offset from a0 (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `loop_until_condition`: Repeatedly calls other routines while checking a condition, executing different code paths based on whether the condition is true or false.
- `increment_and_index`: Increments a global byte variable, uses its value as an index to access a table, masks the retrieved byte with 31, and stores the result in another global variable.
- `handle_input_bits`: Processes input bits from a register using bitmask operations, making conditional calls to different routines based on specific bit patterns.
- `update_game_state`: Processes a byte from register d3, performs bitwise operations and conditional jumps based on the results, then stores specific values to memory locations depending on the execution path taken.
- `manage_sprite_data`: Reads a byte from register d3, applies bitmask operations and conditional branches, updates memory locations with zero or calculated values based on comparison results.
- `update_input_state`: Processes input bits from a register to update global variables based on bitwise conditions, then calls another routine.
- `process_input_flags`: Checks various input flags and conditions, updating counters and calling other routines based on bitwise operations and conditional branches.
- `calculate_tile_addresses`: Constructs memory addresses for tile data by combining base pointers with offsets derived from multiple global variables, then stores these computed addresses to a structure pointed to by a0.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a2, then copies a fixed memory address to d0, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `update_tile_coordinates`: Updates tile coordinate values based on input parameters and performs boundary checks, modifying global variables and calculating addresses for tile data processing.
- `check_and_modify_flags`: Tests bits in a global variable and conditionally modifies flags based on comparisons with specific values, then returns the modified value.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_color_tables`: Sets up color table entries by calling another routine with different parameter combinations, then writes specific byte values to two global variables.
- `update_pixel_data_2`: Processes pixel data by reading values from a source table, applying bitwise AND and OR operations with values from two other tables, and storing the results back to the source table.
- `process_tile_data_3`: Processes tile data based on a global variable's value, performs bit manipulation to calculate addresses, copies data from a table to memory locations, and updates multiple memory areas with calculated values.
- `frag_move_cmp_bne_bra_adda`: Short code fragment that copies 255 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with the memory at a4, then branches if the last result was not zero, then copies 255 to the memory at a4, then jumps to another point in the code, then adds 1 to a4, then jumps to another point in the code.
- `frag_subq_bne_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies 5 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `clear_tile_buffer`: Initializes a large memory buffer starting at a specific address by writing zero values to multiple locations with various offsets and increments.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 49 to d2, then calls another routine (2 times in a row), then loops back while counting down d2, then returns.
- `frag_move_bsr_dbra_rts_2`: Short code fragment that copies 49 to d2, then calls another routine, then loops back while counting down d2, then returns.
- `select_rendering_table`: Chooses a rendering table based on the value in a global variable, loads different addresses into register A6 depending on the condition, and calls additional routines for processing.
- `decrement_and_compare`: Decrements a byte value at a fixed memory address and branches if not zero.
- `frag_lea_move_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a3, then copies a fixed memory address to d4, then calls another routine, then loads the address of a fixed memory address into a3, then copies a fixed memory address to d4, then jumps to another point in the code.
- `clear_global_flag`: Clears a global flag and then performs a series of memory operations that appear to copy data from one location to another, using indexed addressing with offsets of 4000, 8000, and 12000.
- `allocate_memory_blocks`: Allocates multiple memory blocks of varying sizes using a system call and stores the resulting pointers in global variables.
- `frag_movea_move_adda_bra`: Short code fragment that copies a fixed memory address to a0, then copies a0 to a fixed memory address, then adds 16384 to a0, then copies a0 to a fixed memory address, then adds 8192 to a0, then copies a0 to a fixed memory address, then adds 8192 to a0, then copies a0 to a fixed memory address, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmp_beq_andi_bne_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies d1 to a fixed memory address, then compares d0 with d1, then branches if the last result was zero, then copies a fixed memory address to d0, then masks d0 with 131, then branches if the last result was not zero (2 times in a row), then returns.
- `initialize_video_system`: Initializes video hardware registers including bitplane control and display window settings, allocates memory for graphics resources, and sets up interrupt handlers for video synchronization.
- `read_joystick_input`: Reads joystick input state from hardware registers and sets flags in global variables based on button states.
- `setup_bitplane_pointers`: Updates several hardware registers related to bitplane pointers and color settings, performing arithmetic operations on memory values before writing them to Amiga custom register addresses.
- `frame`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies 4 to a fixed memory address, then copies the top of the stack to d0, then returns.
- `frag_movem_move_mulu_addq_asr_andi_rts`: Short code fragment that saves registers on the stack, then copies an address to d0, then copies a fixed memory address to d1, then multiplies d0 by d1 (unsigned), then adds 1 to d0, then copies d0 to a fixed memory address, then shifts d0 right by 8, then masks d0 with an address, then restores saved registers from the stack, then returns.
- `check_audio_status`: Reads a word value from a global variable at offset 104, tests if it's zero, and branches to another routine if it is not zero.
- `frag_move_movea_bsr_tst_bne_rts`: Short code fragment that copies 63 to d5, then copies a fixed memory address to a4, then copies 2764 to d0, then copies 1 to d4, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_move_movea_bsr_tst_bne_rts_2`: Short code fragment that copies 63 to d5, then copies a fixed memory address to a4, then copies 2636 to d0, then copies 1 to d4, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `setup_audio_dma`: Initializes audio DMA settings by configuring hardware registers including audio period and volume controls, enabling DMA channels, and setting up interrupt handling for sound output.
- `frag_move_clr_rts_bsr`: Short code fragment that copies 15 to a fixed memory address, then clears a fixed memory address, then copies 896 to a fixed memory address, then returns, then calls another routine.
- `initialize_audio_channels`: Configures audio channel parameters by setting up DMA control registers, loading sound data pointers, and initializing volume and period values for both audio channels.
- `frag_tst_bne`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero.
- `aud0_server`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 3 to a fixed memory address, then copies 128 to a fixed memory address, then subtracts 1 from a fixed memory address, then copies 896 to a fixed memory address, then loads 1 into d0, then returns.
- `manage_audio_sequence`: Updates sequence counters and memory addresses related to audio playback, loads sound data into audio channel registers, and manages interrupt requests during audio processing.
- `frag_move_clr_bra`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.

### Joe Blade (1988)(Smash 16)[cr DF].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
