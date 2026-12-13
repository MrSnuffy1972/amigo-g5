# Game 1404 (f1 (1993)(domark)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01404). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1014362 top-level bytes in 22 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 23 of 23 units identical (bytes and relocations), 268 raw-word lines |
| Functions named and described | pass, 1039 of 1039 named (0 author symbols), 1039 of 1039 described (433 by rule, 563 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 12629 of 12629 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 26039 of 26039 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 35240 |
| code | 91890 |
| data | 678834 |
| padding | 14 |
| unused | 208384 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| F1 (1993)(Domark)[cr CSL].adf:bootblock | 1 | 131 | 7 |
| logged disk load from F1 (1993)(Domark)[cr CSL].adf boot-block load | 1 | 1340 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9589 | 337 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 43 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13575 | 544 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1019 | 75 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 122 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |

## Cases handled

- f1 (1993)(domark)[cr csl]/F1 (1993)(Domark)[cr CSL].adf: custom-format (non-DOS) disk, 1350 non-empty blocks: matched against track-loaded segments
- 519 executed addresses below an address (an address) run the game's own code, not harness stubs (their opcode words are not the fake OS's): treated as game code (LOWCODE, 15 Nov 2026)
- f1 (1993)(domark)[cr csl]/F1 (1993)(Domark)[cr CSL].adf: the boot block reads 22528 bytes from disk offset 788480 to an address (found statically); recovered as a unit
- runtime segment an address: 4597 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s2): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s2): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7207 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 588 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 116 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 6 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k3r1s2)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-k3r1s2)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k3r1s2)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k3r1s2) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k3r1s2) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-k3r1s2)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 15 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 7 immediate, 4 call target, 2 address, 1 displacement, 1 immediate+displacement
- f1 (1993)(domark)[cr csl]/F1 (1993)(Domark)[cr CSL].adf: 1 logged loads cover 22528 bytes of the image
- f1 (1993)(domark)[cr csl]/F1 (1993)(Domark)[cr CSL].adf: blocks 2-2 (bytes 1024-1536) hold ASCII text
- f1 (1993)(domark)[cr csl]/F1 (1993)(Domark)[cr CSL].adf: blocks 1757-1759 (bytes 899584-901120) outside the filesystem hold data, not code (opcode density 0.044, entropy 3.99)
- 2 packed track region(s), 667136 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### F1 (1993)(Domark)[cr CSL].adf:bootblock

- `setup_boot_environment`: Configures hardware registers for DMA, interrupts, and color, then copies a block of code to a new memory location before entering an infinite loop.
- `call_memory_reorganizer`: Calls a routine that scans a memory region for markers and sorts the resulting pointers.
- `reorganize_memory_blocks`: Scans a memory region for specific markers, collects pointers to data blocks, sorts these pointers using a bubble sort, and then copies the data into a new contiguous memory buffer.
- `tiny_move`: Small routine of 1 instruction that copies (a6)+ to d1.
- `merge_masked_bit_values`: Combines a register value with a memory word under a mask: it takes the register bits selected by the mask, ORs in the masked memory bits shifted left by one, and returns the result.
- `xor_accumulate_longword_table`: Walks a table of 32-bit words a set number of times, XORing each into an accumulator, then returns the accumulator masked by a register value.
- `frag_cmpi_bne_move_rts`: Short code fragment that compares a fixed memory address with 26616, then branches if the last result was not zero, then copies 20081 to a fixed memory address, then copies 96 to a fixed memory address, then compares a fixed memory address with 26616, then branches if the last result was not zero, then copies 20081 to a fixed memory address, then copies 96 to a fixed memory address, then returns.

### logged disk load from F1 (1993)(Domark)[cr CSL].adf boot-block load

