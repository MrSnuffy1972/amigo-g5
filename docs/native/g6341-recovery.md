# Game 6341 (Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06341). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (912384 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 27 raw-word lines |
| Functions named and described | pass, 81 of 81 named (0 author symbols), 81 of 81 described (47 by rule, 34 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 364 of 364 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 46080 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1489 of 1494 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 6297 |
| code | 7594 |
| data | 886700 |
| padding | 17 |
| unused | 11776 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf:bootblock | 1 | 31 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 129 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 912 | 51 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 47 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 183 | 5 |
| Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf bytes 18944-38912 (code never loaded by a reference run) | 1 | 0 | 0 |
| Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf bytes 55808-81920 (code never loaded by a reference run) | 1 | 179 | 1 |

## Cases handled

- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: custom-format (non-DOS) disk, 1735 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 202 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 133 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: bytes 18944-38912 look like code no run loaded: recovered position-independently (load address unknown)
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: bytes 55808-81920 look like code no run loaded: recovered position-independently (load address unknown)
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: 2 logged loads cover 46080 bytes of the image
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: 10 track-loaded blocks found in recovered runtime segments and classified through them
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: blocks 2-23 (bytes 1024-12288) outside the filesystem hold data, not code (opcode density 0.011, entropy 5.51)
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: blocks 26-29 (bytes 13312-15360) outside the filesystem hold data, not code (opcode density 0.049, entropy 4.76)
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: blocks 83-86 (bytes 42496-44544) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.74)
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: blocks 88-92 (bytes 45056-47616) outside the filesystem hold data, not code (opcode density 0.023, entropy 4.65)
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: blocks 98-103 (bytes 50176-53248) outside the filesystem hold data, not code (opcode density 0.037, entropy 4.20)
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: blocks 162-179 (bytes 82944-92160) outside the filesystem hold data, not code (opcode density 0.044, entropy 6.55)
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: blocks 181-866 (bytes 92672-443904) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.57)
- Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad]/Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf: blocks 1136-1759 (bytes 581632-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.36)
- 2 never-loaded region(s), 46080 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 136192 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf:bootblock

