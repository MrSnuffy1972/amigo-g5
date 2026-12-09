# Game 2642 (AlchemyDemo v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02642). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (822771 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 29 raw-word lines |
| Functions named and described | pass, 77 of 77 named (0 author symbols), 77 of 77 described (42 by rule, 35 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2158 of 2158 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2694 of 2694 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 55907 |
| code | 8118 |
| data | 758745 |
| padding | 1 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 173 | 10 |
| mine | 1 | 127 | 2 |
| snow | 1 | 127 | 2 |
| village | 1 | 127 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2064 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 64 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |

## Cases handled

- AlchemyDemo_v1.0/AlchemyDemo_v1.0.hdf: hard-disk image (AmigaDOS OFS, 896 blocks): its filesystem parses and all 9 files in it are byte-identical to the extracted tree AlchemyDemo_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- runtime segment an address: 1993 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 52 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_dma_transfer_2` (mine): Sets up DMA transfer parameters by writing high values to several hardware control registers and initializes a data pointer from another routine. Kind: disk hardware check. Pass path: ADKCON register is set correctly and DMA transfer proceeds normally.
- `initialize_interrupts` (snow): Enables interrupts and DMA channels by setting specific bits in hardware control registers, then loads data from a routine entry point to memory. Kind: disk hardware check. Pass path: ADKCON register is set correctly to enable disk operations, typically checking for proper disk drive initialization and hardware presence.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_game_state`: Sets up initial game memory layout and updates joystick status, then performs conditional logic based on a global variable's value before jumping to a fixed address.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_encoded_data`: Copies encoded data from a source buffer to a destination, handling various bit patterns and loop controls based on flags in the input stream.
- `frag_move_bra`: Short code fragment that copies a1 to the memory at a5 (advancing a5), then copies a3 to the memory at a5 (advancing a5), then copies d6 to the memory at a5, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies a1 to the memory at an offset from a0, then copies d6 to the memory at a5, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 12330 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 1488 to the memory at an offset from a0, then jumps to another point in the code.
- `update_joystick_status`: Updates joystick status registers and performs hardware checks on CIA timer inputs, potentially reading fire button states from the joystick interface.
- `poll_joystick_input`: Writes the value 87 to a word at offset 88 of the structure in a0, then repeatedly reads the CIAA_PRA register until bit 6 of the custom register at a fixed address becomes zero, and finally reads the custom register at a fixed address twice before returning.

### mine

- `initialize_dma_transfer_2`: Sets up DMA transfer parameters by writing high values to several hardware control registers and initializes a data pointer from another routine.
- `initialize_dma_transfer`: Sets up DMA transfer parameters by writing high values to several hardware control registers and initializes a data pointer from a routine entry address.

### snow

- `initialize_interrupts`: Enables interrupts and DMA channels by setting specific bits in hardware control registers, then loads data from a routine entry point to memory.
- `setup_display_registers`: Configures display-related hardware registers with specific values and prepares a memory area for data transfer using a pointer loaded from another location.

### village

- `setup_graphics_system`: Initializes graphics hardware by configuring color and display registers, sets up a data transfer buffer, and begins copying data between memory locations.
- `configure_video_hardware`: Writes predefined values to video control registers and sets up a memory buffer address for DMA operations through a pointer in register a2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_runtime`: Initializes runtime data structures by setting up pointers and clearing memory locations in the runtime segment.
- `process_pixel_data`: Processes pixel data using division operations and table lookups to generate color values for display, writing results to specific memory locations.
- `load_color_table`: Loads color table entries from a source location into a destination buffer, processing 33 iterations of 8 bytes each with bit manipulation.
- `perform_bcd_addition`: Performs BCD addition operations on data structures using abcd instructions, then compares results against stored values for validation.
- `update_display_timing`: Updates display timing parameters and writes values to hardware registers at specific memory addresses based on conditional checks.
- `initialize_display_buffers`: Initializes display buffer structures by setting up pointers, clearing status flags, and writing predefined data patterns to memory locations.
- `process_graphics_data`: Processes graphics data through multiple stages of decoding and copying operations, handling various data sizes and updating memory locations based on computed values.
- `calculate_sprite_positions`: Calculates sprite positions using division and multiplication operations, setting up coordinate data for display rendering with multiple memory writes.
- `load_and_decrement`: Loads a word value from offset 260 of the structure in a6 into d2, decrements it by one, and branches conditionally based on the carry flag.
- `load_and_increment`: Loads a word value from offset 260 of the structure in a6 into d2, increments it by one, and branches conditionally based on the carry flag.
- `update_input_status`: Loads a word value from offset 260 of the structure in a6 into d2, decrements it by one, and branches conditionally.
- `update_pointers_and_counters`: Updates multiple pointers and counters in a structure by decrementing word values at specific offsets and performing arithmetic operations on them.
- `process_structure_elements`: Processes elements of a structure by loading word values, performing arithmetic operations, updating pointers, and storing results back to the structure.
- `increment_and_compare`: Increments word values from specific offsets in a structure, compares them with constants, and updates counters or clears them based on comparison results.
- `advance_pointers_with_offset`: Advances pointers in a structure by adding an offset value from memory to the pointer addresses, then stores the updated pointers back to the structure.
- `decrement_and_compare_offsets`: Decrements word values from specific offsets in a structure, compares them with constants, and updates counters or sets them to a fixed value based on comparison results.
- `check_collision_bits`: Checks if a specific bit is set in memory locations calculated by adding offset values to pointers, and returns zero or negative one depending on the result of these checks.
- `validate_bit_states`: Validates bit states at specific memory locations by comparing a word value with a constant, then performs bit testing operations and returns zero or negative one accordingly.
- `compare_and_test_bits`: Compares a word value from a structure with a constant, performs bit testing operations on calculated memory locations, and returns zero or negative one based on the test results.
- `check_collision_status`: Loads a word value from offset 326 of the structure in a6 into d2, compares it with 4, and branches if less than or equal.
- `update_graphics_parameters`: Initializes a pointer to memory location 57022, checks a byte value at offset 332 of the structure in a6, and branches if zero.
- `process_visual_elements`: Loads a byte value from offset 339 of the structure in a6, decrements it by one, and branches if not zero.
- `frag_move_lea_ori_movea_rte`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then copies 32 to the memory at an offset from a0, then merges 17 into a fixed memory address, then copies the top of the stack to a0, then returns from the exception.
- `handle_video_interrupt`: Saves all registers to the stack, initializes pointers to hardware registers and a table, loads a byte value from memory location a fixed address into d0, tests bit 3 of that value, and branches if clear.
- `update_graphics_state`: Updates graphics-related pointers and counters in a structure, initializes a memory pointer, and processes visual elements by decrementing a byte value at offset 339 of the structure in a6.
- `frag_move_rte`: Short code fragment that copies 32640 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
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
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_28`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_29`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_30`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compare_diff_store_event_fields`: Subtracts the byte at offset 281 of the structure in a0 from the byte at offset 280, compares the result with d1, and if equal stores a 16-bit value from offset 20 of the event record in a1 into a global word at offset 150 in a6 and ORs it into another global word.
