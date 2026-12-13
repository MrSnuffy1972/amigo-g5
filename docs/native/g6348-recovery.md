# Game 6348 (motorhead (1992)(virgin)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06348). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (983776 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 20 raw-word lines |
| Functions named and described | pass, 101 of 101 named (0 author symbols), 101 of 101 described (17 by rule, 55 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 23026 of 23026 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 47616 bytes, 55 functions |
| Independent decoder cross-check (Ghidra against capstone) | 25690 of 25702 instructions identical in start and length, 2 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7827 |
| code | 86598 |
| data | 888266 |
| padding | 61 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Motorhead (1992)(Virgin)[cr CSL].adf:bootblock | 1 | 41 | 2 |
| logged disk load from Motorhead (1992)(Virgin)[cr CSL].adf boot-block load | 1 | 15 | 3 |
| logged disk load from Motorhead (1992)(Virgin)[cr CSL].adf boot-block load | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1089 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23066 | 25 |
| Motorhead (1992)(Virgin)[cr CSL].adf bytes 2048-5632 (code never loaded by a reference run) | 1 | 0 | 0 |
| Motorhead (1992)(Virgin)[cr CSL].adf bytes 11264-50688 (code never loaded by a reference run) | 1 | 1331 | 51 |
| Motorhead (1992)(Virgin)[cr CSL].adf bytes 51200-55808 (code never loaded by a reference run) | 1 | 159 | 4 |

## Cases handled

- motorhead (1992)(virgin)[cr csl]/Motorhead (1992)(Virgin)[cr CSL].adf: custom-format (non-DOS) disk, 1756 non-empty blocks: matched against track-loaded segments
- motorhead (1992)(virgin)[cr csl]/Motorhead (1992)(Virgin)[cr CSL].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- motorhead (1992)(virgin)[cr csl]/Motorhead (1992)(Virgin)[cr CSL].adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 561 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 22464 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- motorhead (1992)(virgin)[cr csl]/Motorhead (1992)(Virgin)[cr CSL].adf: bytes 2048-5632 look like code no run loaded: recovered position-independently (load address unknown)
- motorhead (1992)(virgin)[cr csl]/Motorhead (1992)(Virgin)[cr CSL].adf: bytes 11264-50688 look like code no run loaded: recovered position-independently (load address unknown)
- motorhead (1992)(virgin)[cr csl]/Motorhead (1992)(Virgin)[cr CSL].adf: bytes 51200-55808 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- motorhead (1992)(virgin)[cr csl]/Motorhead (1992)(Virgin)[cr CSL].adf: 5 logged loads cover 54272 bytes of the image
- 1 never-loaded region(s), 3584 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 844800 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Motorhead (1992)(Virgin)[cr CSL].adf:bootblock

- `allocate_and_execute_io`: Allocates memory, sets up an I/O request structure with specific parameters, executes the I/O operation, and then enters a critical section before calling the allocated code.
- `initialize_display`: Sets up display registers with specific values and calls a library routine twice, then saves and restores all registers before returning.

### logged disk load from Motorhead (1992)(Virgin)[cr CSL].adf boot-block load

- `frag_move_movem_jmp`: Short code fragment that copies 3840 to a fixed memory address, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_jsr_movem_bset_bra`: Short code fragment that calls another routine, then restores saved registers from the stack (2 times in a row), then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_movem_tst_bmi_movea_jsr_rts`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was negative, then copies a0 to a1, then calls another routine, then restores saved registers from the stack, then returns.

### logged disk load from Motorhead (1992)(Virgin)[cr CSL].adf boot-block load

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_text_rendering`: Processes character data from a text buffer, maps characters to graphical data, and stores rendered character pixels in a destination buffer.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_flag`: Increments a global byte variable at offset 416f7, compares it with another global byte at offset 1596, and clears the first variable if the comparison is not less than.
- `update_audio_channels`: Updates audio channel parameters for four sound channels based on input data and table lookups, modifying hardware registers AUD0LCH through AUD3LCH.
- `process_input_data_2`: Processes input data from a structure, performs table lookups based on input values, updates movement and position variables, and handles input validation and masking before storing results.
- `process_input_value`: Reads a byte from a structure, extracts its lower nibble, uses it as an index into a table, performs conditional operations based on the index value, and stores a calculated result into another location within the structure.
- `process_input_value_2`: Extracts and processes input data from a structure, performs conditional operations based on byte values, and updates specific memory locations with computed results.
- `calculate_movement_value`: Calculates a movement value by performing table lookups and comparisons, updating a global variable with the result and setting flags based on comparisons with other values.
- `handle_movement_calculation`: Processes movement calculations by updating position values based on input parameters and performs lookup operations using a table.
- `process_input_and_update_state`: Processes input data from a structure using lookup tables and bit manipulation, updates state variables based on calculations, and stores results in memory.
- `process_joystick_input`: Processes joystick input data from a structure using lookup tables and bit manipulation, updates state variables based on calculations, and stores results in the same structure.
- `store_input_mask`: Reads a byte from a structure, masks its lower nibble, and stores the result in another location within the same structure.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `transform_packed_nibble_triples`: Extracts three 4-bit nibbles from d1, subtracts corresponding nibbles from d0, multiplies each difference by a scale factor in d2, shifts right by four, masks the results into separate byte and word fields, adds back the original nibbles from d0, and combines all three via bitwise OR into d3 before returning.
- `integer_sqrt_approximation`: Computes an integer square root of an unsigned input by starting from a bit-length estimate and repeating divide-and-average steps until the estimate stops changing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bset_rts`: Short code fragment that sets bit d7 of the memory at an offset from a1, then returns.
- `expand_bitmask_to_structure`: Reads a bitmask from a buffer in a0 and, for every set bit, sets a corresponding bit in a multi-byte structure pointed to by a1 at offsets 8, 9, and 10.
- `propagate_collision_bits`: The routine reads a small bitfield from a source byte pointer and, using a set of bit indices supplied in registers, sets corresponding bits in two bytes located at offsets eight and nine from a base pointer, and continues the same pattern into further bytes.
- `expand_bitmask_adjacency_bits`: Reads individual bits from a source bitmask buffer pointed to by a0, byte by byte across offsets 0 through at least 8, and for each set bit found, sets a corresponding adjacent bit in the destination structure pointed to by a1 at offsets 7 through 12.
- `expand_bitmask_to_adjacency_matrix`: Reads a multi-byte bitmask from a buffer in a0 and, for every set bit, updates a corresponding bit in a target structure pointed to by a1 at offsets 7, 8, and 9 based on a predefined mapping of bit positions.
- `propagate_bitfield_mappings`: Reads bits from a source bitfield at a byte pointer and, based on bit indices stored in registers, conditionally sets specific bits in a series of destination bytes located at increasing offsets from a base pointer.
- `expand_bitmask_to_structure_2`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination structure pointed to by a1 at offsets 6, 7, and 8.
- `copy_bitfield_to_bytes`: The routine tests individual bits in four consecutive bytes pointed to by a pointer and sets corresponding bits in three bytes at offsets six, seven and eight from a base pointer.
- `propagate_bitmask_bytes`: The routine copies bits from three bytes pointed to by a pointer using a set of bit indices supplied in registers, and ORs the corresponding bits into three consecutive bytes pointed to by another pointer.
- `map_bits_to_bitmask`: Reads a bitstream from a buffer in a0 and, based on the value of each bit, sets specific bits in a three-byte bitmask located at offsets 5, 6, and 7 of a structure pointed to by a1.
- `propagate_bitmask_flags`: The routine reads a four-byte bitmask from a pointer and, using several input registers as bit selectors, sets corresponding bits in three bytes located at offsets five, six and seven from a base pointer.
- `copy_bitfield_to_bytes_2`: The routine copies bits selected by eight bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer offset.
- `map_bitmask_to_structure`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination structure pointed to by a1 at offsets 4 through 7.
- `map_collision_bits`: The routine reads a source byte stream through a pointer and, based on a set of bit tests driven by several registers, sets individual bits in three consecutive bytes pointed to by another pointer.
- `propagate_bitmask_to_bytes`: The routine copies bits from four bytes pointed to by a pointer into three bytes at an offset from a pointer.
- `map_bitmask_to_structure_2`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a target structure pointed to by a1 at offsets 3 through 6.
- `expand_bitmask_to_structure_3`: Reads a bitmask from a source buffer pointed to by a0 and, based on the status of specific bits, sets corresponding bits in a destination structure pointed to by a1 at offsets 3, 4, and 5.
- `map_bits_to_bitmask_2`: Reads a sequence of bits from a source buffer pointed to by a0 and, based on the position of each set bit, sets corresponding bits in a destination buffer pointed to by a1 at various offsets.
- `copy_bits_to_output_bytes`: The routine copies bits from four input bytes pointed to by a pointer, using bit positions supplied in registers, into four output bytes pointed to by an integer pointer.
- `copy_bitfield_to_bytes_3`: The routine copies bits selected by a set of bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer pointer, setting destination bits according to the source bits.
- `map_bits_to_bitmask_3`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination buffer pointed to by a1.
- `copy_bitplane_mask`: The routine copies bits from a four-byte source pointed to by a pointer, using bit positions supplied in registers, into four consecutive bytes pointed to by an integer pointer by setting individual bits with OR operations.
- `propagate_bitmask_bytes_2`: The routine reads a source byte stream via a pointer and, using a set of bit positions supplied in registers, conditionally sets bits in three destination bytes pointed to by an offset.
- `map_bit_permutation`: Reads bits from a source buffer pointed to by a0 and, based on a bit-mapping pattern defined by registers d0 through d7, sets corresponding bits in a destination buffer pointed to by a1.
- `map_bitfield_to_bytes`: Maps bits from four input bytes pointed to by a0 into four output bytes pointed to by a1 using a fixed permutation defined by d0, d1, and d2 through d7.

### Motorhead (1992)(Virgin)[cr CSL].adf bytes 11264-50688 (code never loaded by a reference run)

- `initialize_hardware`: Configures custom hardware registers including DMA control and interrupt settings, initializes CIA port directions and timers, and sets up color and sprite data pointers.
- `configure_hardware_registers`: Configures hardware registers including DMA control and color settings, performs bit manipulation operations on global variables, and handles input status checks.
- `handle_input_interrupt`: Checks for specific CIA interrupt conditions and updates a global variable based on joystick or mouse input status, then clears an interrupt request.
- `handle_joystick_input`: Reads joystick status from CIA hardware registers and updates a global variable with processed bit values, while configuring timer control registers based on input conditions.
- `write_input_to_hardware`: Writes values to CIA hardware registers and waits for specific bit conditions before returning.
- `delay_and_check_input`: Performs a delay loop by calling other routines and checking input status, returning when a counter reaches zero or input condition is met.
- `read_joystick_and_store`: Reads joystick status bits from hardware registers, stores the results in a global buffer, then reads mouse movement data and performs lookup operations before storing the final values.
- `calculate_bitmask_flags`: Tests bits in a register to set specific bits in another register based on bit 9, bit 1, and a logical transformation of the original value, then returns.
- `initialize_sprite_data`: Copies data from a table to sprite registers and clears multiple sprite data locations in hardware registers.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (cmp.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `fill_memory_with_zeros`: Fills a memory region with zero values by writing to addresses calculated from a base pointer and incrementing offset, then returns.
- `update_copper_list`: Updates copper list values by performing XOR operations on memory locations, calls another routine, and configures hardware registers based on computed values.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `clear_color_table`: Writes zero values to a sequence of color registers and corresponding global variables, clearing a color table.
- `frag_moveq_bra_lea`: Short code fragment that loads 31 into d0, then jumps to another point in the code, then loads the address of a fixed memory address into a1, then loads the address of a location in the code into a2, then jumps to another point in the code.
- `frag_moveq_lea_move_dbra_rts`: Short code fragment that loads 15 into d0, then loads the address of a fixed memory address into a1, then loads the address of a location in the code into a2, then copies the memory at a0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `frag_move_bra`: Short code fragment that copies 65535 to d0, then jumps to another point in the code.
- `frag_moveq_bsr_btst_bne_rts`: Short code fragment that loads 255 into d0, then loads 1 into d1, then calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `store_register_values`: Stores a word value to a global variable, sets a bit in another global variable if a condition is met, then copies multiple register values to memory locations.
- `update_color_registers`: Updates color register values by processing data from multiple memory locations, performing bitwise operations and arithmetic calculations on word-sized values, then stores the results to hardware color registers.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `process_data_table`: Processes a data table by multiplying values by two and setting a high bit, but does nothing else as all instructions are effectively no-ops.
- `modify_data_table`: Modifies a data table by multiplying values by two and setting a high bit, but does nothing else as all instructions are effectively no-ops.
- `setup_display_registers`: Configures various display hardware registers including bitplane control, window settings, and copper list pointers with specific values.
- `clear_memory_block`: Clears memory locations pointed to by a0 register using a decrementing loop with a word-sized counter initialized to 10499.
- `copy_memory_blocks`: Copies memory blocks in a nested loop structure, clearing the first word of each block and copying multiple long words between memory locations.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs three instructions (movea.l, movea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `transfer_memory_blocks`: Transfers memory blocks in a nested loop structure, copying words and long words between memory locations with specific addressing calculations.
- `shift_and_store_words`: Performs bitwise operations on data from a structure, shifts values left multiple times, and stores the results back to memory locations offset from the input pointer.
- `string_copy_with_flag`: Copies characters from one memory location to another until reaching a null terminator, then conditionally writes a value based on comparison with a global variable.
- `frag_lea_clr_cmpi_bne_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then clears the memory at a1 (advancing a1), then compares the memory at a0 (advancing a0) with 255, then branches if the last result was not zero, then returns.
- `process_graphics_data_2`: Performs bitwise AND operations on memory locations using multiple loop structures to process graphics data, then copies processed data blocks to different memory regions.
- `perform_bcd_addition`: Performs binary coded decimal addition on multi-byte values by processing each byte with carry propagation, updating memory locations in place with adjusted results.
- `subtract_bcd_values`: Performs binary coded decimal subtraction on a four-byte value using values from global variables and updates the result in place.
- `parse_and_copy_data`: Reads a numeric value from input data, calculates a memory offset based on that value, and copies 15 blocks of data from a source table to a destination buffer.
- `parse_and_copy_data_2`: Parses input bytes and converts them to numeric values, handling various character codes and performing arithmetic operations to determine output values for data processing.
- `update_display_hardware`: Configures display hardware registers and performs graphics operations by calling other routines, updates copper list values, and manages various display-related global variables.
- `initialize_and_call_functions`: Calls three library routines in sequence, then sets up multiple memory addresses with specific values before returning.
- `conditional_execution_with_register_check`: Checks if a register value is positive and verifies specific bits in hardware registers, then calls another routine if conditions are met.
- `initialize_hardware_registers`: Initializes and configures hardware registers for graphics and input handling by setting specific values, calling other routines to update system state, and managing conditional execution based on game state variables.
- `frag_move_rts`: Short code fragment that copies 2 to the memory at an offset from a0, then returns.
- `update_game_state`: Updates game object state variables including position, flags, and counters based on input conditions and performs conditional operations on memory locations.
- `frag_cmpi_beq_subq_bpl_addq_move_rts`: Short code fragment that compares the memory at an offset from a0 with 22, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then adds 1 to the memory at an offset from a0, then copies 3 to the memory at an offset from a0, then returns, then subtracts 4 from the memory at an offset from a0, then returns.
- `process_input_data`: Processes input data by reading bytes and calling subroutines based on specific conditions, with loops that handle different data markers and update pointers accordingly.
- `frag_lea_bsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then copies 200 to d0, then calls another routine, then loads the address of a location in the code into a1, then calls another routine, then returns.
- `memory_clear_and_setup`: Calls another routine, clears several memory locations, and sets up specific values in global variables before returning.
- `dispatch_graphics_operation`: Selects and dispatches a graphics operation based on sign tests of two word values, then jumps to one of three pre-defined code fragments to perform the actual graphics processing.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a3 (3 times in a row), then copies the memory at a2 (advancing a2) to the memory at a3 (advancing a3), then jumps to another point in the code.
- `update_graphics_bits`: Updates graphics bit patterns by performing bitwise OR and AND operations between memory locations and register values, then stores the results back to specific memory addresses.
- `process_graphics_data`: Processes graphics data by performing bitwise operations on memory locations using values from arrays and stores results in specific memory addresses.
- `calculate_and_store_address`: Performs arithmetic operations on register values to calculate an address, then stores that address in a hardware register and updates another memory location.

### Motorhead (1992)(Virgin)[cr CSL].adf bytes 51200-55808 (code never loaded by a reference run)

- `check_and_update_object_state`: Compares a pointer value with a stored memory address, checks a bit flag in a structure, and updates object state variables including flags, counters and pointers when the values differ.
- `handle_object_update`: Handles object state updates by checking various flags, decrementing counters, and calling other routines based on comparison results, with conditional branches that modify object properties.
- `initialize_object_fields`: Clears a memory location and applies a bitmask to another location, then returns immediately with a zero value.
- `lookup_and_multiply_values`: Uses a lookup table to retrieve values based on shifted and masked input, multiplies them by other values, and performs conditional checks before returning.
