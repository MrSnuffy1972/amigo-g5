# Game 2857 (BehindTheIronGate v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02857). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3373600 top-level bytes in 22 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 20 of 20 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 326 of 326 named (0 author symbols), 326 of 326 described (150 by rule, 170 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5244 of 5244 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 463190 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10751 of 10751 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 133829 |
| code | 45194 |
| data | 3194057 |
| padding | 8 |
| unused | 512 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 103 | 7 |
| BehindFloppy | 2 | 717 | 31 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7786 | 228 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2043 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 45 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| BehindTheIronGate (raw code file, load address unknown) | 1 | 0 | 0 |
| OSEmu.400 (raw code file, load address unknown) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |

## Cases handled

- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/Disk.1: raw disk image (983040 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0.hdf: hard-disk image (AmigaDOS OFS, 3584 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree BehindTheIronGate_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 1 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 4 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 4071 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 541 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0.hdf: 7 executed PCs whose RAM was overwritten before any snapshot match its bytes 663808-663984: recovered as a unit run at an address
- 11 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 4 first-run image unit(s) in 1 version group(s); 186 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/BehindTheIronGate: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/OSEmu.400: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 620 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 620 displacement
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/Disk.1: 4 logged loads cover 91648 bytes of the image
- RAMSCAN: 4 confirmed routine segment(s) from the run-end RAM image, 620 bytes, added as run-time units
- 2 never-loaded region(s), 463190 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 890880 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `manage_dma_operations` (BehindFloppy): Manages DMA operations by configuring hardware registers, controlling bit states of memory locations, and executing loops with conditional branches based on counters and status checks. Kind: disk hardware check. Pass path: The routine manipulates CIAB_PRB to control hardware signals and performs repeated checks via u1__sub_0_07A8() and u1__sub_0_070A(), suggesting a hardware-based verification (likely involving disk drive or floppy motor control). The loop st.
- `undecodable_bytes` (runtime segment an address): Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed. Kind: disk hardware check. Pass path: The routine checks CIAB_PRB (port B) to verify disk hardware presence or state, likely a track loader check that validates the disk drive's status before proceeding with data loading. When the check passes, execution continues normally; whe.
- `update_joystick_status` (runtime segment an address): Reads a global variable and if it's not zero, performs bit manipulation on a memory location using a calculated shift value derived from the variable's lower bits. Kind: disk hardware check. Pass path: The routine writes to CIAB_PRB to manipulate joystick port lines, likely checking for specific hardware responses or timing. The check passes if the expected response is detected, typically by reading back the port state after manipulation..

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_system_libraries`: Opens system libraries including exec library, sets up jump table entries for interrupt handlers, configures hardware registers including DMA control, and performs a final jump to execute the initialized code structure.
- `configure_hardware_registers`: Writes predefined values to multiple hardware registers including display control and interrupt settings, then performs a jump to another routine.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_movem_mulu_moveq_movea_jsr_rts`: Short code fragment that saves registers on the stack, then multiplies d0 by 5632 (unsigned), then multiplies d1 by 5632 (unsigned), then loads 1 into d2, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `update_screen_coordinates`: Calculates screen coordinates by multiplying width and height values with a fixed multiplier, adds the results to a global variable, and calls another routine through a function pointer.
- `wait_for_cia_status`: Polls a global variable until bit 6 is zero, provided that bit 7 of the CIAA Port A register is non-zero.

### BehindFloppy

- `initialize_memory_and_libraries`: Allocates memory blocks of specific sizes and initializes system libraries, setting up global variables with allocated pointers and performing hardware register configurations.
- `configure_hardware_and_copy_data`: Configures interrupt and DMA control registers, performs a loop of subroutine calls with decrementing counter, compares data values, and copies a fixed set of bytes from one memory location to another before executing the copied code.
- `frag_move_lea_dbra_jmp_moveq_rts`: Short code fragment that copies 10689 to d7, then loads the address of a fixed memory address into a0, then copies the memory at a3 (advancing a3) to the memory at a0 (advancing a0) (4 times in a row), then loops back while counting down d7, then jumps to another point in the code, then loads 1 into d0, then returns.
- `setup_character_data_2`: Initializes character data by copying word values to memory locations, performing bit manipulation operations, and calling decoding routines with specific parameters.
- `loop_decode_character_2`: Decodes character data in a loop by calling a subroutine 16 times, decrementing a counter each iteration, and processing data through multiple operations including memory addressing and bit shifts.
- `delay_and_setup`: Pauses execution for a specified duration using a delay function, then sets up character data by configuring hardware registers with predefined values and calling subsequent setup routines.
- `configure_display_params`: Configures display parameters by setting specific values in hardware registers related to graphics and video timing, then calls a routine to process character data based on these settings.
- `frag_lea_moveq_clr_addq_dbra_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d0, then clears the memory at a0, then adds 4 to a0, then loops back while counting down d0, then loads the address of a fixed memory address into a0, then copies 376 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then returns.
- `setup_character_data`: Sets up character data by copying word values to memory locations, performing bit manipulation operations, and calling decoding routines with loop counters.
- `loop_decode_character`: Decodes character data in a loop by calling a subroutine 16 times, decrementing a counter each iteration, and processing data through multiple memory addresses.
- `decode_character_data`: Decodes character data using lookup tables and bit manipulation operations, writing the decoded bytes to an output buffer while advancing pointers through a loop.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_movem_lea_movea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies a fixed memory address to a0, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `manage_dma_operations`: Manages DMA operations by configuring hardware registers, controlling bit states of memory locations, and executing loops with conditional branches based on counters and status checks.
- `process_graphics_data`: Processes graphics data by performing bitwise operations on memory values, XORing data with a global variable, and storing results in a destination buffer while counting down registers.
- `frag_move_eor_dbra_andi_rts`: Short code fragment that copies the memory at a3 (advancing a3) to d1, then exclusive-ors d1 into d0, then loops back while counting down d7, then masks d0 with an address, then returns.
- `initialize_graphics_structure`: Initializes various fields of a graphics structure with predefined values, reads a status word from the structure, checks a bit condition, and updates the structure based on that condition.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at a4, then branches if the last result was not zero, then returns.
- `frag_bset_bclr_bsr_rts`: Short code fragment that sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then calls another routine, then returns.
- `frag_bset_bclr_rts`: Short code fragment that sets bit 3 of the memory at a5, then sets bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `frag_bset_btst_beq_bsr_bra_clr_rts`: Short code fragment that sets bit 1 of the memory at a5, then tests bit 4 of the memory at a4, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code, then clears a fixed memory address, then returns.
- `adjust_timing_parameters`: Modifies timing parameters by clearing and setting a bit in memory, performing conditional arithmetic operations, and updating a global variable through a loop with decrementing counters.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 40 to d7, then calls another routine, then loops back while counting down d7, then calls another routine, then returns.
- `frag_tst_bmi_bpl_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was not negative, then returns.
- `frag_bclr_bsr_bset_rts`: Short code fragment that clears bit 0 of the memory at a5, then calls another routine, then sets bit 0 of the memory at a5, then returns.
- `decode_bit_stream_3`: Reads bits from a data stream and decodes them using a lookup table, writing decoded bytes to a destination buffer.
- `decode_bit_stream_2`: Processes a bit stream from a memory buffer using right rotation operations and branch conditions to decode values, then stores decoded byte.
- `decode_bit_stream`: Processes a bit stream from a memory buffer using right rotation operations and branch conditions to decode values, then stores decoded bytes.
- `decode_bits`: Processes bit streams from a memory buffer using right rotation operations and branch conditions to decode values, then stores decoded bytes into another memory area while managing control flow based on bit patterns.
- `frag_ori_bra`: Short code fragment that merges an address into d0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (clr.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_sprite_flags`: Tests bits 4 and 5 of a register value and calls another routine based on the results, with different memory addresses and counters used for each branch.
- `copy_sprite_data`: Copies 20 blocks of sprite data from a lookup table into a destination structure, advancing the source pointer and destination pointer after each block.
- `update_sprite_position`: Calculates new sprite position coordinates based on input values, updates sprite data in memory, and stores the resulting structure address and coordinates into a global variable table.
- `update_encoding_table`: Updates a lookup table used for encoding data by calculating indexed values from global variables and storing results at specific memory locations.
- `draw_projectile_trajectory`: Calculates and draws a projectile trajectory by computing step sizes, updating global counters, and writing graphics data to hardware registers through multiple iterations.
- `compute_collision_data`: Processes object coordinates to compute collision-related values including direction flags and distance metrics, then stores the results into a data structure.
- `update_object_attributes`: Updates object position and state data in hardware registers and memory tables based on input coordinates and control flags, then increments counters and calls a rendering routine when conditions are met.
- `update_gate_rendering`: Processes gate object attributes for rendering by reading control words from a table, copying data to custom hardware registers based on bit conditions, and updating position and size parameters.
- `update_rendering_data`: Updates several global variables with word values from memory, performs arithmetic operations including subtraction and bit shifts, and calls a routine through an indirect jump using data from a table.
- `handle_keyboard_input`: Reads a byte from the keyboard serial register, processes key press/release events based on specific scan codes, updates global variables with modified scan code values, and manages DMA control registers accordingly.
- `process_object_attributes`: Reads a control word from a table, then copies data from the table to custom hardware registers based on bits in that control word.
- `copy_object_attributes`: Copies object data from a source table to a destination based on bit flags in a control word, handling different data sizes including longwords and words.
- `initialize_object_state`: Sets up an object's initial state by copying data from lookup tables, clearing previous state information, and preparing control values for subsequent operations while managing object flags and memory segments.
- `initialize_object`: Initializes object state based on a control value, updates flags and data in a table, and performs related setup operations including clearing specific bytes and calling another routine.
- `update_object_flags`: Updates object state flags based on input parameters and performs conditional data copying from tables, setting specific bits in a status byte and storing multiple byte values to memory locations.
- `update_status_byte`: Compares a word value from memory with register d1, and if they are not equal, stores a byte value from another memory location into a table at offset 4, clears bit 1 of a status byte at offset 0, and writes a byte value from the table to a rendering buffer.
- `frag_lea_move_lsl_cmpi_beq_bra`: Short code fragment that loads the address of a fixed memory address into a3, then copies d2 to d4, then shifts d4 left by 5, then copies d1 to d3, then shifts d3 left by 5, then compares an indexed entry from a3 with 2, then branches if the last result was zero, then copies an indexed entry from a3 to d3, then jumps to another point in the code.
- `update_health_values`: Performs arithmetic operations on byte values from memory, compares calculated results with other values, and updates health-related data in memory including a global variable, byte values in a structure, and clears multiple longword values in a data structure.
- `initialize_game_state`: Clears multiple longword values in a data structure and writes a byte value to a memory location, then clears a bit in another memory location and sets a word value in a global variable.
- `frag_lea_move_lsl_bra`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies d1 to d3, then shifts d3 left by 5, then copies an indexed entry from a2 to an indexed entry from a3 (2 times in a row), then jumps to another point in the code.
- `update_rendering_index`: Iterates through a bit test loop to find an available index, updates a rendering index value in memory, stores the index in two different locations, and clears bit 2 of a status byte.
- `initialize_gate_object`: Initializes a gate object by setting specific bits in a status byte, then copying data from lookup tables based on object state and index.
- `update_gate_state_5`: Updates the state of a gate object by modifying several global variables based on table lookups, clamping values between 0 and 100, and clearing a specific bit in a status variable before returning.
- `frag_lea_move_lsl_bra_2`: Short code fragment that loads the address of a fixed memory address into a3, then copies d1 to d3, then shifts d3 left by 5, then copies an indexed entry from a3 to d3, then jumps to another point in the code.
- `initialize_gate_object_2`: Initializes object data for a gate based on a control word, copies attributes from tables, and updates status flags.
- `initialize_rendering_data_3`: Clears a word value in memory, sets multiple byte values in a structure including a status byte and several data fields, and updates related rendering buffer values based on conditional comparisons with global variables.
- `frag_lea_move_lsl_bra_3`: Short code fragment that loads the address of a fixed memory address into a3, then copies d1 to d3, then shifts d3 left by 5, then copies an indexed entry from a3 to d3, then jumps to another point in the code.
- `validate_and_copy_object_data`: Checks conditions based on object type and table entries, copies byte values from a table to global variables, and clears specific bits in a global variable before returning.
- `initialize_gate_data`: Initializes rendering data for a specific gate index by clearing memory regions, copying table values, and setting bit flags in global variables.
- `frag_lea_move_lsl_bra_4`: Short code fragment that loads the address of a fixed memory address into a3, then copies d1 to d3, then shifts d3 left by 5, then copies an indexed entry from a3 to d3, then jumps to another point in the code.
- `update_rendering_data_2`: Processes word-sized values from memory to calculate offsets, stores calculated longwords, and updates rendering-related data structures based on bit operations and shifts.
- `initialize_rendering_data_4`: Initializes rendering data for a specific index by clearing memory regions, copying table values, and setting bit flags in global variables.
- `frag_moveq_and_lsl_lea_movea_jmp`: Short code fragment that loads 15 into d1, then masks d1 with a fixed memory address, then shifts d1 left by 2, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to a1, then jumps to the address in a1.
- `handle_game_state`: Processes different game states based on a word value in register d0, updating a global variable and performing conditional operations including memory clearing and arithmetic calculations.
- `frag_tst_beq_cmpi_rts`: Short code fragment that tests d0, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then compares d0 with 4, then branches if the last result was zero, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_cmpi_beq_bne_clr_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then compares a fixed memory address with 3, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `validate_and_set_flag`: Checks multiple conditions including byte comparisons and bit field validations before setting a specific bit in a global flag variable and updating a table entry with a function pointer.
- `update_render_data`: Clears a longword at a fixed memory address, checks conditions involving another global variable, and updates rendering-related data with values from memory locations.
- `handle_game_state_3`: Compares a word value in register d0 against constants 3, 2, 4, and 5, and branches to different addresses based on the comparison results.
- `reset_game_variables`: Clears two word variables and sets several word and longword variables to specific constant values, then performs an indirect memory access operation.
- `update_game_state_2`: Checks a global variable for specific values and branches accordingly, updating the variable to 5 before returning.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then loads 2 into d2, then calls another routine, then copies 5 to a fixed memory address, then returns.
- `update_game_counters`: Checks multiple conditions involving word variables and updates counters, then sets a word variable to one if certain conditions are met.
- `update_gate_state`: Updates a global variable based on bit conditions and a calculated value derived from another global variable, then returns.
- `copy_and_execute`: Performs bounds checking and bit testing on global variables, copies data between memory regions using a loop, then calls a function pointer with data from the source region.
- `frag_move_lea_lsl_rts`: Short code fragment that copies a fixed memory address to d0, then loads the address of a fixed memory address into a2, then shifts d0 left by 5, then copies an indexed entry from a2 to d0, then copies d0 to a fixed memory address (5 times in a row), then returns.
- `update_game_state_3`: Reads a word value from a global memory location, performs bit shifting and comparison operations, then updates another global variable based on conditional logic.
- `check_collision_and_update`: Performs coordinate calculations and collision detection by reading values from global memory locations, comparing them with a fixed value, and checking bits in a large table.
- `frag_move_lsr_bra`: Short code fragment that copies d1 to d2, then shifts d2 right by 3, then jumps to another point in the code.
- `calculate_coordinate_shift`: Loads word values from memory locations relative to a1 into registers, performs arithmetic operations including additions and comparisons, and shifts a value from memory by three bits before branching to a label.
- `frag_move_add_lsr_bra`: Short code fragment that copies the memory at an offset from a1 to d2, then adds d2 to d2, then adds the memory at an offset from a1 to d2 (2 times in a row), then shifts d2 right by 5, then jumps to another point in the code.
- `frag_add_cmp_bgt_move_lsr_bra`: Short code fragment that adds d3 to d4 (2 times in a row), then adds d0 to d0, then compares d0 with d4, then branches if the comparison was greater, then copies the memory at an offset from a1 to d2, then adds the memory at an offset from a1 to d2, then shifts d2 right by 4, then jumps to another point in the code.
- `calculate_coordinate_limit`: Performs arithmetic operations on word values from memory locations relative to a1, calculates a shifted result, compares it with a constant, and updates a global variable to 25 if the comparison fails.
- `update_game_counters_2`: Checks multiple conditions involving word variables and updates counters with a different decrement value, then sets a word variable to one if certain conditions are met.
- `initialize_rendering_data`: Copies a fixed longword value to multiple memory locations, writes the low word of that value to several word locations, swaps the word value and writes it to additional word locations, then clears two word variables.
- `update_rendering_pointers`: Updates multiple global pointers used for rendering by swapping their values and clearing the old locations, then decrements a counter and resets it to a minimum value when it reaches zero.
- `calculate_rendering_positions`: Performs arithmetic operations on word values from memory, calculates offsets using bit shifts and additions, then stores calculated longword values in multiple memory locations.
- `update_rendering_positions`: Processes rendering coordinates by shifting and masking data from multiple tables, then updates structure pointers and calls another routine.
- `update_rendering_data_3`: Processes rendering coordinates by shifting and masking data from multiple tables, then updates structure pointers and calls another routine to handle the results.
- `handle_game_state_2`: Processes different game states based on a input value and updates global variables accordingly.
- `reset_game_timers`: Clears a word variable and sets several word and longword variables to specific constant values, then performs an indirect memory access operation.
- `decrement_game_counters`: Decrements a word variable and clears it if it becomes negative, then decrements another variable and clears a longword if conditions are met.
- `handle_rendering_state`: Checks rendering state values and performs multiplication operations on byte data from memory tables before calling a calculation routine.
- `process_game_input`: Tests various conditions involving word variables and sets flags based on comparisons, then updates several variables with specific values depending on the conditions.
- `frag_move_clr_tst_beq_rts`: Short code fragment that copies a fixed memory address to d1, then clears a fixed memory address, then tests d1, then branches if the last result was zero, then copies 18 to a fixed memory address, then returns.
- `set_handler_state_zero`: Writes zero to a global variable and two other RAM bytes and then returns.
- `initialize_rendering_data_2`: Copies a fixed longword value to multiple memory locations, writes the low word of that value to several word locations, swaps the word value and writes it to additional word locations, then clears two word variables.
- `initialize_rendering_data_6`: Sets specific values in multiple global variables based on conditions, then performs arithmetic operations and writes results to memory locations.
- `calculate_rendering_positions_3`: Calculates rendering positions using lookup tables, performs arithmetic operations on coordinates, and writes pixel data to memory locations.
- `calculate_rendering_positions_2`: Calculates rendering positions using lookup tables, performs arithmetic operations on coordinates, and writes pixel data to memory locations with specific offsets.
- `frag_cmpi_beq_tst_rts`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then tests d0, then branches if the last result was zero, then returns.
- `frag_move_clr_bra`: Short code fragment that copies an address to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies 10 to a fixed memory address, then jumps to another point in the code.
- `initialize_game_state_2`: Checks the value in register d0 against constants 1 and 2, branches to different locations based on the comparison results, and sets specific memory locations to predefined values when the condition is not met.
- `update_game_state`: Updates multiple game state variables based on conditional checks and arithmetic operations, then performs a table lookup to store a value at a specific memory location.
- `update_rendering_state`: Updates a rendering state variable based on data fetched from tables, then calls another routine for each of 4 elements before returning.
- `frag_lea_moveq_move_lsl_movea_jmp`: Short code fragment that loads the address of a fixed memory address into a2, then loads 0 into d1, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a2 to a2, then jumps to the address in a2.
- `adjust_sprite_values`: Reads two 16-bit values from global variables, processes them by shifting, subtracting, and combining bits, then stores the results in two other global variables.
- `frag_lea_adda_move_lsl_addq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies the memory at a1 to d4, then shifts d4 left by 3, then copies a fixed memory address to an indexed entry from a1 (3 times in a row), then adds 1 to the memory at a1, then returns.
- `update_object_attributes_2`: Reads a control word from a table, then copies data from the table to custom hardware registers based on bits in that control word.
- `update_gate_attributes`: Updates graphics attributes for a gate object, including position, size, and rendering parameters.
- `update_object_attributes_3`: Updates object attributes in custom hardware registers based on control word bits, increments counters, and modifies a global variable with bit masking.
- `frag_movea_jmp`: Short code fragment that copies a fixed memory address to a2, then jumps to the address in a2.
- `process_gate_flags`: Reads object state values from a table, compares them with global variables, sets flags based on sign tests, and updates a target table with copied data while clearing the source entries.
- `update_rendering_data_4`: Calculates table indices using a global variable and performs multiple longword transfers between memory locations, then calls another routine and executes a function pointer from a global table before returning.
- `validate_and_update_state`: Checks multiple conditions involving global variables and updates state flags and counters based on the evaluation results.
- `validate_collision_data`: Validates collision data by comparing structure values, performs bit operations on coordinate data, and sets specific memory values when conditions are met.
- `frag_move_rts`: Short code fragment that copies 40 to a fixed memory address, then copies 65532 to a fixed memory address, then returns.
- `frag_lea_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a3 into a3, then loops back while counting down d6, then returns.
- `set_bit_in_mask`: Sets a specific bit in a memory mask value based on an index derived from structure data, then updates related memory locations with new values.
- `clear_bit_in_mask`: Clears a specific bit in a memory mask value based on an index derived from structure data, then updates related memory locations with new values.
- `frag_cmpi_bne_move_bsr_rts`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 26092 to d0, then calls another routine, then returns.
- `frag_cmpi_bne_move_bsr_rts_2`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 24718 to d0, then calls another routine, then returns.
- `frag_cmpi_bne_move_bsr_rts_3`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 25584 to d0, then calls another routine, then returns.
- `frag_cmpi_bne_move_bsr_rts_4`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 25256 to d0, then calls another routine, then returns.
- `update_structure_counter`: Increments a counter in a structure and uses the counter value to calculate an address offset for storing a word value at a specific location.
- `modify_movement_value`: Modifies a movement value in a structure by adding or subtracting calculated amounts, performs bit testing operations, and updates related flags based on conditions.
- `adjust_counter_value`: Calculates a counter value based on an input and global variable, clamps it to a maximum limit, and updates a byte in memory with the result.
- `adjust_byte_value`: Adjusts a byte value at offset 10 of a structure by adding a calculated amount, toggling a bit flag during the process, and clamping the result to a range between 0 and 224 before storing it back.
- `frag_tst_bne_bsr_ori_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then calls another routine, then merges 254 into the memory at a4, then returns.
- `initialize_rendering_values`: Initializes various rendering parameters based on input values, sets memory locations with specific word values, and handles conditional logic for different rendering states.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `update_gate_state_3`: Updates the state of a gate structure by modifying its health and status flags based on a global variable, then writes specific values to two memory locations before branching to a label.
- `frag_move_bsr_beq_bne_btst_ori_bra`: Short code fragment that copies 160 to d5, then calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then merges 192 into the memory at an offset from a1, then copies 8000 to d2, then jumps to another point in the code.
- `update_entity_state`: Updates an entity's state by modifying flags and position data based on conditional checks, then performs a loop of operations before returning.
- `frag_bsr_beq_bne_move_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_2`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_2`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_3`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_2`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `update_gate_state_4`: Updates the state of a gate structure based on bit tests and arithmetic operations, then modifies global variables and calls another routine before branching to a label.
- `frag_move_bsr_beq_bne_btst_ori_bra_2`: Short code fragment that copies 160 to d5, then calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then merges 192 into the memory at an offset from a1, then copies 8000 to d2, then jumps to another point in the code.
- `update_gate_state_2`: Updates a gate's state byte based on collision flags and distance checks, then performs a loop of conditional operations modifying additional state bytes before setting a final state value.
- `frag_bsr_beq_bne_move_bra_3`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra_2`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_4`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_4`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_5`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_6`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_3`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `update_gate_state_6`: Updates a gate-related state variable by subtracting a value from a structure field, then performs conditional operations based on bit tests and comparisons before writing to global variables.
- `initialize_rendering`: Loads a word value of 160 into register d5, then calls another routine to perform rendering calculations.
- `update_collision_state`: Updates collision-related state bytes in a structure based on bit tests and comparisons, then performs a loop of arithmetic and conditional operations before returning.
- `frag_bsr_beq_bne_move_bra_5`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra_3`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_6`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_7`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_8`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_9`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_3`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_4`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `update_gate_state_7`: Updates the state of a gate structure based on a global variable and conditional checks, modifying byte values at specific offsets and setting flags in the structure.
- `setup_collision_check`: Loads a word value of 160 into register d5, then calls another routine to perform rendering calculations.
- `update_collision_state_2`: Updates collision-related state flags and modifies a byte value based on conditional checks and bit operations, then performs a loop of subroutine calls with decrementing counter and conditional branches.
- `frag_bsr_beq_bne_move_bra_7`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra_4`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_8`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_10`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_11`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_12`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_4`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_5`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `update_movement_state`: Updates movement-related flags and position data based on boundary checks and bit tests, then performs conditional operations including setting status bytes and calling additional routines.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_6`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 60 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `decrement_and_branch`: Decrements a byte value at offset 16 of a structure, then checks conditions based on bits in a byte at offset 8 and a word at offset 14 before writing constants to global memory locations and branching.
- `initialize_rendering_2`: Sets a word value to 160 in register d5, then calls another routine and branches based on the result.
- `process_collision_sequence`: Processes a collision handling sequence by calling multiple routines based on conditional checks, updating byte values at specific offsets in memory structures, and setting bit flags in a global variable.
- `frag_bsr_beq_bne_move_bra_9`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra_5`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_10`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_13`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_14`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_15`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_5`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `calculate_damage_value`: Computes a damage value based on distance calculations between two points, applies multiplication and division operations, then updates various game state variables accordingly.
- `update_collision_data`: Processes collision detection by comparing byte values with global variables, updating memory locations based on bit flag checks, and modifying structure fields through calculated addresses.
- `process_collision_data`: Processes collision data by performing bit operations, updating memory locations with calculated addresses, and modifying bit flags in a lookup table.
- `copy_rendering_data`: Copies longword values from a lookup table to a destination buffer using an index calculated from a global variable, then decrements that global variable.
- `calculate_lookup_address`: Calculates an address for a lookup table by combining byte values from a structure with shift and add operations, then returns the computed address.
- `frag_move_moveq_or_and_rts`: Short code fragment that copies the memory at a5 to d1, then loads 1 into d5, then merges d6 into d5, then masks d5 with an indexed entry from a4, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then copies 14 to a fixed memory address, then copies 25 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_moveq_or_and_rts_2`: Short code fragment that copies the memory at an offset from a5 to d1, then loads 1 into d5, then merges d6 into d5, then masks d5 with an indexed entry from a4, then returns.
- `frag_move_moveq_or_and_rts_3`: Short code fragment that copies the memory at an offset from a5 to d1, then loads 1 into d5, then merges d6 into d5, then masks d5 with an indexed entry from a4, then returns.
- `frag_move_moveq_or_and_rts_4`: Short code fragment that copies the memory at an offset from a5 to d1, then loads 1 into d5, then merges d6 into d5, then masks d5 with an indexed entry from a4, then returns.
- `validate_movement_conditions`: Validates movement conditions by comparing byte values with global variables, checking bit flags in memory, and returning specific values based on these comparisons.
- `validate_movement_left`: Validates leftward movement conditions by comparing byte values with global variables, checking bit flags in memory, and returning early if conditions are not met.
- `validate_movement_right`: Validates rightward movement conditions by comparing byte values with global variables, checking bit flags in memory, and returning early if conditions are not met.
- `validate_movement_up`: Validates upward movement conditions by comparing byte values with global variables, checking bit flags in memory, and returning early if conditions are not met.
- `frag_movea_move_jmp`: Short code fragment that copies the memory at an offset from a5 to a6, then copies d5 to d4, then jumps to the address in a6.
- `frag_movea_move_jmp_2`: Short code fragment that copies the memory at an offset from a5 to a6, then copies d5 to d4, then jumps to the address in a6.
- `frag_movea_moveq_and_jmp`: Short code fragment that copies the memory at an offset from a5 to a6, then loads 1 into d4, then masks d4 with d5, then jumps to the address in a6.
- `frag_movea_move_jmp_3`: Short code fragment that copies the memory at an offset from a5 to a6, then copies d5 to d4, then jumps to the address in a6.
- `modify_movement_flags`: Modifies movement state flags based on bit tests and global conditions, updating a counter field and setting specific bits in memory locations.
- `update_velocity_state`: Updates velocity-related state by masking a byte value with 63, testing a bit flag, and conditionally modifying another byte field based on arithmetic operations.
- `validate_movement_bounds`: Validates movement boundaries by comparing word values against global variables using addition and subtraction operations, returning early if out of bounds.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `frag_add_cmp_bpl_rts`: Short code fragment that adds a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not negative, then returns.
- `initialize_rendering_data_5`: Initializes rendering data by clearing longword values in two memory regions and comparing addresses from a lookup table, calling another routine when address comparisons are not equal or zero.
- `process_rendering_bits`: Processes bit fields from memory by iterating through data, testing individual bits, and storing calculated addresses in a lookup table based on bit test results.
- `initialize_game_variables`: Initializes various game variables by performing arithmetic operations on a lookup table, clearing memory blocks, and setting multiple global variables to specific values.
- `process_memory_block`: Processes a memory block by clearing initial entries, performing arithmetic operations on data from a fixed address, and comparing results with a value at a specific offset.
- `initialize_graphics_registers`: Sets up multiple graphics hardware registers with specific values including a color palette entry, screen control words, and memory pointers for display lists.
- `process_pixel_data`: Processes pixel data by copying and transforming byte values between multiple memory locations, updating counters and applying bitwise operations including negation and complement.
- `initialize_rendering_data_7`: Clears multiple global variables and initializes rendering parameters by processing a lookup table, updating memory locations with calculated values, and setting up graphics data structures.
- `update_hardware_registers`: Processes a series of operations involving word comparisons and conditional branches, updating data in memory locations.
- `update_graphics_data`: Loads graphics parameters from a table using a byte index, performs calculations on the values, and stores the results into global variables.
- `frag_movem_lea_clr_sub_eori_cmpa_blt_cm`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a5, then clears d6, then subtracts the memory at a5 (advancing a5) from d6, then exclusive-ors 6536 into d6, then compares a5 with 38814, then branches if the comparison was less, then compares d6 with a fixed memory address, then jumps to another point in the code.
- `decode_bit_pattern_2`: Reads bits from a data stream to form a pattern, then uses the pattern to copy bytes from a lookup table.
- `decode_bit_pattern`: Reads bits from a data stream to form a pattern, then uses the pattern to copy bytes from a lookup table.
- `decode_bits_and_copy_2`: Processes bit sequences from a data stream to determine copy operations, then copies bytes from a lookup table based on those operations.
- `decode_bits_and_copy`: Processes bit sequences from a data stream to determine copy operations, then copies bytes from a lookup table based on those operations.
- `frag_ori_bra_2`: Short code fragment that merges an address into d0, then jumps to another point in the code.
- `frag_movea_clr_sub_eori_cmpa_bcs_lea_cm`: Short code fragment that copies 44502 to a0, then clears d7, then subtracts the memory at a0 (advancing a0) from d7, then exclusive-ors 6366 into d7, then compares a0 with 45990, then branches if the carry flag is set, then loads the address of a fixed memory address into a0, then compares d7 with the memory at an offset from a0, then jumps to another point in the code.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `update_joystick_status`: Reads a global variable and if it's not zero, performs bit manipulation on a memory location using a calculated shift value derived from the variable's lower bits.
- `frag_lea_moveq_sub_eori_cmpa_bcs_cmp_br`: Short code fragment that loads the address of a fixed memory address into a4, then loads 14 into d2, then subtracts the memory at a4 (advancing a4) from d2, then exclusive-ors 453 into d2, then compares a4 with 23602, then branches if the carry flag is set, then compares d2 with a fixed memory address, then jumps to another point in the code.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `clear_audio_flags`: Clears multiple audio-related flags and resets several global variables to zero, including a counter and status words.
- `update_gate_state_8`: Processes state changes for a gate mechanism based on a global variable value, updating multiple global variables and memory locations.
- `calculate_checksum`: Processes bytes from a memory buffer through a series of bitwise operations including XOR, addition, and subtraction to produce a 40-bit result.
- `process_byte_sequence`: Processes bytes from a memory buffer using XOR and addition operations with specific offsets, then applies bit masking to the results.
- `frag_movea_clr_sub_eori_cmpa_blt_lea_cm`: Short code fragment that copies 27766 to a2, then clears d6, then subtracts the memory at a2 (advancing a2) from d6, then exclusive-ors 536 into d6, then compares a2 with 49104, then branches if the comparison was less, then loads the address of a fixed memory address into a2, then compares d6 with the memory at an offset from a2, then jumps to another point in the code.
- `initialize_game_state_3`: Initializes multiple global variables with specific values, clears several memory blocks, and sets up DMA channel configurations.
- `update_memory_blocks`: Updates multiple memory blocks by performing bitwise OR and AND operations on data fetched from tables based on a division result.
- `frag_movea_clr_sub_eori_cmpa_blt_lea_cm_2`: Short code fragment that copies 36592 to a4, then clears d7, then subtracts the memory at a4 (advancing a4) from d7, then exclusive-ors 224 into d7, then compares a4 with 45076, then branches if the comparison was less, then loads the address of a fixed memory address into a4, then compares d7 with the memory at an offset from a4, then jumps to another point in the code.
- `initialize_data_structure`: Loads data from a table into memory locations using an index calculated from a byte value, then jumps to another address.
- `wait_vposr_change`: Waits for the vertical position register to change from specific values, using a loop that checks the register until it equals -1 and then -2, while decrementing a counter.
- `frag_jmp_movea_rts`: Short code fragment that jumps to another point in the code, then copies the top of the stack to a3, then returns.
- `update_audio_parameter`: Loads a value from a global variable and stores it at an offset in another global variable, then performs bit manipulation on a hardware register before jumping to a fixed address.
- `setup_audio_parameters`: Initializes audio parameters by loading addresses and values, then performs bit manipulation on a hardware register before jumping to a fixed location.
- `disable_dma_channels`: The routine writes to a global variable five times, the last write storing a value that sets bit 15.
- `manage_audio_dma_2`: Increments a global byte counter and performs conditional operations based on its value, including clearing flags and calling other routines.
- `update_audio_period`: Updates the audio period register based on values from a table and global state, with conditional modifications to audio parameters and period settings.
- `update_sprite_data`: Loads sprite configuration data from tables using calculated indices, performs bit manipulation on input values, and stores the processed results into a structure.
- `manage_audio_dma`: Enables DMA channels, copies data from memory tables to audio registers, and manages counters and flags in a complex state machine.
- `process_input_value`: Reads a value from a structure, performs conditional operations based on its bits, updates a global variable, and stores a modified value in another structure field before returning.
- `update_position_value`: Copies a word value from a structure at offset 16 of a6 to offset 6 of a5, then performs conditional operations based on bits in another structure field and updates the copied value accordingly.
- `lookup_and_compare`: Performs a table lookup using a calculated index derived from input data, stores the result in a global variable, and compares it with another value to set a status flag.
- `adjust_and_lookup`: Adjusts a value in a local structure based on input conditions, then performs a table lookup using the adjusted value to update a global variable.
- `calculate_and_store_value`: Processes input data through multiple arithmetic operations and conditional branches, then stores the final result in a global variable and updates another global variable based on the processed value.
- `process_input_data`: Processes input data through multiple arithmetic operations and conditional branches, then stores the final result in a global variable and returns a pointer to the processed value.
- `store_nibble_value`: Extracts the lower nibble from a byte in the structure and stores it at a specific offset, then returns immediately.
- `negate_and_advance_string`: The routine updates a signed byte field using a nibble from a byte at offset 1F and a table of values, then clears the field if its high bit is set.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 3 into d0, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_encryption_data`: Loads a byte from memory, uses it as an index to calculate a shift amount, performs bit manipulation operations on a global variable, and updates multiple global variables with values read from memory tables.
- `decode_and_execute`: Decodes byte sequences from memory using lookup tables, stores results to specific memory locations, performs XOR operations on a register, then executes a jump table.
- `update_memory_operands`: Reads bytes from a table using values from a data stream as indices, writes the retrieved bytes to specific memory locations, and performs XOR operations on a value in memory.
- `update_encryption_table_3`: Reads bytes from a buffer through a pointer, uses them as indices into another table, stores results to global variables, and performs XOR operations on a word in a global array.
- `update_encryption_table_1`: Reads bytes from a buffer through a pointer, uses them as indices into another table, stores results to global variables, and performs XOR operations on a 16-bit value at a fixed offset.
- `update_encryption_table_2`: Reads bytes from a buffer through a pointer, uses them as indices into another table, stores results to global variables, and performs XOR operations on a value in a structure.
- `update_encryption_table`: Reads bytes from a buffer through a pointer, uses them as indices into another table, stores results to global variables, and performs XOR operations on a word in memory with a constant value.
- `frag_addq_move_bra_tst_beq_lea_jmp`: Short code fragment that adds 2 to a6, then copies an address to d2, then jumps to another point in the code, then tests d4, then branches if the last result was zero, then copies an indexed entry from a2 to d0, then loads the address of an indexed entry from a2 into a4, then copies an indexed entry from a2 to d7, then jumps to another point in the code.
- `decrypt_and_store`: Reads bytes from a buffer through a pointer, uses them as indices into a table, stores results to global variables, and performs XOR operations on a memory location.
- `decrypt_and_xor_2`: Reads bytes from a buffer through a pointer, uses them as indices into a table, stores results to global variables, and performs XOR operations on a value in a structure.
- `decrypt_and_xor`: Reads bytes from a buffer through a pointer, uses them as indices into a table, stores results to global variables, and performs XOR operations on a memory location with a constant value.
- `calculate_shift_indices`: Reads a byte from memory, uses it as an index to calculate a shift amount, then performs bit manipulation operations on a global variable using that shift value.
- `update_smc_operands`: Reads byte values from a table using indices from a data stream, writes them to specific memory locations, and toggles a word value at a fixed offset multiple times.
- `update_encrypted_data`: Reads bytes from a table using values from a4 as indices, writes them to global variables, and XORs a word value with memory at a6 offset 42 multiple times.
- `update_encryption_table_4`: Reads a byte from memory, uses it as an index to calculate a shift amount, then performs bit manipulation operations on a global variable us.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_move_rts`: Short code fragment that copies the memory at a1 to a0, then copies the memory at an offset from a0 to the memory at an offset from a1, then returns.
- `setup_copper_list`: Configures a copper list by setting up various hardware registers and handling conditional logic based on input parameters, with potential interrupt setup.
- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_jmp`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_swap_rts`: Short code fragment that copies d1 to a fixed memory address, then swaps the halves of d1, then copies d1 to a fixed memory address, then copies d2 to a fixed memory address, then swaps the halves of d2, then copies d2 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ext_or_rts`: Short code fragment that sign-extends d0, then merges d0 into a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compare_and_store`: Compares values from a table with registers, updates a global variable with a constant if all comparisons pass, then returns.
- `frag_addq_dbra_rts`: Short code fragment that adds 1 to d2, then adds 8 to a1, then loops back while counting down d7, then returns.
