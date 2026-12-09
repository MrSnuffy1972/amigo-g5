# Game 4279 (logistic (19xx)(amigo)[h legend]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04279). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918080 top-level bytes in 29 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 19 raw-word lines |
| Functions named and described | pass, 327 of 327 named (0 author symbols), 327 of 327 described (179 by rule, 135 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3699 of 3699 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 63196 bytes, 10 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6813 of 6813 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 104063 |
| code | 15972 |
| data | 130737 |
| padding | 3756 |
| unused | 663552 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Logistic (19xx)(Amigo)[h Legend].adf:Legend | 5 | 390 | 12 |
| Logistic (19xx)(Amigo)[h Legend].adf:type | 2 | 434 | 15 |
| Logistic (19xx)(Amigo)[h Legend].adf:log.07#unpacked | 1 | 1662 | 155 |
| Logistic (19xx)(Amigo)[h Legend].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 126 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 465 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3131 | 115 |
| Logistic (19xx)(Amigo)[h Legend].adf:Legend#unpacked | 1 | 586 | 10 |

## Cases handled

- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:log.01: PowerPacker Data (xfd)-packed, unpacked with ancient (10620 -> 47400 bytes)
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:log.02: PowerPacker Data (xfd)-packed, unpacked with ancient (17280 -> 51200 bytes)
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:log.03: PowerPacker Data (xfd)-packed, unpacked with ancient (2588 -> 6800 bytes)
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:log.04: PowerPacker Data (xfd)-packed, unpacked with ancient (3520 -> 12320 bytes)
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:log.06: PowerPacker Data (xfd)-packed, unpacked with ancient (2288 -> 7860 bytes)
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:log.07: PowerPacker Data (xfd)-packed, unpacked with ancient (4728 -> 8336 bytes)
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:log.08: PowerPacker Data (xfd)-packed, unpacked with ancient (18524 -> 25106 bytes)
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:log.09: PowerPacker Data (xfd)-packed, unpacked with ancient (10324 -> 22000 bytes)
- runtime segment an address: 119 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 292 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2111 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:Legend: crunched executable unpacked with ancient scan (emu (own depacker stub), 35876 -> 63196 bytes), 17 of 17 windows confirmed in reference RAM, loaded at an address: recovered as u8
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: runtime segment an address +26A, runtime segment an address (play-lgpc01) +2A, runtime segment an address (play-lgpc01) +3E, runtime segment an address +56
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address): both forms recovered; writer: runtime segment an address +56, runtime segment an address +42, logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:Legend#unpacked +292, logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:Legend#unpacked +2A6
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 address, 1 call target, 1 immediate
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:Legend: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 63196 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Logistic (19xx)(Amigo)[h Legend].adf:Legend

