# Game 2903 (BlackLamp v1.0 0826): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02903). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1036468 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 162 raw-word lines |
| Functions named and described | pass, 224 of 224 named (0 author symbols), 224 of 224 described (136 by rule, 86 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2154 of 2154 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4647 of 4647 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 27013 |
| code | 32574 |
| data | 954862 |
| padding | 3 |
| unused | 22016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 210 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4402 | 192 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 19 |

## Cases handled

- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: raw disk image (417280 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826.hdf: hard-disk image (AmigaDOS OFS, 1088 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree BlackLamp_v1.0_0826_hdf, which is recovered file by file; no block outside the filesystem holds data
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 2000 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 7 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 2 branch displacement, 1 address, 1 operand, 1 displacement
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: 86 track-loaded chunks found in recovered runtime segments and classified through them
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 0-3 (bytes 0-1024) outside the filesystem hold data, not code (opcode density 0.016, entropy 4.11)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 17-66 (bytes 4352-17152) outside the filesystem hold data, not code (opcode density 0.057, entropy 5.95)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 76-81 (bytes 19456-20992) outside the filesystem hold data, not code (opcode density 0.052, entropy 6.08)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 103-103 (bytes 26368-26624) outside the filesystem hold data, not code (opcode density 0.016, entropy 4.67)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 112-112 (bytes 28672-28928) outside the filesystem hold data, not code (opcode density 0.055, entropy 5.43)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 121-121 (bytes 30976-31232) outside the filesystem hold data, not code (opcode density 0.055, entropy 5.11)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 134-134 (bytes 34304-34560) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.05)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 136-136 (bytes 34816-35072) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.13)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 146-150 (bytes 37376-38656) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.06)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 182-183 (bytes 46592-47104) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.25)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 190-270 (bytes 48640-69376) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.54)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 284-1398 (bytes 72704-358144) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.06)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 1404-1592 (bytes 359424-407808) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.43)
- BlackLamp_v1.0_0826/BlackLamp_v1.0_0826_hdf/BlackLamp/Disk.1: chunks 1606-1606 (bytes 411136-411392) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.35)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_game_state`: Initializes game state variables and sets up memory structures, then performs a series of register operations and memory writes to configure system registers and data tables before returning.
- `frag_movem_lea_move_clr_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 134 to d0, then clears d1, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_movea_jsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 134 to d0, then clears d1, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then copies an address to a1, then returns.
- `frag_movem_move_andi_movea_adda_rts`: Short code fragment that saves registers on the stack, then copies a2 to d2, then masks d2 with an address, then copies d2 to a2, then restores saved registers from the stack, then adds d2 to a2, then copies the memory at a2 to a2, then copies the memory at a2 (advancing a2) to d2, then returns.
- `frag_movem_move_andi_movea_adda_rts_2`: Short code fragment that saves registers on the stack, then copies a1 to d2, then masks d2 with an address, then copies d2 to a1, then restores saved registers from the stack, then adds d1 to a1, then copies the memory at a1 to a1, then copies the memory at a1 (advancing a1) to d0, then returns.
- `call_indirect_with_masking`: Loads a pointer from a structure, masks it with a fixed address, and calls the function at that address.
- `frag_move_movea_movem_andi_rts`: Short code fragment that copies 65535 to a fixed memory address, then copies the memory at an offset from a1 to a2, then saves registers on the stack, then copies a2 to d2, then masks d2 with an address, then copies d2 to a2, then restores saved registers from the stack, then returns.
- `frag_move_movem_andi_movea_rts`: Short code fragment that copies a3 to the memory at an offset from a1, then saves registers on the stack, then copies a3 to d2, then masks d2 with an address, then copies d2 to a3, then restores saved registers from the stack, then copies the memory at a2 to the memory at a3, then returns.
- `frag_movem_lea_cmpi_bne_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then compares the memory at a1 with 4153, then branches if the last result was not zero, then copies 20153 to the memory at a1 (advancing a1), then copies a0 to the memory at a1, then restores saved registers from the stack, then returns.
- `frag_movem_move_not_ror_cmp_bne_pea_add`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then inverts d0, then rotates d0 right by 1, then compares d0 with a location in the code, then branches if the last result was not zero, then pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_bne_pea_move_addi_rts`: Short code fragment that branches if the last result was not zero, then pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_cmpi_bne_move_movem_rts`: Short code fragment that compares d0 with 88, then branches if the last result was not zero, then copies 240 to a fixed memory address, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_btst_beq_bra`: Short code fragment that branches if the last result was not zero, then tests bit 8 of d0, then branches if the last result was zero, then jumps to another point in the code, then tests bit 8 of d0, then branches if the last result was zero, then jumps to another point in the code.
- `dispatch_scene_by_type_flags`: Reads type flags from d0 and selects one of three chip-memory plane base addresses stored in a global variable, then loops over a linked list of scene entries pointed to by a0.
- `frag_move_bra`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_12`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `accumulate_chip_registers_in_loops`: Shifts d3 right by 4, forms a chip register address from it combined with values in d1 and d2, then calls another routine in a loop controlled by the low word of d7, accumulating results into d0.
- `frag_move_swap_bsr_add_dbra_rts`: Short code fragment that copies d1 to d0, then swaps the halves of d0, then copies d4 to d0, then calls another routine, then adds 16 to d4, then loops back while counting down d6, then adds 16 to d1, then loops back while counting down d7, then returns.
- `frag_move_bra_13`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_14`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_15`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_16`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_17`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `frag_move_bra_18`: Short code fragment that copies an address to d7, then jumps to another point in the code.
- `scan_chip_registers_with_bit_test`: Shifts d3 right by 2, builds a chip register address from it and values in d1 and d2, then calls another routine and tests bit 8 of the result via a third routine call.
- `frag_move_bsr_bra`: Short code fragment that copies an address to d7, then calls another routine, then copies an address to d7, then copies d2 to d4, then jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies an address to d7, then calls another routine, then copies an address to d7, then copies d2 to d4, then jumps to another point in the code.
- `frag_move_bsr_bra_3`: Short code fragment that copies an address to d7, then calls another routine, then copies an address to d7, then copies d2 to d4, then jumps to another point in the code.
- `frag_move_bra_19`: Short code fragment that copies an address to d7, then copies d2 to d4, then jumps to another point in the code.
- `frag_move_bra_20`: Short code fragment that copies 65537 to d7, then copies d2 to d4, then jumps to another point in the code.
- `iterate_chip_registers_in_nested_loops`: Uses the high word of d7 as an outer loop count and the low word as an inner loop count.
- `apply_bitmask_to_display_buffers`: Computes a base address in chip memory at a fixed address offset by d1 multiplied by 186 plus an adjustment from d2, then sets two additional pointers at fixed offsets from that base.
- `apply_bitmask_to_display_planes`: Iterates over rows of a bitmask word in d3 and applies OR or AND operations from d0 and d1 to three separate chip-memory display planes (pointers in a2, a3, a4), each plane spaced 186 bytes apart.
- `search_table_and_copy_display_data`: Scans a 20-byte table at address 4824 comparing each byte against a global value; on match it computes a chip register address from the matched entry's second byte, calls another routine, and optionally reads additional bytes in nested loops.
- `dispatch_bytecode_commands_3`: Reads a 16-bit word from the bytecode stream pointed to by a0, extracts bits 15-14 as an index into a table at offset 1536, and stores three fields from that table entry (a long and two words) into global variables.
- `dispatch_bytecode_commands_2`: Reads 16-bit opcodes from a bytecode stream pointed to by a0, tests bits 13 and 12 to select among several dispatch paths, stores one of three constants (an address, an address, or an address) into a global variable as a mode selector, then loops reading subsequent words until a negative value terminates the inner loop.
- `frag_move_lsr_and_beq_bsr_bra`: Short code fragment that copies an address to a fixed memory address, then shifts d0 right by 4, then masks d0 with 15, then branches if the last result was zero, then calls another routine, then copies the memory at an offset from a0 to d0, then masks d0 with 15, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `dispatch_bytecode_commands`: Reads 16-bit opcodes from a bytecode stream pointed to by a0, extracts an index from bits of the opcode via a shift and mask into a jump table at a global address, and calls the corresponding handler routine.
- `frag_move_bmi_bsr_bra`: Short code fragment that copies an address to a fixed memory address, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `frag_move_bmi_bsr_bra_2`: Short code fragment that copies an address to a fixed memory address, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `frag_move_bmi_bsr_bra_3`: Short code fragment that copies an address to a fixed memory address, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `dispatch_command_and_fill_stack`: Fills a 160-entry stack at a fixed memory address by repeatedly pushing three groups of twelve registers loaded from a global table, then reads a command byte from the structure pointed to by a0, masks it with 63, and dispatches through a switch on values up to 55.
- `compute_wrapped_fragment_offsets`: Reads a value from a fixed address via a subroutine, masks it with 768, and combines it with the coordinate in d1 to compute a fragment offset.
- `fill_stack_with_saved_registers`: Loads two groups of 12 registers each from global memory tables, then pushes them onto the stack by decrementing a pointer at a fixed address: first group repeated 15 times (360 words), second group repeated 143 times (3432 words).
- `compute_multi_pass_wrapped_offsets`: Loads a pointer to a table of word offsets, then runs an outer loop of 1 iteration containing an inner loop of 3 passes.
- `dispatch_display_setup_mode`: Dispatches on a mode value passed in d0, setting up three buffer pointers and calling initialization subroutines with preset masks of an address, an address, and an address for modes other than two.
- `frag_bsr_and_add_swap_move_dbra_rts`: Short code fragment that calls another routine, then masks d0 with 768, then adds 17741 to d0, then swaps the halves of d0, then copies d1 to d0, then calls another routine, then adds 32 to d1, then loops back while counting down d7, then returns.
- `frag_move_bsr_lsr_bra`: Short code fragment that copies 16711 to d1, then calls another routine, then shifts d7 right by 5, then copies d7 to d6, then copies 18775 to d1, then jumps to another point in the code.
- `initialize_bitplane_display_layout`: Calls three subroutines with preset values in d7 to set up initial display parameters, then reads a global variable, adds 272, divides by 16 to derive a row count.
- `fill_register_buffers`: Loops D7 times, each iteration loading 11 registers (D0–D6, A3–A6) from a global table at offset 4932 and pushing them as five longword movem operations plus one word movem onto the stack pointed to by A0, then repeating the same push pattern onto the buffer pointed to by A2.
- `fill_sprite_data_buffers`: Loops over a count in d7, reading an 11-register block (d0–d6, a3–a6) from a source table and pushing it five times into the buffer pointed to by a0, then repeating the same push pattern four times into the buffer pointed to by a2.
- `replicate_registers_to_buffers`: Reads 11 registers (d0–d6, a3–a6) from a global table at address 21364, then pushes them onto three separate stacks pointed to by a0, a1, and a2 in a loop controlled by d7.
- `save_register_contexts`: Saves CPU registers d0-d6/a3-a6 loaded from two global register-context tables into three separate stack frames pointed to by a0, a1, and a2, pushing 48 bytes per frame (four longword movem blocks plus one word movem of d0-d4), then returns.
- `frag_asl_sub_add_swap_moveq_bsr_dbra_rt`: Short code fragment that shifts d0 left by 2, then subtracts 256 from d0, then adds 13824 to d0, then swaps the halves of d0, then loads 5 into d7, then calls another routine, then adds 48 to d0, then loops back while counting down d7, then returns.
- `decode_palette_entry_from_flags`: Decodes a 16-bit flag word in d0 into color components by extracting nibbles, multiplying by decimal 10 and 25 to compute red and blue values, and calls a sub-routine to write each component; depending on bits 14, 13, and 12 of the input it selects one of several lookup tables or a register save/restore block copied three times into a buffer at address a fixed address.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of d0, then branches if the last result was not zero, then tests bit 13 of d0, then branches if the last result was not zero, then returns.
- `emit_color_transform_entries`: Reads a count from a global variable and computes a base address by extracting bits 4 through 7 of a word value, subtracting 6, multiplying by 10, adding 7, and offsetting by a fixed constant.
- `frag_move_btst_bne_rts`: Short code fragment that copies an address to a fixed memory address, then tests bit 13 of d0, then branches if the last result was not zero, then returns.
- `decode_palette_and_transform_bitmaps`: Decodes a 16-bit flag word in d0 into red, green, and blue components using nibble extraction from a lookup table at offset 54AC, with multiplication by 10 and 25 for scaling.
- `emit_color_transforms_with_flags`: Extracts a loop count from bits 8 through 11 of d0 and tests bits 14, 13, and 12 to select among several code paths.
- `compute_bitwise_transform_offsets`: Decomposes a 16-bit packed parameter into row, column and layer indices, computes base offsets by multiplying through constants ten and twenty-five with adjustments, applies conditional corrections based on a global threshold and bit twelve of the original value, then loops over layers calling a bitwise color transform routine at successively incremented destination addresses separated by fixed strides.
- `compute_bitmapped_tile_offset`: Computes a base memory offset for a tile based on an input index, adjusting the offset by 512 bytes if the masked index equals 4.
- `compute_chip_bitplane_addresses`: Takes a word in d0 encoding a chip memory layout, clears bit 3 to derive a plane index, multiplies it by 2048 and adds a base address of an address to produce a source pointer in d1.
- `decode_fragment_color_pack`: Decodes a 16-bit fragment descriptor passed in d0, extracting color-component values for three channels by applying bit-field masks, scaling multipliers of 25 and 10, and subtracting correction values from lookup tables indexed by the high nibble.
- `rotate_and_divide_global_word`: Reads a 32-bit global value, rotates it left by 8 bits, then divides the result by the original low 16-bit word using a multi-word subtraction algorithm with borrow propagation.
- `frag_move_btst_beq_eori_ror_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 9 of d0, then branches if the last result was zero, then exclusive-ors 1 into d0, then rotates d0 right by 1, then copies d0 to a fixed memory address, then returns.
- `iterate_entities_update_physics`: Iterates over a linked list of entities using a stride of 24 bytes, checking a signed byte at offset 16 of each entity; if positive, calls a physics/movement routine and stores the result back into the entity.
- `frag_move_sub_bpl_moveq_add_rts_bsr_bra`: Short code fragment that copies a fixed memory address to d1, then subtracts d1 from d0, then branches if the last result was not negative, then loads 0 into d0, then adds d0 to d1, then copies d1 to a fixed memory address, then returns, then calls another routine, then jumps to another point in the code.
- `update_physics_and_check_collisions`: Calls a physics or movement routine, clamps a signed global variable to a maximum of 19 if it becomes negative, then conditionally calls another routine based on a flag at offset 34B8.
- `check_object_pair_collisions`: Iterates over two tables of 24-byte entries, skipping inactive entries whose status byte at offset 16 has bits 7 or 6 set, and tests axis-aligned bounding-box overlap between each pair using position fields at offsets 18 and 20 with extent bytes at offsets 22 and 23.
- `initialize_node_from_template`: Stores a type word of 16398 at offset 16, copies a long from a table indexed by 8 into offset 12, stores the table address at offset 8 and a code pointer at offset 0 of the structure in a1.
- `frag_move_movea_rts`: Short code fragment that copies 27 to the memory at an offset from a1, then copies the memory at an offset from a1 to a4, then copies the memory at an offset from a4 to the memory at an offset from a1, then returns.
- `frag_movea_move_rts`: Short code fragment that copies the memory at an offset from a1 to a4, then copies the memory at an offset from a4 to the memory at an offset from a1, then returns.
- `frag_movea_move_rts_2`: Short code fragment that copies the memory at an offset from a1 to a4, then copies the memory at an offset from a4 to the memory at an offset from a1, then returns.
- `initialize_node_with_type_4047`: Stores a code pointer at offset 0 and a type word of 16455 at offset 16 of the structure in a1.
- `initialize_node_with_type_4002`: Stores a code pointer at offset 0 and a type word of 16386 at offset 16 of the structure in a1.
- `process_entity_update_and_wrap_2`: Increments a counter at the start of the structure pointed to by a1, calls three sub-routines, then selects an action index from a global value and dispatches accordingly.
- `process_entity_update_and_wrap`: Increments a counter at the start of a structure pointed to by a1, calls three sub-routines, then selects an action index from a global value and a lookup table using a computed offset.
- `decrement_and_dispatch_by_flags`: Reads a signed word from a global variable indexed by d7; if positive, decrements it in place.
- `clear_slot_and_maybe_set_three`: Calls a random routine, multiplies its result by 3, extracts the high word shifted left by 2 to form an index into a pointer table at offset 8 of the structure in a1, then clears the byte at that indexed pointer.
- `check_entity_proximity_flags`: Subtracts the 16-bit value at offset 20 of the structure in a1 from the one at offset 20 of the structure in a0 and branches away if the result is negative; otherwise tests the byte at offset 0 of the a1 structure for a negative sign and branches accordingly.
- `compute_flag_from_random_checks`: Subtracts two 16-bit values at offset 18 from structures pointed to by a1 and a0 respectively from the constant 280, branching away if the result is negative.
- `evaluate_proximity_and_decrement_timer`: Checks a mode byte at offset 17 of the structure in a1 against values 1 and 4.
- `write_direction_byte_and_check_distance`: Loads a pointer chain from offset 8 of the structure in a1, writes byte value 33 (33) to the pointed location.
- `frag_tst_bne_cmpi_bhi_moveq_rts`: Short code fragment that tests d7, then branches if the last result was not zero, then compares the memory at an offset from a1 with 70, then branches if the comparison was higher (unsigned), then loads 4 into d7, then returns.
- `set_flag_from_random_bit_and_check_range`: Loads a pointer from offset 8 of the structure in a1 then dereferences offset 4 within that pointer.
- `check_vertical_gap_and_add_random_bit`: Adds 36 to the vertical coordinate at offset 20 of the structure in a0 and compares against the same offset in a1, returning early if not greater.
- `frag_lea_movea_clr_bsr_bmi_move_rts`: Short code fragment that loads the address of a fixed memory address into a2, then copies the memory at an offset from a2 to a2, then clears the memory at a2, then calls another routine, then branches if the last result was negative, then copies 44 to the memory at a2, then returns.
- `check_vertical_gap_with_d7_threshold`: Adds 40 to the vertical coordinate at offset 20 of the structure in a0 and compares against the same offset in a1, returning early if not greater.
- `frag_move_sub_bmi_bsr_and_add_rts`: Short code fragment that copies 288 to d0, then subtracts the memory at an offset from a1 from d0, then subtracts the memory at an offset from a0 from d0, then branches if the last result was negative, then calls another routine, then masks d0 with 8, then adds d0 to d7, then returns.
- `flip_direction_and_wrap_coordinate`: Checks that a global word at address corresponding to offset in d0 is at least 208 and that the horizontal coordinate at offset 18 of a1 is non-negative.
- `compute_masked_value_into_d7`: Compares a 16-bit word at offset 20 of the structure in a1 against thresholds 56 and 160, returning constant 8 or 4 in d7 for out-of-range values.
- `frag_move_rts`: Short code fragment that copies 65520 to the memory at an offset from a1, then copies 60 to the memory at an offset from a1, then copies 34340 to the memory at an offset from a1, then returns.
- `frag_bsr_and_add_move_sub_rts`: Short code fragment that calls another routine, then masks d0 with 63, then adds 40 to d0, then copies d0 to the memory at an offset from a1, then calls another routine, then masks d0 with 15, then subtracts 47 from d0, then copies d0 to the memory at an offset from a1, then copies 34340 to the memory at an offset from a1, then returns.
- `initialize_structure_fields_from_random`: Calls another routine three times to obtain random values, storing masked results into the structure pointed by a1: a 32-bit value selected from a table at absolute address using bit 2 of the first result at offset 12, the second result masked with 31 plus 80 as a word at offset 20, and the third result masked with 15 minus 40 as a word at offset 18.
- `frag_move_rts_2`: Short code fragment that copies 1 to the memory at an offset from a1, then copies 35 to the memory at an offset from a1, then copies 25 to the memory at an offset from a1, then copies 34340 to the memory at an offset from a1, then returns.
- `frag_bsr_and_sub_move_rts`: Short code fragment that calls another routine, then masks d0 with 31, then subtracts 47 from d0, then copies d0 to the memory at an offset from a1, then copies 172 to the memory at an offset from a1, then copies 34340 to the memory at an offset from a1, then returns.
- `frag_move_bra_21`: Short code fragment that copies 65504 to the memory at an offset from a1, then copies 159 to the memory at an offset from a1, then copies 34340 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_rts_3`: Short code fragment that copies 65504 to the memory at an offset from a1, then copies 164 to the memory at an offset from a1, then copies 34340 to the memory at an offset from a1, then returns.
- `set_node_parameters_with_conditional`: Stores -32 at offset 18, 162 at offset 20, and a long value of 34340 at offset 12 of the structure in a1.
- `frag_move_lea_bra`: Short code fragment that copies 65504 to the memory at an offset from a1, then loads the address of a fixed memory address into a2, then copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_22`: Short code fragment that copies 65504 to the memory at an offset from a1, then copies 162 to the memory at an offset from a1, then copies 34340 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_23`: Short code fragment that copies 65488 to the memory at an offset from a1, then copies 146 to the memory at an offset from a1, then copies 34340 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_rts_4`: Short code fragment that copies 65504 to the memory at an offset from a1, then copies 158 to the memory at an offset from a1, then copies 34340 to the memory at an offset from a1, then returns.
- `clamp_word_and_copy_pointer`: Stores zero at offset 18 of the structure in a1 and copies a long from offset 12 of a table at address 390b6 into offset 12.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `process_sprite_animation_frame`: Iterates over a table of 24-byte entries, setting bit 7 on each entry's status byte at offset 16, copying opcode-like words and position data from one buffer to another, adjusting the word at offset 18 by a signed value derived from d0 shifted right by one minus 12, and computing a new word at offset 20 minus 16.
- `check_sprite_visibility_flags`: Clears a global variable, sets a counter to 4, then tests a sign flag in d2; if negative it checks two status bytes at offsets 1 and 17 within a table entry indexed by d1, branching based on their sign bits.
- `process_sprite_animation_frame_2`: Iterates over a table of 24-byte entries, setting bit 7 on each entry's status byte at offset 16, copying opcode-like words and position data into a destination buffer, then calls process_sprite_animation_frame and compute_sprite_entry_offset.
- `frag_move_subq_bra`: Short code fragment that copies 255 to a fixed memory address, then subtracts 8 from d0, then jumps to another point in the code.
- `compute_sprite_entry_offset`: Tests a global byte for sign and branches accordingly, then checks bit 6 of a byte at offset minus 15 from a table indexed by d1; based on the result it adds values such as 28 or 20 to d0 and subtracts 9 or 30 from d1, or subtracts 32 from d1 and loads 24 into d0, producing computed offsets for a sprite entry.
- `frag_tst_bpl_beq_sub_rts`: Short code fragment that tests d2, then branches if the last result was not negative, then tests an indexed entry from a1, then branches if the last result was zero, then subtracts 33 from d1, then returns.
- `frag_tst_bpl_moveq_bsr_bne_addq_rts`: Short code fragment that tests d2, then branches if the last result was not negative, then loads 32 into d0, then calls another routine, then branches if the last result was not zero, then adds 4 to d0, then returns.
- `validate_index_against_table_entries`: Tests a global byte against 24 and checks that the low nibble of d1 is between 5 and 9; exits early if any check fails.
- `frag_btst_beq_sub_rts`: Short code fragment that tests bit 6 of an indexed entry from a1, then branches if the last result was zero, then subtracts 15 from d1, then returns.
- `frag_move_bpl_sub_bra`: Short code fragment that copies an indexed entry from a1 to d3, then branches if the last result was not negative, then subtracts 28 from d0, then jumps to another point in the code.
- `frag_btst_bne_tst_beq_addq_add_rts`: Short code fragment that tests bit 6 of an indexed entry from a1, then branches if the last result was not zero, then tests d3, then branches if the last result was zero, then adds 8 to d0, then adds 17 to d1, then returns.
- `frag_btst_beq_add_rts`: Short code fragment that tests bit 7 of an indexed entry from a1, then branches if the last result was zero, then adds 17 to d1, then returns.
- `check_sprite_bit_and_return_code`: Tests bit 6 of a byte at offset negative fifteen plus an index from the structure in a1; if clear, subtracts forty-four from d0 and branches.
- `frag_move_moveq_bra`: Short code fragment that copies 0 to a fixed memory address, then loads 60 into d0, then jumps to another point in the code.
- `check_sprite_bit_and_adjust_offset`: Clears a global byte, sets d0 to 64, then tests the sign of d2; if negative it checks two bytes at offsets -1 and +15 relative to the index in d1 within the structure pointed to by a1 via check_sprite_bit_and_return_code, and depending on those bit tests either decrements d1 or adds 44 to d0 and 15 to d1 before returning.
- `process_fragment_movement_and_update`: Checks bit 6 of a byte at offset negative fifteen plus an index from the structure in a1 and adjusts d0 accordingly, then iterates over a table of 24-byte entries setting bit 7 on each flag byte, copying position data into a destination buffer with coordinate offsets applied, and conditionally calls another routine based on global state variables before writing final values to the output structure in a0.
- `frag_move_subq_bra_2`: Short code fragment that copies 255 to a fixed memory address, then subtracts 8 from d0, then jumps to another point in the code.
- `tiny_add_sub_rts`: Small routine of 3 instructions that adds 28 to d0, then subtracts 17 from d1, then returns.
- `frag_tst_bpl_btst_bne_moveq_beq`: Short code fragment that tests d2, then branches if the last result was not negative, then tests bit 6 of an indexed entry from a1, then branches if the last result was not zero, then loads 76 into d0, then tests an indexed entry from a1, then branches if the last result was zero, then tests an indexed entry from a1.
- `frag_beq_sub_rts`: Short code fragment that branches if the last result was zero, then subtracts 34 from d1, then returns.
- `frag_add_sub_rts_tst_bpl_moveq`: Short code fragment that adds 20 to d0, then subtracts 17 from d1, then returns, then tests d2, then branches if the last result was not negative, then subtracts 32 from d1, then loads 80 into d0, then returns.
- `frag_tst_bpl_beq_sub_rts_2`: Short code fragment that tests d2, then branches if the last result was not negative, then tests an indexed entry from a1, then branches if the last result was zero, then subtracts 31 from d1, then returns.
- `frag_tst_bpl_moveq_bsr_bne_addq_rts_2`: Short code fragment that tests d2, then branches if the last result was not negative, then loads 88 into d0, then calls another routine, then branches if the last result was not zero, then adds 4 to d0, then returns.
- `frag_btst_beq_sub_rts_2`: Short code fragment that tests bit 6 of an indexed entry from a1, then branches if the last result was zero, then subtracts 17 from d1, then returns.
- `frag_move_bpl_sub_bra_2`: Short code fragment that copies an indexed entry from a1 to d3, then branches if the last result was not negative, then subtracts 28 from d0, then jumps to another point in the code.
- `frag_btst_bne_tst_beq_addq_add_rts_2`: Short code fragment that tests bit 6 of an indexed entry from a1, then branches if the last result was not zero, then tests d3, then branches if the last result was zero, then adds 8 to d0, then adds 15 to d1, then returns.
- `check_sprite_bit_and_adjust_offset_2`: Tests bit 7 of a byte at offset 15 plus an index from the structure in a1; if set, adds 15 to the index and returns.
- `frag_tst_bpl_rts`: Short code fragment that tests d2, then branches if the last result was not negative, then returns.
- `validate_and_select_table_entry`: Validates that a global variable is at most 24 and that the low nibble of d1 is between 5 and 9, then computes two derived values from a global counter using division by 20 and 5.
- `frag_btst_beq_move_rts`: Short code fragment that tests bit 3 of d2, then branches if the last result was zero, then copies a2 to a fixed memory address, then returns.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 128 to d0, then returns.
- `frag_btst_bne_movea_bsr_move_rts`: Short code fragment that tests bit 5 of d2, then branches if the last result was not zero, then copies an address to a2, then calls another routine, then branches if the last result was not zero, then copies a2 to a fixed memory address, then returns.
- `frag_subq_move_tst_beq_bmi_addi_add_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then copies 144 to d0, then tests a fixed memory address, then branches if the last result was zero, then tests d2, then branches if the last result was negative, then adds 10 to the memory at an offset from a0, then adds 16 to d1, then returns.
- `frag_btst_beq_sub_rts_3`: Short code fragment that tests bit 5 of an indexed entry from a1, then branches if the last result was zero, then subtracts 16 from d1, then returns.
- `frag_btst_beq_add_rts_2`: Short code fragment that tests bit 5 of an indexed entry from a1, then branches if the last result was zero, then adds 16 to d1, then returns.
- `frag_btst_beq_sub_rts_4`: Short code fragment that tests bit 5 of an indexed entry from a1, then branches if the last result was zero, then subtracts 16 from d1, then returns.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 8 to d0, then returns.
- `conditionally_add_eight_to_d0`: Tests bit 5 of a byte read from the structure in a1 at offset 16 plus the index in d1.
- `frag_tst_bpl_addq_bra`: Short code fragment that tests d2, then branches if the last result was not negative, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_btst_beq_moveq_sub_rts`: Short code fragment that tests bit 6 of an indexed entry from a1, then branches if the last result was zero, then loads 40 into d0, then subtracts 15 from d1, then returns.
- `frag_btst_beq_moveq_add_rts`: Short code fragment that tests bit 7 of an indexed entry from a1, then branches if the last result was zero, then loads 48 into d0, then adds 17 to d1, then returns.
- `frag_sub_tst_bmi_btst_bne_beq_add_rts`: Short code fragment that subtracts 212 from d0, then tests an indexed entry from a1, then branches if the last result was negative, then tests bit 6 of an indexed entry from a1, then branches if the last result was not zero, then tests bit 6 of an indexed entry from a1, then branches if the last result was zero, then adds 44 to d0, then adds 17 to d1, then returns.
- `tiny_add_sub_rts_2`: Small routine of 3 instructions that adds 36 to d0, then subtracts 15 from d1, then returns.
- `frag_btst_beq_moveq_sub_rts_2`: Short code fragment that tests bit 6 of an indexed entry from a1, then branches if the last result was zero, then loads 96 into d0, then subtracts 17 from d1, then returns.
- `frag_btst_beq_moveq_add_rts_2`: Short code fragment that tests bit 7 of an indexed entry from a1, then branches if the last result was zero, then loads 104 into d0, then adds 15 to d1, then returns.
- `frag_sub_tst_bmi_btst_bne_beq_add_rts_2`: Short code fragment that subtracts 172 from d0, then tests an indexed entry from a1, then branches if the last result was negative, then tests bit 6 of an indexed entry from a1, then branches if the last result was not zero, then tests bit 6 of an indexed entry from a1, then branches if the last result was zero, then adds 44 to d0, then adds 15 to d1, then returns.
- `tiny_add_sub_rts_3`: Small routine of 3 instructions that adds 36 to d0, then subtracts 17 from d1, then returns.
- `initialize_hardware_state_batch`: Loads the custom chip base address into a5 and a data table address into a6, reads a global word into d7, then calls a queue-processing routine three times with d6 set to 0, 32, and 64 respectively, followed by a call to another routine, before branching onward to a later code section.
- `frag_bsr_bra`: Short code fragment that calls another routine (5 times in a row), then jumps to another point in the code.
- `process_state_machine_queue`: Dequeues up to three bytes from a global state queue by shifting each byte down one slot, calling a subroutine after the first dequeue.
- `load_sprite_data_triple_batch`: Calls a routine with d1 equal to 8, then loads a packed value into d0 and calls another routine, then sequentially loads three different table addresses into a0 and calls initialization routines for each: two with d2 equal to 24 and one with d2 cleared to zero; finally shifts d7 right by 1 and branches onward.
- `load_sprite_data_conditional_pair`: Calls a routine with d1 equal to 8, loads a packed value into d0 and calls another routine, then initializes an entry at one table address with d2 cleared; shifts d7 right by 1 and tests the carry bit, branching to conditionally call either of two initialization routines on a second table address with d2 equal to 24.
- `load_sprite_data_pair_stride_thirty_six`: Calls a routine with d1 equal to 8, initializes an entry at one table address with d2 cleared, then shifts d7 right by 1 and tests the carry bit; based on that flag it calls either of two initialization routines on a second table address with d2 equal to 36, differing from similar routines by using stride 36 instead of 24.
- `load_sprite_data_conditional_alternate`: Calls a routine with d1 equal to 8, initializes an entry at one table address with d2 cleared, then shifts d7 right by 1 and tests the carry bit; based on that flag it calls either of two initialization routines on a second table address with d2 equal to 24, using different table addresses than similar conditional-pair routines.
- `load_sprite_data_triple_reversed_order`: Calls a routine with d1 equal to 8, then loads two table addresses into a0 and calls initialization routines for each with d2 equal to 24 in sequence; shifts d7 right by 1, loads a third table address into a0, clears d2, calls a final initialization routine, and branches onward.
- `load_sprite_data_conditional_compact_pair`: Calls a routine with d1 equal to 8, initializes an entry at one table address with d2 cleared, then shifts d7 right by 1 and tests the carry bit; based on that flag it calls either of two initialization routines on a second table address with d2 equal to 24, using a distinct set of table addresses from other conditional-pair routines.
- `load_sprite_data_triple_alternate_layout`: Calls a routine with d1 equal to 8, then loads two table addresses into a0 and calls initialization routines for each with d2 equal to 24; shifts d7 right by 1, loads a third table address into a0, clears d2, calls a final initialization routine, and branches onward, using different table addresses than the similar triple-loading routine.
- `frag_move_rts_5`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `load_sprite_data_stride_thirty_six_batch`: Calls a routine with d1 equal to 6, loads a packed value into d0 and calls another routine, then sequentially loads three table addresses into a0 and calls initialization routines for each: two with d2 equal to 36 and one with d2 cleared to zero; finally branches onward.
- `initialize_fragment_with_source_address`: Loads a source address constant, calls a routine to resolve it into d0, then sets d1 to 6 and calls another routine.
- `initialize_fragment_with_alternate`: Loads a different source address constant, calls the same resolution routine, sets d1 to 6, and calls the same secondary routine.
- `frag_move_rts_6`: Short code fragment that copies 14 to a fixed memory address, then returns.
- `initialize_fragment_entry_data`: Loads a source address constant into d0 and calls a setup routine, then sets d1 to 6 and calls another routine.
- `transfer_and_clear_global_bytes`: Tests a global byte and exits if nonzero.
- `frag_move_or_and_rts`: Short code fragment that copies a fixed memory address to d0, then merges an indexed entry from a6 into d0, then masks d0 with d1, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies 1 to the memory at an offset from a6 (3 times in a row), then returns.
- `frag_move_addq_cmp_bne_clr_subq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d1 with d0, then branches if the last result was not zero, then clears d0, then subtracts 4 from a7, then copies d0 to a fixed memory address, then adds 4 to a7, then copies a fixed memory address to d7, then returns.
- `advance_cycle_index_and_lookup_table`: Increments a nibble counter at offset 31 of the structure indexed by d6, masking to 4 bits.
- `frag_movea_cmpa_beq_suba_bhi_adda_move`: Short code fragment that copies an indexed entry from a6 to a0, then compares a0 with an indexed entry from a6, then branches if the last result was zero, then subtracts an indexed entry from a6 from a0, then branches if the comparison was higher (unsigned), then adds an indexed entry from a6 to a0 (2 times in a row), then copies a0 to an indexed entry from a6, then returns.
- `frag_addq_move_sub_bne_clr`: Short code fragment that adds 1 to an indexed entry from a6, then copies an indexed entry from a6 to d1, then subtracts an indexed entry from a6 from d1, then branches if the last result was not zero, then clears an indexed entry from a6.
- `decrement_and_lookup_table_byte`: Reads a byte at offset 4 from the structure in a6 indexed by d6.w; if nonzero, decrements it and stores the result back.
- `frag_clr_bsr_lsr_move_swap`: Short code fragment that clears d6, then calls another routine, then shifts d0 right by 8, then copies 32 to d6, then calls another routine, then swaps the halves of d0, then copies 64 to d6.
- `frag_move_lea_andi_rts`: Short code fragment that copies d0 to d1, then loads the address of a fixed memory address into a0, then masks d1 with 255, then copies an indexed entry from a0 to d1, then copies d1 to an indexed entry from a6, then returns.
- `process_fragment_animation_frame`: Reads a byte at offset 27 from the structure in a6 indexed by d6; if nonzero, it uses that value shifted left by 4 to index a table, copies four longs of animation data into offsets 10 through 25 of the entry, clears the byte at offset 27, and calls another routine with flags derived from bytes at offsets 23 and 7.
- `advance_index_with_wrap_check`: Reads a byte counter from a global variable, doubles it to index into a table of word limits, and increments a separate global word counter.
- `frag_clr_move_and_bne_rts`: Short code fragment that clears d6, then clears d4, then copies an indexed entry from a0 to d4, then copies d4 to d1, then masks d4 with 15, then branches if the last result was not zero, then returns.
- `frag_and_move_bra`: Short code fragment that masks d1 with 240, then copies d1 to an indexed entry from a6, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 0 into d6, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 32 into d6, then jumps to another point in the code.
- `initialize_fragment_entry_fields`: Reads a byte from a table indexed by d7; if zero it returns immediately, otherwise it combines that byte with d2, clears bit 7, and stores the result at offset 2 of a structure entry in a6 at index 64.
- `compute_shifted_value_from_structure`: Adds the words at offsets 10 and 28 of the structure in a6 indexed by d6.w, divides the sum by 48 to get a quotient and remainder.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (andi.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `set_low_byte_in_register`: Performs a bitwise OR on d0.b with the constant 254 (all bits set except bit 0), effectively forcing all bits of the low byte of d0 to 1 while preserving bit 0, then returns.
- `apply_bitwise_color_transforms`: Iterates through a list of transform descriptors to apply bitwise shifts and masks to three source buffers, writing the results into a destination buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
