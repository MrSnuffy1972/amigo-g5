# Game 3923 (HighwayHawks v1.0 2538): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03923). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4093428 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 22 of 22 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 542 of 542 named (0 author symbols), 542 of 542 described (374 by rule, 150 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4289 of 4292 (99.93%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6874 of 6874 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 10829 |
| code | 30332 |
| data | 2261221 |
| padding | 70 |
| unused | 1790976 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 408 | 49 |
| Disk.1:bootblock | 1 | 157 | 4 |
| logged disk load from Disk.1 boot-block load | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 157 | 9 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6100 | 452 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 52 | 28 |

## Cases handled

- HighwayHawks_v1.0_2538/HighwayHawks_v1.0_2538.hdf: hard-disk image (AmigaDOS OFS, 4352 blocks): its filesystem parses and all 6 files in it are byte-identical to the extracted tree HighwayHawks_v1.0_2538_hdf, which is recovered file by file; no block outside the filesystem holds data
- HighwayHawks_v1.0_2538/HighwayHawks_v1.0_2538_hdf/HighwayHawks/Disk.1: the boot block reads 5632 bytes from disk offset 16896 to an address (found statically); recovered as a unit
- 18 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 4028 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement
- HighwayHawks_v1.0_2538/HighwayHawks_v1.0_2538_hdf/HighwayHawks/Disk.1: 18 logged loads cover 0 bytes of the image
- HighwayHawks_v1.0_2538/HighwayHawks_v1.0_2538_hdf/HighwayHawks/Disk.1: blocks 11-21 (bytes 5632-11264) hold ASCII text
- HighwayHawks_v1.0_2538/HighwayHawks_v1.0_2538_hdf/HighwayHawks/Disk.2: boot area holds bytes but the checksum is invalid, so Kickstart never runs it

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `store_pointers_and_dispatch_methods`: Stores the incoming a0 pointer into a global variable, copies it to a5, then stores another code address into a second global.
- `frag_movea_adda_move_bsr_jmp`: Short code fragment that copies a location in the code to a4, then adds an address to a4, then copies a4 to the memory at an offset from a5 (2 times in a row), then adds an address to a4, then calls frag_move_addi_rts, then jumps to the address in a5.
- `frag_movea_jmp`: Short code fragment that copies an address to a3, then jumps to the address in a5.
- `frag_move_andi_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 65423, then returns.
- `frag_tst_movem_rte`: Short code fragment that tests a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_move_addq_rts`: Short code fragment that copies the top of the stack to a fixed memory address, then adds 2 to a7, then returns.
- `push_return_address_and_set_a3`: Makes room on the stack, moves the saved return address and a3 into the new slots, loads a3 with the address of the code at 3196, sets d0 to zero and d1 to a2, then returns.
- `set_bit1_in_a1_offset_e`: Pops the return address into d1, pushes the address of the code at 3196, pushes d1 back, sets bit 1 of the byte at offset 14 from a1, and returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_movem_bsr_tst_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then tests d0, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a6, then copies d0 to the memory at a6, then loads the address of a fixed memory address into a6, then returns.
- `frag_move_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_cmpi_beq_rts`: Short code fragment that loads 4 into d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then loads 1 into d0, then returns.
- `init_two_minus2_words_and_pointer_fields`: Writes minus two as a longword at a3, advances a3, stores the new a3 into fields of a4 and a2, writes minus two again, clears a word at a4 offset 386, skips the return address and returns.
- `copy_node_offsets_to_a3_fields`: Reads two pointers from offsets four and eight of the structure at a1; if non-null, copies the longword at offset four of each pointed node into offsets 50 and 54 of a3, then pops the return address.
- `return_minus_one_if_d0_nonzero`: Decrements d0, sets the byte to all ones if the result is nonzero, sign-extends it to a longword and returns that value in d0.
- `frag_moveq_not_ror_cmp_beq_lea_move_rts`: Short code fragment that loads 0 into d4, then inverts d0, then rotates d0 right by 1, then compares d0 with a location in the code, then branches if the last result was zero, then compares d0 with a location in the code, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies a fixed memory address to the memory at a1, then returns.
- `wait_for_vposr_change`: Compares a byte from a global variable with a byte from the custom chip vertical position register in a loop, then clears bit 5 of the CIAA control register A and returns.
- `compute_scaled_time_into_a2_offset`: Loads a pointer from pc-relative memory, multiplies its first longword by 1440, adds the second, scales by 60, adds the third divided by 50, stores the result at offset 198 of a2 and restores registers.
- `evaluate_disk_status_and_format_output`: Reads a byte index from offset 67 of a3 and clears a status byte at offset 31 of the structure in a1.
- `frag_moveq_bchg_seq_rts`: Short code fragment that loads 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `frag_move_addi_rts_3`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `toggle_bit_and_increment_counter`: Reads a byte from offset 67 of a3, uses it to clear a corresponding bit in a global bitmask.
- `frag_movem_movea_clr_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then clears d0, then copies 32768 to d1, then calls another routine, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.
- `call_set_s_r`: Library stub: loads its arguments and the exec library base, calls SetSR and returns its result to the caller.
- `frag_movem_andi_lea_movea_jsr_move_bset`: Short code fragment that saves registers on the stack, then masks d0 with 3, then loads the address of a location in the code into a0, then copies a fixed memory address to a6, then calls another routine, then copies d1 to an indexed entry from a0, then sets bit d0 of the memory at a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_bra`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_rts`: Short code fragment that tests d2, then branches if the last result was negative, then copies an indexed entry from a0 to d3, then copies d3 to d1, then returns.
- `frag_move_bra_2`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_bsr_jmp`: Short code fragment that loads the address of the memory at an offset from a5 into a6, then calls another routine, then jumps to the address in a6.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `save_registers_and_call_dispatch_methods`: Saves registers d0-d1 and a0-a2/a6 on the stack, loads a code address into a0, retrieves a global pointer into a2, and calls offset 52 of that structure.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `call_method_and_jump_to_handler`: Pops a return address from the stack into a1, loads a function pointer from the memory at a5, saves registers d0-d1/a0-a2 on the stack, retrieves a global dispatch table into a2, copies the loaded pointer into a1, loads another code address into a0, calls offset 100 of the dispatch table, restores registers, pushes a code address, and jumps to the loaded function pointer.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `tiny_moveq_move_rts`: Small routine of 3 instructions that loads 0 into d0, then copies d0 to d1, then returns.
- `frag_jsr_clr_move_rts`: Short code fragment that calls the routine whose address is in a1, then clears d1, then copies d0 to d1, then returns.
- `parse_chunked_data_with_allocation`: Reads a count from offset 4 of a3 and iterates over chunks pointed to by a0.
- `frag_addq_movea_adda_move_bclr_rts`: Short code fragment that adds 2 to the top of the stack, then copies an indexed entry from a1 to a1, then adds the memory at an offset from a0 to a1, then copies a1 to d1, then clears bit 31 of d1, then copies d1 to a1, then returns.
- `frag_addq_movea_adda_movem_move_bclr_rt`: Short code fragment that adds 2 to the top of the stack, then copies an indexed entry from a4 to a4, then adds the memory at an offset from a6 to a4, then saves registers on the stack, then copies a4 to d1, then clears bit 31 of d1, then copies d1 to a4, then restores saved registers from the stack, then returns.
- `frag_addq_movea_adda_movem_move_bclr_rt_2`: Short code fragment that adds 2 to the top of the stack, then copies an indexed entry from a3 to a3, then adds the memory at an offset from a1 to a3, then saves registers on the stack, then copies a3 to d1, then clears bit 31 of d1, then copies d1 to a3, then restores saved registers from the stack, then returns.
- `frag_pea_move_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.

### Disk.1:bootblock

- `parse_hunk_headers_2`: Processes AmigaDOS hunk type codes from a data buffer and updates pointers in a table based on the parsed values, handling different hunk types including code, data, and relocation entries.
- `parse_hunk_headers`: Processes AmigaDOS hunk type codes from a data buffer and updates pointers in a table based on the parsed values.
- `copy_screen_data`: Allocates memory for screen buffers using a system call, then copies pixel data between memory locations in a pattern of 1760 words per iteration across multiple buffer pairs.
- `swap_bits`: Swaps adjacent bits in each word of a buffer, performing bit manipulation operations on the data pointed to by a0 register.

### logged disk load from Disk.1

- `load_hunk_and_relocate`: Loads an AmigaDOS hunk file into memory, processes its relocation entries (types 1001 through 1004) to build a table of fixup addresses and values, then applies those relocations by adding base addresses to the target locations in the loaded code.
- `process_hunk_relocation_entries_2`: Skips zero words at the start of the hunk data pointed to by a0, reads a count of entries, then iterates over them checking for AmigaDOS hunk type code 1001 (executable).
- `frag_cmpi_bne_move_lsl_adda_bra`: Short code fragment that compares the memory at an offset from a0 with 1002, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 2, then copies a0 to the memory at a3 (advancing a3), then adds d0 to a0, then copies a0 to the memory at a3 (advancing a3), then jumps to another point in the code.
- `frag_cmpi_bne_movem_move_lsl`: Short code fragment that compares the memory at an offset from a0 with 1003, then branches if the last result was not zero, then saves registers on the stack, then copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 2, then copies 65536 to d1.
- `frag_jsr_movem_move_bra`: Short code fragment that calls another routine, then restores saved registers from the stack, then copies d0 to the memory at a3 (advancing a3), then copies a0 to the memory at a3 (advancing a3), then jumps to another point in the code.
- `process_hunk_relocation_entries`: Iterates over hunk entries checking for executable type code, skipping non-executable hunks by their length field.
- `allocate_copy_and_free_buffer`: Allocates two memory blocks via Create (one of 71680 bytes, one of 2 bytes), then fills the larger buffer by repeatedly copying 272 words from a source into it across 12 iterations, calling a routine at offset -456 in the library pointed to by a6 after each iteration while updating fields at offsets 28, 36, 40 and 44 of the structure in a2.
- `swap_adjacent_bit_pairs_in_words`: Loops over half the count in d0, reading each word from the buffer at a0.
- `install_fast_memory_handler`: Clears three longwords at fixed addresses a fixed address, a fixed address (set to a fixed address), and a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_20`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_21`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_42`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_43`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_44`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_45`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_46`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_47`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_48`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_23`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_49`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_50`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_24`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_51`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_25`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_26`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_52`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_27`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_28`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_53`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_54`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_29`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_55`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_56`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_57`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_30`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_31`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_58`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_59`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_32`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_60`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_33`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_61`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_62`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_63`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_64`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_34`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_65`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_35`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_66`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_36`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_37`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_67`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_68`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_38`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_69`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_70`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_39`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_40`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_71`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_72`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_73`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_74`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_75`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_76`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_77`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_78`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_79`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_80`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_41`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_42`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_43`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_44`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_81`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_82`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_83`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_84`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_85`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_45`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_46`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_47`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_86`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_87`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_88`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_89`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_90`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_91`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_92`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_93`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_94`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_95`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_96`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_97`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_98`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_99`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_100`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_48`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_49`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_101`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_102`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_103`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_104`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_50`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_51`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_105`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_106`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_107`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_108`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_52`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_109`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_110`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_111`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_112`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_113`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_114`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_115`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_116`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_117`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_118`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_119`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_53`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_120`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_121`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_122`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_123`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_124`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_125`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_126`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_127`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_128`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_129`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_130`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_131`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_132`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_133`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_54`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_134`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_55`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_135`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_136`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_56`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_57`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_137`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_138`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_139`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_58`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_140`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_141`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_142`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_143`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_59`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_60`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_144`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_145`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_146`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_147`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_148`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_149`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_61`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_62`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_150`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_151`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_152`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_63`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_64`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_153`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_154`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_65`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_66`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_67`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_68`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_155`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_ori_andi_jmp`: Short code fragment that merges 196 into the memory at a6, then masks an indexed entry from a6 with 0, then jumps to another point in the code.
- `jump_vector_entry_156`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_157`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_69`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_70`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_71`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_72`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_73`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_158`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_74`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_159`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_75`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_76`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_160`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_161`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_162`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_163`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_77`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_164`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_165`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_78`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_79`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_166`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes_80`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_81`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_game_and_main_loop`: Checks available chip memory via Exec, allocates a resource buffer, initializes subsystems by calling numerous subroutines, copies 32 color register values from a table to the hardware palette, sets up DMA and interrupt control registers, then enters a main loop that polls joystick input (CIAA data at offset 2 of custom chips), manages frame timing counters, and dispatches game logic updates each iteration.
- `load_audio_sample_to_channels`: Calls a sample-parsing routine with a fixed identifier and size 2, then stores the result.
- `start_audio_dma_playback`: Checks a global pointer for non-zero; if null it returns.
- `load_three_audio_samples_to_channels`: Calls a sample-parsing routine three times with different identifiers (16, 24, and 128), each time storing the result.
- `frag_tst_beq_lea_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies 40 to the memory at an offset from a0, then copies 33281 to the memory at an offset from a0, then returns.
- `frag_tst_beq_lea_move_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies 63 to the memory at an offset from a0, then copies 33282 to the memory at an offset from a0, then returns.
- `stop_and_free_audio_channels`: If a global flag is nonzero, sets AUD2VOL to 10 and DMACON to 33284 (enabling DMA channels) then returns.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 8 to a1, then copies 3 to d0, then copies a0 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `load_resource_and_copy_data`: Loads a fixed address into a0 and calls another routine at a fixed location.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `compute_scaled_vertical_position_delta`: If d0 is zero it returns immediately.
- `frag_move_eor_rol_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then exclusive-ors d1 into d0, then rotates d1 left by d0, then copies d1 to a fixed memory address, then copies a fixed memory address to d1, then exclusive-ors d1 into d0, then rotates d1 left by d0, then copies d1 to a fixed memory address, then returns.
- `configure_dma_interrupt_modes`: Tests bit 2 of a global flags byte and, if set, writes custom DMA control register offset 150 to 33284 and interrupt enables at offset 154 to 33280.
- `allocate_two_memory_blocks`: Loads an Exec library base into a6, then calls offset -194 in that library twice with arguments 500 and 2 to allocate two memory blocks of 500 bytes each.
- `frag_movea_move_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then copies 2 to d1, then copies 1500 to d0, then calls another routine, then copies d0 to a fixed memory address, then copies 2 to d1, then copies 1500 to d0, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `update_audio_volume_from_position`: Calls another routine, then reads a global 32-bit position value, shifts it right by 13 bits, multiplies by a scaling factor from a global word, and clamps the result to plus or minus an address.
- `update_active_object_state`: Advances a per-frame state machine for an active object selected by a global index into a pointer table at base address plus a scaled offset of six times the index.
- `process_event_dispatch_message`: Clears a global word, then if another global counter is non-positive computes a scaled offset by multiplying two globals and conditionally negating and shifting the result, adding it to an accumulator.
- `allocate_and_init_object`: Calls another routine to get a pointer, stores it globally, sets its type to 6 with bit 3 of the flags word set, copies two global values into offsets 4 and 8, then loops through a table of 52-byte entries adding the value at offset 8 to each entry and writing results starting at offset 60 until an end marker is found, finally clearing the word at offset 56.
- `frag_btst_ori`: Short code fragment that tests bit d0 of d0, then merges 64 into d0, then merges 128 into d0, then merges 0 into d0.
- `process_keyboard_scancode_input`: Decrements a global countdown timer; when it reaches zero, resets it to 7 and reads the CIAA keyboard serial data register, rotates and inverts the scancode byte, then dispatches through a series of comparisons against seven distinct encoded values.
- `frag_move_ror_not_rts`: Short code fragment that copies a fixed memory address to d0, then rotates d0 right by 1, then inverts d0, then returns.
- `frag_jsr_cmp_rts`: Short code fragment that calls another routine, then compares d0 with 89, then returns.
- `update_volume_from_joystick`: Reads the JOY1DAT register and checks multiple joystick direction bits to decide whether to decrement a global accumulator by fixed amounts or call another routine for a scaled delta.
- `dispatch_sound_effect_handler`: Calls another routine that returns zero or nonzero; if zero, it tests bit 2 of a global byte and exits if set.
- `spawn_sound_effect`: Allocates an effect structure, initializes its type and fields from a lookup table and global pointers, then configures DMA for audio channel 3 by writing to the length, control, and address registers.
- `process_sound_and_audio_events`: Checks two global flags, spawns a sound effect via a lookup table indexed by a field at offset 56 of a structure, decrements a counter and sets a status bit, then if an audio sample pointer is nonzero configures the Amiga audio DMA registers for playback.
- `process_audio_and_event_queue`: Starts DMA audio playback by loading pointers and parameters from globals and jumping to a shared handler.
- `start_dma_audio_playback`: Loads two pointers from fixed addresses into d0 and d1, reads a word from a global into d2, sets d3 to 63, then jumps to a shared handler.
- `detect_joystick_fire_release`: Reads the CIAA Parallel Register A (joystick fire buttons), XORs it with a stored previous value, and returns -1 if bit 7 transitioned from set to clear in the new reading, otherwise returns 0.
- `increment_bcd_timer_by_five`: Adds the BCD constant 5 to a three-byte BCD counter spanning consecutive bytes at offsets from a base address, propagating carries with ABCD across each byte.
- `add_bcd_value_to_counter`: Adds a four-byte BCD value loaded from a global variable (starting at the least significant byte) to a four-byte BCD counter using successive ABCD instructions with carry propagation.
- `decrement_counter_and_check_table`: Tests a signed word counter; if non-negative, subtracts another global value from it and checks whether the result went negative.
- `frag_move_movea_jmp`: Short code fragment that copies an indexed entry from a0 to d7, then copies an indexed entry from a0 to d0, then copies an indexed entry from a0 to a5, then copies an indexed entry from a0 to a4, then copies a fixed memory address to a3, then jumps to another point in the code.
- `dispatch_two_bitfield_pairs`: Extracts bits 0-1 from two global words, scales each by shifting left 2 to form byte offsets, and calls a shared routine with those offsets and a base pointer in a0.
- `dispatch_eight_bitfield_pairs`: Performs eight sequential calls to a shared routine, each time extracting different bit fields (masks 1, 4, 3, or 6) from two global words and scaling them into byte offsets with shifts or additions.
- `toggle_bitmapped_display_pixels`: Loads a base pointer from a global and adds an offset to reach the end of a bitmap region.
- `toggle_bits_in_bitmapped_region`: If a word in a3 is nonzero it computes the complement against 127, pushes that value onto the stack, calls a helper routine, then calls another routine with values from a4 and a5.
- `toggle_bits_in_bitmap_loop`: Loops d7 times, each iteration processing a long value in d1.
- `process_sprite_list_entries`: Iterates over a linked list of sprite entries starting from a table at a fixed address, filtering by type or flag bits, then computes screen coordinates from a global offset and checks whether each entry falls within a rectangular region.
- `frag_jsr_clr_rts`: Short code fragment that calls another routine, then clears d0, then returns.
- `frag_cmpi_beq_move_jsr_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 3, then branches if the last result was zero, then copies 750 to a fixed memory address, then calls another routine, then copies 1 to d0, then returns.
- `frag_addi_cmpi_ble_move_jsr_rts`: Short code fragment that adds 6 to a fixed memory address, then compares a fixed memory address with 42, then branches if the comparison was less or equal, then copies 42 to a fixed memory address, then calls another routine, then copies 1 to d0, then returns.
- `frag_addi_cmpi_ble_move_jsr_rts_2`: Short code fragment that adds 6 to a fixed memory address, then compares a fixed memory address with 42, then branches if the comparison was less or equal, then copies 42 to a fixed memory address, then calls another routine, then copies 1 to d0, then returns.
- `frag_jsr`: Short code fragment that calls another routine.
- `frag_movea_bset_bne_clr_move_rts`: Short code fragment that copies a fixed memory address to a0, then sets bit 0 of a fixed memory address, then branches if the last result was not zero, then clears the memory at an offset from a0 (2 times in a row), then copies 9 to the memory at an offset from a0, then clears a fixed memory address, then returns.
- `resolve_object_vertical_overlaps`: Iterates two passes over a linked list of object pointers at a global table, selecting type-5 objects on lane 2 that are not flagged inactive.
- `frag_move_tst_bne_jmp`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies a fixed memory address to d2, then copies 63 to d3, then tests d0, then branches if the last result was not zero, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies a fixed memory address to d2, then jumps to another point in the code.
- `start_audio_dma_channel_three`: Checks that a global long sample length is nonzero, then configures custom chips: disables DMA via offset 150, sets audio DMA enable at offset 154 and interrupt request at offset 156 to 1024, writes half the sample length to AUD3LEN (offset 212), stores a period value and the full sample length to AUD3LCH (offset 208), fills a global long with -1, and sets bit 3 in a global flags byte.
- `start_audio_dma_channel_two`: Checks that a global long sample length is nonzero, disables DMA interrupts at offset 154, then tests bit 6 of a status byte and reads DMACONR to verify bit 2 is clear.
- `start_audio_dma_playback_2`: Checks a global variable for a nonzero value, then configures the CIA custom chips by writing to DMACON at offset 154 and INTENA at offset 150 of the custom chip base.
- `process_entity_collision_events`: Iterates two entity linked lists starting from a global pointer table, matching entities of type 3 against entities of type 1 by comparing their position fields at offset 46 and spatial grid coordinates derived from offsets 56, 58, and 60.
- `update_hawkway_entity_state`: Updates an entity's state machine by checking global flags for collision or boundary conditions, adjusting vertical position based on speed, and managing animation frames via a pointer table.
- `reset_state_and_start_audio`: Clears bit 0 of a global byte, zeroes two global words, stores the value 3 at offset 56 and zero at offset 58 of the structure pointed to by a0, then returns.
- `frag_move_muls_asr_sub_neg_add_addi_rts`: Short code fragment that copies d0 to the stack, then multiplies d0 by d1 (signed), then shifts d0 right by 7, then copies d0 to d1, then shifts d1 right by 5, then subtracts d1 from d0, then negates d0, then adds the top of the stack to d0, then adds 160 to d0, then returns.
- `frag_move_muls_addi_divs_rts`: Short code fragment that copies d0 to d1, then multiplies d0 by 142 (signed), then adds 200 to d1, then divides d0 by d1 (signed), then returns.
- `compute_scaled_offset_value`: Adds 350 to the input in d0, arithmetic-shifts right by 4, and tests for zero.
- `compute_second_scaled_offset`: Adds 350 to the input in d0, arithmetic-shifts right by 4, and tests for zero.
- `advance_object_position_and_check_bounds`: Adds a global delta to a position accumulator and clamps it to negative one if overflow occurs.
- `frag_move_jmp_2`: Short code fragment that copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_bclr_jsr_suba_rts`: Short code fragment that clears bit 2 of a fixed memory address, then calls another routine, then subtracts 4 from a2, then returns.
- `update_projectile_position_and_check`: Updates a projectile's vertical position by adding a scaled velocity offset, computes a screen coordinate from a depth value using two multiplicative scaling steps (one with factor at offset 38 and one with a distance-based term), stores the result at offset 20 of the structure in a0.
- `update_entity_track_and_direction`: Clears bit 3 of the flags at offset 2 of the entity in a0, then if bit 1 is set decrements a countdown word at offset 30 by a global variable and, when non-negative, indexes a terrain table scaled by that value to compute a clamped direction or slope stored at offset 26 before branching onward.
- `update_object_spawning_and_steering`: Decrements a countdown at offset 14 of the object in a0, and when it reaches zero searches a table for a free slot, allocates a new object via another routine, initializes its position from two global variables and its type from a lookup table, then sets a spawn direction.
- `frag_move_addq_lsr_bcs_tst_bne_addi_bra`: Short code fragment that copies a fixed memory address to d1, then copies the memory at an offset from a0 to d0, then adds 1 to d0, then shifts d1 right by d0, then branches if the carry flag is set, then tests the memory at an offset from a0, then branches if the last result was not zero, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_subi_bra`: Short code fragment that compares the memory at an offset from a0 with 2, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_btst_bne_bra`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `update_object_sub_position`: Reads a target sub-position word from a table indexed by an object field at offset 42, computes a clamped movement step from the object's speed field at offset 32 (capped at an address), and advances or retreats the sub-position long at offset 50 toward the target by that step.
- `clamp_distance_and_adjust_sub_position`: Computes the difference between two long values in d1 and d2, clamps it to a minimum given in d3, and stores the result as a long at offset 50 of the entity structure in a0.
- `update_entity_position_and_track`: Advances an entity's accumulated position by adding 65536 to a sub-position field at offset 32 and sign-extending a delta into the long at offset 46, then computes the distance from a global camera position.
- `update_entity_screen_position`: Computes screen coordinates from entity velocity and camera offset, applies terrain-based adjustments from a lookup table, selects a sprite index via threshold comparisons, adjusts position by half the sprite dimensions, and sets bit 3 in the status byte at offset 2.
- `find_index_in_word_table`: Loops up to 14 times, comparing a 16-bit value in d0 against successive words pointed to by a1.
- `spawn_roadside_object_from_table`: Checks that a global counter is below 6 and a status bit is clear, then uses two random-number calls to select an entry from a roadside-object table (requiring its size field to be under 3000 and its position not beyond the current track position) and a bitmask test on a probability word.
- `clear_globals_and_process_tables`: Clears three consecutive longwords in global variables, then loads a pointer to the first table and iterates while each entry is nonzero, calling another routine for each.
- `frag_movea_move_lsl_lea_jmp_rts`: Short code fragment that copies d0 to a0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a3, then copies an indexed entry from a3 to a3, then jumps to the address in a3, then returns.
- `update_sprite_vertical_position`: Decrements a 16-bit timer at offset 30 of the structure in a0 by a global speed value, then uses the resulting index to look up a vertical offset from a six-byte-per-entry table and stores it at offset 26.
- `update_sprite_position_and_flags`: Computes a new value at offset 26 of the structure in a0 by subtracting the current value from 127, multiplying by d2, adding a word from offset 14 of another structure in a1, and storing the negated result.
- `frag_btst_beq_bclr_cmpi_bne_jsr_rts`: Short code fragment that tests bit 7 of the memory at an offset from a0, then branches if the last result was zero, then clears bit 1 of a fixed memory address, then compares the memory at an offset from a0 with 3, then branches if the last result was not zero, then clears bit 3 of a fixed memory address, then calls another routine (2 times in a row), then returns.
- `generate_sine_displacement_table`: Generates a table of 32-bit signed displacement values into a global buffer at address a fixed address using fixed-point arithmetic.
- `build_display_list_frame`: Writes Blitter wait and move commands into a display list buffer, then conditionally copies eight pre-built longwords from a global table.
- `pack_bitfield_into_long_word`: Takes two 16-bit inputs in d0 and d1, adds 128 to d0 and 44 to d1 (clamping d1 to 255 if it overflows past 256), then shifts and rotates individual bits of both values into a 32-bit accumulator in d2 via repeated left-shift-with-extend and rotate-left operations.
- `build_gradient_byte_table`: Loops 49 times, each iteration computing a sequence of decreasing values starting at 127 and stepping by an amount derived from multiplying the loop index by 142 then dividing by the index plus 200.
- `update_road_segment_queue`: Advances a frame counter stored in a global variable, and once it exceeds 49, decrements five countdown timers; when any timer reaches zero the corresponding road segment entry is shifted from one buffer to another.
- `transform_word_pairs_via_subroutine`: Copies four longwords from one block of global variables to another, then processes eight consecutive words in pairs by loading each word into d5 and calling a shared subroutine that transforms it; the high word is processed first (after a swap), then the low word, and the two results are recombined into a longword stored back to the source location.
- `sum_nibbles_and_scale`: Extracts four hexadecimal nibbles from the value in d5, sums them, divides the total by 3, adds 4, then clamps the result to a maximum of 15.
- `configure_blitter_dma_transfers`: Performs four blit operations by polling bit 6 of DMACONR until the blitter is idle, then setting BLTCON0, BLTCON1, BLTDPTH, and BLTSIZE registers; two operations fill a region with a constant pattern using BLTAFWM set to 511 or 256, while the other two copy from chip memory pointers offset by 5118 bytes using BLTCON0 of 2544 with mask mode 10 and clear Ram00dff044.
- `initialize_blitter_copy`: Waits until the blitter is not busy by polling bit 6 of the DMA control register, then clears the blitter modulo and control registers, sets BLTCON0 to 256, loads a source pointer from a global table into BLTDPTH, sets BLTSIZE to 8212, and stores that same pointer back into the global variable.
- `frag_move_movea_lea_jmp`: Short code fragment that copies an address to a fixed memory address, then copies 2 to a fixed memory address, then copies 127 to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies a fixed memory address to a6, then copies 5 to d0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `initialize_custom_display`: Waits for the blitter to finish by polling the DMA control register, then sets interrupt enables, display window start and stop positions, resets DMA channels, and sets audio volume.
- `reset_audio_and_copper_state`: Silences all four audio channels, clears a global counter, then conditionally loads copper list values from a table into chip memory and swaps two linked-list pointers.
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `rotate_state_and_update_color`: Checks two flag bits in a global status byte; if bit 4 is clear and bit 3 is set with a counter at least 6, it rotates three words within a structure and copies eight bytes to a chip memory address, then clears the counter.
- `dispatch_interrupt_request_bits`: Reads the 16-bit interrupt-request register into a global word variable, then tests bit 1 of that variable and branches to one handler if set, otherwise tests bit 2 and branches to another handler if set.
- `update_copper_scroll_display`: Updates copper list scroll values for BPL1-6PTH based on global coordinates, selects color palettes from tables, and calls display list and audio reset routines.
- `frag_move_rte_2`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `handle_audio_interrupt_requests`: Checks two global long-word flags; if the first is nonzero it clears it, sets bit 2 of a status byte, loads stored period and volume values into the AUD3 channel registers, and writes an interrupt request.
- `copy_audio_sample_buffer`: Checks a status bit and a flag bit, then validates two global pointers before computing a byte count clamped to 1500.
- `frag_jsr_move_beq_movea_clr_bset_jmp`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then copies d0 to a0, then copies 4 to the memory at an offset from a0, then clears the memory at an offset from a0, then sets bit 3 of the memory at an offset from a0, then jumps to another point in the code.
- `clamp_signed_delta_value`: Reads a word from a global variable, shifts it right by 1 (or by 2 if another global is nonzero), then clamps the result so it does not exceed a stored bound or fall below its negation.
- `frag_jsr_cmpi_bcs_subi_blt_rts`: Short code fragment that calls another routine (2 times in a row), then compares a fixed memory address with 6826, then branches if the carry flag is set, then subtracts 2 from a fixed memory address, then compares a fixed memory address with 2, then branches if the comparison was less, then subtracts 2 from a fixed memory address, then returns.
- `process_joystick_input_with_cooldown`: Tests a global counter and decrements it if nonzero before exiting; otherwise checks several flag bits in global status bytes and reads JOY1DAT to detect directional input, then adjusts a global position variable by adding or subtracting 200 or 300 depending on which direction bit is set, clamping the result against a threshold of 200 or 300.
- `allocate_audio_sample_buffers_2`: Calls a helper to set up five audio buffers, then allocates memory of size 40960 bytes through the Graphics library.
- `allocate_audio_sample_buffers`: Loops d4 times, each iteration computing an offset from d2 shifted right by 3 multiplied by d3, then calls a function at negative offset 198 of the library pointer stored in a global variable with tag value 65538 and stores the returned pointer into the buffer pointed to by a2, advancing a2 by 4 bytes each iteration.
- `frag_movea_move_jsr_beq_dbra_rts`: Short code fragment that copies a fixed memory address to a6, then copies a0 to a3, then copies 2 to d2, then copies 2 to d1, then copies 1920 to d0, then calls another routine, then copies d0 to the memory at a3 (advancing a3), then branches if the last result was zero, then loops back while counting down d2, then returns.
- `frag_jsr_btst_bne_jmp`: Short code fragment that calls another routine (3 times in a row), then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then calls another routine (4 times in a row), then jumps to another point in the code.
- `update_two_counters_and_spawn_sprites`: Increments a global word counter by 50, divides it by 10 to get a quotient, then calls another routine twice with sprite type 13 and 21, layer 23, and parameter 1, passing the quotient as data.
- `process_four_flag_bits_and_spawn_sprites`: Tests and clears bits 0 through 3 of a global flags byte sequentially.
- `spawn_four_sprites_from_two_bytes`: Reads two consecutive global bytes, extracts the high nibble from each via a right shift by 4, and calls another routine four times total with sprite type values 23, 31, 42, and 50, layer 4, and parameter cleared to zero.
- `compute_audio_channel_period`: If a status bit is clear, it searches a table of threshold words to find an index whose entry exceeds a global value, stores that index, then looks up a signed factor from the table, shifts it left by 7, multiplies by a global constant, and divides by a shifted version of the global (clamped to 3840).
- `initialize_sprite_with_global_data`: Loads a structure pointer into a6, copies two 32-bit globals to offsets 4 and 8, stores the low nibble of d0 at offset 58 and words from d1, d2, d3 at offsets 20, 26, and 56.
- `initialize_sprite_with_a0_data`: Loads a structure pointer into a6, copies two 32-bit globals to offsets 4 and 8, stores the low nibble of d0 at offset 58 and words from d1, d2, d3 at offsets 20, 26, and 56.
- `reset_counters_and_run_subsystems`: Sets a global word to 65535, calls two subroutines, then clears that word and resets three pairs of counter/threshold globals (each threshold set to 42), calling a spawn routine for each pair in sequence.
- `scroll_blit_four_rows_downward`: Decrements a global counter by a value from another global, clamping it to zero if negative.
- `frag_addi_move_movea_clr_jmp_rts`: Short code fragment that adds 1 to a fixed memory address, then copies a fixed memory address to d1, then copies 1600 to a0, then copies 105 to d0, then adds 3 to d1, then clears d2, then jumps to another point in the code, then returns.
- `update_scroll_and_blit_strip`: Multiplies a global value by a speed factor and subtracts the result from a scroll-position counter, clamping it to zero if negative.
- `frag_addi_move_subi_movea_jmp_rts`: Short code fragment that adds 1 to a fixed memory address, then copies a fixed memory address to d1, then copies d1 to d2, then subtracts 1 from d2, then copies 1616 to a0, then copies 225 to d0, then adds 3 to d1, then jumps to another point in the code, then returns.
- `frag_move_mulu_divu_cmp_beq_bgt`: Short code fragment that copies a fixed memory address to d0, then multiplies d0 by 42 (unsigned), then divides d0 by 260 (unsigned), then compares d0 with a fixed memory address, then branches if the last result was zero, then branches if the comparison was greater.
- `decrement_counter_blit_four_regions`: Decrements a global counter by one, loads an offset from a table at address 1640 in decimal into a0, clears a secondary value, then jumps to another routine with d0 set to 85 and d1 incremented by 3.
- `frag_move_cmp_beq_bgt`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then branches if the comparison was greater.
- `blit_four_screen_regions_via_blitter`: Waits for the blitter to become idle by polling DMACONR bit 6, sets BLTADAT to 65535 and BLTCON0/BLTCON1 for a fill pattern, then loops four times writing BLTCPTH, BLTDPTH, BLTBPTH, and BLTSIZE of 66 to perform four blit transfers using source pointers from a table at the global address and destination addresses computed from offsets in the structure pointed to by a6.
- `blit_screen_region_and_toggle_flags`: Computes a byte offset from two global words, waits for the blitter, then sets up BLTCON0 to 4042 with modulo and mask registers for a block transfer.
- `scale_value_by_speed_thresholds`: Reads a global word into d1 and conditionally shifts it right by 1 or 2 based on comparisons of another global variable against thresholds 152, 168, negative 248, and negative 256; then computes the difference from d0, calls a helper routine if positive to get a result in d2 multiplied by 3 or 6 depending on a flag, or returns the difference shifted right by 7 if negative.
- `find_nearest_divisor_offset`: Computes a value from the word at a global variable by doubling it, OR-ing in bytes from adjacent global locations, and adding the original word to form a candidate divisor.
- `frag_adda_movea_jsr_move_rts`: Short code fragment that adds a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then copies a fixed memory address to d0, then returns.
- `allocate_and_load_view_data`: Adds an offset from a global pointer to the source pointer in a0, allocates memory of the size stored at offset 4 of the structure via the Graphics library, and if allocation succeeds calls another routine with the allocated buffer and its size.
- `frag_clr_jmp`: Short code fragment that clears d2, then jumps to another point in the code.
- `allocate_and_initialize_memory_blocks`: Loops 109 times, each iteration allocating a 65536-byte memory block via an indirect call through a global pointer table and then calling another routine with the returned pointer in a0.
- `frag_movem_lea_move_beq_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then copies the memory at a1 to d0, then branches if the last result was zero, then copies d0 to a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `dispatch_through_pointer_table`: Saves registers d1-d6 and a0-a6 on the stack, loads the address of a global long variable into a1, and reads it into d0.
- `frag_jsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_tst_bne_move_addi_rts`: Short code fragment that loads the address of a fixed memory address into a1, then tests the memory at a1 (advancing a1), then branches if the last result was not zero, then copies a0 to the memory just below a1 (moving a1 down), then adds 1 to a fixed memory address, then returns.
- `frag_movem_move_lea_bra`: Short code fragment that saves registers on the stack, then copies a0 to d0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_movem_move_lea_bra_2`: Short code fragment that saves registers on the stack, then copies a0 to d0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `remove_entry_from_linked_list`: Decrements a global counter by 1, then searches a table of long pointers starting at a fixed address for an entry matching the pointer in a0.
- `sort_object_list_by_priority`: Performs multiple passes over a table of pointers at a fixed address, comparing pairs of adjacent objects.
- `sort_object_list_by_depth_value`: Performs multiple passes over a table of pointers at a fixed address, comparing adjacent pairs of objects by the long value at offset 46 in each structure.
- `frag_move_lea_jsr`: Short code fragment that copies a fixed memory address to d0, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0.
- `frag_move_addi_dbra_rts`: Short code fragment that copies 4 to d1, then copies d0 to the memory at a0 (advancing a0), then adds 8000 to d0, then loops back while counting down d1, then returns.
- `allocate_and_load_view_data_2`: Calls a memory allocation routine with size 2 in d0 and a source pointer loaded from a fixed address.
- `frag_move_add_jsr_addi_rts`: Short code fragment that copies 65024 to d0, then adds a fixed memory address to d0, then calls another routine, then copies d0 to a fixed memory address, then adds 35840 to d0, then copies d0 to a fixed memory address, then adds a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `frag_movea_move_jsr_tst_beq_rts`: Short code fragment that copies a fixed memory address to a6, then copies 2 to d1, then calls another routine, then tests d0, then branches if the last result was zero, then returns.
- `load_view_from_indexed_table`: Reads a global index, multiplies it by 52 to offset into a pointer table, adds a base address, and calls the view-loading routine with a source structure.
- `load_view_from_second_table`: Reads a different global index, shifts it left by 2 to index into a second pointer table at a fixed address, adds a base address, and calls the same view-loading routine with a separate source structure.
- `load_view_from_third_table`: Reads a global index, multiplies it by 14 to offset into a pointer table at a fixed address (reading from offset 10 within each entry), adds a base address, and calls the view-loading routine with its own source structure.
- `load_view_and_toggle_bitmap_bits`: First loads a view using a hardcoded offset of 160 added to a base address, then in a second path reads two words from the structure in a6 (offsets 20 and 26), bounds-checks them against 319 and 126, computes a bit position and byte offset, then iterates over four bitmap pointers from a global table clearing or setting specific bits at offsets 0 and 40 within each bitmap row.
- `process_entity_table_entries`: Loops through a table of 10-byte records starting at a fixed address, reading a BCD-encoded byte from offset 0, converting it to binary, multiplying by values at offsets 6 and 8, dividing each product by 33, adding the original multiplier back, calling a scaling routine on each result, and storing the two outputs at offsets 2 and 4 of the record.
- `convert_binary_to_bcd_digits`: Takes a 16-bit value in d0, repeatedly divides it by a shrinking divisor (starting at 1000 and divided by 10 each iteration), extracts each decimal digit via the quotient, and accumulates packed BCD results into d1 by multiplying each digit by a shifting multiplier that starts at 4096 and shifts right by 4 bits each step.
- `process_game_frame_update`: Performs BCD arithmetic on global counters, updates display parameters, polls joystick input from the CIA port A register, and dispatches game logic based on a mode variable controlling entity processing.
- `subtract_bcd_values_and_dispatch`: Subtracts two BCD-encoded byte pairs from indexed positions in a table pointed to by a0, storing the 16-bit BCD result into a global word.
- `frag_jsr_jmp_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_jsr_jmp_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to d0, then copies 203 to d1, then copies 183 to d2, then copies 1 to d3, then copies 6 to d4, then returns.
- `frag_jsr_movea_jmp`: Short code fragment that calls another routine, then copies a fixed memory address to a0, then jumps to another point in the code.
- `process_entity_table_entries_2`: Calls another routine, loads a global pointer into a0, then jumps to a shared code path.
- `frag_clr_movem_jsr_rts`: Short code fragment that clears d3, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_jmp_2`: Short code fragment that copies a fixed memory address to a0, then jumps to another point in the code, then copies a fixed memory address to a0, then jumps to another point in the code.
- `rotate_and_call_subroutine_in_loop`: Computes a shift amount from a counter in d4 subtracted from 8, shifts a value in d0 left accordingly, then enters a loop controlled by d4.
- `add_bcd_bytes_to_accumulator`: Adds four bytes from a buffer pointed to by a0 with index d2 into a four-byte BCD accumulator at consecutive global addresses (offsets 46 through 49), using abcd for decimal-adjusted addition with carry propagation from the most significant byte down.
- `subtract_bcd_bytes_from_accumulator`: Subtracts four bytes from a buffer pointed to by a0 with index d2 from a four-byte BCD accumulator at consecutive global addresses (offsets 46 through 49), using sbcd for decimal-adjusted subtraction with borrow propagation from the most significant byte down.
- `copy_display_parameters_to_buffer`: Saves a0 and a1 on the stack, then copies two words from global addresses into a destination buffer starting at a fixed address, followed by a long from a third global address.
- `swap_two_word_arrays_until_sentinel`: Loads two table addresses into a0 and a1, swaps three pairs of values between global variables and entries at a1 (two words and one longword).
- `poll_joystick_direction_changes`: Reads the JOY1DAT register, extracts movement bits by shifting and XORing, then tests bit 0 for horizontal and bit 8 for vertical direction.
- `build_coprocessor_command_list`: Selects a color constant based on a global mode variable, then writes a sequence of display-list commands into a buffer pointed to by a global pointer: two word values from a local table indexed by the mode variable, interleaved with 65280 padding words and long constants controlling position and drawing parameters.
- `handle_joystick_direction_input`: Tests bits 1 of two consecutive bytes at offset 12 and 13 in the Custom joystick data register area.
- `initialize_color_palette_registers`: Calls a display-list builder, then writes four identical color triplets (red 4095, green 3003, blue 2184) into consecutive hardware color registers starting at COLOR17 using a loop of 4 iterations.
- `initialize_game_scene`: Clears status flags, loads three audio samples into channels, checks the fire button on the joystick port, then configures two sprite-like structures with position coordinates and view offsets while calling delay routines between each setup step.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_add_jmp`: Short code fragment that copies a fixed memory address to a6, then copies 117 to the memory at an offset from a6, then copies 80 to the memory at an offset from a6, then copies 68 to d1, then adds the memory at an offset from a6 to d1, then copies d1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_add_jmp_2`: Short code fragment that copies a fixed memory address to a6, then copies 117 to the memory at an offset from a6, then copies 80 to the memory at an offset from a6, then copies 88 to d1, then adds the memory at an offset from a6 to d1, then copies d1 to the memory at an offset from a6, then copies 1 to d0, then jumps to another point in the code.
- `frag_movea_move_add_jmp_3`: Short code fragment that copies a fixed memory address to a6, then copies 136 to the memory at an offset from a6, then copies 134 to the memory at an offset from a6, then copies 36 to d0, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a6, then copies 3 to d0, then jumps to another point in the code.
- `advance_sprite_frame_with_wraparound`: Clears the 16-bit frame counter at offset 58 of the structure in a6, decrements a global variable by 1, and compares it with d0.
- `frag_move_bset_beq`: Short code fragment that copies 10 to d0, then sets bit 1 of a fixed memory address, then branches if the last result was zero, then copies 3 to d0.
- `frag_clr_cmp_bhi_rts`: Short code fragment that clears a fixed memory address, then compares d0 with a fixed memory address, then branches if the comparison was higher (unsigned), then returns.
- `fill_bitmask_and_render_rows`: Copies a0 into a6, sets bit 0 of a flag byte, then loads a pointer from offset 60 of the structure and adds the value at offset 4 to reach a sub-structure.
- `render_sprite_list_with_type_filter`: Sets bit 0 of a flag byte, loads a structure pointer from a global into a6, sets two configuration words to 127 and 4, and calls another routine.
- `render_blitter_sprite_with_clipping`: Checks a type field at offset 0 of the structure in a6 and a flag bit 3 at offset 2, then computes sprite dimensions and position from fields in the structure and its referenced data.
- `draw_sprites_with_clipping_loop`: Sets up a counter of 4 iterations and loads a table of bitmap pointers.
- `configure_blit_from_sprite_dimensions`: Computes a clipped width and height from coordinate bounds in d0-d3, sets bit flags in d6 for clipping on each axis, then programs the Amiga blitter registers (BLTCON0, BLTCON1, BLTAPTH, BLTBMOD, BLTCPTH, BLTDPTH, BLTSIZE, etc.) with source and destination pointers derived from a base address table indexed by d6.
- `process_linked_list_collision_checks`: Walks a linked list of objects starting from a global pointer, checking each object's type field at offset 0 for values 1 or 5 and testing bit 1 at offset 2.
- `initialize_race_parameters_and_cleanup`: Clears a 2203-byte buffer to zero and a 19-byte buffer to 255, then computes race parameters from a table entry by scaling values with fixed-point multipliers and storing results into global variables.
- `convert_packed_bytes_to_words`: Loops over a count from a global variable, reading three bytes per iteration from a fixed data area starting at an absolute address.
- `frag_lea_jsr_clr_move_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a2, then clears the memory at an offset from a2, then copies a fixed memory address to d7, then calls another routine, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_jsr_clr_move_jmp_2`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a2, then clears the memory at an offset from a2, then copies a fixed memory address to d7, then jumps to another point in the code.
- `frag_jsr_lea_clr_move_jmp`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a2, then clears the memory at an offset from a2, then copies a fixed memory address to d7, then calls another routine, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `unpack_packed_bytes_and_decode_bitmaps`: Loads a source address into a0 and calls another routine, then clears the long at offset 4 of a descriptor structure in a2 and loads a global value into d7.
- `select_entry_decode_and_jump`: Computes an index from a global word by multiplying it by 6 (shift left 2 plus shift left 1), uses that offset into a table at a fixed address to load a pointer, and calls another routine with it.
- `initialize_bitmap_structure_pointers`: Clears a 16-bit register, loads four pointer registers with addresses of bitmap data blocks, then calls another routine that saves three longwords at offsets 0, 4, and 8 of the structure in a3.
- `unpack_bitmaps_and_compute_dimensions`: Saves three longwords at offsets 0, 4, and 8 of the structure in a3, then indexes into a table at an absolute address using a global index multiplied by 14 to store a word from offset 8 of that entry into another global.
- `decode_bitmaps_and_advance_pointers`: Saves registers d2-d7 and a2-a6, calls another routine with the pointer in a1, then sets the word at offset 2 of a descriptor structure in a2 to 24 and the long at offset 4 to 40.
- `decode_rle_bitmaps_to_buffer`: Decodes RLE-compressed bitmap data from a descriptor structure pointed to by a2 into a temporary buffer at a global address, then copies the decoded rows into destination pointers stored in that same structure.
- `test_bitmaps_then_fill_palette`: Computes a byte offset from d4 and d5 (dividing d4 by 8 and adding d5 times 40), then tests a specific bit position in two bitmap pointers loaded from the structure at a0.
- `load_audio_samples_into_hardware`: Repeatedly loads an address into a0, sets d1 to 2 or 1, and calls a file-loading routine that returns a pointer in d0.
- `parse_8svx_audio_header`: Calls a file-loading routine and checks that it returned a non-null pointer.
- `frag_tst_beq_move_cmp_rts`: Short code fragment that tests the memory at a1, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to d7, then compares d7 with the memory at a1 (advancing a1), then branches if the last result was zero, then returns.
- `parse_ilbm_chunk_headers`: Loads an ILBM file via a sub-routine, then walks through its chunks by comparing four-byte chunk identifiers against known tags (BMHD, BODY, CMAP) using a string-compare helper.
- `send_empty_copper_list`: Loads a pointer to a global structure, zeroes the long at offset 36 and sets the word at offset 28 to 9, then calls the graphics library's load-view function with this structure.
- `load_view_and_apply_color_shifts`: Sets up a view structure from parameters in a0 and a1 (source pointer, dimensions, type 2), calls the load-view function, enables interrupts via INTENA register write of 32832, calls a routine through a global table, then disables interrupts with INTENA set to 64 and calls the unload-function.
- `wait_for_view_load_completion`: Calls the load-view function with a structure whose type field is set to 13, stores the value at offset 32 of that structure into a global variable, then enters a loop calling an external routine until the value at offset 32 changes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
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
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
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
