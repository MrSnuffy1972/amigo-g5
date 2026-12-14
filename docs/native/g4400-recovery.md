# Game 4400 (MightyBombJack v1.3 0536): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04400). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1654294 top-level bytes in 16 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 18 of 18 units identical (bytes and relocations), 30 raw-word lines |
| Functions named and described | pass, 351 of 351 named (0 author symbols), 351 of 351 described (167 by rule, 184 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6551 of 6551 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 13383 of 13383 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 407137 |
| code | 49356 |
| data | 1060069 |
| padding | 4868 |
| unused | 132864 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 180 | 18 |
| logged disk load from Disk.1 | 1 | 306 | 21 |
| logged disk load from Disk.1 | 1 | 10214 | 136 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 257 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 567 | 56 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 472 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 779 | 44 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 507 | 32 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 61 | 34 |

## Cases handled

- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536_hdf/MightyBombJack/Disk.1: raw disk image (718848 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536.hdf: hard-disk image (AmigaDOS OFS, 1760 blocks): its filesystem parses and all 6 files in it are byte-identical to the extracted tree MightyBombJack_v1.3_0536_hdf, which is recovered file by file; no block outside the filesystem holds data
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 9 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s2): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s2): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 460 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536_hdf/MightyBombJack/Disk.1: 9 logged loads cover 442368 bytes of the image
- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536_hdf/MightyBombJack/Disk.1: 5 track-loaded chunks found in recovered runtime segments and classified through them
- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536_hdf/MightyBombJack/Disk.1: chunks 0-3 (bytes 0-1024) outside the filesystem hold data, not code (opcode density 0.049, entropy 4.38)
- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536_hdf/MightyBombJack/Disk.1: chunks 1656-1656 (bytes 423936-424192) hold ASCII text
- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536_hdf/MightyBombJack/Disk.1: chunks 1680-1759 (bytes 430080-450560) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.27)
- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536_hdf/MightyBombJack/Disk.1: chunks 1776-2012 (bytes 454656-515328) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.00)
- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536_hdf/MightyBombJack/Disk.1: chunks 2304-2304 (bytes 589824-590080) outside the filesystem hold data, not code (opcode density 0.031, entropy 5.09)
- MightyBombJack_v1.3_0536/MightyBombJack_v1.3_0536_hdf/MightyBombJack/Disk.1: chunks 2310-2367 (bytes 591360-606208) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.12)
- 1 packed track region(s), 44800 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `frag_clr_lea_move_rts` (Disk.1 +an address loaded at an address (6144 bytes)): Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a5, then copies 38144 to the memory at an offset from a5, then copies 25088 to the memory at an offset from a5, then copies 37154 to the memory at an offset from a5, then returns. Kind: disk hardware sync check. Pass path: The routine sets up ADKCON and DSKSYNC registers, likely checking for a specific disk sync pattern. If the check passes (i.e., the expected sync value is detected), execution continues normally; if not, it may jump to a different path or tr.
- `configure_io_ports` (Disk.1 +an address loaded at an address (6144 bytes)): Sets up CIA port configurations, manipulates bit patterns in memory, and controls joystick/mouse input handling with a delay loop. Kind: disk hardware check. Pass path: CIAB_PRB is manipulated to check for specific hardware state (e.g., CIA port bits), and the routine waits for a condition via sub_0226() — likely checking for a particular disk drive or hardware response. The check passes if sub_0226() retu.
- `frag_move_ori_tst_beq_bclr_rts` (Disk.1 +an address loaded at an address (6144 bytes)): Short code fragment that copies a fixed memory address to d2, then merges 4 into d2, then tests d0, then branches if the last result was zero, then clears bit 2 of d2, then copies d2 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: branch taken when in_D0w == 0 (the bclr operation is executed).
- `control_port_bits` (Disk.1 +an address loaded at an address (6144 bytes)): Checks a hardware status bit, modifies port values through bit set/clear operations, and executes a delay loop based on a counter. Kind: disk hardware check. Pass path: The loop continues until bit 4 of CIAA_PRA is clear, then _DAT_00001020 is set to 0 and the function returns. A successful check would proceed past the initial bit check and execute the return..
- `update_game_state_2` (Disk.1 +an address loaded at an address (6144 bytes)): Updates a global variable based on input and hardware register values, performs bitwise operations on memory locations, and handles conditional execution paths for positive and negative differences. Kind: disk hardware check. Pass path: The routine updates game state based on CIAB_PRB changes and performs bit manipulation on hardware registers. A successful check would proceed through the 'addi.w #an address, an address.w' and 'subi.w #an address, an address.w' instructions after the bsr.w an address cal.
- `shift_and_loop` (Disk.1 +an address loaded at an address (6144 bytes)): Performs bitwise arithmetic operations on a register value, manipulates memory bits in a loop, and decrements a counter until zero. Kind: disk hardware check. Pass path: The routine completes successfully without triggering any abort conditions, and the final branch after the loop (when sVar1 == -1) allows execution to continue normally..
- `modify_port_bits` (Disk.1 +an address loaded at an address (6144 bytes)): Modifies bit patterns in a hardware port register, performs bit rotation calculations, and conditionally clears specific bits based on input. Kind: disk hardware check. Pass path: The routine modifies CIAB_PRB to set certain bits and then checks conditions based on input registers. A successful check would proceed with the normal execution path (e.g., the branch after the call where CIAB_PRB is written back without t.
- `initialize_disk_dma` (Disk.1 +an address loaded at an address (6144 bytes)): Sets up disk DMA registers with specific values, clears interrupt request flags, and waits for a particular interrupt status before proceeding. Kind: disk track sync/check. Pass path: The routine continues to the next iteration after successful sync check, with _DAT_00001020 = uVar1 and then calls u1__sub_0330()..
- `frag_bsr_clr_lea_move_rts` (Disk.1 +an address loaded at an address (61440 bytes)): Short code fragment that calls another routine (2 times in a row), then clears a fixed memory address, then loads the address of a fixed memory address into a5, then copies 38144 to the memory at an offset from a5, then copies 25088 to the memory at an offset from a5, then copies 37154 to the memory at an offset from a5, then calls another routine, then returns. Kind: disk hardware sync/check. Pass path: The routine sets up ADKCON and DSKSYNC registers, then calls sub_3DEC which likely performs a disk sync or track validation check. If the check passes (no protection violation), execution continues normally to sub_3EF8 and returns. The bsr..
- `configure_io_ports_2` (Disk.1 +an address loaded at an address (61440 bytes)): Configures CIA port registers for joystick input handling, performs bit manipulation on input data, and calls another routine with a delay. Kind: disk hardware check. Pass path: CIAB_PRB is set to bVar2 (which has been modified by the bitwise operations), and u2__sub_40EE() is called, indicating a successful validation path..
- `frag_move_ori_tst_beq_bclr_rts_2` (Disk.1 +an address loaded at an address (61440 bytes)): Short code fragment that copies a fixed memory address to d2, then merges 4 into d2, then tests d0, then branches if the last result was zero, then clears bit 2 of d2, then copies d2 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: branch taken when in_D0w == 0 (the bclr operation clears bit 2 of CIAB_PRB).
- `update_joystick_input` (Disk.1 +an address loaded at an address (61440 bytes)): Reads the joystick fire button status from CIAA_PRA and updates the game's input state in a global variable, then calls another routine while the button is pressed. Kind: disk hardware check. Pass path: The routine clears an address.w and sets up a CIA register access sequence; successful check likely returns via RTS after setting _DAT_0000040a = 0.
- `process_movement_delta` (Disk.1 +an address loaded at an address (61440 bytes)): Calculates movement differences between current and previous positions, updates a global variable based on direction, and calls another routine multiple times while adjusting the global variable value. Kind: disk hardware check. Pass path: The routine modifies CIAB_PRB to simulate movement and checks for changes in the hardware state, indicating a disk or track integrity check..
- `modify_output_bits` (Disk.1 +an address loaded at an address (61440 bytes)): Reads a byte from memory, modifies its bits using bitwise operations with a rotated value, and writes the result back to memory while conditionally clearing one bit. Kind: disk hardware check. Pass path: CIAB_PRB is modified and returned as in_D0w + 3U.
- `handle_disk_operations` (Disk.1 +an address loaded at an address (61440 bytes)): Handles disk operations including reading file headers, validating format signatures, and processing data blocks while managing hardware registers. Kind: disk track/checksum verification. Pass path: if (uVar1 == _DAT_0000040a) break; - continues to next iteration, successful check leads to incrementing _DAT_0000040e.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_game_state`: Initializes global variables and hardware registers including DMA control, interrupt enable, and bitplane configuration.
- `frag_movem_move_movea_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d7, then copies a fixed memory address to d6, then copies a fixed memory address to a5, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_game_state_2`: Initializes global variables and hardware registers, sets up display and color palettes, and configures interrupt settings.
- `frag_eori_bra`: Short code fragment that exclusive-ors 25642 into a fixed memory address (2 times in a row), then exclusive-ors an address into a fixed memory address, then exclusive-ors an address into a fixed memory address, then jumps to another point in the code.
- `frag_move_tst_bne_lea_bsr_movea_jsr_mov`: Short code fragment that copies a location in the code to d0, then tests d0, then branches if the last result was not zero, then loads the address of a location in the code into a0, then calls another routine, then copies a location in the code to a2, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_lea_moveq_not_move_eor_subq_bne_su`: Short code fragment that loads the address of a fixed memory address into a1, then loads 45 into d0, then inverts d0, then copies d0 to the stack, then exclusive-ors d0 into the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then copies the top of the stack to d0, then subtracts d0 from a1, then returns.
- `initialize_and_call`: Initializes multiple registers and calls a function through a pointer in a global variable, then restores all registers and returns.
- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `patch_jump_vectors`: Iterates through a table of pointers, writes jump instructions to memory locations, and sets function pointers at specific offsets.
- `frag_tst_btst_bne_move_rts`: Short code fragment that tests a fixed memory address, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then copies 1025 to the memory at an offset from a0, then returns.
- `frag_tst_btst_bne_move_rts_2`: Short code fragment that tests a fixed memory address, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then copies 1026 to the memory at an offset from a0, then returns.
- `frag_move_tst_btst_bne_rts`: Short code fragment that copies a2 to the memory at an offset from a0, then tests a fixed memory address, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then copies d5 to the memory at an offset from a0, then returns.
- `calculate_coordinates`: Performs arithmetic operations on register values to calculate coordinate positions and calls another routine with the results.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 2 into d1, then copies a fixed memory address to d2, then compares d2 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d1, then returns.
- `frag_cmp_beq_cmpi_bne_bsr_andi_ext_rts`: Short code fragment that compares d0 with a location in the code, then branches if the last result was zero, then compares d0 with 95, then branches if the last result was not zero, then calls another routine, then masks d0 with 127, then sign-extends d0, then returns.
- `frag_suba_movea_jmp`: Short code fragment that subtracts a1 from a1, then copies a location in the code to a2, then jumps to another point in the code.
- `frag_moveq_movea_jmp`: Short code fragment that loads 1 into d2, then copies a location in the code to a2, then jumps to another point in the code.

### logged disk load from Disk.1

- `initialize_hardware_2`: Sets up custom hardware registers including DMA control, interrupt enable, and video display settings with specific bit patterns and values.
- `initialize_hardware`: Initializes custom hardware registers including DMA control, interrupt enable, and video display settings.
- `handle_input_processing`: Saves all registers to the stack, reads values from hardware registers at fixed offsets, calls several routines with different parameters, updates counter variables in memory, and restores registers before returning.
- `update_input_state_2`: Reads input port values, updates counters in global variables, and calls routines to process input data before returning.
- `frag_movem_move_bsr_addi_subi_bne_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then calls another routine (2 times in a row), then adds 1 to a fixed memory address, then subtracts 1 from a fixed memory address, then copies a fixed memory address to d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `update_video_registers`: Tests hardware status flags, updates video register values, and manages timing counters for display synchronization.
- `frag_move_bset_movem_rte`: Short code fragment that copies a fixed memory address to a fixed memory address, then sets bit 0 of a fixed memory address, then copies 32 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_bclr_beq_rts`: Short code fragment that clears bit 0 of a fixed memory address (2 times in a row), then branches if the last result was zero, then returns.
- `frag_clr_lea_move_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a5, then copies 38144 to the memory at an offset from a5, then copies 25088 to the memory at an offset from a5, then copies 37154 to the memory at an offset from a5, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 0 to d0, then copies 0 to d1, then calls another routine, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies 0 to d0, then copies 0 to d1, then calls another routine, then returns.
- `configure_io_ports`: Sets up CIA port configurations, manipulates bit patterns in memory, and controls joystick/mouse input handling with a delay loop.
- `frag_move_ori_tst_beq_bclr_rts`: Short code fragment that copies a fixed memory address to d2, then merges 4 into d2, then tests d0, then branches if the last result was zero, then clears bit 2 of d2, then copies d2 to a fixed memory address, then returns.
- `control_port_bits`: Checks a hardware status bit, modifies port values through bit set/clear operations, and executes a delay loop based on a counter.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `update_game_state_2`: Updates a global variable based on input and hardware register values, performs bitwise operations on memory locations, and handles conditional execution paths for positive and negative differences.
- `shift_and_loop`: Performs bitwise arithmetic operations on a register value, manipulates memory bits in a loop, and decrements a counter until zero.
- `modify_port_bits`: Modifies bit patterns in a hardware port register, performs bit rotation calculations, and conditionally clears specific bits based on input.
- `initialize_disk_dma`: Sets up disk DMA registers with specific values, clears interrupt request flags, and waits for a particular interrupt status before proceeding.
- `update_game_checksum`: Processes data through multiple loops, performs bitwise operations on values, and updates global variables based on comparison results.
- `frag_addi_rts`: Short code fragment that adds 6144 to a fixed memory address, then returns.

### logged disk load from Disk.1

- `enable_dma_and_interrupts`: Sets bits 15 of the DMA control and interrupt enable registers, then loads a pointer into a global variable and triggers a system call before branching to an address.
- `initialize_hardware_2_2`: Initializes custom hardware registers including bitplane and display settings, clears multiple memory regions, and sets up color table entries.
- `update_bomb_jack_state_2`: Updates internal state variables based on input conditions and joystick status, including handling button presses and updating counters.
- `initialize_animation_data`: Sets up animation parameters by loading values from a structure, calling subroutines to process them, and performing conditional checks on specific byte offsets before returning.
- `initialize_game_state_3`: Sets multiple global variables to specific values including zero, negative one, and seven, then calls another routine before entering a loop that waits for vertical blanking and checks for a specific hardware register value.
- `reset_game_variables`: Initializes several global variables to predefined values including ten, zero, and negative one, then calls another routine before entering a loop that waits for vertical blanking and checks for a specific hardware register value.
- `copy_rendering_parameters`: Calculates rendering coordinates based on input values, copies data between memory locations using a loop structure, and updates global variables with calculated results.
- `transfer_pixel_data`: Transfers pixel data from one memory location to another through a nested loop structure, performing bitwise operations on data during the transfer process.
- `process_bitwise_operations`: Processes bitwise operations on data from multiple memory locations, performs rotation operations based on calculated shift values, and updates memory with combined results.
- `setup_rendering_coordinates`: Calculates rendering coordinates using input parameters, loads data from a table, and copies data between memory locations in a loop structure.
- `transfer_pixel_data_with_condition`: Conditionally transfers pixel data between memory locations when a specific value is not equal to -1, using nested loops to process multiple data elements.
- `process_bitwise_operations_with_shift`: Processes bitwise operations with shift calculations on data from multiple memory locations, performs rotation operations based on calculated values, and updates memory with combined results.
- `update_frame_counter`: Updates a frame counter in a global variable, calculates an address using table lookup, and initializes several memory locations with predefined values.
- `update_input_buffer`: Maintains a buffer of input bytes by reading from a global structure, updating counters, and storing processed input data.
- `process_animation_loop`: Processes animation data through multiple iterations using loop counters and address calculations, updating memory locations based on conditional checks and incrementing values.
- `clear_memory_blocks`: Clears multiple memory blocks by setting word values to zero, using loop counters to iterate through address ranges.
- `frag_movea_cmpi_bne_adda_move_rts`: Short code fragment that copies a5 to a4, then compares the memory at a4 (advancing a4) with 253, then branches if the last result was not zero, then adds 2 to a4, then copies 32 to the memory at a4 (advancing a4) (2 times in a row), then copies 32 to the memory at a4, then returns.
- `frag_movea_cmpi_bne_adda_move_rts_2`: Short code fragment that copies a5 to a4, then compares the memory at a4 (advancing a4) with 253, then branches if the last result was not zero, then adds 2 to a4, then copies 32 to the memory at a4 (advancing a4) (3 times in a row), then copies 32 to the memory at a4, then returns.
- `frag_movea_cmpi_bne_adda_rts`: Short code fragment that copies a5 to a4, then compares the memory at a4 (advancing a4) with 253, then branches if the last result was not zero, then adds 2 to a4, then returns.
- `frag_movem_movea_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to a1, then copies 18816 to d0, then copies 65535 to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `wait_for_vblank`: Waits for a specific vertical blanking interval by polling a global variable until it matches a known value, then clears a counter and returns.
- `wait_for_vblank_2`: Waits for a specific vertical blanking interval by polling a global variable until it reaches zero, while continuously checking a hardware register for a particular value.
- `manage_color_fade`: Manages color fading effects by reading color data from memory, performing arithmetic operations on color components, and writing results to hardware color registers.
- `wait_for_vblank_3`: Waits for a specific vertical blanking interval by polling a hardware register until a condition is met, then calls another routine and loops until a counter reaches zero.
- `wait_for_vblank_4`: Waits for a specific vertical blanking interval by polling a hardware register until a condition is met, then calls another routine and loops until a counter is zero.
- `update_color_palette`: Updates color palette entries based on a counter value, writing modified color data to two hardware color registers, and adjusts the counter based on its current state.
- `count_iterations`: Counts iterations through nested loops using a 16-bit counter and a 32-bit counter, storing the final count in a global variable.
- `frag_move_clr_addi_cmp_bne_rts`: Short code fragment that copies d0 to the stack, then clears d0, then adds 1 to d0, then compares d0 with an address, then branches if the last result was not zero, then copies the top of the stack to d0, then returns.
- `initialize_display_buffers`: Clears specific memory regions by writing zero words to addresses starting at a fixed location through a loop, then calls multiple routines and updates global variables based on conditional checks.
- `update_score_display`: Writes zero words to a series of memory locations in a loop, clears a global variable, and if a condition is met, performs division and stores character values in memory before calling several routines.
- `update_game_state_3`: Processes game state based on a counter value read from memory, updating global variables and calling other routines depending on the counter's value.
- `convert_number_to_string`: Converts a 32-bit number into a string representation with decimal digits stored at specific memory locations.
- `frag_move_tst_bne_lea_bra`: Short code fragment that copies d0 to the stack, then copies a0 to the stack, then tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `update_animation_data`: Processes animation-related data by updating memory addresses and handling conditional jumps based on byte values read from a buffer, then performs a jump through a table based on a calculated offset.
- `update_animation_data_2`: Processes animation data by reading bytes from a source, performing bitwise operations on a target buffer, and advancing pointers through multiple memory locations.
- `update_collision_flags`: Reads a byte from a pointer, inverts it, and uses the result to update three global variables at different offsets from another pointer.
- `update_collision_flags_2`: Updates collision detection flags for an object by reading a byte from a source pointer, inverting it, and applying bitwise operations to multiple global variables using specific offsets.
- `update_tile_flags`: Reads a byte from a sequence, inverts it, and applies the inverted value as bitmask to several global variables at different offsets from a pointer.
- `process_pixel_data`: Loads a byte from a source pointer into a register, copies it to another register, inverts the value in the second register, performs bitwise OR and AND operations with specific memory offsets, advances the source pointer by 42 bytes, decrements a counter, and loops back if the counter is not zero.
- `update_pixel_flags`: Loads a byte from a source pointer into a register, copies it to another register, inverts the value in the second register, performs bitwise AND and OR operations with specific memory offsets, advances the source pointer by 42 bytes, decrements a counter, and loops back if the counter is not zero.
- `modify_pixel_bits`: Loads a byte from a source pointer into a register, copies it to another register, inverts the value in the second register, performs bitwise OR operations with specific memory offsets, advances the source pointer by 42 bytes, decrements a counter, and loops back if the counter is not zero.
- `combine_pixel_data_2`: Loads a byte from a source pointer into a register, copies it to another register, inverts the value in the second register, performs bitwise AND operations with specific memory offsets, advances the source pointer by 42 bytes, decrements a counter, and loops back if the counter is not zero.
- `update_collision_flags_3`: Updates multiple collision-related flags in global memory using data from a buffer, then advances the buffer pointer and loops four times before returning.
- `update_tile_flags_2`: Updates three tile flag bytes using bitwise operations on data from a source pointer, then advances the pointer and loops four times before branching to another routine.
- `update_collision_flags_4`: Processes collision data from a source pointer through a loop of seven iterations, updating multiple global variables with bitwise operations based on byte values read from the source.
- `update_collision_flags_5`: Reads a byte from a buffer, inverts it, and applies the inverted value as bitwise AND with two global variables.
- `update_collision_flags_6`: Updates multiple collision-related flags in memory using bitwise operations on data fetched from a buffer, then advances the buffer pointer and repeats this process six times.
- `update_tile_flags_3`: Reads a byte from a sequence, inverts it, and combines the original and inverted values with three global variables at different offsets from a pointer.
- `process_bit_operations`: Processes byte data through bitwise operations using a loop that iterates eight times, modifying memory locations with AND and OR operations based on bit values.
- `update_memory_flags`: Updates multiple memory locations with OR operations while performing bitwise NOT on data, using a loop that processes eight iterations to modify flags in different address offsets.
- `modify_bit_patterns`: Modifies memory locations through AND and OR operations based on bit values from input data, with a loop processing eight iterations to update various memory addresses.
- `set_flag_bits`: Sets specific bits in memory locations using OR operations while clearing others with AND operations, iterating through eight steps to modify flag states in multiple address offsets.
- `combine_bit_values`: Combines input data with existing memory values using AND and OR operations, processing eight iterations to update different memory locations with modified bit patterns.
- `update_memory_with_or`: Updates multiple memory locations with OR operations while clearing bits in others, iterating through eight steps to modify flag states across various address offsets.
- `adjust_bit_fields`: Adjusts bit fields in memory using AND and OR operations, processing eight iterations to modify different memory addresses with specific bit patterns from input data.
- `update_flag_registers`: Updates flag registers by setting bits through OR operations while clearing others with AND operations, iterating through eight steps to modify multiple address offsets.
- `merge_bit_data`: Merges input data with memory values using AND and OR operations, processing eight iterations to update different memory locations with combined bit patterns.
- `modify_memory_fields`: Modifies memory fields through OR and AND operations while processing input data in a loop that iterates eight times across multiple address offsets.
- `process_bit_operations_2`: Processes byte values from a source pointer through a loop of eight iterations, performing bitwise AND and OR operations on data at multiple memory locations relative to a base pointer while updating the base pointer each iteration.
- `apply_bit_combinations`: Processes byte values from a source pointer through a loop of eight iterations, performing bitwise OR and AND operations on data at multiple memory locations relative to a base pointer while updating the base pointer each iteration.
- `update_tile_flags_4`: Reads a byte from a sequence and updates multiple global variables with bitwise OR operations, then advances the pointer and repeats this process six times.
- `combine_bit_values_2`: Processes byte values from a source pointer through a loop of eight iterations, performing bitwise OR operations on data at multiple memory locations relative to a base pointer while updating the base pointer each iteration.
- `copy_byte_sequences`: Copies byte sequences from two source locations to a destination, processing 8 bytes per iteration with specific offsets.
- `compare_byte_sequences`: Compares byte sequences from two memory locations, returning a comparison result based on the first differing byte.
- `initialize_bomb_jack_data`: Initializes various data structures and clears multiple memory locations, including display buffers and status flags.
- `frag_lea_move_cmp_bne_dbra_rts_clr`: Short code fragment that loads the address of a fixed memory address into a1, then copies 8 to d1, then copies the memory at a2 (advancing a2) to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was not zero, then loops back while counting down d1, then copies 1 to d7, then returns, then clears d7, then returns.
- `initialize_counters`: Initializes a 16-bit counter to -1 and counts down through a loop until it reaches -1, then stores the value -1 into a memory location at offset 32 of a register.
- `copy_and_divide_bytes`: Copies bytes from one location to another with offset calculation, then divides a value by 10 and stores the digits.
- `reverse_copy_bytes`: Reverses byte sequences from two memory locations, copying data with specific offsets and handling conditional logic.
- `compare_and_update_counter`: Compares byte sequences between two memory locations, updating a counter based on comparison results and returning the final value.
- `handle_display_buffer`: Handles display buffer updates by checking a hardware register, toggling a flag, and copying data from specific memory locations.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_move_clr_bsr_rts`: Short code fragment that copies 0 to d0, then clears d1, then calls another routine, then returns.
- `frag_move_clr_bsr_rts_2`: Short code fragment that copies 0 to d0, then clears d1, then calls another routine, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies d7 to d0, then calls another routine, then copies a5 to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_addi_subi_bne_rts`: Short code fragment that copies d7 to d0, then calls another routine, then copies a5 to a fixed memory address, then copies d6 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bsr_clr_lea_move_rts`: Short code fragment that calls another routine (2 times in a row), then clears a fixed memory address, then loads the address of a fixed memory address into a5, then copies 38144 to the memory at an offset from a5, then copies 25088 to the memory at an offset from a5, then copies 37154 to the memory at an offset from a5, then calls another routine, then returns.
- `frag_move_bsr_rts_4`: Short code fragment that copies 0 to d0, then copies 0 to d1, then calls another routine, then returns.
- `frag_move_bsr_rts_5`: Short code fragment that copies 0 to d0, then copies 0 to d1, then calls another routine, then returns.
- `configure_io_ports_2`: Configures CIA port registers for joystick input handling, performs bit manipulation on input data, and calls another routine with a delay.
- `frag_move_ori_tst_beq_bclr_rts_2`: Short code fragment that copies a fixed memory address to d2, then merges 4 into d2, then tests d0, then branches if the last result was zero, then clears bit 2 of d2, then copies d2 to a fixed memory address, then returns.
- `update_joystick_input`: Reads the joystick fire button status from CIAA_PRA and updates the game's input state in a global variable, then calls another routine while the button is pressed.
- `process_movement_delta`: Calculates movement differences between current and previous positions, updates a global variable based on direction, and calls another routine multiple times while adjusting the global variable value.
- `modify_output_bits`: Reads a byte from memory, modifies its bits using bitwise operations with a rotated value, and writes the result back to memory while conditionally clearing one bit.
- `handle_disk_operations`: Handles disk operations including reading file headers, validating format signatures, and processing data blocks while managing hardware registers.
- `frag_subq_bsr_dbra_rts`: Short code fragment that subtracts 1 from d0, then calls another routine, then loops back while counting down d0, then returns.
- `frag_bset_move_rte`: Short code fragment that sets bit 0 of a fixed memory address, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_bclr_beq_rts_2`: Short code fragment that clears bit 0 of a fixed memory address (2 times in a row), then branches if the last result was zero, then returns.
- `parse_audio_data`: Parses audio data by validating file headers, extracting color information from data blocks, and copying processed color values to memory locations.
- `copy_byte_sequence`: Copies bytes between memory locations in a loop, handling both positive and negative counts by either copying or duplicating bytes based on the count value.
- `duplicate_memory_blocks`: Copies data from one memory location to four different destination locations with specific offsets, performing multiple iterations of copying 19 lines of 19 bytes each.
- `copy_to_five_locations`: Copies data from one memory location to five different destination locations with specific offsets, performing multiple iterations of copying 19 lines of 19 bytes each.
- `parse_chunk_header`: Reads and validates a chunk header from memory, advancing the pointer past the header, and returns a value based on the chunk type.
- `xor_memory_operations`: Processes a sequence of data by reading values and performing XOR operations on memory locations at different offsets based on a selector value, updating multiple memory locations in a loop.
- `wait_for_interrupt`: Waits for specific interrupt conditions by polling a hardware register, clears the interrupt flag, and then writes a value to another hardware register before returning.
- `update_bomb_jack_state`: Processes input flags and updates position coordinates for Bomb Jack character, handling movement direction and animation state changes based on joystick input and game logic conditions.
- `update_bomb_jack_state_3`: Processes input flags and updates position coordinates for Bomb Jack character, handling movement direction and animation state changes based on game logic conditions.
- `initialize_bomb_state`: Initializes bomb-related state variables and sets up pointers to bomb data structures.
- `update_input_state`: Reads input state from memory offsets, updates a flag based on bit 15 of a value, and manages input buffer pointers and counters.
- `frag_move_bra_2`: Short code fragment that copies 5 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_and_or_tile_data`: Copies and combines tile data rows using OR operations between source addresses calculated from offsets, while managing counters and address pointers through multiple iterations.
- `process_tile_data`: Processes tile data by reading offsets from memory, calculating addresses using those offsets, performing OR operations on 32-bit values from four source pointers, and storing the results to a destination pointer with specific addressing increments.
- `process_tile_data_v2_2`: Processes tile data by reading offsets from memory, calculating addresses using those offsets, performing OR operations on 32-bit values from multiple sources and writing results to a destination buffer with specific stride calculations.
- `process_tile_data_v2`: Processes tile data by reading offsets from memory, calculating addresses using those offsets, performing OR operations on 32-bit values from four source pointers, and storing the results to a destination pointer with specific addressing increments, but without adding a fixed offset to the first source pointer.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `update_bomb_position_4`: Updates bomb coordinates based on direction and velocity, handles collision detection and boundary checks, modifies position values and direction flags.
- `update_bomb_state_4`: Updates bomb position coordinates based on velocity and collision detection, modifying position values and handling direction changes.
- `update_bomb_state_2`: Updates bomb position coordinates based on velocity and collision detection, modifying position values and handling direction changes.
- `update_bomb_position`: Updates bomb position coordinates based on velocity and collision detection, modifying position values and handling direction changes.
- `toggle_bomb_flag`: Stores a 16-bit value from d2 into offset 10 of the structure in a1, reads a byte from offset 6 of that structure into d2, toggles bit 0 of d2, and stores the result back to offset 6.
- `reset_bomb_timer`: Sets a 16-bit value at offset 12 of the structure in a1 to 20, then reads a byte from offset 6 of that structure and branches to an address if the value is not zero.
- `update_tile_position_2`: Reads tile coordinates from a table and updates their positions in memory based on calculated offsets.
- `update_bomb_state`: Updates bomb-related data including position, status flags, and collision detection based on tile and object coordinates.
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `check_and_update_state`: Tests a word value at a specific offset in a structure, and if it is non-zero, copies a byte from another offset to a register and compares it with a constant.
- `frag_cmp_bgt_clr_bra`: Short code fragment that compares d0 with 6, then branches if the comparison was greater, then clears d0, then jumps to another point in the code.
- `update_position_data`: Loads position coordinates from memory, performs boundary checks on a value, and updates memory locations based on comparison results.
- `process_tile_collision`: Reads tile data from memory, compares it against specific values, and updates counters or memory locations based on the comparison results.
- `update_collision_state`: Updates collision detection state for game objects by checking position coordinates against a table, modifying object flags and counters based on matches, and setting a specific bit in a global structure.
- `manage_timer_events`: Writes a byte value to a memory location, decrements a timer value, and if the timer reaches zero, writes another byte value to the same location.
- `set_position_coordinates`: Calculates X and Y coordinate values based on input parameters and flags, stores them in memory, then sets fixed values in other memory locations.
- `process_game_coordinates`: Loads position data from memory, applies bitwise operations to coordinates, and updates memory locations with calculated values.
- `calculate_score_value`: Processes multiple byte values from memory through arithmetic operations, performs multiplication and addition, then stores the final result in a memory location.
- `calculate_score`: Reads multiple byte values from offsets 109, 112, 110, 115, 114, 90-92 relative to a6, performs arithmetic operations including shifts, additions, and multiplications, and stores the final result at offset 36 of the structure in a6.
- `calculate_score_2`: Computes a score value by combining several byte values from offsets 139, 142, 140, 145, and 144 relative to a6, performs arithmetic operations including shifts and additions, clamps the result to a maximum of 5, adds this clamped value to a base calculation, and stores the final result at offset 36 of a6.
- `frag_btst_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero.
- `frag_move_lea_clr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0) (2 times in a row), then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0) (2 times in a row), then copies the top of the stack to a0, then returns.
- `read_joystick_input`: Reads joystick input from a hardware register, performs bitwise operations to extract specific bits, compares the result with a value at offset 170 of a6, and sets a flag in register d7 based on the comparison result.
- `update_position_flags`: Reads two 16-bit values from offsets 362 and 364 relative to a6, performs bitwise operations including masking and shifting, updates a value at offset 364 of a6 based on a condition, then reads another value from offset 362 and applies a mask before storing it back to offset 360 of a6.
- `handle_joystick_state`: Reads joystick state from hardware registers, performs bitwise operations to determine button states, updates counters at offsets 356 and 358 relative to a6 based on conditions, and stores the final combined state in a word at offset 354 of a6.
- `update_animation_frame_3`: Increments an animation counter, compares values from memory, and updates frame data in a table structure.
- `update_animation_counter`: Increments an animation counter at offset 15c0 relative to a6, writes values from registers d1 and d2 to memory locations pointed to by a1, and manages a loop that continues until the counter reaches a specific value.
- `frag_move_rts`: Short code fragment that copies a1 to the memory at an offset from a6, then returns.
- `handle_input_buffer`: Processes input buffer data, updates counters, and manages memory locations based on conditional checks and data comparisons.
- `read_joystick_data`: Reads joystick input from hardware registers, performs bitwise operations to extract button states, and stores the results in memory.
- `render_sprite_pixels`: Calculates pixel data for sprite rendering by reading from a table, performs bit manipulation operations including shifts and masks, writes pixel values to memory locations pointed to by a1, and updates multiple memory locations with specific byte values.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics`: Sets up display and graphics registers including bitplane control, color tables, and copper list pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_clr_addi_cmp_bne_movem_rts`: Short code fragment that clears d0, then adds 1 to d0, then compares d0 with an address, then branches if the last result was not zero, then adds 1 to d1, then compares d1 with a fixed memory address, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_move_clr_addi_cmp_bne_rts_2`: Short code fragment that copies d0 to the stack, then clears d0, then adds 1 to d0, then compares d0 with an address, then branches if the last result was not zero, then copies the top of the stack to d0, then returns.
- `format_number_string`: Writes a formatted number string to memory starting at a fixed address, processing bytes from input buffer and converting them to ASCII digits with leading zeros.
- `frag_move_lea_bsr_addi_cmp_bne_bra`: Short code fragment that copies 2 to d4, then loads the address of a fixed memory address into a5, then calls another routine, then adds 12 to d6, then adds 1 to d3, then compares d3 with 10, then branches if the last result was not zero, then jumps to another point in the code.
- `format_score_digits`: Writes a series of formatted numeric digits to a memory buffer, starting with a fixed byte value and followed by decimal representations of data from another source, then appends a termination marker.
- `frag_move_lea_bsr_addi_cmp_bne_bra_2`: Short code fragment that copies 2 to d4, then loads the address of a fixed memory address into a5, then calls another routine, then adds 12 to d6, then adds 1 to d3, then compares d3 with 10, then branches if the last result was not zero, then jumps to another point in the code.
- `format_score_digits_2`: Writes a formatted score string to memory starting at a global address, processing individual digit characters from input data and inserting spaces and termination markers.
- `frag_move_lea_bsr_addi_cmp_bne_bra_3`: Short code fragment that copies 2 to d4, then loads the address of a fixed memory address into a5, then calls another routine, then adds 12 to d6, then adds 1 to d3, then compares d3 with 10, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_game_state_4`: Loads two bytes from a fixed memory location and stores them at specific offsets, then sets up several registers with predefined values before calling another routine.
- `setup_input_processing`: Performs a right rotate operation on a register, then loads two bytes from a fixed memory location and stores them at specific offsets, followed by setting up registers and calling another routine.
- `configure_data_transfer`: Shifts a register left by six bits, then loads two bytes from a fixed memory location and stores them at specific offsets, followed by setting up registers and calling another routine.
- `initialize_input_state`: Sets multiple global variables to specific values and prepares input processing parameters before calling another routine, then branches to a different location.
- `verify_input_value`: Compares a global variable with a constant and branches if they are not equal, then performs conditional checks on another global variable before setting up registers and calling another routine.
- `validate_input_condition`: Compares a global variable with a constant and branches if they are not equal, then performs conditional checks on another global variable before setting up registers and calling another routine.
- `validate_and_setup`: Compares a global variable with several constants and branches based on the results, then sets up multiple registers with predefined values before calling another routine.
- `frag_cmpi_bne_move_lea_bsr_bra`: Short code fragment that compares the memory at an offset from a6 with 65535, then branches if the last result was not zero, then copies 0 to d7, then copies 0 to d6, then copies 1 to d5, then copies 2 to d4, then loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_clr_lea_subi_bcs_addi_bra`: Short code fragment that saves registers on the stack, then clears d1, then loads the address of a fixed memory address into a2, then subtracts 10000 from d0, then branches if the carry flag is set, then adds 1 to d1, then jumps to another point in the code.
- `frag_addi_move_clr_subi_bcs_bra`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a2 (advancing a2), then clears d1, then adds 10000 to d0, then subtracts 1000 from d0, then branches if the carry flag is set, then adds 1 to d1, then jumps to another point in the code.
- `frag_addi_move_clr_subi_bcs_bra_2`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a2 (advancing a2), then clears d1, then adds 1000 to d0, then subtracts 100 from d0, then branches if the carry flag is set, then adds 1 to d1, then jumps to another point in the code.
- `frag_addi_move_clr_subi_bcs_bra_3`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a2 (advancing a2), then clears d1, then adds 100 to d0, then subtracts 10 from d0, then branches if the carry flag is set, then adds 1 to d1, then jumps to another point in the code.
- `frag_addi_move_movem_rts`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a2 (advancing a2), then adds 58 to d0, then copies d0 to the memory at a2 (advancing a2), then restores saved registers from the stack, then returns.
- `frag_move_tst_bne_lea_bra_2`: Short code fragment that copies d0 to the stack, then copies a0 to the stack, then tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `update_array_values`: Updates values in a data structure by performing arithmetic operations on elements and storing results back to the same structure.
- `process_input_data`: Processes input data from a buffer, updates game state variables, and handles conditional logic based on input values.
- `frag_cmp_bne_clr_move_add_bra`: Short code fragment that compares d7 with 253, then branches if the last result was not zero, then clears d5, then clears d4, then copies the memory at a5 (advancing a5) to d5, then copies the memory at a5 (advancing a5) to d4, then adds d5 to d5, then adds d4 to d4, then jumps to another point in the code.
- `check_and_process_data`: Compares a register with a constant and branches if they are not equal, then saves several registers, clears a register, loads a byte from memory, and compares it with multiple constants before branching.
- `frag_addi_adda_bra_2`: Short code fragment that adds 1 to d6, then adds 1 to a5, then jumps to another point in the code.
- `frag_lsr_move_sub_adda_movem_bra`: Short code fragment that shifts d6 right by 1, then copies 19 to d7, then subtracts d6 from d7, then adds d7 to a1, then restores saved registers from the stack, then jumps to another point in the code.
- `calculate_address_offset`: Calculates an address offset using input values, performs arithmetic operations, and jumps to a calculated address.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_pattern_data`: Copies pattern data from two source locations to a destination, processing multiple bytes with loop iterations and address calculations.
- `compare_and_loop`: Compares byte values between two memory locations in a loop, updating a counter based on comparison results.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies 1 to d7, then returns.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies 2 to d7, then returns.
- `copy_memory_block`: Copies a block of memory from one location to another using a loop with predefined count and handles specific memory addresses.
- `frag_move_bsr_clr_movem_rts`: Short code fragment that copies 65535 to the memory at an offset from a6, then calls frag_move_clr_addi_cmp_bne_rts_2, then clears the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_lea_move_cmp_bne_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 8 to d1, then copies the memory at a2 (advancing a2) to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was not zero, then loops back while counting down d1, then copies 1 to d7, then returns.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d7, then returns.
- `copy_data_with_offset`: Copies data between memory locations with offset calculations, processing multiple bytes in a loop and updating address pointers.
- `compare_byte_pairs_in_loop`: Saves all registers, then loads 8 into d6 as a loop counter and points a2 at an absolute address.
- `frag_movea_suba_subi_beq_bra`: Short code fragment that copies a1 to a0, then subtracts 19 from a3, then copies a3 to a2, then subtracts 1 from d7, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmp_bne_move_movem_rts`: Short code fragment that compares d7 with 10, then branches if the last result was not zero, then copies 65535 to d7, then copies d7 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `test_bit_and_branch_conditionally`: Saves all registers, then tests bit 0 of the custom chip disk-drive audio control register; if that bit is clear it returns immediately.
- `copy_word_sequence`: Copies a sequence of six 16-bit values from one memory location to another, advancing the destination pointer by four bytes after each copy.
- `frag_bsr_rts_2`: Short code fragment that calls empty_stub_2, then calls another routine, then returns.
- `frag_move_clr_bsr_rts_3`: Short code fragment that copies 0 to d0, then clears d1, then calls empty_stub, then returns.
- `frag_move_clr_bsr_rts_4`: Short code fragment that copies 0 to d0, then clears d1, then calls empty_stub_3, then returns.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_bsr_rts_6`: Short code fragment that copies 0 to d0, then copies 0 to d1, then calls empty_stub, then returns.
- `frag_move_bsr_rts_7`: Short code fragment that copies 0 to d0, then copies 0 to d1, then calls empty_stub_3, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_bobs_and_blitter`: Increments a global counter at offset 156 of the structure in a6, stores it back, then loops over a table pointed to by a5 calling another routine four times per entry to set up vertical offsets on sprite objects while cycling a frame index modulo 21.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_blt_scroll_positions_2`: Loops over sprite entries calling another routine for each, configuring blitter registers (first-word mask to all-ones, modulo values of 38 for C and D channels) and then processes scroll offsets from a table at offset 3066 in the game state structure, computing horizontal shift masks into BLTDDAT based on comparisons with stored scroll positions at offsets 3058, 3062, and 3064.
- `or_combine_tiles_with_offset_2`: Iterates over a 9-by-10 grid of tile indices read from an index table pointed to by a4, resolving each pair through a lookup table in d7 into source pointers offset by 64 bytes.
- `or_combine_tiles_with_offset`: Iterates over a 9-by-10 grid of tile indices read from an index table, resolves each pair through a lookup table in register d7 into source pointers offset by 64 bytes within their respective base arrays (registers d5 and d6), then OR-combines four 32-bit words per row across eight rows with a stride of 144 bytes between rows, writing the results to a destination buffer pointed to by register d4.
- `or_combine_tiles_no_offset_2`: For each of 9 rows, reads 10 pairs of word indices from a source table via a4, resolves them through a lookup table in d7 to obtain four tile-plane base addresses (using d6 and d5 as two different plane bases), then OR-combines 8 pixels per row across 8 rows into the destination pointed to by a5 with stride from a4.
- `or_combine_tiles_no_offset`: Same grid-combining logic as the offset variant but resolves tile indices through the lookup table in register d7 without adding the 64-byte offset to the source pointers, so it reads from the base of each resolved block rather than a displaced position.
- `configure_blitter_sprite_scroll`: Masks a game-state word with 15 and stores it at offset 3060, then configures blitter control registers for a copy operation (function code 2544, destination modulo 40).
- `update_blt_scroll_positions`: Loops over sprite entries calling another routine for each, then configures blitter registers and processes scroll offsets from a table at offset 3066 of the structure in A6, writing computed values to offsets 3058, 3062, and 3064.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_bomb_timer_and_spawn`: Decrements a countdown timer at offset 268, resetting a sub-counter at offset 269 to 9 on borrow; when the timer reaches zero it sets a flag word at offset 164 to -1, clears a word at offset 8, and writes spawn parameters (type 10 and a byte from offset 56) into a structure at offset 5576.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_game_state`: Updates internal game state variables including counters and flags based on current conditions, then performs hardware register operations and memory copies for rendering or animation purposes.
- `frag_move_rte_2`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `check_and_clear_flag`: Tests a word value at offset 12 of the structure in a6 and branches to an exit if it is not zero.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d0 with 80, then branches if the last result was not zero, then copies 1 to the memory at an offset from a6, then jumps to another point in the code.
- `update_game_state_4`: Checks if a specific byte at offset 50 in the structure equals 80, and if so, sets a word at offset 8 to 1 and clears the byte at offset 50.
- `frag_cmp_bgt_clr_bra_2`: Short code fragment that compares d0 with 6, then branches if the comparison was greater, then clears d0, then jumps to another point in the code.
- `frag_cmp_bgt_move_bra`: Short code fragment that compares d0 with 30, then branches if the comparison was greater, then copies 1 to d0, then jumps to another point in the code.
- `frag_cmp_bgt_move_bra_2`: Short code fragment that compares d0 with 60, then branches if the comparison was greater, then copies 2 to d0, then jumps to another point in the code.
- `frag_cmp_bgt_move_bra_3`: Short code fragment that compares d0 with 110, then branches if the comparison was greater, then copies 2 to d0, then jumps to another point in the code.
- `frag_cmp_bgt_move_bra_4`: Short code fragment that compares d0 with 180, then branches if the comparison was greater, then copies 3 to d0, then jumps to another point in the code.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies 4 to d0, then returns.
- `compare_and_branch`: Loads a word from offset 352 of the structure in a6 into d4, copies d0 to d7, calculates an address by adding offset 3082 to a6 and stores it in a4.
- `calculate_position`: Clears four long words at an address, then calculates a position value based on data from another address and a global variable.
- `frag_cmp_bne_move_bra_2`: Short code fragment that compares d7 with 129, then branches if the last result was not zero, then copies 133 to the memory at an offset from a5, then copies 11 to the memory at an offset from a5, then copies 6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmp_bne_move_addi_adda_clr_movem_r`: Short code fragment that compares d7 with 130, then branches if the last result was not zero, then copies 85 to the memory at an offset from a5, then copies 15 to the memory at an offset from a5, then adds 1 to the memory at an offset from a6, then adds 2 to a1, then copies the memory at a1 to d0, then clears d1, then restores saved registers from the stack, then returns.
- `increment_counter`: Loads a word from memory at an offset, compares it with 6, and if equal, increments a byte counter at offset 68.
- `frag_cmp_bne_addi_move_movea_bra`: Short code fragment that compares d1 with 7, then branches if the last result was not zero, then adds 1 to the memory at an offset from a6, then copies a5 to the stack, then copies the memory at an offset from a6 to a5, then copies 3 to the memory at a5 (advancing a5), then copies a5 to the memory at an offset from a6, then copies the top of the stack to a5, then jumps to another point in the code.
- `frag_cmp_bne_addi_move_movea_bra_2`: Short code fragment that compares d1 with 9, then branches if the last result was not zero, then adds 1 to the memory at an offset from a6, then copies a5 to the stack, then copies the memory at an offset from a6 to a5, then copies 3 to the memory at a5 (advancing a5), then copies a5 to the memory at an offset from a6, then copies the top of the stack to a5, then jumps to another point in the code.
- `compare_and_update`: Compares a word in d1 with 13 and branches to an exit if they do not match.
- `write_byte_to_calculated_address`: Reads a word from a global variable, uses it to calculate an address, writes the value 130 to an offset in that location, then updates another global variable with a pointer value.
- `frag_cmp_bne_move_movea_bra`: Short code fragment that compares d1 with 12, then branches if the last result was not zero, then copies a5 to the stack, then copies the memory at an offset from a6 to a5, then copies 3 to the memory at a5 (advancing a5), then copies a5 to the memory at an offset from a6, then copies the top of the stack to a5, then jumps to another point in the code.
- `frag_cmp_beq_bne_move_movea_rts`: Short code fragment that compares d1 with 5, then branches if the last result was zero, then compares d1 with 8, then branches if the last result was not zero, then copies a5 to the stack, then copies the memory at an offset from a6 to a5, then copies 2 to the memory at a5 (advancing a5), then copies a5 to the memory at an offset from a6, then copies the top of the stack to a5, then returns.
- `frag_ori_move_bra`: Short code fragment that merges 4 into the top of the stack, then copies 12 to the memory at an offset from a0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `manage_timer`: Stores a byte value of 2 in a memory location pointed to by an address, increments the pointer, and decrements a word at offset 190.
- `compute_coordinates`: Calculates two coordinate values based on data from memory locations and a bit in a register.
- `calculate_score_3`: Computes a score value by summing several bytes from memory, applying shifts and adjustments, and storing the result in a word at offset 36.
- `compute_score_2`: Computes another score value by summing several bytes from memory, applying shifts and adjustments, and storing the result in a word at offset 36.
- `compute_score_3`: Computes a third score value by summing several bytes from memory, applying shifts and adjustments, and storing the result in a word at offset 36.
- `wait_for_vblank_5`: Waits for a specific bit in a hardware register to become set, then clears two words at fixed memory addresses and sets two bytes at another fixed memory address.
- `process_input_flags`: Reads input state from a memory location, compares it against multiple values in a structure, sets bits in a word based on matches, and updates a global variable with the result.
- `update_counter_bits`: Processes a counter value by shifting it left, checking specific bits, and updating another counter while modifying a global variable based on conditions.
- `frag_clr_lea_move_btst_beq_ori_bra`: Short code fragment that clears d7, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a0 to d0, then tests bit 9 of d0, then branches if the last result was zero, then merges 8 into d7, then jumps to another point in the code.
- `frag_btst_beq_ori_move_lsr_eor_bra`: Short code fragment that tests bit 1 of d0, then branches if the last result was zero, then merges 4 into d7, then copies d0 to d1, then shifts d1 right by 1, then exclusive-ors d1 into d0, then tests bit 8 of d0, then branches if the last result was zero, then merges 2 into d7, then jumps to another point in the code.
- `handle_joystick_input`: Checks joystick fire button status, updates counters, and modifies a global variable with various bit combinations based on input state and counter values.
- `frag_move_andi_cmp_bne_ori_clr_bra`: Short code fragment that copies the memory at an offset from a6 to d6, then masks d6 with 255, then compares d6 with 255, then branches if the last result was not zero, then merges 8192 into d7, then masks d7 with 32767, then clears the memory at an offset from a6, then copies 65535 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_andi_beq_bne_ori_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d6, then masks d6 with 3, then branches if the last result was zero, then masks d6 with 1, then branches if the last result was not zero, then merges 49152 into d7, then clears the memory at an offset from a6 (2 times in a row), then copies d7 to the memory at an offset from a6, then returns.
- `load_and_increment`: Loads a word value from a table into a register, increments it, and stores the result back to the same location.
- `update_display_data`: Increments a counter, writes data to memory locations, and manages a display buffer with conditional updates and loop control.
- `frag_move_rts_2`: Short code fragment that copies a1 to the memory at an offset from a6, then returns.
- `clear_and_update`: Clears multiple words in a structure and updates pointers based on conditions derived from values in that structure.
- `process_memory_block`: Checks for a specific value in memory, copies data from a pointer to a structure, decrements a counter, and resets multiple variables based on conditions.
- `handle_input_and_interrupts`: Reads joystick and mouse input status from CIA registers, checks for specific button states, and updates interrupt flags in custom hardware registers.
- `process_input_and_update`: Reads a byte from offset 3328 of a structure in a0 into d1, tests bit 3 of that value, and branches to an exit if it is clear.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_add_jmp`: Short code fragment that adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `init_audio_and_bind_sprite_slots`: Initializes all four Amiga audio channels by setting period registers to 127, control values to 1 or 0, volume to 255, and enabling DMA with a combined control word; then binds up to four sprite script pointers from a lookup table into fixed slots of a global structure at offsets 4, 108, 212, and 316, clearing each slot's fields and setting a self-referencing pointer.
- `dispatch_sprite_script_opcodes`: Extracts the high word of d0 as a script index, increments it if nonzero, stores it back into a global variable at offset 2 of a data structure, and returns.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `execute_sprite_script_opcodes`: Reads an opcode byte from the script stream pointed to by a5, then dispatches through a jump table to handle opcodes in the range 96 to 127.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
