# Game 4436 (monaco (19xx)(-)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04436). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901906 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 44 of 44 named (0 author symbols), 44 of 44 described (12 by rule, 25 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 577 of 577 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1437 of 1437 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 382557 |
| code | 5338 |
| data | 167701 |
| padding | 1222 |
| unused | 345088 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Monaco (19xx)(-).adf:monaco | 1 | 216 | 5 |
| Monaco (19xx)(-).adf:intro | 3 | 1178 | 35 |
| Monaco (19xx)(-).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |

## Cases handled

- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- monaco (19xx)(-)/Monaco (19xx)(-).adf:monaco: Titanics Cruncher 1.1 (xfd) stream found by ancient scan (115788 -> 391636 bytes) but only 1 of 89 sampled windows are in reference RAM: not used
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 74 bytes, added as run-time units

## Cracktros (kept, not protection)

- Monaco (19xx)(-).adf:intro

## Copy protection found

- none found

## Functions


### Monaco (19xx)(-).adf:monaco

- `initialize_game_memory`: Allocates memory for game structures, initializes system resources including library handles, and sets up data processing operations on allocated memory regions before returning control to the caller.
- `frag_movem_move_jsr_movea_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies a location in the code to d2, then copies 5120 to d3, then calls another routine, then restores saved registers from the stack, then copies a location in the code to a0, then returns.
- `process_data_blocks`: Processes data blocks by shifting a value left, checking for zero result, and calling another routine when the result is not zero.
- `frag_moveq_lsl_bne_bsr_roxl_dbra_rts`: Short code fragment that loads 0 into d2, then shifts d0 left by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_move_cmpa_bne_bsr_roxl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares a0 with a location in the code, then branches if the last result was not zero, then calls another routine, then copies 16 to the condition codes, then rotates d0 left through the extend flag by 1, then returns.

### Monaco (19xx)(-).adf:intro

- `main_loop_with_input_handling`: Initializes system registers, enters loops that wait for specific conditions, processes input from hardware buttons, and configures video and audio hardware settings before returning.
- `frag_move_clr_bsr_rts`: Short code fragment that copies an address to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then clears the memory at an offset from a6, then copies 17182 to the memory at an offset from a6, then copies 17102 to the memory at an offset from a6, then copies 16424 to the memory at an offset from a6, then calls another routine, then returns.
- `process_input_character`: Reads characters from a buffer, tests their type, and updates global variables based on character values.
- `initialize_video_registers`: Initializes video register values by setting specific memory locations with predefined constants and performing arithmetic operations on pointers.
- `frag_move_clr_movea_moveq_jsr_rts`: Short code fragment that copies an address to the memory at an offset from a6, then clears the memory at an offset from a6, then copies 17102 to a0, then loads 3 into d0, then copies a0 to the memory at an offset from a6, then copies 16040 to the memory at an offset from a6, then calls another routine, then returns.
- `update_memory_values`: Updates memory values in a loop by decrementing byte values at specific offsets and advancing a pointer through memory blocks.
- `frag_cmpi_bne_beq_rts`: Short code fragment that compares the memory at an offset from a6 with 255, then branches if the last result was not zero, then compares the memory at an offset from a6 with 255, then branches if the last result was zero, then returns.
- `setup_video_and_audio`: Saves current register values to a memory location, configures video and audio hardware registers with specific values, and calls other routines to handle audio channel updates and interrupt processing.
- `initialize_graphics_system`: Opens and closes a graphics library, reads register values from hardware locations, writes predefined constants to memory addresses, and sets up video display registers with specific configurations.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `initialize_game_data`: Initializes game data structures by copying memory locations, performing arithmetic operations on pointers, and setting up various configuration parameters.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_counter_and_branch`: Increments a byte value at a fixed memory location and compares it with another fixed value, branching based on the comparison result.
- `update_audio_channels_2`: Processes audio channel updates for four stereo audio registers, handling period values and global variable interactions before returning.
- `update_audio_channels`: Configures audio channel parameters using lookup tables based on input data, then updates audio registers and DMA control settings.
- `process_input_code`: Reads an input code from a structure, performs different operations based on the code value, and updates position or state variables accordingly.
- `update_position`: Reads an input code from a structure, performs different operations based on the code value, and updates position or state variables accordingly.
- `process_position_and_direction`: Processes position data through a lookup table to determine movement direction, updates control flags based on comparison results, and sets output values in memory locations before returning.
- `update_position_and_collision`: Updates position values based on input parameters, performs collision detection with a lookup table, and sets result values in memory locations while handling various conditional branches.
- `calculate_movement_values`: Processes input data to calculate movement parameters, updates position values based on computed results, and modifies related control flags while handling boundary conditions and arithmetic operations.
- `process_input_data`: Reads input data from a structure and processes different input codes to update various game state variables, including movement parameters, control flags, and sprite configurations.
- `configure_input_parameters`: Sets input parameter values in memory locations, handles conditional logic for different input states, and manages data transfer operations with DMA registers before returning.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `frag_movea_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies a fixed memory address to a6, then calls another routine, then returns.
- `initialize_dma_channels`: Sets up DMA channel control registers by modifying bits in memory locations, then performs a series of operations including reading from hardware ports and updating control flags before returning.
- `frag_bsr_bchg_rts`: Short code fragment that calls another routine, then flips bit 2 of the memory at a5, then calls another routine (2 times in a row), then flips bit 2 of the memory at a5, then calls another routine (2 times in a row), then returns.
- `configure_display_settings`: Configures display settings by setting various register values, performing bit tests on status flags, and implementing a loop that continues until a specific condition is met or a timeout occurs.
- `process_data_transformations`: Processes data transformations by performing bitwise operations on memory values, calculating addresses using shift operations, and storing results in memory locations.
- `frag_bclr_bsr_dbra_rts`: Short code fragment that clears bit 1 of the memory at a5, then calls another routine, then loops back while counting down d6, then returns.
- `frag_lea_bsr_bset_btst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a4, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then calls another routine (2 times in a row), then sets bit 1 of the memory at a5, then calls another routine, then tests bit 4 of the memory at a4, then branches if the last result was not zero, then returns.
- `modify_control_flags`: Modifies control flags in a memory location by setting and clearing specific bit positions.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of the memory at a4, then branches if the last result was not zero, then returns.
- `toggle_interrupt_flags`: Toggles interrupt flags by clearing and setting specific bits in a memory location.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 4 of the memory at a4, then branches if the last result was not zero, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 3000 to d0, then loops back while counting down d0, then returns.

### Monaco (19xx)(-).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `restore_runtime_context_return_minus_one`: Sets d0 to minus one, removes four stack bytes, stores a runtime pointer, restores d2 through d7 and a2 through a6, then returns.
- `execute_system_calls`: Executes system calls through the Amiga OS library interface by preparing parameters and calling functions multiple times.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `cold_reboot_via_expansion_reset`: Calls the expansion library's reset function with a chip memory allocation size of an address bytes, then calls the graphics library's loadview to load a view at chip address an address.
