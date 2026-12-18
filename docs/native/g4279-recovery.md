# Game 4279 (logistic (19xx)(amigo)[h legend]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04279). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918080 top-level bytes in 29 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 19 raw-word lines |
| Functions named and described | pass, 329 of 329 named (0 author symbols), 329 of 329 described (180 by rule, 136 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3701 of 3701 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 63196 bytes, 10 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6833 of 6833 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 104063 |
| code | 16028 |
| data | 130679 |
| padding | 3758 |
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
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3151 | 117 |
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
- runtime segment an address (play-lgpc02): 2111 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:Legend: crunched executable unpacked with ancient scan (emu (own depacker stub), 35876 -> 63196 bytes), 17 of 17 windows confirmed in reference RAM, loaded at an address: recovered as u8
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: runtime segment an address +26A, runtime segment an address (play-lgpc01) +2A, runtime segment an address (play-lgpc01) +3E, runtime segment an address +56
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address): both forms recovered; writer: runtime segment an address +56, runtime segment an address +42, logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:Legend#unpacked +292, logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:Legend#unpacked +2A6
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 address, 1 call target, 1 immediate
- logistic (19xx)(amigo)[h legend]/Logistic (19xx)(Amigo)[h Legend].adf:Legend: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 63196 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_hardware_dma` (runtime segment an address (play-lgpc02)): Initializes Amiga hardware registers including DMA control and interrupt settings, performs several library function calls to open and close libraries, and manages video synchronization loops with custom register polling. Kind: disk hardware check. Pass path: CIAB_PRB is manipulated in a way that suggests a hardware-based verification (e.g., checking for specific hardware state or presence of a device like a colour card or custom hardware), and the routine initializes DMA and performs hardware r.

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

- `initialize_system_state_2`: Initializes system hardware registers including DMA control and interrupt settings, configures display parameters by polling vertical retrace positions, and sets up coprocessor pointers and bitplane configurations.
- `configure_rendering_loop`: Configures hardware rendering parameters by setting specific register values and performing bit manipulation operations.
- `initialize_system_state`: Configures hardware registers and initializes global variables based on system status checks, performing multiple subroutine calls and conditional loops before setting up graphics and memory structures.
- `frag_move_bra_4`: Short code fragment that copies 1 to a fixed memory address, then jumps to another point in the code.
- `initialize_graphics_loop`: Initializes graphics state and performs a nested loop of operations, clearing a global variable and calling multiple routines with incrementing parameters.
- `setup_graphics_loop`: Sets up graphics parameters and executes a nested loop of operations, clearing a global variable and calling multiple routines with incrementing parameters.
- `frag_move_moveq_add_addq_rts`: Short code fragment that copies a location in the code to d4, then loads 0 into d0, then copies the memory at a5 (advancing a5) to d0, then adds d0 to d4, then adds 1 to a5, then loads 0 into d0, then copies the memory at a4 (advancing a4) to d0, then adds 1 to a4, then returns.
- `normalize_input`: Checks if the input byte in register d0 is within specific ranges and sets it to 39 if it falls outside those ranges, otherwise it returns immediately.
- `setup_graphics`: Performs graphics setup operations including calculating addresses from table lookups, configuring hardware registers, and setting up multiple data structures in a global area based on input parameters.
- `update_tile_graphics`: Processes tile data from a table, calculates graphics addresses based on coordinates, and updates graphic structures with calculated values for display.
- `configure_hardware_registers`: Configures hardware registers based on status flags, performs several memory writes to specific offsets, and executes a loop of subroutines with varying parameters.
- `update_coordinates`: Calculates and stores updated coordinates based on input values and table lookups, then sets specific status flags and updates memory locations with calculated values.
- `frag_moveq_bra`: Short code fragment that loads 0 into d2, then loads 0 into d3, then jumps to another point in the code.
- `initialize_buffer`: Populates a buffer with sequential byte values starting from zero, writes specific constants to the buffer, and clears and sets word values at a fixed location.
- `process_data_loop`: Processes data in a loop by reading bytes from a buffer, modifying them based on comparison results, updating counters, and performing calculations before storing final values to memory locations.
- `process_tile_data`: Reads tile information from a data stream, processes coordinates and attributes, and writes structured output data to three separate buffers.
- `process_input_byte`: Reads a byte from the keyboard serial register, processes it based on specific values, updates global variables accordingly, and performs conditional operations including clearing registers and calling other routines.
- `frag_movea_move_dbra_rts`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then copies a location in the code to a2, then copies 11849 to d0, then copies the memory at a0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `frag_movea_move_dbra_rts_2`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then copies a location in the code to a2, then copies 5549 to d0, then copies the memory at a0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `initialize_render_state`: Sets up rendering parameters and copies vertex data to a structure, with conditional branching based on a status bit.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a1, then copies 135 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_movea_lea_moveq_addq_move_dbra_rts`: Short code fragment that copies a location in the code to a2, then loads the address of the memory at an offset from a2 into a2, then loads 31 into d0, then adds 2 to a2, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `frag_movea_lea_moveq_addq_clr_dbra_rts`: Short code fragment that copies a location in the code to a1, then loads the address of the memory at an offset from a1 into a1, then loads 31 into d0, then adds 2 to a1, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_moveq_add_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 244 to d0, then copies 200 to d1, then loads 0 into d2, then copies d2 to the memory at a0 (advancing a0), then adds d1 to d2, then loops back while counting down d0, then returns.
- `fill_vertex_table`: Populates a table of vertex coordinates by incrementing values in a loop with specific step sizes.
- `fill_matrix_table`: Writes matrix data to two memory locations while incrementing values in a loop with a fixed step.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then copies 599 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `copy_multiple_blocks`: Copies multiple memory blocks between different locations using various routines, performing several operations including memory copying and subroutine calls.
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one word at a time, using a dbra loop counter, and returns.
- `frag_movea_move_adda_lea_rts`: Short code fragment that copies a location in the code to a0, then copies a0 to a fixed memory address (2 times in a row), then adds 48000 to a0, then copies a0 to a fixed memory address, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then copies a0 to a fixed memory address, then returns.
- `setup_and_execute`: Initializes data structures and performs a series of memory operations before calling a function through an indirect pointer.
- `execute_render_commands`: Calls several functions through function pointers with different parameters, performing various rendering operations.
- `frag_lea_bsr_movea_rts`: Short code fragment that loads the address of a location in the code into a4, then calls another routine, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a1, then copies a location in the code to a2, then calls another routine, then returns.
- `copy_vertex_data`: Copies vertex data from one memory location to another in a structured pattern using indexed addressing.
- `set_display_flags_2`: Checks a condition based on data at offset 4 of the structure in a6 and updates flags in the structure at offsets 150 and 154 accordingly, then returns.
- `frag_move_movea_jsr_rte`: Short code fragment that copies a1 to the stack, then copies a location in the code to a1, then calls another routine, then copies the top of the stack to a1, then copies 32 to a fixed memory address, then returns from the exception.
- `process_render_queue`: Processes a render queue by iterating through data structures, performing calculations, and updating rendering parameters.
- `update_coordinates_and_render`: Updates coordinate values based on input parameters, performs bit manipulation to calculate offsets, and stores calculated values in multiple memory locations for rendering.
- `handle_input_and_render`: Processes keyboard input from the serial register, updates game state flags based on input values, and configures hardware rendering parameters.
- `frag_lea_moveq_move_dbra_clr_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 45 into d0, then loads 9 into d1, then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d1, then clears a fixed memory address, then returns.
- `process_keyboard_input`: Reads a byte from the keyboard serial register, processes it based on specific conditions, and updates a character buffer and a counter accordingly.
- `compare_vertex_data`: Compares vertex data between two memory locations using multiple comparison instructions and sets a flag based on the result.
- `setup_hardware_registers`: Configures hardware registers by setting a word value at offset 96 of a structure, then conditionally branches based on a bit test of another structure field.
- `setup_render_parameters_2`: Configures rendering parameters by setting hardware registers, performing calculations with loop counters, and executing a sequence of subroutines with incrementing parameters.
- `setup_render_transform`: Calculates transform values from a table, adds offsets to pointers, and configures rendering parameters for a display operation.
- `update_position_data`: Processes position coordinates and updates global variables based on comparison results, then stores calculated values in memory locations pointed to by a6.
- `store_position_data`: Calculates a position value from input coordinates and stores it at the memory location pointed to by a0, then updates a2 with the calculated offset.
- `frag_cmpi_beq_rts_moveq`: Short code fragment that compares d4 with 0, then branches if the last result was zero, then compares d4 with 14, then branches if the last result was zero, then returns, then loads 0 into d5, then returns.
- `frag_cmpi_blt_bgt_move_moveq_rts`: Short code fragment that compares d4 with 11, then branches if the comparison was less, then compares d4 with 13, then branches if the comparison was greater, then copies 1 to a fixed memory address, then loads 0 into d5, then returns.
- `frag_cmpi_beq_blt_bgt_moveq_rts`: Short code fragment that compares d4 with 39, then branches if the last result was zero, then compares d4 with 7, then branches if the comparison was less, then compares d4 with 10, then branches if the comparison was greater, then loads 0 into d5, then returns.
- `frag_cmpi_beq_rts_moveq_2`: Short code fragment that compares d4 with 0, then branches if the last result was zero, then returns, then loads 255 into d5, then returns.
- `frag_cmpi_blt_bgt_moveq_rts`: Short code fragment that compares d4 with 15, then branches if the comparison was less, then compares d4 with 27, then branches if the comparison was greater, then loads 0 into d5, then returns.
- `frag_cmpi_beq_rts_moveq_3`: Short code fragment that compares d4 with 0, then branches if the last result was zero, then returns, then loads 0 into d5, then returns.
- `frag_tst_bne_rts_moveq`: Short code fragment that tests d2, then branches if the last result was not zero, then returns, then loads 2 into d5, then returns.
- `frag_cmpi_beq_rts_moveq_4`: Short code fragment that compares d4 with 11, then branches if the last result was zero, then returns, then loads 0 into d5, then returns.
- `frag_cmpi_bne_moveq_rts`: Short code fragment that compares d4 with 148, then branches if the last result was not zero, then loads 0 into d5, then returns (2 times in a row).
- `initialize_rendering_2`: Sets up rendering parameters for multiple objects by calculating positions and storing them in a structure at a6, including coordinates and type information.
- `frag_move_addq_bra_6`: Short code fragment that copies 1 to a fixed memory address, then adds 4 to a7, then jumps to another point in the code.
- `frag_bra_84`: Short code fragment that jumps to another point in the code.
- `frag_move_beq_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies d0 to a fixed memory address, then returns.
- `initialize_rendering`: Sets up rendering parameters for multiple objects by calculating positions and storing them in a structure at a6, including coordinates and flags.
- `frag_lea_cmpi_beq_move_bra_rts`: Short code fragment that loads the address of a location in the code into a1, then compares the memory at a1 with 65535, then branches if the last result was zero, then copies 1 to the memory at an offset from a1, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code, then returns.
- `process_object_update`: Updates object state by incrementing counters, calculating positions, and storing rendering data for multiple objects in a loop that processes up to 32 entries.
- `execute_object_action`: Executes an action routine from a function pointer, calculates position data, and stores rendering parameters including coordinates and object state information.
- `frag_moveq_move_beq_bra`: Short code fragment that loads 48 into d6, then loads 16 into d7, then copies a location in the code to d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_moveq_move_beq_bra_2`: Short code fragment that loads 48 into d6, then loads 16 into d7, then copies a location in the code to d0, then branches if the last result was zero, then jumps to another point in the code.
- `update_animation_state`: Updates animation counters and state flags for objects, calls external routines to handle animation logic, and manages conditional state transitions based on various criteria.
- `reset_animation_counter`: Resets animation counters and state flags for objects, calls external routines to handle animation logic, and manages conditional state transitions based on various criteria.
- `frag_clr_bsr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a3, then calls another routine, then tests d2, then branches if the last result was zero, then returns.
- `frag_clr_moveq_bsr_move_subq_rts`: Short code fragment that clears the memory at an offset from a3, then loads 2 into d3, then calls another routine, then copies the memory at a1 to d2, then subtracts 3 from d2, then loads 0 into d3, then copies 200 to d4, then loads 2 into d5, then calls another routine, then returns.
- `frag_clr_moveq_bsr_move_rts`: Short code fragment that clears the memory at an offset from a3, then loads 2 into d3, then calls another routine, then loads 3 into d2, then copies 200 to d3, then loads 0 into d4, then loads 2 into d5, then calls another routine, then returns.
- `clear_flag_and_update_tile`: Clears a byte at offset 3 of the structure pointed to by a3, then calls a helper routine with d3 set to -1.
- `frag_clr_moveq_bsr_move_rts_2`: Short code fragment that clears the memory at an offset from a3, then loads 255 into d3, then calls frag_moveq_move_add_mulu_rts, then loads 3 into d2, then copies 201 to d3, then loads 0 into d4, then loads 254 into d5, then calls update_tile_state, then returns.
- `update_tile_state`: Updates tile state information by checking and modifying byte values at specific memory offsets based on comparison results, then calls another routine to process the data.
- `calculate_and_store_coordinates`: Calculates coordinate values from input data using division and bit manipulation, then stores these values in a memory buffer with additional flags and metadata.
- `frag_lea_adda_move_rts`: Short code fragment that loads the address of a location in the code into a1, then adds d0 to a1, then copies the memory at a1 (advancing a1) to a fixed memory address, then loads the address of a location in the code into a2, then adds the memory at a1 (advancing a1) to a2, then copies a2 to the memory at an offset from a3, then copies the memory at a1 (advancing a1) to d6, then returns.
- `frag_lea_adda_move_rts_2`: Short code fragment that loads the address of a location in the code into a1, then adds d0 to a1, then copies the memory at a1 (advancing a1) to a fixed memory address, then loads the address of a location in the code into a2, then adds the memory at a1 (advancing a1) to a2, then copies a2 to the memory at an offset from a3, then returns.
- `update_object_state_2`: Checks object state flags and updates counters in a structure, performing conditional operations based on bit tests.
- `frag_moveq_bsr_rts`: Short code fragment that loads 3 into d3, then loads 1 into d4, then loads 1 into d5, then calls another routine (2 times in a row), then returns.
- `frag_moveq_bsr_bset_rts`: Short code fragment that loads 1 into d6, then calls another routine, then loads 1 into d6, then calls another routine, then loads 16 into d6, then loads 16 into d7, then sets bit 7 of the memory at an offset from a3, then returns.
- `frag_moveq_bsr_rts_2`: Short code fragment that loads 16 into d6, then loads 16 into d7, then calls another routine, then returns.
- `update_object_state_2_2`: Similar to the previous routine, this updates object state flags and counters based on bit tests and conditional comparisons.
- `frag_moveq_bsr_rts_3`: Short code fragment that loads 3 into d3, then loads 1 into d4, then loads 0 into d5, then calls another routine (2 times in a row), then returns.
- `frag_moveq_bsr_bset_rts_2`: Short code fragment that loads 0 into d6, then calls another routine, then loads 0 into d6, then calls another routine, then loads 16 into d6, then loads 16 into d7, then sets bit 7 of the memory at an offset from a3, then returns.
- `frag_moveq_bsr_rts_4`: Short code fragment that loads 16 into d6, then loads 16 into d7, then calls another routine, then returns.
- `process_tile_data_2`: Processes tile data by calculating offsets, testing byte values in a table, and updating flags or performing conditional operations based on comparison results.
- `increment_counter`: Increments a counter value in a structure and performs conditional updates to other data elements when the counter exceeds a threshold value.
- `tiny_add_rts`: Small routine of 2 instructions that adds d0 to d7, then returns.
- `tiny_moveq_moveq_rts`: Small routine of 3 instructions that loads 16 into d6, then loads 16 into d7, then returns.
- `update_tile_data`: Clears and updates tile state information for multiple entries, setting specific byte values in a data structure based on input parameters and conditional logic.
- `process_object_data`: Reads two bytes from offsets 16 and 17 of a structure in a3, decrements the first value if non-zero, and calls another routine with specific parameters; returns the second byte value.
- `calculate_object_position`: Calculates object position coordinates using multiplication and addition operations, then stores rendering parameters including coordinates and flags for object rendering.
- `process_tile_operations`: Processes tile data by clearing specific values in a structure, calculating position coordinates, and storing rendering parameters for multiple objects with conditional logic.
- `frag_moveq_move_add_mulu_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then copies the memory at a3 to d0, then copies the memory at an offset from a3 to d1, then adds d3 to d0, then multiplies d1 by 24 (unsigned), then adds d0 to d0, then adds d0 to d1, then returns.
- `initialize_character_map`: Clears a global variable and processes bytes from a table, setting specific bits in the global variable based on byte values in a range.
- `check_input_and_dispatch`: Reads joystick status from a hardware register, updates a global variable based on fire button state, and dispatches to a routine using indexed table lookup when conditions are met.
- `initialize_rendering_3`: Initializes rendering parameters by setting up graphics data and coordinates, writing values to a structure at a specific memory location based on calculations from global variables.
- `setup_render_parameters`: Sets up rendering parameters including graphics data and coordinates, writing values to a structure at a specific memory location based on input parameters.
- `update_global_coordinates`: Updates a global variable with a word value from a specific offset in a structure, performing bit manipulation operations on the input values before storing.
- `frag_add_lea_move_rts`: Short code fragment that adds d0 to d0 (2 times in a row), then loads the address of a location in the code into a1, then copies an indexed entry from a1 to d0, then returns.
- `update_animation_state_2`: Updates animation state variables based on data from a buffer, modifies global counters and flags, and performs conditional rendering setup operations.
- `initialize_animation`: Initializes animation state variables by clearing flags and copying data from buffer locations to specific memory addresses before calling another routine.
- `update_animation_buffers`: Updates animation state by checking a global counter value, clearing and copying data between buffers when the counter is below a threshold, then calling another routine.
- `configure_animation`: Configures animation state variables by clearing flags and copying data from buffer locations to specific memory addresses before calling another routine, with different buffer offsets in each execution path.
- `format_number_string`: Converts a byte value from a global variable into a two-digit decimal string representation and stores it at a fixed memory location.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a location in the code into a2, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2) (3 times in a row), then returns.
- `initialize_hardware_dma`: Initializes Amiga hardware registers including DMA control and interrupt settings, performs several library function calls to open and close libraries, and manages video synchronization loops with custom register polling.
- `decode_bitstream`: Reads bits from a stream of 32-bit words, accumulates them into a word one bit at a time, and refills from the preceding word when needed.
- `read_n_bits_from_stream`: Reads a count of bits from a stream of 32-bit words, accumulating them into a word one bit at a time, and refills from the preceding word when the current one is used up.
- `frag_movea_move_moveq_bsr_rts`: Short code fragment that copies a location in the code to a0, then copies a location in the code to a1, then copies 255 to d4, then loads 10 into d6, then calls another routine, then returns.
- `frag_movea_lea_move_moveq_bsr_rts`: Short code fragment that copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a1, then copies 33 to d4, then loads 10 into d6, then calls another routine, then returns.
- `copy_bit_planes`: Copies bit plane data from one memory location to another through a loop, performing bitwise OR operations with multiple offsets and storing the results at corresponding locations in the destination.
- `frag_movea_lea_move_moveq`: Short code fragment that copies a location in the code to a0, then loads the address of a location in the code into a1, then copies the memory at an offset from a1 to d1, then copies the memory at an offset from a1 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then loads 40 into d0.
- `store_word_pairs`: Stores pairs of words at specific offsets in memory, using swap instructions to rearrange byte order and adding values from a register to generate the stored data.
- `allocate_and_initialize_memory`: Allocates memory blocks using the system allocator and initializes global variables with data from a table.
- `free_memory_blocks`: Frees memory blocks pointed to by entries in a table, iterating through the table until it encounters a zero entry, then returns.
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
