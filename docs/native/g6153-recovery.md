# Game 6153 (crystal palace (19xx)(computec verlag)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06153). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906256 top-level bytes in 38 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 348 of 348 named (0 author symbols), 348 of 348 described (151 by rule, 160 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 594 of 594 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 40968 bytes, 211 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6357 of 6357 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 623902 |
| code | 23870 |
| data | 113989 |
| padding | 8815 |
| unused | 135680 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Crystal Palace (19xx)(Computec Verlag).adf:bootblock | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 129 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1014 | 128 |
| Crystal Palace (19xx)(Computec Verlag).adf:game (raw code file, load address unknown) | 1 | 5186 | 211 |

## Cases handled

- crystal palace (19xx)(computec verlag)/Crystal Palace (19xx)(Computec Verlag).adf: file level3gfx (header 33182 bytes, blocks hold 11710): its blocks are judged as raw blocks outside the filesystem
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 129 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 464 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- crystal palace (19xx)(computec verlag)/Crystal Palace (19xx)(Computec Verlag).adf:game: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- crystal palace (19xx)(computec verlag)/Crystal Palace (19xx)(Computec Verlag).adf: blocks 154-163 (bytes 78848-83968) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.49)
- crystal palace (19xx)(computec verlag)/Crystal Palace (19xx)(Computec Verlag).adf: blocks 165-219 (bytes 84480-112640) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.68)
- crystal palace (19xx)(computec verlag)/Crystal Palace (19xx)(Computec Verlag).adf: blocks 229-230 (bytes 117248-118272) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.76)
- crystal palace (19xx)(computec verlag)/Crystal Palace (19xx)(Computec Verlag).adf: blocks 951-951 (bytes 486912-487424) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.63)
- crystal palace (19xx)(computec verlag)/Crystal Palace (19xx)(Computec Verlag).adf: blocks 1749-1749 (bytes 895488-896000) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.98)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Crystal Palace (19xx)(Computec Verlag).adf:bootblock

