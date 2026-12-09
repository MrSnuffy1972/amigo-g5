# Game 5980 (r-type (1987)(rainbow arts)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05980). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908512 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 35 raw-word lines |
| Functions named and described | pass, 294 of 294 named (0 author symbols), 294 of 294 described (117 by rule, 161 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 873 of 873 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 20480 bytes, 141 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6370 of 6377 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 21604 |
| code | 27790 |
| data | 805358 |
| unused | 53760 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| R-Type (1987)(Rainbow Arts).adf:bootblock | 1 | 30 | 1 |
| logged disk load from R-Type (1987)(Rainbow Arts).adf boot-block load | 1 | 163 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1026 | 89 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 432 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 204 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 240 | 10 |
| R-Type (1987)(Rainbow Arts).adf bytes 22528-24576 (code never loaded by a reference run) | 1 | 2 | 1 |
| R-Type (1987)(Rainbow Arts).adf bytes 25088-26624 (code never loaded by a reference run) | 1 | 0 | 0 |
| R-Type (1987)(Rainbow Arts).adf bytes 157696-174592 (code never loaded by a reference run) | 1 | 4279 | 140 |

## Cases handled

- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: custom-format (non-DOS) disk, 1653 non-empty blocks: matched against track-loaded segments
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: the boot block reads 22016 bytes from disk offset 512 to an address (found statically); recovered as a unit
- runtime segment an address: 144 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 353 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 170 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 205 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: bytes 22528-24576 look like code no run loaded: recovered position-independently (load address unknown)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: bytes 25088-26624 look like code no run loaded: recovered position-independently (load address unknown)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: bytes 157696-174592 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (54 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: 4 logged loads cover 42496 bytes of the image
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: 7 track-loaded blocks found in recovered runtime segments and classified through them
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 54-281 (bytes 27648-144384) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.41)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 283-295 (bytes 144896-151552) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.20)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 342-675 (bytes 175104-346112) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.48)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 682-750 (bytes 349184-384512) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.06)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 757-763 (bytes 387584-391168) outside the filesystem hold data, not code (opcode density 0.015, entropy 5.11)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 913-922 (bytes 467456-472576) outside the filesystem hold data, not code (opcode density 0.036, entropy 5.52)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 925-933 (bytes 473600-478208) hold ASCII text
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 1078-1094 (bytes 551936-560640) outside the filesystem hold data, not code (opcode density 0.020, entropy 5.37)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 1221-1234 (bytes 625152-632320) outside the filesystem hold data, not code (opcode density 0.037, entropy 5.29)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 1353-1362 (bytes 692736-697856) outside the filesystem hold data, not code (opcode density 0.018, entropy 5.10)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 1452-1458 (bytes 743424-747008) outside the filesystem hold data, not code (opcode density 0.017, entropy 4.58)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 1463-1516 (bytes 749056-776704) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.18)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 1518-1533 (bytes 777216-785408) outside the filesystem hold data, not code (opcode density 0.030, entropy 5.26)
- r-type (1987)(rainbow arts)/R-Type (1987)(Rainbow Arts).adf: blocks 1650-1656 (bytes 844800-848384) outside the filesystem hold data, not code (opcode density 0.028, entropy 5.49)
- 2 never-loaded region(s), 3584 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 7 packed track region(s), 393728 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### R-Type (1987)(Rainbow Arts).adf:bootblock

