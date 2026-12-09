# Game 6089 (bug bash (1990)(microtec)[cr oracle][t +3 oracle]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06089). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (945120 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 282 raw-word lines |
| Functions named and described | pass, 217 of 217 named (0 author symbols), 217 of 217 described (39 by rule, 148 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3590 of 3590 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 13312 bytes, 6 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7198 of 7234 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 33756 |
| code | 69734 |
| data | 784236 |
| padding | 50 |
| unused | 57344 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf:bootblock | 1 | 31 | 1 |
| logged disk load from Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf boot-block load | 1 | 155 | 2 |
| logged disk load from Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf boot-block load | 1 | 155 | 2 |
| logged disk load from Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf boot-block load | 1 | 257 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6182 | 183 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 103 | 2 |
| Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf bytes 13824-27136 (code never loaded by a reference run) | 1 | 340 | 6 |

## Cases handled

- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: custom-format (non-DOS) disk, 1643 non-empty blocks: matched against track-loaded segments
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: the boot block reads 13312 bytes from disk offset 483328 to an address (found statically); recovered as a unit
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: the boot block reads 3072 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: the boot block reads 2048 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 3500 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 89 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: bytes 13824-27136 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: runtime segment an address +A4FA
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address, 1 address+address, 1 immediate
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: 4 logged loads cover 31744 bytes of the image
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: 81 track-loaded blocks found in recovered runtime segments and classified through them
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 8-10 (bytes 4096-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.94)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 15-25 (bytes 7680-13312) outside the filesystem hold data, not code (opcode density 0.058, entropy 5.22)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 131-131 (bytes 67072-67584) outside the filesystem hold data, not code (opcode density 0.027, entropy 3.82)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 137-418 (bytes 70144-214528) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.89)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 420-425 (bytes 215040-218112) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.62)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 427-931 (bytes 218624-477184) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.30)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 985-995 (bytes 504320-509952) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.20)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 997-1059 (bytes 510464-542720) outside the filesystem hold data, not code (opcode density 0.003, entropy 2.53)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 1062-1484 (bytes 543744-760320) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.98)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 1496-1506 (bytes 765952-771584) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.41)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 1518-1528 (bytes 777216-782848) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.49)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 1540-1572 (bytes 788480-805376) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.88)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 1584-1594 (bytes 811008-816640) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.33)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 1606-1616 (bytes 822272-827904) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.13)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 1628-1638 (bytes 833536-839168) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.54)
- bug bash (1990)(microtec)[cr oracle][t +3 oracle]/Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf: blocks 1650-1759 (bytes 844800-901120) outside the filesystem hold data, not code (opcode density 0.060, entropy 5.25)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf:bootblock

- `load_boot_block_chunks`: Clears the color register, then issues three DoIO calls to load chunks of data from chip memory addresses into destination buffers at fixed offsets.

### logged disk load from Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf boot-block load

- `store_byte_and_shift_with_eight`: Pops a long from the stack into d0, stores its low byte in d7 and writes that word to the address in a5, then sets the full extend flag via ccr and rotates d0 right through carry by one bit before returning.
- `shift_right_with_bit_source`: Shifts a 32-bit value in d0 right by one bit per iteration for a count given in d1, pulling each new bit from the carry flag set by a subroutine call, and accumulates the result as a word in d2.

### logged disk load from Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf boot-block load

- `store_byte_and_shift_with_seven`: Pops a long from the stack into d0, stores its low byte in d7 and writes that word to the address in a5, then sets the full extend flag via ccr and rotates d0 right through carry by one bit before returning.
- `count_set_bits_in_longword`: Decrements the bit count in d1 by one, then loops that many times shifting a 32-bit value in d0 right by one bit and accumulating the number of set bits into d2 using addx.

### logged disk load from Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf boot-block load

