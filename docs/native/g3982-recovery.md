# Game 3982 (i ludicrus (1989)(actual screenshots)[cr phenomena]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03982). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (913088 top-level bytes in 38 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 77 raw-word lines |
| Functions named and described | pass, 248 of 248 named (0 author symbols), 248 of 248 described (72 by rule, 163 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1183 of 1183 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 78984 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7875 of 7875 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 706174 |
| code | 12980 |
| data | 172187 |
| padding | 7411 |
| unused | 14336 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:intro | 2 | 83 | 3 |
| I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:echo | 2 | 117 | 2 |
| I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:add21k | 2 | 26 | 1 |
| I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:load | 3 | 223 | 6 |
| I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 109 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 565 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2068 | 56 |
| I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:load#unpacked | 1 | 4665 | 153 |
| I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:INTRO.BIN (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 97 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 104 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 669 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- i ludicrus (1989)(actual screenshots)[cr phenomena]/I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:intro: ByteKiller 1.3 (xfd) stream found by ancient scan (1088 -> 1006 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- i ludicrus (1989)(actual screenshots)[cr phenomena]/I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:load: crunched executable decrunched by XFDMaster (TNM Cruncher 1.1 (xfd), 28224 -> 42624 bytes), 19 of 19 windows confirmed in reference RAM: recovered as a hunk executable
- i ludicrus (1989)(actual screenshots)[cr phenomena]/I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:INTRO.BIN: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- 1 never-loaded region(s), 78984 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:intro
- I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:INTRO.BIN (raw code file, load address unknown)

## Copy protection found

- none found

## Functions


### I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:intro

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:echo

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:add21k

- `initialize_libraries_and_cleanup`: The routine calls library functions via base pointers, writes a byte through a pointer chain, and then calls additional library functions before returning.

### I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:load

- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_loading_process`: Sets up memory allocations for loading executable code by initializing counters and pointers, then performs memory operations including copying data between buffers based on hunk type codes.
- `initialize_loading`: Initializes a loading process by setting up counters and pointers, then performs a series of memory operations including copying data between addresses and updating structure fields based on loop iterations.
- `unpack_stream_with_pointer_shift`: Decompresses a packed stream like its neighbour, reading bits through a shift routine that takes a 32-bit value from the four bytes before the source pointer, shifts it right and sets its top bit.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_bitstream_store_pointer`: Repeats a shift of the bit buffer right by one place for a count in D1, storing the current pointer's low word into a global on each pass.

### I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_and_sync`: Clears a 32KB memory region starting at a fixed address by writing zeros to each longword, then synchronizes with vertical blanking by waiting for a specific bit in a hardware register to change, and finally calls several other routines to update state and configure DMA settings.
- `frag_lea_moveq_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 81 into d0, then adds 1 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then adds 3 to the memory at an offset from a0, then adds 8 to a0, then loops back while counting down d0, then returns.
- `call_library_vector_240`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `update_state_counter`: Increments a global byte counter and resets it to zero when it reaches six, then performs several operations including calling other routines and manipulating memory addresses.
- `frag_lea_moveq_clr_move_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then loads 2 into d0, then clears d1, then clears d2, then loads 117 into d3, then copies 340 to d4, then copies 200 to d5, then jumps to another point in the code.
- `setup_dma_and_memory`: Configures DMA channels and memory regions by writing specific values to hardware registers, initializes memory areas with patterns, and calls functions to fill memory with repeating data sequences.
- `fill_memory_pattern`: Writes a repeating pattern of data to memory locations, starting with a fixed value and incrementing it by a fixed address each iteration, while also copying values from registers to specific offsets.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_move_bra`: Short code fragment that calls another routine (2 times in a row), then copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies an address to a fixed memory address, then copies 49152 to a fixed memory address, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movea.w) and then falls through into the code that follows, with no return of its own.
- `return_computed_value`: Calls another routine and returns a combined 64-bit value constructed from two 32-bit registers without performing any other operations.
- `conditional_execute_routines`: Checks if a global variable equals one, and if so, executes several other routines in sequence, with conditional execution based on another global variable's value.
- `frag_lea_move_movea_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then copies an indexed entry from a0 to a1, then jumps to the address in a1.
- `execute_multiple_routines`: Executes a series of routine calls with conditional checks, where some routines are called only when specific global variables are zero, and others are always executed.
- `perform_addition_operations`: Carries out multiple addition operations between values from different memory locations and a global variable, storing the results in various target locations with different loop counts.
- `update_global_state`: Updates a global variable based on its current value and performs conditional operations including calls to other routines and assignments to memory locations.
- `clear_memory_blocks_3`: Clears multiple memory blocks by setting their contents to zero through various loop structures, performs repetitive operations on arrays of data, and manages global variable states during execution.
- `execute_loop_operations`: Executes nested loops that increment counters and perform operations on global variables, with multiple conditional branches and repetitive subroutine calls before returning.
- `conditional_execution_loop`: Executes conditional logic based on a global variable's value, performing different sequences of operations including calling other routines and updating the global variable with specific constants, while using loops to repeat certain operations until the global variable reaches zero.
- `initialize_memory_values`: Initializes several memory locations with specific values including a fixed address, a value from another memory location, and a constant, then calls a routine and performs additional operations.
- `clear_memory_blocks`: Clears multiple memory locations by writing zero values to registers and then storing those zeros to an array of memory addresses, repeating this process for a fixed number of iterations.
- `zero_memory_region`: Writes zeros to a memory region starting at a specific address, clears consecutive memory locations using a decrementing loop counter, and prepares for subsequent data operations by initializing memory areas.
- `finalize_memory_operations`: Completes memory initialization tasks by clearing additional memory blocks, performs repetitive operations on arrays of data, manages global variable states, and executes cleanup routines before returning control.
- `copy_character_data`: Copies character data from a source table to a destination memory area, with different handling for space characters and other characters, performing multiple memory operations in a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_data_2`: Copies word values from a source table to multiple offsets in a destination table, updates a global variable with a memory address, and repeatedly calls another routine until the global variable becomes zero.
- `frag_move_addq_dbra_rts`: Short code fragment that copies 3999 to d0, then copies the memory at a1 (advancing a1) to the memory at a2, then copies the memory at a1 (advancing a1) to the memory at an offset from a2 (3 times in a row), then adds 2 to a2, then loops back while counting down d0, then returns.
- `rotate_and_copy_blocks_2`: Calculates memory addresses based on register values and performs bit rotation operations while copying data blocks between memory locations, writing word values to multiple offsets in a destination buffer while incrementing pointers through a loop structure.
- `rotate_and_copy_blocks`: Copies data blocks from one memory location to another while rotating bits in multiple arrays, then clears specific memory locations.
- `initialize_memory_blocks`: Initializes a series of memory locations with zero values, writing to multiple offsets from a base address and repeating this process for a fixed number of iterations.
- `frag_bsr_tst_beq_clr_move_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then copies a fixed memory address to a fixed memory address, then returns, then copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then returns.
- `frag_cmpa_bge_move_movea_suba_bra`: Short code fragment that compares a3 with 8, then branches if the comparison was greater or equal, then copies a3 to d1, then copies 7 to a3, then subtracts d1 from a3, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `rotate_and_mask_5`: Performs bit rotation on multiple data words and longs, then applies masking and OR operations on memory locations based on comparison results.
- `rotate_and_mask`: Performs bit rotation on multiple data words and longs, then applies masking and OR operations on memory locations based on comparison results with global variables.
- `frag_cmpa_bge_move_movea_suba_bra_2`: Short code fragment that compares a3 with 8, then branches if the comparison was greater or equal, then copies a3 to d1, then copies 7 to a3, then subtracts d1 from a3, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `rotate_and_write_4`: Rotates data in multiple registers and writes modified values to memory locations based on conditional checks against a global variable.
- `rotate_and_write`: Rotates data in multiple registers and writes modified values to memory locations based on conditional checks against a global variable.
- `frag_cmpa_bge_move_movea_suba_bra_3`: Short code fragment that compares a3 with 8, then branches if the comparison was greater or equal, then copies a3 to d1, then copies 7 to a3, then subtracts d1 from a3, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `rotate_and_store_3`: Performs bit rotation operations on multiple data registers and updates memory locations based on comparison results with a global variable.
- `rotate_and_update`: Performs bit rotation operations on multiple data registers and updates memory locations based on comparison results with a global variable.
- `frag_cmpa_bge_move_movea_suba_bra_4`: Short code fragment that compares a3 with 8, then branches if the comparison was greater or equal, then copies a3 to d1, then copies 7 to a3, then subtracts d1 from a3, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `rotate_and_mask_6`: Performs bit rotation on multiple data registers and applies masking operations based on comparison results with a global variable, updating.
- `rotate_and_mask_2`: Performs bit rotation on multiple data registers and applies masking operations based on comparison results with a global variable, updating values in a memory table.
- `rotate_and_apply_mask_5`: Processes bit patterns from a table through bitwise rotation and applies masks to update memory locations based on comparisons with a global variable.
- `rotate_and_apply_mask_3`: Rotates data through registers and applies bitwise operations to update memory locations based on comparison results with a global variable.
- `rotate_and_apply_mask`: Rotates data through registers and applies bitwise operations to update memory locations based on comparison results with a global variable.
- `compute_and_mask`: Processes word-sized data values through bit rotation operations based on conditional checks, then applies bitwise masking to specific memory locations using computed offsets and values.
- `rotate_and_mask_3_2`: Performs bit rotation on multiple data registers and applies bitwise operations to mask memory locations based on conditional checks against.
- `rotate_and_mask_3`: Performs bit rotation on multiple data registers and applies bitwise operations to mask memory locations based on conditional checks against a global variable.
- `shift_and_mask_pixels`: Performs bit shifting operations on multiple data words and applies bitwise AND with values from a table, storing the results back to the table entries.
- `rotate_and_write_pixels_2`: Rotates bit patterns through multiple registers and writes modified values to memory locations based on a global variable's comparison with screen coordinates.
- `rotate_and_write_2`: Rotates bits through multiple registers and writes modified values to memory locations based on a global variable's comparison with screen coordinates.
- `rotate_and_write_bits_3`: Performs bit rotation on multiple data values and writes modified values to memory locations based on conditional checks against a global variable.
- `rotate_and_write_bits_2`: Performs bit rotation on multiple data registers and writes modified values to memory locations based on conditional checks against a global variable.
- `rotate_and_write_bits`: Performs bit rotation on multiple data registers and writes modified values to memory locations based on conditional checks against a global variable.
- `compare_and_store_byte`: Compares two long values from memory locations and branches if they are equal.
- `frag_move_andi_cmp_bne_btst_dbra_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 65280, then compares d0 with 57344, then branches if the last result was not zero, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then copies 800 to d1, then loops back while counting down d1, then returns.
- `frag_movea_lea_move_dbra_rts`: Short code fragment that copies d0 to a1, then loads the address of a fixed memory address into a0, then copies 15 to d1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `copy_word_data_loop`: Copies word-sized data from one memory location to another in a loop structure, processing multiple data elements and storing them at specific offsets relative to a destination pointer.
- `copy_word_data_with_offset`: Copies word-sized data from a source location with calculated offset to a destination location with fixed offset, using nested loops to process multiple data elements and store them at specific memory addresses.
- `initialize_memory_blocks_2`: Sets up multiple memory block operations by configuring source addresses, destination pointers, and transfer sizes before calling a memory copying routine.
- `copy_memory_blocks`: Copies multiple blocks of memory from a source address to a destination address with varying lengths and offsets, then performs a library call sequence.
- `setup_device_operations`: Configures device management parameters by setting up global variables with specific values, then executes a sequence of Amiga OS library calls for device operations.
- `configure_data_transfers`: Configures data transfer parameters including source addresses, destination pointers, and byte counts for multiple memory operations, then invokes a memory copying function.
- `frag_move_bsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 10026 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `setup_block_operations`: Initializes a series of block memory operations by setting up source addresses, destination pointers, and transfer sizes, followed by calling a memory copying routine.
- `prepare_memory_segments`: Prepares memory segment transfers by configuring source addresses, destination pointers, and byte counts for multiple operations, then executes a memory copying function.
- `copy_and_clear_data_blocks`: Copies data blocks between memory locations using a loop that processes 4000 words, clears a global variable, and manages multiple routine calls with conditional exits.
- `os_library_calls_sequence`: Executes a sequence of Amiga OS library calls for device management and file operations, storing results in global variables and performing conditional execution based on the first call's return value.
- `initialize_video_system`: Allocates memory blocks for video operations, initializes hardware registers including display and bitplane control, and sets up DMA configuration for graphics rendering.
- `fill_memory_with_pattern`: Fills memory locations with a repeating pattern of values, using a loop to write specific word values at calculated addresses while incrementing counters and performing bit manipulation operations.
- `update_sprite_state`: Processes sprite data by checking and modifying word values in a table, updates counters, and manages memory operations for sprite state transitions based on a global variable condition.
- `update_sprite_data`: Processes sprite data by checking and modifying word values in a table, updates counters, and manages memory operations for sprite state tracking.
- `iterate_audio_config`: Iterates through audio channels using a loop counter, reads values from tables, and conditionally calls routines to update audio parameters based on specific conditions.
- `audio_data_copy_and_configure`: Copies audio data from source tables to hardware registers, configures DMA channels for audio output, and sets up various audio parameters including period, volume, and channel control registers.
- `update_audio_period`: Updates an audio period value based on bit flag checks and conditional logic, potentially modifying playback parameters.
- `set_audio_period`: Writes a 16-bit value to an audio period register and sets a byte flag in a structure, then returns.
- `configure_audio_channels`: Sets up audio period and volume registers for four sound channels using data from tables, then configures DMA control and enables audio output by writing to hardware control registers.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_clr_rts`: Short code fragment that clears d0, then clears d1, then clears d2, then clears d3, then clears d4, then clears d5, then clears d6, then clears d7, then returns.
- `frag_clr_lea_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then loads the address of a fixed memory address into a5, then clears the memory at an offset from a5 (4 times in a row), then returns.

### I Ludicrus (1989)(Actual Screenshots)[cr Phenomena].adf:load#unpacked

- `frag_bsr_move_bra_2`: Short code fragment that calls another routine (2 times in a row), then copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 52 to a fixed memory address, then copies 49152 to a fixed memory address, then jumps to another point in the code.
- `execute_input_validation`: Checks a global variable's value and conditionally executes multiple routines based on the comparison result, then performs a loop with a decrementing counter before calling another routine.
- `check_and_execute_routines`: Checks if a global variable equals one, then executes a sequence of routines based on conditional branches and returns immediately if the condition is not met.
- `frag_lea_move_movea_jmp_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then copies an indexed entry from a0 to a1, then jumps to the address in a1.
- `frag_tst_bne_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (3 times in a row), then returns.
- `frag_tst_bne_bsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (3 times in a row), then returns.
- `frag_tst_bne_bsr_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (3 times in a row), then returns.
- `frag_tst_bne_bsr_rts_4`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (3 times in a row), then returns.
- `validate_and_process_input`: Compares a global variable with two, branches if equal, then performs conditional execution of multiple routines based on another global variable's state before returning.
- `calculate_and_store_values`: Calculates cumulative values by adding elements from source tables to running totals and stores the results in destination memory locations, performing multiple iterations with different loop counts and data sources.
- `update_game_input`: Reads joystick input status and updates global variables with button state flags, then manages game flow based on input conditions.
- `clear_memory_regions`: Clears memory regions by setting long values to zero in two separate tables, performs loop operations with decrementing counters, and manages global variable states through routine calls.
- `update_display_parameters`: Updates display parameters by copying data from one memory location to another, sets specific values in global variables, and performs loop operations with decrementing counters.
- `load_and_process_graphics`: Loads graphics data when a condition is met, updates global variables with memory addresses, and manages routine calls for graphics processing with conditional branches.
- `load_hilight_data`: Loads a table pointer from a global variable, copies it to another global variable, and stores a constant value in a third global variable.
- `clear_memory_block`: Clears a block of memory by writing zero values to consecutive memory locations, using a loop to write multiple long words at a time and incrementing the destination pointer after each iteration.
- `initialize_character_table`: Clears a character data table by setting alternating word pairs to zero values, then performs character processing operations with specific counter values.
- `clear_and_initialize_tables`: Clears memory tables by setting long values to zero in a loop, performs arithmetic operations on global variables, and manages routine calls with decrementing counters.
- `copy_character_data_2`: Reads characters from a string and copies structured data blocks based on character values, updating pointers and counters through iterative operations.
- `frag_move_cmp_blt_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d1 with d0, then branches if the comparison was less, then returns.
- `frag_cmpi_blt_rts`: Short code fragment that compares a fixed memory address with 29140, then branches if the comparison was less, then returns.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `check_collision_flags`: Reads a global variable and performs collision flag updates based on vertical position and data from a table, then returns.
- `update_collision_flags_2`: Updates collision flags by reading from global variables, performing arithmetic operations, and managing memory pointers with conditional branches and updates.
- `update_collision_state`: Reads a global variable, performs arithmetic operations on values from tables, compares results with constants, updates collision flags based on vertical position and other conditions, then returns.
- `check_collision`: Compares a value with data from a table and updates global variables based on the comparison result, then returns.
- `frag_move_cmp_bgt_addq_bra`: Short code fragment that copies the memory at a1 to d2, then copies the memory at an offset from a1 to d3, then compares d1 with d2, then branches if the comparison was greater, then copies 2 to the memory at a2 (advancing a2), then adds 4 to a1, then jumps to another point in the code.
- `frag_cmp_beq_bgt_addq_bra`: Short code fragment that compares d3 with 216, then branches if the last result was zero, then compares d1 with d3, then branches if the comparison was greater, then adds 4 to a2, then jumps to another point in the code.
- `frag_move_lea_cmpi_bne_rts`: Short code fragment that copies a fixed memory address to d0, then loads the address of a fixed memory address into a0, then compares the memory at a0 with 1, then branches if the last result was not zero, then returns.
- `frag_cmp_beq_addq_bra`: Short code fragment that compares d0 with the memory at a0 (advancing a0), then branches if the last result was zero, then adds 4 to a0, then jumps to another point in the code.
- `update_collision_state_2`: Reads a global variable, compares it with a fixed value, and updates another global variable based on the comparison result.
- `frag_move_addq_bra`: Short code fragment that copies 2 to the memory just below a2 (moving a2 down), then adds 4 to a2, then adds 4 to a1, then jumps to another point in the code.
- `process_collision_check`: Reads a global variable, compares it with a fixed value, and updates another global variable based on the comparison result.
- `frag_move_addq_bra_2`: Short code fragment that copies 2 to the memory just below a2 (moving a2 down), then adds 4 to a2, then adds 4 to a1, then jumps to another point in the code.
- `check_frame_counter`: Reads a global variable, compares it with a fixed value, and updates another global variable based on the comparison result.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `update_collision_flags`: Reads two values from global variables, performs arithmetic on them, compares the result with a constant, and updates two global variables with the value from another global variable if the comparison succeeds.
- `process_collision`: Evaluates collision conditions between game objects using coordinate comparisons and table lookups, updating object states based on the results.
- `frag_movea_cmp_blt_bgt_bra`: Short code fragment that copies a2 to a4, then compares d1 with the memory at a2, then branches if the comparison was less, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_movea_cmp_blt_bgt_adda_move_bra`: Short code fragment that copies a3 to a4, then compares d1 with the memory at a3, then branches if the comparison was less, then compares d1 with the memory at an offset from a3, then branches if the comparison was greater, then adds 4 to a4, then copies a4 to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_lea_tst_beq_cmp_bne_clr_bra`: Short code fragment that copies a fixed memory address to d0, then loads the address of a fixed memory address into a0, then tests the memory at a0, then branches if the last result was zero, then compares d0 with the memory at a0 (advancing a0), then branches if the last result was not zero, then clears a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_addq_cmpi_beq_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 80, then branches if the last result was zero, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `decrement_counters`: Decrements two global variables and performs boundary checks on screen coordinates, then updates related game state variables based on input conditions.
- `update_position_and_flags`: Updates position coordinates and flag bytes based on data read from a buffer, then calls functions through table lookups using extracted values as indices.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_text_pointer`: Updates a text pointer based on character values and performs conditional operations including incrementing counters and modifying global variables.
- `frag_move_cmp_bge_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d1 with d0, then branches if the comparison was greater or equal, then returns.
- `update_position_coordinates`: Reads byte values from a buffer and updates position coordinates in global variables, then performs conditional checks on calculated values before updating additional global state.
- `update_position_and_flags_2`: Updates position coordinates and copies byte values from a buffer to global variables, then checks for specific marker bytes to modify counters and flags.
- `frag_movem_move_lea_cmpi_beq_dbra_bra`: Short code fragment that saves registers on the stack, then copies 3 to d0, then loads the address of a fixed memory address into a0, then compares the memory at a0 (advancing a0) with 255, then branches if the last result was zero, then loops back while counting down d0, then jumps to another point in the code.
- `update_game_state`: Updates game state variables including counters and coordinates, then performs two subroutine calls using indexed addressing with global tables.
- `process_input_and_render`: Processes input data from a buffer, updates position coordinates based on calculations, and handles rendering logic by calling another routine with calculated parameters.
- `process_game_object_data`: Processes game object data by copying values between global variables, performing arithmetic operations on coordinates, and updating state variables based on conditions.
- `frag_move_cmp_blt_rts_2`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d1 with d0, then branches if the comparison was less, then returns.
- `validate_and_update_state`: Validates game state conditions by comparing values with thresholds, updates counters and table indices, and handles special byte markers for state transitions.
- `validate_and_update_game_state`: Validates game state conditions based on comparison with threshold values, updates counters and table indices, and handles special byte markers for state transitions.
- `check_table_entries`: Checks entries in a table by looping through three elements and comparing each with a specific byte value, returning early if a match is found.
- `update_counter_and_table_index`: Increments a global counter by one and then by five, copies a value from one global variable to another, reads bytes from global variables, performs bit shifts and address calculations to index into a table, and calls a routine through the indexed table.
- `frag_move_cmp_blt_rts_3`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d1 with d0, then branches if the comparison was less, then returns.
- `process_game_data`: Reads game data from a buffer, updates global coordinates and counters, and performs arithmetic operations on position values.
- `process_game_data_and_update_state`: Processes game data by reading from a buffer, updating multiple global variables including coordinates and counters, and performs arithmetic operations on byte values before handling special markers.
- `validate_table_access`: Validates table access by looping through three elements and comparing each with a specific byte value, returning early if a match is found.
- `update_game_state_2`: Increments two global counters and copies data from one memory location to another.
- `update_object_position`: Updates object coordinates based on input data and performs boundary checks, modifying position values in global variables.
- `calculate_and_copy_data`: Calculates memory addresses using global variables and table lookups, then copies data between memory locations in a loop structure while updating additional global values.
- `update_game_state_3`: Loads a word value from a global variable, uses it as an index to access a table of function pointers, and calls the retrieved function.
- `update_game_state_4`: Loads a word value from a global variable, uses it as an index to access a table of routines, and executes the routine at that index.
- `update_sprite_position`: Updates sprite position coordinates by reading values from global variables, performing arithmetic operations including shifts and multiplies, then calling a routine through an indirect pointer table based on a global index.
- `copy_tile_data`: Copies tile data from two source locations to corresponding destination addresses, iterating through a specified number of rows and columns.
- `validate_and_update_counters`: Checks multiple conditions using comparison operations against global variables and updates byte counters based on branch outcomes, then performs iterative adjustments to word values and calls other routines in a loop structure.
- `conditional_counter_adjustment`: Evaluates conditions involving global variables and performs conditional updates to a byte counter, calling another routine before and after modifying the counter value through iterative adjustments of word values.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_beq_rts`: Short code fragment that compares a fixed memory address with 45, then branches if the last result was zero, then returns.
- `frag_move_clr_rts`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `validate_complex_bounds`: Compares multiple pairs of values from global memory locations against each other using less-than and greater-than comparisons, and sets a return value based on whether all conditions are met.
- `frag_cmpi_beq`: Short code fragment that compares a fixed memory address with 4, then branches if the last result was zero.
- `update_joystick_input`: Reads joystick data from hardware registers and updates a global variable with bit flags representing the state of various joystick buttons and movement directions.
- `process_mouse_input`: Checks specific conditions in a global variable before reading mouse data from hardware registers, then updates another global variable with bit flags representing mouse button states and movement directions.
- `update_state_machine`: Updates a state machine based on bit flags in a global variable, writing specific values to two global pointers.
- `update_pointer_state`: Checks bit flags of a global variable and updates two global pointers based on the results.
- `set_render_state`: Sets specific memory addresses in two global variables based on bit conditions of another global variable, and manages a counter that resets after reaching 80.
- `copy_data_blocks_and_process`: Executes multiple nested loops with decrementing counters to copy data between memory locations using table lookups, then calls other routines and updates a global variable before returning.
- `frag_move_addq_dbra_rts_2`: Short code fragment that copies 3999 to d0, then copies the memory at a1 (advancing a1) to the memory at a2, then copies the memory at a1 (advancing a1) to the memory at an offset from a2 (3 times in a row), then adds 2 to a2, then loops back while counting down d0, then returns.
- `copy_pixel_data`: Copies pixel data from a source table to a destination address, performing bit rotation operations on the data.
- `rotate_pixels`: Performs bit rotation on pixel data across multiple memory locations, shifting bits right through a series of word-sized operations.
- `process_sequence_and_call_routines`: Processes sequential data from tables using indexed addressing, updates a memory pointer based on fetched values, and repeatedly calls other routines while updating global variables in a loop until a specific condition is met.
- `clear_memory_blocks_2`: Writes zero values to multiple memory locations in a data structure, iterating through 21 blocks of 32 bytes each, with specific offsets from a base address.
- `copy_and_conditionally_store_value`: Copies a long value from one memory location to another based on a conditional check of a global byte variable, then returns immediately.
- `frag_cmpa_bge_move_movea_suba_bra_5`: Short code fragment that compares a3 with 8, then branches if the comparison was greater or equal, then copies a3 to d1, then copies 7 to a3, then subtracts d1 from a3, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `rotate_and_store_2`: Rotates bits through multiple registers and stores modified values to memory locations based on conditional checks against a global variable.
- `rotate_and_store`: Rotates bits through multiple registers and stores modified values to memory locations based on conditional checks against a global variable.
- `frag_cmpa_bge_move_movea_suba_bra_6`: Short code fragment that compares a3 with 8, then branches if the comparison was greater or equal, then copies a3 to d1, then copies 7 to a3, then subtracts d1 from a3, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `rotate_and_mask_7`: Performs bit rotation on multiple data registers and applies bitwise operations to mask and modify values in memory based on screen dimensions.
- `rotate_and_mask_4`: Performs bit rotation on multiple data registers and applies bitwise operations to mask and modify values in memory based on screen dimension comparisons.
- `frag_cmpa_bge_move_movea_suba_bra_7`: Short code fragment that compares a3 with 8, then branches if the comparison was greater or equal, then copies a3 to d1, then copies 7 to a3, then subtracts d1 from a3, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `rotate_and_apply_masks_3`: Rotates bits through multiple data registers and applies bitwise operations to global variables, then uses a conditional check against a global variable to determine rotation direction and applies final masks to a table.
- `rotate_and_apply_masks`: Rotates bits through multiple data registers and applies bitwise operations to global variables, then uses a conditional check against a global word value to determine which memory locations in a table are modified with AND and OR operations based on rotated register values.
- `frag_cmpa_bge_move_movea_suba_bra_8`: Short code fragment that compares a3 with 8, then branches if the comparison was greater or equal, then copies a3 to d1, then copies 7 to a3, then subtracts d1 from a3, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `rotate_and_apply_masks_4`: Performs bit rotation on multiple data registers and applies bitwise operations to global variables based on screen coordinate comparisons.
- `rotate_and_apply_masks_2`: Performs bit rotation on multiple data registers and applies bitwise operations to global variables based on screen coordinate comparisons.
- `rotate_and_write_3_2_2`: Processes bit patterns from multiple data registers and writes modified values to memory locations based on screen coordinates.
- `rotate_and_write_3_2`: Rotates bits in multiple data registers and writes modified values to memory locations based on screen coordinates.
- `rotate_and_write_3`: Rotates bits in multiple data registers and writes modified values to memory locations based on screen coordinates.
- `process_sprite_data`: Processes sprite bitmaps by shifting and masking data based on input values, then writes modified data to specific memory locations relative to a base pointer.
- `rotate_pixels_and_write`: Rotates pixel data bits in multiple registers based on a global variable's value, then writes modified pixel data to video memory addresses with screen position checks.
- `rotate_and_write_pixels`: Rotates bits in multiple data registers and writes modified pixel data to video memory addresses based on screen position checks.
- `rotate_and_apply_mask_6`: Performs bitwise rotation on multiple data registers, applies masks to specific memory locations based on a global variable, and updates memory values at calculated addresses.
- `rotate_and_apply_mask_4`: Performs bitwise right rotation on multiple data registers, applies masks to specific memory locations based on a global variable, and updates memory with inverted rotated values.
- `rotate_and_apply_mask_2`: Performs bitwise rotation operations on multiple data registers, then applies masks to specific memory locations based on a global variable's value, updating registers and memory in sequence.
- `process_pixel_data`: Processes pixel data using bitwise operations and stores results in global variables.
- `compare_and_store_cop1`: Compares two long values from memory locations and branches based on the result.
- `wait_for_hardware_status`: Polls a hardware register until specific bit patterns are met, then executes a descending loop before returning.
- `frag_movea_lea_move_dbra_rts_2`: Short code fragment that copies d0 to a1, then loads the address of a fixed memory address into a0, then copies 15 to d1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `copy_data_blocks`: Copies data blocks from one memory location to another using a table lookup and performs multiple word transfers with incrementing pointers.
- `copy_data_with_offset`: Copies data blocks from a source location with an offset to a destination location, performing multiple word transfers with incrementing pointers.
- `load_data_chunks`: Loads multiple data chunks from a source address to destination addresses with specific sizes and offsets, using a helper routine for the actual copying operation.
- `copy_data_chunks`: Copies data from multiple source addresses to a destination address in several chunks of different sizes, with specific offsets applied between each copy operation.
- `load_file_segments`: Loads three different file segments into memory by setting up buffer addresses and sizes before calling a file management routine for each segment.
- `process_file_segments`: Processes file segments by copying data from a source location to various destinations with different chunk sizes, applying offset calculations between operations.
- `frag_move_bsr_rts_2`: Short code fragment that copies 30267 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 10026 to a fixed memory address, then calls another routine, then copies 30244 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `copy_data_sequence`: Copies sequential data chunks from a source address to multiple destination addresses using a helper routine, with specific size values and offset adjustments applied between each copy operation.
- `transfer_data_blocks`: Transfers data blocks sequentially from a source address to different destinations with varying chunk sizes, performing offset additions and using a helper routine for the actual data transfer operations.
- `initialize_graphics_data`: Compares a value at a memory location with a constant and branches if equal, then copies structured data blocks from one memory area to another using iterative moves and updates global variables based on conditional checks.
- `manage_file_operations`: Manages file operations by opening a file, reading data into a buffer, and then closing the file handle.
- `initialize_video_system_2`: Allocates memory for various video buffers, initializes hardware registers including DMA control and copper lists, and sets up display parameters for graphics rendering.
- `initialize_data_structure`: Initializes a data structure with specific values including boundary checks and incrementing counters before writing termination markers.
- `process_data_structure`: Checks a global variable's value and processes data based on its state, decrementing values with bit masking or copying data from one location to another.
- `update_data_structure`: Processes a data structure by checking for zero values, decrementing non-zero values with bit masking, and updating counters or flags based on the results.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `load_audio_config`: Loads a configuration byte from a table at offset 4 into register d0, then compares it with 255 and branches if equal, otherwise calls another routine to process the audio data.
- `frag_lea_adda_tst_beq_bsr_dbra_movem_rt`: Short code fragment that loads the address of a fixed memory address into a1, then adds d1 to a1, then tests the memory at a1, then branches if the last result was zero, then calls another routine, then loops back while counting down d1, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_audio_data`: Copies audio waveform data from a source table to audio register locations based on index values, then updates DMA configuration and status flags.
- `configure_audio_output`: Configures audio output by setting up DMA channels, copying waveform data to audio registers, and updating volume settings.
- `update_bit_flags`: Updates bit flags in a global variable based on memory values and performs conditional operations depending on test results.
- `frag_subq_tst_beq_btst_bra`: Short code fragment that subtracts 1 from the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was zero, then tests bit 2 of the memory at an offset from a1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_btst_beq_bra`: Short code fragment that tests bit 1 of the memory at an offset from a1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_btst_beq_bra_2`: Short code fragment that tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_move_lea_andi_adda_bra`: Short code fragment that copies 0 to d6, then loads the address of a fixed memory address into a5, then copies the memory at an offset from a1 to d4, then masks d4 with 255, then adds d5 to a4, then copies d6 to the memory at a5, then loads the address of a fixed memory address into a5, then adds d4 to a5, then copies d6 to the memory at a5, then jumps to another point in the code.
- `frag_tst_beq_clr_lea_adda_move_rts`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then loads the address of a fixed memory address into a2, then adds d2 to a2, then copies d5 to the memory at a2, then returns.
- `frag_move_lea_adda_rts`: Short code fragment that copies 1 to the memory at an offset from a1, then loads the address of a fixed memory address into a2, then adds d2 to a2, then copies d3 to the memory at a2, then returns.
- `update_timer_value`: Reads a 16-bit value from a global variable, compares it to 180, and if equal, subtracts an 8-bit byte value from it, masks the result to 12 bits, and stores it back to the same global variable.
- `frag_lea_adda_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then adds d2 to a6, then copies d5 to the memory at a6, then returns.
- `update_timer_value_2`: Reads a 16-bit value from memory, compares it to 428, and if equal, adds an 8-bit byte value to it before storing the result back to memory.
- `frag_tst_bmi_subq_move_rts`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a1, then copies the memory at an offset from a1 to the memory at an offset from a1, then returns.
- `update_counter_values`: Updates counter values in memory by subtracting a byte value from another byte, with conditional branching based on test results.
- `frag_bset_clr_rts`: Short code fragment that sets bit d1 of a fixed memory address, then clears the memory at an offset from a1 (2 times in a row), then returns.
- `setup_audio_channels`: Sets up audio period and volume registers for four sound channels using data from tables, then configures DMA control and enables audio output.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `frag_clr_rts_2`: Short code fragment that clears d0, then clears d1, then clears d2, then clears d3, then clears d4, then clears d5, then clears d6, then clears d7, then returns.
- `frag_clr_lea_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then loads the address of a fixed memory address into a5, then clears the memory at an offset from a5 (4 times in a row), then returns.