- `frag_jsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then returns.
- `load_hunk_relocation_data`: Parses Amiga hunk data in memory, identifying executable (type 1036), data (type 1003), and end (type 1010) markers, then allocates chip or fast memory via AllocMem for each data hunk and copies its contents from the loaded image.
- `allocate_and_initialize_resources`: Decrements d1 in a loop until it is zero or a carry occurs, then indexes into a table via a5 scaled by 4.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decompress_rle_byte_stream`: Reads a length byte from the input stream pointed to by a0, then either copies that many literal bytes backwards into the output buffer at a3 or performs an RLE run copy of a source byte repeated for the decoded count.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_bits_across_words`: Performs a multi-word bit shift: it loops d0 times, shifting d5 right by the count in d4 and ORing the carry into d1 via roxl.
- `invoke_trap_with_combined_args`: Reads a word from the hardware register at address 3085 relative to a2 into d4, sets bits 3 and 4 of d0 via an OR immediate, executes a supervisor-mode trap number 6, then ORs the resulting d0 value into d1.
- `decode_rle_bitstream_to_buffer`: Reads a compressed bitstream from a table pointed to by a descriptor, using a helper routine to fetch variable-length codes that determine run lengths and literal values.
- `fetch_shifted_bit_word`: Returns the longword just before the address pointer, shifted right one bit with its top bit set.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.

### Logistic (19xx)(Amigo)[h Legend].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_level_resources`: Allocates graphics resources via dispatch calls through a5, storing returned handles into fields at offsets 600, 604, 608, and 216 of the structure in a2.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_byte_offset_and_dispatch`: Computes a byte offset by shifting a long at offset 220 of the structure in a1 left by two bits, adding the value at offset 224, and reads a byte from that position in the buffer pointed to by a0.
- `compute_byte_offset_and_dispatch_2`: Computes a byte offset by shifting the long at offset 220 of the structure in a1 left by two bits and adding the value at offset 224, reads a byte from that computed offset in the table pointed to by a0, then calls through a5 with function code 240 in d0 and the address at offset 300 of a2 in a4.
- `initialize_subsystem_via_dispatch_calls_2`: Increments a counter at offset 224 of a structure in a1, then compares it against a byte loaded from a table indexed by a word at offset 220.
- `initialize_subsystem_via_dispatch_calls`: Stores 1 into a global variable at offset 616 of a2, then repeatedly loads the constant 232 into d0 and a pointer from various offsets in a2 into a4 before calling through the function pointer in a5.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `validate_and_increment_2`: Validates a longword value against specific constants, increments a counter in a structure when a match is found, and returns with a zero value in d1.
- `validate_and_increment`: Validates a longword value against specific constants, increments a counter in a structure when a match is found, and returns with a zero value.
- `process_graphics_data`: Checks two longword values in a structure and calls a routine twice for each non-zero value, then calls another routine with a specific parameter and jumps to a pointer.

### Logistic (19xx)(Amigo)[h Legend].adf:log.07#unpacked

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
- `apply_audio_and_dma_settings`: Saves all registers, loads a structure pointer into a6, and reads a word from offset 74; if nonzero it writes that word to the DMA control register and conditionally sets each of the four audio period registers (AUD0PER through AUD3PER) to 9 based on bits 0 through 3 of the same word, then clears offset 74.
- `decrement_timer_and_process_commands`: Loads a pointer from a table into a5, copies a longword from the structure in a6 into a4, then decrements a word at offset 28 of a6.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.
- `process_entity_command_packet`: Reads a command packet for an entity, checks its state byte at offset 72 of the structure in a0, and dispatches through a jump table based on the low nibble of the command byte when it is at least 240.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `decrement_entity_countdown_timer`: Tests a byte at offset 74 of the structure in a0; if zero it sets that byte to -1 and returns.
- `store_object_type_and_sprite_offset`: Stores the byte at offset 25 of the structure in a6 into both offset 72 and offset 106 of the object in a0, then doubles it twice to form a word index into a pointer table at offset 60 of the structure in a6, adds the base address in a4, and writes the resulting long into offset 40 of the object.
- `frag_clr_st_rts_move_bsr_bra`: Short code fragment that clears the memory at an offset from a6, then sets the memory at an offset from a0 to all ones, then returns, then copies the memory at an offset from a6 to d0, then calls another routine, then jumps to another point in the code.
- `update_entity_position_from_globals`: Copies a longword from offset 28 of the object in a0 to offset 88, then a word from offset 68 to offset A8.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `initialize_entity_direction_state`: Checks a global one-shot flag; if clear, sets it and copies bytes from offsets 27, 25, and 25 of the structure in a6 into offsets 49, 50, and 51 respectively.
- `frag_move_clr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then clears the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_lea_move_andi_add_bra`: Short code fragment that loads the address of a location in the code into a1, then copies the memory at an offset from a6 to d0, then masks d0 with 3, then adds d0 to d0, then copies the memory at an offset from a6 to an indexed entry from a1, then jumps to another point in the code.
- `initialize_entity_from_script`: Reads three bytes from the script record in a6 (at offsets 25, 26, and 27) and writes them into an entity slot pointed to by a5 at offsets 72, 73, and 40 respectively.
- `load_entity_sprite_template`: Reads eight 16-bit sprite indices from a template entry selected by an entity index scaled by 16, stores each non-negative index into the entity structure at offset 4(a5) and resolves its pointer via a global table at offset 60(a6), resetting associated animation state fields.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `resolve_entity_sprite_pointers`: Increments an entity counter, then reads eight 16-bit sprite indices from a template table via a0 and for each non-negative index resolves it to a chip-memory pointer stored at offsets 40 through 68 of the entity in a5, clearing associated offset fields and setting active flags.
- `frag_clr_movem_rts`: Short code fragment that clears the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_tst_beq_bmi_subq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_addq_bra`: Short code fragment that copies 65535 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subq_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a6, then copies the memory at a0 to the memory at an offset from a5, then jumps to another point in the code.
- `compute_speed_from_divisor`: Reads a word from the address in a0 and stores it at offset 6 of a5 and offset 28 of a6.
- `init_next_entity_from_template`: Increments a counter at offset 4 of the entity structure in a5, then if a global flag is clear sets it and initializes direction fields at offsets 49 through 51 of the object in a6 from bytes in a0, computing a signed direction value at offset 17 by comparing offsets 48 and 49.
- `frag_move_clr_bra_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5.
- `process_fragment_command_packet`: Decrements a countdown word at offset 62 of the object in a5, clearing two bytes at offsets 60 and 61 if it was negative, and if a long at offset 136 is nonzero clears it, calls another routine, and copies the byte at offset 61 to offset 60.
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
- `frag_bra_72`: Short code fragment that jumps to another point in the code.
- `frag_bra_73`: Short code fragment that jumps to another point in the code.
- `frag_bra_74`: Short code fragment that jumps to another point in the code.
- `frag_bra_75`: Short code fragment that jumps to another point in the code.
- `frag_bra_76`: Short code fragment that jumps to another point in the code.
- `frag_bra_77`: Short code fragment that jumps to another point in the code.
- `frag_bra_78`: Short code fragment that jumps to another point in the code.
- `frag_bra_79`: Short code fragment that jumps to another point in the code.
- `frag_bra_80`: Short code fragment that jumps to another point in the code.
- `frag_bra_81`: Short code fragment that jumps to another point in the code.
- `frag_bra_82`: Short code fragment that jumps to another point in the code.
- `frag_bra_83`: Short code fragment that jumps to another point in the code.
- `execute_fragment_opcode`: Reads an opcode byte from the fragment structure pointed to by a6, increments the frame counter at offset 16 of the object in a5, then dispatches through a jump table to handle the opcode.
- `apply_fragment_position_delta`: Copies a byte from offset 25 of the fragment structure in a6 to offsets 3 and 27 of the object in a5, sign-extends the word at offset 26 into a long stored at offset 92, then adds that value to the position at offset 44.
- `frag_move_add_tst_beq_addq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a5 to d1, then adds d0 to d1, then copies d1 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then copies d1 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `handle_fragment_command_cases`: Handles several fragment command opcodes: stores a word from d1 into offset 4 of the structure in a4, copies words from offsets 26 and 52 of the fragment in a6 to object fields, tests bit 0 at offset 25 of the fragment to conditionally set a flag byte at offset 83, and copies a word from offset 26 to offset 18, incrementing a frame counter at offset 16 each time before branching onward.
- `frag_move_clr_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `decrement_and_check_counter`: Decrements a value stored in a table and checks if it has reached zero, potentially resetting a byte or updating a global variable.
- `frag_move_cmp_bcc_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a5, then branches if the carry flag is clear, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_cmp_bcc_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a5, then branches if the carry flag is clear, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `store_word_into_fragment_table`: Computes an address by indexing into a pointer table at offset 64 of the structure in a6 using a masked byte from offset 25, then stores the long word at offset 4 of the object in a0 into that computed location using a second index derived from the word at offset 26.
- `frag_move_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (2 times in a row), then copies 257 to the memory at an offset from a5, then calls another routine, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_cmpi_subq_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_st_addq_bra`: Short code fragment that sets the memory at an offset from a5 to all ones, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subq_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `dispatch_fragment_command_packet`: Tests a status byte at offset 54 of the object in a5, branching away if nonzero; otherwise increments a frame counter word at offset 16 and branches to a shared handler.
- `store_fragment_command_byte`: Stores a command byte from d3 into offset 27 of the fragment structure in a6, then computes a sprite frame index by tripling the word at offset 8 of the object in a5 and adding the word at offset 26 of the fragment, writing the result as a byte to offset 24 of the object and incrementing a word counter at offset 16.
- `frag_move_addq_bra_2`: Short code fragment that copies d3 to the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_lsl_or_bsr_bra`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a6, then copies the memory at an offset from a5 to d0, then shifts d0 left by 4, then merges d0 into the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then calls another routine, then jumps to another point in the code.
- `compute_sprite_frame_offset`: Looks up a word from a 64-entry table indexed by a byte at offset 25 of the fragment structure in a6 plus a selector byte from offset 4, 5, or zero of the object in a5, then optionally scales it by a speed value formed from offsets 10 and 26 of the object.
- `frag_move_tst_bne_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `apply_fragment_command_variant`: Copies bytes from the fragment structure in a6 into the object in a5 at offsets 34, 38-39, or 28-31 depending on variant, sets an active flag, and conditionally copies a word from offset 40 to 50 or 140.
- `reset_object_and_dispatch_fragment`: Clears multiple fields (offsets 3, 28, 38, 48, 75, and 106) of the object in a5, then checks a flag at offset 54; if set, it decrements a countdown byte at offset 26 or loads a value from the fragment structure in a6 into that field.
- `compute_position_from_fragment_index`: Saves the current position long at offset 12 of the object in a5 to offset 56 and the word at offset 16 to offset 64, then reads a byte at offset 25 of the fragment structure in a6, masks it with 127, uses it as an index into a table at offset 64 of that structure (each entry being a long), adds the base coordinate at offset 0 of the fragment to the table value, and stores the result back at offset 12.
- `execute_fragment_opcode_2`: Reads an opcode byte from the fragment structure pointed to by a6, increments the frame counter at offset 16 of the object in a5, then dispatches through a jump table indexed by the opcode.
- `frag_move_andi_add_lea_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 3, then adds d0 to d0, then loads the address of a location in the code into a0, then copies the memory at an offset from a6 to an indexed entry from a0, then jumps to another point in the code.
- `initialize_object_position_counter`: Clears a byte at offset 3 of the object in a5, computes a value by adding two fields from a global table (offsets 24 and 4) and stores it at offsets 100 and 44 of the object, then adds a field at offset 60 of the object to the same table entry at offset 4 and writes the result through the pointer in a4.
- `initialize_fragment_state`: If the command word at offset 24 of the packet structure in a6 is zero, stores half of 256 into offset 4 of the structure in a4; otherwise skips that.
- `frag_move_lsl_addq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then shifts d0 left by 8, then copies d0 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addq_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addq_bra_4`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (3 times in a row), then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addq_bra_5`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (3 times in a row), then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `copy_sprite_coordinates_to_entity`: Copies a byte from offset 27 of the structure in a6 to offset 76 of the object in a5, loads a word from offset 26 of a6, sign-extends and shifts it left by 4 bits into offset 80 of a5, then copies words from offsets 24 of a6 into offsets 7C and 7E of a5.
- `update_fragment_object_state`: Updates an object's frame counter at offset 16 and conditionally resets its animation state fields if a flag in the parent structure is set.
- `advance_fragment_animation_frame`: Advances the animation state machine for a fragment object pointed to by a5, using a parent structure in a6.
- `update_sprite_animation_state`: Calls another routine, then computes a value by ANDing bytes at offsets 19 and 55 of the structures in a6 and a5 respectively, storing the result at offset 80 of a5.
- `frag_move_eor_addi_rts`: Short code fragment that copies a fixed memory address to d7, then exclusive-ors d7 into the memory at an offset from a6, then copies the memory at an offset from a6 to d7, then adds an address to d7, then copies d7 to the memory at an offset from a6, then returns.
- `dispatch_sprite_command_packet`: Reads a command byte from offset 24 of a global structure, selects one of four entries from a jump table at offset 26 (each entry being four bytes shifted by two), and dispatches to the matching handler.
- `initialize_entry_from_input`: Stores the input word from d0 at offset 100 of a global structure, sets a flag to 1 in another structure at offset 46, then computes an index by shifting d0 right by 6 bits and uses it to look up a long value from a table pointed to by offset 60 of the first structure.
- `initialize_entry_from_input_2`: Stores the input word from d0 at offset 100 of a global structure, sets a flag to 1 in another structure at offset 46, stores the pointer from a1 at offset 68, clears the long at offset 132, and sets byte 102 to a nonzero value.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6 (4 times in a row), then returns.
- `reset_audio_and_dma_registers`: Saves a6, clears bytes at offsets 30 and 72 of a structure, calls a subroutine four times on successive data tables, then zeroes the four Amiga audio volume registers (AUD0VOL through AUD3VOL).
- `frag_movem_lea_ori_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then merges 256 into d0, then copies d0 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then returns.
- `spawn_entity_and_start_timer`: Clears entity state fields, copies sprite data from a level-type table into an entity slot selected by index, loads position values from a map structure, and optionally programs the CIA timer high/low registers with a computed interval (dividing an address by a speed value) before setting a timer-active flag.
- `frag_move_lea_subq_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then subtracts 4 from a0, then copies a0 to the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `configure_timer_and_install_interrupt`: Checks a hardware configuration byte at offset 530 of the Exec base for value 50, then tests bit 1 of a flag byte at offset 11 of a global structure to select between two timer values.
- `frag_move_tst_lea_beq_bsr_movea_rte`: Short code fragment that copies a6 to the stack, then tests a fixed memory address, then copies 8192 to a fixed memory address, then loads the address of a location in the code into a6, then tests the memory at an offset from a6, then branches if the last result was zero, then calls another routine, then copies the top of the stack to a6, then returns from the exception.
- `install_blitter_interrupt_handler`: Reads the custom chip interrupt request register and stores it at offset 14 of a global structure, saves the current blitter interrupt vector from absolute address into offset 20, then installs its own handler in that vector.
- `flush_pending_audio_dma_state`: Disables interrupts by writing a value with bit 15 clear to the interrupt enable register, calls another routine on the structure in a6, then conditionally transfers longwords from offsets 40, 20, and 32 of that structure into global variables, clearing each source after transfer.
- `frag_movem_move_and_btst_beq_bsr_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then masks d0 with a fixed memory address, then tests bit 4 of d0, then branches if the last result was zero, then calls another routine, then copies 16 to a fixed memory address, then jumps to another point in the code.
- `wait_vpos_and_trigger_audio_update`: Reads the vertical position counter register, masks it, and exits if the beam is past scanline 160 or if bit 5 of d0 is clear or if a byte at offset 38 of the structure in a6 is nonzero.

### Logistic (19xx)(Amigo)[h Legend].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_hardware_initialization_sequence`: Disables DMA and interrupts by writing to DMACON and INTENA with bit 15 set, calls an interrupt service routine, then initializes seven coprocessor-style entries in a loop by writing values at offsets 2 and 6 of each 8-byte slot.
- `run_interrupt_service_procedure`: Saves all data and address registers on the stack, then calls three subroutines in sequence.
- `frag_addi_cmpi_bne_move_rts`: Short code fragment that adds 512 to a fixed memory address, then compares a fixed memory address with 56071, then branches if the last result was not zero, then copies an address to a fixed memory address, then returns.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then copies an address to a fixed memory address, then returns.
- `frag_subi_cmpi_bne_move_rts`: Short code fragment that subtracts 512 from a fixed memory address, then compares a fixed memory address with 11015, then branches if the last result was not zero, then copies an address to a fixed memory address, then returns.
- `frag_subi_bne_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies 255 to a fixed memory address, then returns.
- `frag_move_lea_adda_dbra`: Short code fragment that copies 31 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then copies the memory at a0 to the memory at a1, then copies the memory at a0 (advancing a0) to the memory at a2, then adds 4 to a1, then adds 4 to a2, then loops back while counting down d0.
- `frag_subi_addi_cmpi_bne_move`: Short code fragment that subtracts 4 from a fixed memory address, then adds 4 to a fixed memory address, then compares a fixed memory address with an address, then branches if the last result was not zero, then copies 1721 to a fixed memory address, then compares a fixed memory address with an address, then branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_counter_values`: Increments a global variable, decrements another, compares the first with specific constants, and updates a word at a fixed address based on comparison results.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_display_flags`: Compares global variables with specific constants and sets words at fixed addresses to predefined values based on matching conditions.
- `initialize_bitmap_transfer`: Initializes bitmap transfer parameters by setting up pointers, checking a counter, performing calculations, and configuring hardware registers for graphics operations.
- `frag_subi_bne_move`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies 2 to a fixed memory address, then copies a fixed memory address to d0.
- `update_screen_coords`: Updates screen coordinate values based on input register contents and conditional comparisons, storing results to fixed memory locations.
- `initialize_audio_samples`: Searches a byte table for the smallest value, builds a pointer table by linking zeroed entries to sample addresses, sets bit 1 of a global variable, and clears several audio registers.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels`: Updates audio channel pointers and lengths in hardware registers based on a global counter, cycling through four audio channels.
- `update_object_state`: Processes object movement and state updates based on input data, including position, speed, and boundary checks.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `update_movement`: Processes movement commands based on input data, updates position and speed values in a structure, and handles boundary checks for position limits.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_main_loop`: Opens two libraries (closing one after reading its version), copies seven longwords from address 100 into a global table, saves and ORs the DMA control and interrupt enable registers with fixed masks, then calls twelve subroutines to set up display grids, blitter descriptors, level data and decompression buffers.
- `wait_for_bitmask_and_loop`: Calls another routine, stores the value 32768 at offset 150 of the structure in a6, then builds a mask of 65280 and a target of 4608 by shifting 280 left by 8.
- `wait_vblank_and_reinit_display`: Waits for vertical blank by polling bits 8 through 16 of the custom register at offset 4 until they match a target value, then clears those bits and calls a blitter routine.
- `frag_move_bra_4`: Short code fragment that copies 1 to a fixed memory address, then jumps to another point in the code.
- `clear_counter_and_iterate_grid`: Clears a global word at offset 62E to zero, loads two data pointers into a5 and a4, then runs a nested loop of 11 by 11 iterations with coordinates starting at 16 in d2 and d3 incremented by 16 each row.
- `clear_counter_and_iterate_grid_variant`: Clears the same global word at offset 62E to zero, loads two data pointers into a5 and a4, then runs an identical nested loop of 11 by 11 iterations with coordinates starting at 16 in d2 and d3 incremented by 16.
- `frag_move_moveq_add_addq_rts`: Short code fragment that copies a location in the code to d4, then loads 0 into d0, then copies the memory at a5 (advancing a5) to d0, then adds d0 to d4, then adds 1 to a5, then loads 0 into d0, then copies the memory at a4 (advancing a4) to d0, then adds 1 to a4, then returns.
- `validate_and_map_input_code`: Tests d0 against several ranges and specific values: if between 15 and 27 inclusive it sets d0 to 39; if equal to 6 or 39 it passes through unchanged; if between 7 and 10 inclusive it also passes through.
- `setup_blitter_source_and_dest`: Computes source and destination addresses by indexing into global pointer tables using coordinates from d2 and d3, then writes them along with color constants and control values into a hardware blitter structure at offset 64 of the base in a6.
- `fill_blitter_sprite_descriptors`: Iterates over a 12-by-16 grid of cells, reading two bytes per cell from a data table and calling another routine to compute an offset into a graphics base address.
- `wait_vblank_and_set_blitter_registers`: Waits for vertical blank by polling bit 14 of the custom register at offset 2 in a6 until clear, then writes blitter control value to offset 150, sets blitter ABA/ADB registers at offsets 64 and 100, and sets offset 68 to all-ones.
- `set_copper_positions_twice`: Doubles a word index from d0, looks up an offset in a table indexed by that value, and adds it to two base pointers.
- `frag_moveq_bra`: Short code fragment that loads 0 into d2, then loads 0 into d3, then jumps to another point in the code.
- `initialize_display_grid_buffer`: Fills a 12-by-12 byte-pair buffer starting at a global data area by alternating writes of zero and 48 (ASCII '0') in a nested loop of 12 iterations each.
- `update_grid_and_set_blitter`: Increments a global counter by 8, clamping it at 143.
- `parse_level_tile_definitions`: Loops through level data reading tile type bytes and parameters, writing decoded tile entries into three separate output buffers with computed row positions derived from a countdown timer starting at 143.
- `handle_ciaa_sdr_input_events`: Reads the CIAA keyboard serial data register, transforms it with a not and rotate-right-by-one, clears the register, then dispatches on the result: value 69 triggers display reinitialization and library cleanup; values 1, 3, or 4 call a shared handler after adjusting a counter in a global variable.
- `frag_movea_move_dbra_rts`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then copies a location in the code to a2, then copies 11849 to d0, then copies the memory at a0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `frag_movea_move_dbra_rts_2`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then copies a location in the code to a2, then copies 5549 to d0, then copies the memory at a0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `set_blitter_source_dest`: Computes two source addresses by adding a constant offset of 3202 to base pointers from a table, then writes them along with control values into the blitter structure at offsets 80 and 88 of the structure in a6.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a1, then copies 135 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_movea_lea_moveq_addq_move_dbra_rts`: Short code fragment that copies a location in the code to a2, then loads the address of the memory at an offset from a2 into a2, then loads 31 into d0, then adds 2 to a2, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `frag_movea_lea_moveq_addq_clr_dbra_rts`: Short code fragment that copies a location in the code to a1, then loads the address of the memory at an offset from a1 into a1, then loads 31 into d0, then adds 2 to a1, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_moveq_add_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 244 to d0, then copies 200 to d1, then loads 0 into d2, then copies d2 to the memory at a0 (advancing a0), then adds d1 to d2, then loops back while counting down d0, then returns.
- `fill_word_table_with_offsets`: Fills a table starting at address 3ff4 with 192 longword entries arranged in 12 rows of 19.
- `fill_two_tables_with_stride`: Loops sixteen times, writing two parallel four-byte values into consecutive entries of two separate global tables starting at different offsets in chip memory.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then copies 599 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `decompress_multiple_graphic_blocks`: Calls a setup routine, then repeatedly decompresses compressed data from global source pointers into destination buffers at fixed offsets (3520, 2288, 4728, 18524, 2588, 17280) within global memory areas using a decompression routine, followed by copying the decompressed results to final destinations with specific sizes.
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one word at a time, using a dbra loop counter, and returns.
- `frag_movea_move_adda_lea_rts`: Short code fragment that copies a location in the code to a0, then copies a0 to a fixed memory address (2 times in a row), then adds 48000 to a0, then copies a0 to a fixed memory address, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then copies a0 to a fixed memory address, then returns.
- `decompress_block_and_call_graphics_method`: Calls a setup routine, then copies compressed data from one global pointer to another using a copy routine with size 5161, decompresses a block into a buffer at offset 10324 within a global area, calls a post-processing routine, loads two longwords from global variables into d0 and d1, then calls a method at offset 52 of a graphics-library structure pointed to by a global pointer.
- `configure_graphics_resource`: Calls four methods through a dispatch table pointer loaded from a global address: first method 72 with argument 0, then method 52 with two arguments loaded from global variables at offsets 2080 and 2076, then method 72 again with argument 64, and finally method 44 with argument 0.
- `frag_lea_bsr_movea_rts`: Short code fragment that loads the address of a location in the code into a4, then calls another routine, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a1, then copies a location in the code to a2, then calls another routine, then returns.
- `copy_strided_word_columns`: Copies data from a source array in a0 to a destination array in a1 using a strided access pattern.
- `check_cia_and_set_interrupt`: Writes value 33792 to offset 150 of the structure in a6, then masks bits from offset 4 and compares against 65280 shifted left by 8.
- `frag_move_movea_jsr_rte`: Short code fragment that copies a1 to the stack, then copies a location in the code to a1, then calls another routine, then copies the top of the stack to a1, then copies 32 to a fixed memory address, then returns from the exception.
- `load_sprite_data_from_table`: Checks a flag byte in a global variable; if zero it sets the flag to 1 and loads sprite data from one table, otherwise it clears the flag and loads from another table.
- `compute_scroll_position_and_set_display`: Calls a scroll-offset computation routine, clamps the vertical result in d3 to a maximum of 221, stores both coordinates into a structure at offsets 2 and 4, then computes a bitplane offset by indexing a lookup table with the doubled and quadrupled y-coordinate.
- `run_main_loop_with_input`: Checks a global flag; if set, initializes display via virtual method table calls, enters a loop that waits for vertical blank by polling bit 14 of the custom registers at offset 2 in a6, sets blitter control at offset 150, reads and decodes a key from CIAA serial data register, and branches on scan codes 80 or 81 to perform screen transitions with further blitter waits and display updates.
- `frag_lea_moveq_move_dbra_clr_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 45 into d0, then loads 9 into d1, then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d1, then clears a fixed memory address, then returns.
- `read_keyboard_and_append_char`: Reads the CIAA serial data register, inverts and rotates right by 1 to decode a key scan code, then clears the register.
- `find_matching_entry_in_table`: Searches through 40 entries of a table pointed to by a global pointer, comparing each entry's first 10 bytes (two longwords and one word) against a reference buffer in a1.
- `wait_vblank_and_configure_blitter`: Writes decimal 33792 to the blitter control register at offset 150 of the structure in a6, then polls bit 14 of the custom registers at offset 2 in a6 until vertical blank is reached.
- `wait_vblank_and_set_blitter_for_strip`: Waits for vertical blank by polling bit 14 of the custom register at offset 2 in a6, then writes blitter control value to offset 150, sets blitter ABA/ADB registers at offsets 64 and 100, and prepares two source pointers from global addresses incremented by 2.
- `set_blitter_position_from_index`: Uses an index in d0 multiplied by 4 to look up a longword offset from a table in a5, then adds that offset to base addresses in a1 and a2 to compute two source pointers.
- `process_map_tile_commands`: Iterates through a command stream pointed to by a global pointer, interpreting opcodes 4659 (set blit mask), 4660 (skip), and 4661 (end).
- `send_single_blit_command`: Computes a chip memory address from coordinates in d0 and an index in d1 via a lookup table, then writes blitter command words to the structure at offset 64 of a6 after waiting for bit 14 of the status register at offset 2.
- `frag_cmpi_beq_rts_moveq`: Short code fragment that compares d4 with 0, then branches if the last result was zero, then compares d4 with 14, then branches if the last result was zero, then returns, then loads 0 into d5, then returns.
- `frag_cmpi_blt_bgt_move_moveq_rts`: Short code fragment that compares d4 with 11, then branches if the comparison was less, then compares d4 with 13, then branches if the comparison was greater, then copies 1 to a fixed memory address, then loads 0 into d5, then returns.
- `frag_cmpi_beq_blt_bgt_moveq_rts`: Short code fragment that compares d4 with 39, then branches if the last result was zero, then compares d4 with 7, then branches if the comparison was less, then compares d4 with 10, then branches if the comparison was greater, then loads 0 into d5, then returns.
- `frag_cmpi_beq_rts_moveq_2`: Short code fragment that compares d4 with 0, then branches if the last result was zero, then returns, then loads 255 into d5, then returns.
- `frag_cmpi_blt_bgt_moveq_rts`: Short code fragment that compares d4 with 15, then branches if the comparison was less, then compares d4 with 27, then branches if the comparison was greater, then loads 0 into d5, then returns.
- `frag_cmpi_beq_rts_moveq_3`: Short code fragment that compares d4 with 0, then branches if the last result was zero, then returns, then loads 0 into d5, then returns.
- `frag_tst_bne_rts_moveq`: Short code fragment that tests d2, then branches if the last result was not zero, then returns, then loads 2 into d5, then returns.
- `frag_cmpi_beq_rts_moveq_4`: Short code fragment that compares d4 with 11, then branches if the last result was zero, then returns, then loads 0 into d5, then returns.
- `frag_cmpi_bne_moveq_rts`: Short code fragment that compares d4 with 148, then branches if the last result was not zero, then loads 0 into d5, then returns (2 times in a row).
- `process_tile_destruction_events`: Reads two tile coordinates from global variables, looks up each tile's type byte in a 24-byte-stride map table, and dispatches destruction behavior based on the old tile type: clearing counters, decrementing timers, setting replacement tiles, or triggering chained events.
- `frag_move_addq_bra_6`: Short code fragment that copies 1 to a fixed memory address, then adds 4 to a7, then jumps to another point in the code.
- `frag_bra_84`: Short code fragment that jumps to another point in the code.
- `frag_move_beq_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies d0 to a fixed memory address, then returns.
- `send_triple_blit_command`: Computes a chip memory address from coordinates in d0 and d1 using a lookup table, then issues three consecutive blitter commands to the structure at offset 64 of a6, each time waiting for bit 14 of the status register at offset 2 before writing.
- `frag_lea_cmpi_beq_move_bra_rts`: Short code fragment that loads the address of a location in the code into a1, then compares the memory at a1 with 65535, then branches if the last result was zero, then copies 1 to the memory at an offset from a1, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code, then returns.
- `process_entity_blit_queue`: Loops up to 32 times over a queue structure starting at a global address, reading x and y coordinates from bytes at offsets 0 and 1.
- `process_linked_list_blit_entries`: Walks a linked list of entries starting at a global address, checking for a sentinel value of negative one at offset 0.
- `frag_moveq_move_beq_bra`: Short code fragment that loads 48 into d6, then loads 16 into d7, then copies a location in the code to d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_moveq_move_beq_bra_2`: Short code fragment that loads 48 into d6, then loads 16 into d7, then copies a location in the code to d0, then branches if the last result was zero, then jumps to another point in the code.
- `update_movement_state_flags`: Checks a counter at offset 16 of a3 against 90 and a flag at offset 18; if conditions are met it increments the counter by 6, calls a function through a global pointer table with argument 6, sets the flag at offset 19, then calls two subroutines.
- `reverse_movement_state_flags`: Clears the flag at offset 18 of a3, then checks the counter at offset 16; if nonzero it decrements by 6, calls a function through a global pointer table with argument 5, sets the flag at offset 19, and calls a subroutine.
- `frag_clr_bsr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a3, then calls another routine, then tests d2, then branches if the last result was zero, then returns.
- `frag_clr_moveq_bsr_move_subq_rts`: Short code fragment that clears the memory at an offset from a3, then loads 2 into d3, then calls another routine, then copies the memory at a1 to d2, then subtracts 3 from d2, then loads 0 into d3, then copies 200 to d4, then loads 2 into d5, then calls another routine, then returns.
- `frag_clr_moveq_bsr_move_rts`: Short code fragment that clears the memory at an offset from a3, then loads 2 into d3, then calls another routine, then loads 3 into d2, then copies 200 to d3, then loads 0 into d4, then loads 2 into d5, then calls another routine, then returns.
- `replace_matching_grid_bytes`: Loops over a grid of 24-byte entries indexed by d5, comparing the byte at offset 0 and offset 24 of each entry against d3; when a match is found it writes d4 into that position, clears the adjacent flag byte at offsets 1 or 25 if nonzero, and calls another routine when d4 equals decimal 201.
- `encode_position_to_grid_bytes`: Subtracts a global base address from a2, divides the result by 24 using unsigned division, then extracts the quotient and remainder to produce two byte values.
- `frag_lea_adda_move_rts`: Short code fragment that loads the address of a location in the code into a1, then adds d0 to a1, then copies the memory at a1 (advancing a1) to a fixed memory address, then loads the address of a location in the code into a2, then adds the memory at a1 (advancing a1) to a2, then copies a2 to the memory at an offset from a3, then copies the memory at a1 (advancing a1) to d6, then returns.
- `frag_lea_adda_move_rts_2`: Short code fragment that loads the address of a location in the code into a1, then adds d0 to a1, then copies the memory at a1 (advancing a1) to a fixed memory address, then loads the address of a location in the code into a2, then adds the memory at a1 (advancing a1) to a2, then copies a2 to the memory at an offset from a3, then returns.
- `advance_tile_animation_phase_one`: Tests a byte at offset 3 of the structure in a3; if nonzero, checks bit 7 of the byte at offset 19.
- `frag_moveq_bsr_rts`: Short code fragment that loads 3 into d3, then loads 1 into d4, then loads 1 into d5, then calls another routine (2 times in a row), then returns.
- `frag_moveq_bsr_bset_rts`: Short code fragment that loads 1 into d6, then calls another routine, then loads 1 into d6, then calls another routine, then loads 16 into d6, then loads 16 into d7, then sets bit 7 of the memory at an offset from a3, then returns.
- `frag_moveq_bsr_rts_2`: Short code fragment that loads 16 into d6, then loads 16 into d7, then calls another routine, then returns.
- `advance_tile_animation_phase_two`: Tests a byte at offset 3 of the structure in a3; if nonzero, checks bit 7 of the byte at offset 19.
- `frag_moveq_bsr_rts_3`: Short code fragment that loads 3 into d3, then loads 1 into d4, then loads 0 into d5, then calls another routine (2 times in a row), then returns.
- `frag_moveq_bsr_bset_rts_2`: Short code fragment that loads 0 into d6, then calls another routine, then loads 0 into d6, then calls another routine, then loads 16 into d6, then loads 16 into d7, then sets bit 7 of the memory at an offset from a3, then returns.
- `frag_moveq_bsr_rts_4`: Short code fragment that loads 16 into d6, then loads 16 into d7, then calls another routine, then returns.
- `scan_tile_map_and_update_row`: Computes an index from the column byte at offset 0 and row byte at offset 1 of the structure in a3, scaled by decimal 24, then loops up to the count in d5 scanning pairs of bytes in a table for a nonzero flag or a value equal to decimal 28.
- `increment_row_and_scroll`: Increments a counter byte at offset 18 of the structure in a3; if that counter reaches decimal 16 it adds d4 to the byte at offset 1, copies d5 into d6, and calls another routine, then computes a value from the counter and d4 sign for further processing.
- `tiny_add_rts`: Small routine of 2 instructions that adds d0 to d7, then returns.
- `tiny_moveq_moveq_rts`: Small routine of 3 instructions that loads 16 into d6, then loads 16 into d7, then returns.
- `initialize_tile_map_entries`: Clears flags at offsets 3 and 18 of a3 and masks offset 19 with decimal 192, then calls a subroutine.
- `clear_tile_map_rows_columns`: Reads the byte at offset 16 of the structure in a3; if nonzero it decrements it by one and calls another routine with d0 as index and d2 set to zero, then repeats the same process for the byte at offset 17 with d2 set to decimal 16.
- `send_single_faded_blit_command`: Multiplies d0 by 20 to index into a global table, reads a word from offset 18 of that entry and doubles it to compute an address offset.
- `clear_and_send_grid_blit_commands`: Calls a subroutine, then loops over a tile table using d6 as counter, copying bytes from offset 25 into a buffer at offset 16 of a3 and clearing words at offsets 0, 24, and 48 when they do not equal 28.
- `frag_moveq_move_add_mulu_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then copies the memory at a3 to d0, then copies the memory at an offset from a3 to d1, then adds d3 to d0, then multiplies d1 by 24 (unsigned), then adds d0 to d0, then adds d0 to d1, then returns.
- `parse_record_type_flags`: Loops 143 times reading pairs of bytes from a data table pointed to by a1; for each pair, if the second byte is nonzero and the first byte is between 7 and 10 inclusive, sets a byte value of 1 at an index computed as (first byte minus 7) in a global flag array cleared before the loop.
- `check_joystick_trigger_collision`: Tests bit 6 of CIAA_PRA to detect a fire-button press.
- `render_numeric_display_values`: Reads several global word and byte values, divides them by decimal 100 and decimal 10 to extract digit pairs, and calls a display routine for each digit at fixed screen coordinates; then sets blit parameters in the structure at a6 including source addresses indexed by a global selector and writes display-list commands through a0.
- `build_display_list_node`: Computes a source address from a lookup table and a row offset, then writes a display-list move instruction into the structure at a6 with control word 33792 (or 1024 if bit 14 of a flag byte is clear), setting modulo, color, and pointer fields.
- `compute_clamped_scroll_offset`: Reads a 16-bit word from offset 10 of the structure in a6, splits it into two signed bytes, subtracts corresponding reference values from a global table, wraps each result to the range -128 to 127, then shifts right by one preserving sign.
- `frag_add_lea_move_rts`: Short code fragment that adds d0 to d0 (2 times in a row), then loads the address of a location in the code into a1, then copies an indexed entry from a1 to d0, then returns.
- `process_display_command_list`: Walks a command list pointed to by a global pointer, decrementing a global countdown counter first; if the counter reaches zero it processes commands from the list.
- `queue_single_display_command`: Checks a global countdown word and if nonzero clears it, then builds a three-word command block from a static data table by writing a zero word, copying a long from the table, and storing the table address, before calling the display command processor.
- `queue_display_command_block`: Compares a global byte against decimal 34 and exits early if it is greater or equal.
- `queue_two_display_commands`: Contains two sequential blocks that each check the same global countdown word; if nonzero they clear it, build a three-word command block from one of two different static data tables by writing a zero word, copying a long, and storing the table address, then call the display command processor after each block.
- `convert_counter_to_decimal_digits`: Reads a byte from a global variable, adds two, divides by ten using unsigned division, and converts the quotient and remainder to ASCII digit characters stored at a fixed buffer.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a location in the code into a2, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2) (3 times in a row), then returns.
- `reload_gfx_library_reinit_chip`: Opens a graphics library, saves and closes it, then waits for vertical blank by polling VPOSR until bits 8-16 equal 255.
- `decompress_lz_stream_block`: Decompresses one block of data from an arithmetic-coded bit stream into a backward-growing output buffer pointed to by a2.
- `read_n_bits_from_stream`: Reads a count of bits from a stream of 32-bit words, accumulating them into a word one bit at a time, and refills from the preceding word when the current one is used up.
- `frag_movea_move_moveq_bsr_rts`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then copies 255 to d4, then loads 10 into d6, then calls another routine, then returns.
- `frag_movea_lea_move_moveq_bsr_rts`: Short code fragment that copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a1, then copies 33 to d4, then loads 10 into d6, then calls another routine, then returns.
- `or_accumulate_block_rows`: Decrements two counters in d4 and d6, then loops over rows of a block structure pointed to by a0 and a1.
- `frag_movea_lea_move_moveq`: Short code fragment that copies a location in the code to a0, then loads the address of a location in the code into a1, then copies the memory at an offset from a1 to d1, then copies the memory at an offset from a1 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then loads 40 into d0.
- `store_incrementing_word_pairs`: Stores the low word of d1 at offset 6 of the structure in a0, then swaps d1 and stores its new low word at offset 2.
- `allocate_memory_from_table`: Saves a6 on the stack, loads the Exec base from absolute address 4, then reads a size longword from a global table at offset 612; if zero it returns.
- `free_memory_table_entries`: Walks a table starting at a fixed address, reading a size word and a pointer for each entry.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (bclr.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### Logistic (19xx)(Amigo)[h Legend].adf:Legend#unpacked

- `initialize_chip_and_install_interrupts`: Saves all registers, disables DMA and interrupts by writing 32767 to DMACON, INTENA, and INTREQ at offsets 150, 154, and 156 of the custom chip base in a5, then calls another routine.
- `copy_words_and_set_thresholds`: Copies 32 words from a source table at an absolute address into two destination tables, advancing each destination by 4 bytes per iteration and the source by 2 bytes.
- `blit_sprite_rows_to_display`: Checks a global counter and decrements a byte timer; when the timer reaches zero it reloads it with 5, then selects a source address from a base table adjusted by thresholds read from a control byte.
- `update_scroll_position_values`: Decrements a byte counter at an absolute address; when it reaches zero it reloads it with 2.
- `init_music_sample_table_2`: Scans a byte table of 128 entries starting at an offset from a0 to find the smallest value, then builds a pointer table by linking zeroed 30-entry blocks whose addresses are computed from that minimum and stored into a global pointer array.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_sprite_dma_channels`: Increments a global command counter, wrapping it to zero when it reaches a stored limit, then selects one of four sprite DMA channels by dividing the counter by three and extracting a nibble from a command descriptor byte.
- `process_sprite_dma_command`: Reads a command entry from a table indexed by a counter, extracts a sprite type index from the high nibbles of the first two bytes, looks up sprite properties (pointer, dimensions, offsets) from a descriptor table via a3, and computes DMA fetch parameters.
- `mask_and_compare_word_2`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `dispatch_command_subactions`: Reads a command type from offset 2 of the structure in a6, masks it to twelve bits, and branches on the low nibble (values zero through four) to handle different sub-operations using the parameter byte at offset 3.
