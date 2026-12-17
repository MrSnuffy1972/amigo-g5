# Game 6053 (ball game, the (1991)(electronic zoo)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06053). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (907552 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 30 of 30 named (0 author symbols), 30 of 30 described (2 by rule, 26 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 730 of 730 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1304 of 1304 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7307 |
| code | 4286 |
| data | 1815 |
| padding | 704 |
| unused | 893440 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ball Game, The (1991)(Electronic Zoo)[cr CSL].adf:bootblock | 1 | 49 | 1 |
| logged disk load from Ball Game, The (1991)(Electronic Zoo)[cr CSL].adf boot-block load | 1 | 99 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 398 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 735 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 2 |

## Cases handled

- ball game, the (1991)(electronic zoo)[cr csl]/Ball Game, The (1991)(Electronic Zoo)[cr CSL].adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 211 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 515 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- ball game, the (1991)(electronic zoo)[cr csl]/Ball Game, The (1991)(Electronic Zoo)[cr CSL].adf: 1 logged loads cover 5632 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Ball Game, The (1991)(Electronic Zoo)[cr CSL].adf:bootblock

- `load_and_launch_chip_program`: Allocates memory via exec.AllocMem, loads a program into chip RAM using exec.DoIO in a loop while the I/O request reports busy, then configures display registers (DIWSTRT, DIWSTOP, DDFSTRT, DDFSTOP, BPL1MOD, BPL2MOD) and jumps to the loaded code at address 30000 decimal.

### logged disk load from Ball Game, The (1991)(Electronic Zoo)[cr CSL].adf boot-block load

