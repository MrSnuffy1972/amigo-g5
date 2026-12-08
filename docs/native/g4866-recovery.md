# Game 4866 (Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04866). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 80 of 80 named (1 author symbols), 80 of 80 described (34 by rule, 32 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 68 of 68 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1899 of 1899 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 380947 |
| code | 6280 |
| data | 458379 |
| padding | 3290 |
| unused | 52224 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:stack | 2 | 392 | 12 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:demo | 3 | 483 | 17 |
| Run | 2 | 435 | 12 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:type | 2 | 117 | 2 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:cls | 2 | 20 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:wait | 2 | 24 | 4 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:output4 | 2 | 135 | 6 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:output5 | 2 | 188 | 21 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:bootblock | 1 | 105 | 5 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:output4: High Pressure Cruncher (xfd) stream found by ancient scan (40388 -> 139120 bytes) but only 0 of 24 sampled windows are in reference RAM: not used
- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:output4: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:stack

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_schedule_entry_fields`: Parses fields from a schedule entry indexed by a structure pointer: it reads digit characters from a data table, converts them to numeric values stored at offsets 136 through 156 of the structure, and conditionally parses a time-like field with colon and slash delimiters into offsets 232 and 220.
- `parse_digit_string_fields`: Reads a word from the structure in a1, uses it as an index into a table in a0 to fetch a base offset stored at offset 220, then reads successive bytes from that table entry and stores them at offsets 224 and 232.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_sprite_layout_dimensions`: Reads a longword at offset 216 of the structure in a1, shifts it right by one bit, and passes it with constant 30 as arguments to two library calls via a5 offsets 18 and 16 decimal.
- `parse_schedule_entry_from_buffer`: Reads an entry index from the structure in a1, fetches a four-byte pointer from the buffer in a0 at that scaled index, stores it at offset 220 of the structure, and clears offsets 224 and 228.
- `validate_digits_and_call_routine`: Computes an index from offsets 220 and 236 of the structure in a1 into the buffer in a0, reads two consecutive bytes at that index, and checks whether both are ASCII digits (48 to 57).
- `parse_sprite_frame_coordinates`: Reads four-byte entries indexed by a counter at offset 220 of the structure in a1, subtracting 48 from each byte to convert ASCII digits into numeric values for two coordinate pairs stored at offsets 236/224 and 236/228.
- `iterate_blitter_operations_loop`: Stores 60 at offset 228 and 1 at offset 232 of the structure in a1, then enters a loop that calls two library routines through a dispatch pointer in a5 using addresses loaded from offsets in a2.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:demo

- `__H0_org`: Initializes game resources by allocating memory, opening libraries, and setting up hardware registers.
- `copy_zeroed_block_set_fire`: Saves all data and address registers to a fixed memory area, restores them, then saves data registers again.
- `update_counter_and_interrupt`: Increments a counter at a specific memory location, decrements another counter, and if the second counter becomes negative it sets it to 5 and checks a global variable condition before updating the interrupt request register.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `update_color_and_data`: Updates a global word value by toggling its high bit, then copies data between memory locations based on the updated value, and finally transfers color values from a table to a hardware register.
- `build_cop1_display_list`: Builds two COP1 display-list segments in chip RAM at offset 128 of the custom registers, each consisting of a move instruction, a skip instruction, and seven pairs of incrementing position words copied from a table at offset 1028 in work RAM, terminated by end markers.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `configure_hardware_via_indexed_pointers`: Loads a word from a negative offset relative to a1 and d2 into a2 as a pointer, then writes a byte through that pointer at offset 146.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `initialize_blitter_dma_transfer`: Tests bit 6 of the DMACONR register at Custom offset 2; if set it skips ahead.
- `initialize_structure_fields`: Initializes various fields of a structure by copying values from registers to specific offsets, setting fixed values at certain locations, and writing predefined constants to multiple memory addresses with different sizes.
- `decode_chunky_bitmap_planes`: Decodes chunky-encoded bitmap data from the stream pointed to by a6 into four bit-plane buffers referenced through a pointer table.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_multisprite_tile_data`: Decodes compressed tile data from the stream in a6 into four parallel sprite planar bitmaps pointed to by a table at a0, writing one byte per plane per pixel row with a stride of 44 bytes.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Run

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at field offset 4 of each node.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_sprite_descriptor_fields`: Sets bit D0 modulo 8 in the byte at offset 0 of the structure in a1, then populates multiple fields of the sprite descriptor by calling an external function repeatedly and storing results at offsets 4, 8, 32, 36, 48, 52, 56, 60, 64, 68, and 72.
- `allocate_sprite_buffer_and_copy`: Reads a byte from a table indexed by the sprite index at offset 0 of the structure in a1, stores it at offset 20 and the source offset plus one at offset 24, then calls two routines via function pointers to allocate an 88-byte buffer.
- `copy_bytes_to_sprite_buffer`: Computes a destination offset by adding 11 to the value at offset 12 of the structure in a1, stores it at offset 16, then loops from index 0 to the count stored at offset 20 minus 1, copying one byte each time from the source table pointed to by a0 plus offset 24 into the destination buffer at a0 plus the computed offset times 4.
- `initialize_sprite_slot_fields`: Initializes fields of a sprite slot: stores a type byte of 10, sets a flag to 4, copies two longwords from a source slot index to the destination slot, clears one field, and writes another value into the slot.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `allocate_object_and_initialize`: Copies the value at offset 60 of the structure in a1 into offset 104, then sets up registers with constants (800 decimal, 88) and calls an indirect routine via a5.
- `initialize_object_entry`: Computes an index by summing two fields of the structure in a1, shifts it left by 2, and stores a pointer from offset 28 into the table at a0 at that byte offset.
- `reset_object_and_clear_fields`: Calls two routines via a function pointer with command codes 148 and 136, stores zero into offset 124 of the object in a1 and copies the value at offset 0 to offset 128, then calls another routine passing four fields from offsets 88 through 100.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:type

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found across all nodes.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:cls

