# Game 3144 (CJ's Elephant Antics): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03144). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 260 of 260 named (0 author symbols), 260 of 260 described (95 by rule, 161 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2838 of 2838 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5816 of 5816 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 390797 |
| code | 29084 |
| data | 477112 |
| padding | 543 |
| unused | 3584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| CJ's Elephant Antics.adf:bootblock | 1 | 18 | 1 |
| logged disk load from CJ's Elephant Antics.adf boot-block load | 1 | 5823 | 256 |
| logged disk load from CJ's Elephant Antics.adf boot-block load | 1 | 68 | 3 |

## Cases handled

- CJ's Elephant Antics/CJ's Elephant Antics.adf: custom-format (non-DOS) disk, 1673 non-empty blocks: matched against track-loaded segments
- CJ's Elephant Antics/CJ's Elephant Antics.adf: the boot block reads 425984 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- CJ's Elephant Antics/CJ's Elephant Antics.adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- 7 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 call target, 1 jump target
- CJ's Elephant Antics/CJ's Elephant Antics.adf: 2 logged loads cover 431616 bytes of the image
- CJ's Elephant Antics/CJ's Elephant Antics.adf: blocks 854-854 (bytes 437248-437760) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- 2 packed track region(s), 464384 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### CJ's Elephant Antics.adf:bootblock

- `initialize_boot_io`: Sets up I/O request structures with specific command and data values, performs two I/O operations using the exec library, and initializes various hardware registers including DMA control, interrupt enable, and copper list pointers.

### logged disk load from CJ's Elephant Antics.adf boot-block load