- `jump_to_load_address`: Contains sixteen no-op instructions followed by a jump to an absolute address, effectively acting as a padded trampoline that transfers execution to the loaded program entry point.
- `initialize_and_dispatch_to_main_loop`: Saves registers d0, d1, and a6 into three consecutive global variables at offsets 42A, 42E, and 432 from a base address, then calls seven subroutines in sequence.
- `frag_move_bra`: Short code fragment that copies 9984 to the status register, then jumps to another point in the code.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d0, then loops back while counting down d0, then returns.
- `store_code_and_delay`: Stores a fixed code byte in a global and then runs a fixed countdown delay loop before returning, touching a CIA port register.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_bra_2`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `calculate_division_result`: Performs unsigned division of a value from a global variable by 5632, swaps the quotient into d1, then tests bit 0 of the result to conditionally store either zero or negative one in a global flag.
- `frag_bsr_bclr_move_beq_subi_dbra_rts`: Short code fragment that calls another routine, then clears bit 1 of a fixed memory address, then copies a fixed memory address to d0, then branches if the last result was zero, then subtracts 1 from d0, then calls another routine, then loops back while counting down d0, then returns.
- `frag_bset_bclr_btst_beq_bsr_bra_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `frag_bclr_bset_bsr_rts`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 30000 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `setup_disk_dma`: Calls two subroutines, then initializes disk DMA settings by writing to ADKCON, INTREQ, DSKSYNC, DSKLEN, DMACON, and DSKPTH registers.
- `frag_tst_beq_bclr_rts_bset`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then returns, then sets bit 2 of a fixed memory address, then returns.
- `update_ring_buffer_and_decompress`: Tests a global word for zero, then compares buffer fill levels between two pointers and adjusts them by up to 512 bytes; loads a decompression destination at address an address with a counter of 127, calls another routine to scan for markers and two more routines to interleave and move data, checks the result against a global byte, clears the color register when done, and increments or resets a frame counter.
- `scan_until_marker_word`: Scans forward through memory pointed to by a2, comparing each word to the constant 17545 and writing zero to the Amiga color register COLOR00 on each iteration until a match is found.
- `frag_move_andi_lsl_or_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then copies the memory at an offset from a2 to d1, then masks d0 with an address, then masks d1 with an address, then shifts d0 left by 1, then merges d1 into d0, then returns.
- `interleave_data_words`: Reads pairs of 32-bit longs from two source regions offset by 512 bytes within the buffer pointed to by a2, masks each with a fixed address, shifts one left by one bit, ORs them together, and stores the result into the destination buffer in a6.
- `toggle_and_increment_flag`: Complements a 16-bit global flag, calls a code fragment that manipulates bits in fixed memory addresses, then tests whether the flag is zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_bsr_clr_rts`: Short code fragment that copies 0 to a fixed memory address, then calls another routine, then copies d2 to a fixed memory address, then clears d1, then clears d2, then returns.
- `update_game_state`: Checks a global flag and a timer variable against a series of specific countdown values, setting a state flag when the timer reaches 100.
- `copy_memory_block`: Copies 13 words from a source region starting at an absolute address into a destination buffer pointed to by a2, advancing the source pointer by 6 bytes and the destination by 2 bytes each iteration.
- `setup_rendering_parameters`: Clears counters and sets initial values, then loops four times, each iteration calling a helper routine three times with updated memory addresses while advancing a column offset by 32 bytes per call.
- `update_counter_values`: Decrements a word at the address in a4 by one and a word at the address in a6 by two, then stores the value 15 into a global variable.
- `fill_memory_pattern`: Stores the value 3855 into a global variable, then reads it back, adds 16 each iteration, and writes the incremented result into consecutive memory locations spaced 8 bytes apart until the write pointer reaches a fixed target address.
- `initialize_counter_table`: Stores the value 240 at offset 2 of a global structure, then loops writing successive values incremented by 256 into a table starting at an offset from another base address, advancing the pointer by 8 bytes each iteration until it reaches a limit 118 bytes ahead.
- `init_seventeen_entry_table`: Stores 3840 at offset 2 of a global structure, then loops from a base address plus 6, writing successive values each incremented by 16 into consecutive 8-byte-spaced slots until the pointer reaches the base address plus 122.
- `populate_short_table_step_272`: Stores the value 15 at offset 2 of a global structure, then loops writing successive values incremented by 272 into a table starting at an offset from another base address, advancing the pointer by 8 bytes each iteration until it reaches a limit 118 bytes ahead.
- `set_counter_values_step_256`: Stores the value 255 at offset 2 of a global structure, then loops writing successive values incremented by 256 into a table starting at an offset from another base address, advancing the pointer by 8 bytes each iteration until it reaches a limit 118 bytes ahead.
- `increment_short_values_step_one`: Stores the value 4080 at offset 2 of a global structure, then loops writing successive values incremented by 1 into a table starting at an offset from another base address, advancing the pointer by 8 bytes each iteration until it reaches a limit 118 bytes ahead.
- `fill_ten_global_table_entries`: Calls another routine to clear counters, then for each of ten separate global tables stores the byte value two at an offset controlled by a dedicated index variable, incrementing that index after each write and continuing until it reaches 140 before moving to the next table.
- `fill_two_global_byte_tables`: Calls another routine to clear counters, then fills the first of two global byte tables with the value one across 140 entries indexed by a counter variable, and after that counter reaches 140 fills the second table with zero bytes across another 140 entries using its own counter.
- `fill_table_with_colon_zeros`: Calls another routine to clear counters, then fills the first of two global byte tables with the ASCII colon character (58) across 140 entries indexed by a counter variable, and after that counter reaches 140 fills the second table with zero bytes across another 140 entries using its own counter.
- `write_byte_values_3b_to_3e`: Writes bytes 59 and 60 to two consecutive locations computed from a base address plus a global offset, then writes bytes 61 and 62 to two consecutive locations from a second base address plus the same offset, and finally clears that global offset to zero.
- `store_byte_values_3f_to_42`: Writes bytes 63 and 64 to two consecutive memory locations indexed by a global offset from one base address, then writes bytes 65 and 66 to two consecutive locations from a second base address plus the same offset, and clears the global offset afterward.
- `assign_byte_values_43_to_46`: Writes bytes 67 and 68 to two consecutive addresses computed from a base address and a global offset, then writes bytes 69 and 70 to two consecutive addresses from a second base address plus the same offset, and resets the global offset to zero.
- `fill_bytes_47_to_4a_at_offset`: Writes bytes 71 and 72 to two consecutive locations determined by a base address plus a global offset, then writes bytes 73 and 74 to two consecutive locations from another base address with the same offset, and clears the offset variable.
- `set_bytes_4b_to_4e_via_offset`: Writes bytes 75 and 76 to two consecutive memory positions calculated from a first base address and a global offset, then writes bytes 77 and 78 to two consecutive positions from a second base address plus that offset, and zeroes the global offset.
- `write_four_bytes_clear_offset`: Adds a global offset variable to two predefined base addresses in turn, writing byte value 79 then 80 at the first location (incrementing by one) and byte value 81 then 82 at the second location (incrementing by one), then clears the global offset variable to zero.
- `write_small_control_bytes`: Stores byte values 21 and 22 at memory addresses computed from a global offset plus base address 22864, then stores bytes 23 and 24 at addresses from the same offset with base address 23004, and clears the global offset to zero.
- `write_mid_identifier_bytes`: Writes byte values 114 and 115 to locations calculated by adding a global offset to base address 22864, then writes bytes 116 and 117 using the same offset with base address 23004, and resets the global offset variable.
- `populate_three_block_sequences`: Writes three consecutive byte values (3, 4, 5) to memory at a global offset plus base 6340, then bytes 6, 7, 8 at the offset plus base 6480, then bytes 9, 10, 11 at the offset plus base 6620, and clears the global offset.
- `store_numeric_digit_bytes`: Writes byte values 49 through 57 (ASCII digits one through nine) into three groups of consecutive memory locations computed from a global offset added to three base addresses, then clears the global offset to zero.
- `write_upper_mid_bytes`: Stores byte values 106 and 107 at addresses from a global offset with base 6340, then bytes 108 and 109 at the offset plus base 6480, then bytes 110 and 111 at the offset plus base 6620, and clears the global offset variable.
- `fill_memory_range`: Writes three groups of six consecutive byte values (88 through 93, 94 through 99, and 100 through 105) to memory using three distinct base addresses offset by a global variable, then resets the global offset variable to zero.
- `write_extended_byte_sequence`: Stores five consecutive byte values (118 through 122) at memory locations from a global offset and base 6340, then five more (123 through 127) at the offset plus base 6480, then five more (128 through 132) at the offset plus base 6620, and clears the global offset.
- `initialize_two_block_data`: Writes four consecutive byte values (12, 13, 14, 15) to memory locations computed from a global offset and base address 5500, then writes four more (16, 17, 18, 19) at the same offset plus base 5640, and clears the global offset variable.
- `write_encoded_bytes_reset_offset`: Reads a global offset variable and uses it with three base addresses (6340, 6480, and 6620) to compute six target addresses, storing byte values 218 through 223 consecutively at those locations.
- `write_bytes_clear_offset`: Writes byte values 224, 225, and 226 to three memory locations computed by adding a global offset variable to three base addresses, then clears the global offset variable to zero.
- `write_bytes_clear_offset_2`: Writes four byte values (227, 228, 229, 230) to memory locations computed by adding a global offset variable to two base addresses, incrementing the address by one between each paired write, then clears the global offset variable to zero.
- `frag_lea_adda_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies 215 to the memory at a1, then clears a fixed memory address, then returns.
- `frag_lea_adda_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies 216 to the memory at a1, then clears a fixed memory address, then returns.
- `frag_lea_adda_move_clr_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies 217 to the memory at a1, then clears a fixed memory address, then returns.
- `frag_lea_adda_move_clr_rts_4`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies 205 to the memory at a1, then clears a fixed memory address, then returns.
- `frag_lea_adda_move_clr_rts_5`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies 206 to the memory at a1, then clears a fixed memory address, then returns.
- `frag_lea_adda_move_clr_rts_6`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies 207 to the memory at a1, then clears a fixed memory address, then returns.
- `frag_lea_adda_move_clr_rts_7`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies 112 to the memory at a1, then adds 1 to a1, then copies 113 to the memory at a1, then clears a fixed memory address, then returns.
- `write_byte_sequence_clear_offset`: Writes twelve specific byte values (25 through 36) to memory locations calculated by adding a global offset variable to four base addresses, with some writes using an incremented address, then clears the global offset variable.
- `write_byte_values_clear_offset`: Writes twelve byte values (37 through 48) to memory locations computed by adding a global offset variable to four base addresses, storing three bytes per group with incremented addresses between writes, then clears the global offset variable to zero.
- `clear_twelve_global_counters`: Clears twelve consecutive long-word global variables starting at offset 7734 through 7782 by setting each one to zero, called from three other routines.
- `process_data_loop_full_range`: Clears three global counters, then loops 1540 times reading a byte from a table indexed by the outer counter, multiplying it by 96 to compute an address offset into a buffer at a fixed address, and calling another routine three times per iteration with incrementing destination addresses; when the inner counter reaches 280 it adds 4416 to a row offset and resets the inner counter.
- `initialize_pattern_by_mode_value`: Selects one of eight base table addresses by comparing a global byte at 16320 against values zero through seven, then loops twelve times reading a byte from the selected table, multiplying it by 96 to compute a buffer offset, and calling another routine three times per iteration with incrementing destination addresses; when the inner counter reaches 144 it adds 4416 to a row offset and resets the inner counter.
- `initialize_and_run_level_loop`: Initializes sprite pointers, clears global counters, then runs a 198-iteration loop calling subroutines to set up level data across three screen regions.
- `frag_move_clr_bsr_rts`: Short code fragment that copies 2544 to the memory at an offset from a0, then clears the memory at an offset from a0 (2 times in a row), then copies a fixed memory address to the memory at an offset from a0, then copies a2 to the memory at an offset from a0, then copies a3 to the memory at an offset from a0, then copies 1025 to the memory at an offset from a0, then calls another routine, then returns.
- `initialize_global_data_tables`: Stores four long-word constants into global variables at offsets a fixed address, a fixed address, a fixed address, and a fixed address, copies their addresses into four pointer globals starting at offset 14178, sets several byte flags to specific values, and writes sixteen word values from a table of constants into consecutive offsets starting at address 40824.
- `initialize_gameplay_state`: Calls an initialization routine, then loops incrementing a global counter starting at 134 until it reaches one, calling a sub-routine each iteration and branching to one of two routines depending on whether the counter wrapped to zero.
- `update_object_pointers_and_timers`: Reads a global state byte and a bitmask variable to select between two groups of four sprite object structures (indexed by a cycling counter that wraps at 64), loads pointers to those objects into four long-word globals, then either decrements or increments a timer byte at offset 1 in each of the four selected objects depending on which bitmask bit was set.
- `update_counter_conditionally`: Reads a byte from memory indexed by a global counter at offset 26000 added to base 25982; if the value equals 15 it clears the counter and loops back, otherwise if the value equals 1 it sets a global byte at 12420 to 1 and increments the counter before returning.
- `update_sprite_data`: Checks global state flags at offsets 4158 through 4162; if a flag equals one it returns, otherwise it selects one of two table sets based on whether another flag equals one.
- `update_sprite_frame_counters`: Stores a byte from the pointer in a0 into a global location, then reads a state byte from a global variable and uses it as an index into a circular table of eight 4-byte entries (wrapping at offset 32) to select four sprite pointers.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_sprite_timers`: Reads a global state byte, selects one of four entries from a circular table using an index that wraps at eight, optionally calls another routine to refine the pointer based on flag bits, stores the four pointers, then decrements or increments a byte at offset 1 in each pointed-to structure depending on the state and boundary checks.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_sprite_frame_counters_2`: Reads a global mode byte, selects four entries from a circular table of eight 4-byte pointers using a rotating index, then decrements or increments the byte at offset 1 of each entry depending on the mode and boundary checks against values -56 and -120.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_sprite_frame_counters_3`: Reads a direction/state byte from a global variable; if it equals 1, cycles through four sprite pointers using a wrapping index at offset 11512 (wrapping at 32), optionally calls another routine to refine the first pointer based on bits 0, 2, or 4 of the state, stores all four pointers at offsets 14178-14190, and decrements a byte at offset 1 of each sprite unless it equals -120.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_sprite_frame_counters_4`: Reads a global state byte; if it equals 1, selects one of two branches based on bits 2 or 3.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_sprite_timers_2`: Reads a global state byte; if it equals 1, selects one of two branches based on bits 2 or 3.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_bug_states`: When a global flag equals one, clears a companion variable and sets another to one, then selects between two animation direction states (four or eight) based on bit flags in a control byte.
- `decrement_bytes_on_comma_check`: Compares the byte at address in a1 with character 44, and if not equal, increments a global variable by 2 then decrements bytes at offsets 0 and 2 of four pointer-based structures (a1, a2, a3, a4) each by 2.
- `increment_bytes_or_clear_counters`: Checks if the byte at address in a1 equals -100; if so, clears two global variables to zero.
- `frag_bclr_ori`: Short code fragment that clears bit d0 of the memory at a4, then merges 148 into d1 (3 times in a row), then merges 12 into d1 (4 times in a row).
- `frag_ori`: Short code fragment that merges 128 into d1 (4 times in a row), then merges 248 into d1 (4 times in a row).
- `frag_ori_2`: Short code fragment that merges 68 into d1 (4 times in a row), then merges 188 into d1 (4 times in a row).
- `frag_ori_3`: Short code fragment that merges 0 into d1 (4 times in a row), then merges 120 into d1 (4 times in a row).
- `frag_ori_4`: Short code fragment that merges 196 into d1 (4 times in a row), then merges 60 into d1 (4 times in a row).
- `frag_ori_5`: Short code fragment that merges 176 into d1 (4 times in a row), then merges 40 into d1 (4 times in a row).
- `update_state_with_direction_checks`: Updates a global state variable based on its current value: if bit 2 is set and a character at offset 1 of a global pointer is not 'H', it decrements the state or resets it to 14 while decrementing another global; if bit 3 is set and that character is not -56, it increments the state or resets it to 0 while incrementing the other global.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 79328 to a fixed memory address, then copies 79396 to a fixed memory address, then returns.
- `process_data_with_state_machine`: Processes data from a global structure by checking multiple state variables and character values, calling another routine when specific conditions are met, modifying byte values at offsets in a pointer-based structure, advancing an index into a table of 8-byte entries, and resetting indices when the entry count reaches 5.
- `copy_data_with_offset_loop`: Loops 11 times copying longwords from a source table through a pointer to a destination structure at offset 0, then copies the same value plus 128 to offset 68 of each successive entry, advancing the destination pointer by 68 bytes per iteration.
- `assign_swapped_words_to_offsets`: Reads two longwords from global variables and stores their low words at offset 6 of two separate memory locations (at df26 and df2e), then swaps each longword and stores the resulting high word at offset 2 of those same locations.
- `transfer_indexed_data_to_globals`: When a global flag equals 1, clears it, sets another global to 1, copies three consecutive longwords from a table indexed by a counter into global variables, increments the counter by 12, and resets it to zero when it reaches 132.
- `branch_on_type_and_call_handler`: When two conditions are met, clears several globals and then branches on a type variable: for values 2 through 5 it sets another global to 0-3 and calls a handler routine; for value 6 it writes the value 9 to six consecutive bytes and calls a different routine; for value 7 it zeroes a global and calls the handler.
- `initialize_structure_with_addresses_2`: Initializes fields at offsets 64 through 102 of the structure pointed to by a0 with predefined values, computes a doubled base address from two globals and stores it, then either decrements a counter and advances a table index or uses a frame counter to select entries from a pointer table.
- `initialize_structure_with_addresses`: Loops twice, each iteration computing a base address from two globals plus a constant, storing that address and related values at offsets 72, 76, 80, and 84 of the structure in a0, writing the word 1475 at offset 88, calling another routine, then advancing the computed address by 49280.
- `modify_counters_on_input_directions`: Checks a global flag and a character value for specific conditions, then based on bit 2 or bit 3 of a joystick read and matching state values, increments or decrements byte counters at offsets 3 of two structures and adjusts word values at offsets 6, 14, and 22 of a third structure by 2, wrapping counters between 0 and 15 or 0 and 14.
- `copy_sprite_data_tables`: Copies sprite-related data from two source tables to destination memory locations, processing 21 entries in each loop with a stride of 196 bytes per entry.
- `store_word_pairs_from_globals`: Reads four long values from consecutive global variables, extracts their low words and high words via swap, then stores the low word at offset 6 and the high word at offset 2 of four separate destination structures spaced 8 bytes apart.
- `update_bug_entity_positions`: Initializes bug entity data by copying coordinates from source structures with offsets, then iterates through an array of 17 entities adjusting position bytes based on direction flags and joystick input.
- `process_sprite_animation_commands`: Reads word-sized values from source pointers via an offset register, stores them into a destination buffer, then dispatches on a global state variable (values one or two) through a series of comparisons against coordinate-like constants to set animation command codes and slot indices in a table at ram address 59e3–5a5b, recursively calling itself for each matched entry before restoring the state variable.
- `process_global_conditions`: Evaluates a global variable's value and performs conditional assignments to multiple memory locations based on specific numeric comparisons, then invokes another routine before restoring the global variable to its initial state.
- `update_animation_data`: Doubles a global counter, stores a constant pointer and base address into globals, then computes three source addresses by indexing a table with a byte value multiplied by 96.
- `dispatch_object_event_by_opcode`: Reads an opcode byte from a table entry indexed by a global offset, then based on that opcode and the current state of a global variable, sets various global flags and word constants to specific values (such as 1, 2, 3, 7, or 9), clears groups of bytes at fixed offsets, advances or resets the global offset, and calls sub-routines including the game state machine updater and object frame dispatcher.
- `update_game_state_machine`: Calls five subroutines in sequence, then reads a global state byte and branches on its value (zero through three) to set a word constant at offset 152 of the structure in a0 and update related global flag bytes based on joystick bits tested from offset 14 of that structure.
- `advance_animation_frame_counter`: Checks a global state byte and calls another routine if it is not one, then increments a frame counter at a global offset.
- `check_collision_pairs`: Reads two coordinate bytes from a structure pointed to by a global, converts them to signed offsets, and loops up to four times comparing horizontal and vertical distances against thresholds of 16 and 32.
- `set_flag_by_index`: Compares the value in d7 against constants 0 through 4 and, for each match, stores byte 1 into a successive position of one global flag table starting at offset 37313 while clearing the corresponding byte in a second table starting at offset 37234.
- `fill_table_and_store_words`: Stores the constant 10922 into a global variable and clears an adjacent byte, then loops 18 times copying that global longword value into consecutive entries spaced 68 bytes apart starting at a fixed table.
- `process_frame_update_cycle`: Checks a global byte variable and, depending on its value, calls several subroutines in sequence while writing specific byte constants into multiple global variables.
- `handle_game_state_change`: Checks two global byte flags for specific equality conditions, then tests whether a third global byte has all its lower bits set (mask 31 or 63 depending on the flag value).
- `dispatch_object_frame_state`: Tests a global state byte against values 1 through 7 using a branch table; for states 1 through 6 it clears four consecutive bytes and sets the state to 1, while for state 7 it only clears the four bytes.
- `render_object_frames`: Sets a global byte to 1, stores a constant pointer, then computes three source addresses by multiplying a byte from one global by 96 to index into a table.
- `update_sprite_position_state`: Selects one of four sprite data buffers based on a global state variable, copies coordinate bytes from a source structure with fixed offsets applied, then updates the position by adding or subtracting small constants depending on direction flags.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies a fixed memory address to d7, then copies 5 to a fixed memory address, then calls another routine (5 times in a row), then loops back while counting down d7, then calls another routine, then returns.
- `frag_move_bsr_dbra_rts_2`: Short code fragment that copies a fixed memory address to d7, then copies 5 to a fixed memory address, then calls another routine (5 times in a row), then loops back while counting down d7, then calls another routine, then returns.
- `initialize_entity_state_block`: Tests a global variable against one and zero in sequence, then branches on further conditions.
- `copy_frame_data`: When the lower three bits of a global variable equal seven, copies six consecutive 16-bit values from a source table (addressed via a base pointer plus an offset) into a destination buffer at offsets 6, 14, 18, 22, 26, and 30.
- `initialize_game_state`: Branches on a global state variable, initializing pointers, clearing memory fields, setting sprite and boundary constants in a structure pointed to by a0, copying data from tables via sub-routines, then increments the global state counter.
- `frag_bsr_cmpi_beq_bne`: Short code fragment that calls another routine, then compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was not zero, then compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine.
- `process_game_state`: Reads a global variable and dispatches through seven branches, each loading a different animation data pointer into a working structure.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then copies 32 to the memory at an offset from a0, then copies a fixed memory address to a fixed memory address, then copies 2544 to a fixed memory address, then returns.
- `setup_render_parameters`: Stores two hundred fifty-six at offset sixty-four of the structure in a0, computes a memory address from three global values, and writes that address to offset eighty-four along with the control word six thousand fourteen at offset eighty-eight.
- `increment_counter_and_encode`: Adds the value in d0 to a global counter; if the counter equals fourteen it resets it to zero and increments a second global variable by two.
- `decrement_counter_and_encode`: Subtracts the value in d0 from a global counter; if the counter is already zero it resets it to fourteen and decrements a second global variable by two.
- `frag_move_addi_sub_bsr_dbra_rts`: Short code fragment that copies 2 to d0, then copies a fixed memory address to d1, then adds 4 to d1, then subtracts a fixed memory address from d1, then copies d1 to the memory at an offset from a0, then copies 6150 to the memory at an offset from a0, then calls another routine, then adds 8448 to d1, then loops back while counting down d0, then returns.
- `frag_btst_bne_rts_3`: Short code fragment that tests bit 14 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `update_sprite_frame_from_state`: Calls two subroutines, then dispatches on a global state byte at hardware register address 16320 (values one through seven) to write the corresponding 16-bit value from a table of globals into offset 152 of the structure in a0.
- `process_game_state_machine`: Scans five consecutive bytes starting from a global variable for the value one; if found in the first four entries it resets state variables and calls another routine.
- `check_flag_advance_table_pointer`: Checks a global flag variable, returning early if it does not match one; otherwise sets another global to one, increments the flag, then reads a 16-bit word from a table using a pointer that is advanced by two each time.
- `process_global_state_dispatch`: Reads a global state variable and selects a pointer value from a table of eight entries based on its value, then writes that pointer into a separate global.
- `update_bug_movement_counters`: Reads a global control value and only proceeds for values 5 or 6; selects one of two data tables indexed by a row counter, computes a base offset multiplied by 44, optionally triggers sound effects based on flag bits, then combines column and row counters into a combined position stored at offset 64 of the structure in a0 with wrapping at boundaries of 44.
- `frag_clr_move_rts_2`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then copies 40 to the memory at an offset from a0, then copies a fixed memory address to a fixed memory address, then copies 2544 to a fixed memory address, then returns.
- `frag_move_add_bsr_rts`: Short code fragment that copies 256 to the memory at an offset from a0, then copies a fixed memory address to d1, then adds a fixed memory address to d1, then copies d1 to the memory at an offset from a0, then copies 1026 to the memory at an offset from a0, then calls another routine, then returns.
- `dispatch_level_initialization_sequence`: Stores a 32-bit global value into offset 84 of the structure in a0 and the constant 1026 into offset 88, then calls another routine.
- `initialize_object_set_one`: Writes seven 16-bit coordinate values (including 3278, 3872, 2036, 1459, 882) to a global structure via a1 at offsets 2 through 30, copies eight 32-bit entries from one source table to a destination table, stores five pointer addresses and six 16-bit constants (52, 2, 160, 2, 200), then writes six more 16-bit values (200, 225, 250, 275, 300) at offsets in a second region.
- `initialize_object_set_two`: Writes eight 16-bit values to a global structure starting at offset 2 via an address pointer, then copies eight 32-bit entries from a source table to a destination table and stores five additional long-word pointers.
- `initialize_object_set_three`: Writes seven 16-bit coordinate values (including 3936, 4081, 2655, 1578, 773) to a global structure via a1 at offsets 2 through 30, copies eight 32-bit entries from a third source table to the destination table, stores five pointer addresses and five 16-bit constants (140, 100, 100, 100, 2), then writes five more 16-bit values (200, 225, 250, 260, 300) at a second offset region.
- `write_sprite_fields`: Writes eight 16-bit values (0, 3294, 0, 3904, 4032, 191, 14, 10) to a global structure via a1 at offsets 2 through 30, copies eight 32-bit entries from a source table and five hardcoded pointers into consecutive global longword locations, then stores additional 16-bit constants (52, 180, 140, 2, 200) and five more values (150, 160, 180, 200, 250) to separate global addresses.
- `initialize_sprite_data`: Writes eight 16-bit values to offsets 2 through 30 of a structure pointed to by a1 (loaded from a global address), then copies eight 32-bit entries from a source table into a destination table, stores five additional pointers into the same destination area, and finally writes several 16-bit constants at two separate offset ranges within that table.
- `initialize_object_set_six`: Writes seven 16-bit coordinate values (including 1810, 4015, 3691, 3129, 2838) to a global structure via a1 at offsets 2 through 30, copies eight 32-bit entries from a sixth source table to the destination table, stores five pointer addresses and five 16-bit constants (140, 120, 100, 80, 160), then writes five more 16-bit values (120, 125, 150, 200, 250) at a second offset region.
- `initialize_graphics_data`: Writes seven 16-bit constant values to offsets 2 through 30 of a global structure pointed to by a1, then copies eight 32-bit entries from one source table into consecutive longword slots in a second global structure starting at offset 42.
- `update_bug_animation_frames`: Updates bug entity animation by selecting sprite data pairs from multiple tables based on a frame counter, cycling through animation sequences for different movement directions.
- `update_bug_animation_state`: Selects sprite coordinate pairs from lookup tables based on a frame counter at global offset 37235, advancing through animation frames and wrapping the counter when it exceeds thresholds of 5, 10, 15, 20, or 25.
- `update_bug_animation_state_2`: Updates bug animation state and position based on frame counters and collision data, then adjusts internal state variables accordingly.
- `update_bug_animation_state_3`: Updates bug animation state by selecting sprite coordinate pairs from lookup tables based on an animation frame counter, cycling through directional frames (including a two-frame pause sequence), then computes a vertical scroll offset by multiplying the direction byte by 44 and adding a global adjustment before accumulating it into a position variable and advancing a level-data index with wraparound.
- `update_bug_animation_frame`: Updates bug animation state by selecting sprite position pairs from lookup tables based on a frame counter, multiplying the direction value by 44 to compute pixel offset, calling three sub-routines for movement and collision, then advancing the entity index in a data array and wrapping it when it reaches the total count.
- `frag_clr_move_bsr_rts`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then copies 38 to the memory at an offset from a0 (2 times in a row), then calls another routine, then returns.
- `frag_move_clr_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 4042 to a fixed memory address, then clears a fixed memory address, then returns.
- `update_sprite_positions_from_table`: Stores 256 at offset 64 of the structure in a0, then repeats five times: loads a base address from a global variable, adds a 16-bit offset from successive entries in a table of offsets, stores the result at offset 84 and the constant 2051 at offset 88 of the structure in a0, calls another routine, advances the pointer by 8256, and loops with dbra until d0 reaches zero.
- `check_input_and_set_direction`: Tests a global byte flag for equality to 1 and exits early if set, then loads a word from offset 6 of a structure in a2 and compares it against two global values, exiting early on either match.
- `update_sprite_direction_counter`: Branches on the byte in d0: if zero, falls through to write sprite data; if one, decrements a global word counter by 2 (wrapping from 14 to 0 and incrementing another global by 2); otherwise increments the counter by 2 (wrapping from 14 to 0 and decrementing the other global by 2).
- `update_animation_state`: Updates an animation frame index and row counter in global variables based on a direction parameter in d0 (0 leaves unchanged, 1 decrements with wraparound at zero, otherwise increments with wraparound at fourteen).
- `update_bug_position`: Updates two global word variables based on an input direction in d0: when d0 is 2 it increments the first variable by 2 (wrapping to 0 and incrementing the second at 14), when d0 is 1 it decrements the first by 2 (wrapping to 14 and decrementing the second at 0), otherwise it increments the first by 2.
- `update_directional_offset`: Based on the input value in d0, adjusts a global horizontal offset variable by plus or minus two with wraparound at zero and fourteen, modifying a second global counter when wrapping occurs.
- `update_bug_state`: Updates a global state variable based on an input value in d0: if zero it does nothing to the state, if one it decrements the state by two (wrapping from fourteen to zero and incrementing another global), otherwise it increments the state by two (wrapping from fourteen to zero and decrementing the other global).
- `wrap_position_first_entity`: Reads a 16-bit position value from a global variable, subtracts 46 if it exceeds 44, or adds 46 if it is negative.
- `wrap_position_second_entity`: Reads a 16-bit position from a global variable and wraps it by subtracting or adding 46 depending on whether the value exceeds 44 or is negative.
- `adjust_counter_value`: Reads a 16-bit value from a global variable and compares it with 44; if less than or equal to 44, subtracts 46 from the value, otherwise if the value is non-negative, adds 46 to the value.
- `adjust_counter_and_flag`: Reads a 16-bit global variable and subtracts 46 from it if its value is greater than 44, or adds 46 to it if its value is negative; in either case stores 1 into an adjacent byte flag.
- `wrap_position_fifth_entity`: Fetches a 16-bit position from a global variable, subtracts 46 when it exceeds 44 or adds 46 when it is below zero, and sets the adjacent byte flag to 1 upon wrapping.
- `initialize_sprite_render_data`: Copies four longwords from global variables into offsets 76, 80, 72, 84 of the structure in a0 and stores the constant 2051 at offset 88.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then returns.
- `update_joystick_bit_flags`: Reads a 16-bit joystick value from offset 12 of the structure in a0, tests four specific bits using shifts and direct bit checks, and sets corresponding flag bits (1, 2, 4, 8) in a global byte.
- `initialize_and_run_main_loop`: Stores the value 62720 into a global word and the value 5 into a global byte, then calls several subroutines in sequence.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `initialize_disk_and_poll_status`: Stores three long values (an address, an address, and a pointer to offset an address) into consecutive global variables at offsets 40236, 40240, and 40244, then calls seven subroutines in sequence including disk DMA register initialization.
- `enable_all_interrupts_trap`: Writes 32767 to both the interrupt enable and interrupt request registers to unmask all interrupts, then writes 49154 to the interrupt enable register.
- `frag_move_bra_3`: Short code fragment that copies 9984 to the status register, then jumps to another point in the code.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d0, then loops back while counting down d0, then returns.
- `frag_move_nop_dbra_rts_3`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d0, then loops back while counting down d0, then returns.
- `frag_btst_bne_rts_4`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `divide_and_store_remainder`: Reads a 32-bit global value, divides it by 5632 using unsigned division, and stores the quotient in one global and the remainder scaled down in another.
- `frag_move_asr_divu_swap_clr_rts`: Short code fragment that copies 65535 to a fixed memory address, then shifts d0 right by 1, then copies d0 to a fixed memory address, then divides d1 by 512 (unsigned), then copies d1 to a fixed memory address, then swaps the halves of d1, then copies d1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_bsr_bclr_move_beq_subi_dbra_rts_2`: Short code fragment that calls another routine, then clears bit 1 of a fixed memory address, then copies a fixed memory address to d0, then branches if the last result was zero, then subtracts 1 from d0, then calls another routine, then loops back while counting down d0, then returns.
- `frag_bset_bclr_btst_beq_bsr_bra`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bclr_bset_move_dbra_rts`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 10000 to d6, then loops back while counting down d6, then returns.
- `initialize_disk_dma_registers`: Calls two subroutines, then writes specific values to ADKCON, INTREQ, DSKSYNC, DSKLEN, DMACON, and DSKPTH registers.
- `frag_tst_beq_bclr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then returns.
- `frag_bset_rts`: Short code fragment that sets bit 2 of a fixed memory address, then returns.
- `advance_disk_buffer_offset`: Tests a global 16-bit value for zero and branches away if so.
- `frag_asr_subi_move_bra`: Short code fragment that shifts d1 right by 2, then subtracts 1 from d1, then copies d1 to d7, then jumps to another point in the code.
- `compute_remaining_chunk_count`: Subtracts a global offset at 56876 from a global end address at 56880, and if the difference exceeds 512 branches elsewhere.
- `iterate_and_compare_table_entries`: Increments a global offset by 512, sets d7 to 127, loads a base address at 78000 into a2, then calls two subroutines.
- `frag_bsr_tst_bne_cmpi_beq_addi_bra`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then compares a fixed memory address with 10, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `frag_cmpi_bne_beq_lea_rts`: Short code fragment that compares the memory at a2 (advancing a2) with 17545, then branches if the last result was not zero, then compares the memory at a2 with 17545, then branches if the last result was zero, then loads the address of the memory at an offset from a2 into a2, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of the memory at an offset from a2 into a2, then returns.
- `frag_move_andi_lsl_or_rts_2`: Short code fragment that copies the memory at an offset from a2 to d0, then copies the memory at an offset from a2 to d1, then masks d0 with an address, then masks d1 with an address, then shifts d0 left by 1, then merges d1 into d0, then returns.
- `interleave_bits_from_table_pair`: Uses a global index to address two locations offset 512 apart from a base in a2, masks each longword with a fixed address, shifts one left by 1, ORs them together, and stores the result through a6.
- `frag_not_bsr_tst_bne_addi_rts`: Short code fragment that inverts a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then adds 1 to a fixed memory address, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_audio_channels`: Populates a table of 15 audio data pointers, clears each pointed-to longword, zeroes all four Amiga audio channel volume registers, clears several global state variables, then selects audio sample bytes and a music data address from a lookup table indexed by a global level counter (0 through 9), storing the results into globals.
- `update_audio_channels_and_copy_state`: Increments a global tick counter; when it reaches six, resets it and calls a helper four times, runs a 128-iteration delay loop, writes to DMA control, conditionally reloads audio channel high-length bytes and sets lengths to one for each of four channels based on per-channel flags, then updates the tick value with a bit-shifted increment.
- `process_input_and_update_values`: Reads a 16-bit flag at offset 24 of the structure in a6; if nonzero, extracts the upper nibble of the byte at offset 25 and calls one of two subroutines.
- `frag_add_cmpi_bmi_move_rts_clr`: Short code fragment that adds d0 to the memory at an offset from a6, then compares the memory at an offset from a6 with 64, then branches if the last result was negative, then copies 64 to the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns, then clears d0, then copies the memory at an offset from a6 to d0.
- `subtract_and_clamp_audio_length`: Reads a 16-bit value from offset 18 of the structure in a6, subtracts a masked value from d0 (bits 4 through 15), and stores the result back.
- `advance_offset_and_check_limit`: Shifts d0 left by 7, adds 16, and stores the result in a global longword.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `increment_offset_check_boundary`: Adds 16 to d0 and stores the result in a global longword at ebc4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `increment_and_compare_values`: Adds sixteen to d0 and stores the sum in a global variable.
- `process_sprite_display_data`: Reads a four-byte entry from a table indexed by a counter, extracts a high-nibble sprite index and low-nibble type code, looks up position and graphics parameters from two tables, updates position fields with an optional offset, writes DMA control and audio control registers for display configuration, and selects a bitplane shift based on the type code.