- `open_dos_library`: Opens the DOS library through a function pointer stored in a global and calls a library entry on the result, returning the outcome of a second call or a fixed code of twenty when a flag is set.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:wait

- `frag_jsr_beq_movea_move_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a6, then copies a fixed memory address to d1, then copies 140 to d2, then copies a fixed memory address to d3, then calls another routine (2 times in a row), then returns.
- `frag_movea_lea_jsr_move_tst_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then tests d0, then returns.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:output4

- `decompresses_and_jumps_to_code`: Calls a helper twice to obtain two sizes, advances a source pointer by the first size and a destination pointer by the second, then toggles bit 1 of the CIAA_PRA register.
- `copy_or_fill_bytes_backwards`: Copies bytes from a source buffer pointed to by a2 into a destination buffer pointed to by a1, moving downward in memory, for the count in d0.
- `return_pointer_deref`: Returns the four-byte value stored at the address held in the address register, with no other work.
- `decode_lz_compressed_block`: Decodes a compressed data block by reading control bits from a packed bitstream via helper routines, writing literal bytes or copying back-references to a destination buffer at address a fixed address.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_right_with_refill`: Shifts a 32-bit bit buffer in d0 right by one bit at a time for the count given in d1, reloading the buffer from the preceding longword pointed to by a0 (moving downward) whenever it becomes zero.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:output5

- `frag_cmpi_beq_bsr_move_rts`: Short code fragment that compares a fixed memory address with 165, then branches if the last result was zero, then compares a fixed memory address with 24, then branches if the last result was zero, then calls another routine, then copies 0 to a fixed memory address, then returns.
- `frag_bsr_move_clr_jmp`: Short code fragment that calls another routine, then copies 33264 to a fixed memory address, then clears a fixed memory address, then calls another routine, then copies 16416 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_pending_events_and_update_sprites`: Enables interrupts by writing to the INTENA register, then polls four global event flags at offsets 452 through 460 in a loop, calling handler routines and clearing each flag when acknowledged.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 32767 to a fixed memory address, then copies 511 to a fixed memory address, then returns.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `frag_lea_movea_jsr_move`: Short code fragment that loads the address of a location in the code into a1, then copies a fixed memory address to a6, then loads the address of the memory at an offset from a6 into a0, then calls another routine, then copies d0 to a0, then copies the memory at an offset from a0 to a fixed memory address (4 times in a row).
- `frag_tst_rts`: Short code fragment that tests a fixed memory address (4 times in a row), then returns.
- `frag_move_bra_4`: Short code fragment that copies 117 to d0, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 109 to d0, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 93 to d0, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 61 to d0, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 5 to d0, then jumps to another point in the code.
- `read_joystick_and_set_direction_bits`: Reads four global flag variables at offsets from a base address, setting bits 3 through 6 in d0 accordingly, then writes the constant 125 followed by the computed value to the CIA port B register at address a fixed address.
- `frag_move_bra_nop_dbra_rts`: Short code fragment that copies 133 to d0, then jumps to another point in the code, then copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies d0 to a fixed memory address, then copies 45056 to d0, then loops back while counting down d0, then returns.
- `frag_btst_beq_bsr_bra_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_bset_bclr_move_dbra_bsr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 2500 to d0, then loops back while counting down d0, then calls another routine, then returns.
- `frag_bset_bclr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then returns.
- `frag_bclr_bset_move_dbra_bsr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 2500 to d0, then loops back while counting down d0, then calls another routine, then returns.
- `frag_bclr_bset_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then returns.
- `configure_disk_dma_and_wait`: Sets up disk DMA by writing to the Amiga custom chip registers DSKLEN, ADKCON, and DSKPTH, loading a longword from a global variable into the disk path register.
- `frag_move_btst_beq_dbra_moveq_rts_clr`: Short code fragment that copies 65535 to d0, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then loads 255 into d0, then returns, then clears d0, then returns.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - TFS].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `accumulate_exec_base_fields`: Accumulates values from multiple offsets of the Exec library structure pointed to by a6 into d0, calling a helper routine for each addition, then loops over two tables of longword pointers (12 entries starting at absolute address 8 and 31 entries starting at absolute address 64) adding each dereferenced value.
- `validate_and_dispatch_trap`: Stores the input value into a global variable, then checks the upper word against three constants (252, 32, and 248).
- `frag_add_move_cmpi_bne_beq_dbra_rts`: Short code fragment that adds d0 to d0, then copies d6 to the memory at an offset from a5, then compares the memory at an offset from a5 with 0, then branches if the last result was not zero, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `finds_trackdisk_device_entry`: Loads the Exec base from a global pointer, then calls FindName using the name at offset 350 of the Exec library structure to look up the trackdisk.device.
