# Game 4865 (Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04865). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902816 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 54 of 54 named (1 author symbols), 54 of 54 described (16 by rule, 28 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 457 of 457 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1586 of 1586 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 380715 |
| code | 5364 |
| data | 430642 |
| padding | 2639 |
| unused | 83456 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:demo | 3 | 483 | 17 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:type | 2 | 117 | 2 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:cls | 2 | 20 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:SOFTGALLO | 1 | 99 | 3 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:wait | 2 | 392 | 12 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:bootblock | 1 | 157 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 261 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 48 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 289 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 2 first-run image unit(s) in 1 version group(s); 342 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:SOFTGALLO: TetraPack 2.2 (xfd) stream found by ancient scan (18272 -> 78048 bytes) but only 0 of 27 sampled windows are in reference RAM: not used
- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:demo

- `__H0_org`: Initializes game resources by allocating memory, opening libraries, and setting up hardware registers.
- `clear_chip_memory_and_halt`: Saves all data and address registers to a global area, restores them, then clears chip memory from address zero to the end of the 128-bit-width region by writing zeros in a loop of an address iterations.
- `update_counter_and_interrupt`: Increments a counter at a specific memory location, decrements another counter, and if the second counter becomes negative it sets it to 5 and checks a global variable condition before updating the interrupt request register.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `update_color_and_data`: Updates a global word value by toggling its high bit, then copies data between memory locations based on the updated value, and finally transfers color values from a table to a hardware register.
- `build_copiler_display_list`: Writes a display list into chip memory containing two sets of eight move instructions that copy words from a table at offset decimal 1028 into the blitter data registers, with increasing offsets starting at decimal 224.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `read_blitter_status_flags`: Loads a pointer from a table indexed by a word offset, stores a byte through that pointer at offset decimal 146, modifies a byte in another structure with bitwise OR of decimal 148, then reads two words via the movep instruction from custom chip registers pointed to by two base addresses.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `configure_blit_dma_transfer`: Checks bit 6 of the custom DMA control register and if clear, writes decimal 2496 to offset 64 (BLTCON0), toggles bit 7 of a global flag, loads a pointer from a global variable at address decimal 1132 in chip RAM.
- `initialize_structure_fields`: Initializes various fields of a structure by copying values from registers to specific offsets, setting fixed values at certain locations, and writing predefined constants to multiple memory addresses with different sizes.
- `decode_chunky_bitmap_planes`: Decodes chunky bitmap data from a stream pointed to by a6 into four bitplane graphics buffers indexed through a table in a0, iterating over 43 rows and 16 chunks per row with a pixel stride of 44 bytes.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_multisprite_pixel_data`: Decodes compressed pixel data from the stream in a6 into four sprite planes pointed to by a table at a0, writing one byte per plane per pixel with a row stride of 44 bytes.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:cls

- `open_dos_library`: Opens the DOS library through a function pointer stored in a global and calls a library entry on the result, returning the outcome of a second call or a fixed code of twenty when a flag is set.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:SOFTGALLO

- `decompress_and_play_audio_sample`: Decompresses data using an LZ-style scheme with bit-flagged literal and back-reference tokens, writing the result into a buffer at offset a fixed address from a pointer read from the compressed stream.
- `pop_byte_and_shift_register`: Pops a longword from the stack pointed to by a0 into d0, stores its low byte into d7 and writes that word to the address in a5.
- `count_bits_in_shifted_value`: Counts the number of set bits in a 32-bit value held in d0 by repeatedly shifting right through d1 iterations.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:wait

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at an indexed field of each node.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_time_string_fields`: Parses a string stored at an offset within a table pointed to by a0, using an index from the structure in a1.
- `parse_digit_string_and_accumulate`: Reads a byte from a table indexed by a value at offset 0 of the structure in a1, stores it at offset 220, then loops reading subsequent bytes as digits; for each non-digit byte (outside decimal 48 to 57) it calls two library routines via a5 and accumulates digit values into offset 216 by subtracting 48 from each character.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_scroll_offset_from_position`: Reads a 32-bit value from offset 216 of the structure in a1, shifts it right by one, and calls a function via offset 18 in a5 with d2 set to 30.
- `validate_digits_and_call_2`: Reads digit bytes from a table indexed by a counter at offset 220 of the structure in a1, subtracting 48 to convert ASCII digits, and stores them into fields at offsets 236, 232, and 228.
- `validate_digits_and_call`: Computes an index as twice the value at offset 220 of the structure in a1 plus the base at offset 236, reads a byte from a table in a0 at that index and checks whether it is greater than 48.
- `update_fragment_scroll_position`: Reads digit bytes from a table indexed by a counter at offset 220 of the structure in a1, subtracting 48 to convert ASCII digits, and stores two computed values at offsets 224 and 228; if either exceeds a threshold (24 or 60) it calls a library routine via a5 with parameters 3 and 248.
- `draw_display_elements_in_loop`: Stores 60 at offset 228 and 1 at offset 232 of the structure in a1, then loops calling library routines via a5 to draw or update display elements.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX - SGT].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `build_copper_gradient_list`: Writes a copper list into memory as two blocks of fifteen entries.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_hardware_and_dma`: Writes to CIA PRB port B twice, then configures two audio channel registers (AUD0 and AUD1) with a sample address, length of 9000, period values, and volume of 64.
- `frag_jsr`: Short code fragment that calls another routine.
- `wait_vpo_sync_and_poll_fire`: Stores a pointer value into a global variable, then enters an inner loop polling the VPOSR register until its vertical position bits equal 235.
- `call_routine_load_stack_value`: Calls another routine at offset negative 414 from the base pointer in a6 via jsr, then loads a 16-bit value from offset 7967 on the stack into data register d3.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `call_library_twice_with_squaring`: Calls two library routines via offsets in a6: the first passes a pointer from a global variable in a1 with width 2, height 0, and other parameters (320, 10) in registers d0 through d5; after the first call returns, it ORs the result with 320 and squares that value twice.
- `set_bit_one_in_sprite_entries`: Loops 10 times over entries in the structure pointed to by a0, spaced 42 bytes apart, reading each byte into d0, extracting bit 1, shifting it right by one, and OR-ing the result back into the byte.
- `allocate_memory_and_free_resource`: Loads an address into a0, sets up parameters for two library calls via offsets in a6: the first allocates a block of size 1 with dimensions 336 by 20, then it clears bit 0 of d4 and compares a7 to d0 before calling another library function at offset -198.
- `frag_lea_moveq_jsr`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then calls another routine.
- `check_flag_and_validate_bounds`: Calls a library routine via offset -240 in a6, then tests a byte at a global address; if that byte is zero it stores a value from d4 into memory pointed to by a2 and ORs the byte with 255.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_scroll_bar_display`: Decrements a global countdown byte if nonzero and returns; otherwise reads 100 consecutive word values from a source table, scales each by (index minus 50) times 100 divided by the first table entry plus 50, clamps overflow to 100, multiplies by 40, and writes results into a destination buffer.
- `resolve_sample_addresses_with_offsets`: Loops 100 times reading words from a source table starting at a fixed address; for each word it checks if the value equals 4000, in which case it uses a fixed address a fixed address, otherwise it adds a global offset to produce an address.
- `copy_word_blocks_from_source_table`: Loops 42 times copying words from a source table at a fixed address to a destination at a fixed address, advancing both by 6 bytes each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_audio_command_lists`: Builds two command lists in memory buffers: first writes repeated 8-word entries with a fixed header, a value from a source table at a fixed address, and a zero word, looping until the counter reaches 45; then writes repeated 10-word entries with a different header pattern to a second buffer at a fixed address, incrementing two values by 40 each iteration, looping until the counter reaches 100.