### Bug Bash (1990)(Microtec)[cr Oracle][t +3 Oracle].adf bytes 13824-27136 (code never loaded by a reference run)

- `initialize_display_buffer_table`: Initializes eight global words with fixed values, fills fourteen consecutive chip-memory entries at address 36992 with the value 3584, then loops through multiple structures pointed to by a0, writing coordinate and attribute fields into each and calling another routine to advance to the next entry until a termination condition is met.
- `add_bcd_numbers_four_bytes`: Loads two pointers to adjacent four-byte BCD numbers and performs four successive abcd.b subtractions with carry, propagating borrow from the least significant byte through the most significant byte, then returns.
- `conditionally_write_structure_fields`: Tests two global bytes for equality with one; if both differ from one, writes a long constant to offset 208 of the structure in a0, copies a word from a global variable into offset 214, stores fixed words at offsets 212 and 216, and sets a word at offset 150 to a fixed value.
- `frag_move_subi_rts`: Short code fragment that copies an address to the memory at an offset from a0, then copies 1808 to the memory at an offset from a0, then copies 64 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then subtracts 10 from a fixed memory address, then copies 33288 to the memory at an offset from a0, then returns.
- `frag_move_rts_2`: Short code fragment that copies an address to the memory at an offset from a0, then copies 314 to the memory at an offset from a0, then copies 30 to the memory at an offset from a0, then copies 200 to the memory at an offset from a0, then copies 33288 to the memory at an offset from a0, then returns.
- `frag_move_rts_3`: Short code fragment that copies an address to the memory at an offset from a0, then copies 2816 to the memory at an offset from a0, then copies 50 to the memory at an offset from a0, then copies 250 to the memory at an offset from a0, then copies 33288 to the memory at an offset from a0, then returns.
