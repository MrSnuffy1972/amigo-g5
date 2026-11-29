# Game 713 (tetris pro (1993)(logic systems)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00713). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (921664 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 161 of 161 named (0 author symbols), 161 of 161 described (4 by rule, 155 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2553 of 2553 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8517 of 8517 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1088 |
| code | 20510 |
| data | 315961 |
| padding | 1449 |
| unused | 582656 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Tetris Pro (1993)(Logic Systems).adf:tetris | 11 | 205 | 7 |
| Tetris Pro (1993)(Logic Systems).adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 597 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3551 | 39 |
| Tetris Pro (1993)(Logic Systems).adf:tetris#unpacked | 9 | 4148 | 104 |

## Cases handled

- tetris pro (1993)(logic systems)/Tetris Pro (1993)(Logic Systems).adf:data tetris: Grants Computing (GC!2) Data (xfd)-packed, unpacked with ancient (109924 -> 201236 bytes)
- tetris pro (1993)(logic systems)/Tetris Pro (1993)(Logic Systems).adf:data tetris2: Grants Computing (GC!2) Data (xfd)-packed, unpacked with ancient (85346 -> 185728 bytes)
- tetris pro (1993)(logic systems)/Tetris Pro (1993)(Logic Systems).adf:data tetris3: Grants Computing (GC!2) Data (xfd)-packed, unpacked with ancient (54590 -> 135296 bytes)
- runtime segment an address: 429 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1920 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- tetris pro (1993)(logic systems)/Tetris Pro (1993)(Logic Systems).adf:tetris: crunched executable decrunched by XFDMaster (CrunchMania Normal (xfd), 57816 -> 235300 bytes), 52 of 57 windows confirmed in reference RAM: recovered as a hunk executable
- tetris pro (1993)(logic systems)/Tetris Pro (1993)(Logic Systems).adf:tetris: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Tetris Pro (1993)(Logic Systems).adf:tetris

- `initialize_game_state`: The routine calls another routine multiple times, invokes a function pointer taken from a global variable, clears a word at an address derived from a register, and returns the concatenation of two input registers.
- `decrement_to_minus_one`: The routine loads a short value from a register, repeatedly decrements it until it reaches -1, and then returns.
- `initialize_board_state`: The routine clears a fixed region of memory to zero, then repeatedly invokes other routines to update game state and shift rows of bytes in a buffer.
- `shift_bit_stream`: Shifts bits from a register and updates a value using a bitmask or a value from a table.
- `lookup_table_masked_value`: The routine reads a 16-bit value from a table using an index derived from the input word, and returns that value masked with an input mask.
- `fill_two_tables`: The routine calls another routine to obtain a count, then fills a short table with that many values returned by the same routine, accumulating the values.
- `initialize_table_values`: Iteratively calculates and stores new values into a table using a pointer.