- `initialize_boot_io_requests`: Saves the IORequest pointer, issues a command 32773 via DoIO, then spins in a loop decrementing d0 from 50000 to zero as a delay.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `frag_move_beq_movea_dbra_subq_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then copies 78228 to a0, then copies a0 to a1, then copies the memory at a0 (advancing a0) to d0, then copies 19 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then subtracts 1 from a fixed memory address, then returns.
- `read_keyboard_input_line`: Stores d0 into a global byte, clears a counter and a buffer pointer, then calls two subroutines in a loop.
- `frag_cmp_bcs_bra`: Short code fragment that compares d0 with 123, then branches if the carry flag is set, then jumps to another point in the code.
- `frag_move_beq_subq_bra`: Short code fragment that copies a fixed memory address to d7, then branches if the last result was zero, then subtracts 1 from d7, then copies 0 to an indexed entry from a6, then copies 32 to an indexed entry from a6, then copies d7 to a fixed memory address, then jumps to another point in the code.
- `frag_move_cmp_beq_addq_bra`: Short code fragment that copies a fixed memory address to d7, then compares d7 with a fixed memory address, then branches if the last result was zero, then copies d0 to an indexed entry from a6, then copies 0 to an indexed entry from a6, then adds 1 to d7, then copies d7 to a fixed memory address, then jumps to another point in the code.
- `frag_move_movea_rts`: Short code fragment that copies a fixed memory address to d0, then copies 79117 to a3, then copies a3 to d3, then returns.
- `frag_jsr_move_bsr_and_bls_rts`: Short code fragment that calls another routine, then copies 30 to d0, then calls another routine, then masks d0 with d0, then branches if the comparison was lower or same (unsigned), then returns.
- `frag_move_subq_beq_rts`: Short code fragment that copies 0 to d2, then copies d2 to d0, then copies a5 to d5, then copies the memory at a3 (advancing a3) to the memory at a5 (advancing a5), then subtracts 1 from d2, then branches if the last result was zero, then copies 0 to the memory at a5 (advancing a5), then returns.
- `validate_and_decode_hardware_register`: Calls another routine to obtain a value, masks the upper bits of d0 with a fixed address and compares against a constant.
- `read_hardware_register_variant`: Loads a constant address into d7, calls another routine via jsr to get a value, then masks the upper bits of d0 with a fixed address and compares against a fixed constant.
- `frag_move_cmp_bne_ori_tst_rts`: Short code fragment that copies d7 to d0, then compares d0 with 205, then branches if the last result was not zero, then copies 223 to d0, then merges an address into d0, then tests d0, then returns.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to d1, then returns.
- `fetch_cached_word_pair`: Reads a byte from a global variable and tests it; if nonzero, it loads two words from globals into d1 and then reads two cached words from local storage into d2 and d3 before returning.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_andi_bne_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 3, then branches if the last result was not zero, then returns.
- `frag_tst_beq_move_subq_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies an address to d1, then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `frag_move_andi_bne`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 3, then branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `advance_animation_frame_counter`: Calls a subroutine, then decrements a byte counter; when it reaches zero it increments a global frame index, reads a word from a table indexed by that counter (masked to 0-3), extracts two nibbles via shifts and masks, and calls a library function at offset -288 with command 9.
- `frag_movea_move_jsr_rts`: Short code fragment that copies an address to a1, then copies 2 to the memory at an offset from a1, then copies 196 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 5 to d0, then copies a fixed memory address to a6, then calls another routine, then returns.
- `call_rem_int_server`: Wrapper that calls the exec library function RemIntServer and returns its result to the caller.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then copies a fixed memory address to d0, then copies 12000 to a fixed memory address, then copies d0 to a fixed memory address, then copies an address to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then copies an address to a fixed memory address, then copies 64 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then copies an address to a fixed memory address, then copies 64 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then copies 0 to a fixed memory address, then copies 1 to a fixed memory address, then copies 16 to a fixed memory address, then copies 0 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `call_add_int_server`: Library stub: loads its arguments and the exec library base, calls AddIntServer and returns its result to the caller.
- `frag_move_moveq_rts`: Short code fragment that copies a fixed memory address to the memory at a0, then loads 0 into d0, then returns.
- `frag_movea_move_dbra_rts`: Short code fragment that copies an address to a4, then copies 81534 to a5, then copies 5 to d1, then copies the memory at a4 (advancing a4) to the memory at a5 (advancing a5), then loops back while counting down d1, then copies 0 to a fixed memory address, then copies 31 to a fixed memory address, then returns.
- `frag_cmpi_bne_rts_movea_cmpa_beq_move_j`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then returns, then copies a fixed memory address to a0, then compares a0 with 0, then branches if the last result was zero, then copies an address to d0, then copies d0 to the stack, then jumps to the address in a0.
- `frag_move_tst_beq_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then tests d0, then branches if the last result was zero, then calls another routine (2 times in a row), then copies 0 to a fixed memory address, then returns.
- `frag_move_movea_addq_cmpi_bcc_rts`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then copies 81535 to a0, then adds 1 to the memory at a0, then compares the memory at a0 with 60, then branches if the carry flag is clear, then returns, then copies 0 to the memory at a0.
- `frag_move_movea_addq_cmpi_bcc_rts_2`: Short code fragment that copies 51 to a fixed memory address, then copies 81534 to a0, then adds 1 to the memory at a0, then compares the memory at a0 with 24, then branches if the carry flag is clear, then returns, then copies 0 to the memory at a0.
- `cycle_multi_phase_counter_sequence`: Stores 52 into a global word, reads a byte from a counter location and increments it, then compares against a threshold; if below, it returns.
- `frag_jsr_move_rts`: Short code fragment that calls another routine, then copies 3 to a fixed memory address, then returns.
- `frag_jsr_move_rts_2`: Short code fragment that calls another routine, then copies 1 to a fixed memory address, then returns.
- `frag_moveq_or_move_bra`: Short code fragment that loads 0 into d0, then merges d0 into d4 (5 times in a row), then loads 0 into d0, then copies d0 to d0, then jumps to another point in the code.
- `render_numeric_hud_values`: Calls an OS library function at offset -342, then repeatedly calls another routine to render decimal digits by dividing byte values from several global addresses by 10 and passing remainders.
- `call_library_function_with_computed`: Masks d0 to 16 bits, multiplies by 14, adds an offset to form a pointer into a table, then reads two words from the argument area into d2 and d3.
- `store_coordinates_and_call_routine`: Saves registers d0 through d4 on the stack, then stores d0 into a global word at offset 4, shifts d1 left by 4 and stores it at offset 0, adds d2 to d0 minus 1 and stores at offset 6, shifts d3 left by 4 and adds to d1 storing at offset 2.
- `copy_four_blocks_of_longwords`: Saves a4 and a5, loads a destination pointer from a global and a source base from another global offset by 1440.
- `copy_blocks_to_planes`: Calls another routine, then copies four blocks of 1520 longwords each from a source buffer pointed to by a global variable into four destination regions offset by 1440, 8000, and 15520 bytes from a base address loaded from another global variable.
- `dispatch_sprite_render_entry`: Calls two subroutines with d0 saved on the stack, then masks d0 to 8 bits and multiplies by 12 to index into a table based at a global address.
- `scatter_bytes_to_bitplanes`: Computes a destination address in a planar bitmap buffer using two index registers multiplied by 40, then writes four consecutive bytes from a source table into four bitplane positions spaced 8000 bytes apart, repeating for a count of rows and advancing the destination by 40 bytes per row.
- `frag_movea_bra`: Short code fragment that copies an address to a1, then jumps to another point in the code.
- `expand_pixels_to_bitplanes`: Loops over a count in d6, writing groups of four bytes from a source pointer in a6 into four bitplane positions spaced 8000 bytes apart at the address in a4, interleaving four-byte chunks from a fixed table, and advancing the destination by 40 bytes and the table pointer by 4 bytes per iteration.
- `frag_move_jsr_bra`: Short code fragment that copies d0 to the stack, then calls another routine (2 times in a row), then jumps to another point in the code.
- `expand_pixels_to_bitplanes_2`: Pops a return address from the stack, masks d0 to 8 bits and multiplies by 12 to index into a sprite table, then calls a routine with a word at offset 8.
- `build_display_list_from_level_data`: Parses a level data block obtained by calling another routine, skipping three header bytes and two length-prefixed sub-blocks to read a count of entries.
- `frag_andi_subq_movea_move_bne_rts`: Short code fragment that masks d4 with 255, then subtracts 8 from d4, then copies 81810 to a5, then copies an indexed entry from a5 to d0, then copies d0 to a fixed memory address, then masks d0 with 255, then branches if the last result was not zero, then returns.
- `filter_and_collect_sprite_indices`: Stores a constant into a global word, adds 8 to d4, and loads a count from d0 into d6.
- `process_sprite_and_blit_entries`: Loops a number of times read from a global byte, reading two words per iteration from a table pointed to by a4.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `advance_wrapped_counters_in_table`: Loops a count in d2 times, loading a pointer from a4 and reading a 16-bit position at offset 0, a 16-bit increment at offset 2, and an 8-bit carry value at offset 5.
- `frag_movea_move_jmp`: Short code fragment that copies an address to a4, then copies an address to d1, then copies 9 to d2, then jumps to another point in the code.
- `frag_move_movea_jsr_subq_bne_rts`: Short code fragment that copies d2 to the stack, then copies an address to a4, then copies an address to d1, then copies 29 to d2, then calls another routine, then copies the top of the stack to d2, then subtracts 1 from d2, then branches if the last result was not zero, then returns.
- `frag_jsr_move_jmp`: Short code fragment that calls another routine, then copies 1 to d2, then jumps to another point in the code.
- `frag_jsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_movea_move_subq_bne_rts`: Short code fragment that copies an address to a4, then copies an address to a5, then copies 80 to d2, then copies the memory at a4 (advancing a4) to the memory at a5 (advancing a5), then subtracts 1 from d2, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `frag_movea_move_cmp_bne_rts`: Short code fragment that copies an address to a3, then copies a fixed memory address to a4, then copies the memory at a4 (advancing a4) to d6, then compares d6 with 0, then branches if the last result was not zero, then returns.
- `compare_and_update_display_blocks`: Reads a byte from a4 as an index, shifts it left by 2, and uses it to look up pointers and dimensions from three parallel tables.
- `fetch_bytes_via_library_calls`: Loops 6 times in an outer loop and 8 times in an inner loop, calling a library function at offset -318 from a global base to fetch a byte into a buffer pointed to by a3, then tests each bit of a word read from a table in a5; when the bit is set it calls another library function at offset -324 with incremented parameters.
- `draw_pixel_grid_via_graphics`: Reads a byte from the buffer pointed to by a3, then uses nested loops (outer 6 iterations, inner 8 iterations) to repeatedly call two graphics library functions through a global library pointer: first one function with the byte and a computed coordinate derived from d2 (shifted right by 1, minus 5), then another function with incremented coordinates.
- `empty_stub_routine`: The routine contains thirteen instructions but performs no observable operation; Ghidra decompiled it to a bare return with no data movement, no calls, and no register writes visible in the output.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `test_point_against_bounding_boxes`: Loops a count in d6, comparing two global 16-bit coordinates (at offsets from a base address) against four signed 16-bit bounds stored at consecutive words in the table pointed to by a4.
- `frag_sub_move_jmp`: Short code fragment that subtracts d0 from d0, then copies d0 to a fixed memory address (2 times in a row), then copies 47 to d0, then jumps to another point in the code.
- `dispatch_fragment_state_machine`: Reads a global state byte, clamps it to zero if greater than 11, then indexes a jump table of up to 12 entries and dispatches via an indirect jump.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_initialization_state`: Tests a global byte flag and branches to an alternate path if nonzero, otherwise calls two subroutines then invokes a routine with zero in d0.
- `frag_cmpi_beq_rts`: Short code fragment that compares a fixed memory address with 10, then branches if the last result was zero, then returns.
- `initialize_hardware_register_fields`: Writes a sequence of constant values to global memory locations: zeros, then 239, then reads back one location, then writes 0, 1, 16, 0, and 1 in sequence.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_bra`: Short code fragment that calls another routine (4 times in a row), then jumps to another point in the code.
- `frag_move_jsr_swap_jmp`: Short code fragment that copies d0 to the stack, then copies d1 to d0, then calls another routine, then copies the top of the stack to d0, then swaps the halves of d0, then calls another routine, then copies the top of the stack to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_bits_in_coprocessor_register`: Reads the longword at the address in a6, ORs it with the constant value from a global location (at address corresponding to a fixed address), and writes the result back.
- `copy_descriptor_blocks_to_buffers`: Sets a global byte to 1, saves registers, then reads a word from a table at a fixed address multiplied by 18 as an offset.
- `update_audio_channel_registers`: Returns immediately if a global byte is nonzero.
- `update_animation_frame_counter`: Reads an index from the structure in a0, scales it by 8 to locate a sub-entry, then compares two bytes at offsets 0 and 1.
- `advance_sprite_frame_counter`: Reads a sprite index from the pointer in a0, shifts it left by 4 to locate a sprite entry, and compares a frame counter at offset 2 against a limit at offset 0.

### Millenium - Return to Earth (1991)(Paragon)(US)[h Galahad].adf bytes 55808-81920 (code never loaded by a reference run)

- `xor_value_into_global_state`: XORs the value in d0 into a longword at offset -4 of the structure pointed to by a2, then writes zero and four sequentially into a global variable.