- `frag_move_clr_movea_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_repeated_bytes_from_buffer`: Reads a count byte from the buffer pointed to by a0, then loops that many times copying individual bytes from the source at a0 to the destination at a1, advancing both pointers each iteration.
- `frag_neg_move_subq_dbra_tst_bne_rts`: Short code fragment that negates d1, then copies the memory at a0 (advancing a0) to d2, then subtracts 1 from d0, then copies d2 to the memory at a1 (advancing a1), then loops back while counting down d1, then tests d0, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_counter_and_shift_memory_blocks`: Tests a global byte flag; if nonzero, decrements a global word timer and returns unless it reaches zero.
- `increment_nibbles_in_indexed_table`: Decrements a global counter and, when it reaches zero, iterates through an index table pointed to by one register, reading signed offsets into a base address in another register.
- `decrement_nibbles_in_indexed_table`: Decrements a global counter and, when it reaches zero, iterates through an index table reading signed offsets into a base address.
- `frag_move_andi_beq_bne_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then masks d0 with 65536, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then masks d0 with 65536, then branches if the last result was not zero, then returns.
- `frag_bsr_move_clr_rts`: Short code fragment that calls another routine, then copies 416 to the memory at an offset from a5, then copies a0 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies 33184 to the memory at an offset from a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `jump_to_frag_movem_lea_move_bsr_rts`: Jump stub: passes control straight on to frag_movem_lea_move_bsr_rts.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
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
- `update_audio_channels_and_stop`: If the word at offset 52 of the global structure in a6 is nonzero, writes it to AUD0PER and conditionally sets AUD1PER through AUD3PER to 9 for each set bit in that word, then clears the counter.
- `decrement_counter_and_retry_subroutines`: Decrements a 16-bit counter at offset 16 of the structure in a6; if it goes negative, reloads it from a table entry, clears a byte at offset 9, calls another routine once, then calls a second routine up to seven times, exiting early each time if the byte at offset 9 becomes nonzero.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.
- `execute_sprite_script_command`: Reads a command byte from offset 12 of the sprite structure in a6, dispatches on its lower nibble via a jump table, and executes operations such as setting a timer at offset 106, changing the animation frame index at offset 104, loading a new script pointer from offset 40, modifying direction or velocity bytes, copying values between offsets of the sprite structure, or writing to global variables.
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
- `store_ff_at_offset_72`: Sets the byte at offset 72 of the structure pointed to by a0 to all ones (255) and returns immediately.
- `frag_tst_beq_cmpi_subq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a0 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_st_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then jumps to another point in the code.
- `frag_move_subq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a0, then copies the memory at an offset from a6 to the memory at an offset from a0, then jumps to another point in the code.
- `set_sprite_frame_pointer`: Reads a byte at offset 13 of the structure in a6, stores it as a byte at offset 72 of the object in a0, doubles it twice to form a word index into a longword table pointed to by offset 38 of the a6 structure, adds the base address in a4, and writes the resulting pointer to offset 40 of the object.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a0 to all ones, then returns.
- `frag_move_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then calls another routine, then jumps to another point in the code.
- `copy_sprite_state_fields`: Copies the word at offset 104 of the structure in a6 to offset 168 of the structure in a0, and stores the byte at offset 13 of the structure in a6 into offset 72 of the structure in a0.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `init_direction_state_once`: Checks a global flag at offset 1682 of a table; if already set it returns immediately, otherwise sets the flag to one, copies the byte at offset 15 of the structure in a6 into offsets 27 through 29, and if the byte at offset 13 is nonzero compares offset 26 against offset 27 to set the direction byte at offset 11 to positive or negative one.
- `frag_move_clr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then clears the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `write_sprite_slot_from_command`: Computes a slot index as (byte at offset 14 of the command structure in a6, masked to 3) multiplied by 4, then stores the byte at offset 13 into offset 72 and the byte at offset 15 into offset 73 of the element at that index in the array pointed to by a5.
- `load_sprite_frame_data`: Computes a pointer into a sprite data table using a frame index from the structure in a5, reads eight 16-bit values sequentially, and for each non-negative value resolves it to an absolute address via a lookup table at offset 38 of the base in a6, storing the result into successive fields of the structure starting at offset 48.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `resolve_sprite_frame_pointers`: Increments a frame counter at offset 4 of the structure in a5, then reads eight word values from the data stream in a0.
- `frag_clr_movem_rts`: Short code fragment that clears the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_tst_beq_bmi_subq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_addq_bra`: Short code fragment that copies 65535 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subq_bra_2`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a6, then copies the memory at a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addq_bra_2`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then copies the memory at a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `initialize_sprite_direction_and_load`: Increments a frame counter at offset 4 of the structure in a5, then if a global initialization flag is clear, sets it and copies direction bytes from the object data in a0 into offsets 27-29 of the sprite structure in a6, computing a movement direction byte at offset 11 by comparing the new target position against the current position.
- `frag_move_clr_bra_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5, then calls another routine, then returns.
- `tick_entity_timers_dispatch`: Decrements a word timer at offset 62 of the entity structure in a5, resetting animation counters at offsets 60 and 61 when it expires, and calls another routine if a long flag at offset 84 is set.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `frag_bra_46`: Short code fragment that jumps to another point in the code.
- `frag_bra_47`: Short code fragment that jumps to another point in the code.
- `frag_bra_48`: Short code fragment that jumps to another point in the code.
- `frag_bra_49`: Short code fragment that jumps to another point in the code.
- `frag_bra_50`: Short code fragment that jumps to another point in the code.
- `frag_bra_51`: Short code fragment that jumps to another point in the code.
- `frag_bra_52`: Short code fragment that jumps to another point in the code.
- `frag_bra_53`: Short code fragment that jumps to another point in the code.
- `frag_bra_54`: Short code fragment that jumps to another point in the code.
- `frag_bra_55`: Short code fragment that jumps to another point in the code.
- `frag_bra_56`: Short code fragment that jumps to another point in the code.
- `frag_bra_57`: Short code fragment that jumps to another point in the code.
- `frag_bra_58`: Short code fragment that jumps to another point in the code.
- `frag_bra_59`: Short code fragment that jumps to another point in the code.
- `frag_bra_60`: Short code fragment that jumps to another point in the code.
- `frag_bra_61`: Short code fragment that jumps to another point in the code.
- `frag_bra_62`: Short code fragment that jumps to another point in the code.
- `frag_bra_63`: Short code fragment that jumps to another point in the code.
- `frag_bra_64`: Short code fragment that jumps to another point in the code.
- `frag_bra_65`: Short code fragment that jumps to another point in the code.
- `frag_bra_66`: Short code fragment that jumps to another point in the code.
- `frag_bra_67`: Short code fragment that jumps to another point in the code.
- `frag_bra_68`: Short code fragment that jumps to another point in the code.
- `frag_bra_69`: Short code fragment that jumps to another point in the code.
- `frag_bra_70`: Short code fragment that jumps to another point in the code.
- `frag_bra_71`: Short code fragment that jumps to another point in the code.
- `process_entity_state_machine`: Dispatches on a state byte at offset 90 of the entity structure in a5, executing per-state logic that updates position offsets (offsets 28, 38), velocity or scroll values (offset 48), and DMA position registers at a fixed address, a fixed address, and a fixed address.
- `frag_move_ext_add_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (2 times in a row), then copies the memory at an offset from a6 to d1, then sign-extends d1, then copies d1 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then adds d1 to d0, then jumps to another point in the code.
- `accumulate_position_from_input`: Reads a word from offset 14 of the input structure in a6, adds it to the word at offset 52 of the entity in a5, stores the sum back to both offset 52 and offset 4 of another structure in a4, increments a word counter at offset 16 of the entity, then branches into shared code.
- `frag_move_clr_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `decrement_and_check_counter`: Decrements a value stored in a table and checks if it has reached zero, potentially resetting a byte or updating a global variable.
- `frag_move_cmp_bcc_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a5, then branches if the carry flag is clear, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_cmp_bcc_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a5, then branches if the carry flag is clear, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_cmpi_subq_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_st_addq_bra`: Short code fragment that sets the memory at an offset from a5 to all ones, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subq_bra_3`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `update_entity_frame_direction`: Checks a flag at offset 54 of the entity in a5; if clear, increments a frame counter at offset 16.
- `frag_move_addq_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_lsl_or_bsr_bra`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a6, then copies the memory at an offset from a5 to d0, then shifts d0 left by 4, then merges d0 into the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then calls another routine, then jumps to another point in the code.
- `compute_entity_scroll_offset`: Computes a scroll offset by adding byte at offset 4 or 5 of the entity structure in a5 to byte at offset 13 of the parent structure in a6, masks the sum to 0–63, indexes a word table, and scales the result by a speed value from offset 14 of the parent.
- `frag_move_tst_bne_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `store_byte_and_branch_unconditionally`: Stores a byte from offset 13 of the structure in a6 to offset 34 of the entity in a5, sets offset 35 to 1, tests the word at offset 48, conditionally branches forward, then copies the word at offset 40 to offset 50 and the word at offset 14 of the structure in a6 to offset 48, and branches unconditionally to another location.
- `initialize_entity_from_template`: Copies bytes from offsets 13 and 14 of the template in a6 to offsets 38, 39, 36, and 37 of the entity in a5, sets offset 33 to one, and if the word at offset 48 is zero stores offset 40 into offset 88, clears offset 36, increments the word at offset 16, then branches away.
- `frag_move_addq_bra_4`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (4 times in a row), then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `reset_entity_and_dispatch_state`: Clears bytes at offsets 3, 28, 38 and a word at offset 48 of the entity structure in a5, then increments a word counter at offset 16.
- `copy_entity_state_from_source`: Saves the current position fields at offsets 12 and 16 of the entity in a5 into backup slots at offsets 56 and 64, then computes a new position by adding a base address from a6 to a table entry indexed by a masked byte at offset 13 of a6, stores the result back at offset 12, copies a word from offset 14 of a6 into offset 16, sets the byte at offset 26 to one, and branches to shared continuation code.
- `process_entity_state_machine_2`: Dispatches on a state byte at offset 90 of the entity structure in a5, executing per-state logic that updates position offsets and animation counters, then writes a computed word to offset 8 of the output buffer via a4.
- `update_object_properties`: Updates an object or sprite structure selected by index from a table pointer, modifying attributes such as position, velocity, animation frame, and flags based on a command byte in D0.
- `branch_to_table_lookup`: Saves registers d1-d3 and a4-a6, loads two PC-relative table addresses into a6 and a4, then reads a pointer from the structure at a5.
- `update_table_entry`: Reads a table entry indexed by d2 shifted left by 3, selects an offset byte based on the sign of a global flag at offset 10 of a6, then looks up a pointer from a second table using the low nibble.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then returns.
- `reset_audio_and_interrupts`: Saves a6, clears a byte at offset 18 and a word at offset 50 of a global structure, then calls another routine four times with different base addresses loaded into a6.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then copies d0 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_ori_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then merges 256 into d0, then copies d0 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bsr_clr_movea`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to a4.

### Crystal Palace (19xx)(Computec Verlag).adf:game (raw code file, load address unknown)

- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then jumps to another point in the code.
- `process_keyboard_input`: Tests bit 3 of CIAA_CRA; if set, reads a byte from CIAA_SDR, rotates it right by one bit, inverts the result, and stores it to a global variable.
- `process_frame_with_joystick_and_timers`: Saves all registers, copies a 16-bit value from offset 30 of the structure in a5 to offset 156 of the same structure, and if bit 4 of that value is set calls an external routine at an absolute address then decrements two global word counters.
- `initialize_game_state_2`: Loads text strings into memory, initializes display registers, sets up sprite data tables, and configures game parameters including scores and level counters through multiple subroutine calls.
- `process_input_and_update_cursor`: Clears a global character-position counter and stores a constant word at offset 154 of the structure in a5, then reads a long from offset 4 of that structure masked with a constant and compares it to a target value.
- `clear_tile_buffer_rows`: Computes an address into a data area at absolute location based on the value in d5 multiplied by 16 plus 56, scaled by 40, then uses nested dbra loops to write zero bytes across seven rows of twenty-six positions each with a stride of fifteen between row starts, copies a6 to a4, and calls another routine to process the initialized data.
- `frag_bsr_lea_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `populate_coordinate_table`: Computes a base address by adding a global offset to a fixed chip memory address, then loops four times storing the high and low words of that address into consecutive 8-byte slots in a global table.
- `frag_move_lea_adda_tst_bne_rts`: Short code fragment that copies 31024 to a fixed memory address, then loads the address of a fixed memory address into a0, then adds a location in the code to a0, then copies a0 to a fixed memory address, then copies 29546 to a fixed memory address, then copies 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_tst_bne_rts`: Short code fragment that copies 31024 to a fixed memory address, then copies 29546 to a fixed memory address, then copies 255 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `clear_and_copy_memory_blocks`: Clears a large block of memory from chip address a fixed address through a fixed address by writing zero longwords in a loop.
- `fill_coordinate_array`: Starts from a fixed base address and loops four times, storing the high word then the low word of the current address into consecutive 8-byte entries in a global table.
- `process_input_byte_sequence`: Calls another routine, copies a6 to a4, loads a fixed absolute address into a0, then enters a loop that reads successive bytes from the buffer in a4 into d1, checks each against 255 as a termination marker, calls two subroutines per iteration while the byte is not the end marker, and returns when the terminator is found.
- `frag_move_tst_bne_rts_2`: Short code fragment that copies 30740 to a fixed memory address, then copies 55808 to a fixed memory address, then copies 29546 to a fixed memory address, then copies 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_tst_bne_rts_3`: Short code fragment that copies 30740 to a fixed memory address, then copies 29546 to a fixed memory address, then copies 255 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_tst_bne_rts_4`: Short code fragment that copies 30740 to a fixed memory address, then copies 55810 to a fixed memory address, then copies 29612 to a fixed memory address, then copies 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_tst_bne_rts_5`: Short code fragment that copies 30740 to a fixed memory address, then copies 29612 to a fixed memory address, then copies 255 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `calculate_string_length`: Counts characters in a null-terminated string pointed to by a4 by incrementing a counter from negative one until a zero byte is found.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 255 to d1, then loads the address of the memory at an offset from a0 into a0, then copies 20 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then loops back while counting down d1, then returns.
- `frag_lea_moveq_bsr_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a location in the code into a4, then loads 59 into d0, then loads 56 into d1, then loads 9 into d7, then calls another routine, then adds 16 to d1, then loops back while counting down d7, then returns.
- `frag_adda_move_andi_addi_bsr_lsr_subq_b`: Short code fragment that adds d1 to a0, then copies d0 to d2, then masks d2 with 15, then adds 26 to d2, then calls another routine, then copies d3 to the memory just below a0 (moving a0 down), then shifts d0 right by 4, then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `update_sprite_data_twice`: Calls another routine twice in succession, each time passing a different byte read from consecutive global memory locations as the value in d0, with d1 set to 1 and a0 pointing to a table entry.
- `frag_lea_cmp_beq_addq_bra_move_rts`: Short code fragment that loads the address of a location in the code into a1, then compares d2 with the memory at an offset from a1, then branches if the last result was zero, then adds 2 to a1, then jumps to another point in the code, then copies the memory at a1 to d3, then returns.
- `match_bytes_against_table`: Reads successive bytes from the buffer pointed to by a4 and compares each against entries in a two-byte-per-entry table referenced via a6.
- `setup_graphics_parameters`: Computes a bitplane address from d2 shifted left by 5 added to a fixed chip memory base, and calculates a second address from a0 using d1 multiplied by 40 plus a nibble extraction of d0.
- `frag_btst_bne_rts`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was not zero, then returns.
- `check_and_update_game_counter`: Loads a 16-bit value from a global variable and compares it with a stored value at an absolute address; if they differ, stores the new value into the global location and calls another routine after incrementing the value by one.
- `initialize_game_objects`: Saves d0, then calls another routine twice with different table pointers in a0 and d1 set to 1, restoring the saved value each time.
- `initialize_game_state`: Copies word, byte and longword values from PC-relative data tables into numerous global variables at fixed addresses, adding constant offsets to some loaded values.
- `frag_move_lea_bsr_sub_movea_rts`: Short code fragment that copies a1 to the stack, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then copies a1 to d0, then subtracts a0 from d0, then copies the top of the stack to a1, then calls another routine, then returns.
- `copy_sprite_data_rows`: Clears registers, sets CIAB port bits, then loops up to 72 times copying blocks of up to 488 bytes from a source table at offset 13848 in the structure pointed to by a2 into a destination buffer via a1, calling a copy helper subroutine each iteration and decrementing a byte counter.
- `process_input_string_lookup`: Processes a null-terminated input string by converting lowercase letters to uppercase, counts the characters, computes a hash-like index from them using multiply-by-13 and mask-to-2047, divides by 72, then looks up a pointer from a table and compares the result character-by-character against another string, falling through to load a value from offset 13808 of the base structure on mismatch.
- `toggle_direction_and_step`: Divides input by 11, compares with a doubled global variable plus parity flag, toggles CIAB bit 2 and the parity flag on mismatch, then loops forward or backward stepping CIAB bits 0 and 1 to set direction while calling a helper each step, and finally calls another routine with the remainder.
- `validate_and_decode_bitplane_data`: Loops up to 10 times, each iteration extracting even bits from two longwords at offset 2 of a2 using mask a fixed address, shifting and combining them, then comparing the result against a byte argument.
- `frag_btst_beq_bset_bclr_bsr_bra_clr_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code, then clears a fixed memory address, then returns.
- `configure_rendering_flags`: Writes several constant words to offsets within the structure pointed to by a5: 2 to offset 156, copies a2 to offset 32, sets offset 126 to a fixed value, writes two different words sequentially to offset 158, and stores three successive values at offset 36.
- `frag_move_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 45056 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies d0 to the stack, then copies 6144 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `decompress_data_block`: Decompresses a data block by reading bytes from the source in a0 to the destination in a1, handling both literal byte copies and repeated byte sequences with negative counts.
- `initialize_player_one_state`: Calls five subroutines in sequence: first an initialization routine, then passes d6 as an argument to another routine, copies a6 to a0 and calls a third routine, calls a fourth routine, and finally loads a PC-relative address into a1 with 336 in d1 before calling a fifth routine that initializes structure data.
- `copy_registers_call_six_subroutines`: Copies a6 to a0 and d6 to d0, loads a PC-relative address into a1 with 336 in d1, then calls six subroutines in sequence: one with those four registers set up, one with d6 as argument, one with a6 as argument, and two more before returning.
- `frag_lsr_move_moveq_bsr_addq_cmpi_bne_r`: Short code fragment that shifts d1 right by 2, then copies d1 to d5, then loads 0 into d7, then copies d7 to d0, then calls another routine, then adds 1 to d7, then compares d7 with 11, then branches if the last result was not zero, then returns.
- `search_and_copy_data`: Scans memory at a0 for the sentinel value 17545 within a bounded loop of up to 6271 iterations, then calls another routine to read data and compares it against an expected value in d3.
- `frag_move_andi_lsl_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d2, then masks d0 with an address, then masks d2 with an address, then shifts d0 left by 1, then merges d2 into d0, then returns.
- `process_tile_data`: Iterates 10 times over blocks of 1088 bytes at a4, writing sentinel values and calling another routine to fill sub-regions.
- `frag_movem_move_lsr_bsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `store_masked_bit_pattern`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `frag_movem_lsr_subq_moveq_move_eor_dbra`: Short code fragment that saves registers on the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with an address, then restores saved registers from the stack, then returns.
- `initialize_structure_data`: Writes several 16-bit and 32-bit values into a structure pointed to by a5, including storing a0 at offset 32 and setting control words at offsets 36, 150, 156, and 158.
- `initialize_structure_variant`: Writes several 16-bit and 32-bit values into a structure pointed to by a5, similar to another initialization routine but using different constants: stores 33024 at offset 158 instead of 34048, omits writing the sentinel at offset 126, and uses 55538 instead of 39154 for the control word at offset 36.
- `drive_motor_control`: Controls a hardware device via CIA registers at address an address by setting and clearing bits 0, 1, and 2 based on a target value in d0 compared against accumulated state in global words.
- `frag_bclr_nop_bset_bsr_rts`: Short code fragment that clears bit 0 of the memory at a0, then pauses for one no-operation step (2 times in a row), then sets bit 0 of the memory at a0, then calls another routine, then returns.
- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 3000 to d0, then loops back while counting down d0, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `store_code_and_delay`: Stores a fixed code byte in a global and then runs a fixed countdown delay loop before returning, touching a CIA port register.
- `store_code_and_pause`: Stores another fixed byte in a global, then runs a long countdown delay, touching the CIA port register.
- `frag_move_clr_bsr_rts`: Short code fragment that copies 125 to a fixed memory address, then copies 117 to a fixed memory address, then clears a fixed memory address, then calls another routine (2 times in a row), then copies 253 to a fixed memory address, then copies 245 to a fixed memory address, then calls another routine, then returns.
- `dispatch_subsystems_by_timer`: Calls several initialization routines, writes constants to global variables and hardware addresses, then reads a word from offset 4 of the structure in a5, masks it with a fixed address, and conditionally calls batches of subroutines depending on whether the masked value equals 11264 or is below 58368, finally testing a global byte before returning.
- `populate_pointer_table`: Loads four PC-relative addresses into a table pointed to by a1, storing each as two 16-bit words by splitting the 32-bit pointer with a swap.
- `select_entry_from_index_table`: Reads a global word index and compares it to an adjacent global limit; if they differ, stores the index to another global word, looks up a longword pointer from a PC-relative table indexed by that value shifted left by 2, stores the result to a global longword, loads a second global address into a0, sets a global word to 1, and branches forward.
- `traverse_linked_list_and_update`: Reads a global index and compares it to a limit; if different, stores the index, looks up a pointer from a table indexed by that value, and loads a counter.
- `setup_display_elements`: Initializes display element parameters by clearing words at offsets 100 and 102 of the structure in a5, setting fixed values at offset 64 and a global variable, then looping 3 times to store pointers from a0 and a fixed address into offsets 80 and 84 while advancing a0 by 152 bytes and a1 by 160 bytes each iteration.
- `frag_move_moveq_btst_beq_bra_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then loads 0 into d1, then tests bit 1 of d0, then branches if the last result was zero, then loads 255 into d1, then jumps to another point in the code, then tests bit 9 of d0, then branches if the last result was zero, then loads 1 into d1, then returns.
- `handle_input_state`: Reads the CIAA_PRA register at custom chip base plus 1 and updates several global bytes based on specific bit combinations in a word from offset 12 of the structure in a5.
- `assign_encoded_values_to_globals`: Reads a 16-bit value from a PC-relative location into d0, calls another routine to encode it, and stores the resulting longword into two global variables.
- `calculate_encoded_value`: Performs bitwise rotations, swaps, and shifts on d0 and combines it with values derived from a global variable to return an encoded 32-bit integer.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `check_status_flags_and_range`: Tests six global bytes at offsets 37138, 37165, 37159, 37163, 37160, and 37157, returning early if any is nonzero.
- `check_flags_and_update_counter`: Tests six global status bytes and returns early if any is nonzero.
- `check_flags_and_advance_timer`: Tests six global status bytes and returns early if any is nonzero.
- `manage_state_counters`: Checks two global bytes at offsets 37 and 5; if both are non-zero, decrements a word counter at offset 32896, resets it to 4 when it reaches zero, increments a second word at offset 37620, and clears that second word when it equals 4.
- `update_counters_and_reset_state`: Checks three global bytes at offsets 37131, 37135, and 37136; if conditions are met it stores a word from a global variable into offset 37370, decrements a counter at offset 32868 reloading it with 100 when zero, decrements another counter at offset 32866 reloading it with 5 when zero, and increments a counter at offset 32870.
- `reset_global_counters`: Checks a global byte at offset 37914; if non-zero, sets a byte at offset 37891 to 1, decrements a word counter at offset 32906, resets it to 2 when zero, increments a second word at offset 37622, and clears both the second word and the initial byte when the second reaches 8.
- `initialize_structure_fields_a5`: Loads two PC-relative addresses into a0 and a1 (the latter adjusted by minus 1922), then if bit 6 of the byte at offset 2 of the structure in a5 is not set, clears the word at offset 100, sets the word at offset 102 to 42, sets the word at offset 64 to 2544, clears the word at offset 66, stores a0 into offset 80, a1 into offset 84, and writes the constant 10243 into offset 88.
- `reset_structure_fields_a5_variant`: Loads a PC-relative address adjusted by minus 1922 into a0 and another PC-relative address into a1, then if bit 6 of the byte at offset 2 of the structure in a5 is not set, sets the word at offset 100 to 42, clears the word at offset 102, sets the word at offset 64 to 2544, clears the word at offset 66, stores a0 into offset 80, a1 into offset 84, and writes the constant 10243 into offset 88.
- `calculate_offset_and_fill_structure`: Loads two base addresses and computes an offset from a global variable by splitting it into high and low parts scaled by 64 and subtracting, then adds this offset to both bases.
- `set_structure_constants_small`: Loads two PC-relative addresses into a0 and a1, then if bit 6 of the byte at offset 2 of the structure in a5 is not set, clears the word at offset 100, sets the word at offset 102 to 44, sets the word at offset 64 to 2544, clears the word at offset 66, stores a0 into offset 80, a1 into offset 84, and writes the constant 5122 into offset 88.
- `clear_structure_constants_small`: Loads a PC-relative address into a0 and another into a1, then if bit 6 of the byte at offset 2 of the structure in a5 is not set, sets the word at offset 100 to 44, clears the word at offset 102, sets the word at offset 64 to 2544, clears the word at offset 66, stores a0 into offset 80, a1 into offset 84, and writes the constant 5122 into offset 88.
- `initialize_structure_scaled_offset`: Loads two base addresses and computes an offset from a global variable by shifting it left by 8 and another copy by 6 then adding them, adjusting both bases.
- `initialize_structure_fields`: Calls another routine to get a value, stores it via a pointer from a global table, computes an address by multiplying the value by 160 and adding it to a base at offset a fixed address.
- `validate_four_neighbor_values`: Reads four 16-bit values from offsets minus 2, plus 2, minus 208, and plus 208 of the structure in a0, then performs a series of equality comparisons against constants 125, 144, 124, 145, 144, and 145 across all four values.
- `set_structure_with_computed_offset`: Loads a PC-relative address into a0 and computes an offset from two global variables: one is sign-extended, shifted left by 8, then reduced by a copy shifted left by 4; the second global is rotated right by 4 and doubled.
- `update_position_and_configure_structure`: Reads several global variables to adjust a horizontal scroll offset and a vertical position with wrap-around at boundaries of 16 and -1, toggles a direction flag based on tile comparisons from a lookup table, then computes coordinates from two more globals using bit shifts and stores the result along with fixed constants into fields at offsets 80, 84, 88, 100 and 64 of the structure pointed to by a5 before returning.
- `update_structure_pointers`: Calculates offsets from a global variable multiplied by 320 to address two data tables, and computes a third pointer from three other global variables using shifts and nibble extraction.
- `initialize_structure_single_pointer`: Loads a fixed address into a0 and computes a second pointer from two global variables using shifts and nibble extraction.
- `modify_global_and_update_structure`: Tests a global byte flag; if nonzero it negates another value and adds it to a global word.
- `update_structure_complex_offset`: Computes an offset from a global variable multiplied by 280 to address two data tables, and derives a third pointer from three other global variables using shifts and nibble extraction.
- `process_conditional_updates`: Checks several global flag bytes, and if they are all zero sets a flag to one, decrements a countdown counter (resetting it to three when it reaches zero), adjusts an index value up or down based on two other flags, updates coordinate values from table entries with fixed offsets, and calls another routine; otherwise it resets the flag and clears related globals.
- `process_tile_data_and_coordinates`: Checks two global bytes at offsets 3 and 9; if both are zero, reads a word from a table indexed by a global value, uses it as an offset into a data area, extracts the lower 12 bits for comparison against 4, and branches accordingly.
- `initialize_multiple_structures`: Checks several global bytes and calls various routines if they are not set, then enters a loop that iterates up to 3 times to check a byte in a table and call another routine.
- `update_objects_with_conditional_calls`: Tests four global bytes at absolute addresses and conditionally calls four different subroutines based on each being nonzero, then calls another routine; if a global active flag is set, loops three times using d7 as index into two PC-relative tables offset by a global value shifted left by 4, calling a subroutine for each entry before returning.
- `dispatch_subsystems_and_update_three`: Tests four global flag bytes at consecutive addresses and conditionally calls a different subroutine for each one, then unconditionally calls another routine.
- `iterate_and_clear_bytes`: Loops three times using d7 as an index; each iteration checks if a byte at offset d7 in a table pointed to by a PC-relative address is non-zero, clears it if so, then computes two pointers by adding the index multiplied by 4 and by 16 respectively to base addresses, and calls another routine with those pointers.
- `update_structure_from_pointer`: Uses a value in d7 multiplied by 320 to compute an address into a data table, and reads two words from the structure pointed to by a3 to calculate a second pointer with signed handling: if the first word is negative it negates it before extracting nibbles and subtracts the offset.
- `modify_values_and_update_structure`: Adds a global word to the value at offset 2 of the structure in a4 and stores the result at offset 2 of the structure in a3, optionally adjusting it by a negated global byte.
- `decrement_counter_and_update_structure`: Decrements a word in a table indexed by d7; when it reaches zero the counter is reset to 3 and an adjacent byte is incremented, wrapping to 0 when it reaches 8.
- `update_input_state`: Processes input state changes by comparing two global values for equality, scanning a table of three entries at fixed stride to check whether each entry's low 12 bits are below 60, and updating a direction or state variable with increments or decrements of 2 based on the comparison results.
- `update_clamped_values`: Checks a global byte at offset 37929 and returns if non-zero after clearing it.
- `update_clamped_positive_value`: Selects a limit of 40 or 120 based on whether a global variable equals 328, then clamps a running total against that limit and another global threshold.
- `adjust_global_value_and_sync_counters`: Checks several global status flags and, if all clear, selects one of two word entries from a table based on a global index, compares both masked values against 65, then adjusts a global byte value by subtracting a byte read from a data pointer.
- `update_signed_clamped_value`: Selects a negative limit of -44 or -124 based on whether a global variable is zero, then clamps an accumulated value against that limit and zero.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `update_global_pointers`: Checks a byte in a global variable and, depending on its sign and value, calls another routine, modifies two longwords in a global structure by adding or subtracting 3840 and 208, and updates a byte in a global variable using a calculated value derived from bit shifts.
- `process_global_value`: Performs conditional checks on a global variable and calls another routine if specific values are met, then modifies the global variable through bitwise operations and additions of or subtractions by 6 in three steps.
- `frag_movea_lea_bsr_rts`: Short code fragment that copies a location in the code to a4, then loads the address of the memory at an offset from a4 into a4, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then calls another routine, then returns.
- `frag_movea_lea_bsr_rts_2`: Short code fragment that copies a location in the code to a4, then loads the address of the memory at an offset from a4 into a4, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then calls another routine, then returns.
- `initialize_sprite_data_single`: Clears fields at offsets 100, 64, and 66 in the structure pointed to by a5, then loops 18 times reading a word from a0, computing an offset via left shifts by 7 and 5, adding it to a base address, and writing that address plus two other values into offsets 80, 84, and 88 of the structure.
- `frag_movea_lea_bsr_rts_3`: Short code fragment that copies a location in the code to a4, then loads the address of the memory at an offset from a4 into a4, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then calls another routine, then returns.
- `frag_movea_adda_lea_bsr_rts`: Short code fragment that copies a location in the code to a4, then adds 57596 to a4, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then calls another routine, then returns.
- `initialize_sprite_data_compact`: Clears fields at offsets 100, 64, and 66 in the structure pointed to by a5, then loops 24 times reading a word from a0, computing an offset via left shifts by 7 and 5, adding it to a base address, and writing that address plus two other values into offsets 80, 84, and 88 of the structure.
- `write_incrementing_memory_block`: Adds a global variable to d0 and stores the sum into another global variable, then loops four times writing the upper and lower 16-bit halves of that value as two words at consecutive 8-byte-spaced locations starting from a table address.
- `populate_fixed_data_structure`: Starts with the constant value an address in d0 and loops four times writing its upper and lower 16-bit halves as two words at consecutive 8-byte-spaced locations from a table address.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 3199 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `setup_nested_sprite_batch`: Initializes fields at offsets 68, 100, 102, 64, and 66 in the structure pointed to by a5, then runs an outer loop of 18 iterations each containing an inner loop of 24 iterations.
- `manage_sprite_sequence`: Iterates through a sequence of sprite structures using a counter, performs conditional tests on fields at offsets 4, 38, and 22, updates flags in memory, calls another routine when certain conditions are met, and stores a global value into a hardware register.
- `calculate_and_store_structure_first`: Computes two base addresses from values in a6 using bit shifts and arithmetic, then adjusts them based on whether a signed word at offset 2 of a6 is negative or exceeds 183.
- `update_object_states`: Iterates over an array of objects, adjusting their positions based on global variables, checking boundaries, and updating state flags.
- `calculate_and_store_structure_variant`: Computes two base addresses from values in a6 using bit shifts and arithmetic, then adjusts them based on whether a signed word at offset 2 of a6 is negative or exceeds 183.
- `update_object_animation_frames`: Iterates over an array of 42-byte object structures, decrementing a frame counter at offset 14 of each active object (offset 38 nonzero) and when it reaches zero, reloads it from a lookup table indexed by the value at offset 40.
- `initialize_complex_structure_multi`: Computes three addresses by multiplying values at offsets 12 and 34 of a6 and adding them to pointers from offsets 24 and 28, then adjusts all three based on whether a signed word at offset 2 is negative or exceeds 183.
- `update_game_state_flags`: Checks several global state flags and dispatches based on them: if a collision or selection flag is set, it iterates over sprite positions comparing against a pointer from a global table; otherwise it resets multiple game-state variables (counters, timers, pointers) and increments a level counter, wrapping at 49 or 50 by loading data from a lookup table and calling another routine.
- `check_value_presence`: Checks if a byte at a global address is non-zero, then compares four 16-bit values from two different memory structures against a value from a table, setting a global byte to 1 if a match is found.
- `frag_move_rts`: Short code fragment that copies 14285 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then returns.
- `frag_move_andi_beq_tst_bne_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then masks d0 with 6, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `update_status_flags`: Checks five specific global bytes; if all are zero, it sets a global byte to 1, writes a word from a table to an address, and sets several other global bytes to 1.
- `toggle_global_state_and_call_subroutines`: Checks a global variable and either returns immediately, decrements it, or updates it to a specific value while calling two different subroutines and setting two memory locations.
- `check_word_threshold_loop`: If a global flag byte is zero, loads two pointers from globals and loops up to four times stepping backwards by 208 bytes each iteration, reading a 16-bit word at the current pointer, masking it with 4095, and comparing against 65; exits early if any masked value is below 65 or if the pointers match.
- `initialize_structure_list`: Loops from 73 down to a value in a global variable, calculating an address based on the loop counter and writing several 16-bit and 32-bit values into a structure pointed to by a5.
- `update_structure_elements`: Manages a list of structures by incrementing or decrementing a global counter and updating structure fields in a5 based on whether the counter reaches zero or specific bounds.
- `initialize_structures_with_constants`: Calls set_structure_parameters with constants 187 and 5, then loops five times calling configure_dual_structures with decreasing offsets starting from 227 (decremented by 8 each iteration), using a global variable masked to its low nibble plus 55 as an additional parameter while shifting that variable right by 4 bits between iterations.
- `set_structure_parameters`: Calculates two addresses using d0 and d1, then writes several 16-bit and 32-bit values into a structure pointed to by a5 based on those calculated addresses.
- `configure_dual_structures`: Calculates two different addresses using d0, d1, and d2, then writes various 16-bit and 32-bit values into a structure pointed to by a5 using those addresses.
- `encode_numeric_data`: Performs a series of divisions and bitwise operations on a 16-bit value in d0 to pack its quotient and remainder components into a single 16-bit result in d0.
- `perform_bcd_addition`: Performs BCD addition on byte values from two memory locations, updating the destination with the result.
- `frag_bsr_lea_clr_cmpi_bls_addi_move_bra`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then clears the memory at a0, then loads the address of a location in the code into a2, then compares d1 with 9, then branches if the comparison was lower or same (unsigned), then adds 6 to d1, then copies d1 to the memory at a2, then jumps to another point in the code.
- `frag_bsr`: Short code fragment that calls another routine (3 times in a row).
- `add_bcd_bytes`: Copies a longword from one global variable to another, then performs byte-by-byte addition with carry between two memory regions in reverse order for four bytes, updating the destination values while maintaining BCD adjustment flags.
- `frag_move_moveq_bsr_add_rts`: Short code fragment that copies 127 to d0, then loads 5 into d1, then calls another routine, then copies 127 to d0, then loads 5 into d1, then loads 55 into d2, then adds a location in the code to d2, then calls another routine, then returns.
- `update_structure_pointers_2`: Calculates two memory addresses based on the values in d1 and d0 using bit shifts and multiplications, then updates a structure at a5 with these addresses, constants 36 and 2544, and value 2562 if bit 6 of offset 2 is not set.
- `reset_global_values`: Checks if two global variables are zero, and if so, clears a third global variable and sets two others to specific constant values 32574 and 32722.
- `initialize_structure_data_2`: Checks three global variables and a fourth; if all meet specific conditions, it decrements two globals, updates a third, calculates a new address using d0, and populates a structure at a5 with various values including constants 38, 3340, and 1601.
- `process_table_entries`: Decrements a global counter and if it reaches zero, iterates through a table of entries checking conditions based on division by 200, then stores calculated pointer values into an output buffer at a0.
- `copy_table_to_structure`: Clears several fields in a structure at a5 and then iterates through a table, copying pairs of longwords from the table into the structure's offset 80 and 84 fields along with constant value 5121.
- `decrement_and_shift_memory_blocks`: Decrements a global word value and, if it reaches zero, sets it to four and performs two memory block shifts: the first shifts word-sized elements from one memory location to another using a loop, and the second shifts byte-sized elements between two other memory locations using a loop.
- `increment_nibbles_in_table`: Decrements a global variable and, if it reaches zero, iterates through a table to increment specific nibbles of 16-bit values at addresses pointed to by a0, updating a global variable based on changes.
- `decrement_nibbles_in_table`: Decrements a global variable and, if it reaches zero, iterates through a table to decrement specific nibbles of 16-bit values at addresses pointed to by a0, updating a global variable based on changes.
- `frag_move_andi_beq_bne_rts_2`: Short code fragment that copies the memory at an offset from a5 to d0, then masks d0 with 65536, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then masks d0 with 65536, then branches if the last result was not zero, then returns.
- `frag_bsr_move_clr_rts_2`: Short code fragment that calls another routine, then copies 416 to the memory at an offset from a5, then copies a0 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies 33184 to the memory at an offset from a5, then returns.
- `apply_audio_dma_and_trigger_update`: Saves all registers, loads a global structure pointer into a6, reads the word at offset 52; if nonzero it writes that word to DMACON and then conditionally sets AUD0PER through AUD3PER each to 9 based on bits 0–3 of the same word, clears offset 52, and if the byte at offset 18 is nonzero branches to another routine that updates audio channel periods from tables and DMA control.
- `update_audio_channels_and_dma`: Calls another routine, then conditionally calls a counter-decrement routine if the byte at offset 10 of the structure in a6 is non-negative.
- `decrement_counter_reload_retry`: Decrements a 16-bit counter at offset 16 of the structure pointed to by a6; if still non-negative it returns immediately, otherwise it reloads the counter from a table entry loaded via a5, clears a flag byte at offset 9 of the structure, and then calls a subroutine up to eight times in sequence, exiting early whenever that flag byte becomes nonzero after any call.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.
- `frag_cmpi_bcs_bne_st_move_bra`: Short code fragment that compares the memory at an offset from a0 with 144, then branches if the carry flag is set, then compares the memory at an offset from a0 with 254, then branches if the last result was not zero, then sets the memory at an offset from a0 to all ones, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_lea_st_tst_beq_subq_rts`: Short code fragment that loads the address of a location in the code into a1, then sets the memory at an offset from a1 to all ones, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then returns.
- `dispatch_event_from_script`: Reads a 16-bit index at offset 104 of the structure in a0, doubles it twice to form a word offset into a pointer table at offset 40, and loads a 32-bit event record from that table into the frame at offset 12 of a6.
- `frag_andi_add_jmp`: Short code fragment that masks d0 with 15, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_addq_bra_2`: Short code fragment that adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_tst_beq_cmpi_subq_bra_3`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a0 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_st_bra_2`: Short code fragment that sets the memory at an offset from a0 to all ones, then jumps to another point in the code.
- `frag_move_subq_bra_4`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a0, then copies the memory at an offset from a6 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_rts`: Short code fragment that adds 1 to the memory at an offset from a0, then returns.
- `frag_st_rts_2`: Short code fragment that sets the memory at an offset from a0 to all ones, then returns.
- `frag_move_bsr_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then calls process_ride_event_selection, then jumps to another point in the code.
- `resolve_sprite_pointer_table_2`: Reads seven 16-bit signed indices from a sprite entry buffer indexed by a value at offset 4 of the entity in a5, and for each non-negative index stores the corresponding pointer (resolved through a table at offset 38 of a6 plus chip-base a4) into the entity struct at successive offsets.
- `resolve_sprite_pointer_table`: Reads seven 16-bit signed indices (one initially in d0, then six loaded via movem from the buffer in a0) and stores each raw value into the object structure at a5.
- `frag_clr_movem_rts_2`: Short code fragment that clears the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a location in the code into a5, then calls frag_movea_tst_bmi_subq_bra, then loads the address of a location in the code into a5, then calls another routine, then does the same 2 steps again (2 more times), then returns.
- `frag_movea_tst_bmi_subq_bra`: Short code fragment that copies the memory at an offset from a5 to a4, then tests the memory at an offset from a5, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `process_pending_event_then_dispatch`: Clears bytes at offsets 60 and 61 of the structure in a5, then if the longword at offset 84 is nonzero, clears it along with offset 60, calls process_ride_event_selection, and copies byte 61 into byte 60.
- `dispatch_opcode_from_table`: Loads a 32-bit value from a table indexed by a doubled word at offset 16 of the structure in a5, stores it into offset 12 of the structure in a6, then reads the low byte from that location and clears it.
- `frag_addq_bra`: Short code fragment that adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `decrement_and_check_counter_2`: Decrements a value stored in a table and checks if it has reached zero, potentially resetting a byte or updating a global variable.
- `frag_move_cmp_bcc_bra_3`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a5, then branches if the carry flag is clear, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_cmp_bcc_bra_4`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a5, then branches if the carry flag is clear, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_cmpi_subq_bra_4`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_st_addq_bra_2`: Short code fragment that sets the memory at an offset from a5 to all ones, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subq_bra_5`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_bne_addq_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `copy_event_byte_and_dispatch`: Copies a byte from offset 5 of the structure in a5 to offset 12 of the structure in a6, reads a byte from offset 9 of a5, shifts it left by 4 bits, ORs it into offset 14 of a6, loads the long at offset 12 of a6 into d0, calls another routine with that value, then branches to a shared dispatch point.
- `frag_move_lea_bra`: Short code fragment that copies the memory at an offset from a5 to d2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_moveq_lea_bra`: Short code fragment that loads 0 into d2, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `compute_fragment_scroll_offset`: Looks up a word from a 64-entry table indexed by the sum of two bytes (one from offset 5 of the entity structure in a5 and one from offset 13 of the fragment structure in a6), scales it by a speed value formed from offsets 10 and 14, and stores the result at offset 40 of the entity; if the flag at offset 48 is zero, also copies it to offset 88.
- `frag_move_tst_bne_bra_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `store_byte_and_word_fields`: Stores a byte from offset 13 of the structure in a6 into offset 22 of the structure in a5, sets the byte at offset 23 to 1, copies a word from offset 40 of a6 into offset 48 of a5, and conditionally copies a word from offset 40 of a5 into offset 50 when the word at offset 48 is zero.
- `store_byte_fields_conditionally`: Stores a byte from offset 13 of the structure in a6 into offset 38 of the structure in a5, stores that same value shifted right by one bit into offset 39, and copies a byte from offset 15 of a6 into offset 32 of a5.
- `frag_move_addq_bra_5`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (4 times in a row), then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5 (4 times in a row), then jumps to another point in the code.
- `frag_tst_bmi_bne_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was negative, then branches if the last result was not zero, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `update_timed_countdowns_and_accumulators`: Decrements three countdown timers at offsets 3, 39, and 35 of the structure in a5, reloading each from its configured value and applying side effects (negating offset 80, toggling then incrementing offset 32) when they expire.
- `frag_move_addi_mulu_lsr_cmp_beq_bcc_bra`: Short code fragment that copies the memory at an offset from a5 to d2, then adds 256 to d2, then multiplies d0 by d2 (unsigned), then shifts d0 right by 8, then compares d0 with d1, then branches if the last result was zero, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_tst_beq_subq_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `clamp_scroll_position_bounds`: Copies the byte at offset 28 of the structure in a5 to offset 29, loads the byte at offset 30 into d0, and compares it with the position at offset 24.
- `frag_move_clr_bra_4`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `update_scroll_position_and_scale`: Adds a byte from offset 31 of the structure in a5 to the position counter at offset 24, then decrements a countdown at offset 28 of the structure in a6 and reloads it from offset 29 when it reaches zero.
- `process_ride_event_selection`: Reads an event code byte at offset 12 of the input structure in a6, uses the low nibble of the byte at offset 14 to index into a pointer table (entries are 4 bytes apart) to select a game-state structure in a5, then branches on whether the event code equals 252.
- `process_negative_event_code`: When the game-state flag at offset 60 is clear and d0 holds a negative event code, dispatches on specific values: for code -9 copies speed/direction bytes from the input structure in a6 into offsets 28-31 of the game state in a5; for other negative codes it writes corresponding fields.
- `apply_event_selection_data_2`: Compares d0 with 246 and branches if not equal; when equal, reads a byte from offset 13 of the input structure in a6, masks it to clear bit 0, stores it at offset 38 of the entity in a5, shifts it right by one and stores the result at offset 39, copies a byte from offset 15 of the input to offset 32 of the entity, sets a flag byte at offset 33 to 1, clears a word at offset 36, then branches into another routine.
- `frag_cmp_bne_clr_bra`: Short code fragment that compares d0 with 245, then branches if the last result was not zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `apply_event_selection_data`: If the event code in d0 is below 191, copies speed and direction bytes from the input structure in a6 into the game state in a5, resolves a pointer through a lookup table indexed by the direction byte, resets several state fields to zero or one, writes a word from offset 70 of the game state to both the Amiga INTENA and INTREQ registers at a fixed address and a fixed address, and sets a flag at offset 54.
- `apply_ride_selection_parameters`: Copies a direction byte from offset 13 of the input structure in a6 to offset 34 of the game state in a5, sets a flag at offset 35 to one, and clears the counter at offset 48.
- `write_dmacon_intena_from_table`: Saves a5 on the stack, masks d0 to its low 4 bits, doubles it twice to form a byte index into a pointer table, and loads the corresponding entry into a5.
- `initialize_scroll_direction_state`: Saves a5 and a6, loads two global data addresses into them, writes a word value of 1 to one global, stores the low byte of d0 at offset 27 and the high byte at offsets 28 and 29 of the structure in a6.
- `frag_move_clr_movem_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then clears the memory at an offset from a6, then clears the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a location in the code into a0, then returns.
- `load_entity_pointer_from_table`: Saves registers d1 through d3 and a4 through a6, loads two global table addresses into a6 and a4, copies d0 to d2, and reads a pointer from offset 0 of the structure in a6 into a5.
- `update_table_entry_with_masked_value`: Reads a pointer from offset 46 of the structure in a6, uses d2 shifted left by 3 as an index into it, and selects a byte at offset 2 or 4 depending on whether the byte at offset 10 of the structure in a6 is negative.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then returns.
- `reset_audio_and_interrupt_state`: Saves a6, clears a byte at offset 18 and a word at offset 50 of one structure, then calls another routine four times with different structure pointers.
- `frag_movem_lea_move_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then copies d0 to the memory at an offset from a6, then calls update_entity_sprite_and_reset_state, then restores saved registers from the stack, then returns.
- `frag_movem_lea_ori_move_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then merges 256 into d0, then copies d0 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then returns.
- `update_entity_sprite_and_reset_state`: Updates sprite coordinates and properties for an entity by reading from a base structure indexed via offset 25 of the entity in a6, then conditionally copies data from another table entry if bit 0 of byte 24 is set.