### Tetris Pro (1993)(Logic Systems).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_memory_3`: Allocates and initializes memory for game structures, sets up hardware registers including DMA and interrupt control, and prepares data tables.
- `initialize_game_memory_2`: Allocates and initializes memory for game structures, sets up hardware registers including DMA and interrupt control, and prepares data tables.
- `initialize_game_memory`: Allocates and initializes memory for game structures, sets up hardware registers including DMA and interrupt control, and prepares data tables for rendering.
- `invert_memory_block`: Inverts all bytes in a 256-byte block starting at a fixed address and sets a global variable to the value at that address.
- `frag_movea_move_subq_not_dbra_rts`: Short code fragment that copies 22780 to a0, then copies 256 to d0, then subtracts 1 from d0, then inverts the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `decode_bitstream`: Processes a bitstream using lookup table operations and performs bit masking, shifting, and data movement operations.
- `lookup_table_access`: Processes bits from a data stream using a lookup table and returns a value from a table based on comparison results.
- `bit_mask_operation`: Performs bit shifting and masking operations on a 16-bit value using parameters from registers and returns a masked portion of the shifted value.
- `frag_moveq_lea_bsr`: Short code fragment that loads 9 into d2, then loads the address of the memory at an offset from a6 into a4, then loads the address of the memory at an offset from a6 into a5, then calls another routine, then loads 4 into d2, then loads the address of the memory at an offset from a6 into a4, then loads the address of the memory at an offset from a6 into a5.
- `process_bit_operations`: Processes bit manipulation operations on 16-bit values using shift and mask parameters, storing results in memory locations pointed to by registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `vertical_blank_wait`: Waits for vertical blank interrupts by polling a hardware register multiple times, reading the same register value repeatedly until it changes, and repeating this process six times.
- `configure_audio_dma`: Configures audio DMA settings by writing to hardware registers including audio channel pointers, lengths, periods, and volume, then enables DMA channels.
- `blitter_copy_block`: Configures blitter registers with specific values and performs a block copy operation from a source address to a destination address using the blitter hardware.
- `render_piece`: Renders a game piece by copying pixel data from a lookup table to video memory using blitter operations, handling piece rotation and positioning through table lookups and memory copies.
- `handle_input_and_timing`: Reads keyboard input from a hardware register, processes the input to update a global variable, and performs vertical blanking synchronization by polling a video position register multiple times.
- `copy_piece_data`: Copies piece rotation data from two source tables to destination locations based on a calculated offset, using bit block transfer operations controlled by hardware registers.
- `initialize_game_data`: Writes specific 32-bit values to multiple offsets within a data structure pointed to by a0, including both a fixed address and a fixed address patterns, then returns.
- `clear_game_data`: Clears multiple 32-bit memory locations starting at an address pointed to by a0, with offsets ranging from -240 to 2164.
- `initialize_game_state_2`: Initializes multiple global variables with specific values, sets up bit-block transfer parameters for graphics operations, and configures display control registers before proceeding with game initialization routines.
- `render_piece_pixels`: Reads piece data from a table and writes pixel values to the display buffer at calculated offsets based on piece position.
- `swap_game_buffers`: Swaps data between two memory buffers when a global variable indicates the operation should proceed, then clears a counter and sets a flag in another global variable.
- `update_game_state_2`: Updates game state variables including pattern flags and display buffer data, performs bit-block transfers between memory regions, and handles vertical synchronization during gameplay.
- `set_pattern_flags`: Writes specific byte and long values to various offsets within a data structure pointed to by a1, setting some locations to 255 and others to a fixed address, then returns.
- `clear_pattern_data`: Clears specific byte and long values at various offsets within a data structure pointed to by a1, setting multiple locations to zero, then returns.
- `wait_for_vsync`: Waits for vertical sync by polling a hardware register until specific values are detected, repeating this process twice before returning.
- `copy_and_clear_pattern`: Copies pixel data from a source address to a destination address using blitter operations, then clears specific memory regions based on a global variable's state.
- `blit_setup_and_execute`: Configures blitter registers with specific values and executes multiple blitter operations, looping through different memory addresses and sizes while waiting for blitter completion between operations.
- `update_score_digits`: Updates individual decimal digits of a score value by reading from global memory locations and writing to memory addresses through a pointer, using a loop-like structure with decrementing counters.
- `update_digit_positions`: Updates four digit positions in memory by loading bytes from specific global variables, setting up a memory address and counter, then calling another routine to process the data.
- `update_digit_positions_2`: Updates four digit positions in memory by reading bytes from specific global variables, calculating addresses based on a constant offset, and writing values with varying offsets using another routine.
- `frag_subq_add_cmpi_blt_subi_addq_dbra_r`: Short code fragment that subtracts 1 from d1, then adds d0 to the memory at a0, then compares the memory at a0 with 10, then branches if the comparison was less, then subtracts 10 from the memory at a0, then adds 1 to the memory just below a0 (moving a0 down), then loops back while counting down d1, then returns.
- `convert_number_to_digits`: Performs division operations on a 16-bit value to extract individual decimal digits, storing each digit in specific memory locations, then returns.
- `setup_blitter_operation`: Configures multiple hardware registers related to blitter operations using values from input parameters and a lookup table, then performs a loop of blitter setup operations before returning.
- `compare_pattern_segments`: Compares byte values between two memory regions in a nested loop structure, returning 1 if any non-zero bytes are found at corresponding positions, otherwise returning 0 after completing all comparisons.
- `update_display_buffer`: Updates video display buffer parameters and initiates multiple bit-block transfers with varying source and destination addresses based on calculated offsets, while configuring graphics hardware registers for rendering.
- `blit_pattern_copy`: Performs multiple bit-block transfers using predefined patterns and increments source and destination pointers by 40 bytes each time, with a fixed block size of 2051.
- `update_game_state`: Processes game data by iterating through a buffer and updating values based on comparisons, then writes to multiple memory locations including audio registers and a custom hardware control register.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `increment_game_counter`: Increments a byte value at a fixed memory location and checks if it exceeds another byte value at a different location.
- `update_audio_channels_2`: Updates audio channel registers based on piece type and global state, modifying volume and frequency settings for sound effects.
- `initialize_piece_data`: Reads piece type information from a structure, calculates piece position and offset data based on the type, and stores the results in the same structure.
- `process_piece_action_2`: Reads a piece type from a structure, performs conditional operations based on the type, updates piece state variables, and modifies memory locations accordingly.
- `update_piece_position`: Reads a piece type from a structure, performs conditional operations based on the type, updates piece state variables, and modifies memory locations.
- `update_piece_vertical_offset`: Calculates and updates a piece's vertical offset by checking collision data in a table, adjusting the offset based on movement direction and collision results.
- `update_piece_offset`: Updates a piece's vertical offset based on movement direction and checks for collisions with the playfield, then stores the resulting offset in a global variable.
- `adjust_rotation_offset`: Calculates and applies a rotation offset based on piece orientation and position, then updates the piece's vertical offset in memory.
- `process_piece_action`: Reads a piece type from a structure, performs conditional operations based on the type, updates piece state variables, and modifies memory locations related to piece positioning and orientation.
- `store_piece_type`: Extracts the lower nibble of a value at offset 3 in a structure, stores it at offset 18, and then returns.
- `handle_input_action`: Reads input state from a structure, performs bit shifting and conditional checks, updates a counter value, and modifies data at a memory address based on comparison results.

