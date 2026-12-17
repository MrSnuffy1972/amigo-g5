# Game 5551 (Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05551). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2705120 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 80 of 80 named (0 author symbols), 80 of 80 described (33 by rule, 44 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 467 of 467 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 37888 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1751 of 1751 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 184257 |
| code | 5966 |
| data | 2250402 |
| padding | 10031 |
| unused | 254464 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf:bootblock | 1 | 53 | 3 |
| logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf boot-block load | 1 | 1224 | 62 |
| logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 452 | 14 |
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf bytes 591872-629760 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf: custom-format (non-DOS) disk, 1735 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 2 of 3)(1)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 2 of 3)(1)[cr Angels].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: custom-format (non-DOS) disk, 1264 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf: the boot block reads 22528 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf: the boot block reads 176128 bytes from disk offset 629760 to an address (found statically); recovered as a unit
- 6 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf: bytes 591872-629760 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf: 3 logged loads cover 236544 bytes of the image
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf: blocks 2-1152 (bytes 1024-590336) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.88)
- Shadow of the Beast II (1990)(Psygnosis)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf: blocks 1574-1715 (bytes 805888-878592) hold ASCII text
- shadow of the beast ii (1990)(psygnosis)(disk 3 of 3)(2)[cr angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 3 of 3)(2)[cr Angels].adf: blocks 990-1759 (bytes 506880-901120) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.72)
- 1 never-loaded region(s), 37888 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 1153024 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf:bootblock

