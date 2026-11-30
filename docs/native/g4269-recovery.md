# Game 4269 (LittlePuffInDragonland v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04269). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1312528 top-level bytes in 40 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 78 raw-word lines |
| Functions named and described | pass, 77 of 77 named (0 author symbols), 77 of 77 described (47 by rule, 30 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1057 of 1057 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 47580 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1661 of 1678 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 567078 |
| code | 6530 |
| data | 738909 |
| padding | 11 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 48 | 8 |
| PUFF | 1 | 101 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1414 | 35 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 50 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 58 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| PUFF#unpacked | 1 | 0 | 0 |

## Cases handled

- LittlePuffInDragonland_v1.0/LittlePuffInDragonland_v1.0.hdf: hard-disk image (AmigaDOS OFS, 1440 blocks): its filesystem parses and all 32 files in it are byte-identical to the extracted tree LittlePuffInDragonland_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 916 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 9 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 3 first-run image unit(s) in 1 version group(s); 242 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- LittlePuffInDragonland_v1.0/LittlePuffInDragonland_v1.0_hdf/LittlePuffInDragonland/data/PUFF: crunched executable unpacked with ancient scan (Vice: Huffman compressor with RLE, 28672 -> 47580 bytes), 13 of 17 windows confirmed in reference RAM, loaded at $-396: recovered as u7
- LittlePuffInDragonland_v1.0/LittlePuffInDragonland_v1.0_hdf/LittlePuffInDragonland/data/PUFF: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 47580 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_hardware` (PUFF): Sets up hardware registers including CIAB_PRB, COLOR00, DMACON, and INTENA with specific bit patterns, configures stack pointer, and initializes memory locations at fixed addresses. Kind: disk hardware check. Pass path: CIAB_PRB read value matches expected hardware signature.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `setup_dma_structure`: Initializes a DMA structure at a fixed memory location by setting specific control words and storing a function pointer, then executes a routine through a jump table.
- `frag_jsr_move_pea_jmp`: Short code fragment that calls another routine, then copies 20085 to a fixed memory address, then copies an address to a fixed memory address, then copies 20217 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then jumps to another point in the code.
- `copy_and_jump`: Copies data from one memory location to another using a loop, updates specific hardware registers with fixed values, loads a pointer from the stack into a global variable, and jumps to a fixed address.
- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_move_addq_rts`: Short code fragment that copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (addq.w, not.w, ori.b) and then falls through into the code that follows, with no return of its own.

### PUFF

- `initialize_hardware`: Sets up hardware registers including CIAB_PRB, COLOR00, DMACON, and INTENA with specific bit patterns, configures stack pointer, and initializes memory locations at fixed addresses.
- `frag_lea_bsr_jmp`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a fixed memory address into a3, then calls another routine, then jumps to another point in the code.
- `initialize_data_table`: Initializes a data table by copying 256 words from one memory location to another.
- `decode_table_entry`: Processes a table entry by shifting bits from a data pointer, accessing tables based on shifted values, and handling conditional branches based on sign flags of retrieved words before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_and_dma`: Initializes audio DMA settings by configuring the audio channel registers, enabling DMA, and setting up a delay loop before returning.
- `copy_structure_data`: Copies data from one memory location to another across multiple offsets in a loop, updating corresponding fields in both locations for 126 iterations.
- `copy_memory_block`: Copies ten 32-bit words from one memory location to another using pre-increment addressing mode.
- `update_position_and_velocity`: Updates a position value based on velocity and boundary checks, then modifies related variables accordingly.
- `handle_collision_detection`: Processes collision detection logic by iterating through a table and adjusting values based on comparison results.
- `update_animation_frame`: Updates animation frame counters and handles state transitions based on timing conditions, then loads new frame data from a table when entering a specific state.
- `process_game_object_activation`: Manages object activation logic by checking conditions and updating state variables based on specific criteria.
- `animate_character_sequence`: Controls character animation sequence by managing counters, updating frame values, and handling state transitions.
- `animate_object_sequence`: Controls object animation sequence by managing counters, updating frame values, and handling state transitions.
- `check_and_set_flag`: Performs multiple conditional checks on word values and sets a flag based on comparison results.
- `frag_subq_moveq_bsr_bne_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then loads 41 into d0, then calls another routine, then branches if the last result was not zero, then loads 43 into d0, then calls another routine, then branches if the last result was not zero, then copies 300 to a fixed memory address, then returns.
- `clear_and_increment`: Clears two bytes at offsets 16 and 16 in a structure pointed to by a6 using register values, increments a global counter, and stores a specific value in another global variable.
- `conditional_update_and_reset`: Updates values in a table structure based on comparison conditions, increments a counter, sets maximum limits, and resets certain flags when specific criteria are met.
- `frag_moveq_bsr_bne_move_clr_rts`: Short code fragment that loads 48 into d0, then calls another routine, then branches if the last result was not zero, then copies d2 to d3, then loads 45 into d0, then calls another routine, then branches if the last result was not zero, then clears an indexed entry from a6, then copies 39 to an indexed entry from a0, then returns.
- `compare_table_entries`: Compares entries in a table structure using indexed addressing and branch conditions to determine matches.
- `validate_game_state`: Validates game state by comparing multiple values against thresholds and updates a counter when conditions are met.
- `update_game_state`: Checks conditions in a data structure and sets a specific value when both conditions are met, then advances through an array of similar structures.
- `update_animation_state`: Increments a global counter and updates multiple fields in a table based on the counter's value and conditions involving timing and position.
- `update_animation_state_2`: Updates animation-related variables based on frame counters and conditions, then performs boundary checks and state transitions.
- `check_collision`: Compares coordinates of two structures against boundaries defined by register values and returns a specific value when conditions are met, otherwise returns zero.
- `update_color_palette`: Clears a global variable, calls another routine to process color data, then copies color values from memory to hardware registers while incrementing counters and handling conditional logic.
- `adjust_bcd_values`: Performs binary-coded decimal adjustments on four consecutive bytes in memory by adding values from another memory location and updating the result.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_move_cmp_bne_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 55636, then branches if the last result was not zero, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_bsr_movea_move_clr_dbra_rts`: Short code fragment that calls another routine, then copies a fixed memory address to a0, then copies 7999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_move_clr_movem_jsr_rte`: Short code fragment that copies 16416 to a fixed memory address, then clears a fixed memory address, then saves registers on the stack, then copies several registers to or from memory (2 times in a row), then calls another routine, then restores saved registers from the stack, then copies 16416 to a fixed memory address, then copies 49184 to a fixed memory address, then returns from the exception.
- `initialize_audio_registers`: Sets interrupt enable bits, copies data to hardware registers, calls routines based on a global variable value, then configures interrupt request and enable registers.
- `frag_move_tst_bne_rts`: Short code fragment that copies 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_movea_dbra_rts`: Short code fragment that copies 7999 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_movea_dbra_rts_2`: Short code fragment that copies 7999 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `initialize_object_properties`: Initializes a series of object property structures with default values, then processes a table of object definitions to populate specific fields in each structure.
- `set_object_properties`: Updates values in a structure based on a specific field's value by comparing against constants and setting predefined values for other fields accordingly.
- `save_and_setup_audio`: Saves processor state and configures three audio channel registers with a fixed value before restoring the processor state.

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
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `skip_bytes`: Contains an unconditional branch that skips over a series of ori.b instructions, effectively doing nothing but jumping forward in the instruction stream.
- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_jmp`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a fixed memory address into a3, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 6499 to d0, then jumps to another point in the code.