- `parse_text_data_stream`: Iterates through a character stream, using newline characters to increment a destination pointer and mapping other characters to specific values.
- `initialize_graphics_buffer_table`: Initializes a data structure by setting various memory offsets and values, then iterates through a list of values to populate a table with calculated memory addresses and parameters.
- `update_circular_buffer_table`: Decrements a global counter and, if it reaches zero, resets the counter and performs a series of word-sized writes to a table using an incrementing value.
- `decrement_and_populate_table`: The routine decrements a global counter and, if it reaches zero, resets it to a specific value and performs a loop to populate a table with values derived from a register.
- `set_bitmask_buffer`: Sets specific bits in a memory buffer by iterating through a table of offsets and values.
- `clear_memory_word`: Writes a zero value to a specific offset within a structure and then enters an infinite loop.
- `parse_data_table_2`: Iterates through a text stream to populate a structured table by mapping character offsets to specific data values.
- `parse_data_table`: Iterates through a data stream to extract specific byte values into a structured table.
- `process_input_and_update_structure`: Iterates based on a value in a structure, updates a field with an incrementing value, and then performs several structure assignments and calls another routine.
- `conditionally_reset_globals`: Checks a bit in a global variable and, if set, clears a byte and updates a global variable via another routine.
- `clear_global_and_call_subroutine`: Clears a global variable and calls another routine before setting a global variable to a specific value.
- `call_initialization_routines`: Calls a series of subroutines that initialize data tables, populate function pointers, load global pointers, and configure graphics and data structures.
- `initialize_data_tables`: Populates two separate tables with incrementing values and clears several fields in a structure.
- `populate_function_pointer_table`: Populates a table with a specific routine address by iterating through a memory range.
- `load_global_pointers`: Stores several memory addresses into a series of global variables.
- `copy_and_scale_data`: Copies data between memory locations, scales bytes from a table by a constant, and then copies the results to a new destination.
- `set_global_byte`: Stores the value one into a global variable.
- `setup_blitter_graphics_tables`: Copies data from a source table into a larger destination buffer and then configures a series of blitter operations.
- `expand_bitmask_to_buffer`: Iterates through a source data table to expand bit-packed values into a larger destination buffer by setting bytes to either zero or maximum value based on individual bits.
- `reformat_data_table`: Iterates through a table of words and performs bitwise shifts and divisions to store transformed values into a new memory location.
- `copy_data_blocks`: Copies two blocks of data from a source table to a destination table using a fixed stride.
- `initialize_audio_and_random_tables`: Initializes audio channel structures and populates memory tables with pseudo-random sequences.
- `step_music_channel_sequence_2`: Reads the next sequence event for one channel, loading its instrument and state from data tables, and updates the channel's pitch and volume.
- `generate_pseudo_random_sequence`: Performs a loop that updates a global variable using a mathematical transformation and writes the results to a memory location.
- `step_music_channel_sequence`: Reads the next sequence event for one channel, loading its instrument and state from data tables, and updates the channel's pitch and volume counters.
- `store_masked_byte`: Stores a masked byte into a memory location offset from a pointer.
- `frag_tst_bne_bset_rts`: Short code fragment that tests d1, then branches if the last result was not zero, then sets bit 1 of a fixed memory address, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then returns.
- `store_negated_low_byte`: Stores the negated low byte of its input into a word field of the structure addressed by the base register.
- `frag_andi_move_rts`: Short code fragment that masks d1 with 255, then copies d1 to the memory at an offset from a0, then returns.
- `frag_move_rts`: Short code fragment that copies d1 to the memory at an offset from a0, then returns.
- `frag_andi_move_rts_2`: Short code fragment that masks d1 with 63, then copies d1 to the memory at an offset from a0, then returns.
- `frag_andi_move_rts_3`: Short code fragment that masks d1 with 63, then copies d1 to the memory at an offset from a6, then returns.
- `store_table_pointer`: Masks its input to six bits, multiplies it by sixteen, adds a fixed base address, and stores the result as a pointer in a structure field.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_race_frame_and_reset_state`: Calls a setup routine, loads source pointers for blitter transfers, copies structured data blocks between tables, then runs a triple-nested loop (3 outer by 1260 inner) that conditionally invokes hardware routines and resets a global counter.
- `configure_blitter_and_unpack_table`: Sets a global variable to 158, calls two external routines, then resets the global to 65535 and writes it along with control words (2, 32784, 65156, 41028) into a blitter structure at offset an address of chip memory.
- `validate_and_unpack_data_table`: Checks that a word at the pointer in a0 equals the sentinel value 21845, returning immediately if not.
- `frag_move_dbra_rts`: Short code fragment that copies 255 to d2, then copies d2 to the memory just below a2 (moving a2 down), then loops back while counting down d0, then returns.
- `initialize_graphics`: Sets up bitplane and display registers for graphics rendering, clears the color table with a loop of 16 iterations writing zero to each entry, installs interrupt handler pointers into self-modifying code targets and a jump table, enables DMA and interrupts via DMACON and INTENA, reads initial joystick port data from JOY0DAT storing both bytes into separate globals, then returns.
- `copy_structured_data_blocks_2`: Performs a triple-nested loop to copy multiple blocks of 19 words from a source table in a0 to a destination table in a4, using offsets of 1120 bytes between inner blocks and 160 bytes between outer iterations, advancing through four groups per pass across four passes total.
- `execute_blt_transfers`: Calculates source and destination addresses for several Blitter transfers based on a global structure pointer and count in a5, waits for DMA completion by polling DMACONR bit 6, then performs four Blitter operations with size register value 533 and specific modulo values before clearing four word-sized memory locations at the destination.
- `initialize_sprite_data_tables`: Clears and fills alternating blocks of 32-bit words at a chip memory buffer, builds a cumulative offset table of 16 entries with stride 4 in a global array, then copies word pairs from multiple source tables (some traversed in reverse row order using an XOR-based index) into the destination buffer sequentially, storing end pointers for each group into consecutive global variables.
- `copy_word_pairs_from_source`: Copies 16-bit word pairs (at offsets 0 and 6) from multiple source blocks pointed to by a0 into a destination buffer via a1, iterating each block in reverse order using stride-based indexing with a multiplier of 8.
- `copy_track_data_to_buffer`: Copies 16-bit word pairs from multiple source tables pointed to by a0 into a destination buffer pointed to by a1, advancing through each table in reverse order using a stride of 8 bytes per entry.
- `copy_track_data_to_buffer_2`: Copies pairs of 16-bit words from source records pointed to by a0 into the destination buffer in a1 using nested loops driven by counters in d0 and d2.
- `process_nested_data_blocks`: Performs a triple-nested loop over 17 entries from a pointer table at chip memory, reading pairs of longwords from each block and combining them with swap and OR operations; when the combined result is zero it writes -1 to the destination buffer, otherwise it writes 0, advancing through eight blocks of 160 bytes each per outer iteration.
- `load_bitplane_data_and_register_sprites`: Calls two initialization routines, then copies 2000 groups of four words from a source table into five interleaved bitplanes (each plane offset by 4000 bytes) in a display buffer.
- `reset_race_state_and_rebuild_track_2`: Clears race tracking globals, initializes sprite tables with default color values, sorts eight track segments by depth into draw-order, copies a double-buffered bitmap plane set via nested loops (200 rows of 20 words across three interleaved offsets), then walks a linked list of car or object structures to update positions and visibility flags.
- `initialize_state_with_bitmask_ten`: Calls two sub-routines, then stores the long constant a fixed address into a global variable at address 35444.
- `initialize_state_with_bitmask_eleven`: Calls two sub-routines, then stores the long constant a fixed address into the same global variable at address 35444.
- `initialize_global_word_and_call_routines`: Calls eight subroutines in sequence, storing the word value 32768 into a global variable between the second and third calls.
- `frag_bsr_rts`: Short code fragment that calls another routine (9 times in a row), then returns.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (4 times in a row), then returns.
- `frag_bsr_rts_3`: Short code fragment that calls another routine (4 times in a row), then returns.
- `frag_bsr_rts_4`: Short code fragment that calls another routine, then returns.
- `frag_bsr_rts_5`: Short code fragment that calls another routine, then returns.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a5, then copies 24 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_ble_clr_move_lea_bra`: Short code fragment that compares a fixed memory address with 16, then branches if the comparison was less or equal, then clears a fixed memory address, then copies 32768 to a fixed memory address, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `reset_counter_and_call_functions`: If a global word variable exceeds 8, it clears that variable to zero, then sets another global word to 8 and clears a third to zero; it copies two pairs of longwords from global variables into a structure at offset 0 and offset 10, calls a routine via the first pointer, then loads a second pointer from a table indexed by the counter and calls that routine.
- `frag_clr_lea_bra`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `set_bitmask_and_call_functions`: Stores the long constant a fixed address into a global variable, copies two pairs of longwords from separate globals into a structure at offsets 0 and 10, calls a routine via that pointer, then loads a second pointer from a table indexed by a global word and calls it.
- `frag_clr_lea_bra_2`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `set_word_and_call_functions_a`: Stores the word value 32768 into a global variable, copies two pairs of longwords from PC-relative globals into a structure at offsets 0 and 10, calls a routine via that pointer, then loads a second pointer from a table indexed by a nearby global word and calls it.
- `frag_clr_lea_bra_3`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `set_word_and_call_functions_b`: Stores the word value 32768 into a different global variable, copies two pairs of longwords from another set of PC-relative globals into a structure at offsets 0 and 10, calls a routine via that pointer, then loads a second pointer from a table indexed by a global word and calls it.
- `frag_clr_lea_bra_4`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `set_word_and_populate_structure_a`: Stores the word value 32768 into a global variable, copies two pairs of longwords from PC-relative globals into a structure at offsets 0 and 10, calls a routine via that pointer, then loads a second pointer from a table indexed by a nearby global word and calls it.
- `frag_clr_lea_bra_5`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `set_word_and_populate_structure_b`: Stores the word value 32768 into yet another global variable, copies two pairs of longwords from a different set of PC-relative globals into a structure at offsets 0 and 10, calls a routine via that pointer, then loads a second pointer from a table indexed by a global word and calls it.
- `frag_andi_lea_bra`: Short code fragment that masks a fixed memory address with an address, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `call_functions_with_table_data`: Copies two pairs of longwords from global variables into a structure at offsets 0 and 10 without first setting any bitmask, calls a routine via that pointer, then loads a second pointer from a table indexed by a global word and calls it.
- `frag_lea_move_clr_cmpi_bge_bra`: Short code fragment that loads the address of a location in the code into a5, then copies an address to a fixed memory address, then clears a fixed memory address, then compares a fixed memory address with 16, then branches if the comparison was greater or equal, then copies 16 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_lea_move_cmpi_ble_bra`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a5, then copies an address to a fixed memory address, then compares a fixed memory address with 8, then branches if the comparison was less or equal, then clears a fixed memory address, then jumps to another point in the code.
- `set_bitmask_and_call_functions_alt`: Stores the long constant a fixed address into a different global variable, copies two pairs of longwords from another set of globals into a structure at offsets 0 and 10, calls a routine via that pointer, then loads a second pointer from a table indexed by a global word and calls it.
- `frag_move_lea_clr_cmpi_bge_bra`: Short code fragment that copies an address to a fixed memory address, then loads the address of a location in the code into a5, then clears a fixed memory address, then compares a fixed memory address with 8, then branches if the comparison was greater or equal, then copies 8 to a fixed memory address, then jumps to another point in the code.
- `frag_move_lea_clr_cmpi_bge_bra_2`: Short code fragment that copies an address to a fixed memory address, then loads the address of a location in the code into a5, then clears a fixed memory address, then compares a fixed memory address with 8, then branches if the comparison was greater or equal, then copies 8 to a fixed memory address, then jumps to another point in the code.
- `frag_move_lea_clr_cmpi_ble_bra`: Short code fragment that copies 4 to a fixed memory address, then loads the address of a location in the code into a5, then clears a fixed memory address, then compares a fixed memory address with 4, then branches if the comparison was less or equal, then clears a fixed memory address, then jumps to another point in the code.
- `reset_race_state_and_rebuild_track`: Clears race tracking globals, initializes sprite tables with default color values, sorts eight track segments by depth into draw-order and color arrays, then calls multiple sub-routines to set up the current game state before branching to the main loop.
- `scan_sprite_slots_update_positions`: Scans 16 sprite slots at stride 64 bytes from a global array, selecting the one with the highest signed byte value (skipping sentinel values), then computes a destination word index from the slot offset shifted right by 5 minus 2 or 4 depending on a global flag, copies a byte-swapped 16-bit word to that index, adds a combined high/low value to the destination, and marks the slot as consumed.
- `frag_move_bra`: Short code fragment that copies 30 to d4, then jumps to another point in the code.
- `process_sprite_fragment_entry`: Computes a word offset by shifting d4 right by 5 and subtracting 2 (or 4 if a global flag exceeds 23), then copies a byte-swapped 16-bit value from the source table indexed by a1 and d2 into the destination at a0 plus that offset.
- `update_race_position_and_process_input`: Loops over race position entries comparing stored values against new maximums from a structure, updating global tracking arrays and setting a dirty flag when values change, then calls multiple sub-routines to process game logic.
- `initialize_structure_entries_sequentially`: Repeatedly loads different global structure addresses into a5, sets longword fields at offsets 0, 4, 10, and 14 to various constant values such as 2640, 100, 120, 180, 200, 260, 280, 340, 360, 420, 440, 50, 14480, and 1280, calling a routine via the pointer at each step to register or process each configured entry.
- `initialize_table_entries`: Repeatedly loads a5 with different data table addresses, stores identical values at offsets 10 and 14 (or at offsets 0 and 4) of each entry, then calls a shared function to register or copy the entry.
- `process_sprite_data_2`: Reads a global counter, divides by four to get an index limit, then runs four loops of five iterations each.
- `iterate_and_copy_data`: Loops sixteen times using d2 as a counter, incrementing a word on the stack each iteration.
- `process_and_transform_data`: Loops sixteen times reading a word from a stack-tracked pointer that advances by two bytes each iteration.
- `initialize_and_compare_table_entries`: Initializes a table of 16 words with either 32768 or 32792 based on bit 5 of each entry, then iterates through the table comparing signed values against a second table to find the minimum, and updates a counter with bit 5 set if the corresponding source entry has that bit set.
- `process_table_loop_with_function_calls`: Iterates through nested loops processing table entries, calling two external functions based on sign checks of word values, performing calculations involving multiplication by 34 and addition of offsets, while updating a global variable that is decremented by 80 each outer iteration.
- `write_data_with_offset_and_call`: Writes the constant 236 to offset 10 from a calculated address, stores a value at offset 0, then calls an external function; repeats this pattern twice more with constants 244 and 252 using different offsets from a parameter table.
- `poll_keyboard_left_right`: Loops calling a keyboard-polling routine; while it returns a negative value, continues polling.
- `process_keyboard_input_events`: Reads a key code from a global variable and processes it through a stack-based event loop that decrements a counter at offset 8 of the stack frame, toggling bit 5 of a flag at offset 18 when the counter reaches zero.
- `copy_data_and_call_function_seven_times`: Stores three parameters into global variables, then loops seven times reading bytes from a source buffer, calculating addresses by shifting values left by 5 bits, writing two longwords to calculated offsets, incrementing a global counter by 7 each iteration, and calling an external function.
- `handle_input_sequence`: Calls another routine repeatedly to fetch input characters; for each non-zero result it increments a stack pointer by one, processes the character, and if processing succeeds writes a byte value of 255 to the memory location pointed to by that stack offset before looping back.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `process_keyboard_input_with_repeat_guard`: Reads a key code from a global variable and processes it through a similar stack-based event loop as R1 but additionally sets a global flag at the start and checks a second global state variable before processing keys in the range 'P' to 'X', negating the value for 'N'-range keys or returning -11 for 'E'.
- `set_hardware_registers_and_call_functions`: Writes 158 to a global variable, calls two external functions, clears another global word, then writes specific values (2, 32784, 32896, 41028, an address, 25800) to fixed offsets from a base address in register a0, performs a bit test, and writes two more values before returning.
- `copy_and_transform_data_blocks`: Performs multiple sequential loops that copy word data from source tables, copy byte data while toggling bit 7 with XOR, copy bytes with stride adjustment, clear words to zero, and repeat the byte-copy-with-XOR pattern for four additional source blocks, storing end pointers in six global variables.
- `frag_nop_bsr_bra`: Short code fragment that pauses for one no-operation step, then calls another routine, then jumps to another point in the code, then calls another routine, then jumps to another point in the code.
- `frag_bsr_jsr_bra_lea_move_asr_movea_jmp`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code, then calls another routine, then jumps to another point in the code, then loads the address of a location in the code into a0, then copies a location in the code to d0, then shifts d0 right by 1, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `initialize_race_session_data_4`: Initializes race session data by copying track parameters into active structures with conditional adjustments, calling helpers to load sprite graphics and populate lookup tables, then copies a large block of 4000 entries between two memory buffers based on an offset index.
- `reset_scene_params_and_load_sprite`: Stores 8 into two global variables, clears two other globals, stores 8 into another global and 0 into yet another, then reads a global word, shifts it right by one bit, uses the result as an index into a lookup table to load a word into a global variable.
- `initialize_race_scene_and_load_track`: Checks whether track or scene parameters have changed since last invocation; if so, loads sprite graphics into chip memory via decompression routines, ORs multiple decompressed layers together into a combined buffer, and copies word data from source tables into a display structure at offset 18 with optional halving.
- `initialize_race_session_data_2`: Calls a helper routine, reads two configuration bytes into d6 and d7 (defaulting d7 to -1 if a global flag is zero), then conditionally calls two subroutines.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `initialize_race_session_data_3`: Calls subroutines to clear and populate attribute tables, configure race session parameters, and copy interleaved word data between two buffers using a loop that iterates 4000 times across four offset segments of 4000 words each.
- `initialize_race_session_data`: Calls subroutines to clear and populate attribute tables, configure race session parameters, and copy interleaved word data between two buffers using a double-pointer swap technique over 4000 iterations with four-word stride offsets.
- `clear_and_populate_attribute_tables`: Clears several attribute tables by zeroing four-word blocks, then populates them by copying interleaved word data from a source table into structured memory blocks using nested loops.
- `frag_move_bra_5`: Short code fragment that copies 1 to the stack, then jumps to another point in the code.
- `frag_move_jsr_adda_rts`: Short code fragment that copies an address to the stack (2 times in a row), then calls another routine, then adds 10 to a7, then returns.
- `clear_multiple_tables_and_registers`: Clears three separate tables of varying lengths (15, 14, and 14 entries) with zeros using word-clearing loops, sets two global longwords to all ones, then clears the first eight longwords of the hardware color registers starting at address a fixed address.
- `frag_move_cmp_beq_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies 10 to d1, then copies 32000 to d0, then loops back while counting down d0, then loops back while counting down d1, then returns.
- `merge_bitplanes_and_increment_global`: Tests a global variable and if nonzero calls two external routines, then optionally scans 6500 words for the value 43690.
- `merge_four_bitplane_words`: Checks a word at (a0) against 21845, then increments a global counter.
- `frag_move_bge_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then branches if the comparison was greater or equal, then copies the memory at an offset from a7 to a fixed memory address, then returns, then copies d0 to a fixed memory address, then copies the memory at an offset from a7 to a fixed memory address, then returns.
- `update_color_registers_from_table`: Reads a series of 16 words from a table pointed to by a stack argument, masks each value with 1911, doubles it, and writes the results sequentially to the hardware color registers starting at a fixed address in a loop.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `initialize_audio_hardware`: Clears DMA control to enable audio DMA channels, sets interrupt enables and pending requests for four audio channels, then clears multiple global state variables.
- `frag_move_rts_2`: Short code fragment that copies 43068 to a fixed memory address, then copies 15 to a fixed memory address, then copies 1920 to a fixed memory address (2 times in a row), then returns.
- `update_audio_channel_parameters_2`: Enables pending interrupts and DMA by writing to INTREQ, INTENA, and DMACON with bit 15 set, then reads a car state structure at a fixed address to compute horizontal and vertical screen positions clamped against offsets.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `update_audio_channel_parameters`: Decrements a countdown byte at a global address; when it reaches zero or below, adds or subtracts a PC-relative step value to two global position variables, sets a direction byte to 4 or 8, and reloads the countdown.
- `check_flag_and_clear_globals`: Computes an address from a base plus a PC-relative offset, tests a word at that address plus 162, and branches if nonzero.
- `frag_tst_bne_move_blt_lsl_or_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a location in the code to d0, then branches if the comparison was less, then shifts d0 left by 4, then copies a location in the code to d1, then shifts d1 left by 2, then merges d1 into d0, then jumps to another point in the code.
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
- `frag_bra_move_lsl_jmp`: Short code fragment that jumps to another point in the code, then copies a location in the code to d0, then shifts d0 left by 2, then jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `check_audio_channel_state_flags`: Calls another routine, loads a table base into a5, then checks signed words at offsets 4 and 6 of that table.
- `dispatch_audio_channel_updates`: Loads a global index into d0, computes a pointer into a PC-relative table, and tests a signed word at that offset; if negative it calls a subroutine and clears another global word.
- `frag_move_bsr_clr_bra`: Short code fragment that copies a location in the code to d0, then calls another routine, then clears a fixed memory address, then jumps to another point in the code.
- `frag_move_lea_tst_bge_bsr_clr_bra`: Short code fragment that copies a location in the code to d0, then loads the address of a location in the code into a5, then tests an indexed entry from a5, then branches if the comparison was greater or equal, then calls another routine, then clears a fixed memory address, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies a location in the code to d6, then copies 1441 to d7, then copies 52 to d5, then copies 410 to d4, then calls another routine, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies a location in the code to d6, then copies 769 to d7, then copies 38 to d5, then copies 531 to d4, then calls another routine, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bsr_bra_3`: Short code fragment that copies a location in the code to d0, then calls another routine, then jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_move_bsr_bra_4`: Short code fragment that copies a location in the code to d6, then copies 3868 to d7, then copies 58 to d5, then copies 450 to d4, then calls another routine, then copies 3 to a fixed memory address, then jumps to another point in the code.
- `select_audio_update_via_jumptable`: Calls a subroutine with a global index, then branches to a second block that tests another global value; if non-negative it calls two subroutines, clears d5, and computes a jump-table offset by shifting one global left by 4 bits and ORing it with another shifted left by 2, then performs an indirect jump through the table.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_94`: Short code fragment that jumps to another point in the code.
- `frag_bra_bsr`: Short code fragment that jumps to another point in the code, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_clr_move_bsr_bra`: Short code fragment that clears a fixed memory address, then copies 6 to d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bne_bsr_bra`: Short code fragment that copies a location in the code to d0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies a location in the code to d6, then copies 1441 to d7, then copies 52 to d5, then copies 410 to d4, then copies 6 to d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_5`: Short code fragment that copies 3 to a fixed memory address, then copies a location in the code to d6, then copies 3868 to d7, then copies 58 to d5, then copies 450 to d4, then copies 6 to d0, then calls another routine, then jumps to another point in the code.
- `initialize_audio_state_and_dispatch`: Stores 2 into a global variable, loads four constants from PC-relative addresses into d6, d7, d5, and d4, calls a subroutine with d0 set to 6, then computes a jump-table offset by shifting two globals left by 4 and 2 bits respectively, ORing them, and performing an indirect tail-call through the table.
- `frag_bra_95`: Short code fragment that jumps to another point in the code.
- `frag_bra_96`: Short code fragment that jumps to another point in the code.
- `frag_bra_97`: Short code fragment that jumps to another point in the code.
- `frag_bra_98`: Short code fragment that jumps to another point in the code.
- `frag_bra_99`: Short code fragment that jumps to another point in the code.
- `frag_bra_100`: Short code fragment that jumps to another point in the code.
- `frag_bra_101`: Short code fragment that jumps to another point in the code.
- `frag_bra_102`: Short code fragment that jumps to another point in the code.
- `frag_bra_103`: Short code fragment that jumps to another point in the code.
- `frag_bra_104`: Short code fragment that jumps to another point in the code.
- `frag_bra_105`: Short code fragment that jumps to another point in the code.
- `frag_clr_move_bsr_bra_2`: Short code fragment that clears a fixed memory address, then copies 4 to d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bne_bsr_bra_2`: Short code fragment that copies a location in the code to d0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies a location in the code to d6, then copies 1441 to d7, then copies 52 to d5, then copies 410 to d4, then copies 4 to d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_6`: Short code fragment that copies 3 to a fixed memory address, then copies a location in the code to d6, then copies 3868 to d7, then copies 58 to d5, then copies 450 to d4, then copies 4 to d0, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_7`: Short code fragment that copies 2 to a fixed memory address, then copies a location in the code to d6, then copies 769 to d7, then copies 38 to d5, then copies 531 to d4, then copies 4 to d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `frag_bsr_move_lea_clr_addq_bset_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then calls another routine, then clears d1, then adds 7 to d2, then sets bit d2 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_lea_tst_beq_bsr_cmp_bne_clr_move_r`: Short code fragment that loads the address of a location in the code into a5, then tests an indexed entry from a5, then branches if the last result was zero, then calls another routine, then compares d0 with a location in the code, then branches if the last result was not zero, then clears a fixed memory address, then copies 1 to an indexed entry from a5, then calls another routine, then returns.
- `update_audio_and_flags`: Loads a table pointer into a5, tests a word at an offset indexed by d0, and if nonzero calls a subroutine.
- `configure_hardware_via_table`: Tests a global flag and if zero branches to allocate an audio channel by calling a subroutine that returns a channel index in d0.
- `update_audio_register_and_dma_data`: Sets a bit in a global variable based on a shifted value from d0, stores that variable to a hardware address, then writes four words of data from registers d6, d7, d4, and d5 into an audio channel block at offset a fixed address indexed by d0 shifted left by 3.
- `configure_dma_interrupt_state_machine`: Checks a global flag and branches to set different DMA control, interrupt enable, and interrupt request register values (a fixed address, a fixed address, a fixed address) based on conditions from a structure at offset 0 and 16 of a table, returning a status code in d0.
- `frag_tst_bne`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero.
- `frag_move_clr_lsr_bset_lsl`: Short code fragment that copies d0 to d1, then clears d2, then shifts d1 right by 1, then sets bit d1 of d2, then copies d2 to a fixed memory address, then shifts d2 left by 7, then copies d2 to a fixed memory address (2 times in a row).
- `update_audio_structure_and_clear_slot`: Clears a word at an offset from a5, then if the value in d0 is greater than 3, sets a bit in a global variable and writes a longword from a global, a constant 291, zero volume, and two longwords of a fixed address to an audio structure at a fixed address and a separate memory location.
- `configure_dma_and_interrupts`: Computes a bit mask from d0 shifted right by 1, writes it to the DMA control register (a fixed address), shifts it left by 7 and writes the result to both interrupt enable (a fixed address) and interrupt request (a fixed address) registers, then clears a word at an offset from a5.
- `update_audio_period_channel_zero`: Loads a table pointer into a3, compares the value at offset zero with offset two, and if different updates a sliding window of four values by computing an average step size via arithmetic shift right by two.
- `update_audio_period_and_registers`: Shifts a value from a table by two bits, updates several global variables, and writes values to the audio period register (a fixed address), interrupt enable (a fixed address), and interrupt request (a fixed address) registers based on comparisons against thresholds 138 and 205 and a global flag.
- `frag_move_bra_6`: Short code fragment that copies d6 to d7, then jumps to another point in the code.
- `update_audio_period_channel_one`: Loads a table pointer into a3 at a different offset than the channel-zero version, compares values at offsets zero and two, and if different updates a sliding window of four values using arithmetic shift right by two for the step size.
- `update_audio_parameters_channel_one`: Shifts a value from a table by two bits, then uses it to fetch and write values to the audio period register (a fixed address) and interrupt enable/request registers (a fixed address, a fixed address) or other global variables based on comparisons against thresholds 138 and 205 and a global flag.
- `frag_move_bra_7`: Short code fragment that copies d6 to d7, then jumps to another point in the code.
- `update_audio_period_channel_two`: Loads a table pointer into a3, checks whether values at offsets two and zero are negative to set a flag in d6.
- `update_audio_period_and_volume`: Updates four values in a table by shifting them forward, then if the value at offset 8 is not negative, masks it with 65534 to fetch from a period table and writes to audio period register (a fixed address), and calculates volume as 40 minus a byte value written to the volume register (a fixed address); otherwise writes zero volume and period 1999.
- `update_audio_channel_three`: Updates a four-entry period-value ring buffer for audio channel three by shifting values forward, optionally advancing a pattern index through a lookup table of period pairs, then writes the resulting period to the AUD3PER hardware register and computes a volume as 40 minus a global counter into AUD3VOL; if the computed period is negative it mutes the channel by writing zero volume and a default period of 1999.
- `set_audio_hardware_channel_three`: Updates a structure of four values by shifting them forward, then either writes a masked value from a table to the audio period register (a fixed address) and calculates volume as 40 minus a byte for the volume register (a fixed address), or writes zero volume and period 1999; on the no-change path it stores 65535 to a global variable.
- `update_audio_period_and_copy_registers`: Checks a global flag; if set, writes d1 to the interrupt enable register, updates the audio period register from a table value, stores that index in another global variable, and clears the flag.
- `update_audio_channel_one_registers`: Checks a global flag; if set, writes d1 to the interrupt enable register, updates the audio channel one period register from a table value, stores that index in a global variable, and clears the flag.
- `frag_movea_move_lea_movem_rte`: Short code fragment that copies an address to a0, then copies a location in the code to d0, then loads the address of a location in the code into a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then copies the memory at a1 to the memory at a0, then copies 1 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_lsr_lea_tst_bgt_move_movea_lsl_bra`: Short code fragment that shifts d0 right by 1, then loads the address of a location in the code into a0, then tests the memory at a0, then branches if the comparison was greater, then copies 1 to the memory at a0, then copies an address to a0, then shifts d0 left by 3, then copies a location in the code to an indexed entry from a0, then copies 50 to an indexed entry from a0, then jumps to another point in the code.
- `frag_move_lsr_lea_clr_movem_rte`: Short code fragment that copies d1 to a fixed memory address, then shifts d1 right by 7, then copies d1 to a fixed memory address, then copies 65535 to the memory at a0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then restores saved registers from the stack, then returns from the exception.
- `dispatch_audio_interrupt_handler`: Reads the interrupt request register masked by the interrupt enable register, tests bit 14, and extracts a six-bit field shifted right by 6.
- `update_dual_interpolated_values`: Checks a global flag, computes signed differences between two table entries, then updates two 16-bit structures by applying a scaled delta divided by 32 or 64 based on the sign and magnitude of those differences, writing a byte at offset 7 and a word at offset 0 of each structure.
- `calculate_scaled_quadratic_value`: Subtracts 148 from d6 and returns immediately if the result is negative.
- `calculate_decayed_threshold_value`: Clamps d6 between 0 and 168, doubles it, then initializes d1 to 8000 and a counter in d3 to 12.
- `frag_move_bge_lea_sub_blt_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then branches if the comparison was greater or equal, then loads the address of the memory at an offset from a0 into a0, then subtracts a fixed memory address from d7, then copies the memory just below a0 (moving a0 down) to d0, then branches if the comparison was less, then returns.
- `frag_move_bge_lea_add_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then branches if the comparison was greater or equal, then loads the address of a fixed memory address into a1, then adds a fixed memory address to d6, then copies the memory at a1 (advancing a1) to d0, then returns.
- `frag_movem_lea_move_btst_beq_and_movea`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies a fixed memory address to d0, then tests bit 14 of d0, then branches if the last result was zero, then masks d0 with a fixed memory address, then tests bit 3 of d0, then branches if the last result was zero, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `frag_movem_rte`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `dispatch_interrupt_request_bits`: Reads the interrupt enable and request registers, testing the master enable bit and the request masks 64, 32 and 16 to dispatch on the first set bit through a handler call or a counter update.
- `handle_blitter_interrupt_request`: Saves d0 and a0 on the stack, reads the interrupt enable register, tests bit 14, and if set checks bit 7 of the interrupt request masked by the enable register.
- `frag_btst_beq_move_movea_jmp`: Short code fragment that tests bit 8 of d0, then branches if the last result was zero, then copies 256 to a fixed memory address, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `frag_btst_beq_move_movea_jmp_2`: Short code fragment that tests bit 9 of d0, then branches if the last result was zero, then copies 512 to a fixed memory address, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `frag_btst_beq_move_movea_jmp_3`: Short code fragment that tests bit 10 of d0, then branches if the last result was zero, then copies 1024 to a fixed memory address, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `frag_movem_rte_2`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `handle_copper_interrupt_request`: Saves d0 and a0 on the stack, reads the interrupt enable register, tests bit 14, and if set checks bit 13 of the interrupt request masked by the enable register.
- `frag_movem_rte_3`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `frag_move_movem_rte`: Short code fragment that copies a fixed memory address to d0, then restores saved registers from the stack, then returns from the exception.
- `read_ciaa_joystick_port`: Reads the CIAA data register at offset 1 and tests bit 3; if clear it branches away.
- `frag_move_bra_11`: Short code fragment that copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_3`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `frag_movea_move_cmp_bne_cmpi_bge_addq_b`: Short code fragment that copies a location in the code to a0, then copies d0 to the memory at an offset from a0, then compares d0 with 78, then branches if the last result was not zero, then compares a fixed memory address with 3, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_tst_ble_subq_bra`: Short code fragment that compares d0 with 79, then branches if the last result was not zero, then tests a fixed memory address, then branches if the comparison was less or equal, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_cmpi_bge_addq_bra`: Short code fragment that compares d0 with 76, then branches if the last result was not zero, then compares a fixed memory address with 3, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `handle_keyboard_interrupt_return`: Compares d0 to the character 'M' (77) and if equal decrements a global word counter when positive, then clears a byte at CIAA_SDR. It reads a global word into d0 and runs a dbra delay loop, then clears bit 6 of CIAA_CRA and writes 8 to CUSTOM_INTREQ before restoring registers from the stack and executing rte.
- `frag_move_rts_3`: Short code fragment that copies 8 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 4 to a fixed memory address, then returns.
- `process_pending_state_transitions`: Checks a global variable; if non-negative, writes 65535 to it, copies a long from a table into a fixed memory address, then checks another global variable and if negative loads two words swapped into d1, clears that variable, and jumps through a function pointer from a table.
- `load_and_execute_table_entry`: Reads a signed word index from a global variable; if non-negative it stores -1 back to that variable, loads a longword from a PC-relative table indexed by the old value into a global address, then jumps through a function pointer at offset 12 of the same table entry.
- `update_state_and_copy_word_blocks`: Increments a global counter by 2 if a flag is non-negative, then processes state variables similarly to another routine: checking and dispatching through a table or calling a helper.
- `frag_move_swap_addq_add_dbra_rts`: Short code fragment that copies d1 to d2, then copies d2 to the memory at an offset from a1, then swaps the halves of d2, then copies d2 to the memory at a1, then adds 8 to a1, then adds d3 to d1, then loops back while counting down d0, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `start_copper_list_3`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `set_display_fetch_registers`: Writes the bitplane control register and the display data fetch start and stop registers with fixed values.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 41472 to the memory at an offset from a0, then copies 60 to the memory at an offset from a0, then copies 212 to the memory at an offset from a0, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `process_input_and_update_structure_2`: Increments a global counter, manages a countdown timer that toggles bits in the CIA partner data register when it expires, then reads joystick movement registers to compute deltas stored in a structure pointed to by a global pointer.
- `decode_nibble_compressed_data_table`: Initializes four global pointers to a source table address, then loops 14 times reading words from the source.
- `configure_race_session_parameters`: Checks a game state variable and branches to configure audio channels, set up vehicle physics parameters from lookup tables, or initialize track data arrays using loop iterations based on the current player count.
- `update_timer_and_speed_state`: XORs a 16-bit value from d2 into the word at a6, then decrements a counter at offset 222 of the structure in a3 (clamped to zero) and clears a flag at offset 200 if that counter was negative.
- `frag_addq_blt_clr_move_rts`: Short code fragment that adds 8 to d1, then branches if the comparison was less, then clears d1, then copies d1 to the memory at an offset from a3, then clears the memory at an offset from a3, then returns.
- `frag_move_blt_subi_bge_clr_bra`: Short code fragment that copies the memory at an offset from a3 to d1, then branches if the comparison was less, then subtracts 10 from d1, then branches if the comparison was greater or equal, then clears d1, then jumps to another point in the code.
- `frag_addi_ble_clr_move_rts`: Short code fragment that adds 10 to d1, then branches if the comparison was less or equal, then clears d1, then copies d1 to the memory at an offset from a3, then returns.
- `adjust_position_with_boundary_clamping`: Reads a 16-bit value at offset 156 of the structure in a3, computes a bitmask boundary from values at offsets 41 and 43, then subtracts or adds 10 to the position value while clamping it within the computed boundary range.
- `clamp_position_to_boundary`: Negates d5 into w form, tests d1, and if positive skips ahead; otherwise compares d1 against the negated d5 and branches.
- `frag_move_bpl_blt_cmpi_asr_rts`: Short code fragment that copies the memory at an offset from a3 to d1, then branches if the last result was not negative, then copies the memory at an offset from a3 to d5, then branches if the comparison was less, then compares d1 with 65486, then branches if the last result was not negative, then shifts d1 right by 2, then copies d1 to the memory at an offset from a3, then returns.
- `frag_clr_rts_3`: Short code fragment that clears the memory at an offset from a3, then returns.
- `frag_move_beq_ble_bra`: Short code fragment that copies the memory at an offset from a3 to d5, then branches if the last result was zero, then copies the memory at an offset from a3 to d5, then branches if the comparison was less or equal, then copies 270 to d5, then jumps to another point in the code.
- `compute_indexed_offset_value`: Clears d5, loads the byte at offset 43 of the structure in a3 into d5, doubles it to use as an index into a word table, and loads that word back into d5.
- `clamp_speed_and_dispatch_input`: Clamps a 16-bit value at offset 156 of the structure in a3 by adding 25 and capping it at 120, then returns.
- `frag_clr_rts_5`: Short code fragment that clears the memory at an offset from a3, then returns.
- `frag_move_beq_bge_bra`: Short code fragment that copies the memory at an offset from a3 to d5, then branches if the last result was zero, then copies the memory at an offset from a3 to d5, then branches if the comparison was greater or equal, then copies 65266 to d5, then jumps to another point in the code.
- `compute_offset_from_direction_table`: Clears d5, loads a byte from offset 43 of the structure in a3 into d5, doubles it, then reads a word from a PC-relative table indexed by d5 and negates the result.
- `frag_move_subi_cmp_bge_rts`: Short code fragment that copies 65416 to d5, then subtracts 25 from d1, then compares d1 with d5, then branches if the comparison was greater or equal, then copies d5 to d1, then copies d1 to the memory at an offset from a3, then returns.
- `clamp_counter_and_clear_flag`: Clears a word at offset 226 of the structure in a3, then tests the word at offset 200; if non-negative it returns.
- `frag_move_blt_addi_tst_beq_addq_cmpi_br`: Short code fragment that copies the memory at an offset from a3 to d1, then branches if the comparison was less, then adds 18 to d1, then tests the memory at an offset from a3, then branches if the last result was zero, then adds 4 to d1, then compares d1 with 95, then branches if the comparison was less, then copies 94 to d1, then jumps to another point in the code.
- `frag_clr_move_rts_2`: Short code fragment that clears d1, then copies d1 to the memory at an offset from a3, then returns.
- `reset_timer_state_on_expiry`: Tests a word at offset 200 of the structure in a3; if zero it branches away, otherwise if negative it loads a word from offset 222 into d1 and decrements it.
- `decrement_negative_timer_counter`: Tests a word at offset 226 of the structure in a3; if negative it increments that word, then loads a word from offset 178 into d1.
- `dispatch_input_and_update_state`: Clears a word at offset 178 of the structure in a3 and returns.
- `check_vehicle_speed_window`: Tests a global flag at offset A6F0; if it is zero, reads a signed 16-bit speed value from a global variable and checks whether it falls within the range -348 to -612.
- `update_vehicle_physics_state`: Updates vehicle physics by reading speed and steering inputs, computing acceleration and drag forces via lookup tables, then writing adjusted velocity values back to offsets 18 and 182 of the vehicle structure in a4.
- `frag_bra_106`: Short code fragment that jumps to another point in the code.
- `frag_bra_107`: Short code fragment that jumps to another point in the code.
- `frag_bra_108`: Short code fragment that jumps to another point in the code.
- `process_vehicle_track_boundaries`: Checks if the vehicle position at offset 2 has wrapped around the track length, setting state flags at offset 44 or decrementing a counter at offset 46.
- `decrement_timer_find_nearest_vehicle`: Decrements a 16-bit timer at offset 46 of the vehicle structure indexed by d0; when it reaches zero, copies a byte from offset 45 to offset 47 and iterates over a table of entries (indexed through a global pointer array) to find the entry with the highest value at byte offset 59.
- `compute_vehicle_drag_from_distance`: Computes a distance by adding a global value twice (conditionally) and subtracting another value, then scales and clamps it between 0 and 19.
- `frag_move_bra_8`: Short code fragment that copies an indexed entry from a1 to an indexed entry from a1, then jumps to another point in the code.
- `compute_track_offset_and_clamp_speed`: Computes a track offset by adding a word at offset 48 of the structure indexed by a1 and d0, one-sixteenth of that value, and a byte at offset 59, then stores the result as a word at offset 14.
- `frag_cmp_bge_move_bra`: Short code fragment that compares d3 with 65336, then branches if the comparison was greater or equal, then copies 65336 to d3, then copies d3 to an indexed entry from a1, then jumps to another point in the code.
- `compute_vehicle_drag_field`: Computes a drag value at offset 14 of the vehicle structure in a1 by negating and scaling a distance derived from the byte at offset 59, clamping it to 11, then right-shifting the speed at offset 48 and subtracting.
- `compute_vehicle_collision_impulse`: Updates a vehicle's drag field at offset 14 using a shifted speed value, then iterates over nearby vehicles from a linked list to compute longitudinal overlap distances.
- `check_vehicle_overtake_proximity`: Reads an indexed entry from a table via a1, computes a distance by subtracting two position fields at offset 2 and adding a scaled difference (minus 200, shifted right 3), then compares against a threshold in d3.
- `frag_move_subi_bra`: Short code fragment that copies an indexed entry from a1 to d2, then subtracts 160 from d2, then jumps to another point in the code.
- `frag_move_sub_blt_cmpi_bgt_bra`: Short code fragment that copies an indexed entry from a1 to d2, then subtracts an indexed entry from a1 from d2, then branches if the comparison was less, then compares d2 with 100, then branches if the comparison was greater, then jumps to another point in the code.
- `resolve_vehicle_collision_response`: Compares position fields at offsets 8 and 10 of two indexed entries in a vehicle table, adjusts proximity counters at offset 59, and pushes collision pairs onto a stack.
- `check_object_proximity_and_respond`: Reads an index from the word at a0, compares position fields at offsets 2, 8, and 16 of indexed entries in the table pointed to by a1 against distance thresholds, then selects a response handler via a type field masked with 3 at offset 1 of a descriptor entry.
- `process_vehicle_collision_and_state`: Processes vehicle interaction events by comparing positions stored at offsets in indexed structures, adjusting byte counters at offset 59 of two objects when they overlap within a threshold from a global variable.
- `update_vehicle_physics_and_camera`: Updates vehicle physics including position wrapping, speed calculations, and camera state transitions based on speed thresholds, while managing a replay buffer by comparing frame counters and triggering playback routines when conditions are met.
- `frag_muls_ori_move_lea_bsr_jmp`: Short code fragment that multiplies d7 by the memory just below a0 (moving a0 down) (signed), then merges 16 into d0, then merges 38 into d0, then copies 24 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `compute_track_sector_and_allocate_slots_2`: Decrements a global counter by 4, loads a car data table pointer and a count, then loops over each entry computing a track sector index from a global distance value divided by a speed-derived factor scaled against 500, clamping the result between 0 and 15, and stores both the sector index and speed into an output array.
- `compute_track_sector_and_allocate_slots`: For each entry in a loop over a count, computes a track sector index by dividing a global value by a speed-derived factor scaled against 500, subtracts 284, shifts right by 3, and clamps the result to a maximum of 15; stores that index and a word from offset 236 of the current entry into a destination buffer advancing two words per iteration.
- `copy_table_entries_to_destination`: Loops over a count from a global variable, copying word-sized values from consecutive table entries into a destination pointed to by a global pointer and marking corresponding bytes as active in a buffer indexed by the same counter.
- `frag_subq_lea_bsr_jmp`: Short code fragment that subtracts 4 from a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `initialize_and_dispatch_via_table`: Loads a table address into a5, calls an initialization routine, then makes two indirect calls through the system library to copy data and register a handler.
- `frag_add_ori_move_lea_bsr_jmp`: Short code fragment that adds d0 to an indexed entry from a6, then adds d0 to the memory just below a6 (moving a6 down), then merges 198 into d0, then copies 24 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_jmp`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_jmp_2`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_movea_jsr_jmp_clr_bra`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then copies 2 to a0, then copies an address to a1, then calls another routine, then jumps to another point in the code, then clears a fixed memory address, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_add_adda_ori_move_lea_bsr_jmp`: Short code fragment that adds an indexed entry from a2 to d1, then adds the memory at a0 (advancing a0) to a1, then merges 46 into d0, then copies 24 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `frag_lea_move_bsr_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `clear_car_sector_flags`: Iterates over a table of car data entries and conditionally sets a 16-bit field at offset 236 to -1 for each entry whose bit 6 at offset 242 is clear, a global counter is non-negative, the value at offset 234 is not positive, and bit 5 at offset 242 is also clear, then branches to another routine.
- `load_graphics_with_error_check`: Loads two graphics resources via a function pointer table using a fixed identifier constant, checks a global status variable for errors, and if an error is detected loads two additional graphics resources before calling a secondary routine with a data address in a5, then jumps to a shared exit handler.
- `reset_track_sector_flags`: Iterates over a count of track entries, checking each entry's flags at offset 242 for bit 6 or bit 5 and a global signed value; when conditions are met it writes -1 to offset 184 of the entry structure and sets byte 59 of a table entry to 255.
- `init_track_and_sprite_data`: Stores a pointer to a data table into a global variable, loads another address into a5, calls a setup routine, then calls a graphics or display function with arguments 2 and a fixed address before jumping to yet another routine.
- `frag_jsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `update_game_state_and_graphics`: Waits for a vertical blanking interval by polling the VPOSR register against a threshold, then processes indexed entries from a table storing position offsets into a structure.
- `clear_and_dispatch_by_index`: Clears words at offsets 234 and 156 of the structure in a5, then uses d0 to select between calling another routine multiple times with different d5 values (0 through 6) against a fixed table or modifying fields in a structure loaded from a global pointer, including setting a word at offset 218 to 1, clearing it, incrementing offset 228, or clearing bit 3 of offset 242 and writing several reset values.
- `process_indexed_state`: Clears two words at offsets 234 and 156 of the structure in a5, then conditionally calls another routine with different indices based on d0 and modifies fields at offsets 244, 242, or 230.
- `frag_move_subi_bra_2`: Short code fragment that copies 55798 to the memory at an offset from a5, then subtracts 10 from the memory at an offset from a5, then jumps to another point in the code.
- `reset_structure_fields_and_clear_global`: Stores a routine pointer at offset 70 of the structure in a5, subtracts one hundred from the word at offset 180, and clears several fields including offsets 64, 62, 250, 222, and 178.
- `process_car_sprite_frame`: Reads a frame counter at offset 62 of the structure in a5, branches to direction handling if it equals 35 or skips processing if above 17.
- `update_sprite_frame_state`: Compares a word at offset 62 of the structure in a5 to 1; if not equal it calls another routine, loads a new pointer from a global into a5, increments that counter, and clears the word at offset 218.
- `frag_tst_bne_bclr_clr_move_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then clears bit 0 of the memory at an offset from a5, then clears the memory at an offset from a5, then copies 65535 to the memory at an offset from a5 (2 times in a row), then returns.
- `update_structure_and_table_entry`: Updates several word fields in the structure pointed to by a5, including halving d5 and subtracting it plus 50 from offset 252, setting a function pointer at offset 70, and conditionally updating a value at offset 252 of a table entry selected via a1 and d1.
- `frag_movea_move_bclr_bsr_rts`: Short code fragment that copies a location in the code to a5, then copies 65535 to the memory at an offset from a5, then clears bit 0 of the memory at an offset from a5, then calls another routine, then returns.
- `calculate_and_store_coordinate`: Reads a word from offset 68 of a5, adds 160 to it, subtracts a scaled byte from offset 27 of a separate table at address a fixed address (shifted left by 4 then right by 1), sign-extends the result into d6, stores it as a long at offset 10 of an entry in a structure pointed to by a global variable, and calls another routine with registers saved on the stack.
- `reset_object_state_and_adjust_timer`: Tests a word at offset 76 of the structure in a5 and a signed value at offset 210, returning early if either condition fails.
- `advance_frame_table_entry`: If the frame counter at offset 62 of the structure in a5 equals 16, branches to another routine; otherwise increments the counter, computes an index into a table at absolute address a fixed address using half the counter times 32, reads a byte from that entry, and stores a computed value (offset 68 plus 160 minus eight times the byte) into a global buffer indexed via a pointer.
- `frag_tst_blt_movea_subi_bpl_clr_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the comparison was less, then copies a location in the code to a4, then subtracts 30 from the memory at an offset from a4, then branches if the last result was not negative, then clears the memory at an offset from a4, then returns.
- `frag_move_bclr_rts`: Short code fragment that copies 65535 to the memory at an offset from a5, then clears bit 0 of the memory at an offset from a5, then returns.
- `frag_move_tst_bpl_blt_cmpi_bra`: Short code fragment that copies an indexed entry from a1 to d5, then tests the memory at an offset from a5, then branches if the last result was not negative, then tests the memory at an offset from a5, then branches if the comparison was less, then compares the memory at an offset from a5 with 65348, then branches if the comparison was less, then jumps to another point in the code.
- `check_state_and_adjust_object_timer`: Tests the sign of the word at offset 62 in a5 and branches if non-negative, then checks the word at offset 74 for negative and compares the signed value at offset 210 against minus one hundred eighty-eight.
- `update_structure_state`: Checks a 16-bit flag at offset 216 of the structure in a5; if zero, subtracts 90 from offset 180, sets bit 1 of offset 242, and resets several fields.
- `frag_move_addi_subi_bpl_clr_rts`: Short code fragment that copies d3 to d2, then adds 6 to d2, then subtracts 60 from the memory at an offset from a5, then branches if the last result was not negative, then clears the memory at an offset from a5, then returns.
- `frag_eori_beq_addi_rts_subi`: Short code fragment that exclusive-ors 4 into a fixed memory address, then branches if the last result was zero, then adds 32000 to a fixed memory address (2 times in a row), then returns, then subtracts 32000 from a fixed memory address (2 times in a row), then returns.
- `frag_movea_cmpi_beq_btst_bne_clr_rts_mo`: Short code fragment that copies a location in the code to a3, then compares the memory at an offset from a3 with 1, then branches if the last result was zero, then tests bit 7 of the memory at an offset from a3, then branches if the last result was not zero, then clears d0, then returns, then copies 1 to d0, then returns.
- `process_flags_from_pointer`: Reads a 16-bit value through the pointer in a0 and tests bits 3 and 2.
- `subtract_scaled_table_value_forward`: Computes half the difference between a word at offset 4 of a3 and a global variable, clamps it to a maximum of 2645, uses that index into a table to fetch a byte multiplier, multiplies it by d2, shifts right by 8, subtracts the product from a word at offset -8 of a0, and if the byte at offset -1 of a0 is zero writes 254 to offset -2.
- `subtract_scaled_table_value_reverse`: Computes half the difference between a global variable and a word at offset 4 of a3 using arithmetic shift, clamps it to a minimum of -2646 (copying two globals on overflow), indexes into a table offset by 2646 to fetch a byte multiplier, multiplies by d2, shifts right by 8, subtracts the product from a word at offset -8 of a0, and if the byte at offset -1 of a0 is zero writes 254 to offset -2.
- `frag_tst_bne_move_sub_movem_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies 254 to the memory at an offset from a0, then subtracts d2 from the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `add_scaled_value_conditional_flag`: Computes the difference between a value at offset 4 of a3 and a global variable, shifts right by 1, and clamps to 2677; when clamped it writes 32 to a hardware register.
- `add_scaled_value_reverse_bounds_flag`: Computes the difference between a global variable and a value at offset 4 of a3, shifts right by 1 (arithmetic), and clamps against -2678; when clamped it stores two longwords from constants into hardware registers.
- `frag_tst_bne_move_add_movem_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies 255 to the memory at an offset from a0, then adds d2 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `add_scaled_value_fixed_base_flag`: Computes the difference between a value at offset 4 of a3 and a global variable, shifts right by 1, and clamps to 2677; when clamped it writes 4 to a hardware register.
- `add_scaled_value_reverse_bounds_fixed`: Computes the difference between a global variable and a value at offset 4 of a3, shifts right by 1 (arithmetic), and clamps against -2678; when clamped it stores two longwords from constants into hardware registers.
- `frag_add_move_movem_rts`: Short code fragment that adds d2 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `populate_lookup_tables`: Generates several lookup tables by performing arithmetic operations on values from a source table and storing the results into a destination buffer.
- `process_vehicle_physics`: Processes vehicle physics using a structure at a fixed memory address, computing position deltas from speed values with clamping to 2000, applying acceleration and steering via lookup tables, then dispatches through a jump table based on the lower two bits of a command word.
- `frag_bra_109`: Short code fragment that jumps to another point in the code.
- `frag_bra_110`: Short code fragment that jumps to another point in the code.
- `frag_bra_111`: Short code fragment that jumps to another point in the code.
- `frag_bra_112`: Short code fragment that jumps to another point in the code.
- `frag_move_andi_bra`: Short code fragment that copies the memory at a0 to d1, then masks d1 with 65532, then copies a location in the code to a fixed memory address (2 times in a row), then copies d0 to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_lsr_andi_bra`: Short code fragment that copies the memory at a0 to d1, then shifts d1 right by 2, then masks d1 with 3, then copies the memory at a0 to the memory at an offset from a5, then copies a location in the code to the memory at an offset from a5, then jumps to another point in the code.
- `update_track_segment_position`: Reads a 16-bit value from the track data pointed to by a0, extracts a 2-bit index from bits 2-3, and adjusts an accumulated position in d3 by shifting a signed delta left by a shift amount stored in d7.
- `frag_addq_move_bra_add`: Short code fragment that adds 8 to a0, then copies a0 to the memory at an offset from a5, then jumps to another point in the code, then adds d3 to the memory at an offset from a5, then jumps to another point in the code.
- `update_interpolated_values_from_table`: Calls another routine, loads a pointer from the structure in a5, and stores a longword from offset 10 of that structure into a global address.
- `update_race_position_and_speed`: Updates race progress by subtracting speed from position at offset 36, clamps it between bounds, computes a display scroll value using a lookup table indexed by track segment, and writes the result to hardware display registers and global variables for rendering.
- `frag_bra_113`: Short code fragment that jumps to another point in the code.
- `frag_bra_114`: Short code fragment that jumps to another point in the code.
- `frag_bra_tst_bge_movem_movea_clr_jsr`: Short code fragment that jumps to another point in the code, then tests the memory at an offset from a5, then branches if the comparison was greater or equal, then saves registers on the stack, then copies a0 to a4, then clears d0, then copies a location in the code to a1, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `initialize_global_state_variables`: Stores the word at a0 into a global variable after masking off its low two bits, copies two long values from PC-relative table entries into globals at offsets 65168 and 65210, stores d0 into another global, writes constants 1 and two PC-relative words into fields at offsets 46 and 48 of the structure in a5, then branches unconditionally to another address.
- `frag_move_lsr_andi_tst_bne_muls_asr_add`: Short code fragment that copies the memory at a0 to d1, then shifts d1 right by 2, then masks d1 with 3, then copies d0 to d6, then tests the memory at an offset from a5, then branches if the last result was not zero, then multiplies d6 by a location in the code (signed), then shifts d6 right by 8, then adds d6 to the memory at an offset from a5, then jumps to another point in the code.
- `adjust_position_from_shift_delta`: Negates the 32-bit value in d6, computes a left-shift amount as seven minus the byte at offset 43 of the structure in a5, shifts the sign-extended d6 left by that amount, and adds the result to the longword at offset 36 of the same structure.
- `update_car_position_and_speed`: Computes a shift amount as seven minus the byte at offset 43 of the structure in a5, left-shifts the sign-extended d6 by that amount and adds it to the position field at offset 36, then calls apply_scaled_deceleration_and_adjust.
- `apply_scaled_deceleration_and_adjust`: Negates d0, computes a shift amount as seven minus the byte at offset 43 of the structure in a5, left-shifts the sign-extended d0 by that amount, and subtracts the result from the long at offset 36 of the structure.
- `compute_scaled_shift_and_update`: Computes a scaled value by loading 7 into d7, subtracting the byte at offset 43 of the structure in a5, sign-extending d0 and shifting it left by that amount, then calls a helper routine to produce a result in d4.
- `update_car_steering_and_track_scroll`: Reads steering input bytes from a table indexed by a 2-bit field, applies signed speed-dependent shifts using a gear value at offset 42 of the car structure in a5 to adjust lateral position (offset 36), then loops over track segments clamping scroll position between -an address and an address and computing a display scroll offset with a sub-routine, adjusting a secondary offset at 254 by +/-125 per iteration.
- `calculate_table_sum`: Reads a value from offset 36 of a structure in a5, masks it with 65472 and shifts right by 4 to form an index into a table at a constant address.
- `frag_lea_clr_move_lsl`: Short code fragment that loads the address of a location in the code into a4, then clears d4, then copies the memory at an offset from a5 to d4, then shifts d4 left by 1, then copies an indexed entry from a4 to the memory at an offset from a4.
- `frag_move_andi_asr_movea_ext_nop_rts`: Short code fragment that copies the memory at an offset from a5 to d4, then masks d4 with 65472, then shifts d4 right by 4, then copies an address to a4, then copies an indexed entry from a4 to d4, then sign-extends d4, then pauses for one no-operation step, then returns.
- `frag_asr_nop_add_asl`: Short code fragment that shifts d4 right by 5, then shifts d4 right by 4, then shifts d4 right by 3, then shifts d4 right by 2, then shifts d4 right by 1, then pauses for one no-operation step, then adds d4 to d4, then shifts d4 left by 2.
- `frag_move_cmp_ble_rts_bge`: Short code fragment that copies the memory at an offset from a5 to d5, then compares d5 with an address, then branches if the comparison was less or equal, then copies an address to the memory at an offset from a5, then returns, then compares d5 with an address, then branches if the comparison was greater or equal, then copies an address to the memory at an offset from a5, then returns.
- `clamp_position_and_update_display_list`: Clamps the longword at offset 36 of the structure in a5 between two bounds, returning early if already within range.
- `clamp_index_to_range_bounds`: Compares the index in d1 against the lower bound at offset 166 of the structure in a5; if below, it sets the new value to that bound plus one.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `compute_interpolated_difference`: Computes a scaled product using values from registers d3, d2 and pointers a3/a4 with an index derived from d1, then compares the result against a threshold in a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_fixed_point_displacement`: Computes a fixed-point displacement by multiplying a 16-bit value from a register by a signed scale factor from a table pointed to by a3, adds the result to an accumulator in d3, and subtracts a reference position in a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_sprite_scale_offset`: Computes a scaled position by multiplying a value from a table indexed by an offset register through a fixed-point factor from a pointer, then compares it against a reference value and stores the difference as a 16-bit result at a negative offset from a base pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_fixed_point_displacement`: Computes a fixed-point displacement by multiplying a 16-bit value from a register by a signed scale factor from a table pointed to by a3, adds the result to an accumulator in d3, and subtracts a reference position in a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_sprite_scale_offset`: Computes a scaled position by multiplying a value from a table indexed by an offset register through a fixed-point factor from a pointer, then compares it against a reference value and stores the difference as a 16-bit result at a negative offset from a base pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_gear_change_state`: Computes a scaled value via fixed-point multiplication using a table entry, compares it against a threshold stored at offset -8198 from a base pointer in a4, and on mismatch stores a new state value and delta while branching to another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_clip_and_sort`: Computes a 16-bit fixed-point horizontal position by multiplying two values and scaling, compares it against a stored threshold, and updates a pair of offset variables in a structure pointed to by a4.
- `frag_bra_115`: Short code fragment that jumps to another point in the code.
- `compute_track_segment_offset`: Computes a track segment offset by combining a base value with a scaled table entry, compares it against a reference position stored via an unaffiliated register, and stores the difference into a field at a negative offset from the structure pointer in a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unreached_small_data_routine`: A small unreached routine of 22 instructions located near the end of a runtime segment.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_track_segment_geometry`: Computes a position along a track using fixed-point arithmetic with lookup tables, then writes segment geometry data (positions, offsets, and a constant of 8192) into a buffer pointed to by a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `interpolate_and_store_differences`: Computes a fixed-point linear interpolation between two 16-bit values over a step count, storing each interpolated result into a table pointed to by a0 while writing the difference from a target value into a structure field at offset -7942 of the base in a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_and_dispatch`: Updates a counter in a global variable and dispatches to another routine based on a conditional branch.
- `branch_to_offset_7`: Performs a short relative branch to a specific offset.
- `decrement_and_loop_counter`: Decrements a 16-bit value at an offset from a pointer in a4 and branches if the result is less than or equal to zero; otherwise, it increments a 16-bit value in a3, decrements a loop counter in d2, and branches back to the start of the routine if the counter is not zero.
- `branch_to_middle_of_routine_9`: Performs a short branch into the middle of another routine.
- `transform_and_validate_data_blocks_3`: Iterates through a series of 16-bit words, performing a calculation involving multiplication, bit shifting, and subtraction for each element, then updates a value in a structure and calls a jump table via an indirect jump.
- `branch_to_middle_of_routine_10`: Performs a short branch to an instruction located within another routine.
- `process_scaled_data_block`: Iterates through a list of 16-bit words, performing a fixed-point multiplication and scaling operation on each element before comparing the result to a threshold.
- `branch_to_offset_2`: Performs a relative branch to a specific offset.
- `interpolate_and_rescale_table_entry`: Performs linear interpolation between two values in a table using a fractional index, then scales the result and calls rescale_and_interpolate_data.
- `frag_move_mulu_swap_neg_subq_sub_dbra_a`: Short code fragment that copies d7 to d6, then multiplies d6 by the memory at an offset from a3 (unsigned), then swaps the halves of d6, then swaps the halves of d7, then negates d7, then subtracts 1 from d7, then subtracts the memory at an offset from a3 from d6, then loops back while counting down d7, then adds a location in the code to d6, then jumps to another point in the code.
- `frag_sub_add_bra`: Short code fragment that subtracts the memory at an offset from a3 from d6, then adds a location in the code to d6, then jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `interpolate_table_data`: Calculates a value by performing a weighted average between two entries in a table using a scale factor, then calls rescale_and_interpolate_data.
- `scale_and_subtract_data`: Multiplies a 16-bit value from a table by a value in a register, performs a series of swaps and subtractions, and executes a loop that decrements a counter until it reaches zero before calling rescale_and_interpolate_data.
- `frag_sub_add_bra_2`: Short code fragment that subtracts the memory at an offset from a3 from d6, then adds a location in the code to d6, then jumps to another point in the code.
- `branch_to_offset_3`: Performs a short branch to a relative address within another routine.
- `interpolate_rescaled_values`: Calculates a rescaled value using a scale factor and an offset, then enters a loop that performs linear interpolation between source values to populate a destination buffer.
- `rescale_and_interpolate_data`: Performs a loop to rescale a series of 16-bit words by calculating a scale factor using division and then interpolates values into a destination buffer using a combination of arithmetic operations and a call to another routine.
- `transform_and_validate_data_blocks`: Performs a loop to transform a series of 16-bit words by adding values from two different offsets and subtracting a third, then compares these values against a table to set a bitmask in a global variable before returning.
- `frag_move_movem_jmp_andi_or`: Short code fragment that copies a location in the code to the memory at a0 (advancing a0), then saves registers on the stack, then copies a location in the code to d5, then jumps to another point in the code, then copies the memory at a0 to d2, then masks d2 with 12, then merges a location in the code into d2, then jumps to another point in the code.
- `branch_to_table_processing`: Performs a short branch to a location within the process_dynamic_table routine.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `branch_to_offset_8`: Performs a short relative branch to a location within another routine.
- `branch_to_process_dynamic_table`: Performs a short branch to the middle of the process_dynamic_table routine.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `jump_to_update_dynamic_table_and_trans`: Jump stub: passes control straight on to update_dynamic_table_and_transform_data.
- `jump_to_calculate_scaled_index_and_upd`: Jump stub: passes control straight on to calculate_scaled_index_and_update_table.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `branch_to_offset_10`: Performs a relative branch to an offset.
- `branch_to_offset_alt`: Performs a relative branch to a different offset.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `branch_to_offset_9`: Performs a short branch to an instruction at a fixed offset.
- `update_dynamic_table_and_transform_data`: Updates a table of structures by managing a global pointer and adjusting various offsets, then enters a loop that transforms a series of 16-bit words by performing arithmetic involving two different offsets and a third value, and finally calls transform_and_validate_data_blocks, clamp_and_store_index, process_dynamic_table, dispatch_indirect_jump_table, clear_d0_register_2, and execute_quadrupled_jump.
- `calculate_and_store_scaled_index`: Performs a signed comparison and a scaled division using a constant, then checks the result against two thresholds before storing the value.
- `calculate_scaled_table_index`: Performs a signed comparison and a scaled division using a constant, then checks the result against two thresholds before storing the value into a structure at a negative offset from a pointer and calling process_dynamic_table.
- `dispatch_indexed_table_data`: Calculates a scaled index using multiplication and bit shifting, updates a structure with values from a table, and calls routines to clamp an index, perform an indirect jump, and validate data blocks.
- `clamp_and_store_index`: Calculates an index by shifting and adding a constant to a value in d4, clamps the result to a maximum of 32767, stores it in a global variable, and then either clears or sets a 16-bit value at a global variable location based on a comparison.
- `process_dynamic_table`: Calculates a clamped index, manages a table of structures by updating a global pointer and various offsets, performs arithmetic involving multiplication and division, and eventually copies a sequence of words from a table to a destination via a pointer in a1.
- `update_dynamic_table_structure`: Calculates a scaled index using bit shifts and subtraction, then copies a four-word data block from a source table into a destination structure.
- `update_scaled_index_and_dispatch`: Calculates a scaled index by shifting a value based on a byte read from a global variable, updates a structure with this value, and then calls execute_quadrupled_jump and sum_table_offsets before branching to another routine.
- `execute_jump_table_2`: Masks bits 2 and 3 of a word from a pointer in a0, combines the result with a constant, and performs an indirect jump to an address in a jump table.
- `update_dynamic_table_entry`: Compares values from a table against a global variable and updates several global 16-bit and 8-bit values based on the comparison results.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `frag_bra_46`: Short code fragment that jumps to another point in the code.
- `frag_bra_47`: Short code fragment that jumps to another point in the code.
- `update_table_entry_and_dispatch`: Calculates a bit-shifted index to access a table, copies four 16-bit words from that table into a destination structure, and then performs an indirect jump based on a value retrieved from the table.
- `frag_asr_add_cmp_ble_move_bge_rts`: Short code fragment that shifts d4 right by d7, then adds a location in the code to d4, then compares d4 with 32767, then branches if the comparison was less or equal, then copies 32767 to d4, then copies d4 to a fixed memory address, then compares d4 with a location in the code, then branches if the comparison was greater or equal, then copies 4 to a fixed memory address, then returns.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `update_table_entry_and_dispatch_3`: Calculates a scaled index using a value from a table, updates a structure with four 16-bit words from a source buffer, and performs an indirect jump via a jump table.
- `fetch_and_copy_table_data`: Calculates a scaled index using a multiplication and bit shift, then copies four 16-bit words from a table into a structure at a location determined by a byte read from a0.
- `update_sprite_attribute_table_5`: Calculates a scaled index using a multiplication and bit shift, then fetches a byte from a source buffer to use as an index into a table.
- `update_table_entry_and_dispatch_4`: Calculates a scaled index using a value from a table, updates a structure with four 16-bit words from a memory location, and performs an indirect jump through a table based on a calculated offset.
- `update_table_entry_and_dispatch_2`: Calculates a bit-shifted index based on a value in a global variable, copies four 16-bit words from a table into a structure at a calculated offset, and performs an indirect jump to a routine selected from a jump table.
- `calculate_scaled_index_and_initialize`: Calculates a scaled index by shifting a value based on a subtracted byte, stores the result in a global pointer, and initializes a structure with a cleared 16-bit value, a value of 7, and a constant of 32767 before branching to another routine.
- `process_dynamic_table_entries`: Calculates a scaled index using multiplication and bit shifting, then updates a structure with values from a table and calls interpolate_rescaled_values, update_dynamic_table_and_dispatch, frag_move_add_jmp, and sum_table_offsets_2.
- `calculate_and_multiply`: Subtracts a constant from d4, adds d7 to d4, clears d2, loads a byte into d2 from a table, calls another routine, and then multiplies d7 by d6 before branching to a specific offset.
- `update_structure_and_jump`: Calculates a value using multiplication and bit shifting, stores a 16-bit result at offset 2 of a structure in a5 and a byte at offset 4 of the same structure, then performs an indirect jump using a pointer from a2.
- `calculate_scaled_offset_and_update_table`: Calculates a signed value by multiplying two 16-bit numbers, scales the result, and adds it to a value stored at offset 6 of a structure in a5.
- `interpolate_table_value_and_loop`: Calculates a scaled index using multiplication and bit shifting, updates a 16-bit value in a structure via a table lookup, and then enters a loop that performs arithmetic on a global variable and executes an indirect jump through a table.
- `dispatch_indirect_jump_table`: Compares a value in a register with a threshold, then performs an indirect jump through a table.
- `frag_move_bra_2`: Short code fragment that copies the memory just below a0 (moving a0 down) to the memory at a0 (advancing a0), then jumps to another point in the code.
- `branch_to_data_transformation`: Performs a short branch into another routine to initiate the transformation and validation of data blocks.
- `branch_to_offset`: Performs a short branch to a specific offset.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `execute_scaled_jump`: Doubles the value in register d2 twice and performs an indirect jump using the resulting value as an offset from the program counter and the value in d7.
- `branch_to_scaled_calculation`: Branches to another routine that calculates a scaled value.
- `frag_bra_48`: Short code fragment that jumps to another point in the code.
- `frag_bra_49`: Short code fragment that jumps to another point in the code.
- `frag_bra_50`: Short code fragment that jumps to another point in the code.
- `frag_bra_51`: Short code fragment that jumps to another point in the code.
- `branch_to_scaled_calculation_offset`: Branches to an offset within another routine that calculates a scaled value.
- `branch_to_alternative_scaled_calculation`: Branches to another routine that calculates an alternative scaled value.
- `frag_bra_52`: Short code fragment that jumps to another point in the code.
- `calculate_scaled_value_2`: Calculates a value by shifting d4, loading a word from a table using a4 and d4, performing arithmetic with a multiplication and shifts, and returns.
- `frag_asl_move_asr_rts`: Short code fragment that shifts d4 left by 2, then copies an indexed entry from a4 to d7, then shifts d7 right by 4, then returns.
- `frag_andi_sub_add_muls_asr_rts`: Short code fragment that masks d4 with 65534, then subtracts d4 from d7, then adds d4 to d4, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 1, then adds an indexed entry from a4 to d7, then shifts d7 right by 3, then returns.
- `frag_andi_sub_muls_asr_add_rts`: Short code fragment that masks d4 with 65532, then subtracts d4 from d7, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 2, then adds an indexed entry from a4 to d7, then shifts d7 right by 2, then returns.
- `calculate_scaled_value_alt`: Calculates a value by masking d4, performing arithmetic with a multiplication and shifts, and returns.
- `frag_andi_sub_asr_muls_add_asl_rts`: Short code fragment that masks d4 with 65472, then subtracts d4 from d7, then shifts d4 right by 4, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 6, then adds an indexed entry from a4 to d7, then shifts d7 left by 2, then returns.
- `execute_quadrupled_jump`: Copies register d2 to d4, doubles d4 twice, and performs an indirect jump using the resulting value as an offset from the program counter.
- `branch_to_index_processing`: Branches to another routine that processes an index.
- `frag_bra_53`: Short code fragment that jumps to another point in the code.
- `frag_bra_54`: Short code fragment that jumps to another point in the code.
- `frag_bra_55`: Short code fragment that jumps to another point in the code.
- `frag_bra_56`: Short code fragment that jumps to another point in the code.
- `branch_to_index_processing_offset`: Branches to an offset within another routine that processes an index.
- `branch_to_final_scaled_calculation`: Branches to another routine that calculates a final scaled value.
- `frag_bra_57`: Short code fragment that jumps to another point in the code.
- `process_d1_index`: Performs two different arithmetic sequences using d1 and a4 to modify d7 through shifts, multiplications, and additions before returning.
- `frag_move_asl_asr_rts`: Short code fragment that copies d1 to d4, then shifts d4 left by 2, then copies an indexed entry from a4 to d7, then shifts d7 right by 4, then returns.
- `frag_move_andi_sub_add_muls_asr_rts`: Short code fragment that copies d1 to d4, then copies d1 to d7, then masks d4 with 65534, then subtracts d4 from d7, then adds d4 to d4, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 1, then adds an indexed entry from a4 to d7, then shifts d7 right by 3, then returns.
- `frag_move_andi_sub_muls_asr_add_rts`: Short code fragment that copies d1 to d4, then copies d1 to d7, then masks d4 with 65532, then subtracts d4 from d7, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 2, then adds an indexed entry from a4 to d7, then shifts d7 right by 2, then returns.
- `calculate_scaled_value_final`: Calculates a value by masking d1, performing arithmetic with a multiplication and shifts, and returns.
- `frag_move_andi_sub_asr_muls_add_asl_rts`: Short code fragment that copies d1 to d4, then copies d1 to d7, then masks d4 with 65472, then subtracts d4 from d7, then shifts d4 right by 4, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 6, then adds an indexed entry from a4 to d7, then shifts d7 left by 2, then returns.
- `jump_via_table`: Doubles d2 twice and then performs an indirect jump to an address calculated from a constant and d2.
- `frag_bra_58`: Short code fragment that jumps to another point in the code.
- `frag_bra_59`: Short code fragment that jumps to another point in the code.
- `frag_bra_60`: Short code fragment that jumps to another point in the code.
- `frag_bra_61`: Short code fragment that jumps to another point in the code.
- `frag_bra_62`: Short code fragment that jumps to another point in the code.
- `frag_bra_63`: Short code fragment that jumps to another point in the code.
- `frag_bra_64`: Short code fragment that jumps to another point in the code.
- `frag_bra_65`: Short code fragment that jumps to another point in the code.
- `frag_asl_move_asr_ext_rts`: Short code fragment that shifts d4 left by 3, then copies an indexed entry from a4 to d7, then shifts d7 right by 5, then sign-extends d7, then returns.
- `frag_asl_move_asr_ext_rts_2`: Short code fragment that shifts d4 left by 2, then copies an indexed entry from a4 to d7, then shifts d7 right by 4, then sign-extends d7, then returns.
- `frag_andi_sub_add_muls_asr_ext_rts`: Short code fragment that masks d4 with 65534, then subtracts d4 from d7, then adds d4 to d4, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 1, then adds an indexed entry from a4 to d7, then shifts d7 right by 3, then sign-extends d7, then returns.
- `frag_andi_sub_muls_asr_add_ext_rts`: Short code fragment that masks d4 with 65532, then subtracts d4 from d7, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 2, then adds an indexed entry from a4 to d7, then shifts d7 right by 2, then sign-extends d7, then returns.
- `frag_andi_sub_asr_muls_add_ext_rts`: Short code fragment that masks d4 with 65528, then subtracts d4 from d7, then shifts d4 right by 1, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 3, then adds an indexed entry from a4 to d7, then shifts d7 right by 1, then sign-extends d7, then returns.
- `frag_andi_sub_asr_muls_add_ext_rts_2`: Short code fragment that masks d4 with 65520, then subtracts d4 from d7, then shifts d4 right by 2, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 4, then adds an indexed entry from a4 to d7, then sign-extends d7, then returns.
- `frag_andi_sub_asr_muls_add_ext_rts_3`: Short code fragment that masks d4 with 65504, then subtracts d4 from d7, then shifts d4 right by 3, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 5, then adds an indexed entry from a4 to d7, then sign-extends d7, then adds d7 to d7, then returns.
- `frag_andi_sub_asr_muls_add_ext_asl_rts`: Short code fragment that masks d4 with 65472, then subtracts d4 from d7, then shifts d4 right by 4, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 6, then adds an indexed entry from a4 to d7, then sign-extends d7, then shifts d7 left by 2, then returns.
- `frag_move_add_jmp`: Short code fragment that copies d2 to d4, then adds d4 to d4 (2 times in a row), then jumps to another point in the code.
- `frag_bra_66`: Short code fragment that jumps to another point in the code.
- `frag_bra_67`: Short code fragment that jumps to another point in the code.
- `frag_bra_68`: Short code fragment that jumps to another point in the code.
- `frag_bra_69`: Short code fragment that jumps to another point in the code.
- `frag_bra_70`: Short code fragment that jumps to another point in the code.
- `frag_bra_71`: Short code fragment that jumps to another point in the code.
- `frag_bra_72`: Short code fragment that jumps to another point in the code.
- `frag_bra_73`: Short code fragment that jumps to another point in the code.
- `frag_move_asl_asr_ext_rts`: Short code fragment that copies d5 to d4, then shifts d4 left by 3, then copies an indexed entry from a4 to d7, then shifts d7 right by 5, then sign-extends d7, then returns.
- `frag_move_asl_asr_ext_rts_2`: Short code fragment that copies d5 to d4, then shifts d4 left by 2, then copies an indexed entry from a4 to d7, then shifts d7 right by 4, then sign-extends d7, then returns.
- `calculate_extended_value`: Copies d5 to d4 and d7, masks d4 with 65534, subtracts the result from d7, adds d4 to itself, multiplies d7 by a 16-bit value at offset 2 of a table indexed by d4, shifts d7 right by 1, adds a 16-bit value from offset 0 of the table, shifts d7 right by 3, and extends d7 to a 32-bit value.
- `frag_move_andi_sub_muls_asr_add_ext_rts`: Short code fragment that copies d5 to d4, then copies d5 to d7, then masks d4 with 65532, then subtracts d4 from d7, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 2, then adds an indexed entry from a4 to d7, then shifts d7 right by 2, then sign-extends d7, then returns.
- `calculate_shifted_value`: Copies d5 to d4 and d7, masks d4 with 248, subtracts the result from d7, shifts d4 right by 1, multiplies d7 by a 16-bit value at offset 2 of a table indexed by d4, shifts d7 right by 3, adds a 16-bit value from offset 0 of the table, shifts d7 right by 1, and extends d7 to a 32-bit value.
- `frag_move_andi_sub_asr_muls_add_ext_rts`: Short code fragment that copies d5 to d4, then copies d5 to d7, then masks d4 with 65520, then subtracts d4 from d7, then shifts d4 right by 2, then multiplies d7 by an indexed entry from a4 (signed), then shifts d7 right by 4, then adds an indexed entry from a4 to d7, then sign-extends d7, then returns.
- `calculate_large_shifted_value`: Copies d5 to d4 and d7, masks d4 with 224, subtracts the result from d7, shifts d4 right by 3, multiplies d7 by a 16-bit value at offset 2 of a table indexed by d4, shifts d7 right by 5, adds a 16-bit value from offset 0 of the table, extends d7 to a 32-bit value, and doubles it.
- `calculate_left_shifted_value`: Copies d5 to d4 and d7, masks d4 with 192, subtracts the result from d7, shifts d4 right by 4, multiplies d7 by a 16-bit value at offset 2 of a table indexed by d4, shifts d7 right by 6, adds a 16-bit value from offset 0 of the table, extends d7 to a 32-bit value, and shifts it left by 2.
- `sum_table_offsets_2`: Loads a pointer into a2 using d4 and a4, sums nine 16-bit values from various offsets of the structure in a2, subtracts six 16-bit values from various negative offsets of the structure in a2, and shifts the result right by 3.
- `sum_table_offsets`: Loads a pointer into a1 using a4 and d4, sums several 16-bit words at various offsets from that pointer, subtracts several other 16-bit words at different offsets, and returns the result shifted right by three.
- `clear_memory_buffer_blocks`: Compares a global value against eight and, if greater, sets a global variable to a constant value; otherwise, it calculates a loop count based on a memory range and clears blocks of memory using a loop that writes zeros to a series of offsets.
- `update_bitfield_via_table_conditional_2`: Calculates a bitmask based on a value in d1 and a constant, then conditionally pushes a word from d3 onto the stack and performs an indirect.
- `update_bitfield_via_table_conditional`: Calculates a bitmask based on a value in d1 and a constant, then conditionally pushes a word from d3 onto the stack and performs an indirect jump to a location determined by the calculated offset.
- `update_bitfield_via_table`: Pushes four longwords from d3 onto the stack, retrieves a 16-bit value from a table using a masked d1 index, and performs bitwise operations or conditional updates on a bitfield based on the relationship between d2 and d7.
- `store_argument_conditionally`: Saves registers to the stack, masks d1 with 15, doubles it, loads a word from a table at offset 32 of a structure in a6 using the new d1, and performs a bitwise AND between that word and the value at the pointer in a1 before branching to another routine or performing a jump to a relative offset.
- `push_and_jump_table`: Pushes nine longwords from d4 onto the stack, fetches a word from a table using a masked and shifted index from d1, and then performs an indirect jump based on a bit test of d6 and d7.
- `store_multiple_values`: Stores a 32-bit value from a register into nine consecutive memory locations pointed to by a pointer, decrementing the pointer each time.
- `push_and_loop_data`: Pushes ten longwords from d4 onto the stack, compares a value from a global variable with another, and then enters a loop that performs multiple stack operations based on a calculated count.
- `build_blitter_command_lists`: Calculates a count based on the difference between two global values, then populates a table with multiple command structures containing subroutine pointers, memory addresses, and bitmasks, and finally updates hardware registers for interrupts and display settings.
- `setup_blitter_full`: Sets several blitter hardware registers using values from a buffer in a0 and stores the resulting pointer into a global variable before returning from an interrupt.
- `setup_blitter_partial`: Sets the blitter address and size registers using values from a0 and stores the resulting pointer into a global variable before returning from an interrupt.
- `setup_blitter_subset`: Sets the blitter address, height, and size registers using values from a0 and stores the resulting pointer into a global variable before returning from an interrupt.
- `setup_blitter_extended`: Sets multiple blitter registers including address, mode, height, width, and size using values from a0 and stores the resulting pointer into a global variable before returning from an interrupt.
- `setup_blitter_minimal`: Sets the blitter address, mode, and size registers using values from a0 and stores the resulting pointer into a global variable before returning from an interrupt.
- `setup_blitter_complex`: Sets a wide range of blitter registers including mode, address, and various control parameters from a0 and stores the resulting pointer into a global variable before returning from an interrupt.
- `setup_blitter_area`: Sets the blitter address, mode, and several coordinate registers using values from a0 and stores the resulting pointer into a global variable before returning from an interrupt.
- `update_blt_registers`: Copies six values from a source list pointed to by a0 into the Blitter hardware registers and stores the next pointer in a global variable, then returns via an exception return.
- `set_interrupt_enable`: Stores a specific address in a global variable, sets bit 7 of the INTENA register, and returns via an exception return.
- `wait_for_dma_disable`: Writes a value to the DMACON register and waits for bit 6 of a status register to be cleared before returning.
- `check_dma_status`: Writes a value to the DMACON register and returns if a specific address is not equal to a global variable, otherwise it waits for bit 6 of a status register to clear and returns.
- `wait_for_dma_and_interrupt`: Writes a value to the DMACON register and waits for both a specific address to match a global variable and for bit 6 of a status register to be cleared before returning.
- `wait_for_dma_and_interrupt_alt`: Writes a value to the DMACON register and waits for a specific address to match a global variable and for bit 6 of a status register to be cleared before returning.
- `initialize_asset_data_structures`: Copies and expands multiple data blocks from a source pointer, then processes several sequences of color palette data using varying counts.
- `initialize_asset_data_structures_2`: Initializes asset data structures by copying and expanding data blocks, processing color palettes, and handling specific data segments based on counters and offsets read from a table.
- `copy_structured_data_blocks`: Depending on a value at an offset of a global variable, it performs nested loops to copy and manipulate word data from a source buffer into a destination table using bitwise OR and NOT operations.
- `process_color_palette_data`: Depending on a value at an offset of a global variable, it performs nested loops to calculate bitwise OR combinations of four words from a source buffer and writes them to a destination table at calculated offsets.
- `expand_data_structures`: Depending on a value at an offset of a global variable, it performs nested loops to copy words from a source buffer to a destination table while calculating a bitwise NOT of the ORed components.
- `update_memory_bits`: Sets bits in several memory locations using a value from d6 and its bitwise complement in d7, then clears d6 and returns.
- `update_graphics_scaling_and_buffers`: Calculates scaling factors and updates graphics buffer parameters by fetching values from a structure and calling update_graphics_buffer_parameters or update_graphics_buffer_parameters_2.
- `update_graphics_buffer_parameters`: Calculates a scaling factor based on a value in a structure and then performs four consecutive calls to another routine to update a parameter block in a6 with varying source and destination pointers, offsets, and constant values.
- `update_graphics_buffer_parameters_2`: Calculates a scaling factor and then performs four consecutive calls to another routine to update a structure with various memory addresses, scaling values, and constants based on a conditional check of a value at offset 20 of a structure.
- `update_blitter_graphics_buffers`: Calculates blitter parameters from a data structure to perform multiple area fills and bitwise operations on four distinct memory regions.
- `update_sprite_attribute_table_2_2`: Calculates an index using bitwise operations on registers, retrieves a pointer from a table, and performs a series of bitwise AND and OR operations to merge data from a source into a destination structure via a loop, then calls another routine.
- `update_sprite_attribute_table_2`: Iterates through a nested loop structure to update a destination table of 16-bit values using a source list of attributes.
- `copy_sprite_data_block`: Clamps a value in d0 by shifting it right and comparing it to 26, uses the result to select a pointer from a table, and copies sixteen 16-bit words from that pointer to a destination structure at an offset derived from a global variable.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (moveq, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `copy_byte_blocks`: Uses values from a global structure to select a source table and copies multiple bytes from that table to a destination calculated from two global pointers.
- `update_entity_attributes`: Calculates an index based on a value in d0, then performs a series of word-sized copies from two different tables into a structure located at a global variable offset.
- `update_sprite_attribute_tables_2`: Calculates an index into a table based on an input value, then performs two large series of block transfers to copy 16-bit words from two different source tables into a destination structure using interleaved offsets.
- `tiny_ori_ori_3`: Small routine of 2 instructions that merges 58 into d1, then merges 62 into d1.
- `set_register_constants`: Performs several bitwise OR operations on registers d1 and d3, loads two addresses into a0 and a1, and executes an eor instruction on the word at offset 2 of a1.
- `distribute_interleaved_data_blocks`: Copies multiple 16-bit words from a source buffer into several interleaved destination offsets within a table, then repeats the process using a second source buffer and a different destination base, finally toggling a bit in a global variable and updating two function pointers.
- `copy_data_blocks_2`: Copies multiple 16-bit words from a source buffer to a destination table using several offset-based memory transfers.
- `execute_three_subroutines`: Loads three different pairs of addresses and constants into registers and calls another routine three times before returning.
- `initialize_three_data_structures`: Calls another routine three times, each time passing a different pointer in a1, a specific offset in a3, and two constant values in d0 and d1.
- `update_interleaved_data`: Calls several routines to add a global pointer, copies four 16-bit words from one location to another using offsets of 0, 8000, 16000, and 24000, and then enters a loop that calls another routine to copy interleaved data.
- `empty_stub_2_2`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_global_pointers`: Calls another routine multiple times to add a global pointer, including conditional calls if the value at a specific global variable is not greater than 16.
- `add_global_pointer`: Adds the value at a global address to a register.
- `copy_nested_blocks`: Performs a nested loop to copy 16-bit words from a source to a destination, using specific offsets to distribute data across a large memory range.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (adda.l) and then falls through into the code that follows, with no return of its own.
- `copy_offset_blocks`: Performs a nested loop to copy 16-bit words from a source to a destination, specifically targeting fixed offsets of 4000, 8000, and 12000 words.
- `copy_structured_data_4`: Sets several bytes in d3, then enters a loop that copies four 16-bit words from a table to a destination calculated from a global variable and another global variable, using offsets of 0, 8000, 16000, and 24000.
- `clear_bits_in_planes`: Uses a value from a table to find a pointer, then checks two 16-bit words at an offset in a buffer; if they are non-negative and equal, it calls another routine with a swapped value.
- `clear_bit_in_planes`: Calculates a memory address based on input values and clears a specific bit in four 16-bit words at that location and its corresponding plane offsets.
- `process_bitplane_data_list`: Iterates through a list of 16-bit words in a structure, calling a routine to set bits in planes for each word if it is non-negative, and continues as long as consecutive 32-bit values are identical.
- `set_bits_in_planes`: Calculates a memory address and sets specific bits in four 16-bit words, using a combination of bitwise OR and NOT operations across plane offsets.
- `scan_bitplane_data`: Iterates through a sequence of words in a buffer, calling another routine if a word is non-negative, and continues the loop as long as consecutive 32-bit values are identical.
- `modify_bits_in_planes`: Calculates a memory address and modifies four 16-bit words by clearing one bit and setting others using bitwise AND, OR, and NOT operations.
- `format_decimal_buffer`: Divides a 16-bit value by various constants to extract digits and stores them as 16-bit words in a buffer starting with the value ten.
- `format_decimal_value`: Divides a 16-bit value by 100 and 10 to extract hundreds, tens, and units digits, storing them as 16-bit words in a buffer.
- `decompose_value_and_store`: Divides a 16-bit value by 60000 and, if the result is not zero, stores it in a buffer and continues.
- `decompose_large_value`: Performs multiple divisions on a 32-bit value to extract and store its constituent parts as a sequence of 16-bit words in a buffer.
- `decrement_and_call`: Loads a word from the address in a2 into d2, and if d2 is not zero, decrements the word at the address in a2 and calls another routine before returning.
- `increment_and_conditional_call`: Loads a word from the address in a2 into d2, increments the word at the address in a2 if d2 is not 27, and calls another routine if a calculated value from a global pointer is greater than the value at the address in a2.
- `compare_byte_values`: Tests d0 and branches if zero, otherwise it subtracts d0 from a byte loaded from a0 into d4, tests d1 and branches if zero, otherwise it subtracts d1 from a byte loaded from a1 into d6, and finally branches.
- `frag_move_movea_lea_bsr`: Short code fragment that copies d4 to d2, then copies a location in the code to a4, then loads the address of a location in the code into a3, then calls copy_interleaved_data_2.
- `frag_move_movea_lea_bsr_rts`: Short code fragment that copies d5 to d2, then copies a location in the code to a4, then loads the address of a location in the code into a3, then calls copy_interleaved_data_2, then returns.
- `frag_tst_beq_move_sub`: Short code fragment that tests d1, then branches if the last result was zero, then copies the memory at a1 to d7, then copies d7 to d6, then subtracts d1 from d6.
- `frag_move_movea_lea_bsr_2`: Short code fragment that copies d6 to d2, then copies a location in the code to a4, then loads the address of a location in the code into a3, then calls copy_interleaved_data_2.
- `frag_move_movea_lea_bsr_rts_2`: Short code fragment that copies d7 to d2, then copies a location in the code to a4, then loads the address of a location in the code into a3, then calls copy_interleaved_data_2, then returns.
- `frag_cmp_beq_bsr_rts`: Short code fragment that compares d7 with d4, then branches if the last result was zero, then compares d6 with d5, then branches if the last result was zero, then calls another routine (2 times in a row), then returns.
- `frag_cmp_bne_bsr_rts`: Short code fragment that compares d6 with d5, then branches if the last result was not zero, then calls another routine (2 times in a row), then returns.
- `frag_bsr_rts_6`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_bsr_rts_7`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_interleaved_data_2`: Calculates an address based on a byte in a register, adds a constant, and calls another routine twice using modified pointers.
- `call_routine_twice`: Saves registers to the stack, calculates an address using a table lookup based on a shifted value in d0, and calls another routine twice using two different addresses derived from that calculation.
- `copy_interleaved_data`: Copies 16-bit words from a source buffer to a destination buffer at various offsets, including negative offsets relative to the destination pointer, and adjusts the source pointer before returning.
- `frag_ori`: Short code fragment that merges 250 into d3, then merges 218 into d3, then merges 226 into d3, then merges 234 into d3, then merges 242 into d3.
- `set_d0_bits`: Performs a series of bitwise OR operations on register d0 using a sequence of specific byte constants.
- `update_bitmask_and_call`: Performs multiple bitwise OR operations on a register, checks a value at a pointer, and calls another routine if a condition is met.
- `call_stub`: Call stub: calls one other routine as a subroutine and returns to its own caller when that routine returns.
- `update_sprite_attribute_table_4`: Calculates an index based on input values and updates a table of sprite attributes by copying bytes from a source structure to specific offsets.
- `build_bitmask_and_copy_data`: Constructs a bitmask in a register by performing bitwise OR operations with a series of constants, then calls a routine to obtain a destination pointer and copies sixteen words from a data table to that destination.
- `decompress_and_copy_data`: Calls a decompression routine, then if the result is not zero, copies 16 words from a table at offset 11184 of a global pointer to a destination buffer, and finally calls another routine with several parameters.
- `copy_and_interleave_words`: Copies 16-bit words from a source to four destination pointers with increasing offsets, then copies 32-bit words from a source to a destination pointer in a loop.
- `copy_table_entries`: Copies 8000 32-bit words from one table entry to another, where the source and destination are selected by XORing a value with 4 and using the result as an index into a table.
- `clear_long_buffer`: Zeroes 8000 consecutive 32-bit words starting at the address held in a shared pointer.
- `dispatch_then_spin`: Pushes values onto the stack, calls a subroutine, and then calls another routine if a comparison with a global variable fails.
- `toggle_index_and_load_global`: Flips bit two of a stored word, then loads a shared global from a table entry at an offset given by that word.
- `initialize_data_buffers`: Loads a pointer from a global variable, offsets it, and performs a series of nested loops that call other routines to fill or initialize various memory buffers based on specific counts.
- `fill_buffer_with_ones`: Fills 36 consecutive 16-bit words at a destination pointer and the word at offset 8000 from that pointer with 65535 in a loop.
- `fill_buffer_with_ones_and_zero`: Fills 36 consecutive 16-bit words at a destination pointer with 65535, but sets the word at offset 8000 to zero.
- `initialize_buffer_with_high_values`: In a loop of 8 iterations, sets a 16-bit word and a word at offset 8000 to 32768, clears four subsequent 16-bit words, and then sets the final two words to 1.
- `initialize_buffer_with_mixed_values`: In a loop of 8 iterations, sets a 16-bit word to 32768, sets a word at offset 8000 to zero, clears four subsequent 16-bit words, and then sets the final two words to 1 and 0 respectively.
- `search_linked_list`: Iterates through a table of 8-byte structures, clearing a byte at offset 1 if specific bit patterns are met, and updates a 16-bit pointer at offset 6 to the next matching entry.
- `update_timer_and_state_2`: Iterates through a table to find entries matching a value in a structure, then updates various fields in that structure, including timer offsets and status bits, and calls another routine.
- `process_list_elements`: Iterates through a table of 8-byte structures and calls a routine via a pointer if the byte at offset 1 of the current structure has its lowest two bits set to 2.
- `update_lap_timing_logic`: Calls two subroutines, then checks status bits in a structure to determine a timing constant.
- `update_structure_values`: Performs complex arithmetic and conditional logic on various fields of a structure pointed to by a1, including bitwise operations, divisions, and multiplications to update several offsets.
- `update_lap_timing_data`: Subtracts a value from two fields in a structure and, if the result is non-positive, iterates through a linked list to find the next valid entry.
- `update_timer_and_state`: Loops through a list until a bit is set, calculates a difference between a value in a structure and a global, updates a field in a1, and copies a value from a table into a structure.
- `modify_list_and_state`: Updates a 32-bit value in a structure, performs a search through a table to find a specific entry, and modifies a byte at offset 58 of the structure in a1.
- `frag_bsr_move_moveq_bra`: Short code fragment that calls copy_structured_data_2, then copies 7 to d0, then copies 590 to a fixed memory address, then copies 80 to a fixed memory address, then copies 960 to a fixed memory address, then copies 3 to a fixed memory address, then copies 640 to a fixed memory address, then loads 1 into d7, then jumps to another point in the code.
- `copy_structured_data_2`: Updates several global variables, then performs a series of nested loops to copy blocks of 19 words from a source buffer to a destination buffer, with the source pointer advancing by 2560 or 160 bytes depending on a condition.
- `process_data_blocks`: Executes a loop eight times, calling another routine multiple times with varying pointer offsets derived from the value in a0.
- `convert_data_to_bitmask`: Uses nested loops to iterate through a source table, performs a swap and bitwise operations on the data, and stores the resulting bitmask into a destination table.
- `write_parameter_table`: Reads a word from a global variable and enters a loop that runs for that many iterations, writing either the value 638 or 590 and a zero to a table in memory.
- `update_sprite_table_and_queue_blitter`: Updates a structure in a table by adjusting a pointer and a counter through arithmetic operations and loops, then populates a list of commands for a blitter routine with various parameters and offsets.
- `calculate_and_execute_blitter_fills`: Calculates a destination address and dimensions from a data structure, then performs a series of blitter operations using DMA to fill specific memory areas.
- `tiny_lsl_adda`: Small routine of 2 instructions that shifts d5 left by 5, then adds d5 to a5.
- `configure_blitter_area_and_dma`: Calculates source and destination parameters for a blitter operation based on values from a structure, then configures the blitter registers and enables DMA. It performs a loop to find a bit position in a value derived from a table and calls another routine to calculate a specific offset before updating the blitter control and address registers.
- `calculate_and_execute_blitter_fills_2`: Calculates destination memory addresses and dimensions based on values from a structure, then performs a series of blitter operations to fill or clear areas in memory.
- `copy_structured_data`: Uses a nested loop to copy words from a source table to a destination structure based on values retrieved from a global pointer and a secondary table.
- `apply_bitmask_to_buffer_3`: Calculates a source address and bit-shift amount from a table, then performs a loop that copies 16-bit words from a source buffer to a destination buffer while applying a bitwise mask derived from another table.
- `update_bitmask_buffers`: Reads a structure via a pointer in a5 to determine a base address and a bit-shift amount, then iterates through a series of data buffers to perform bitwise OR operations on 16-bit values based on calculated bitmask offsets.
- `update_blitter_area_parameters_2`: Reads three sets of data from a table using indices provided in a list, performs bitwise shifts and rotations to pack these values into five 16-bit integers, and writes these integers into a structure in memory at specific offsets.
- `update_blitter_area_parameters`: Iterates through a series of offsets in a structure to calculate memory addresses and calls configure_blitter_area_and_dma multiple times to write specific constant values and data from the structure into a destination buffer.
- `update_bitmask_buffers_2`: Iterates through several data buffers by calculating offsets from a base address in a5 using a word from a0 and a value from a global variable, then calls another routine to move data from the stack into those buffers.
- `update_bitmask_buffers_3`: If a word at the pointer in a0 is not 10, it calculates an offset using a5 and a value from a0, then writes two longwords to a table at an offset determined by a global pointer; it then calls update_bitmask_buffers.
- `write_inverted_values_2`: Updates a global variable, then iterates through a list to extract bit-shifted values from a table pointed to by a5 and writes their bitwise NOT to a destination table pointed to by a3.
- `write_inverted_values`: Writes the bitwise NOT of d0, d1, d2, d3, and d4 to specific offsets in a table, while also writing the original values to corresponding offsets.
- `check_relocation_status_and_offset`: Compares a 16-bit value in a global variable to zero and, if not negative, calculates an offset by adding 1040 to a pointer retrieved from a global variable before branching to another routine.
- `process_hunk_relocations`: Loops six times to copy data from a structure into a target memory area, then iterates through a list of relocation entries to update memory addresses by calling another routine.
- `update_global_index`: Copies a longword from one memory location to another, modifies a global word by XORing it with 8, and compares a word from a pointer in a0 with a value at a calculated address before potentially incrementing the pointer in a0.
- `process_inverted_data`: Reads two values from a table using an index derived from a pointer in a5, performs bitwise shifts and logical OR operations on bytes and words, and calls write_inverted_values.
- `process_inverted_values`: Performs two separate sequences of reading values from a table based on a5 and a0, performing various bitwise shifts and logical OR operations to combine them into d0 through d4, and then calls write_inverted_values twice with different offsets into a destination pointed to by a global pointer.
- `process_table_data_2`: Updates a global word using a value from a0, and if that value is not 10, it calculates an address using a pointer in a5 and a shifted version of the value, performs several arithmetic operations and swaps on words retrieved from that address, and calls another routine.
- `process_bitmask_table`: Performs multiple sequences of reading values from a table, applying bitwise shifts and logical OR operations to combine word and byte data, and calls write_inverted_values.
- `process_bitmask_data`: Calculates combined bitwise values from a table using shifts and OR operations across two different sets of data, then calls write_inverted_values twice with different offsets into a destination pointed to by a global pointer.
- `update_blitter_command_list`: Calculates a destination address based on a scaled offset and a base pointer, then writes a command length and a source address to a structure.
- `configure_blitter_parameters`: Calculates an offset using a5 and d5, then writes two words to a table at an offset from a global pointer; it modifies these words based on the value of d6 before calling configure_blitter_area_and_dma.
- `update_state_via_calls`: Performs a series of conditional checks on a word at a pointer, then calls another routine multiple times while toggling a bit in a global variable and updating a global pointer.
- `update_structure_fields_3`: Moves a word from a structure pointed to by a5 into d0, saves a5 and d0 on the stack, and checks a value at a constant address.
- `set_global_constants`: Sets four consecutive longwords at a specific memory location to all ones.
- `jump_to_update_animation_data`: Jump stub: passes control straight on to update_animation_data.
- `clear_animation_state`: Negates a byte from a structure, and if a comparison passes, clears two words at a fixed address in a table.
- `update_animation_data`: Calculates a value based on a byte from a structure, updates several words in a table at a fixed address, and calls another routine before jumping to a location determined by a table lookup.
- `update_hardware_register`: Writes a 16-bit value from d1 to a memory location, adds that value to a 16-bit value in d4 and stores the result at an offset of 2 from the same location, masks and shifts a byte from a global variable into d6, calls another routine, and then writes a byte to a different global variable before returning.
- `update_fragment_motion_state_2`: Updates fragment motion fields by subtracting a value at offset 0 of the structure in a3 from the value at offset 2, storing the result back.
- `frag_bsr_move_bra`: Short code fragment that calls decrement_and_store_values, then copies 1 to d7, then calls jump_to_indirect_address, then jumps to another point in the code.
- `frag_bsr_move_movea_adda_subq_bge_bra`: Short code fragment that calls decrement_and_store_values, then copies the memory at a4 to d7, then copies a location in the code to a0, then adds the memory at an offset from a4 to a0, then subtracts 1 from the memory at an offset from a4, then branches if the comparison was greater or equal, then subtracts 1 from d7, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra_2`: Short code fragment that calls decrement_and_store_values, then copies 1 to d7, then calls another routine, then jumps to another point in the code.
- `decrement_count_and_call_handler`: Calls another routine, then reads a word from the address in a4 into d7 and adds an offset from a4 to a0.
- `frag_bsr_move_bra_3`: Short code fragment that calls decrement_and_store_values, then copies 1 to d7, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_subq_movea_adda_bra`: Short code fragment that calls decrement_and_store_values, then copies the memory at a4 to d7, then subtracts 1 from d7, then copies a location in the code to a0, then adds the memory at an offset from a4 to a0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra_4`: Short code fragment that calls decrement_and_store_values, then copies 1 to d7, then calls another routine, then jumps to another point in the code.
- `frag_bsr_lea_move_add_movea_adda_bra`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then copies d3 to d7, then copies d7 to d0, then adds d0 to d0, then copies an indexed entry from a0 to d0, then copies a location in the code to a0, then adds d0 to a0, then calls another routine, then jumps to another point in the code.
- `process_sprite_layer_dispatch`: Dispatches an initial indirect jump using a scaled index into a table, then stores values at offsets 8 and 10 of the structure in a4 and computes a row offset from fields at a3 by splitting a word into a low nibble and a high portion shifted right by 3.
- `frag_move_add_sub_bra`: Short code fragment that copies the memory at a3 to d0, then copies the memory at an offset from a3 to d7, then adds d0 to d7, then copies d7 to the memory at an offset from a3, then copies d7 to the memory at an offset from a5, then subtracts d7 from d6, then copies d6 to the memory at an offset from a3, then jumps to another point in the code.
- `update_fragment_motion_state`: Updates fragment motion fields by subtracting a value at offset 0 of the structure in a3 from the value at offset 2, storing the result back to offset 2 and to offset 6 of the structure in a5, then adjusts a counter at offset negative 10 of a3.
- `dispatch_sprite_and_update_counters`: Scales an index in d0 by four, looks up a handler address from a global table via a0, and calls the indirect jump dispatcher.
- `process_sprite_data_and_dispatch`: Scales an index by 4 in d0 to address into a table via a0 and calls an indirect jump handler.
- `frag_bra_116`: Short code fragment that jumps to another point in the code.
- `jump_to_empty_stub_2`: Jump stub: passes control straight on to empty_stub_2.
- `configure_display_and_mask_bitplanes`: Writes control words to offsets 150, 64, 88, 102, and 84 of the structure in a6 to set up display parameters, then applies AND masks from d4 and d7 to hardware registers pointed to by a1 and a2 (or OR masks from d5 and d0 depending on bit 6 of offset 2).
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra_117`: Short code fragment that jumps to another point in the code.
- `frag_bra_118`: Short code fragment that jumps to another point in the code.
- `frag_bra_119`: Short code fragment that jumps to another point in the code.
- `mask_and_set_bitplane_rows`: Loops over rows pointed to by a1, ANDing each row at offset 0 with d4, ORing rows at offsets 8000 and 16000 with d5, and ANDing the row at offset 24000 with d4.
- `mask_set_bitplane_rows_and_dispatch`: ANDs the word at offset 0 pointed to by a1 with d4, then ORs words at offsets 1f40, 3e80, and 5dc0 with d5.
- `frag_bra_120`: Short code fragment that jumps to another point in the code.
- `frag_bra_121`: Short code fragment that jumps to another point in the code.
- `frag_bra_122`: Short code fragment that jumps to another point in the code.
- `frag_and_or_lea_dbra_rts`: Short code fragment that masks the memory at a1 with d4, then merges d5 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d4, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d6, then returns.
- `frag_or_and_lea_dbra_rts`: Short code fragment that merges d5 into the memory at a1, then merges d5 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d4, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d6, then returns.
- `frag_and_or_lea_dbra_rts_2`: Short code fragment that masks the memory at a1 with d4, then merges d5 into the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d6, then returns.
- `frag_move_bra_9`: Short code fragment that copies a location in the code to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_add_lsr_bra`: Short code fragment that copies the memory at a3 to d0, then copies d0 to the memory at an offset from a3, then adds d0 to d0, then adds the memory at a3 to d0, then shifts d0 right by 7, then jumps to another point in the code.
- `frag_move_lsl_add_lsr_bra`: Short code fragment that copies a location in the code to the memory at an offset from a3, then copies the memory at a3 to d0, then copies d0 to d7, then shifts d7 left by 2, then adds d0 to d7, then shifts d7 right by 3, then jumps to another point in the code.
- `frag_move_lsl_add_lsr_bra_2`: Short code fragment that copies a location in the code to the memory at an offset from a3, then copies the memory at a3 to d0, then copies d0 to d7, then shifts d7 left by 3, then adds d0 to d7, then shifts d7 right by 4, then jumps to another point in the code.
- `calculate_scaled_values`: Computes a value using bit shifts and additions, stores it in a structure, and calls multiple routines to update related data.
- `compute_sprite_offset_and_update`: Stores d7 at offset -12 of a3, shifts d0 right by 4 into d3 and stores it at offset -10 of a3.
- `jump_indirect_address`: Shifts the value in d0 left by two, calculates an address by adding the result to a value at offset -6 of the structure in a3, and performs an indirect jump to that address.
- `branch_to_physics`: Loads the constant 200 into d7 and branches to another routine.
- `frag_move_bra_3`: Short code fragment that copies 160 to d7, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 120 to d7, then jumps to another point in the code.
- `calculate_and_store_physics`: Multiplies a word from a structure in a3 by a value in d0, stores the result shifted right by 8 bits at offset -10 of the structure, calculates a second value by adding d0 to its own double and shifting right by 5, stores that at offset -12 of the structure, and branches to another routine.
- `store_scaled_physics`: Copies a word from a3 to d7, shifts it right by 3, and stores the result at offset -10 and offset -12 of the structure in a3 before branching to another routine.
- `store_double_scaled_physics`: Copies a word from a3 to d7, shifts it right by 2 and stores it at offset -10 of the structure, then shifts d7 right by 1 and stores it at offset -12 of the structure before branching to another routine.
- `update_physics_parameters`: Calculates several values using bit shifts and multiplication, updates a structure, and calls multiple routines to perform indirect jumps and table lookups.
- `calculate_physics_offsets`: Copies a word from a3 to d0 and d7, shifts d7 right by 3, shifts d2 (a copy of d7) right by 1, adds d2 to d7, stores the result at offset -12 of the structure, and branches to another routine.
- `frag_move_lsr_bra`: Short code fragment that copies the memory at a3 to d0, then copies d0 to d7, then shifts d7 right by 3, then copies d7 to the memory at an offset from a3, then jumps to another point in the code.
- `compute_weighted_average_shift`: Reads a 16-bit word from offset -12 of the structure in a3 into d0, then computes a weighted value by shifting right by 2 and adding a further right-shift by 1 of that result, storing it back to offset -12.
- `limit_and_update_value`: Clamps a value to a maximum of five, stores it in a structure, and calls multiple routines to update related data.
- `fetch_and_call_routine`: Calculates an offset using d3, fetches a word from a table, and calls another routine using that word as an offset.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `update_status_flags`: Compares a word in d2 against a global value and a constant, then writes specific values to a structure in a4 and potentially updates values in a6 based on the result.
- `process_conditional_logic`: Checks a bit in a memory location, then performs comparisons on d2 to write values to a structure in a4 and a6, potentially updating a bit in a4 based on a sum of d3 and d5.
- `calculate_differences`: Calculates the difference between a word in a table and d0, stores it in a structure in a4, and then subtracts a global value from a second word in a4.
- `decrement_and_store_values`: Updates a 16-bit value in a structure in a4 using d7, and if a condition is met, decrements d7 in a loop and stores the results into a table pointed to by a5.
- `update_structure_counters`: Updates a 16-bit value at offset 14 of a structure in a4 and a 16-bit value at offset 16 of the same structure based on a comparison with d7, then stores results in offsets 38 and 40 of the structure.
- `rotate_and_store_values`: Fetches a longword from a table using a scaled index from d3 and an offset from d5, performs a bitwise rotation, and stores the results in offsets 42 and 44 of a structure in a6.
- `frag_btst_bne`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero.
- `jump_to_indirect_address`: Performs an indirect jump to an address stored in a memory location offset by the value in d4.
- `branch_to_next_routine`: Performs a short relative branch to another routine.
- `jump_to_apply_bitwise_or_loop_2`: Jump stub: passes control straight on to apply_bitwise_or_loop_2.
- `branch_to_subsequent_code`: Performs a short relative branch to another location in the code segment.
- `branch_to_subsequent_code_2`: Performs a short relative branch to a location slightly ahead in the instruction stream.
- `jump_to_perform_bulk_bitwise_operation`: Jump stub: passes control straight on to perform_bulk_bitwise_operations.
- `jump_to_perform_bulk_bitwise_operation_2`: Jump stub: passes control straight on to perform_bulk_bitwise_operations.
- `branch_to_bitwise_operation_routine`: Performs a short branch into the middle of the perform_bulk_bitwise_operations routine.
- `branch_to_subsequent_code_3`: Performs a short relative branch to another location in the code.
- `perform_bulk_bitwise_operations`: Performs a series of bitwise OR operations on memory locations using d6 and a loop controlled by d7, with different offsets and bit-widths depending on values in a0.
- `apply_bitwise_or_loop_2`: Sets several fields in a structure at a6, then enters a loop that bitwise ORs d6 into specific memory locations relative to a1, using a counter derived from d7, and finally updates the structure at a6 with values from a0 and a1.
- `apply_bitwise_or_loop`: Performs a loop that bitwise ORs d6 into two memory locations relative to a1, then branches to another routine.
- `execute_indirect_jump_2`: Performs an indirect jump to an address calculated using the program counter and the value in d4.
- `jump_to_perform_bulk_bitwise_operation_3`: Jump stub: passes control straight on to perform_bulk_bitwise_operations.
- `frag_bra_123`: Short code fragment that jumps to another point in the code.
- `frag_bra_124`: Short code fragment that jumps to another point in the code.
- `frag_bra_125`: Short code fragment that jumps to another point in the code.
- `jump_to_perform_bulk_bitwise_operation_4`: Jump stub: passes control straight on to perform_bulk_bitwise_operations.
- `jump_to_perform_bulk_bitwise_operation_5`: Jump stub: passes control straight on to perform_bulk_bitwise_operations.
- `frag_bra_126`: Short code fragment that jumps to another point in the code.
- `initialize_display_and_fill_bitplanes`: Computes a size value from d7 as (d7+1)*64+1, stores 8400 at offset 150 of a6, tests bit 6 of the byte at offset 2 of a6 to choose between storing 8400 or 400 at that offset.
- `blend_bitplane_rows_with_shifted_source`: Loops d7+1 times over rows pointed to by a1.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_bra_127`: Short code fragment that jumps to another point in the code.
- `jump_to_update_short_mask_data`: Jump stub: passes control straight on to update_short_mask_data.
- `frag_bra_128`: Short code fragment that jumps to another point in the code.
- `frag_bra_129`: Short code fragment that jumps to another point in the code.
- `frag_bra_130`: Short code fragment that jumps to another point in the code.
- `frag_bra_131`: Short code fragment that jumps to another point in the code.
- `frag_bra_132`: Short code fragment that jumps to another point in the code.
- `frag_bra_133`: Short code fragment that jumps to another point in the code.
- `blend_bitplane_rows_single_shot`: Contains three sequential variants that each process one bitplane row without looping.
- `update_short_mask_data`: Performs bitwise AND and OR operations on 16-bit values using a shift amount, then stores results at specific memory locations with additional bit setting.
- `update_ram_values`: Reads a byte from a5 plus 1, calculates a value in d0, and if d0 is not zero, writes several values to a table at 36032, including a value from a5 plus 6, a value from a5 plus 14 plus a shifted version of d3, and a subtracted value; it then calls load_byte_to_d3 and branches to calculate_and_branch.
- `initialize_blitter_update`: Sets up blitter parameters by loading specific addresses and values, then calls a routine to update blitter state twice with different configurations.
- `frag_movea_move_bsr_rts`: Short code fragment that copies an address to a0, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies 112 to d6, then copies a5 to the stack, then calls update_blitter_and_global_state, then copies the top of the stack to a5, then returns.
- `calculate_and_update_collision_bounds`: Calculates a set of boundary values by performing arithmetic on bytes and words from two structures and writes them to a table.
- `update_collision_bounds`: Updates collision boundary values based on comparisons between memory locations and performs conditional updates of global variables while loading byte values.
- `compare_and_update_bounds`: Compares two word values from memory locations, updates a global variable when the condition is met, and calls another routine to load a byte value.
- `frag_movea_move_movem_bsr_rts`: Short code fragment that copies an address to a0, then copies 48 to d6, then saves registers on the stack, then calls update_blitter_and_global_state, then restores saved registers from the stack, then returns.
- `calculate_scaled_offsets`: Calculates a value based on a word at offset 10 of a structure in a3, and if not zero, calls three different routines using various combinations of that value and data from a structure in a5.
- `configure_blitter_loop`: Initializes blitter parameters, performs loop counter operations with different decrement values, and calls routines to update blitter state and load byte data.
- `frag_move_bsr_movea_rts`: Short code fragment that copies 104 to d6, then copies a5 to the stack, then calls update_blt_parameters_via_table, then copies the top of the stack to a5, then returns.
- `interpolate_and_update_callback`: Calculates interpolated coordinate values based on a global variable and two input structures, then populates and initializes several callback structures with varying header types and coordinate data.
- `process_scaled_loop_data`: Calculates a bit-shifted value from a word at offset 10 of a structure, then enters a loop that compares a value at offset 6 of a structure against a constant, performing arithmetic and calling decrement_and_branch_loop_counter and load_byte_to_d3 until a condition is met.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies 16 to d6, then copies a5 to the stack, then calls update_blt_parameters_via_table, then copies the top of the stack to a5, then returns.
- `update_clipping_rectangles`: Calculates and updates a series of sub-rectangles or clipping boundaries based on dimensions and offsets stored in two structures, then calls a routine to initialize a callback structure for each calculated region.
- `frag_move_bsr_movea_rts_3`: Short code fragment that copies 16 to d6, then copies a5 to the stack, then calls update_blt_parameters_via_table, then copies the top of the stack to a5, then returns.
- `calculate_and_loop_buffer_index`: Calculates a loop counter and an index based on values from a structure in a5 and a pointer in a3, then calls another routine and decrement_and_branch_loop_counter to iterate through a sequence of bytes loaded into d3.
- `frag_move_bsr_movea_rts_4`: Short code fragment that copies 80 to d6, then copies a5 to the stack, then calls update_blt_parameters_via_table, then copies the top of the stack to a5, then returns.
- `rescale_and_initialize_callback`: Calculates scaled coordinate values based on two input structures, performs linear interpolation to adjust their dimensions, and then populates multiple callback structures with the resulting bounding boxes and parameters before calling decrement_and_branch_loop_counter and calculate_offset_and_pointer.
- `initialize_render_parameters`: Sets up rendering parameters for display callbacks based on comparative calculations between multiple data points, and initializes callback structures with computed values.
- `calculate_loop_parameters`: Performs arithmetic on a word from a structure in a3 to derive two values, then calls another routine twice with different parameters and calls a third routine to load a byte into d3.
- `calculate_loop_parameters_2`: Calculates loop parameters by performing arithmetic operations on word values from memory locations, executes multiple decrement and branch operations with varying counter values, and loads byte values.
- `update_blitter_parameters`: Sets up blitter parameters using a table and performs multiple loop iterations with different counter values while preserving register contents.
- `frag_move_bsr_movea_rts_5`: Short code fragment that copies 88 to d6, then copies a5 to the stack, then calls update_blt_parameters_via_table, then copies the top of the stack to a5, then returns.
- `interpolate_and_update_structures`: Calculates interpolated values for two sets of coordinate-like data based on a global variable and updates several memory structures.
- `interpolate_coordinate_data`: Calculates two values based on a word from a structure, calls a routine twice with different parameters, and then calls a routine to load a byte into d3 after subtracting a value from d5.
- `frag_move_movem_bsr_rts_2`: Short code fragment that copies 40 to d6, then saves registers on the stack, then calls update_blt_parameters_via_table, then restores saved registers from the stack, then returns.
- `update_clipping_rectangles_2`: Calculates and updates a set of rectangular coordinates by interpolating values between two structures in a4 and a5, then calls initialize_callback_structure multiple times to queue various clipping or drawing operations based on the resulting bounds.
- `initialize_callback_structure`: Loads the address of the current routine into a1 and a2, sets a0 to a table at a fixed address, and performs conditional data movement into a structure based on the difference between values at offsets 2 and 8.
- `frag_move_movem_bsr_rts`: Short code fragment that copies a location in the code to d6, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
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
- `jump_to_frag_move_moveq_bra_9`: Jump stub: passes control straight on to frag_move_moveq_bra_9.
- `jump_to_frag_move_moveq_bra_10`: Jump stub: passes control straight on to frag_move_moveq_bra_10.
- `frag_bra_134`: Short code fragment that jumps to another point in the code.
- `frag_move_lsr_bcc_dbra_rts`: Short code fragment that copies 640 to d2, then shifts d6 right by 1, then branches if the carry flag is clear, then copies d2 to the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d6, then returns.
- `frag_subq_blt_move_lsr_bcc_dbra_rts`: Short code fragment that subtracts 1 from d6, then branches if the comparison was less, then copies 65216 to d2, then shifts d6 right by 1, then branches if the carry flag is clear, then copies d2 to the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d6, then returns.
- `frag_move_moveq_bra`: Short code fragment that copies d6 to d7, then loads 1 into d6, then jumps to another point in the code.
- `frag_move_moveq_bra_2`: Short code fragment that copies d6 to d7, then loads 255 into d6, then jumps to another point in the code.
- `frag_move_moveq_bra_4`: Short code fragment that copies d2 to d4, then copies d6 to d7, then loads 253 into d6, then jumps to another point in the code.
- `frag_move_moveq_bra_5`: Short code fragment that copies d2 to d4, then copies d6 to d7, then loads 254 into d6, then jumps to another point in the code.
- `frag_move_moveq_bra_6`: Short code fragment that copies d2 to d4, then copies d6 to d7, then loads 255 into d6, then jumps to another point in the code.
- `frag_move_moveq_bra_7`: Short code fragment that copies d2 to d4, then copies d6 to d7, then loads 1 into d6, then jumps to another point in the code.
- `frag_move_moveq_bra_8`: Short code fragment that copies d2 to d4, then copies d6 to d7, then loads 2 into d6, then jumps to another point in the code.
- `frag_move_moveq_bra_9`: Short code fragment that copies d2 to d4, then copies d6 to d7, then loads 3 into d6, then jumps to another point in the code.
- `frag_move_moveq_bra_10`: Short code fragment that copies d2 to d4, then copies d6 to d7, then loads 4 into d6, then jumps to another point in the code.
- `frag_subq_bge_rts`: Short code fragment that subtracts 1 from d6, then branches if the comparison was greater or equal, then returns.
- `decrement_loop_counter`: Decrements d7 by 1 and returns if the result is less than 0, otherwise it continues.
- `fill_memory_with_arithmetic_sequence`: Fills a memory range pointed to by a0 with values that increment by d6 in a loop controlled by d7.
- `decrement_and_branch_loop_counter`: Decrements a 16-bit value in register d7 and branches to another routine if the result is greater than or equal to zero; otherwise it returns.
- `load_byte_to_d3`: Clears d3, loads a byte from offset 4 of the structure in a5 into d3, and branches to another routine.
- `calculate_offset_and_pointer`: Calculates a value based on a byte at offset 4 of a structure in a4 and several registers, then updates a pointer in a0 and modifies d7.
- `update_blitter_and_global_state`: Performs several comparisons and arithmetic operations on values from a table and a global variable, updates several global variables, and calls another routine.
- `update_blt_parameters_via_table`: Waits for DMA and interrupts, disables the Blitter by setting a register to all ones, and then enters a loop that iterates through a table to calculate and update Blitter parameters including mode, area, and size based on values read from a buffer, eventually calling another routine or returning.
- `jump_to_update_blt_parameters_via_tabl`: Jump stub: passes control straight on to update_blt_parameters_via_table.
- `jump_to_update_blt_parameters_via_tabl_2`: Jump stub: passes control straight on to update_blt_parameters_via_table.
- `or_and_mask_bitplane_row_pairs`: Loops over row pairs pointed to by a1 and a2.
- `frag_and_or_lea_dbra_rts_3`: Short code fragment that masks the memory at a1 with d4, then masks the memory at an offset from a1 with d4, then merges d5 into the memory at an offset from a1 (2 times in a row), then loads the address of the memory at an offset from a4 into a4, then loops back while counting down d7, then returns.
- `frag_and_or_lea_dbra_rts_4`: Short code fragment that masks the memory at a1 with d4, then masks the memory at an offset from a1 with d4, then merges d5 into the memory at an offset from a1 (2 times in a row), then loads the address of the memory at an offset from a4 into a4, then loops back while counting down d7, then returns.
- `frag_bra_135`: Short code fragment that jumps to another point in the code.
- `frag_bra_136`: Short code fragment that jumps to another point in the code.
- `apply_bitmasks_to_blt_planes`: Applies AND masks from d0 and d6 to two bitplane pointer targets at offsets 0, 32768, 65536 and 98304 bytes, then applies OR masks from d5 and d4 to the same offsets on both targets.
- `frag_bra_137`: Short code fragment that jumps to another point in the code.
- `frag_bra_138`: Short code fragment that jumps to another point in the code.
- `apply_bitmask_to_sprite_planes`: Applies word-sized OR masks from d5 and d4 to four 32768-byte-spaced planes at a1 and a2, then ANDs masks from d0 and d6 into the same offsets of both plane sets.
- `frag_bra_139`: Short code fragment that jumps to another point in the code.
- `frag_bra_140`: Short code fragment that jumps to another point in the code.
- `blend_sprite_masks_with_or_and`: Loops d7 times, ORing word registers d5 and d4 into the blthhi/bltmin words at (a1) and (a2), then ANDing d0 and d6 into offsets 8000 and 16256 of both pointers while ORing d5 and d4 into offsets 16000 and 24256.
- `frag_or_and_lea_dbra_rts_2`: Short code fragment that merges d5 into the memory at a1, then masks the memory at an offset from a1 with d4 (2 times in a row), then merges d5 into the memory at an offset from a1, then loads the address of the memory at an offset from a4 into a4, then loops back while counting down d7, then returns.
- `frag_or_and_lea_dbra_rts_3`: Short code fragment that merges d5 into the memory at a1, then masks the memory at an offset from a1 with d4 (2 times in a row), then merges d5 into the memory at an offset from a1, then loads the address of the memory at an offset from a4 into a4, then loops back while counting down d7, then returns.
- `frag_bra_141`: Short code fragment that jumps to another point in the code.
- `frag_bra_142`: Short code fragment that jumps to another point in the code.
- `blend_sprite_masks_with_and_or`: Loops d7 times, ORing d5 and d4 into the blthhi/bltmin words at (a1) and (a2), then ANDing d0 and d6 into offsets 8000 and 16256 of both pointers while ANDing d5 and d4 into offsets 16000 and 24256.
- `frag_and_or_lea_dbra_rts_5`: Short code fragment that masks the memory at a1 with d4, then merges d5 into the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a4 into a4, then loops back while counting down d7, then returns.
- `frag_and_or_lea_dbra_rts_6`: Short code fragment that masks the memory at a1 with d4, then merges d5 into the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a4 into a4, then loops back while counting down d7, then returns.
- `frag_bra_143`: Short code fragment that jumps to another point in the code.
- `frag_bra_144`: Short code fragment that jumps to another point in the code.
- `blend_sprite_masks_with_or_only`: Loops d7 times, ANDing d0 and d6 into the blthhi/bltmin words at (a1) and (a2), then ORing d5 and d4 into offsets 8000, 16000, 16256 and 24256 of both pointers.
- `frag_and_or_lea_dbra_rts_7`: Short code fragment that masks the memory at a1 with d4, then merges d5 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d4, then loads the address of the memory at an offset from a4 into a4, then loops back while counting down d7, then returns.
- `apply_bitmask_to_blt_planes`: Contains three variants that apply two 32-bit or 16-bit masks from d4 and d5 to four bitplane data modulos at offsets 0, 32768, 65536, and 98304 bytes in the bltcon area pointed to by a1, ANDing with d4 and ORing with d5.
- `frag_bra_145`: Short code fragment that jumps to another point in the code.
- `frag_bra_146`: Short code fragment that jumps to another point in the code.
- `apply_bitmask_to_blt_channels`: Applies AND masks from d0 and d6 and OR masks from d5 and d4 to four 16-bit blit control channels at offsets 0, 32768, 65536 and 98304 of the two bitmasks pointed to by a1 and a2, then decrements the row pointer in a4 by 40 bytes per iteration over d7 rows.
- `frag_bra_147`: Short code fragment that jumps to another point in the code.
- `frag_bra_148`: Short code fragment that jumps to another point in the code.
- `process_sprite_animation_frames_2_2`: Processes sprite animation frames by reading a sprite index, looking up its entry in a table, and iterating over animation sub-entries.
- `update_sprite_animation_state`: Reads a byte from a structure to select an entry from a table, then updates several fields in a target structure including three 16-bit values and a byte, and executes a loop that modifies bytes within a sequence based on arithmetic comparisons.
- `frag_bra_84`: Short code fragment that jumps to another point in the code.
- `frag_bra_85`: Short code fragment that jumps to another point in the code.
- `frag_bra_86`: Short code fragment that jumps to another point in the code.
- `frag_bra_87`: Short code fragment that jumps to another point in the code.
- `frag_bra_88`: Short code fragment that jumps to another point in the code.
- `frag_bra_89`: Short code fragment that jumps to another point in the code.
- `frag_bra_90`: Short code fragment that jumps to another point in the code.
- `frag_bra_91`: Short code fragment that jumps to another point in the code.
- `frag_bra_92`: Short code fragment that jumps to another point in the code.
- `frag_bra_93`: Short code fragment that jumps to another point in the code.
- `process_sprite_animation_frames`: Iterates through animation frame data to update sprite dimensions and positions, calling clear_animation_state, update_animation_data, and update_interpolated_value to manage frame transitions and coordinate interpolation between two structures in a4 and a5.
- `jump_to_update_ram_values`: Jump stub: passes control straight on to update_ram_values.
- `process_sprite_animation_frames_2`: Reads a sprite index from a stack frame, looks up its entry in a table at absolute address a fixed address, and iterates over animation sub-entries calling clear_animation_state or update_interpolated_value and update_animation_data for each frame.
- `update_interpolated_value`: Calculates a new value based on a target and a current state using various arithmetic modes, then performs a loop to adjust a sequence of bytes in a buffer to match the new value.
- `update_graphics_parameter_structure_2`: Iteratively updates a series of pointers and values within a structure pointed to by a6, using offsets to set memory locations for source, destination, and control parameters based on values read from a list in a4.
- `emit_display_list_segments`: Processes a command stream pointed to by a4, writing pairs of display-list segment entries into the structure at a6 (offsets 72-88), each consisting of a pointer pair and a control word.
- `update_graphics_structure_elements_2`: Iterates through a sequence of bytes from a pointer in a4, using each byte to calculate and update multiple fields within a structure pointed to by a6, including pointer offsets, word values, and bit-flagged status words.
- `update_graphics_structure_elements`: Updates multiple fields within a structure pointed to by a6, including several pointer and word values, by iterating through a series of offsets and applying calculated values based on registers d1, d2, d3, d4, and d7.
- `frag_move_ror_bne_ori_bra`: Short code fragment that copies a5 to the stack, then rotates d6 right by 4, then copies d6 to the memory at an offset from a6, then copies d6 to d0, then copies the memory at a0 (advancing a0) to d7, then branches if the last result was not zero, then merges 2826 into d0, then jumps to another point in the code.
- `frag_ori_swap_move_bne_bra`: Short code fragment that merges 3066 into d0, then swaps the halves of d0, then copies d6 to d0, then copies the memory at a0 to d7, then branches if the last result was not zero, then merges 2826 into d0, then jumps to another point in the code.
- `populate_graphics_parameter_table_2`: Iterates through a byte sequence to populate a table of structures in a6 with various parameters, including pointers, offsets, and bitwise-modified values.
- `populate_graphics_parameter_table`: Populates a series of structures pointed to by a6 with values from registers and memory, using a loop to select different memory offsets based on a bit test.
- `update_sprite_attribute_table`: Iterates through a list of bytes to update a structure in a6, setting various 16-bit and 32-bit fields including pointers, coordinates, and attribute values.
- `modify_register_and_memory`: Pushes a pointer from a5 to the stack, rotates the low word of d6 left by 4 bits, stores the result in a memory location at offset 66 of a6, moves it to d0, loads a word from a0 and increments a0, and then either branches or performs a bitwise OR on d0.
- `modify_d0_register`: Performs bitwise operations on d0, swaps its high and low words, and then either branches to a specific offset or performs a final bitwise operation based on a word at the address in a0.
- `populate_graphics_parameter_table_2_2`: Iterates through a data stream to populate a series of structures pointed to by a6 with various parameters, including memory pointers, offsets, and bitwise-modified values derived from the stream.
- `update_structure_list_elements_data`: Iterates through a byte stream to update a list of structures, calculating new pointer offsets and values based on the input bytes and arithmetic involving multiplication and bit shifts.
- `update_structure_list_elements`: Iterates through a list of data, performing arithmetic on various registers to calculate new pointer and value offsets, and updates multiple fields in a structure pointed to by a6.
- `update_structure_fields_4_2`: Writes a value to offset 150 of a structure in a6, then checks bit 6 of a byte at offset 2 of that structure.
- `update_structure_fields_4`: Checks bit 6 of a byte at offset 2 of a structure in a6; if not set, it writes 400 to offset 96, 3fa to offset 40, the value in d0 to offsets 48 and 54, and the value in d6 to offset 58, then returns.
- `update_structure_list_elements_data_2`: Iterates through a buffer of bytes to update multiple fields in a structure, including coordinate offsets, pointer values, and bitwise-rotated constants.
- `update_structure_list_elements_2`: Iterates through a list of bytes in a buffer, calculating new pointer and coordinate values based on the byte content and updating a structure in a6 with these values.
- `update_structure_fields_5_2`: Checks bit 6 of a byte at offset 2 of a structure in a6; if not set, it writes 400 to offset 96, 3fa to offset 40, and increments d0 by 8000 before writing it to offsets 72 and 84 of the structure; otherwise, it writes 8400 to offset 150, 3fa to offset 40, and writes d0 to offsets 72 and 84.
- `update_structure_fields_5`: Checks bit 6 of a byte at offset 2 of a structure in a6; if not set, it writes 400 to offset 96, 3fa to offset 40, the value in d0 to offsets 48 and 54, and the value in d6 to offset 58, then returns.
- `frag_move_ror_bne_ori_bra_2`: Short code fragment that copies a5 to the stack, then rotates d6 right by 4, then copies d6 to the memory at an offset from a6, then copies d6 to d0, then copies the memory at a0 (advancing a0) to d7, then branches if the last result was not zero, then merges 2826 into d0, then jumps to another point in the code.
- `frag_ori_swap_move_bne_bra_2`: Short code fragment that merges 3066 into d0, then swaps the halves of d0, then copies d6 to d0, then copies the memory at a0 to d7, then branches if the last result was not zero, then merges 2826 into d0, then jumps to another point in the code.
- `populate_graphics_structure_parameters`: Iterates through a data stream to populate a structure pointed to by a6 with source and destination pointers, offsets, and various 16-bit values.
- `update_graphics_structure_parameters`: Populates a structure pointed to by a6 with various source pointers, destination pointers, and offsets, performing multiple conditional updates based on a bit test.
- `update_sprite_attribute_table_3`: Iterates through a data stream to update a structure in a6, setting various 16-bit and 32-bit fields including pointers, coordinates, and color attributes.
- `update_sprite_attribute_list`: Calculates sprite position and attribute data based on a byte sequence from a pointer in a4, then updates a structure in a6.
- `call_external_routine`: Loads a 16-bit word and a pointer from a table into registers and calls another routine.
- `unpack_and_reconstruct_sprite_data`: Checks a table for a valid pointer, then copies a data stream into a destination buffer and performs a series of bitwise OR operations to reconstruct multi-word sprite pixel data based on flags in a control structure.
- `process_sprite_data`: Calculates sprite dimensions and offsets from a source structure, then iterates through a data stream to call subroutines for sprite rendering or attribute updates.
- `decompress_bitstream_to_memory`: Reads a bitstream from a source buffer and expands it into a destination buffer using a series of bitwise operations and a loop.
- `perform_bitwise_operations_subset`: Performs a series of logical OR operations between registers d7, d5, d4, and d3.
- `perform_bitwise_operations_variant`: Performs a series of logical OR operations between registers d7, d5, d4, and d3 using different instruction orders than other routines.
- `process_byte_stream`: Reads bytes from a buffer in a0, performs bitwise manipulations, and accumulates values into d6 based on the contents of the buffer.
- `unpack_bitstream_to_bytes`: Reads a stream of bits from a source buffer and expands them into a destination buffer by packing nibbles into bytes.
- `copy_memory_blocks`: Copies the next byte from the buffer in a0 to the keyboard queue and calls the queue handler when the byte is the end marker.
- `update_structure_bounds`: Calls another routine, clears two registers, and reads two 16-bit values from offsets 6 and 8 of a structure pointed to by a3 into global variables.
- `update_pointer_and_bits`: Adjusts a pointer in a0 using d7, toggles a bit in d0, and enters a loop that calls another routine and performs bitwise OR operations on the memory at a0 using d4 or d3, while decrementing d5 and d6.
- `update_pointer_and_counters`: Performs a bitwise OR on a byte at the address in a0, then enters a loop that increments or decrements a global variable based on comparisons between d1 and three different values, and modifies a0 using d7 and a 16-bit word from a structure in a3.
- `modify_and_branch_d0`: Clears bit 0 of d0, then if bit 0 was not set, increments a0 and branches to another routine; otherwise it branches to another routine.
- `compare_and_add_a0`: Compares d1 with a 16-bit word at offset 8 of a structure in a3, then if d1 is not greater than that word, adds d7 to a0 and branches to another routine; otherwise it branches to another routine.
- `modify_and_branch`: Clears bit 0 of d0, increments a0 if bit 0 was not set, negates d7, loads a 16-bit value from a global variable into d6, and branches to another routine.
- `write_packed_nibbles`: Iterates through a loop to write nibbles from registers to memory at a destination pointed to by a0, using a table-based count and an offset to determine the write position and value.
- `apply_structured_bit_masks`: Iterates through multiple nested loops to perform bitwise OR operations on memory locations using d4 and d3, with varying offsets and conditions based on d7 and d1.
- `clear_memory_block`: Calculates a count based on values in a table and uses a loop to clear a block of memory starting at a pointer in a0.
- `extract_nibbles`: Iterates through data in a1 or a2, extracting nibbles based on the state of a bit in d2 and updating a counter in d5.
- `jump_to_address`: Branches to the address 46574.
- `branch_to_keyboard_queue_handler`: Performs a short branch to another routine to continue processing the keyboard queue.
- `branch_to_keyboard_queue_handler_2`: Performs a short branch to a location within another routine.
- `branch_to_keyboard_buffer_handler`: Performs a short branch into another routine that copies the next byte from the buffer in a0 to the keyboard queue and calls the queue handler when the byte is the end marker.
- `branch_to_keyboard_handler`: Branches to another routine to process a byte from a buffer into the keyboard queue.
- `branch_to_keyboard_buffer_handler_2`: Performs a short branch to another routine to process the next byte from the buffer in a0 into the keyboard queue.
- `branch_to_keyboard_handler_2`: Performs a short branch to a specific location within another routine.
- `branch_to_keyboard_processing`: Performs a short branch to a location within another routine that handles keyboard queue updates.
- `branch_to_keyboard_handler_3`: Branches to another routine that processes the keyboard queue.
- `branch_to_middle_of_routine`: Branches to a specific offset within another routine.
- `branch_to_middle_of_routine_2`: Performs a short branch to a location inside another routine.
- `update_structure_bounds_and_loop`: Calls update_structure_bounds to retrieve two 16-bit values from offsets 6 and 8 of a structure pointed to by a3, calculates their sum and minimum, and enters a loop that performs bitwise OR operations on bytes at a memory location pointed to by a0 using values derived from a register and a counter.
- `branch_to_middle_of_routine_3`: Branches to a location within another routine.
- `branch_to_middle_of_routine_4`: Executes a short branch into the middle of another routine.
- `branch_to_middle_of_routine_5`: Branches to a location inside another routine.
- `branch_to_middle_of_routine_6`: Performs a short branch to a specific instruction within another routine.
- `branch_to_middle_of_routine_7`: Performs a short relative branch into the middle of another routine.
- `branch_to_middle_of_routine_8`: Executes a short branch into another routine.
- `branch_to_bit_mask_application`: Performs a short branch to a location within the routine that applies structured bit masks.
- `nop_and_branch`: Performs two no-operation instructions and then branches to the address 45696.
- `nop_and_branch_alt`: Performs two no-operation instructions and then branches to the address 45750.
- `or_registers_and_return`: Performs a bitwise OR of register d7 into d4 and returns.
- `or_data_word_into_register`: Performs a bitwise OR operation between the contents of a 16-bit data register and another 16-bit data register before returning.
- `nop_padding`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_or_rts`: Small routine of 2 instructions that merges d5 into d4, then returns.
- `tiny_or_or_rts_2`: Small routine of 3 instructions that merges d7 into d3, then merges d5 into d4, then returns.
- `tiny_or_or_rts_3`: Small routine of 3 instructions that merges d5 into d3, then merges d7 into d4, then returns.
- `tiny_or_or_rts_4`: Small routine of 3 instructions that merges d5 into d3, then merges d7 into d4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `bitwise_or_data_registers_3`: Performs a bitwise OR operation between the contents of two 16-bit data registers and returns.
- `nop_padding_3`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_or_rts`: Small routine of 2 instructions that merges d5 into d4, then returns.
- `tiny_or_or_rts_2`: Small routine of 3 instructions that merges d7 into d3, then merges d5 into d4, then returns.
- `tiny_or_or_rts_3`: Small routine of 3 instructions that merges d5 into d3, then merges d7 into d4, then returns.
- `tiny_or_or_rts_4`: Small routine of 3 instructions that merges d5 into d3, then merges d7 into d4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `bitwise_or_data_registers_3`: Performs a bitwise OR operation between the contents of two 16-bit data registers and returns.
- `nop_padding_3`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_or_or_rts_5`: Small routine of 3 instructions that merges d5 into d3, then merges d7 into d4, then returns.
- `tiny_or_or_rts_6`: Small routine of 3 instructions that merges d5 into d3, then merges d7 into d4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `return_no_operation_stub`: The routine consists of two no-operation instructions followed by a return from subroutine, so it performs no computation, touches no registers or memory, and simply returns to its caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_or_or_rts_5`: Small routine of 3 instructions that merges d5 into d3, then merges d7 into d4, then returns.
- `tiny_or_or_rts_6`: Small routine of 3 instructions that merges d5 into d3, then merges d7 into d4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `nop_padding_5`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: two no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `process_event_type_table`: Reads a type byte from the event structure at a4, looks up a descriptor in a PC-relative jump table if the value is below 200, stores a byte to a global variable, checks flags and fields at offsets 76 and 210 of the structure in a5, and branches to further processing or returns.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d7, then returns.
- `frag_clr_rts_4`: Short code fragment that clears the memory at an offset from a5, then returns.
- `parse_table_entry_and_compute_delta`: Uses d0 as an index into a PC-relative table of pointers, reading sub-entry offsets and byte fields to compute addresses in a1 and a2.
- `update_global_state`: Adjusts d2 by subtracting 255 and d0, modifies d1 via left then right shift by 1, adds the result to d2, and calls another routine.
- `frag_tst_blt_cmp_bgt_move_sub_lsr_rts`: Short code fragment that tests d2, then branches if the comparison was less, then compares d2 with 80, then branches if the comparison was greater, then copies 80 to d0, then subtracts d2 from d0, then shifts d0 right by 1, then copies 80 to d4, then subtracts d0 from d4, then returns.
- `frag_subi_clr_move_rts`: Short code fragment that subtracts 80 from d2, then clears d7, then copies d2 to a fixed memory address, then returns.
- `frag_add_cmp_bge_addi_neg_bra`: Short code fragment that adds d0 to d2, then compares d2 with 65456, then branches if the comparison was greater or equal, then adds 80 to d2, then negates d2, then jumps to another point in the code.
- `frag_cmp_ble_sub_bge_clr_rts`: Short code fragment that compares d2 with 80, then branches if the comparison was less or equal, then subtracts d0 from d2, then compares d2 with 65456, then branches if the comparison was greater or equal, then clears d4, then returns.
- `frag_move_sub_asr_rts`: Short code fragment that copies 65456 to d0, then subtracts d2 from d0, then shifts d0 right by 1, then copies 65456 to d4, then subtracts d0 from d4, then returns.
- `dispatch_action_by_type_table_lookup`: Clears d7, checks if d0 equals -2 and returns if so, otherwise subtracts 220 from d0 and looks up a byte in a PC-relative table indexed by that value.
- `process_movement_with_collisions`: Checks if d7 equals 2 and resets it to 1 while clearing a field at offset 162 of a5.
- `frag_lea_neg_subq_bge_clr_bra`: Short code fragment that loads the address of a location in the code into a0, then negates d0, then subtracts 2 from d0, then branches if the comparison was greater or equal, then clears d7, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears d7, then jumps to another point in the code.
- `validate_and_adjust_delta`: Compares d0 against 48 and branches if greater or equal, then scales d0 by 8 and adds it to a0 as an index into a table.
- `accumulate_delta_and_check_threshold`: Computes a delta by subtracting 255 and a value from d0 from d2, adds a rounded d1 and a word from the table pointed to by a0, then sets a flag in d4 if the result is negative.
- `adjust_delta_and_update_global_counter`: Subtracts 255 and d0 from d2, shifts d1 left then right by 1 to round it, adds the result and the word at a0 into d2.
- `frag_move_bra_10`: Short code fragment that copies d0 to the memory at a0, then copies the memory at an offset from a0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subi_add_lea_move_bra`: Short code fragment that subtracts 48 from d0, then adds d0 to d0 (2 times in a row), then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `process_table_entries`: Loads a count from a global variable, uses it as an index into a table at a constant address, and if a byte at offset 6 is nonzero, reads a signed byte at offset 7, stores it to a global variable, and calls another routine.
- `initialize_global_values`: stores the longword value 7c174 into two different global variables and clears a third global variable before returning.
- `frag_move_rts_5`: Short code fragment that copies 13400 to a fixed memory address (2 times in a row), then returns.
- `update_global_and_call`: Saves registers d0-d7 and a0-a5 on the stack, compares d0 against a global variable, and if they differ stores d0 into that global.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `copy_data_block_via_table`: Clears a global word, sets d2 to 45 and d1 to 512, loads a destination pointer from a global variable, then calls another routine to copy a data block.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d1, then returns.
- `store_pointer_and_loop_increment`: Clears a 16-bit counter in a global variable, stores a pointer value into an adjacent global word, then checks if the low word of a0 equals 11; if so it calls another routine and returns, otherwise it calls that routine again with argument 11, adds 15288 to the second global word and increments the counter by one, repeating until the counter reaches 8.
- `calculate_scaled_offset`: Multiplies the low word of a0 by 9 into d2, adds a value derived from a global variable shifted right by 2 then multiplied by 3, and adds a second global variable shifted right by 3 capped at a maximum of 2.
- `frag_move_subq_lsr_mulu_add_addi_rts`: Short code fragment that copies a0 to d2, then subtracts 2 from d2, then copies a fixed memory address to d0, then shifts d0 right by 2, then multiplies d0 by 9 (unsigned), then adds d0 to d2, then adds 18 to d2, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `copy_bytes_from_computed_source`: Calls a setup routine, saves two global pointers, then reads a pair of bytes from a table indexed by twice the value in d2.
- `copy_data_block_from_table`: Saves the destination pointer in a1 and count in d1 to global variables, then uses d2 doubled as an index into a PC-relative byte table to load two bytes.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `copy_data_block`: Saves d1 into d7, doubles d2 as an index into a PC-relative table to load two bytes into d0 and d1, then calls another routine.
- `frag_move_lsr_add_bsr_rts`: Short code fragment that copies a fixed memory address to d1, then shifts d1 right by 1, then copies a location in the code to d1, then shifts d0 right by 2, then adds d1 to d0, then copies a0 to a fixed memory address, then copies a1 to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies d0 to a fixed memory address, then copies 19 to d0, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `frag_movem_bsr_move_rts`: Short code fragment that saves registers on the stack, then calls process_bitstream_and_update_tables, then restores saved registers from the stack, then copies 65535 to a fixed memory address, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_move_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies 65535 to a fixed memory address, then returns.
- `frag_movem_bsr_move_rts_3`: Short code fragment that saves registers on the stack, then calls process_bitstream_and_update_tables, then restores saved registers from the stack, then copies 65535 to a fixed memory address, then returns.
- `frag_movem_bsr_move_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies 65535 to a fixed memory address, then returns.
- `poll_timer_flag_with_timeout`: Sets a countdown to nine and polls a status bit until it becomes set or the count runs out, then leaves the status variable at a fixed value.
- `toggle_hardware_bit_and_loop`: Clears two global variables, computes an address near the CIA chip registers by subtracting from a fixed address, and applies a series of bitwise OR and AND operations to modify that register byte.
- `frag_movem_move_nop_dbra_rts`: Short code fragment that saves registers on the stack, then copies 3100 to d1, then copies a fixed memory address to d0, then pauses for one no-operation step, then loops back while counting down d0, then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `frag_btst_beq_bset_bsr_bra_clr_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code, then clears a fixed memory address, then returns.
- `delay_loop_until_zero`: Sets bits 1 and 2 in the CIAB PRB register, then reads two global variables clearing their low bits.
- `frag_movem_bclr_bset_move_nop_dbra_rts`: Short code fragment that saves registers on the stack, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 31 to d1, then copies a fixed memory address to d0, then pauses for one no-operation step, then loops back while counting down d0, then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `configure_dma_and_poll_cia_interrupt`: Calls three setup routines, then writes DMACON with bit 15 set to enable DMA channels, configures ADKCON with two successive values, loads a global pointer into DSKPTH, and sets DSKLEN. It polls bit 4 of the CIAB interrupt control register in a loop until set, then writes DSKLEN twice with a new value, calls another routine, restores DSKLEN, and returns.
- `fill_buffer_with_pattern_and_checksum`: Fills 29 longwords at a global buffer pointer with the pattern a fixed address followed by the word 17545, then writes a header of 65024, a byte from a nearby table, and a zeroed longword into the same buffer.
- `process_bit_interleaving`: iterates through a buffer to perform bitwise masking and bit-reversal-like operations, storing the results back into a buffer.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `retry_disk_read_with_validation`: Clears a global counter, sets a retry count to 5, and checks a completion flag; if the flag is set and two global track values match it returns immediately.
- `validate_disk_read_result`: Masks d1 and d2 with d4, doubles d1, ORs it into d2, stores the combined value through (a2)+, adds it to d0, and loops via dbra on d3.
- `process_data_stream_and_update_counters`: Clears a global flag, decrements a remaining-block counter, and if more than one block remains divides the sum of two longword values by 5632 to compute an offset and a secondary counter stored in separate globals.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies d2 to a fixed memory address, then returns.
- `frag_bsr_move_addq_subq_mulu_add_rts`: Short code fragment that calls another routine (2 times in a row), then copies a location in the code to d0, then adds 8 to d0, then copies a fixed memory address to d1, then subtracts 1 from d1, then multiplies d1 by 512 (unsigned), then adds d1 to d0, then returns.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_bsr_movea_rts`: Short code fragment that calls another routine, then copies a location in the code to a0, then calls another routine, then returns.
- `decode_bitstream_and_build_huffman_tables`: Reads a data stream from a pointer, extracts bits using rotate-left operations across 32-bit words to populate a table of up to 256 bytes, then builds Huffman-style lookup tables by scanning the byte table for maximum values and assigning bit-pattern codes into two parallel word arrays, and finally initializes a frequency histogram array of 16 longwords with sentinel markers before returning.
- `sum_table_entries`: calculates an offset from a 16-bit value in d0, reads two 16-bit values from a table at that offset, and then enters a loop to sum additional 16-bit values from the table at 4-byte intervals until the offset is exhausted.
- `decode_arithmetic_run_lengths`: Reads a bitstream from the source buffer pointed to by a saved pointer, decoding 16-bit values via a rolling 32-bit shift register refilled 16 bits at a time.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_10`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_11`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_12`: Entry point part-way through straight-line code: runs two instructions (ori.w, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_13`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_14`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_15`: Entry point part-way through straight-line code: runs one instruction (ori.w) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `branch_to_offset_5`: Branches to an offset of 22 in the current routine.
- `configure_hardware_loops`: Performs two nested loops that decrement a value from ten thousand down to zero, calls a routine, and returns.
- `configure_interrupts_and_dma`: Sets the interrupt enable register, the interrupt mask register, and the DMA control register with specific bit patterns.
- `initialize_audio_and_dma`: Calls several routines to copy data, performs a loop to transform bytes using a table, updates a global pointer, and writes specific values to the DMA and interrupt control registers.
- `dispatch_interrupt_handler_2`: checks bits in the interrupt status register, calculates an index, sets a bit in the interrupt mask register, and jumps to an address from a table before returning from an interrupt.
- `update_audio_channel_0`: Reads a byte from a pointer in a global variable, and if it is negative, updates a pointer in that same global variable using a table lookup, then writes a new address and length to the first audio channel hardware registers and returns via an exception return.
- `update_audio_channel_1`: Reads a byte from a pointer in a global variable, and if it is negative, updates a pointer in that same global variable using a table lookup, then writes a new address and length to the second audio channel hardware registers and returns via an exception return.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_or_or_rts`: Small routine of 3 instructions that merges d7 into d3, then merges d5 into d4, then returns.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