- `push_word_and_shift_bitwise`: Pops a longword from the stack pointed to by a0, stores its low byte as a word at the address in a5, sets the extend flag via a rotate-right on d0, and returns.
- `extract_bit_from_word`: Shifts the 32-bit value in d0 right by one bit per iteration of a loop that runs d1 times (decremented from its input value).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `blit_sprite_rows_from_structure`: Reads a word offset at byte 10 of the structure in a0 to compute a source address relative to chip RAM base, then advances a0 past the structure header by adding the word at offset 8.
- `reset_state_and_dispatch_frame_2`: Calls several sub-routines in sequence, clears a large buffer of words pointed to by a global pointer to zero in a loop, zeroes a byte at offset 1 of the structure in a5, then sets multiple global variables including one to a fixed address and another to a routine address.
- `reset_state_and_dispatch_frame`: Calls several sub-routines, clears a large buffer of words pointed to by a global pointer to zero in a loop, and zeroes a byte at offset 1 of the structure in a5.
- `increment_and_clamp_sprite_counter`: Increments a byte counter at offset 0 of the structure in a1, wraps it to 28 when it exceeds 31, clamps a second byte at offset 20 so that it does not exceed 58 minus the counter, then copies both values into four parallel arrays at offsets 154/309/463/621 and 174/329/483/641 respectively.
- `increment_and_clamp_sprite_counter_2`: Loads the address of a global structure via PC-relative addressing, then increments a byte at offset 20 of that structure.
- `copy_alternating_sprite_data_blocks`: Toggles a flag byte at offset 121 of the structure in a5 to select between two source tables, then loops 10 times copying bytes from the chosen source into four interleaved destination arrays at offsets 154, 309, 463, and 621 of the structure in a1, advancing both pointers by one byte each iteration.
- `copy_alternating_block_data_rows`: Toggles a flag at offset 126 of the structure in a5 to choose between two source tables, then loops 7 times copying bytes from the selected source into four interleaved destination arrays at offsets 154, 309, 463, and 621; if the flag was previously set it instead writes fixed values (1, 0, 15, 15) to offsets 88-91 and sets a byte at offset 130.
- `clear_buffer_and_copy_tile_data`: Clears a byte buffer by writing zeros from the end down to index 28 (subtracting 28 from a global count), then sets bit 7 of the byte at offset 3.
- `clear_buffer_and_copy_sprite_data`: Clears a byte buffer by writing zeros from the end down to index 28 (subtracting 28 from a global count), then copies bytes from a source table into the buffer using a stride of 16.
- `blit_sprite_rows_from_table`: Reads a signed byte from the list in a0; if non-negative it decrements the value, uses it as an index into a table at address 54c28 (multiplied by 64), and copies 16 pairs of words into two interleaved destination buffers spaced 40 bytes apart, then advances past the byte and repeats until a negative terminator is found.
- `update_bitmask_bitmap_planes`: If a global frame counter is negative it returns immediately; otherwise it copies a 2-by-112 grid of 40-byte entries from a source table into a bitmap buffer at offset 1732, clears the following region to zero, increments the frame counter by 8, and for counters above 56 calls a sub-routine that merges bitmask data into four planar bitmaps using bitwise OR and AND-NOT operations across rows spaced 8000 bytes apart.
- `merge_bitmask_into_bitmap_planes`: Reads row count, column count, and offsets from a descriptor indexed by d0 in a1, then for each row loads four words of source data, computes their bitwise OR complement as a mask, and AND-OR merges each word into four bitmap planes spaced 8000 bytes apart across the number of columns.
- `blit_bitmask_planes_with_shifts`: Reads a global frame counter; if negative or zero it decrements a word at offset -10 of a local table and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_tst_beq_movea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a0 to a1, then calls another routine, then jumps to another point in the code.
- `clear_sprite_entry_table_slots`: Loops 32 times writing a zero longword followed by a zero word at successive addresses in a1, advancing the pointer by 6 bytes each iteration (36 bytes per slot across 32 entries), then returns.
- `shift_and_write_bitplane_data`: Loops 32 times reading longwords from a source table at address 555a8, right-shifts each by a variable amount in d2 (splitting into low and high word portions), writes the results as two words into the destination pointed to by a1, then advances the destination pointer by 40 bytes per iteration.
- `compute_bitmap_address_offset`: Combines coordinates in d0 and d1 into a single byte offset: extracts bits from d0 using masks and shifts, multiplies d1 by 40 (adding d1 shifted left by 3 and d1 shifted left by 5), adds the result to the base address stored at offset 146 of the structure in a5, and returns the pointer in a1.
- `compute_trajectory_velocity_components`: Decrements a countdown word at offset 0 of the structure in a1; when it reaches zero, calls a random-number routine three times to generate horizontal and vertical distances, then computes fixed-point velocity components by dividing one distance by the other using unsigned division.
- `process_entity_animation_data_stream`: Reads bytes from an animation data table indexed by a counter at offset 12 of the structure in a0, interpreting each byte as either a terminator or a command.
- `update_entity_physics_and_sprites_2`: Updates entity physics by reading velocity and gravity values from the object structure pointed to by a0, applying them to position fields in the global data area referenced via a4.
- `update_entity_physics_and_sprites`: Updates entity physics by reading velocity and gravity values from the object structure pointed to by a0, applying them to position fields with boundary checks against clamping values at offsets 84 and 92.
- `frag_moveq_movea_move_rts`: Short code fragment that loads 0 into d0, then copies an address to a0, then copies d0 to the memory at a0, then copies d0 to the memory at an offset from a0 (3 times in a row), then copies d0 to the memory at an offset from a4, then returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a4 (2 times in a row), then returns.
- `copy_bits_to_output_buffer`: Reads a byte from offset 148 of the structure in a4 as a bit source and iterates 8 times; for each set bit it copies a byte from a source array at offset 574 into a destination buffer at offset 270 indexed by a running position from offset 4 of a0, then writes a terminator byte (7) after the loop and clears a byte at offset 36 of a0.
- `frag_move_add_lea_adda_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0, then loads the address of an indexed entry from a4 into a1, then copies the memory at a1 to d0, then loads the address of the memory at an offset from a4 into a1, then adds the memory at an offset from a4 to a1, then copies d0 to the memory at a1, then copies d0 to the memory at an offset from a1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_flag_and_scan_table_entries`: If a global variable is zero and a byte at offset 126 of the structure in a5 is nonzero, it loops from index 3 down to 0, checking each entry in a table; for entries equal to -1 it calls another routine, otherwise it recurses into itself.
- `empty_stub_routine`: The routine contains no instructions and does nothing; it is an empty stub with zero instructions, likely serving as a placeholder or unused entry point called during chip program loading.