- `write_boot_chip_code_and_jump`: Calls two subroutines separated by a series of nops, then writes the address from a0 into a hardware register at absolute address a fixed address.
- `load_chip_code_via_doio`: Fills an IORequest in a1 with command 2, sets the data address to a fixed address and length to a fixed address, then calls exec.DoIO followed by a jump to the loaded code at a fixed address.
- `frag_lea_move_eor_cmpi_beq_sub_addq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then exclusive-ors d0 into the memory at a0, then compares the memory at a0 with an address, then branches if the last result was zero, then subtracts the memory at a0 from d0, then adds 4 to a0, then jumps to another point in the code, then returns.

### logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 3)(Boot)[cr Angels][f NTSC Onyx][t +1 Thyrone].adf boot-block load

- `clear_blitter_source_memory_region`: Calls a helper routine with a fixed offset, then loads the address of a local code area into a1 and a count into d1.
- `compute_blitter_source_and_size`: Loads the Custom chip base into a5, shifts d1 right by 1 into d2 and d3, masks d1 with 65472, subtracts it from d2 to get a remainder, calls a helper routine to reset blitter state fields, then shifts d1 left by 1, adds it to a1 as an offset, and stores the remainder in d1 masked to 6 bits plus 64.
- `reset_blit_state_fields`: Tests bit 6 of a status byte at offset 2 of the structure pointed to by a5 and loops back while that bit is set; otherwise clears the longwords at offsets 68 and 100, writes the constant 900 in decimal as a longword at offset 64, stores the pointer from a1 into offsets 80 and 84, and stores the word from d1 into offset 88.
- `store_pointer_and_trap`: Stores the address of a global variable into a global pointer location and then raises a system trap with number 0 and no arguments.
- `copy_vectors_and_patch_trap`: Copies three longwords from a PC-relative data table into global variables at offsets 96, 124, and 128.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `patch_trap_and_store_handler`: If the global variable at offset 96 is nonzero, it complements that byte.
- `frag_lea_move_rte`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address (2 times in a row), then returns from the exception.
- `run_boot_initialization_sequence`: Raises the processor interrupt mask to 7, saves the ExecBase vector into a global variable and zeroes it, then calls a long chain of initialization subroutines covering hardware setup, display list building, and sprite decoding.
- `frag_move_lea_clr_movea_rts`: Short code fragment that copies a5 to the stack, then loads the address of a fixed memory address into a5, then copies 128 to the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies 32896 to the memory at an offset from a5, then copies the top of the stack to a5, then returns.
- `frag_move_lea_bset_movea_rts`: Short code fragment that copies a5 to the stack, then loads the address of a fixed memory address into a5, then copies 2031 to the memory at an offset from a5, then sets bit 15 of d1, then copies d1 to the memory at an offset from a5, then copies the top of the stack to a5, then returns.
- `copy_bytes_and_set_flag`: Copies 23 bytes from a PC-relative source table to a fixed destination starting at absolute address 208 using a DBRA loop.
- `clear_longword_table_entries`: Reads a longword from a PC-relative table and writes its four words in swapped order to offsets 2, 6, 10, and 14 of a structure at a PC-relative address.
- `frag_lea_movea_adda_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a1, then copies a1 to a2, then adds 6400 to a1, then adds 12800 to a2, then copies a1 to the memory at a0 (advancing a0), then copies a2 to the memory at a0, then returns.
- `swap_pair_and_write_blt_fields`: Swaps two consecutive longwords at a PC-relative pair of addresses by exchanging them through d0.
- `start_blt_fill_transfer`: Waits until bit 6 of DMACONR at Custom base in a5 is clear, then zeroes BLTDPTH and BLTSIZE, writes a fixed address to BLTCON0, sets both BLTAPTH and BLTDPTH to the address from a global pointer, and writes 12816 to BLTSIZE to start a blitter fill.
- `start_blt_copy_transfer`: Waits until bit 6 of DMACONR is clear, then sets BLTCON0 to a fixed address and BLTDPTH to all-ones.
- `blit_bitmask_rows_and_copy_data`: Sets up BLTCON0 for a 32-wide bitmapped transfer with BLTDMOD of 30, then loops 16 times over rows and 16 times over columns, reading byte indices from a table to compute source offsets shifted left by 5.
- `frag_movea_adda_move_dbra_rts`: Short code fragment that copies a location in the code to a0, then adds 50060 to a0, then copies the memory just below a0 (moving a0 down) to d1, then copies 511 to d0, then copies the memory just below a0 (moving a0 down) to the memory at an offset from a0, then loops back while counting down d0, then copies d1 to the memory at an offset from a0, then returns.
- `decode_bitmask_to_word_table`: Checks a global byte against 7, incrementing it if not equal or resetting it to zero and processing entries otherwise.
- `wait_vpos_zero_update_display_lists`: Waits until bits 0 through 8 of VPOSR are zero, then calls an initialization routine.
- `decode_nibble_packed_sprite_rows`: Reads nibble-packed command bytes from a buffer in a1, decoding opcodes 5 through 12 as control commands (skip, set offset, advance) and all other opcodes as sprite row data.
- `decode_nibble_packed_command_bytes`: Reads one or two bytes from the buffer pointed to by a1, rotates each right by 4 to extract nibbles, combines them into a word in d2 (high byte from the second read, low byte from the first), then branches unconditionally to another routine.
- `compute_nibble_differences`: Iterates 16 times over two source pointers, extracting nibbles from words using a mask of 3840 shifted right.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 14 into d0, then copies the memory at a1 to d1, then copies the memory at an offset from a1 to the memory at a1 (advancing a1), then loops back while counting down d0, then copies d1 to the memory at a1, then returns.
- `frag_lea_moveq_move_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a1, then loads 14 into d0, then copies the memory at an offset from a1 to d1, then copies the memory at an offset from a1 to the memory just below a1 (moving a1 down), then loops back while counting down d0, then copies d1 to the memory just below a1 (moving a1 down), then returns.
- `build_blitter_command_list_buffer`: Writes a long sequence of Blitter wait, load-mask, and move commands into a command buffer at chip memory offset 19808 from the global base.
- `emit_blitter_list_commands`: Loops 16 times writing a sequence of Blitter wait, load, and move commands to a command buffer via pointer a1.
- `configure_blt_consecutive_transfers`: Waits for the Blitter busy bit in DMACONR to clear, then sets BLTCON0 to a fixed address, BLFCON to a fixed address, BLTAPTH/B/CLTDPTH to source and destination addresses derived from a global base, and starts a transfer of 64 words.
- `frag_moveq_btst_beq_lea_clr_rts`: Short code fragment that loads 0 into d0, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then tests bit 2 of a fixed memory address, then branches if the last result was zero, then loads the address of a location in the code into a1, then clears the memory at a1, then loads the address of a location in the code into a1, then clears the memory at a1, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_tst_bne_moveq_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then calls another routine, then loads 1 into d0, then jumps to another point in the code.
- `dispatch_command_by_d2_mode`: Calls two subroutines; if the first returns nonzero, exits early.
- `frag_lea_cmpi_beq_rts`: Short code fragment that loads the address of a location in the code into a0, then compares the memory at a0 with 1, then branches if the last result was zero, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_lea_move_andi_mulu_rol_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies the memory at a0 to d0, then masks d0 with 255, then multiplies d0 by 39 (unsigned), then copies an indexed entry from a1 to d1, then copies an indexed entry from a1 to d2, then copies an indexed entry from a1 to d3, then rotates d2 left by 4, then returns.
- `toggle_flag_and_dispatch_command`: Tests a global byte flag; if clear, inverts it, reads a byte from the buffer in a0 to form a word index, toggles bit 0 of a corresponding entry in a table, then stores d3 and d1 into one of two global parameter blocks depending on whether that bit is now set or clear, calling another routine with count 8.
- `frag_lea_move_moveq_bsr_rts`: Short code fragment that loads the address of a location in the code into a1, then copies d3 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then loads 8 into d1, then calls another routine, then loads 0 into d0, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `increment_or_decrement_bcd_display`: Increments a word at a2, calls another routine, then stores two parameter bytes into a global buffer.
- `decrement_bcd_counter_entry`: Compares a 16-bit value in d1 against the word at a2, and if they differ decrements the low byte using SBCD with carry to perform BCD subtraction.
- `format_nibbles_as_ascii_digits`: Masks d1 to 16 bits, extracts three 4-bit nibbles, converts each to its ASCII digit by adding 30 and swapping nibble halves, packs the three characters into a long with two leading spaces, stores it at offset 4 of the buffer in a1, then calls another routine passing d3 as count.
- `initialize_display_command_loop`: Stores two pointers into a global table, calls a setup routine with counter 8, then loops over display entries reading nibble-packed command bytes from a buffer via another routine.
- `frag_btst_bne_movem_lea_lsl_move_bra`: Short code fragment that tests bit 0 of d5, then branches if the last result was not zero, then saves registers on the stack, then loads the address of a location in the code into a1, then shifts d6 left by 1, then copies 32768 to an indexed entry from a2, then jumps to another point in the code.
- `update_copper_list_and_read_joystick`: Loops over entries writing 32769 to a word table indexed by a shifted counter, stores two bytes into a command buffer and calls a sprite decoder subroutine each iteration.
- `process_mouse_port_movement`: Reads JOY0DAT, compares the high byte with a stored global value, and if changed computes a delta to select a table entry from a 39-byte-stride table at address a fixed address.
- `blt_copy_single_block`: Computes a source address by taking a global base minus 32, adding an offset derived from rotating a byte at offset 2 of the argument structure left by 4 bits and shifting left by 8.
- `frag_movea_move_moveq_bsr_rts`: Short code fragment that copies the memory at a2 to a1, then copies the memory at an offset from a2 to a2, then copies a2 to the stack, then loads 8 into d1, then calls another routine, then copies the top of the stack to a1, then loads 0 into d1, then calls another routine, then returns.
- `frag_moveq_bsr_move_bra`: Short code fragment that loads 0 into d2, then calls another routine, then copies d1 to d2, then calls another routine, then jumps to another point in the code.
- `wait_for_matching_table_entry`: Reads VHPOSR twice to compute a bit-shifted index masked to 3 bits, then uses that index to look up a 16-bit word in a local table.
- `initialize_tables_and_set_flag`: Fills four entries each in two tables with alternating values from d1 and d2 at offsets 0, 8, and 24 within each 32-byte entry.
- `adjust_coordinate_pair_bounds`: Reads two 16-bit values at offsets 2 and 6 from a structure at global base plus 20012, splitting each into high and low bytes.
- `frag_movea_adda_moveq_move_lsr`: Short code fragment that copies a location in the code to a0, then adds 20012 to a0, then loads 0 into d7, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then copies d0 to d2, then copies d1 to d3, then shifts d0 right by 8, then shifts d1 right by 8.
- `clamp_and_store_coordinate_pair`: ORs a constant into a stack location pointed to by a3, then decrements d1 unless it equals 164, increments d2 unless it is already -1, and decrements d3 unless it equals 61.
- `clear_and_link_display_list`: Clears 103 longwords (412 bytes) starting at global base plus 48640 by writing zeros in a loop.
- `frag_lea_move_rol_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then copies 862 to d0, then copies the memory at a1 to d1, then rotates d1 left by 4, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `decompress_freed_data_block`: Checks for a four-character tag at the start of a source buffer, returning minus one if absent.
- `frag_lsr_roxl_subq_bne_move_moveq_btst`: Short code fragment that shifts d2 right by 1, then rotates d0 left through the extend flag by 1, then subtracts 1 from d3, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d2, then loads 32 into d3, then tests bit 0 of d0, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_roxl_subq_bne_move_dbra`: Short code fragment that loads 0 into d0, then shifts d2 right by 1, then rotates d0 left through the extend flag by 1, then subtracts 1 from d3, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d2, then loads 32 into d3, then loops back while counting down d1, then returns.
- `frag_addq_btst_bne_move_rts`: Short code fragment that adds 1 to a fixed memory address, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then copies 102 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clamp_coordinates_and_store_pair`: Adjusts three byte registers (d1, d2, d3) with boundary checks: decrements d1 unless it equals a certain value, increments d2 unless it is already minus one, and decrements d3 unless it equals 61.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_lea_bclr_tst_beq_bset_bra`: Short code fragment that loads the address of a location in the code into a5, then clears bit 0 of the memory at an offset from a5, then tests d0, then branches if the last result was zero, then sets bit 1 of the memory at an offset from a5, then jumps to another point in the code.
- `populate_dispatch_pointer_table`: Clears bit 1 of a byte at offset 290 in the structure pointed to by a5, then writes seven PC-relative code addresses into consecutive longwords starting at offset 0 of that same structure.
- `select_display_entry_by_index`: Loads a global structure base into a5, masks d0 to a byte, and branches if zero.
- `initialize_display_from_input_buffer`: Sets bit 1 in CIAA_PRA, clears several bytes in a global structure via a5, copies data from an input buffer in a0 to multiple offsets in that structure, then loops four times reading word entries from the input buffer and writing pointer values and flags into a table at offset 32 of the structure.
- `frag_tst_bne_moveq_move_bclr_rts`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a5 to d0, then copies d0 to a fixed memory address, then clears bit 0 of the memory at an offset from a5, then returns.
- `process_display_command_stream`: Reads opcode bytes from a command buffer pointed to by a2 within a structure in a0, dispatching on negative values: opcodes 254, 253, 252, 251, and 255 select different handlers that compute dimensions via table lookups and multiplication, set flags at various offsets, and write to DMACON. A positive opcode is stored directly.
- `frag_move_bra`: Short code fragment that copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_movea_adda`: Short code fragment that copies d0 to the memory at an offset from a5, then jumps to another point in the code, then copies a4 to a3, then adds d2 to a3, then copies a3 to the memory at an offset from a0 (2 times in a row), then copies a2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 1 to the memory at an offset from a5, then copies d0 to the memory at an offset from a5 (2 times in a row), then clears the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_clr_bra_2`: Short code fragment that copies 255 to the memory at an offset from a5, then copies d0 to the memory at an offset from a5 (2 times in a row), then clears the memory at an offset from a5, then jumps to another point in the code.
- `clear_blitter_modulo_and_set_bit`: Clears bit 0 of a global flag byte, then loops four times clearing 16-bit words at successive offsets in the custom chip register area starting from offset an address.
- `process_display_command_stream_2`: Iterates over eight display-slot structures (64 bytes each, indexed via d7), reading signed opcode bytes from command buffers referenced by word offsets in a descriptor table pointed to by a1.
