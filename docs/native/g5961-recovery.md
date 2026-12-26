# Game 5961 (Toyota Celica GT Rally (1991)(Gremlin)[cr SR]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05961). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (956608 top-level bytes in 47 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 15 of 15 units identical (bytes and relocations), 672 raw-word lines |
| Functions named and described | pass, 360 of 360 named (0 author symbols), 360 of 360 described (109 by rule, 212 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4745 of 4745 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 671730 bytes, 53 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11746 of 11774 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 15806 |
| code | 34868 |
| data | 635945 |
| padding | 5285 |
| unused | 264704 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:intro | 1 | 103 | 4 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:celica | 2 | 83 | 3 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9502 | 277 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 228 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 492 | 15 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:celica#unpacked | 1 | 627 | 30 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:00#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:01#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:02#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:11#unpacked (raw code file, load address unknown) | 1 | 657 | 21 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:12#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:15#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:17#unpacked (raw code file, load address unknown) | 1 | 48 | 2 |

## Cases handled

- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:00: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (100388 -> 141894 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:01: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (55348 -> 103992 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:02: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (76948 -> 127876 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:03: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (3660 -> 7696 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:04: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (6584 -> 16520 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:05: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (24476 -> 40284 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:06: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (14148 -> 27720 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:07: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (2992 -> 9874 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:08: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (6100 -> 18840 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:09: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (16528 -> 26000 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:10: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (3828 -> 10026 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:11: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (25696 -> 26982 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:11#unpacked: high-entropy data file (7.62 bits/byte), classified as packed data
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:12: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (7944 -> 32034 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:13: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (12512 -> 15302 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:14: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (14308 -> 32034 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:15: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (11428 -> 32034 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:16: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (12968 -> 32034 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:17: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (84584 -> 112532 bytes)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:18: (FUNGUS) Data Cruncher (xfd)-packed, unpacked with ancient (8136 -> 30622 bytes)
- runtime segment an address: 4104 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp-unpk03): 213 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp-unpk04): 339 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:intro: emu (own depacker stub) stream found by ancient scan (25544 -> 278483 bytes) but only 0 of 16 sampled windows are in reference RAM: not used
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:celica: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 70104 -> 94386 bytes), 40 of 40 windows confirmed in reference RAM, loaded at an address: recovered as u7
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:00#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:01#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:02#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:11#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:12#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:15#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:17#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 call target, 1 address+address, 1 address
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:intro: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- Toyota Celica GT Rally (1991)(Gremlin)[cr SR]/Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:celica: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 7 never-loaded region(s), 644748 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:intro

## Copy protection found

- `initialize_hardware_registers` (celica#unpacked): Initializes several hardware registers including DMA control, CIA port directions, and status flags, then polls a hardware input until a timeout occurs or a specific bit is set. Kind: disk hardware check. Pass path: returns sRam00010d10 + 3U when bit 5 of CIAA_PRA is clear (indicating successful disk sync or track detection).

## Functions


### Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:intro

- `unpack_bitstream_and_update_display`: Disables interrupts, calls a routine to unpack a bitstream into memory, updates four display-related memory locations with specific values, restores the original interrupt mask via hardware registers, and calls another routine before returning.
- `unpack_bitstream`: Processes a bitstream by rotating values and updating a display buffer, handling conditional shifts and recursive operations based on bit patterns.
- `rotate_and_return_value`: Moves a value to a hardware register, rotates a longword right by one bit, and returns the rotated value with the high bit set.
- `recursive_bit_shift_and_process`: Performs bit shifting operations on input data, recursively calls another routine when certain conditions are met, and processes results through a loop that continues until a counter reaches zero.

### Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:celica

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_track_segment_pointers`: Decrements a countdown word at offset 970, then repeatedly checks bit 6 of the byte at offset 2 from a6 to initialize four track segments by storing pointer pairs (from fixed chip addresses and an offset from a global base) along with width values from a table into fields at offsets 64 through 88 of the structure in a6.
- `update_input_state`: Reads a 16-bit word from offset 12 of the structure in a6, tests individual bits and computes a parity-based byte stored to two global variables.
- `copy_sprite_data_to_vram`: Calls another routine with command 24 and value 168, then reads a global index to select an entry from a table at a fixed address.
- `interleave_bitmask_planes`: Loads two pairs of pointers from globals at offsets 504 and 508, then performs a nested loop over 40 outer iterations and 200 inner iterations.
- `initialize_and_fill_table`: Writes three fixed 32-bit constants to a local table area, then loads a pointer from a global at offset 504 and adds 40 to it.
- `check_and_modify_flags`: Saves all registers, calls another routine, then tests a global byte flag.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a4, then returns.
- `configure_hardware_and_wait`: Sets up CIAA and CIAB data direction registers, writes 33296 to DMACON, sets CIAB_PRB to 255 then clears bit 7 and a variable bit derived from offset 2 of the structure in a4.
- `frag_move_st_addq_bclr_bset_rts`: Short code fragment that copies d0 to the stack, then sets the memory at a5 to all ones, then copies the memory at an offset from a4 to d0, then adds 3 to d0, then clears bit d0 of the memory at a5, then sets bit d0 of the memory at a5, then copies the top of the stack to d0, then returns.
- `load_and_validate_track_segment`: Validates that the index in d0 is non-negative and does not exceed the bound at offset 90 of the structure in a4, divides it by 11 to get a track number, and if it differs from the current track stored at offset 16, reloads track data by calling several subroutines on the buffer at offset 28.
- `frag_tst_bpl_bset_btst_beq_bsr_bra_clr`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not negative, then sets bit 1 of the memory at a5, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears the memory at an offset from a4, then returns.
- `update_direction_and_step`: Reads a 16-bit value from offset 16 of the structure in a4, tests its least significant bit to set or clear bit 2 in the byte at a5.
- `frag_move_bclr_bset_dbra_st_rts`: Short code fragment that copies d7 to the stack, then clears bit 0 of the memory at a5, then sets bit 0 of the memory at a5, then copies the memory at an offset from a4 to d7, then loops back while counting down d7, then sets the memory at an offset from a4 to all ones, then copies the top of the stack to d7, then returns.
- `frag_tst_beq_move_dbra_sf_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then copies d7 to the stack, then copies the memory at an offset from a4 to d7, then loops back while counting down d7, then clears the memory at an offset from a4, then copies the top of the stack to d7, then returns.
- `load_and_validate_track_data`: Loops up to 12 times calling three subroutines on the buffer at offset 28 from a4, checking for a negative result; on success it stores a byte at offset 25 and computes two word values by multiplying counts by 1088 into offsets 34 through 38 of the structure in a4, or returns negative four if all iterations fail.
- `set_blitter_registers`: Tests a word in d0 and if nonzero writes several values to hardware registers through a6: sets offset 36 to 16384, writes 32512 then 34048 to offset 158, copies a word from offset 26 of the structure in a4 to offset 126, stores a0 as a long at offset 32, and finally writes a computed value (d0 shifted right by 1 plus 32769) to offset 36 twice.
- `frag_move_btst_bne_subq_movea_moveq_rts`: Short code fragment that copies 2 to the memory at an offset from a6, then copies an address to d0, then tests bit 1 of the memory at an offset from a6, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then copies the memory at an offset from a4 to a7, then copies 16384 to the memory at an offset from a6, then loads 253 into d0, then returns.
- `frag_movea_moveq_clr_lea_dbra_rts`: Short code fragment that copies the memory at an offset from a4 to a0, then loads 10 into d0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `decrypt_and_verify_track_blocks`: Loops decrementing d7, calling a checksum routine on blocks from the buffer at offset 28 from a4, then XOR-decrypts 128 longwords at offset 50 using a mask in d5 and verifies the result; on success it stores the block pointer into a table indexed by a counter at offset 25 of a4 and advances an offset field.
- `validate_checksum_and_header`: Reads 10 longs from offset 2 of the buffer in a0, XOR-accumulates them into d1, masks with a global value in d5, then calls another routine and compares its result to the checksum.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then masks d0 with d5, then copies the memory at a1 (advancing a1) to d2, then masks d2 with d5, then adds d0 to d0, then merges d2 into d0, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies a location in the code to d0, then returns.
- `frag_move_bra`: Short code fragment that copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_move_clr_dbra_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 575 to d1, then clears the memory at a0 (advancing a0), then loops back while counting down d1, then copies an address to a fixed memory address, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `count_active_resource_slots`: Calls another routine then tests a global word; if zero it scans a table of 64 entries with 32-byte stride counting how many have a nonzero first byte, then scans a second table of 159 entries checking the first byte of each and accumulating an offset of 6144 per entry.
- `compare_transformed_string_tables`: Calls a string transformation routine twice to produce two processed tables, then compares them byte-by-byte over 26 entries; if all match it clears a global word, otherwise it returns with a nonzero value in d0.
- `frag_lea_dbra_move_bra`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then loops back while counting down d1, then copies 4 to a fixed memory address, then jumps to another point in the code.
- `copy_uppercase_to_lowercase`: Reads bytes from a source buffer pointed to by a1 and writes them into a 26-byte destination at a2, converting uppercase letters (values 65 through 90) to lowercase by adding 32.
- `frag_cmpa_beq_move_bra`: Short code fragment that compares a3 with a2, then branches if the last result was zero, then copies 32 to the memory at a2 (advancing a2), then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `clear_linked_list_entry_and_buffer`: Calls two subroutines, checking after each whether a global flag is nonzero and branching away if so.
- `frag_clr_moveq_dbra_bsr_rts`: Short code fragment that clears an indexed entry from a2, then loads 7 into d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `configure_cia_timers_and_interrupts`: Raises the interrupt priority to suppress interrupts, stores three handler addresses into system vector slots at offsets 104, 108, and 120, then programs CIA-A by setting its control register to 8, timer low to 0, and masking/unmasking interrupts via the interrupt control register.
- `handle_ciaa_keyboard_input`: Saves all registers to a global area at address 386, then reads the CIAA interrupt control register and peripheral data to process keyboard events.
- `update_rally_graphics`: Updates rally-related graphics parameters based on a global counter, modifies hardware status bits by setting bit 1 of the joystick port register, and processes conditional data based on global variable states through several subroutine calls.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_bsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then copies 8192 to the memory at an offset from a6, then calls another routine, then copies the top of the stack to d0, then returns from the exception.
- `build_display_list_entries`: Builds display list entries by iterating over a table of offsets, writing command words with color values derived from a global base address, and storing incrementing vertical positions.
- `increment_and_wrap_counter`: Increments a global variable and wraps its value to zero when it reaches nineteen, while also modifying other global variables based on conditional checks.
- `bcd_increment_counter`: Increments a byte value through a pointer using binary coded decimal arithmetic and resets it to zero when reaching a specific threshold.
- `read_joystick_and_emit_character`: Checks a flag at offset 902 and branches away if clear, loads a pointer from offset 508 adjusted by an offset, reads a byte from offset 990 into d0, calls another routine to process it, then conditionally substitutes either 58 or 32 as the character value based on a flag at offset 994 before calling yet another routine with the result.
- `frag_andi_move_lsr_addi_bsr`: Short code fragment that masks d0 with 255, then copies d0 to d1, then shifts d0 right by 4, then adds 48 to d0, then calls another routine, then copies d1 to d0, then masks d0 with 15, then adds 48 to d0.
- `copy_bytes_from_table`: Masks d0 to its low byte, subtracts 32, multiplies by 8, and uses the result as an offset into a table at a fixed address.
- `update_rival_car_positions`: Computes screen positions for two rival cars by selecting one of two chip-memory tables based on a direction flag, adding random offsets from a pseudo-random routine to produce X and Y coordinates stored at offsets 160/176 (car A) and 192/208 (car B) in the structure pointed to by a6.
- `frag_move_rte`: Short code fragment that copies 1536 to the memory at an offset from a6, then copies 23974 to a fixed memory address, then returns from the exception.
- `configure_display_and_read_input`: Sets display control words at offsets 154, 156, and 150 from a6, clears a global flag, then on re-entry reads joystick data four times masking and scaling values into blitter position fields at offsets 192 through 216, computes a scroll value from globals at offsets 804 and 808, installs an exception handler address at offset 70, and sets the global flag to one.
- `store_input_and_return`: Stores the word value from d0 into a global variable and returns immediately without further processing.
- `store_text_layout_parameters`: If bit 2 of d3 is clear, copies a block from the source at global address 1288 to the destination at global address 1284 via another routine, then stores the returned pointer and dimensions into globals starting at offset 2016, along with a scaled font-size value derived from d2 shifted left by 4 and masked to the upper nibble.
- `format_text_line_layout`: Iterates over a tagged text record at a global pointer, measuring the visible width of each type-2 segment by counting non-space bytes and tracking the maximum in a global variable.
- `calculate_coordinates_from_globals`: Reads row and column values from chip memory globals, performs multiplication by 160 and division with bit-flag-dependent adjustments to compute two pointer addresses.
- `clear_display_and_wait`: Calls another routine, performs a series of arithmetic operations on a global variable, then checks bit 3 and returns if set.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `conditionally_draw_with_colors`: Tests whether a global variable equals 1 and returns if not.
- `frag_move_cmp_beq_rts_lea_moveq_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 1, then branches if the last result was zero, then returns, then loads the address of a fixed memory address into a0, then loads 11 into d0, then loads 38 into d1, then jumps to another point in the code.
- `frag_move_cmp_beq_rts_lea_moveq_bra_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 1, then branches if the last result was zero, then returns, then loads the address of a fixed memory address into a0, then loads 245 into d0, then loads 32 into d1, then jumps to another point in the code.
- `initialize_and_run_loops`: Calls a routine, stores several constant values into global variables, calls another routine twice, then executes multiple loops of 3 iterations each calling a third routine.
- `set_state_with_delay_loops`: Sets a global state variable to 2, runs a delay loop calling another routine three times, then sets it to 7 and repeats the same three-call delay twice more.
- `compute_ratio_with_sign_handling`: Takes two signed 16-bit values in d0 and d1, normalizes their signs by negating as needed and tracking a sign offset in d2 (values 512, -512, or -1024).
- `compute_sqrt_via_shift_loop`: Computes an integer square root of the 32-bit value in d0 using a 16-iteration loop.
- `initialize_title_screen_state`: Sets up display parameters (width 20, height 100, depth 5) and calls a setup routine with those values, then clears a global byte at offset cda.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `handle_input_and_check_signatures`: Toggles bit 6 of d0, initializes text layout parameters (20, 100, 5, 0) via a setup call, then polls a global byte at offset cda for value 89; when matched, reads a four-byte signature and compares it against the ASCII string 'TSAV', loading a data table and calling a copy routine on match.
- `initialize_text_and_verify_signature`: Calls a setup routine, loads a PC-relative data address into a0, sets four parameter registers (20, 100, 5, 0), and calls another routine to configure text layout.
- `frag_lea_bsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `lookup_table_and_store_values`: Reads a word index from a global variable at offset f6c, uses it to fetch four bytes from separate PC-relative lookup tables, storing them into globals at offsets df4, d56 (multiplied by 10), and dc5.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_move_bsr_cmp_rts`: Short code fragment that copies d1 to the stack, then copies d0 to d1, then copies 1000 to d0, then calls another routine, then compares d0 with d1, then copies the status register to d0, then copies the top of the stack to d1, then copies d0 to the status register, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to the memory at a0 (advancing a0) (2 times in a row), then loads the address of a fixed memory address into a0, then copies an address to the memory at a0 (advancing a0) (2 times in a row), then returns.
- `compute_track_distance_table`: Uses a global counter at offset 906 as an index into a large table starting at address 1749c, writing initial values from globals dcc and dce.
- `compute_and_validate_distance`: Reads a global counter at offset 906 into offset df6, calls another routine twice and masks both results with 7, sums them into the loop counter at offset dd0.
- `frag_move_add_jmp`: Short code fragment that copies 3 to a fixed memory address, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `populate_entry_structures_with_random_2`: Calls a setup routine, loads address dd2 into a0, then checks a global value against 200 via another routine.
- `populate_entry_structures_from_random`: Calls a setup routine, loads a pointer to the structure array at dd2, and checks a distance threshold of 333 via another routine.
- `populate_entry_structures_with_random`: Loops over a count stored in a global word, decrementing it each iteration.
- `calculate_and_store_with_negation`: Calls another routine to get a value, masks it with 127 and adds 80.
- `frag_move_add_jmp_2`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `assign_types_to_empty_entries`: Loads address dd2 into a0 and loops four times over consecutive two-word entries.
- `update_entries_with_table_lookup`: Loads the structure array at dd2 and loops four times.
- `update_entries_with_alt_table`: Identical in structure to R6 but uses a different PC-relative byte lookup table for the type assignment.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `conditionally_store_entry_in_table`: Begins with an rts making it unreachable from normal flow.
- `compute_loop_count_and_offset`: Reads a global counter at offset 906 into df6, computes a loop count from the global at dc4 by doubling it, subtracting 15, and negating, then passes it to another routine and stores the result in dd0.
- `frag_move_add_jmp_3`: Short code fragment that copies 3 to a fixed memory address, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `populate_entries_alt_distance_check_2`: Calls a setup routine, loads address dd2 into a0, and checks whether the global at offset 906 is zero.
- `populate_entries_with_distance_check`: Calls a setup routine, loads the structure array at dd2, and checks distance against 500.
- `populate_entries_alt_distance_check`: Structurally identical to R8 but uses a different PC-relative byte lookup table for the type field.
- `calculate_and_store_with_bit_flip`: Calls another routine to get a value, masks it with 127 and adds 80.
- `frag_move_add_jmp_4`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `assign_types_with_double_check`: Loads address dd2 into a0 and loops four times over consecutive two-word entries.
- `update_entries_with_double_check`: Loads the structure array at dd2 and loops four times.
- `update_sprite_entries_with_checks`: Loops four times over consecutive word-sized entries starting at a global structure, checking offset 24 for zero and calling another routine to get a value; if the low bit of that value is clear, it indexes a lookup table using bits from the upper half of the returned value and stores the result at offset 0 of the entry.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `shift_and_initialize_table_entries`: When a global flag is zero, it arithmetic-right-shifts the word at offset 4 of two table entries selected by indices from global variables, then computes an average of those indices and if less than 500 calls another routine with argument 6, sets bit 15 of the result, stores it along with additional values (256 or its negation depending on a flag toggle, 140, and -1) into a table entry at offset 8.
- `shift_two_table_entries`: Reads a global 16-bit index, multiplies it by 32 to compute an offset into a table at a fixed address, and arithmetic-shifts the word at offset 4 of that entry right by one bit.
- `shift_entries_then_branch_out`: Performs two arithmetic right shifts by one on word values at offset 4 of two table entries selected by global indices, identical to another routine's logic, then unconditionally branches to a distant address outside this routine.
- `print_signed_word_value`: Pushes the word in d0 onto the stack, tests bit 4 of d0; if clear it outputs a space character via trap, otherwise it negates the pushed value and outputs a minus sign via trap.
- `recursively_convert_digit_to_ascii`: Divides the value in d0 unsigned by ten, swaps quotient and remainder, pushes the remainder onto the stack, and recursively calls itself if the quotient is nonzero.
- `update_accumulator`: Updates a global structure with incrementing values from multiple memory locations, performs bit rotation operations on the structure's components, and updates carry bits in the structure based on arithmetic overflow.
- `initialize_and_dispatch_via_loop`: Stores the sign-extended word from d0 into a global variable and clears two adjacent longwords.
- `frag_move_bsr_clr_swap_divu_rts`: Short code fragment that copies d1 to the stack, then copies d0 to d1, then calls another routine, then clears d0, then swaps the halves of d0, then divides d0 by d1 (unsigned), then swaps the halves of d0, then copies the top of the stack to d1, then returns.
- `process_entries_and_mask_table`: Checks two global variables for specific values; if conditions are met it computes a sum over 16 table entries using shifts and additions, compares the result to a global value, and resets a counter.
- `update_accumulator_and_set_hash_bits`: Checks a global state variable and if it equals 1 or 2, increments a 32-bit accumulator from two global memory locations, then rotates both halves of the accumulator left by one bit.
- `update_pixel_bit_patterns`: Clears a memory block from offset 43776 to 44176, then iterates over two nested loops (inner counter up to 312 in steps of 6, outer counter up to 106 in steps of 6) calling a helper routine to obtain a random index.
- `fill_memory_block_with_pattern`: Checks a global word variable; if it equals one, fills a memory region from a fixed start address to a fixed end address with longword values of negative one, otherwise fills the same region with zeros.
- `initialize_state_via_subroutines`: Calls another routine, sets a global variable to four, then calls yet another routine and sets the same global variable to four again.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movea.l) and then falls through into the code that follows, with no return of its own.
- `copy_memory_blocks_in_chunks`: Saves registers d0 through d7 and a0 through a2 on the stack, then copies 32 bytes per iteration from the source pointed to by a0 to the destination pointed to by a1 using four movem transfers of eight longs each.
- `apply_bitwise_filter_to_grid`: Applies a sequence of bitwise morphological operations (dilation, erosion, opening, closing) to a 15-row by 19-column grid stored in memory at a fixed address, using a lookup table at 4828 and an intermediate buffer at a fixed address.
- `rotate_and_double_bit_array`: Saves d7, loads a destination address from a fixed location, then loops nineteen times reading words from the source in a0, storing each word to the destination while rotating bits right by one and OR-ing into the carry chain.
- `process_coordinate_pairs_in_loop`: Calls another routine, sets a global variable to four, then iterates over pairs of word values reading from a table.
- `compute_track_corner_offsets`: Computes perspective-projected offsets for eight track segments using sine/cosine lookup tables scaled by a segment index, applies accumulated deltas from three registers to each pair of coordinates, copies the results into a linked list buffer, then divides X and Y values by a depth component to produce screen positions while counting how many fall within two boundary thresholds.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `subdivide_track_segments`: Calls a subdivision routine twice on the first two entries of a global table at offset 1620, then loops 8 times copying four words (offsets 0, 2, 36, and 38) from consecutive 4-byte entries in that table into a local buffer at offset 1296 and calling the subdivision routine on each pair.
- `compute_subdivision_midpoints`: Takes four input words in d0-d3 representing two coordinate pairs, stores them at offsets 0, 2, 32, and 34 of the structure pointed to by a0.
- `frag_move_bra_2`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then copies a fixed memory address to d5, then copies a fixed memory address to d6, then copies a fixed memory address to d7, then jumps to another point in the code.
- `load_globals_for_subdivision_a`: Loads eight global words from offsets 8da, 8dc, 8ce, 8d0, 8f2, 8f4, 8e6, and 8ea into registers d0 through d7 respectively, then branches unconditionally to another routine at offset 5372.
- `load_globals_for_subdivision_b`: Loads eight global words from offsets 8c8, 8ca, 8d4, 8d6, 8e0, 8e2, 8ec, and 8ee into registers d0 through d7 respectively, then branches unconditionally to another routine at offset 5372.
- `load_globals_for_subdivision_c`: Loads eight global words from offsets 8ce, 8d0, 8c8, 8ca, 8e6, 8e8, 8e0, and 8e2 into registers d0 through d7 respectively, then branches unconditionally to another routine at offset 5372.
- `interpolate_table_entry_pairs`: Reads signed word indices from a list pointed to by a0 in a loop until a negative index is found.
- `test_cross_product_sign`: Sets a global variable to negative one, then computes the difference of two cross-product terms from word values accessed through pointer a4 at offsets 0 through 5.
- `average_coordinate_pairs`: For eight pairs of global variables, computes the difference between each pair, shifts it right by two to get a quarter-difference, then adds that value to the lower member and subtracts it from the higher member, moving both toward their midpoint.
- `render_rally_car_scene`: Conditionally builds multiple polygon vertex lists from global coordinate data, computing midpoints for certain vertices, and submits each list to a filled-polygon drawing routine with different color indices (6, 4, or 16) depending on which scene-element flags are set.
- `prepare_geometry_data`: Copies coordinate words from multiple global memory locations into a local buffer at 1372, computing midpoints by adding pairs of words and shifting right by one for several entries.
- `compute_track_subdivision_midpoints`: Averages pairs of 16-bit coordinate values from two groups of track segment data using repeated halving shifts, stores the resulting midpoints and quarter-difference offsets into consecutive global words, then conditionally calls subdivision routines to build vertex arrays at a drawing buffer and invokes polygon-filling routines via function pointers in the jump table.
- `compute_track_segment_midpoints`: Computes midpoints by averaging pairs of 16-bit coordinate values from multiple track segment data blocks, stores them along with raw long values into a shared buffer at offset 2140 in chip RAM, and calls a processing routine seven times to handle each group.
- `build_track_surface_quads`: Calls an initialization routine, then conditionally copies seven long values from source offsets into two destination tables at offset 2260 and 2416 (guarded by flags at offsets 2223 and 2222), calling a reset routine before each copy.
- `build_track_point_table`: Sets two global variables to 11 and 1, then copies ten 32-bit values from fixed memory locations into a table starting at offset 2140 in work RAM using pointer a0.
- `initialize_rally_data`: Loads coordinate values from global memory locations into registers, computes midpoints by averaging pairs of coordinates with right-shift arithmetic, and stores results into a staging buffer at offset 2172 while setting a mode variable to various constants (2, 3, 16, 18) between batches.
- `process_track_segment_index_list`: Loads eight 16-bit values from global variables at offsets 1440 through 1558 into registers d0 through d7, calls a subdivision routine, stores the constant 12 into a global variable at offset 2128, then calls another routine with a PC-relative table pointer.
- `compute_track_segment_midpoints_2`: Computes midpoint coordinates from pairs of global word values by adding them and shifting right by one, stores the results into a local buffer at offset 85c, then calls a helper routine with a count in d7 to process each block.
- `compute_track_segment_positions`: Computes projected screen positions for up to eight track segment vertices by applying trigonometric lookup tables (indexed via a global counter masked to 0–2047) to camera-relative coordinates, writing each vertex's pointer and three coordinate words into a display buffer at a fixed address.
- `copy_vertex_data_to_buffer`: Saves all registers, reads a global index at offset 3828, doubles it, and stores a word from a PC-relative table indexed by that value into a global variable.
- `build_and_project_track_points`: Scans an array of six-byte track points in a0 for the first point whose depth field at offset 4 is less than five, setting a global flag to -1 if found; otherwise copies all points into a scratch buffer.
- `interpolate_between_endpoints`: Linearly interpolates a position between two structures pointed to by a2 and a3 using a fixed parameter of five minus the depth at offset four, writing the result into the output buffer in a4.
- `process_sprite_data_entries`: Saves registers d0 through d7 and address registers a0 through a4 on the stack, stores the input pointers from a0 and a1 into global variables at offsets 80e and 80a, then calls a coordinate transformation routine four times on successive eight-byte entries before calling two additional processing routines.
- `transform_coordinates_via_tables`: Reads an index from the input buffer in a0; if it is minus-one it writes eight bytes of minus-one to the output in a2 and returns.
- `frag_lea_moveq_bsr_tst_bne_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 0 into d7, then calls another routine, then loads the address of the memory at an offset from a0 into a0, then calls another routine, then loads the address of the memory at an offset from a0 into a0, then calls another routine, then tests d7, then branches if the last result was not zero, then returns.
- `swap_data_halves_conditionally`: Compares the 16-bit value at offset six of the structure in a0 against the value at offset fourteen; if the former is not less than the latter, it swaps the two longwords at offsets zero and eight with those at offsets four and twelve, then sets register d7 to minus-one before returning.
- `render_track_segment_sprites`: Loops three times over eight-byte entries from a PC-relative table, writing three words each into a buffer via a global pointer.
- `calculate_perspective_vertex_positions`: Checks whether a track index multiplied by 32 exceeds a boundary value and exits if so.
- `frag_move_add_jmp_5`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `interpolate_midpoint_coordinates`: Sets a global mode variable to 3, then computes midpoints between pairs of coordinate values from global variables at offsets 2088-2098 and 2106-2126 by halving differences and adding them to the lower endpoints.
- `prepare_rotation_axis_pairs`: Sets a global counter to four, then copies three coordinate pairs from two groups of six global variables into separate working areas, computing the doubled difference between each pair's endpoints and storing it alongside an adjusted starting coordinate derived by subtracting a quarter of that difference.
- `generate_rotated_point_sequences`: Copies coordinate pairs from two source groups of global variables into working variables, computing deltas between them.
- `frag_move_mulu_eori_rts`: Short code fragment that copies a fixed memory address to d0, then multiplies d0 by 12345 (unsigned), then exclusive-ors 54321 into d0, then copies d0 to a fixed memory address, then returns.
- `populate_table_with_random_values`: Loops thirty-two times filling a table starting at global offset 2458 with four-word entries.
- `process_table_entries_conditionally`: Checks whether a global flag equals one and returns immediately if so.
- `verify_signature_before_indirect_jump`: Computes a 32-bit constant by combining several immediate values through arithmetic and rotation operations, then compares it against a longword at a computed address.
- `frag_move_add_jmp_6`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `copy_table_entries_to_buffer`: Begins with a branch over the main body.
- `frag_move_bra_3`: Short code fragment that copies 68842 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 68860 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_suba_adda_clr_tst_beq_mov`: Short code fragment that compares a fixed memory address with 6320, then branches if the last result was not zero, then subtracts a0 from a0, then adds a location in the code to a0, then clears the memory at a0, then tests the memory at a0, then branches if the last result was zero, then copies 65535 to the memory at an offset from a6, then copies 32767 to the memory at an offset from a6, then returns.
- `dispatch_game_state_handler`: Tests a global byte at offset 2306 and exits if zero.
- `process_racing_input_and_speed`: Reads input flags from a byte at offset 3276 and updates a signed speed value at offset 2348 using acceleration or deceleration rates stored at offsets 2356 and 2352, with clamping limits of -900 and 895.
- `advance_script_state_machine`: Reads a state byte at offset 2324; if nonzero it reads the next byte from the pointer at offset 2342, stores it as the new state, and optionally updates the current value at offset 2316 or sets a delay counter at offset 2318.
- `process_multiple_axis_values`: Processes multiple 16-bit axis values by clamping them against thresholds of 40, 20, and 70, computing absolute differences, applying fixed-point multiplication with a lookup table at offset 95392, calling an integer square root routine and an accumulator update routine.
- `frag_cmpi_bra`: Short code fragment that compares a fixed memory address with 65, then jumps to another point in the code.
- `dispatch_object_update_handler`: Calls another routine to obtain a function pointer, masks off the low bit, and jumps indirectly to the resolved address.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_move_tst_beq`: Short code fragment that jumps to another point in the code, then copies 12800 to d0, then tests a fixed memory address, then branches if the last result was zero, then copies 12288 to d0, then jumps to another point in the code.
- `update_object_position_with_clamping`: Computes a distance by subtracting a global value from 14336 and shifting right by 8 bits, then compares it against the absolute difference of two global coordinates at offsets 2052 and 2056.
- `adjust_gear_index_with_bounds`: Tests two global flags and, if both are nonzero, increments a gear-index word at offset 936 by 3 unless it already equals 6; otherwise decrements it by 3 or clears it to zero when non-positive.
- `advance_checkpoint_sequence_state`: Reads a global state word at offset 2368 and exits if zero.
- `update_racing_instrument_values`: Reads a 16-bit value from a table indexed by a global index, negates it, and compares against another global variable.
- `update_track_position_and_collisions`: Computes a track position using distance, square root, and lookup tables, updates global coordinates at offsets 2050 and 2046, then iterates through an object array to check for collisions or proximity events.
- `halve_velocity_and_clear_flag`: Shifts register d1 right by one bit, stores the result into a global word at offset 2364, then clears the adjacent word at offset 2366 to zero before returning.
- `update_position_and_velocity`: Computes a distance via square root, looks up sine/cosine values from two tables indexed by direction, and updates position and velocity globals using fixed-point multiplication.
- `frag_cmpi_bra_2`: Short code fragment that compares a fixed memory address with 65, then jumps to another point in the code.
- `dispatch_via_table_and_check_gates`: Calls a routine that returns a table address in d0, masks off bit 0, and jumps indirectly through it.
- `validate_and_set_flag`: Clears a byte flag at offset 2378 in a global variable, then performs two independent blocks of signed multiplication and division on pairs of 16-bit globals (offsets 2088/2110 vs 2074/2096, and 2094/2104 vs 2082/2086), clearing the flag when a quotient is negative or operands fail comparison checks.
- `check_speed_limits_set_flags`: Tests a gate byte at offset 94a and returns if nonzero; otherwise compares three global words at offsets 804, 7fe, and 802 against threshold constants and stores one of three byte values (120, 233, or 122) into flags at offsets 962, 963, or 964, then sets three status bytes to all-ones.
- `validate_and_trigger_event_entry_2`: Scans an event table of up to eight groups, each with three entries, reading pairs of 16-bit values and checking them against range constraints (first value between -20 and 20, second between 5 and 55).
- `validate_and_trigger_event_entry`: Loops over pairs of words read through pointer a0, checking that the first word is between negative 20 and 20 and the second is between 5 and 25.
- `process_menu_input_and_confirm`: Checks a global active flag; if set, dispatches on a command byte (decimal 76, 77, 79, 78) paired with corresponding bits in a bitmask to adjust indexed entries in a table at offset 1288, or handles command decimal 64 by copying four 16-bit values from globals into the table and resetting several UI state variables before returning.
- `initialize_display_buffers`: Initializes display buffer structures by calling graphics routines, setting up screen parameters with coordinates (319, 199), and configuring video registers.
- `write_display_list_commands`: Tests a register d6 for zero; if nonzero it selects opcode bytes 11 and 235, otherwise it tests a global byte at offset 2004 with a bitwise NOT, selecting either opcode 12 or 13 and ORing the latter with 224.
- `scan_bytes_for_marker_value`: Loops through consecutive bytes pointed to by a0, incrementing the pointer each iteration, until it finds a byte equal to 1, then returns.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_cmp_beq_trap_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 31, then branches if the last result was zero, then raises software trap 0, then jumps to another point in the code.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_add_jmp_7`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `reset_event_counter_and_call_handler_2`: Stores two word values (180 and 135) into globals at offsets 250 and 252, increments a counter at offset 248, clears four bytes at offsets 260 through 266, calls a handler routine with d0 set to 1, then checks a global byte at offset 2382 and conditionally increments the counter again before returning.
- `frag_tst_bne_beq_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_moveq_bsr_beq_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 2 into d0, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns.
- `frag_st_rts_2`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_moveq_bsr_beq_addq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 3 into d0, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns.
- `frag_st_rts_3`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_moveq_bsr_beq_addq_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 4 into d0, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns.
- `frag_st_rts_4`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_st_subi_bmi_moveq_bra`: Short code fragment that sets a fixed memory address to all ones, then subtracts 30 from a fixed memory address, then branches if the last result was negative, then loads 5 into d0, then jumps to another point in the code.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 8 to a fixed memory address, then copies 20 to a fixed memory address, then returns.
- `reset_event_counter_and_call_handler`: Sets a global byte at offset 2446, subtracts 30 from a word at offset 2428, compares a value at offset 2418 against 6 and branches if equal.
- `frag_moveq_bsr_move_clr_rts`: Short code fragment that loads 11 into d0, then calls another routine, then copies 30 to a fixed memory address, then copies 2 to a fixed memory address, then clears a fixed memory address, then returns.
- `conditional_execute`: Executes two function calls only when a global variable is non-negative, otherwise returns immediately without performing any operations.
- `frag_move_st_bsr_bra`: Short code fragment that copies a7 to a fixed memory address, then sets a fixed memory address to all ones (2 times in a row), then calls another routine (2 times in a row), then jumps to another point in the code.
- `clear_and_branch`: Clears a global variable and performs conditional jumps based on its value, then calls another routine before restoring the stack pointer and returning.
- `execute_render_sequence`: Calls an initialization routine, loads a string pointer into a0 and calls a system function at offset 14978, then calls another routine with argument 11.
- `render_fragment_tile_strip`: Calls several setup routines, then selects one of three data blocks via a global index (offset by four times itself) from a pointer table.
- `frag_move_lsr_addi_andi_rts`: Short code fragment that copies d1 to d0, then shifts d0 right by 4, then adds 48 to d0, then copies d0 to the memory at a0 (advancing a0), then copies d1 to d0, then masks d0 with 15, then adds 48 to d0, then copies d0 to the memory at a0 (advancing a0), then returns.
- `frag_bsr_tst_bpl_rts`: Short code fragment that calls another routine, then tests the memory at a0, then branches if the last result was not negative, then returns.
- `process_null_terminated_string`: Reads two bytes from the buffer in a0 into d0 and d1, calls a library function at offset 5930 with those values, pushes the result on the stack, then enters a loop that reads successive bytes from a0 and passes each to the routine at offset 16142 until a null byte is encountered.
- `update_rally_stage_state`: Checks a global flag and if clear compares a counter against a threshold, resetting several state variables and clamping three counters (one by 350 with a floor of zero, one by 15 with a minimum of 40, and one by 50 with a floor of zero) when conditions are met.
- `process_rally_mode_selection`: Checks a global mode byte for value 95; if set, loads a data pointer and validates a range of values via subtraction and comparison.
- `toggle_display_and_write_chars`: Toggles a byte at global offset 2004 with a bitwise NOT; if it becomes zero, loads character value 91 into d0, otherwise keeps 94.
- `frag_lea_jsr_movea_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then calls another routine, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `initialize_rally_race_state`: Clears several global state bytes (offsets 3958, 3278, 3290) and sets counters at offsets 3288 and 3282 to 10 and 0 respectively, then enters a loop that reads a status byte at offset 3290 and branches on values 69 ('E') or 89 ('Y'), calling subroutines for display updates and screen redraws.
- `toggle_display_and_set_chars`: Loads two PC-relative table pointers into a0 and a1; if a global byte at offset 3958 is zero it swaps them.
- `process_text_input_buffer`: Manages an 18-character text input buffer with cursor position tracking, handling keyboard input for character insertion, backspace deletion, delete-key removal, and left/right cursor movement.
- `frag_subq_bne_movea_jsr_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a0, then calls another routine, then copies 20 to a fixed memory address, then returns.
- `copy_null_terminated_string`: Copies bytes one at a time from the source string pointed to by a0 into the destination buffer pointed to by a1, stopping when it encounters the terminator byte 31 (unit separator).
- `run_rally_stage_frame`: Resets a global counter at offset 2476 and a frame timer at offset 970, then orchestrates a full game frame by calling subroutines to update track segments, process input from a command byte (handling values for pause, quit, and menu navigation), compute projected positions via trigonometric lookups, copy sprite data to video memory, interleave bitmask planes, and render debug text overlays.
- `frag_clr_cmpi_beq_tst_rts`: Short code fragment that clears a fixed memory address, then compares a fixed memory address with 69, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine (3 times in a row), then jumps to another point in the code.
- `populate_sprite_structure_table`: Loops 30 times, reading two bytes from a table indexed by a global counter to compute a base value (scaled and divided by constants selected via another global), then calls a random-number routine multiple times to fill four-word entries in a structure at chip memory offset 4608.
- `add_bcd_with_carry`: Performs binary-coded decimal addition with carry propagation across three bytes at offsets 3, 2, and 1 of the structure pointed to by a0, using sequential abcd operations and conditional subtraction of 60 when a result exceeds 95.
- `frag_ext_divu_bsr_move_swap_lsl_or_rts`: Short code fragment that sign-extends d0, then divides d0 by 60 (unsigned), then calls another routine, then copies d0 to d1, then swaps the halves of d0, then calls another routine, then shifts d1 left by 8, then merges d1 into d0, then returns.
- `frag_move_ext_divu_lsl_swap_or_rts`: Short code fragment that copies d1 to the stack, then copies d0 to d1, then sign-extends d1, then divides d1 by 10 (unsigned), then copies d1 to d0, then shifts d0 left by 4, then swaps the halves of d1, then merges d1 into d0, then copies the top of the stack to d1, then returns.
- `initialize_and_bubble_sort`: Fills a 34-byte table with sequential values from 0 to 33, then repeatedly bubble-sorts the table by comparing adjacent entries through four times their value as an index into a word-wide lookup at chip memory offset 4608, swapping when out of order until no swaps occur.
- `frag_move_bne_subq_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then branches if the last result was not zero, then subtracts 1 from a1, then returns.
- `display_rally_final_results`: Clears the screen, formats the current stage number as text (appending 'st' for ordinal), then iterates over a table of 10 entries to build and display ranked result rows with formatted numbers.
- `copy_and_format_record`: Copies 18 bytes from a source record indexed by d4 times 19 into the buffer at a1, appends two space characters, then either calls another routine with a fixed string or formats three byte fields separated by colon characters using a digit-conversion subroutine.
- `frag_move_lsr_addi_andi_rts_2`: Short code fragment that copies d0 to the stack, then shifts d0 right by 4, then adds 48 to d0, then copies d0 to the memory at a1 (advancing a1), then copies the top of the stack to d0, then masks d0 with 15, then adds 48 to d0, then copies d0 to the memory at a1 (advancing a1), then returns.
- `format_number_as_fixed_decimal`: Takes a 16-bit signed value in d0, adds one to it, then divides by ten to get the tens digit and uses modulo ten for the ones digit.
- `copy_sprite_tile_descriptors`: Iterates 33 times over a table of four-byte entries starting at global address 4608, searching through up to five 24-byte sprite descriptors for one whose field at offset 20 is less than the current entry value.
- `check_signature_and_dispatch`: Computes a 32-bit constant and compares it against a longword at a calculated address; if they match the routine returns, otherwise it loads a pointer from offset 4 of the Exec base and performs an indirect jump through it.
- `process_track_segment_editor_input`: Clears a global counter, copies 16 words from a table selected by another global into a local buffer, then enters a loop reading input via a called routine.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 499 to d0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `compute_viewport_center_coordinates_2`: Computes viewport center coordinates by reading track segment data from a table at offset 1749c, applying fixed-point trigonometric lookups via two sine tables to update screen X and Y offsets, then iterates through eight segments in a loop advancing the track position.
- `compute_viewport_center_coordinates`: Tests a mode word at offset df4 and branches away if nonzero; otherwise stores 4 into offset 850, then reads four pairs of coordinate globals, averages each pair by halving the difference and adding to the base, computes horizontal and vertical midpoints from those averages with quarter-difference adjustments, and jumps through a pointer at address 221e.
- `frag_move_st_rts`: Short code fragment that copies a0 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `encode_nibble_with_flag`: Tests whether d0 is nonzero, calls another routine to process the low nibble, checks bit 3 of the result, and if set writes byte value 4 followed by the high nibble processed through the same subroutine, then appends a 255 terminator byte.
- `frag_andi_beq_cmp_add_lea_move_tst`: Short code fragment that masks d1 with 7, then branches if the last result was zero, then compares d1 with 7, then branches if the last result was zero, then adds d1 to d1 (2 times in a row), then loads the address of a location in the code into a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then tests the memory at a1.
- `write_file_records_and_count`: Iterates over records of 32 bytes each from a table at chip memory offset a fixed address, writing offset and length pairs to the stream pointed to by the file output pointer at chip memory offset 1284 until the record count matches a global counter, then appends a terminator word, converts a global value to two ASCII digit bytes, and calls the WriteChr output function.
- `update_table_from_index`: Calls another routine, then walks pairs of 16-bit entries in a table indexed by a global counter, skipping negative first values, and stores each second value as a byte at offset 6 plus the first value within the record area at chip memory offset a fixed address.
- `initialize_game_system`: Raises interrupt priority, zeroes chip RAM and BSS regions, configures coprocessor jump addresses, clears sprite data, sets DMA control, XOR-decrypts a code region in fast RAM, calls multiple initialization subroutines with progress markers stored to a global, loads string resources, then enters a main loop dispatching through an indirect table.
- `dispatch_indirect_via_table`: Calls another routine that returns a table address, masks off the low bit of the result, and jumps indirectly through it.
- `frag_move_dbra_clr_rts`: Short code fragment that copies d0 to the stack, then copies 750 to d0, then copies d0 to the memory at an offset from a6, then loops back while counting down d0, then clears the memory at an offset from a6, then copies the top of the stack to d0, then returns.
- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_btst_andi_bchg`: Short code fragment that tests bit d0 of the memory at a1, then masks the memory just below a2 (moving a2 down) with 68, then flips bit d2 of the memory at a5, then masks d0 with 0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `update_display_scroll_and_track`: Updates four display scroll positions by OR-ing mode bits into values from a command structure, shifts one value left by 7 bits for another register, then when a countdown reaches zero reloads track segment data via a helper routine across four segments spaced 16 bytes apart in the structure pointed to by a6.
- `update_track_segment_entry`: Reads a command byte from the structure in a4, extracts a segment index from its upper and lower nibbles, and if nonzero indexes into a table in a3 (using stride 30) to load a long address, two words, and an optional offset into the segment entry at a4 and a mirror buffer at a5, also OR-ing or XOR-ing the command word into fields of the structure in a0.
- `adjust_scroll_position_with_clamp`: Reads a command byte at offset 4 of the structure in a4; if it is 0 and the delta byte at offset 5 is zero it returns, if 1 it subtracts the delta from a word at offset 12 clamping to a minimum of 114, if 2 it adds the delta clamping to a maximum of 1336, and in both clamped cases copies the result to offset 6 of the structure in a5; command 10 falls through to another path.
- `handle_interrupt_request_bits`: Saves registers d0 and a6, reads the INTREQ and INTENA custom chip registers, masks the result to bits 7 through 10, writes that value to both DMACON request and acknowledge registers, shifts it right by 7 and writes it to the INTENA register, then restores registers and returns from exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_dma_registers`: Sets multiple DMA control registers to specific values, enables DMA channels and interrupts, then loads data from a memory location to another while decrementing a counter in a loop.
- `process_bitstream_data`: Handles data processing for a bitstream decoding operation, with no explicit calls or returns visible in the instruction list provided.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bsr_move_movea_clr_tst_beq_rts_2`: Short code fragment that calls another routine, then copies a0 to the stack, then copies a location in the code to a0, then clears the memory at a0, then tests the memory at a0, then branches if the last result was zero, then copies the top of the stack to a0, then returns.
- `frag_move_movea_tst_bne_rts_2`: Short code fragment that copies a0 to the stack, then copies a location in the code to a0, then tests the memory at a0, then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `scan_for_signature_and_decode_2`: Scans for a specific signature in memory, then decodes bit-packed data into a buffer using a shift register, returning when the signature is found.
- `lz_bitstream_shift_refill_words_2`: Shifts the d0 bitstream left, refilling from d4-d7 and pulling a longword from -(a0) when it empties, and repeats d1 times before returning.
- `copy_byte_with_bitmask`: Reads a byte from a source table indexed by d0 minus 32 times 8, then loops 8 times writing that byte to the current destination if bits 0 through 3 of a control word are set at offsets 0, 40, 80, and 120 respectively, advancing the destination pointer by 160 bytes each iteration.
- `calculate_offset_and_store_2`: Multiplies d1 by 160, adds d0 to the product, adds a base address from a nearby constant, and stores the resulting longword into a global pointer variable at offset 612 in the code segment.
- `parse_control_byte_sequence`: Reads bytes from a buffer pointed to by a0 in a loop, handling control codes: code 1 advances past the next byte and stores it as the high byte of a 16-bit value written to a global variable at offset 268, while codes 2 and any other nonzero value call another routine that returns an updated 16-bit accumulator.
- `copy_and_scale_word_pairs_2`: Calls another routine, then loops 16 times reading a word from the source buffer in a0, doubling it, and writing the scaled value to two destination buffers pointed to by a1 and a2 (offset 184 from a6).
- `copy_and_transform_color_table`: Copies 16 words from one PC-relative table to a second PC-relative table, then loops 16 times calling a transform routine on each word and writing the result into two separate output buffers, one at offset 384 of the structure in a6 and one back into the source table, with an inner loop of 16 iterations per outer pass.
- `copy_and_transform_word_table`: Copies 16 words from the buffer in a0 into a local table, then iterates 17 times: each iteration calls a nibble-extraction routine, doubles each of 16 word entries read from the table, passes them through a transformation routine, and stores the resulting word to two separate output locations (one at offset 384 from a6 and one into another local buffer).
- `extract_nibble_components`: Extracts three nibble fields from a 16-bit value in d0 by masking and shifting, multiplies each field by the value in d7, then combines them into d1 with high bits shifted left by 8 and low bits ORed together.
- `decode_and_tile_word_blocks`: Calls a signature-scanning decoder, then calls a bit-accumulation routine on the decoded buffer and stores four resulting words to a destination pointer.
- `initialize_display_command_buffer`: Calls two setup routines with PC-relative data pointers, then fills a global buffer at a fixed address with command words and bytes (including color constants, position offsets derived from a global variable, and terminator markers of negative one) and calls a transmit routine for each entry.
- `accumulate_shifted_longword_bits`: Reads two longwords sequentially from the buffer in a0, and for each one performs 25 repeated add-and-shift operations that propagate d0 through registers d1 through d4 in a rotating pattern using add.l and addx.w instructions.

### Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:celica#unpacked

- `initialize_dma_registers_2`: Sets multiple DMA control registers to specific values, enables DMA channels and interrupts, then loads data from a memory location to another while decrementing a counter in a loop.
- `enable_interrupt_and_process`: Enables interrupts by setting bit 15 of the INTENA register, stores a value from input parameters into a global variable, and calls another routine to process data.
- `frag_lea_bsr_movem_rts`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then copies several registers to or from memory, then calls another routine (5 times in a row), then returns.
- `convert_and_store_value`: Takes an input byte value, divides it by 10 to get quotient and remainder, combines these into a 32-bit value with a fixed offset, then stores the low and high bytes of that result into consecutive memory locations.
- `count_and_process_bytes`: Counts bytes in a string starting at a memory location, stores the count in a global variable, then processes each byte through another routine and performs arithmetic operations on the results.
- `initialize_and_copy_data`: Initializes data structures by copying values from memory locations, processes character data through a lookup table, and manages string copying operations with loop counters.
- `compare_and_copy_strings`: Compares strings byte-by-byte for equality, performs character transformations using lookup tables, and copies data between memory locations based on comparison results.
- `frag_cmpi_bcs_bhi_subi_rts_movem_move`: Short code fragment that compares d2 with 97, then branches if the carry flag is set, then compares d2 with 122, then branches if the comparison was higher (unsigned), then subtracts 32 from d2, then returns, then copies several registers to or from memory, then copies 255 to the memory at an offset from a5, then copies 3 to the memory at an offset from a5, then returns.
- `frag_movem_move_rts`: Short code fragment that copies several registers to or from memory, then copies 255 to the memory at an offset from a5, then copies 3 to the memory at an offset from a5, then returns.
- `clear_memory_and_set_globals`: Clears a block of memory from a local address to an end address by writing zero words in a loop, then stores several constant values into fixed global variables at offsets 1284, 1288, 2084, 3956, 2354, and 2716.
- `frag_move_rts`: Short code fragment that copies 4828 to a fixed memory address, then copies 5596 to a fixed memory address, then copies 6296 to a fixed memory address, then copies 4822 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 15 to a fixed memory address, then returns.
- `zero_fill_memory_region`: Loads a base pointer from a global variable at offset 1284 into a0, sets a1 to 32000 bytes past that base, zeroes all eight data registers, then repeatedly pushes those zero registers onto the stack pointed to by a1 ten times (80 longwords, 320 bytes total).
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_lea_moveq_move_mulu_addq_cmp_bne_r`: Short code fragment that loads the address of a location in the code into a0, then loads 0 into d7, then copies d7 to d0, then multiplies d0 by 160 (unsigned), then copies d0 to the memory at a0 (advancing a0), then adds 1 to d7, then compares d7 with 200, then branches if the last result was not zero, then returns.
- `copy_transform_interleaved_blocks`: Reads a count from the first word at a0 and an element count from offset 4, then in nested loops copies longwords from source data into a local table and writes words from that table back into four interleaved destination buffers spaced by the element size.
- `frag_lea_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a4, then returns.
- `initialize_hardware_registers`: Initializes several hardware registers including DMA control, CIA port directions, and status flags, then polls a hardware input until a timeout occurs or a specific bit is set.
- `frag_move_st_addq_bclr_bset_rts_2`: Short code fragment that copies d0 to the stack, then sets the memory at a5 to all ones, then copies the memory at an offset from a4 to d0, then adds 3 to d0, then clears bit d0 of the memory at a5, then sets bit d0 of the memory at a5, then copies the top of the stack to d0, then returns.
- `validate_and_process_input`: Validates input parameters against boundary conditions, updates internal state variables, and processes data through multiple subroutine calls while managing loop counters.
- `check_and_process_condition`: Tests a word value at a specific offset, branches based on sign, sets or clears bits in another memory location, and calls another routine in a loop until a condition is met before clearing the original word value.
- `update_and_compare_values`: Shifts a word value right by one bit, compares it with another value, updates bits in memory based on comparison results, and calls another routine in a loop while decrementing a counter until it reaches zero.
- `set_and_clear_bits_with_loop`: Clears bit 0 of a memory location, sets bit 0, then executes a loop that decrements a counter and continues until the counter reaches zero, finally setting a byte to 255.
- `conditional_loop_and_clear_bit`: Checks if a memory location is non-zero, and if so, executes a loop that decrements a counter until it reaches zero, then clears the memory location.
- `update_and_calculate_values`: Updates various memory locations with calculated values based on input parameters, performs arithmetic operations including multiplication and subtraction, and manages counter values.
- `configure_sound_registers`: Sets up various sound registers with specific values based on input parameters, performs bit manipulation operations, and updates multiple register locations with calculated results.
- `wait_for_bit_or_timeout`: Sets a hardware register to a specific value, then polls another hardware register for a bit to be set, counting down until either the bit is set or a timeout occurs, returning different values based on the outcome.
- `frag_movea_moveq_clr_lea_dbra_rts_2`: Short code fragment that copies the memory at an offset from a4 to a0, then loads 10 into d0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `process_data_and_update_counter`: Decrements a counter and processes data from memory locations, performs bit operations on longwords, updates a global counter, and calls other routines in a loop based on conditional checks.
- `process_data_and_update_counter_3`: Processes data from memory locations using XOR operations on longwords, performs bit masking with a global variable, and updates a counter while calling another routine.
- `process_data_and_update_counter_2`: Decrements a counter and processes data from memory locations, performs bit operations on longwords, updates a global counter, and calls another routine.

### Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:11#unpacked (raw code file, load address unknown)

- `frag_bra_ori`: Short code fragment that jumps to another point in the code, then merges 0 into d7 (2 times in a row).
- `frag_bsr_move_movea_clr_tst_beq_rts`: Short code fragment that calls another routine, then copies a0 to the stack, then copies a location in the code to a0, then clears the memory at a0, then tests the memory at a0, then branches if the last result was zero, then copies the top of the stack to a0, then returns.
- `frag_move_movea_tst_bne_rts`: Short code fragment that copies a0 to the stack, then copies a location in the code to a0, then tests the memory at a0, then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `scan_for_signature_and_decode`: Scans for a specific signature in memory, then decodes bit-packed data into a buffer using a shift register, returning when the signature is found.
- `lz_bitstream_shift_refill_words`: Shifts the d0 bitstream left, refilling from d4-d7 and pulling a longword from -(a0) when it empties, and repeats d1 times before returning.
- `copy_byte_with_mask`: Copies a byte from a source buffer to multiple destinations based on bit flags in a control word, advancing through 8 destination locations with specific offsets.
- `calculate_offset_and_store`: Calculates an offset using multiplication and addition operations, then stores the result into a global variable at a specific memory location.
- `process_control_sequence`: Reads bytes from a buffer and handles different control codes to update a value stored in a global variable, with some paths calling other routines to process data.
- `copy_and_scale_word_pairs`: Copies word values from a source buffer to two destination buffers, scaling each value by a factor of 2 before storing.
- `copy_and_process_nibbles`: Copies 16 words from one memory location to another, then iterates 16 times processing each word through a routine that extracts and combines nibble components, storing results in two separate locations.
- `iterate_and_transform_words`: Copies 16 words from one memory area to another, then iterates 17 times performing word transformations with a routine that processes nibble components, storing results in two different memory locations.
- `process_pixel_components`: Processes a 16-bit input value by extracting and combining its nibble components through masking, shifting, and multiplication operations to produce a final result.
- `copy_and_transform_data`: Copies data between memory locations using multiple word-sized transfers and performs bit manipulation operations on registers during the process, including copying longword values and performing sequential transfers.
- `setup_render_parameters`: Initializes a global buffer with color and positioning values, performs a loop to configure additional data entries, and calls rendering routines to set up display parameters.
- `accumulate_and_shift_bits`: Reads longwords from memory, performs multiple bit accumulation and shifting operations on registers d0-d4, then reads another longword and repeats the process.
- `process_bit_components`: Extracts bit components from 16-bit values, performs arithmetic operations on them, and stores results at calculated memory addresses based on the input values.
- `initialize_and_process_data`: Clears memory areas, initializes a buffer with specific values including width and height, processes bit-packed data through multiple routines, and performs loops to set up rendering parameters.
- `frag_lea_moveq_move_add_bsr_addq_dbra_r`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads 15 into d3, then copies the memory at a0 (advancing a0) to d0, then adds d0 to d0, then calls another routine, then copies d1 to the memory at a1, then adds 4 to a1, then loops back while counting down d3, then returns.
- `copy_pixel_data_2`: Copies data from one memory location to another while performing bit manipulation operations and calling a processing routine in a loop.
- `initialize_and_loop`: Calls routines to initialize global variables, performs a loop of 17 iterations by calling another routine, and makes a final call to a third routine before returning.
- `setup_and_process_data`: Loads addresses from memory locations, calls routines to process data, performs a loop of 300 iterations by calling another routine, and makes a final call to a routine before returning.

### Toyota Celica GT Rally (1991)(Gremlin)[cr SR].adf:17#unpacked (raw code file, load address unknown)

- `setup_interrupt_data`: Initializes a data structure with fixed values and configures interrupt registers, then performs a loop to clear and update memory locations based on input data.
- `update_interrupt_registers`: Reads interrupt status registers, masks them with a constant, and writes the result to multiple hardware control registers before returning from an interrupt handler.