- `initialize_boot_and_load_code`: Sets DMACON to disable DMA, allocates memory via the exec library for a loaded program, sets up an IORequest structure with two DoIO calls to read disk tracks into memory at address a fixed address, enables interrupts by writing to INTENA and DMACON, saves all registers, jumps to the loaded code at a fixed address, restores registers, then jumps to a library routine passing the allocated buffer pointer and size.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_data_table_entries`: Loads a pointer from offset 6 of a structure in a1, reads a word from it, and if non-negative calls another routine with parameters from d0 and d2, then copies two bytes from the table into offsets 50 and 31 of a structure in a0, clears the word at offset 52, calls another routine, and branches back to process the next entry.
- `decrement_counter_or_advance_index`: Tests the byte at offset 50 of a structure in a0; if non-zero it decrements that byte and returns.
- `loop_populate_structure_fields`: Loops a number of times read from offset 10 of the structure in a1, calling a routine at each iteration to create an entry in the structure pointed by a0, then copying fields from offsets 6 and 12 of the source structure into offsets 50, 54, 58, and 56 of the destination while incrementing a byte counter by 7 each pass, and calling another routine after each field copy.
- `update_position_and_read_data`: Adds the word at offset 58 of a structure in a0 to the word at offset 10; if the byte at offset 56 is non-zero it decrements it and returns.
- `frag_movea_move_ext_rts`: Short code fragment that copies the memory at a1 (advancing a1) to a2, then copies an indexed entry from a2 to d2, then sign-extends d2, then returns.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_cmpi_bhi_jmp`: Short code fragment that compares the memory at an offset from a0 with 16, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `frag_tst_beq_cmpi_subq_bpl_bsr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a0 with 1, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0 (2 times in a row), then branches if the last result was not negative, then calls another routine, then returns.
- `frag_bsr_movem_add_tst_bpl_sub_bra`: Short code fragment that calls another routine, then copies several registers to or from memory, then adds 11 to d1, then tests the memory at an offset from a0, then branches if the last result was not negative, then subtracts 16 from d0, then jumps to another point in the code.
- `frag_add_jsr_bne_move_rts`: Short code fragment that adds 33 to d0, then calls another routine, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a0, then returns.
- `frag_subq_bmi_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0 (2 times in a row), then branches if the last result was negative, then returns.
- `decrement_counter_and_reset_state`: Stores 10 as a word at offset 52 of the structure in a0, decrements the byte at offset 55, and if still non-negative branches away.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_clr_rts`: Short code fragment that copies 2 to the memory at an offset from a0, then copies 20 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 3 to the memory at an offset from a0, then returns.
- `update_structure_state_flags`: Calls a helper routine, checks if the result is between 55 and 85, and updates structure fields at offsets 30, 32, 34, 42, 52, 54, 55, 56, 59, and 60 if true.
- `frag_moveq_move_sub_bpl_neg_add_rts`: Short code fragment that loads 1 into d2, then copies a fixed memory address to d0, then subtracts the memory at an offset from a0 from d0, then branches if the last result was not negative, then negates d0, then negates d2, then adds 30 to d0, then returns.
- `frag_moveq_move_sub_bpl_neg_rts`: Short code fragment that loads 1 into d2, then copies a fixed memory address to d0, then subtracts 31 from d0, then subtracts the memory at an offset from a0 from d0, then branches if the last result was not negative, then negates d0, then negates d2, then returns.
- `set_structure_state_flags_2`: Calls another routine that returns a value in d0, then compares it against bounds 60 and 80.
- `set_structure_state_flags`: Stores 2 as a word at offset 50 of a structure in a0; if d2 is negative it overwrites that word with 65534, clears the byte at offset 54 to zero, selects one of two addresses based on whether the word at offset 50 is negative, stores the chosen address at offset 42, and sets the byte at offset 34 to 255.
- `calculate_offsets_and_finalize`: Copies a0 to a4, reads words from offsets 10 of the structure, calls another routine with adjusted coordinates, then calls two subroutines whose results are shifted right by 3 and combined via arithmetic with constants 15, 16, 10, and 19; negative results are clamped to zero and stored at offsets 50 and 52.
- `update_position_from_tables`: Loads three table base addresses into a3, a1, and a2, then reads three words from offsets 50, 52, and 54 of the structure in a0 into d0 through d2.
- `fetch_indexed_value_and_test`: Reads a signed byte from a table indexed by d0 using base a2, sign-extends it into d3; if d2 is negative it adds 9 to d3 and stores the result as a word at offset 30 of a structure in a0.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a4, then jumps to another point in the code.
- `compute_sprite_row_offset`: Computes a row offset by subtracting d2 from 19 and then subtracting a value derived from a global word at address 238 (subtracted by 48, shifted right by 4).
- `advance_sprite_animation_frame_2`: Adds 8 to d6 and 3 to d7, then conditionally adds another 8 to d6 if the sum is negative.
- `clear_fields_and_call_routines`: Clears two words at offsets -2 and 0 of the structure in a0, then saves registers d0-d2 and a0-a2 on the stack.
- `frag_move_and_bne_beq_ori_subi_rts`: Short code fragment that copies d1 to d6, then masks d6 with 3840, then branches if the last result was not zero, then copies d1 to d6, then masks d6 with 240, then branches if the last result was zero, then merges 3840 into the memory at an offset from a0, then subtracts 16 from the memory at an offset from a0, then returns.
- `frag_subi_rts`: Short code fragment that subtracts 256 from the memory at an offset from a0, then returns.
- `mask_value_and_compute_offsets`: Masks d1 with 61455, ORs the result with 2720, and stores it as a word at offset -2 of a structure in a0.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_tst_beq_cmpi_subq_bmi_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a0 with 1, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then returns.
- `conditionally_update_position_from`: Loads a word from offset 12 of the structure in a0 into d1, tests the sign of the word at offset 52, and compares d1 with the word at offset 54; if the value at offset 52 is negative it branches away, and if d1 exceeds the value at offset 54 it also branches away.
- `frag_cmp_blt_bra`: Short code fragment that compares d1 with the memory at an offset from a0, then branches if the comparison was less, then jumps to another point in the code.
- `frag_move_tst_bmi_cmp_bgt_add_bra`: Short code fragment that copies the memory at an offset from a0 to d1, then tests the memory at an offset from a0, then branches if the last result was negative, then compares d1 with the memory at an offset from a0, then branches if the comparison was greater, then copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmp_blt_bra_2`: Short code fragment that compares d1 with the memory at an offset from a0, then branches if the comparison was less, then jumps to another point in the code.
- `frag_move_moveq_jsr_clr_rts`: Short code fragment that copies 2 to the memory at an offset from a0, then loads 25 into d0, then calls another routine, then copies d0 to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `spawn_enemy_with_scroll_check`: Decrements a countdown byte at offset 56 of the structure in a0; if it reaches zero, spawns an enemy by calling a random-number routine, initializes its position and velocity fields, assigns sprite graphics pointers, sets its behavior handler, and calls a spawn routine.
- `compute_scroll_position_bounds`: Reads a global variable at absolute address 240 into d0, subtracts 15 to form a lower bound, adds 20 for an upper bound, and compares against the word at offset 12 of the structure in a0.
- `frag_bsr_tst_bpl_neg_add_move_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not negative, then negates d2, then adds the memory at an offset from a0 to d2, then copies d2 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_sprite_scroll_position`: Clears a flag at offset 57 of the structure in a0, computes a clamped scroll position via a table lookup routine called with index 59, stores it at offset 54, and derives a direction or speed value stored at offsets 52 and 32 based on comparisons against constants 178 and 290.
- `frag_bsr_move_bpl_rts`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then branches if the last result was not negative, then copies 2 to the memory at an offset from a0, then returns.
- `frag_moveq_jsr_asl_addq_rts`: Short code fragment that loads 1 into d0, then calls another routine, then shifts d0 left by 1, then adds 1 to d0, then shifts d0 left by 1, then returns.
- `frag_subq_bpl_st_tst_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then sets the memory at an offset from a0 to all ones, then tests the memory at an offset from a0, then branches if the last result was not negative, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_subq_tst_bpl_jmp`: Short code fragment that subtracts 8 from the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not negative, then jumps to another point in the code.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `update_projectile_state_machine`: Updates an entity state machine at offset 52 in the structure pointed to by a0, dispatching on states zero, one, and two.
- `initialize_entity_spawn_state`: Stores 1 as a byte at offset 52, clears the word at offset 54, stores 35 as a word at offset 56, and writes a long constant to offset 42 of the structure in a0.
- `decrement_counter_and_spawn_or_reset`: Decrements the word at offset 10 of the structure in a0, loads it and the word at offset 12 into d0 and d1 with offsets added (8 and 26), calls a routine via pointer at d6; if the call returns zero, increments the word at offset 12 by 4 and returns, otherwise clears fields at offsets 52, 32, and 30, sets a 32-bit value at offset 42, and replaces that value with another constant if the word at offset 50 is negative.
- `spawn_objects_from_table`: Reads a stride value from offset 8 of the input structure and iterates over a table pointed to by offset 10, stopping when a signed word is negative.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_subq_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then returns.
- `validate_coordinates_and_jump`: Decrements the word at offset 10 of the structure in a0, loads it and the word at offset 12 into d0 and d1, then checks that d0 is between 16 and 368 inclusive and d1 is at least 16; if all bounds checks pass and d1 is below 224, it jumps to another routine via an absolute address.
- `frag_move_cmp_bhi_moveq_bcs_bra`: Short code fragment that copies the memory at an offset from a0 to d4, then compares d4 with a fixed memory address, then branches if the comparison was higher (unsigned), then loads 10 into d7, then compares d1 with 136, then branches if the carry flag is set, then copies 224 to d7, then loads 4 into d6, then jumps to another point in the code.
- `update_scroll_direction_and_offset`: Decrements a word counter at offset 56 of the structure in a0 and, when it goes negative, compares two position values against global screen-bound words to set direction bytes at offsets 54 and 55 and store a pointer from one of two table addresses into offset 42.
- `add_offset_call_and_adjust_position`: Adds 32 to d1 and 8 to d0, calls a routine via pointer at d6; if the result is zero it adds d6 to the word at offset 12 of the structure in a0, then restores registers from the stack, increments d1 by 8, loads and sign-extends the byte at offset 54 into d4, and subtracts 2 from d0 if that value was negative.
- `frag_add_jsr_bne_rts`: Short code fragment that adds 34 to d0, then calls another routine, then branches if the last result was not zero, then adds d4 to the memory at an offset from a0, then returns.
- `initialize_boss_segments`: Stores two global values, then loops eleven times calling a routine via a jump table entry, initializing fields at offsets 34 through 56 of the structure in a0 with decreasing size and increasing position.
- `frag_tst_bpl_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was not negative, then jumps to another point in the code.
- `frag_tst_bmi_move_sub_bpl_neg_cmp_bcs_c`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then copies a fixed memory address to d0, then subtracts a fixed memory address from d0, then branches if the last result was not negative, then negates d0, then compares d0 with 70, then branches if the carry flag is set, then clears the memory at an offset from a0, then jumps to another point in the code.
- `update_boss_position_and_phase_2`: If the word at offset 46 of the structure in a0 is zero, loads a pseudo-random value via a function pointer call, adds 25 to it, and stores the result into offsets 46 and 48.
- `read_frame_index_and_check_marker`: Loads a base table address into a1, derives a second pointer at offset 127 from it, reads a word index from offset 50 of the structure in a0, and fetches bytes from both tables at that index.
- `update_boss_position_and_phase`: Increments a counter at offset 50, stores computed position values into offsets 10 and 12 of the structure in a0, then decrements a timer at offset 56; when it expires, calls two subroutines to reset boss state fields (offsets 4, 5, 6, 30, 32, 34, 46) and allocate memory.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_bsr_tst_bpl_jmp`: Short code fragment that calls another routine, then tests the memory at an offset from a0, then branches if the last result was not negative, then jumps to another point in the code.
- `frag_tst_bmi_subq_cmpi_bne_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a0, then compares the memory at an offset from a0 with 1, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a0, then returns.
- `frag_move_beq_cmp_subq_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then compares d0 with 3, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then returns.
- `frag_movem_add_subq_jsr_bne_tst_bmi_rts`: Short code fragment that copies several registers to or from memory, then adds 34 to d1, then subtracts 6 from d0, then calls another routine, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a0, then subtracts 3 from the memory at an offset from a0, then returns.
- `frag_move_clr_rts_2`: Short code fragment that copies 1 to the memory at an offset from a0, then copies 50 to the memory at an offset from a0, then copies 27 to the memory at an offset from a0, then clears the memory at an offset from a0 (3 times in a row), then returns.
- `frag_move_st_tst_bmi_subq_rts`: Short code fragment that copies an address to the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then tests the memory at an offset from a0, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a0, then subtracts 2 from the memory at an offset from a0, then returns.
- `frag_move_rts`: Short code fragment that copies 2 to the memory at an offset from a0, then copies 50 to the memory at an offset from a0, then copies 65 to the memory at an offset from a0, then returns.
- `frag_tst_bmi_subq_addq_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then returns.
- `frag_move_rts_2`: Short code fragment that copies 3 to the memory at an offset from a0, then copies 20 to the memory at an offset from a0, then copies 40 to the memory at an offset from a0, then returns.
- `frag_movem_add_jsr_bne_addq_rts`: Short code fragment that copies several registers to or from memory, then adds 44 to d1, then adds 22 to d0, then calls another routine, then branches if the last result was not zero, then adds 2 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then returns.
- `frag_move_clr_rts_3`: Short code fragment that copies 4 to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then clears the memory at an offset from a0 (3 times in a row), then returns.
- `decrement_timer_check_spawn`: Calls another routine, decrements a byte at offset 60 of the structure in a0 if nonzero, then checks whether the value at offset 12 plus 8 is within 18 of a global variable and offset 60 is zero; if so it calls two routines via jump vectors, sets byte 33 to 1 and clears byte 34, then resets offset 60 to 18.
- `frag_subq_bmi_rts_2`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then returns.
- `spawn_projectiles_with_loop`: Stores 115 at offset 61 of the structure in a0, then loops four times calling two subroutines each iteration, writing values from a table to offset 30 and constants 22 and 5 to offsets 54 and 52 respectively.
- `update_entity_position_bounds`: Decrements a word counter at offset 52 of the structure in a0, resetting it to 5 when negative and then decrementing a second counter at offset 54 if nonzero; otherwise it reads two 16-bit coordinates from offsets 10 and 12, calls another routine with them plus 8 added, then applies velocity deltas from a table indexed by the word at offset 30 to compute new positions.
- `frag_move_rts_3`: Short code fragment that copies d1 to the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then returns.
- `frag_move_clr_rts_4`: Short code fragment that copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_clr_rts_5`: Short code fragment that copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (6 times in a row), then copies 1250 to a fixed memory address, then returns.
- `process_global_table_sequences`: Compares a word at offset 246 of a global structure to 3390 and returns if below; otherwise it runs two sequential loops that each iterate up to 13 times, calling another routine to copy data from one of two pointer tables (at offsets 460 and 404) into memory regions at fixed addresses, resetting index and counter bytes between groups.
- `frag_move_adda_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1, then adds a fixed memory address to a1, then copies the memory at a0 to the memory at a1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `update_audio_channel_frequency`: Compares a value in d0 against one in d1 and checks whether their difference wraps around a stored period at offset 192 of the structure in a5.
- `copy_eight_words_then_recurse`: Decrements a countdown word and returns while it is nonzero; otherwise it stores a self-reference in that word, copies eight words from a table at an offset of 448 through 462 into eight fixed global variables, and then re-invokes itself.
- `iterate_eight_sprite_entries`: Tests a word at offset 46 of the structure in a6 and exits if zero.
- `reset_fragment_state_resolve_pointers`: Clears eight 32-bit fields at offsets 104 through 132 and sets eight 16-bit fields at offsets 74 through 102 to -1 in the structure pointed to by a5, then indexes into a table at offset 2048 of the base in a4 using a masked index from offset 4 of the a5 structure.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_clr_movem_rts`: Short code fragment that clears the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addi_bra`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a5, then copies the memory at an offset from a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `iterate_sprite_frame_data`: Checks a type byte at offset 72 of the structure in a0 and branches on its value, then loops over frames indexed by a word counter at offset 104.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `advance_counter_with_wrap`: Reads the word at offset 4 of the structure in a5 and compares it to the word at offset 2; if they are equal it resets offset 4 to the value at offset 0, otherwise it increments offset 4 by one.
- `decrement_delay_and_load_frame_pointer`: Tests the byte at offset 74 of the structure in a0; if zero it sets that byte to -1, if already -1 it loads a decremented value from offset 41 of a6 into offset 74 and copies the word at offset 42 of a6 into offset 104 of a0.
- `resolve_frame_table_pointer_by_type`: Reads a byte from offset 41 of a6, masks it with 127, and stores the result into offset 72 of the structure in a0.
- `frag_move_rts_4`: Short code fragment that copies 255 to the memory at an offset from a0, then returns.
- `frag_bset_ori`: Short code fragment that sets bit d1 of the memory just below a2 (moving a2 down), then merges 10 into d0, then merges 70 into d0, then merges 112 into d0, then merges 122 into d0, then merges 130 into d0.
- `write_four_audio_channel_values`: Loads two data table pointers from PC-relative offsets into a6 and a5, sets a4 to the audio hardware register base in chip memory, then calls another routine four times in sequence, advancing the source pointer by 4 bytes and the destination pointer by 16 bytes between each call.
- `frag_tst_beq_bpl_bsr_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then branches if the last result was not negative, then calls another routine (4 times in a row), then returns.
- `advance_sprite_animation_frame`: Tests a word at offset 2 of the structure in a5; if positive it resets offsets 64, 66, 2 and 98 to zero or -1.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_move_clr_bra`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address, then clears the memory at an offset from a5 (3 times in a row), then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_andi_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with an address, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `decrement_delay_and_advance_frame_index`: Tests the byte at offset 98 of the structure in a5; if zero it sets that byte to -1, if already -1 it loads a decremented value from offset 41 of a6 into offset 98 and copies the word at offset 42 of a6 into offset 64 of a5.
- `initialize_frame_state_and_clear_counters`: Reads a byte from offset 41 of a6, masks it to 8 bits, uses it as an index scaled by 4 into the pointer at offset 0 of a6, then reads a longword at offset 1536 from that resolved address and adds the base to store a frame-table pointer at offset 48 of a5.
- `compute_horizontal_position_offset`: Adds a byte at offset 17 of the structure in a5 to a byte at offset 41 of the structure in a6, masks to 8 bits, doubles it for a word index into a lookup table, adds a sign-extended word from offset 34 and a word from offset 42 of the a6 structure.
- `compute_position_from_direction_table`: Reads a byte at offset 41 of the structure in a6, masks and doubles it as an index into a word lookup table, adds a word from offset 42 of the same structure, and stores the result at offset 160 of the structure in a5.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `set_oscillation_direction_parameters`: Reads a byte at offset 41 of the structure in a6, masks off bit 0 and stores it at offset 146 of the structure in a5, then shifts right by one and stores the halved value at offset 147.
- `frag_move_asl_add_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then shifts d0 left by 1, then adds the memory at an offset from a5 to d0, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a4, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a4, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_vertical_position_multiplier`: Reads a word at offset 32 of the structure in a5, doubles it then adds the original value to get triple that amount, adds a word from offset 42 of the structure in a6, and stores the result as a word at offset 8 of the structure in a4 and as a byte at offset 96 of the structure in a5.
- `frag_move_bra_7`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (4 times in a row), then jumps to another point in the code.
- `frag_move_ext_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then sign-extends d0, then copies the memory at an offset from a5 to d1, then adds d0 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a5 to d1, then adds d0 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5 (3 times in a row), then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a5, then returns.
- `update_oscillation_position_counter`: If a flag at offset 146 is nonzero, adds a signed byte from offset 128 to an accumulator at offset 144 and stores the result.
- `update_wrapping_position_counter`: Decrements a byte at offset 131 of the structure in a5; when it reaches zero, reloads it from the byte at offset 130.
- `decrement_countdown_and_adjust_position`: If a flag at offset 112 is nonzero, decrements a countdown byte at offset 113 and returns if still positive.
- `initialize_sprite_entry_fields`: Saves all registers, then selects one of eight entries by shifting bits from d0 and adding to a base pointer.
- `frag_movem_lea_andi_asl_adda_move_clr_r`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then masks d0 with 3, then shifts d0 left by 2, then adds d0 to a5, then copies the memory at an offset from a5 to a fixed memory address, then clears the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `frag_move_lea_movea_rts_3`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then copies d0 to the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `copy_table_entries_and_set_flags`: Calls two other routines, copies four table entries selected by a masked index into global words, clears two words in memory, sets a bit in a global variable and writes an all-ones value to a word.
- `reset_audio_channels`: Clears four word-sized values at specific offsets in a table, sets a value to fifteen at a global address, and clears four word-sized values at offsets two, six, ten, and fourteen of a table.
- `frag_move_lea_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then copies d0 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6, then copies 1 to the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `store_and_update_globals`: Saves registers a0 and a6, copies a global variable's value to two different memory locations (one via a pointer loaded from a table entry, one directly), then overwrites that global variable with a new constant address value before restoring registers and returning.
- `frag_move_lea_movea_rts_2`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to a fixed memory address, then copies the top of the stack to a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `switch_audio_playback_mode`: Switches between audio playback modes by selecting one of several data tables via pointer globals, writing DMACON to zero or fifteen to toggle DMA channels, clearing audio state variables, and setting a self-modifying code operand word to either 33283 or 33295 before calling two sub-routines to apply the new configuration.
- `frag_moveq_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then loads 0 into d2, then loads 0 into d3, then loads 0 into d4, then returns.
- `frag_bsr_lea_cmpi_bne_move_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then compares the memory at a0 with 0, then branches if the last result was not zero, then copies 1 to the memory at a0, then copies a location in the code to d0, then copies d0 to a fixed memory address, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (and.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_audio_channel_parameters`: Loops over audio channels, computing period and volume values from lookup tables using a multiplier of 98, writing results into the custom chip audio registers and a global state structure.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a1, then jumps to another point in the code.
- `update_audio_parameters`: Loops over a channel list, computing period and volume values from lookup tables using a multiplier of 98, writing results into a global structure at chip memory address a fixed address, then updates the DMA control register.
- `push_registers_onto_stack`: Repeatedly pushes pairs of registers (a6 as a long then d0 as a word, then a4 similarly) onto the system stack and copies values between registers d4 and d5, without any branch or return instruction in the listed code.