### Tetris Pro (1993)(Logic Systems).adf:tetris#unpacked

- `process_system_message_and_library`: Checks for a system message by finding a task and waiting for a port, then opens a library and calls its initialization routine.
- `initialize_graphics_and_library_resources`: Checks the attention flags and allocates memory for several buffers, then opens a library and performs a series of operations including calling other routines to manage data blocks and memory.
- `allocate_and_initialize_graphics`: Allocates memory for two separate buffers using a library, then performs a series of operations including a loop that swaps elements in a table and a sequence of writes that updates multiple word-sized entries in a table by adding a constant value to them.
- `invert_and_copy_buffer`: Inverts all bytes in a 256-byte buffer starting at a global variable, then if the first byte of that buffer is not a space, copies 256 bytes from another table into that buffer using a loop.
- `invert_buffer_bytes`: Inverts all bytes in a 256-byte buffer starting at a global variable using a loop.
- `unpack_and_reorder_data_block`: Checks for a specific magic constant in a pointer, then copies a block of data from a source address to a stack-based buffer.
- `calculate_table_index`: Performs bitwise shifts and swaps on a value from a pointer in a0, uses a loop to process a table at a4, and returns a word from a table at a2 using a calculated index.
- `apply_bit_mask`: Calculates a bitmask based on d1 and d7, then performs a bitwise AND between that mask and a word from a0, returning the result.
- `setup_buffer_pointers`: Sets d2 to 9, loads a pointer into a4 from offset 94 of a structure in a6, loads a pointer into a5 from offset -2 of a structure in a6, calls another routine, then sets d2 to 4, a4 to offset 128 of a structure in a6, and a5 to offset 30 of a structure in a6.
- `process_data_tables`: Calls another routine to process words, fills a buffer with zeroed words, copies words from a source to a destination, and performs a loop that calculates and stores values into a structure in a5.
- `wait_for_vpos`: Repeatedly reads the vertical position register and performs a series of conditional checks that return if the value remains unchanged.
- `update_audio_channel_parameters`: Checks two global variables, calls another routine, and then updates audio channel, length, and period registers using values from tables based on a global index before calling another routine and resetting the length register.
- `configure_audio_channel`: Calculates an offset based on a global word, loads audio channel, length, and period values from tables into hardware registers, sets a volume, enables DMA, and calls another routine.
- `setup_blt_and_copy_data`: Checks a bit in a hardware register, configures several Blitter registers, and then enters a loop to copy bytes from a source to a destination table using specific offsets.
- `update_sprite_data_via_blitter`: Synchronizes with the vertical position and DMA status, then performs a series of blitter operations to copy data between memory locations.
- `handle_keyboard_interrupt`: Sets a hardware register, processes a byte from the keyboard serial register to update a global variable, performs a loop to wait for a vertical blanking period, and calls two other routines before returning via an interrupt return.
- `sync_vertical_blank_and_process_input`: Waits for the vertical blanking period and specific vertical position values, then checks a global byte for a specific value to clear it; otherwise, it decrements a counter, checks joystick input via the CIAA, and updates various global counters and state variables based on the input or specific conditions, potentially calling another routine.
- `update_graphics_and_blit_data`: Increments a counter in a global variable and, every eight increments, performs a series of data transfers between two tables using a loop to copy bytes at specific offsets.
- `initialize_data_structure`: Sets several longwords at offsets starting from negative 240 through 2164 in a structure pointed to by a0 to either all ones or a specific pattern of a constant and three.
- `initialize_data_structure_2`: Clears several longwords at specific offsets within a structure pointed to by a0 and then returns.
- `initialize_and_execute_blt`: Initializes a table with specific values using a loop, clears several global variables, sets hardware registers for the blitter, performs arithmetic to calculate an offset, and calls another routine before storing three pointers into global variables.
- `update_sprite_and_tile_data`: Waits for the vertical blanking period and then either updates a sprite table by copying bytes from a source table to a calculated destination or updates game state by copying word and byte data between memory locations and calling another routine.
- `swap_data_tables`: Checks if two global pointers are unequal and then enters a loop to swap 24,564 longwords between the memory locations pointed to by those two pointers.
- `update_game_state_and_render_tiles`: Waits for the vertical blanking period, decrements several counters in a global structure, and if a counter reaches zero, performs bitwise OR operations to update a tile table with data from a pointer.
- `fill_memory_with_ones`: Writes the value 255 as a byte and an address as a longword to alternating offsets in a structure pointed to by a1.
- `clear_memory_structure`: Clears specific bytes and longwords to zero at various offsets within a structure pointed to by a1.
- `update_graphics_and_display`: Checks for a vertical blanking condition, performs complex calculations involving division and multiplication to update a global table, executes multiple blitter transfers to move data between memory locations, and manipulates hardware registers to update the display and DMA settings.
- `render_complex_graphics`: A large routine that manages blitter operations, including setting up hardware registers, copying bytes between memory locations in loops, checking joystick input, and performing conditional blitter sequences based on various global and structure-based flags.
- `perform_multiple_blt_sequences`: Waits for the DMA controller to become idle, then performs three distinct sequences of blitter transfers by configuring hardware registers and calling another routine based on values in a table.
- `extract_multiple_decimal_digits`: Calls another routine, then repeatedly reads a byte from a global variable, sets a count in d1, and calls another routine to process the value into a destination table.
- `extract_four_decimal_digits`: Calls another routine, then reads four consecutive bytes from global variables and calls another routine for each to store the results in a table.
- `extract_four_decimal_digits_offset`: Calls another routine, then reads four consecutive bytes from global variables starting at a different offset and calls another routine for each to store the results in a table.
- `decrement_and_check_buffer`: Adds a byte from d0 to the byte at the address in a0, then enters a loop that decrements the value at a0 by ten and increments the pointer by one if the value is not less than ten, repeating for a count in d1.
- `extract_decimal_digits`: Performs a series of swaps, clears, and signed divisions by ten on d0 to extract individual digits and store them in five consecutive global byte locations.
- `setup_blitter_transfers`: Loops through a count in d2, configuring the blitter registers with specific values, source/destination pointers derived from a0 and a table, and color data, while waiting for the DMA controller to be ready.
- `search_2d_grid`: Iterates through a 2D grid of bytes starting at an offset calculated from d0 and d1, returning one if it finds a non-zero byte at the intersection of two loops, otherwise returning zero.
- `render_sprite_tiles_via_blitter`: Calculates source and destination addresses for a series of Blitter operations based on a table and a global pointer, then performs multiple Blitter transfers to draw several small rectangular tiles to the screen.
- `execute_sequential_blt_transfers`: Waits for the DMA controller to become idle, then performs a series of six Blitter transfers using provided source and destination pointers, area coordinates, and color data, incrementing the source and destination pointers by forty decimal for each subsequent transfer.
- `search_and_reset_data`: Searches through a list of bytes starting at an offset of 952 from a pointer in a0 to find a value greater than a byte in d2, then uses a calculated address to clear 30 words in a table and sets bit 1 of the CIAA_PRA register.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `increment_and_dispatch_audio`: Increments a byte in a global variable, compares it to another global byte, and if the comparison fails, clears the first global variable and calls another routine before performing an unconditional branch.
- `dispatch_audio_and_jump`: Calls update_audio_channels and then performs an unconditional branch to another routine.
- `update_audio_channels`: Calls another routine twice to update audio channel registers using values from two different memory locations, then calls that same routine a third time if a word at offset 58 of a global variable is not zero.
- `update_audio_period_and_pitch`: Updates the third audio channel period register by performing arithmetic operations on a value stored in a global variable, including incrementing, decrementing, or searching through a table of period values based on a nibble command.
- `configure_audio_channels`: Calculates a value from a table using an index derived from two bytes, clears a 16-bit word in a global variable, and calls another routine four times to set audio channel registers with values from different tables.
- `load_piece_data_from_table`: Loads a piece definition from a table into a structure in a6 by calculating an index from bytes at offsets 2 and 0, then copies several fields including a word from offset 4 and a byte from offset 19 into the structure and a second structure in a5.
- `update_structure_and_apply_dma`: Updates a structure by adding a value to an offset, copies a word from a table into the structure, and performs a binary search through a table to update structure fields and modify DMA control settings.
- `update_structure_and_process_command`: Iterates through a table to find a matching value, updates a structure with data from that table, and modifies DMA control settings.
- `process_nibble_command_data`: Extracts a low nibble from a byte at offset 2 of a structure in a6 and branches to another routine, then returns a value based on a series of conditional checks performed on the high and low nibbles of a byte at offset 3 of the same structure.
- `update_dma_and_structure`: Searches a table for a value matching a field in a structure, then updates the structure with data from that table and modifies the DMA controller and a global variable.
- `update_audio_and_counters`: Sets a DMA register, configures four audio channel registers with values from a table, and performs arithmetic on a global counter while checking a boundary against a table value.
- `dispatch_nibble_command_2`: Extracts a nibble from a byte at offset 2 of a structure in a6 and uses it to branch to various subroutines, while also copying a word from offset 16 of the structure in a6 to offset 6 of a structure in a5.
- `copy_word_to_offset`: Copies a word from offset 16 of a structure in a6 to offset 6 of a structure in a5.
- `process_nibble_from_value`: Loads a word from a memory location, divides it by three, swaps the high and low bytes, and branches based on the result; otherwise, it extracts the upper nibble from a byte at offset 3 of a structure in a6 and branches.
- `extract_nibble_and_branch`: Extracts the lower nibble from a byte at offset 3 of a structure in a6 and branches to another location.
- `copy_word_to_structure`: Copies a 16-bit word from offset 16 of a structure in a6 to offset 6 of a structure in a5.
- `search_table_for_value_2`: Calculates a base address from a byte in a6, then loops up to 37 times to find a word in a table that is less than or equal to a value from a6, storing the result in a5.
- `store_word_from_register`: Stores the word in d2 into offset 6 of a structure in a5.
- `decrement_and_clamp_value`: If a global byte is zero, it subtracts a masked byte from a 16-bit value in a structure, clamps the result to a minimum of 113, and stores the lower 12 bits in a5.
- `increment_and_clamp_value_2`: If a global byte is zero, it adds a masked byte to a 16-bit value in a structure, clamps the result to a minimum of 856, and stores the lower 12 bits in a5.
- `search_table_and_update_structure`: Searches a table for a word that matches a value from a structure in a6, then stores that word at offset 24 of the structure, clears offset 22, and sets it to 1 if the word is less than a value at offset 16 of the structure.
- `clear_word_at_offset`: Clears the word at offset 24 of a structure in a6.
- `clear_structure_byte`: Copies a byte from offset 3 of a structure in a6 to d0; if d0 is not zero, it stores d0 into offset 23 of the structure in a6 and clears the byte at offset 3.
- `update_counter_and_search_table`: If a byte at offset 22 of a structure in a6 is not zero, it either adds a byte from offset 23 to a word at offset 16 or subtracts it, then performs a loop to find a value in a global table based on a byte at offset 31 and a value at offset 18.
- `find_table_value`: Decrements a word at offset 16 of a structure in a6, and if it is less than or equal to the value at offset 24, it performs a loop to find a value in a table based on a byte at offset 31 and stores the result in offset 6 of a structure in a5.
- `update_nibbles_in_byte`: Checks if a byte at offset 3 of a structure in a6 is non-zero, then selectively updates the low and high nibbles of a byte at offset 26 of the same structure using the low and high nibbles from the byte at offset 3.
- `calculate_scaled_offset_3`: Processes a byte from offset 27 of a structure in a6 to determine a value from a table at a4, scales it using a masked byte from offset 1b of a6, and stores the result at offset 6 of a structure in a5.
- `calculate_signed_difference`: Tests a byte at offset 27 of a structure in a6 and branches if it is positive; otherwise, it sets d2 to a constant and subtracts d0 from it before branching.
- `copy_register_and_branch`: Copies the byte in d0 to d2 and branches to another location.
- `calculate_scaled_offset_2`: Copies a byte from a table at a4 plus d0 to d2, calculates a value by multiplying a masked byte from offset 1b of a6 by that d2, and adds the result to a word from offset 10 of a6 if a byte at offset 1b is not negative.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `call_and_branch`: Calls another routine and then branches to another location.
- `branch_and_jump`: Calls a subroutine at a fixed address and then performs an unconditional branch to another location.
- `update_scaled_offset`: Updates a byte at offset 1c of a structure in a6 by combining nibbles from offset 3, then calculates a scaled value using a table at a4 and a masked byte from offset 1c, and stores the clamped result at offset 8 of a structure in a5.
- `calculate_offset_difference`: Tests a byte at offset 27 of a structure in a6 and branches if it is positive; otherwise, it sets d2 to a constant and subtracts d0 from it before branching.
- `move_byte_and_branch`: Moves a byte from register d0 to register d2 and then branches to another routine.
- `calculate_scaled_offset_alt`: Copies a byte from a table at a4 plus d0 to d2, calculates a value by multiplying a masked byte from offset 1c of a6 by that d2, and adds the result to a byte from offset 13 of a6 if a byte at offset 1d is not negative.
- `clamp_and_update_value`: Calculates the difference between two values, clamps the result between zero and sixty-four, stores it in a structure, and updates a byte by merging a shifted nibble from a neighboring byte.
- `adjust_word_by_bit_shift`: If a byte at offset 3 of a structure in a6 is not zero, it copies that byte to offset 20, shifts it left by 7, and if that value is less than a word at offset 8, it subtracts it from that word and adds a shifted version to a longword at offset 4.
- `set_word_to_one`: Stores the word value 1 into offset 8 of a structure in a6.
- `increment_and_clamp_byte`: Extracts the high nibble of a byte at offset 3 of a structure in a6, adds it to a byte at offset 19, clamps the result to 64 if it exceeds that value, and stores the result in a word at offset 8 of a5.
- `decrement_and_clamp_byte`: Subtracts the low nibble of the byte at offset 3 of the structure in a6 from the byte at offset 19, clears that byte to zero when the result is negative, and stores the resulting byte as a word at offset 8 of the structure in a5.
- `decrement_and_store_byte`: Reads a byte from offset 3 of the structure in a6, subtracts one from it, and stores the result in a global byte, then clears two subsequent global bytes.
- `clamp_and_store_byte`: Reads a byte from offset 3 of a structure in a6, clamps its value to a maximum of sixty-four, and stores the result in both a byte at offset 19 and a word at offset 8 of a structure in a5.
- `calculate_and_store_byte`: Takes a byte from offset 3 of a structure in a6, multiplies its high nibble by 10, adds it to a masked version of the original byte, and if the result is not greater than 63, stores it in a global byte at offset 5e3 and another byte at offset 5e4.
- `update_byte_values`: Checks a byte at offset 3 of a structure in a6; if it is not zero, it clears a byte at offset 94 of a global area and moves the byte from offset 3 to offset 96 of that same area.
- `dispatch_nibble_command_3`: Extracts the low nibble from a byte at offset 2 of a structure in a6 and branches to different subroutines based on its value.
- `dispatch_nibble_command`: Extracts the high nibble from a byte at offset 3 of a structure in a6 and uses it as an index to branch to various subroutines.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `clear_low_nibbles_of_byte`: Clears the low nibble of a byte at offset 30 from an address in a6 and then ORs in the low nibble of another byte from the same base.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `update_structure_byte`: Tests a byte at a global address and branches if non-zero; otherwise, it extracts the low nibble from offset 3 of a structure in a6, checks if offset 22 of the structure in a6 is non-zero, decrements that byte if it is, and if the byte is not zero, stores a byte from offset 21 of the structure in a6 into a global variable at offset 3 and offset 5.
- `store_byte_and_branch`: Stores the byte from d0 into offset 22 of a structure in a6 and branches to another routine.
- `store_high_nibble_from_global`: The routine shifts a global variable right by four bits and stores the resulting byte at an offset from a pointer.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `execute_dma_transfer_sequence`: Checks if a byte at offset 3 of a structure in a6 has a non-zero low nibble and if a global value is divisible by that nibble, then performs two DMA transfers by writing to the DMACON register and calling another routine between them.
- `extract_high_nibble`: Tests a byte at a global address and branches if non-zero; otherwise, it extracts the low nibble from offset 3 of a structure in a6 and branches to another routine.
- `check_global_and_load_byte`: If a global longword is not zero, it loads a byte from offset 3 of a structure in a6 into d0, masks it, and branches to another routine; otherwise it branches to another routine.
- `clear_values_on_match`: If the low nibble of a byte at offset 3 of a structure in a6 matches a global byte, it clears a byte at offset 13 of a6 and sets a word at offset 8 of a5 to zero.
- `compare_nibble_and_branch`: Clears register d0, loads a byte from offset 3 of a structure in a6 into d0, masks the low nibble, and compares it to a global byte; if they are not equal, it branches to another routine, otherwise it loads a word from the structure in a6 into d0, branches if d0 is zero, or pushes register d1 onto the stack and branches to another routine.
- `update_global_byte`: Checks a byte at a global address; if it is non-zero, it otherwise extracts a byte from offset 3 of a structure in a6, masks the lower nibble, checks another global byte, and if that byte is zero, increments the masked value and stores it in a global variable.
- `modify_structure_nibble`: Checks a byte at a global address; if it is non-zero, it extracts a byte from offset 3 of a structure in a6, masks the lower nibble, shifts it left by 4 bits, masks the result, and performs an OR operation to store it into offset 31 of the structure in a6.
- `update_buffer_pointer`: The library routine uses a byte at offset 31 to index into a table, adds the resulting value to a byte at offset 35 of a structure, and if a bit is set, it updates a pointer in the structure to point to a new location and modifies a byte at that location.