- `frag_clr_lea_move_rts`: Short code fragment that clears a fixed memory address (3 times in a row), then loads the address of a location in the code into a0, then copies an address to the memory at a0, then returns.
- `fill_words_with_increments`: Writes a running sequence of word values into a table, four words per iteration: a counter, the high half of a 32-bit value, the counter plus two, and the low half of that value.
- `frag_move_rts`: Short code fragment that copies an address to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies 34752 to the memory at an offset from a6, then copies 49152 to the memory at an offset from a6, then copies 32 to the memory at an offset from a6, then returns.
- `handle_keyboard_input_2`: Reads keyboard input from a hardware register, processes it through two subroutines, and updates CIA registers before returning.
- `set_bit_in_table`: Sets a specific bit in a table based on the input value and returns.
- `frag_ror_bmi_lea_andi_move_rts`: Short code fragment that rotates d0 right by 1, then branches if the last result was negative, then loads the address of a location in the code into a0, then masks d0 with 127, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `frag_lea_btst_beq_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1279 to d0, then clears the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d0, then returns.
- `format_hex_digits`: Converts a word value into hexadecimal digits, stores the high digit at one memory location and the low digit at another location.
- `convert_packed_nibbles`: Extracts individual nibbles from a byte value, maps values above nine through a lookup table, combines the converted high and low nibbles into a single result, and returns the combined value.
- `frag_moveq_move_addi_bsr_rol_dbra_rts`: Short code fragment that loads 92 into d7, then copies a fixed memory address to d0, then adds 56478 to d0, then calls another routine, then rotates d0 left by 3, then loops back while counting down d7, then copies d0 to a fixed memory address, then returns.
- `permute_word_bits`: Scans all sixteen bits of a word value using masks, rotates selected bits by a changing count into an accumulator, copies the accumulated result back to the original word, and returns the permuted value.
- `format_word_as_hex_digits`: Reads a word value from memory, extracts four nibbles in low-to-high order, maps each through a hexadecimal character table, stores the characters backward into memory, and returns without modifying any registers.
- `frag_clr_lea_move_cmpi_bge_addq_rts`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a0, then copies a fixed memory address to d1, then copies d0 to an indexed entry from a0, then compares a fixed memory address with 3, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then returns.
- `update_timer_display`: Loads a memory address into a register, clears a byte at a specific location, tests a word value at another location, branches based on the test result, decrements the word value, and stores a period character at an offset from the loaded address.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares the memory at an offset from a0 with 46, then branches if the last result was zero, then copies 46 to the memory at an offset from a0, then returns.
- `format_word_as_ascii_chars`: Loads a memory address into a register, reads a word value from memory, extracts four nibbles in low-to-high order, maps each through an ASCII character table, stores the characters backward into memory, and returns without modifying any registers.
- `suspected_bitmap_data_sequence`: Performs a series of bit tests on various data values and registers, reads peripheral word values from specific addresses, stores a combined value near the copper list, and returns without modifying any registers.
- `set_global_value`: Sets a global variable to the constant value a fixed address and then returns immediately.
- `initialize_audio_dma`: Waits for vertical blank periods by polling a hardware register, configures audio channel registers with specific values including addresses, lengths, volumes, and enables DMA channels for audio playback.
- `initialize_game_state_2`: Initializes various game state variables including input flags, table pointers, and blitter parameters.
- `frag_bmi_ori`: Short code fragment that branches if the last result was negative, then merges 28 into d2, then merges 30 into d2, then merges 155 into d2.
- `frag_movem_cmpi_beq_jsr_jmp`: Short code fragment that saves registers on the stack, then compares a fixed memory address with 0, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_cmpi_bne_move_addi_bsr_btst_beq_rt`: Short code fragment that compares a fixed memory address with 255, then branches if the last result was not zero, then compares a fixed memory address with 0, then branches if the last result was not zero, then copies a fixed memory address to d7, then adds 6 to d7, then calls another routine, then tests bit d7 of a fixed memory address, then branches if the last result was zero, then returns.
- `check_input_state`: Reads vertical blanking status from a hardware register and waits for specific conditions before checking joystick input.
- `frag_bsr_move_addi_btst_bne_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d7, then adds 6 to d7, then tests bit d7 of a fixed memory address, then branches if the last result was not zero, then returns, then copies 2 to a fixed memory address, then returns.
- `read_joystick_input`: Calls a keyboard handler routine and checks joystick button states in the CIAA_PRA register.
- `handle_keyboard_input`: Reads a byte from the keyboard serial register, compares it against specific values, and updates multiple memory locations with character data based on the comparison result.
- `process_input_sequence`: Checks the state of a keyboard input flag and processes a sequence of bytes from the keyboard serial register, updating memory locations with translated character data when conditions are met.
- `initialize_blitter_dma`: Waits for blitter idle state by polling a hardware register, sets up blitter registers with specific values including addresses, dimensions, and control settings, configures copper list pointers, and waits for vertical blank periods before returning.
- `initialize_video_dma`: Configures multiple hardware registers related to video display and audio DMA channels with specific constant values, including setting up color registers and enabling DMA operations.
- `frag_move_bsr_movea_lea_adda_jsr_bra`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then copies 4608 to a fixed memory address, then calls another routine, then copies a fixed memory address to a4, then loads the address of a fixed memory address into a0, then copies a4 to a1, then adds 4815 to a1, then calls another routine, then jumps to another point in the code.
- `initialize_video_mode`: Sets up video display registers and initializes global flags, then enters a loop waiting for specific vertical blank conditions before updating coordinate values and checking input states.
- `update_sprite_data`: Loads sprite attribute data from a table into multiple global variables, updates a counter, and performs pixel data copying operations using indexed addressing modes.
- `initialize_sprite_entry_2`: Initializes a sprite entry by setting a flag byte to one, updating coordinate values based on boundary conditions, and managing a counter.
- `initialize_memory_blocks`: Writes zero bytes to a 528-byte memory block starting at a calculated address, then writes 255 bytes to a 10-byte block, followed by zero bytes to a 64-byte block and 255 bytes to a 16-byte block.
- `update_game_objects`: Iterates through a list of game objects, reads coordinate values, performs calculations on them, and updates multiple memory tables with transformed coordinates and flags based on comparison results.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 9 into d5, then loads 0 into d6, then copies the memory at a1 (advancing a1) to d6, then compares d6 with d0, then branches if the last result was zero, then loops back while counting down d5, then loads 0 into d7, then returns, then loads 255 into d7, then returns.
- `validate_coordinates`: Checks if coordinate differences fall within specific ranges and returns zero if they do, otherwise returns -1.
- `frag_moveq_lea_cmpi_beq_addi_dbra_rts`: Short code fragment that loads 0 into d7, then loads the address of a fixed memory address into a1, then loads 9 into d6, then compares the memory at a1 (advancing a1) with 0, then branches if the last result was zero, then adds 1 to d7, then loops back while counting down d6, then loads 255 into d7, then returns.
- `frag_moveq_lea_cmpi_beq_addi_dbra_rts_2`: Short code fragment that loads 0 into d7, then loads the address of a fixed memory address into a1, then loads 9 into d6, then compares the memory at a1 (advancing a1) with an address, then branches if the last result was zero, then adds 1 to d7, then loops back while counting down d6, then loads 255 into d7, then returns.
- `process_joystick_input`: Reads joystick and mouse port data, updates a global variable with a value based on the mouse input, then processes a table of function pointers using decrementing counters.
- `decrement_timer`: Decrements a global counter and returns if it's not zero.
- `update_animation_state_2`: Updates animation-related data structures by modifying counters, handling state transitions, and setting various parameters for sprite rendering based on conditional logic and table lookups.
- `setup_sprite_rendering`: Sets up sprite rendering parameters including display offsets and transfer sizes, then initiates multiple bit-block transfers to update the sprite on screen.
- `update_sprite_display`: Updates sprite display parameters including position and size based on global variables, then configures hardware registers for bitmap transfer operations.
- `update_elephant_state_2`: Updates elephant state and animation based on conditional checks and global flags, modifying counters and table values before returning.
- `process_object_movement`: Updates object position coordinates based on movement tables and conditional checks, then resets specific state flags in global tables before returning.
- `update_elephant_behavior`: Updates elephant state and animation based on conditional checks and global flags, modifying counters and table values before returning.
- `update_elephant_state`: Updates elephant-related game state by modifying counters, handling conditional logic based on global flags, and setting values in tables before returning.
- `update_elephant_logic`: Processes elephant state transitions based on conditional checks, updates global counters and table values, and modifies animation parameters before returning.
- `update_object_state_2`: Updates object state variables based on conditional checks, setting specific byte values in global tables before returning.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_lea_move_cmpi_beq_bsr_cmp_bra`: Short code fragment that loads the address of a fixed memory address into a2, then copies an indexed entry from a0 to d3, then copies an indexed entry from a1 to d4, then compares an indexed entry from a2 with 1, then branches if the last result was zero, then calls another routine, then compares d7 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_lea_cmpi_bne_move_bra`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a2, then compares an indexed entry from a2 with 255, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies an address to an indexed entry from a0, then jumps to another point in the code.
- `update_elephant_state_3`: Updates elephant behavior and animation state based on conditional checks and global flags, modifying counters and table values before returning.
- `initialize_object_state`: Initializes object state variables based on conditional checks, setting specific byte values in global tables before returning.
- `initialize_sprite_entry`: Initializes a sprite entry by setting a flag byte to one, updating coordinate values based on boundary conditions, and managing a counter through bit testing of a hardware register.
- `update_sprite_counter`: Updates a sprite counter value based on bit flags and boundary conditions, then performs coordinate adjustments and calls a graphics routine.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a6, then copies an address to an indexed entry from a6, then loads the address of a fixed memory address into a6, then copies 0 to an indexed entry from a6, then jumps to another point in the code.
- `update_object_position`: Updates object coordinates and collision-related parameters in global memory, then performs sprite rendering calculations and hardware register updates for display.
- `handle_movement_collision`: Checks tile properties at specific coordinates, performs arithmetic operations on movement values, and updates flags in a table based on the results of these operations.
- `update_sprite_position`: Updates sprite position values based on table lookups and conditional checks, then resets certain state flags in global tables before returning.
- `process_object_collision`: Validates object positions against tile properties, updates movement counters, and modifies coordinate values based on collision detection results.
- `load_and_compare_tile`: Loads tile coordinates from two tables using a index, calculates a memory address, and compares the byte at that address with 1.
- `check_collision_with_tile_1_or_5`: Calculates coordinates from table values and checks if the tile at that position equals 1 or 5, returning zero if it does or -1 otherwise.
- `frag_move_rts_2`: Short code fragment that copies an address to d7, then returns.
- `load_and_compare_tile_2`: Loads offset values from two tables using a index, calculates a memory address, and compares the byte at that address with the value 1.
- `check_tile_properties`: Examines tile data at a calculated address derived from input parameters and compares its value to specific constants, returning early if a match is found.
- `frag_move_rts_3`: Short code fragment that copies an address to d7, then returns.
- `handle_collision_response_1`: Calculates coordinates from table values and checks if the tile at that position equals 2, 3, or 4, returning zero if it does or -1 otherwise.
- `validate_and_update_position`: Checks tile values at specific offsets relative to a calculated position and updates a value in a table based on tile properties.
- `check_collision_with_tile_3`: Calculates coordinates from table values and checks if the tile at that position equals 3, returning zero if it does or -1 otherwise.
- `calculate_collision_offset`: Computes a memory address by combining values from multiple tables, then checks if the byte at that address equals 3 and returns immediately if so.
- `check_tile_collision`: Calculates a memory address using table lookups and bit shifts, then compares bytes at that location with values 2 and 3 to determine collision status.
- `frag_move_rts_4`: Short code fragment that copies an address to d7, then returns.
- `load_and_process_data`: Loads data from a table using index values, performs bit shifts on the loaded values, calculates an address by adding the shifted values to a base pointer, and then calls another routine with the calculated address.
- `frag_tst_bne_ori_rts`: Short code fragment that tests the memory at a5, then branches if the last result was not zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then merges 0 into d7, then returns.
- `frag_ori_rts`: Short code fragment that merges an address into d7, then returns.
- `update_sprite_data_4`: Updates sprite-related data based on input values and table lookups, performs boundary checks, and modifies sprite coordinates and status flags accordingly.
- `update_sprite_position_2`: Updates sprite position coordinates based on input values and table lookups, then performs boundary checks before storing results.
- `update_animation_state`: Updates animation frame counters and handles state transitions for sprite rendering.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a4, then copies an address to an indexed entry from a4, then jumps to another point in the code.
- `reverse_movement_direction`: Loads movement coordinates from tables, compares a flag value, and when the flag is zero, negates the movement value and toggles a bit in another table.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `setup_game_parameters`: Writes fixed values to multiple memory locations including word-sized and long-sized data, and initializes various game state variables.
- `initialize_object_data_2`: Writes multiple values to memory locations pointed to by global variable offsets, including a function pointer, byte values, and word values, then returns.
- `initialize_object_data_1`: Writes multiple values to memory locations pointed to by global variable offsets, including a function pointer, byte values, and word values.
- `initialize_object_data_2_2`: Writes multiple values to memory locations pointed to by global variable offsets, including a function pointer, byte values, and word values.
- `write_object_data`: Writes multiple values including word-sized and byte-sized constants to memory locations pointed to by offsets from a global variable, and stores a function pointer in a table.
- `update_object_position_2`: Updates object coordinates based on velocity values and boundary checks, modifies object state flags, and handles position clamping when boundaries are exceeded.
- `load_sprite_data`: Loads sprite rendering parameters from tables using index values from input coordinates and calculates display offsets.
- `update_object_parameters_2`: Sets various word and byte values in global data structures, performs bit manipulation on a register, calls another routine, and updates memory based on conditional comparisons.
- `update_object_state_3`: Loads tile coordinates from two tables using an index, calculates a memory address, and compares the byte at that address with one.
- `process_input_and_update`: Initializes game parameters, calls another routine for processing, then performs bit manipulation and conditional updates based on memory comparisons.
- `frag_eori_bra`: Short code fragment that exclusive-ors 1 into d6, then jumps to another point in the code.
- `frag_bsr_cmpi_beq_rts`: Short code fragment that calls another routine (4 times in a row), then compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `update_animation_state_3`: Increments and wraps an animation counter in a global variable, then updates related sprite state based on the counter's value and conditions from tables.
- `update_sprite_animation`: Updates sprite animation state by decrementing a counter, checking conditions based on table lookups, and modifying sprite rendering parameters accordingly.
- `update_sprite_position_3`: Calculates and stores adjusted vertical sprite positions based on input coordinates and table lookups, then performs sprite rendering setup by configuring hardware registers with calculated values.
- `frag_lea_subi_beq_bsr_cmpi_rts`: Short code fragment that loads the address of a fixed memory address into a6, then subtracts 1 from an indexed entry from a6, then branches if the last result was zero, then calls another routine (3 times in a row), then compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `update_object_parameters`: Loads object position data from tables using index values, calculates display offsets, and updates multiple global variables with rendering parameters including sprite coordinates, movement deltas, and state flags.
- `update_object_rendering`: Loads sprite rendering parameters from tables using index values from input coordinates and calculates display offsets.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then returns.
- `initialize_object_data_4`: Writes multiple values to memory locations pointed to by global variable offsets, including a function pointer, byte values, and word values, then calls another routine and writes additional data.
- `update_object_state_4`: Updates object state flags based on collision detection results and modifies movement coordinates when specific conditions are met.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_cmpi_beq_rts_2`: Short code fragment that calls another routine, then compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `frag_bsr_cmpi_beq_rts_3`: Short code fragment that calls another routine, then compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `initialize_object_data_3`: Writes multiple values including function pointers, byte values, and word values into tables pointed to by global variable offsets, and calls another routine before returning.
- `initialize_object_table`: Initializes object table entries based on a condition check, writes function pointers and data addresses into global tables, and sets a byte value in a table at an offset determined by input coordinates.
- `frag_bsr_cmpi_beq_rts_4`: Short code fragment that calls another routine (2 times in a row), then compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `frag_bsr_cmpi_beq_rts_5`: Short code fragment that calls another routine, then compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `update_object_data`: Updates object data based on condition checks and writes function pointers and values into global tables.
- `initialize_object_table_1`: Initializes object table entries based on a condition check, writes function pointers and data addresses into global tables, and sets a byte.
- `initialize_object_data_7`: Writes predefined values to multiple locations in memory tables and calls another routine to perform additional initialization.
- `initialize_object_data_5`: Writes multiple values including function pointers, byte values, and word values into tables pointed to by global variable offsets, and then calls another routine.
- `update_object_table`: Updates table entries based on index values and performs conditional operations on global variables, then branches to another routine.
- `frag_bsr_cmpi_beq_rts_6`: Short code fragment that calls another routine (2 times in a row), then compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `frag_bsr_cmpi_beq_rts_7`: Short code fragment that calls another routine, then compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `update_elevator_data`: Loads data from a table using index values, performs bit shifts and arithmetic operations on the data, then stores the results back into another table at calculated offsets.
- `update_global_vars`: Writes specific byte values to global variables at offsets calculated from register contents, then writes specific longword values to other global variables at different offset calculations, and finally branches to another routine.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then returns.
- `frag_lea_move_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then loads the address of a fixed memory address into a0, then copies an address to an indexed entry from a0, then returns.
- `frag_lea_move_rts_5`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then returns.
- `clear_memory_locations`: Writes zero values to specific memory locations using indexed addressing and sets a long word value in one location.
- `initialize_game_state`: Clears several memory locations with zero values and writes a fixed long word value to one location.
- `validate_and_update_game_data`: Compares a global variable with a specific address, loads values from tables, performs conditional checks on those values, and updates game state variables accordingly.
- `frag_cmp_bge_rts`: Short code fragment that compares d6 with 1344, then branches if the comparison was greater or equal, then returns.
- `frag_move_clr_rts`: Short code fragment that copies an address to a fixed memory address, then copies 157 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_cmpi_beq_rts`: Short code fragment that compares a fixed memory address with 1392, then branches if the last result was zero, then returns.
- `frag_lea_subi_bne_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then subtracts 1 from an indexed entry from a0, then branches if the last result was not zero, then copies 448 to a fixed memory address, then jumps to another point in the code.
- `update_object_counter`: Increments a global counter and calls another routine, then checks if the counter equals 288 and branches accordingly.
- `initialize_object_data`: Initializes object data structures by setting up pointers, coordinates, and attributes based on a counter value, then updates status flags.
- `frag_move_bsr_andi_subi_asl_lea`: Short code fragment that copies 1448 to an indexed entry from a0, then calls another routine, then masks d6 with 7, then subtracts 8 from d6, then shifts d6 left by 1, then loads the address of a fixed memory address into a0, then copies d6 to an indexed entry from a0.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bne_rts`: Short code fragment that copies d0 to d0, then branches if the last result was not zero, then copies an address to an indexed entry from a0, then returns.
- `update_elevator_state`: Updates elevator state flags and coordinates based on movement conditions, then resets specific state flags in global tables before returning.
- `frag_cmpi_beq_move_bsr_bra`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then copies 60 to d6, then calls another routine, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_move_rts_6`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to an indexed entry from a0, then loads the address of a fixed memory address into a0, then copies 48 to an indexed entry from a0, then returns.
- `initialize_sprite_table`: Fills a table with pointers to a routine, then sets multiple global variables based on conditions, and configures hardware registers.
- `set_up_render_parameters`: Writes specific byte values to memory locations using indexed addressing and sets a long word value to zero in one location.
- `update_display_parameters`: Calculates display offsets and updates global variables based on tile properties and input coordinates.
- `frag_move_rts_5`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `reset_render_variables`: Writes zero values to multiple memory locations using indexed addressing, effectively resetting several game rendering variables.
- `check_collision_status`: Checks collision status flags and updates object position data based on comparison results, then sets a global flag and resets a timer before returning.
- `frag_move_rts_6`: Short code fragment that copies 1 to a fixed memory address, then copies 65534 to a fixed memory address, then returns.
- `frag_cmpi_beq_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `clear_multiple_globals`: Writes zero bytes to multiple global variable locations using an index from a register, then returns immediately.
- `frag_ori_beq_bra`: Short code fragment that merges 70 into d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_beq_move_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then copies an address to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies an address to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_addi_cmpi_beq_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 25, then branches if the last result was zero, then returns.
- `setup_rendering_entries`: Sets up rendering table entries with function pointers and word values, then configures specific attribute values based on a counter.
- `initialize_structure_fields`: Sets various fields in a data structure with specific values including words, longs, and bytes, then writes a fixed value to another location before returning.
- `frag_bsr_cmpi_bne_lea_bra`: Short code fragment that calls another routine (3 times in a row), then compares a fixed memory address with 0, then branches if the last result was not zero, then compares a fixed memory address with 0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_addi_cmpi_beq_rts_2`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 50, then branches if the last result was zero, then returns.
- `configure_object_attributes`: Configures object attributes by setting up function pointers in a table and calculating a coordinate value to store in another table.
- `setup_object_attributes`: Initializes object attributes in a data structure with predefined word values and byte values, then sets two specific byte locations to zero before returning.
- `frag_bsr_cmpi_beq_move_bra`: Short code fragment that calls another routine (2 times in a row), then compares a fixed memory address with 0, then branches if the last result was zero, then copies 48 to d6, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_move_bsr_bra_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then copies 60 to d6, then calls another routine, then jumps to another point in the code.
- `initialize_sprite_data`: Loads sprite rendering parameters from tables using index values from input coordinates and calculates display offsets.
- `frag_bsr_cmpi_beq_move_bra_2`: Short code fragment that calls another routine (2 times in a row), then compares a fixed memory address with 0, then branches if the last result was zero, then copies 48 to d6, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_move_bsr_bra_3`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then copies 60 to d6, then calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_cmpi_bne_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a2, then compares an indexed entry from a2 with 0, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_object_data_6`: Writes various 16-bit values and a pointer to memory locations indexed by a register, then writes several bytes to locations indexed by another register.
- `frag_lea_move_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies 2 to an indexed entry from a0, then loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then jumps to another point in the code.
- `frag_lea_move_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies 2 to an indexed entry from a0, then loads the address of a fixed memory address into a0, then copies 65535 to an indexed entry from a0, then jumps to another point in the code.
- `setup_collision_parameters`: Writes specific 16-bit values and a pointer to memory locations indexed by a register, followed by writing several bytes to locations indexed by a different register.
- `handle_collision_response`: Checks a global variable at an offset indexed by d1, and if non-zero, negates two 16-bit values at offsets derived from that index.
- `negate_velocity_if_collision`: Checks if a specific global variable at an offset indexed by d1 is non-zero, and if so, negates two 16-bit values at offsets derived from that index.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_sprite_parameters`: Sets specific 16-bit values into global variables at fixed offsets, then invokes another routine twice with different parameters, followed by a final routine call.
- `initialize_elephant_state`: Initializes elephant state variables based on conditional checks involving global tables and counters, then updates animation parameters and state flags accordingly.
- `update_elephant_state_4`: Processes elephant state transitions based on conditional checks, updates global counters and table values, and modifies animation parameters.
- `frag_lea_move_lsr_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a5 to d7, then copies 0 to an indexed entry from a0, then shifts d7 right by 1, then loads the address of a fixed memory address into a0, then copies 255 to an indexed entry from a0, then loads 0 into d6, then returns.
- `frag_cmp_bge_bra`: Short code fragment that compares d7 with 65534, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `initialize_elephant_2`: Sets multiple global variables to specific values based on indexed offsets derived from register contents, including word-sized and byte-sized writes to different table structures.
- `initialize_elephant`: Initializes elephant state variables based on conditional checks involving global tables and counters, then updates animation parameters and display offsets.
- `frag_bsr_bra_6`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_object_parameters`: Initializes object parameters in global tables based on input coordinates and index values, then updates rendering data and processes decrement logic.
- `initialize_object_parameters_2`: Initializes object parameters in global tables based on input coordinates and index values, then updates rendering data and processes decrements.
- `initialize_object_2`: Initializes object parameters in global tables based on input coordinates and index values, then updates rendering data and processes decrements.
- `initialize_object_3`: Initializes object parameters in global tables based on input coordinates and index values, then updates rendering data and processes decrements.
- `initialize_sprite_data_2`: Initializes sprite rendering parameters and display offsets using index values from input coordinates, then sets up bitmap transfer parameters for sprite rendering.
- `load_rendering_data`: Loads sprite rendering parameters from tables using index values from input coordinates and calculates display offsets.
- `update_sprite_data_2`: Writes a fixed long value to one global location, a word value to another, a zero word to a third, and a byte value of 2 to a fourth before returning.
- `frag_bsr_andi_cmp_beq_rts`: Short code fragment that calls another routine (2 times in a row), then masks d6 with 127, then compares d6 with 111, then branches if the last result was zero, then returns.
- `update_sprite_data_5`: Reads a byte from a table using d0 as offset, writes it to another location with d0 as offset, then calls another routine.
- `frag_moveq_move_add_rts`: Short code fragment that loads 0 into d6, then copies a fixed memory address to d6, then adds d6 to a fixed memory address, then copies a fixed memory address to d6, then adds a fixed memory address to d6, then copies d6 to a fixed memory address, then returns.
- `check_sprite_conditions`: Checks if specific global variables are zero, increments a counter, and updates a global variable based on the condition result.
- `update_object_flags`: Updates object state flags and coordinates based on boundary checks, then resets specific state flags in global tables before returning.
- `compare_and_update_flag`: Compares a value from one global location with another, updates a flag based on the comparison result, then returns.
- `add_two_values_to_positions`: Adds values from two memory locations to corresponding positions in two other memory locations, then returns.
- `accumulate_halved_values`: Halves a value from one memory location and adds it to corresponding positions in two other memory locations, then returns.
- `decrement_and_process`: Decrements a byte value at a specific global location, and if not zero, copies a value from another location before returning.
- `validate_and_update_bounds`: Performs boundary checks on coordinates against fixed limits, updates a counter when bounds are exceeded, then returns.
- `update_sprite_positions`: Updates sprite position coordinates in global variables and stores results from a routine call twice, once for each coordinate pair.
- `validate_sprite_position`: Checks if sprite coordinates are within boundary limits and updates a global variable with a zero value if they are.
- `update_sprite_coordinates`: Updates sprite position coordinates in a global structure twice, with values loaded from specific memory offsets, and stores results from two separate function calls into another global variable.
- `process_sprite_collision`: Validates sprite coordinates against boundary limits and updates a global variable with a specific function address.
- `frag_lea_move_bra_5`: Short code fragment that loads the address of a fixed memory address into a2, then copies an address to an indexed entry from a2, then jumps to another point in the code.
- `frag_lea_move_bra_6`: Short code fragment that loads the address of a fixed memory address into a2, then copies an address to an indexed entry from a2, then jumps to another point in the code.
- `update_rendering_parameters`: Updates rendering parameters based on conditional checks, copying coordinate values and calling a subroutine to set up data structures.
- `check_and_decrement`: Compares accumulated values against threshold limits, decrements counters if conditions are met, then returns with either zero or negative values.
- `update_object_state`: Updates object state flags and coordinates based on movement tables, then resets specific state flags in global tables before returning.
- `update_sprite_attributes`: Updates sprite position and state variables based on input parameters, then performs bitplane DMA transfer operations using calculated offsets and sizes.
- `frag_lea_subi_beq_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then subtracts 1 from an indexed entry from a0, then branches if the last result was zero, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_move_bra_7`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to an indexed entry from a0, then jumps to another point in the code.
- `decrement_and_process_2`: Decrements a value in a global variable and if the result is zero, calls another routine and updates flags in a table based on coordinates.
- `update_flag_and_index`: Loads a pointer from a global table, stores a value through that pointer, then checks a byte at another location in the table and updates flags accordingly.
- `calculate_and_compare`: Performs arithmetic operations on values from global tables, calculates an address offset, reads a byte from that location, and compares it to a fixed value.
- `calculate_and_check`: Calculates an address using values from global tables, reads a byte from that location, and compares it to a fixed value to determine a return condition.
- `update_coordinates`: Reads coordinate values from global variables, performs arithmetic operations on them, updates the coordinates with clamped limits, and adjusts related values based on comparison results.
- `adjust_coordinate_values`: Adjusts coordinate values by performing arithmetic operations and clamping limits, then updates position and velocity values.
- `frag_bsr`: Short code fragment that calls another routine (2 times in a row).
- `clamp_and_update_values`: Checks if a coordinate equals a maximum value, updates other coordinates when conditions are met, and adjusts a counter with boundary checks.
- `frag_bsr_cmpi_beq_addi_rts`: Short code fragment that calls another routine, then compares a fixed memory address with 1728, then branches if the last result was zero, then adds 2 to a fixed memory address, then adds 1 to a fixed memory address, then compares a fixed memory address with 40, then branches if the last result was zero, then returns.
- `frag_move_rts_8`: Short code fragment that copies 0 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_bsr_move_cmp_ble_cmpi_beq_addi_rts`: Short code fragment that calls another routine, then copies 1392 to d0, then compares d0 with a fixed memory address, then branches if the comparison was less or equal, then compares a fixed memory address with 1, then branches if the last result was zero, then adds 2 to a fixed memory address, then returns.
- `frag_move_rts_9`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `process_coordinate_data`: Reads a coordinate value from memory, calls another routine to process it, then stores the result back to memory if certain flags are set.
- `frag_move_sub_tst_bmi_rts`: Short code fragment that copies a fixed memory address to d1, then subtracts d0 from d1, then tests d1, then branches if the last result was negative, then copies a fixed memory address to d0, then returns.
- `setup_blitter_parameters`: Calculates memory addresses for blitter operations using coordinate values, sets up hardware registers with specific values, and performs multiple blitter operations with varying parameters.
- `swap_and_update_pointers`: Swaps pointer values between global variables, copies data from one memory location to multiple destinations, and updates coordinate values with incremental offsets.
- `update_sprite_data_3`: Calculates sprite rendering parameters based on input coordinates and updates multiple hardware registers controlling bitmap display, then performs a series of blitting operations using calculated addresses and sizes.
- `translate_character`: Maps input characters through a lookup table and copies multiple bytes from the table to output locations, with special handling for character ranges.
- `populate_coordinate_tables`: Populates coordinate tables by copying data from lookup tables using multiple index calculations and storing results at fixed offsets.
- `copy_from_table`: Copies data from a table using an index offset and stores it at multiple memory locations with fixed offsets.
- `validate_table_contents`: Validates table contents by checking for zero values in two separate data structures, looping until all entries are non-zero.
- `decrement_word_bits`: Reads a word value from a pointer, decrements it by specific bit patterns based on zero conditions of nibbles, and writes the result back to the same location.
- `decrement_highest_nibble`: Decrements the highest nibble of a word value, or decrements by 1 if the lowest nibble is zero, or decrements by 16 if the middle nibble is zero.
- `increment_bits`: Compares two words and increments bits in the second word based on differences in their nibble values.
- `decrement_all_nibbles`: Decrements each nibble of a word value by one if that nibble is non-zero, decrementing by 16 or 256 respectively for higher nibbles.
- `compare_and_update_tables`: Compares word values between two tables and updates them based on comparison results, looping until all entries match.
- `verify_table_zero_state`: Verifies that table contents are all zero by checking each entry, looping until all entries are non-zero or a condition is met.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine.
- `translate_and_copy_data`: Translates character data through lookup tables and copies multiple bytes to output locations, handling special character mappings.
- `frag_moveq_cmpi_blt_subi_addi_bra_bne_r`: Short code fragment that loads 5 into d0, then compares an indexed entry from a0 with 10, then branches if the comparison was less, then subtracts 10 from an indexed entry from a0, then adds 1 to an indexed entry from a0, then jumps to another point in the code, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_moveq_move_swap_ror_adda_dbra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 63 into d0, then copies the memory at a0 to d1, then swaps the halves of d1, then copies the memory at a0 to d1, then rotates d1 right by 2, then copies d1 to the memory at a0, then adds 512 to a0, then loops back while counting down d0, then returns.
- `blit_pattern`: Configures and executes multiple bit-block transfers using hardware registers with different source and destination addresses based on input data.
- `setup_table_pointers`: Validates file headers, calculates table pointers, and sets up an array of memory addresses for further processing.
- `compact_pointer_table`: Scans four entries of a table; for each non-null pointer, clears the entry and copies eight words from the pointed-to data into the table slot.
- `update_object_graphics`: Processes object graphics data by reading position and size fields, updating coordinates, and writing values to hardware registers for display.
- `update_object_records`: Iterates over object records from a table, reads fields to update object state and global flags, writes values to hardware registers, and modifies stored words based on record type and value codes.
- `initialize_object`: Initializes object data from a table using index from a byte, clears certain flags and registers, then copies data from the table to memory locations pointed by a1 and a2.
- `set_player_sprite_offset`: The routine writes a 16-bit value from a table indexed by a byte in D4 to the word at offset six from the pointer in A1.
- `update_animation_channels`: Processes three animation channels by checking a delay counter, decrementing it, and advancing an index through a table when the counter reaches zero.
- `update_three_channel_animations`: Advances three independent animation channels held in a structure: each channel counts down a delay, then steps an index through a table, computes a scaled value from a global table and writes it to an output field, wrapping the index and optionally clearing the channel's enable flag.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### logged disk load from CJ's Elephant Antics.adf boot-block load

- `frag_moveq_bsr_addx_dbra_rts`: Short code fragment that loads 0 into d2, then calls another routine, then adds d2 and the extend flag to d2, then loops back while counting down d1, then returns.
- `frag_move_eori_lsr_bne_bsr_roxr_rts`: Short code fragment that copies d7 to a fixed memory address, then exclusive-ors 3855 into d7, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then rotates d0 right through the extend flag by 1, then returns.
- `frag_move_eor_rts_bsr`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then returns, then calls another routine, then returns.