### R-Type (1987)(Rainbow Arts).adf bytes 22528-24576 (code never loaded by a reference run)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### R-Type (1987)(Rainbow Arts).adf bytes 157696-174592 (code never loaded by a reference run)

- `initialize_game_state_and_display`: Stores initial values into global variables and hardware registers, copies data from fixed memory regions into display and sprite tables via repeated pointer-based copy routines, clears multiple zeroed fields across a structure in a6 at offsets 128 through 156, initializes scroll offset globals, configures CIA timer control registers, and enters an infinite loop waiting on a flag byte.
- `frag_btst_beq_move`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then copies 868 to a fixed memory address.
- `dispatch_frame_update_tasks`: Tests two global flags to select one of three initialization paths, then calls several subroutines and an indirect function pointer from a global address.
- `initialize_boss_and_display`: Checks two global flag bytes; if the first is zero it sets it, stores timer values of 2 and 118 into display registers, clears a byte, calls a sprite-allocation routine, then if the second flag is also zero sets it, configures a structure with pointers at offsets 6, 18, and 42 and a word value of 45 at offset 50, calls an insertion routine, and sets display registers to values 117, 16, and 25600.
- `frag_bsr_clr_move_rts`: Short code fragment that calls another routine (2 times in a row), then clears a fixed memory address (4 times in a row), then copies 10736 to a fixed memory address, then returns.
- `reset_system_state`: Searches a table via a pointer for an entry whose first word exceeds a global threshold, stores the entry's second longword and another global pointer into state variables, clears multiple globals, sets a timer to 844 and a byte to 14, calls a routine via a function pointer, then clears additional bytes, sets a flag byte to 255, and sets a byte to 1.
- `process_data_table_entries_2`: Checks if a global pointer is nonzero, then loops reading three-word structures from it: the first word serves as an index (exiting if negative), the second word is multiplied by a global multiplier and added to the index, and the third word is written into a destination table at that computed offset; the loop advances through the source list until a negative index is found.
- `decrement_counters_update_pointer`: Decrements two global byte counters; when each wraps negative, it resets the first to 2 and calls a subroutine with a loaded pointer, then sets a flag bit and stores a function pointer into a global variable based on a condition check.
- `handle_boss_defeat_sequence`: Checks a global flag; if set, clears several status bytes, resets a stack-frame word to 15, calls three subroutines, spawns an entity via a sorted-list insert with type 20 and state 3, then sets countdown timers to 30 and 15.
- `update_countdown_timer_state`: Checks a global flag byte; if set it decrements a sub-counter, resets it to 2 on underflow, then decrements a main counter initialized to 36 and calls another routine when that reaches zero.
- `initialize_level_and_display_text`: First checks whether a vertical position computed from two global word values falls within a data table by testing bit 7 at the indexed address, returning zero if out of range.
- `frag_moveq_lea_clr_addq_dbra_rts`: Short code fragment that loads 14 into d0, then loads the address of a fixed memory address into a0, then clears the memory at a0, then adds 4 to a0, then loops back while counting down d0, then returns.
- `compare_nibbles_and_increment_counters`: Loops 15 times over a global array of words, comparing each word against successive words from the pointer in a0 two nibbles at a time; whenever the value from a0 has a larger low nibble than the array entry, it adds a power-of-16 weight to that entry, then shifts both values right by 4 bits for the next comparison.
- `subtract_nibble_masks_from_counters`: Loops 15 times over words in a global array starting at an absolute address, examining each word two nibbles at a time; if any nibble is nonzero it ORs in a corresponding power-of-16 weight to build a mask, then subtracts that accumulated mask from the original word value.
- `format_score_digits_for_display`: Fills an eight-byte buffer at a fixed address with spaces, then searches a table of long-word thresholds to find the appropriate entry for a global 32-bit score value.
- `adjust_bcd_counter_values`: If a global byte is zero, stores d0 into a global word, then uses four abcd instructions with interrupts disabled to add each of the four bytes of d0 (most significant first) to two separate groups of four-byte BCD counters in memory at addresses starting from two different absolute locations.
- `process_input_queue_entry`: Reads a longword from a global variable and compares it to another global; if they differ, stores the new value, calls a routine with a fixed address in a0, then reads a pointer from a third global and fetches a longword through it.
- `copy_pattern_data_selectively`: Saves registers d0 through d4, shifts d0 left by 8 bits, then loops 6 times rotating the value and accumulating a 4-bit index; if that index is zero on the final iteration it sets a flag, otherwise the flag stays set once triggered.
- `clear_and_copy_sprite_table`: Clears bytes at offsets 0, 600, and 1200 for each of five entries across four rows in a table at a fixed address, then if a global variable is non-negative, copies three bytes from a source table into those same offsets for each entry.
- `initialize_linked_list_and_clear_tables`: Clears a global long variable, stores a base address into another global, builds a linked list of 40 nodes spaced 62 bytes apart by storing the next node address in each, then clears 13 words at one table and 15 words at stride 14 in two other tables.
- `frag_movea_lea_moveq_move_adda_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then loads 25 into d7, then copies a0 to the memory at a1 (advancing a1), then adds a fixed memory address to a0, then loops back while counting down d7, then returns.
- `set_display_and_clear_bitmaps`: Writes to custom chip registers for display positioning and color selection, configures CIA data direction and interrupt control registers, copies 16 color palette words from a table into the hardware, then fills two large memory areas with incrementing long values at stride 208.
- `frag_lea_clr_cmpa_bcs_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with an address, then branches if the carry flag is set, then returns.
- `initialize_scroll_offset_table`: Reads a global long value and stores it plus derived offsets (plus 2, minus 2, negated, negated plus 2, negated plus 4) into eight fields of a structure at a fixed address, then calls another routine to copy data and fills a table with the negated value using indices from a word array.
- `frag_move_bmi_bra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then branches if the last result was negative, then copies d0 to an indexed entry from a0, then jumps to another point in the code, then returns.
- `initialize_ciaa_and_read_timer`: Writes 16384 to offset 154 of the structure in a6, sets CIAA control register B to 8, clears three time-of-day bytes and two timer bytes at offsets 1536 and 1792 from a5 (CIAA base), calls another routine twice with different control register values (8 then 25), reads the high and low timer bytes, writes 49152 to offset 154 of a6, and compares the combined 16-bit timer value against 52445, branching if higher.
- `handle_keyboard_interrupt`: Checks a flag byte at offset 2048 from a5 for stability and tests a sign bit at offset 1792, then reads the CIAA interrupt control register, masks it, and based on the result sets or clears a global byte, toggles another global byte, or clears a word and loops 56 times before restoring registers.
- `compute_vertical_position_multiplier_2`: Doubles a global 32-bit variable; if the result is negative or zero, reads the vertical beam position from the Amiga custom chip's vertical beam position register twice to form a 32-bit value, XORs it with the doubled variable, and stores the result back into the global.
- `update_indexed_buffers`: Checks if a global byte at address 248 is non-zero, then calls another routine twice to add returned words to two different global variables, decrements a counter, and if that counter goes negative calls another routine twice more to load a value from a table entry and advances the table pointer by 6 bytes if a field is non-negative.
- `frag_clr_subq_bpl_move_ext_rts`: Short code fragment that clears d0, then subtracts 1 from the memory at a0, then branches if the last result was not negative, then copies the memory at an offset from a0 to the memory at a0, then copies the memory at an offset from a0 to d0, then sign-extends d0, then returns.
- `frag_move_tst_bpl_neg_rts`: Short code fragment that copies an indexed entry from a2 to the memory at an offset from a0, then tests d0, then branches if the last result was not negative, then negates d0, then copies an indexed entry from a2 to the memory at an offset from a0, then returns.
- `subtract_table_values`: If a global byte at address 248 is non-zero, saves d3, checks two flag bytes; if each flag is zero it reads a byte from the adjacent address, sign-extends it to a word, and subtracts it from d0 or d1 respectively before restoring d3 and returning.
- `build_display_list_from_map`: Initializes fields in the structure pointed to by a6 with constants, computes two global values from nibbles of other globals, then iterates over a 12-by-19 grid reading word entries from a map table; for each entry with bit 14 set it calls a function via a pointer table, calls another routine to compute an address, and stores source pointers and a control word into the structure at offsets 80, 84, and 88.
- `execute_callback_from_list`: Loads a pointer from a global variable into a1, checks if a global byte equals 2; if so increments a counter and compares it against a word at the start of the structure in a1, and if the counter is not below that value reads a long from offset 14 (defaulting to a fixed address if negative), calls the routine at offset 32 of that structure via a pointer, then advances the global pointer by 18 bytes.
- `clear_structure_fields`: Calls another routine, then clears several 16-bit and 8-bit fields at specific offsets within a structure pointed to by a0, sets a byte at offset 34 to all-ones, stores d2 into offset 36, d0 into offset 10, and d1 into offset 12 of that structure.
- `copy_structure_fields_and_adjust`: Calls another routine, then copies a longword from offset 28 of the structure in a2 to offset 6 of the structure in a0, a longword from offset 20 to offset 42, stores a2 into offset 18, and copies a word from offset 10 to offset 46.
- `iterate_pointer_linked_list`: Loads a long from a global address into d7 and stores that same address into another global variable.
- `update_entity_state_and_position_2`: Tests the state byte at offset 5 of the structure in a0; if positive, clears fields at offsets 30, 32, 46 and sets offsets 5 and 34 to -1, then selects an entry from a table at offset 18714 using the low two bits of byte 33, stores the new type byte back into offset 33, copies a pointer from the table entry into offset 18 and a value from offset 20 of that entry into offset 42.
- `update_entity_state_and_position`: Decrements a byte at offset 32 of a structure, and if it reaches zero, updates several 16-bit values from a table and calculates a new position.
- `frag_ror_move_and_lsl_rts`: Short code fragment that rotates d0 right by 4, then copies d0 to d4, then masks d4 with 61440, then masks d0 with 4095, then shifts d0 left by 1, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_move_beq_movea_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at a0 to d0, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then returns.
- `frag_clr_movea_move_rts_addq_bsr_bra`: Short code fragment that clears the memory at an offset from a0, then copies a fixed memory address to a1, then copies the memory at a0 to the memory at a1, then copies a fixed memory address to the memory at a0, then copies a0 to a fixed memory address, then copies a1 to a0, then returns, then adds 4 to a7, then calls another routine, then jumps to another point in the code.
- `insert_into_sorted_list`: Inserts a node pointed to by a0 into a linked list headed by a global variable, ordered by the byte at offset 4 of each node.
- `decrement_timer_and_spawn_entry`: Reads a word at offset 46 of the structure in a0; if nonzero, decrements the word at offset 48 and reloads it from offset 46 when negative.
- `process_object_position_table_entries`: Sets two words at offsets 96 and 102 of the structure in a6 to 48, then loops 15 times over a table at 19002 with 14-byte stride.
- `calculate_scaled_index`: Computes the absolute differences between d1 and d3 and between d0 and d2, then divides the scaled horizontal difference (shifted left 9) by the vertical difference.
- `adjust_value_with_clamp`: Subtracts d1 from d0 and checks whether the signed difference is within the range -8 to +8.
- `check_entity_and_run_subroutines`: Tests a global byte and returns if zero or if the byte at offset 5 of the structure in a0 is nonzero.
- `process_list_elements_with_bounds_checks`: Iterates downward from index 13 through a table of 14 two-byte entries starting at a global address, skipping entries whose first word is zero.
- `frag_move_btst_beq_movem_bsr_rts`: Short code fragment that copies a fixed memory address to d7, then tests bit 0 of d7, then branches if the last result was zero, then copies several registers to or from memory, then calls another routine, then tests bit 1 of d7, then branches if the last result was zero, then copies several registers to or from memory, then calls another routine, then returns.
- `check_entity_collision_and_score`: Increments a 16-bit counter at offset 38 of an entity structure, then compares it against a threshold at offset 36 to determine whether a collision has occurred.
- `check_bounds_range`: Computes the absolute difference between d0 and d3 and compares it against a threshold in a3, then computes the absolute difference between d1 and d4 and compares it against a threshold in a4.
- `update_entity_x_position`: Adds a 16-bit delta from d0 to the word at offset 38 of the entity structure in a0, then checks whether the updated value has passed the threshold stored as a signed word at offset 36.
- `update_entity_state_flags`: Reads global words, calls a bounds-check routine twice with different coordinate sets, and if the second call succeeds tests bit 3 at offset 35 of the structure in a0.
- `process_entity_table_entries`: Loops 8 times over a table of word entries starting at a fixed address, reading each entry's first word and skipping it if zero.
- `check_collision_and_update_position`: Tests a global byte at 16903; if nonzero it loads two words from a global address, adds offsets 18 and 6 respectively, calls another routine to check overlap, and if the result is zero sets a flag byte at 16904 to all ones.
- `handle_boss_phase_transition`: Checks a global flag and the fire button in CIAA_PRA, then either advances a phase counter with each frame or resets it when the button is pressed, calling helper routines to clear counters, copy level data, and spawn boss wave entities.
- `clear_counters_and_initialize_indices`: Clears two global words at offsets 19312 and 19314, then zeroes registers d0, d1, and d2 before branching to a shared code path that initializes multiple global variables across a table of 8 entries spaced 40 bytes apart.
- `copy_level_data_from_table`: Loops up to four times, comparing a low byte of d0 against a word in a source table at address 19618; when the value is not below it, copies words from the source table into a destination structure at 19344 and several global variables, then branches to another routine with d0 set to 1.
- `update_moving_object_positions`: Sets two words at offsets 96 and 102 of the structure in a6 to 48, then loops 10 times over entries starting at 19336 with stride minus 2.
- `store_calculated_data`: Adds values from two global variables to d0 and d3, calls another routine to transform the result, looks up a value from a table indexed by the transformed d3, adds it to d0 and a global offset, then calls a second routine.
- `spawn_and_update_enemy_wave`: Reads a wave counter from a global variable and, if nonzero, iterates over enemy formation slots advancing by 14 pixels each time, calling a spawn routine for each slot position and checking each spawned entity's status byte to clear or flag it based on bits 4, 6, and 7.
- `update_enemy_formations`: Updates multiple enemy formation groups by iterating through arrays of entity structures, calling a collision-check routine for each active entity against the player position, applying per-entity movement offsets from lookup tables indexed by a type field, and handling screen-edge wrapping or destruction with explosion effects when entities are hit.
- `validate_coordinate_range`: Checks whether d0 is between 38 and 368 inclusive and d1 is between 16 and 224 inclusive.
- `spawn_boss_wave_entities`: Reads a global mode byte and a direction byte, then based on the mode either spawns multiple entities into a table at offset 4B80h with varying velocity parameters via a shared spawner routine, or initializes three entity slots at offset 4DBAh with position data read from a global coordinate pair, setting type constants of 75 and directional offsets depending on whether the direction byte is positive or negative.
- `initialize_entity_structure_fields`: Checks whether the word at offset 0 of the structure in a0 is zero; if so, stores d0 and d1 into offsets 14 and 28, clears offsets 42, 56, and 70, sets offset 84 to decimal 20 and offset 98 to decimal 4, then returns.
- `handle_interrupt_and_initialize_table`: Contains three code paths.
- `process_joystick_axis_movement`: Reads the joystick port data register, extracts horizontal and vertical direction bits via shift-and-XOR edge detection, and adjusts two global position values (clamped to 150 and 220 for one axis, 48 and 220 for the other) by a speed value from another global variable.
- `frag_cmpi_bhi_beq_move_bra_clr`: Short code fragment that compares a fixed memory address with 8, then branches if the comparison was higher (unsigned), then branches if the last result was zero, then copies 1 to a fixed memory address, then jumps to another point in the code, then copies 255 to a fixed memory address, then jumps to another point in the code, then clears a fixed memory address.
- `update_scroll_position_and_state`: Adds a byte at global address 20719 to a byte at 20720, clamps the result to 0 or 16, then derives an index by shifting right by 2 and reads two bytes from a table at 20744 into global words.
- `handle_countdown_and_joystick_input`: Decrements a byte at a global variable; if it goes negative, resets it to 4 and jumps through a pointer in a0.
- `initialize_scroll_parameters`: Stores the chip RAM address into two global variables, clears several global words, sets scroll boundary values to 30 and 270, initializes counters to 1, then loops twice over a table at a global address writing boundary values of 30 and 270 at offsets 6 and 18 while clearing offsets 0 and 12 of each entry.
- `process_table_updates_from_flags`: Reads a global byte into d7 and shifts it right by one.
- `update_list_elements_in_table`: Calls a bounds-check routine using a word from the pointer in a1, stores the result back, then writes two values derived from global words into a table at a0 indexed by the doubled result.
- `handle_interrupt_object_data`: Returns immediately if d0 is less than 3; otherwise sets a hardware register at custom chip offset 156 to 16, calls two subroutines, then copies data from several source tables into destination buffers using multiple calls.
- `pack_and_store_word`: Combines bits from d0, d1, and the sum of d1 and d2 into a 32-bit value by shifting and testing carry flags.
- `frag_moveq_movea_move_dbra_adda_addq_rt`: Short code fragment that loads 1 into d1, then copies a0 to a2, then copies d3 to d2, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d2, then adds 168 to a2, then copies a2 to a0, then adds 4 to a1, then loops back while counting down d1, then returns.
- `decrement_and_reset_counters`: Decrements a word at a global variable; if a byte at another global is nonzero and the decremented word is negative, calls another routine.
- `compute_sprite_pattern_offsets`: Copies a global word to another global, then reads a longword from a table at offset a fixed address indexed by a global counter shifted left by two.
- `frag_move_swap_add_addq_dbra_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at a0, then swaps the halves of d0, then adds d2 to d0, then adds 8 to a0, then loops back while counting down d1, then returns.
- `update_level_scroll_and_autoscroll`: Checks whether the current level identifier has changed; if so it loads per-level scroll offsets, boundary values, and autoscroll parameters from lookup tables.
- `check_object_flags_and_clear`: Tests bit 7 of the byte at a3; if set, it sets bit 5 and then tests bit 4.
- `update_scroll_and_camera_state`: Calls a helper routine and conditionally loads a pointer value into a global long at offset 5164.
- `adjust_horizontal_scroll_position`: Computes the difference between d0 and a global word at 20840, negating both if the result is negative; if the absolute difference exceeds 4, adds a step value of plus or minus 2 to the global.
- `adjust_scroll_by_difference`: Computes the difference between two global words.
- `check_flag_and_joystick_bit`: Stores the constant 65280 into a word at offset 52 of the structure in a6, then reads a word from offset 22 and tests bit 14 of that value.
- `process_entity_state_machine`: Reads words at offsets 10 and 12 of the structure in a0 as position coordinates, calls a placement routine with those values and a type byte from offset 50, then sets bits 3 and 2 in the flags byte at offset 35 and jumps through a vector.
- `frag_tst_bpl_add_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not negative, then adds 65532 to d0, then returns, then adds 29 to d0, then returns.
- `adjust_position_and_set_pointer`: Reads a word at offset 12 of the structure in a0, checks bit 3, and if set adds 16 then subtracts 11 from the masked value before storing it back.
- `frag_clr_rts_3`: Short code fragment that clears a fixed memory address (5 times in a row), then returns.
- `frag_tst_bne_beq_subq_lea_bsr`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0.
- `update_missile_entity_state`: Dispatches through a function pointer stored at offset 0 of the structure in a0, reads position words from offsets 4 and 6, checks whether the entity has gone off-screen by comparing against bounds (horizontal 0 to 368, vertical 0 to 242), and clears the entity and decrements a global counter if so.
- `frag_tst_beq_lea_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `clear_and_decrement_entity_counter`: Tests a longword at the address in a1; if zero it returns immediately.
- `run_state_machine_dispatch_loop`: Stores the stack pointer into a global variable, clears two flag bytes, and optionally calls two initialization subroutines.
- `initialize_entity_table_entries`: Compares a global longword against 1011 (an Amiga hunk type code); if equal, sets a byte at offset 56f5 to -1.
- `execute_callback_and_set_fields`: Calls another routine twice with different parameters, sets three fields in the structure pointed to by a6 (a long at offset 68 and two words at offsets 98 and 100), then loads a global pointer and walks a linked list.
- `init_state_and_check_bit`: Clears several fields in the structure pointed to by a6 (offsets 44, 66, 74, and two words at 102 and 116), computes a pointer by multiplying d0 by 208 and adding it to a global base address loaded from a global variable, stores that pointer at offset 84, writes the constant 496 as a word at offset 64, and stores d1 as a word at offset 88.
- `frag_moveq_lea_move_addq_dbra_rts`: Short code fragment that loads 14 into d0, then loads the address of a fixed memory address into a0, then copies the memory at a1 (advancing a1) to the memory at a0, then adds 4 to a0, then loops back while counting down d0, then returns.
- `frag_lea_clr_cmpa_bcs_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with an address, then branches if the carry flag is set, then returns.
- `insert_sorted_entry_and_render`: Searches a table of ten 12-byte entries starting at a fixed address for the first entry whose value at offset 8 is greater than d0, then shifts subsequent entries down by one slot to insert the new value.
- `render_table_values_as_hex`: Iterates over ten 12-byte entries starting at a fixed address, reading each entry's value at offset 8, rotating it left by 4 bits, and writing five ASCII characters (space or digit) to the buffer at offset 17 of the pointer stored at offset 4 of each entry.
- `copy_sprite_data_to_work_buffers`: Loops 9 times over a table of pointers at 22364, copying 11 entries of sprite descriptor data from two source tables into two destination areas offset within each block.
- `run_text_input_editor_loop`: Copies a block of data, writes byte 97 as an initial character, then enters a delay-and-poll loop waiting for input from another routine.
- `wait_for_fire_button_release`: Tests bit 7 of CIAA_PRA; if the fire button is not pressed it waits in two delay loops of 10240 iterations each, rechecking the button between them, then returns 3.
- `frag_move_bmi_movea_bsr_bra_rts`: Short code fragment that copies the memory at a4 (advancing a4) to d0, then branches if the last result was negative, then copies d0 to a1, then copies the memory at a4 (advancing a4) to a0, then copies 8192 to d1, then calls another routine, then jumps to another point in the code, then returns.
- `wait_for_disk_access_and_clear_buffer`: Tests bit 7 of the CIAA parallel register A; if set or if a global byte is zero, loads a stack pointer from a global and branches to another routine.
- `copy_sprite_data_to_two_buffers`: Searches a null-terminated string at a fixed address for a match with d0, computes an index into a source table at a fixed address by multiplying the offset by 8, then copies one byte from that table and one byte from offset 383 into two destination buffers pointed to by a1 and a1 plus 56576 respectively.
- `execute_conditional_function`: Loads a byte from a global variable, sets that variable to 2, then checks bit 1 of the loaded value.
- `frag_move_moveq_bra_clr`: Short code fragment that copies an address to d2, then loads 62 into d0, then loads 5 into d1, then jumps to another point in the code, then clears a fixed memory address, then copies 15 to the memory at an offset from a6, then clears a fixed memory address, then jumps to another point in the code.
- `copy_block_and_call_entry_point`: Reads a long from a global variable and if nonzero copies 32640 bytes from that address to a fixed buffer using a loop of 32755 iterations.
- `update_signed_byte_and_call`: Checks a global byte; if positive it decrements the value, sets another global byte to 255, clears a third byte, stores negative one into the first global, and calls a function pointer from a fixed address.
- `update_best_match_slot`: Returns immediately if a global byte is nonzero.
- `frag_lea_bsr_addq_adda`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then calls another routine, then adds 8 to a6, then adds 16 to a5.
- `handle_blitter_interrupt_request`: Checks byte at offset 2 of the structure in a6: if negative it loads DMA and interrupt enable registers from offsets 4 and 6, marks the structure done by writing 255 to offset 0, and returns.
- `frag_tst_beq_move_clr_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to a fixed memory address (2 times in a row), then clears the memory at a6, then clears the memory at an offset from a6, then returns, then copies 1 to the memory at an offset from a6, then returns.
- `lookup_or_allocate_table_entry`: Searches an 18-entry table at global address 23492 for a matching pair of 16-bit values in d0 and d1; on a match it loads the entry's pointer field.
- `render_display_in_vertical_loop`: Calls two subroutines to set up parameters, stores a value into a global, then loops a number of times equal to the count returned by the second subroutine.
- `deinterlace_bitmap_data`: Loops up to 10 times scanning a table at a fixed address for pairs of words that are not equal to 17545.
- `frag_move_bra_9`: Short code fragment that copies 67 to d0, then jumps to another point in the code.
- `initialize_display_registers`: Loads a long from a global variable into d7, then writes several fixed constants to offsets within the structure in a6: 17545 to offset 126, 32512 then 38144 to offset 158, a fixed address to offset 32, and 39340 twice to offset 36.
- `toggle_ciab_port_bits`: Saves d0 on the stack, clears bit 7 of the CIAB_PRB register (or sets it in the second path), then ORs immediate value 120 into CIAB_PRB to set bits 3 through 6.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `delay_loop_with_ciab_control`: Saves registers d0 and d1, reads a global variable into d1, and if it is negative calls another routine to reinitialize it.
- `frag_btst_beq_bsr_bra_clr_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine (3 times in a row), then jumps to another point in the code, then clears a fixed memory address, then returns.
- `frag_bset_bclr_nop_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then pauses for one no-operation step (3 times in a row), then sets bit 0 of a fixed memory address, then returns.
- `frag_bclr_nop_bset_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then pauses for one no-operation step (3 times in a row), then sets bit 0 of a fixed memory address, then returns.
- `frag_movem_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies 16384 to d0, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `decompress_run_length_data`: Reads a source pointer from a0 and a destination pointer from a2, then processes compressed data by reading control bytes.
- `frag_lsr_roxl_subq_bne_move_moveq_btst`: Short code fragment that shifts d2 right by 1, then rotates d0 left through the extend flag by 1, then subtracts 1 from d3, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d2, then loads 32 into d3, then tests bit 0 of d0, then returns.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_roxl_subq_bne_move_dbra`: Short code fragment that loads 0 into d0, then shifts d2 right by 1, then rotates d0 left through the extend flag by 1, then subtracts 1 from d3, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d2, then loads 32 into d3, then loops back while counting down d1, then returns.
- `verify_checksum_and_unpack_data`: Calls two setup routines, then loops up to 5 times computing an XOR checksum over 199 longwords at a global buffer starting at address a fixed address and comparing it against a value derived from two longwords at a fixed address masked with a fixed address, shifted left by 1, ORed together, and XORed with a fixed address.
- `fill_buffer_and_checksum_verify`: Tests bit 3 of CIAA_PRA and if set fills a buffer at a fixed address with the value a fixed address over 2999 longwords, writes a header pattern starting with a fixed address followed by four a fixed address longwords at a fixed address, then calls a subroutine 99 times reading from a table at 22364.
- `initialize_floppy_disk_drive`: Loads the Custom chip base address into a6, writes to DMACON at offset 150, ADKCON at offset 158 twice with values 32767 then 38144, DSKSYNC at offset 126, and sets DSKLEN to 16384 with DSKPTH to a fixed address.
- `poll_floppy_with_timeout`: Sets up Custom chip registers including ADKCON at offset 158, DSKLEN at offset 36, INTREQ at offset 156, and DSKPTH at offset 32.
- `frag_move_lsr_bsr_rts`: Short code fragment that copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine, then returns.
- `bit_manipulation_shift`: Performs bitwise operations on a 32-bit value including masking, shifting, and combining bits to produce a modified result that may be stored back to memory.
