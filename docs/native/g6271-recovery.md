# Game 6271 (i play 3-d soccer (1991)(simulmondo)(m4)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06271). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908672 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 66 of 66 named (0 author symbols), 66 of 66 described (12 by rule, 51 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 595 of 595 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2029 of 2029 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 640 |
| code | 11676 |
| data | 871766 |
| padding | 14 |
| unused | 24576 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| I Play 3-D Soccer (1991)(Simulmondo)(M4).adf:bootblock | 1 | 240 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1787 | 55 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |

## Cases handled

- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: custom-format (non-DOS) disk, 1710 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 593 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: 12 track-loaded blocks found in recovered runtime segments and classified through them
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: blocks 2-354 (bytes 1024-181760) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.57)
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: blocks 356-371 (bytes 182272-190464) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.90)
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: blocks 376-391 (bytes 192512-200704) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.80)
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: blocks 396-411 (bytes 202752-210944) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.82)
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: blocks 416-431 (bytes 212992-221184) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.62)
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: blocks 436-451 (bytes 223232-231424) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.87)
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: blocks 474-483 (bytes 242688-247808) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.37)
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: blocks 496-1414 (bytes 253952-724480) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.02)
- i play 3-d soccer (1991)(simulmondo)(m4)/I Play 3-D Soccer (1991)(Simulmondo)(M4).adf: blocks 1424-1759 (bytes 729088-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### I Play 3-D Soccer (1991)(Simulmondo)(M4).adf:bootblock

- `clear_chip_registers_and_jump_boot`: Clears eight pairs of blitter control registers in the custom chip area, sets the coprocessor load address to a code table, triggers a coprocessor jump, enables DMA with bit 15 set in DMACON, clears all 16 color registers, calls a disk sector transfer routine, and jumps to address 32768.
- `configure_disk_sector_transfer`: Divides d0 by 11 to get a quotient (track count) and remainder (sector offset), stores both into a global structure at offsets 22 and 334, saves input pointers from a0, a1, and d1 plus a1+13312 into the structure, then calls a configuration routine.
- `find_sector_sync_for_track`: Locates the sector sync word in the track buffer, reads the sector number and, for numbers below twelve, searches the matching 1088-byte block for a sync word before calling a routine.
- `verify_sector_checksums`: Repeats a checksum test over 128 pairs of longwords, XOR-ing them together and comparing the masked result with a stored value.
- `frag_and_add_or_rts`: Short code fragment that masks d0 with d7, then masks d1 with d7, then adds d0 to d0, then merges d1 into d0, then returns.
- `copy_words_with_wrap_count`: Copies 16-bit words from a source buffer to a destination in a loop, stopping when a remaining byte count reaches zero and saving the updated pointers and count otherwise.
- `initialize_cia_ports`: Configures specific bits in CIA port registers and sets a DMA control register to enable certain hardware features, then waits for specific input conditions before returning.
- `configure_cia_ports`: Configures specific bits in CIA port registers and sets a DMA control register to enable certain hardware features.
- `configure_disk_operations`: Sets up disk drive operations by configuring timer registers and managing data transfer parameters, then performs multiple conditional checks on input values before initiating disk I/O.
- `program_cia_b_timer_registers`: Writes the low and high bytes of its input to the CIA B timer registers and sets two further CIA B control registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_move`: Short code fragment that calls another routine, then copies a7 to a fixed memory address.
- `frag_bsr_lea_move_bra`: Short code fragment that calls another routine (2 times in a row), then loads the address of a location in the code into a0, then copies 3 to the memory at a0, then calls another routine (3 times in a row), then jumps to another point in the code.
- `frag_adda_add_ori`: Short code fragment that adds an indexed entry from a7 to a1, then adds the memory at a6 to d2, then merges 49 into d1, then merges 78 into d1.
- `render_scoreboard_and_check_match_end`: Reads three bytes from a data record selected by an index derived from offset 6 of the structure in a4, converts each to decimal digits (tens and units as ASCII, space for zero tens) and writes them into a display buffer at precomputed screen offsets.
- `read_keyboard_input_line`: Fills a 14-byte buffer with spaces, then loops reading the CIAA serial data register for keyboard input; new characters are stored into the buffer up to 15 entries, backspace (125) removes the last character by replacing it with a space, and enter (119) null-terminates the buffer and returns.
- `frag_movem_lea_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads 255 into d0, then loads 5 into d1, then loads 0 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `check_conditions_set_disk_flag`: Verifies that three fields in the structure pointed to by a6 equal 1200, 1, and 0 respectively; if all match, it clears a global longword, calls a subroutine with computed addresses derived from negative offsets into the structure and fixed constants, then checks bit 6 of a byte near the stack frame.
- `initialize_structure_fields`: Stores pointer values from a0 and a1 into specific offsets of a structure indexed by d0 in a2, writes a constant longword, clears a word, stores two negative word values, and saves a word from d1 at another offset.
- `swap_table_bytes_randomly`: Loops 4096 times, reading a seed value from a global variable masked by a table size minus one to select two indices, then swaps the bytes at those two positions in a lookup table.
- `clear_global_tables`: Initializes a global word to zero and another to a constant, then clears byte fields at offset 6 of 64 ten-byte entries, and finally zeroes eight consecutive words in a separate global area.
- `reset_match_render_state`: Clears eight word fields at offset 322 in a4, initializes five sprite entries with 32000-byte spacing, zeroes color and scoreboard tables, copies palette data into the sprite structure over 16 frames with delay loops, clears CIAA fire-button bits, and sets four sprite pointers with index values of one.
- `initialize_match_pairing_and_dispatch`: Clears a 32-entry longword table, then scans a 64-entry structure of 10-byte records starting at a fixed address, counting entries whose byte at offset 6 is nonzero and storing their indices into the cleared table.
- `select_display_mode_and_wait`: Calls a setup routine, then sets up display parameters (values -1, 0 or 4 in d0, various slot indices in d1, and duration 6 in d2) with string-table pointers before calling a display routine.
- `frag_moveq_lea_clr_dbra_rts`: Short code fragment that loads 63 into d7, then loads the address of a location in the code into a0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `assign_joystick_directions_to_players`: Calls a setup routine, then checks whether the sum of byte offsets 6 from two global pointers equals 4.
- `initialize_display_with_joystick_wait`: Calls a setup routine with parameters from two data tables, then conditionally swaps two global pointers based on a flag and calls a display-copy subroutine for each pointer using a byte at offset 8 as a parameter.
- `copy_and_format_string`: Copies 16 bytes from a source pointer into a local buffer, divides a value by 10 to produce two ASCII digit characters appended with a space separator, then calls another routine to output the formatted string.
- `copy_entry_pair_to_buffer`: Reads an index from one global structure and a second index from another, compares them for equality with wraparound at 11, uses each index to compute offsets into two separate tables, then copies pairs of longwords and words from those table positions into a destination buffer.
- `compute_pairs_and_shuffle_table`: Sets a global flag to 2, then loops over a count from a global variable, reading two bytes from one table, converting them to offsets by subtracting 1 and multiplying by 10, calling a comparison routine on the resulting pointers, dividing the result by 10 and adding 1 to store a byte into a second table.
- `compare_two_object_priorities`: Compares two objects pointed to by a2 and a3 by reading their priority bytes at offsets 8 and 9, using multi-level tie-breaking with summed and doubled values.
- `handle_settings_menu_input`: Reads input through two helper routines in a loop, dispatching on menu index values 0 through 5 and 19 to adjust settings stored at offsets 66, 94, 96, 98, 122, and 126 of the structure pointed to by a6.
- `initialize_six_sprite_slots`: Loops six times to initialize sprite entries in the structure pointed to by a4.
- `parse_two_digit_number`: Reads three values by calling another routine; if the first value is between 6 and 15 inclusive, it subtracts 6 to form a tens digit, then reads a second value in the same range to form a ones digit, combines them as tens times 10 plus ones, and returns the result in d1.
- `process_sprite_selection_input`: Calls a setup routine, checks a flag in d5, then indexes into a global table by shifting the value at a5 left by 4 bits to compute an offset and calls a color-copy routine.
- `initialize_sprite_display_pointers`: Calls a color-copy routine with index 0, then loads two base addresses into a0 and a1.
- `checksum_table_and_set_flag`: Sums 48 consecutive 16-bit words starting at offset 72 of a table addressed via a PC-relative reference.
- `compute_sprite_corner_positions`: Indexes into a global table by shifting d0 left by 4 and copies eight bytes into a local buffer, then calls a position-and-size computation routine four times with different pairs of words from that buffer combined with d1 as a fourth argument.
- `compute_sprite_position_and_size`: Computes a screen position by multiplying d1 by 40 and adding an offset derived from d0, then determines a quadrant code by comparing absolute differences of coordinate pairs in d2/d3 against d0/d1.
- `copy_color_triple_entries`: Copies seven groups of three consecutive 16-bit words from a source table at offset 1152 in a global data area (addressed via d0) into a destination grid starting at offset 840 in the same global table, advancing both pointers by 16 bytes per iteration.
- `wait_for_joystick_release_with_delay`: Calls a setup routine, then loads two pointers from a table via a5 and calls a display-copy subroutine twice with different parameters.
- `setup_menu_with_scroll_navigation`: Clears a global word variable, calls several setup subroutines including one that draws language menu labels and another that initializes sprite pointers.
- `draw_language_menu_labels`: Calls another routine four times in sequence to draw text labels for DEUTSCH, ENGLISH, FRANCAIS, and ITALIANO. Each call passes a PC-relative string pointer in a0, a row index in d1 (2 through 5), and a character count of either 12 or 6 in d2.
- `copy_menu_entries_conditionally`: Reads a language index from a global variable and copies menu entry data from a source table to four destination offsets spaced 16 bytes apart.
- `frag_move_rts`: Short code fragment that copies an indexed entry from a0 to the memory at an offset from a1 (3 times in a row), then returns.
- `process_input_and_update_selection`: Processes input by reading the CIAA serial data register for key codes, dispatching actions based on a mode byte: cycling a selection state through three phases (incrementing or decrementing counters at offsets 6 and 7 of a record), incrementing or decrementing a word counter at offset 4 with wraparound at 12 and 0, adjusting a pointer by plus or minus 10 within bounds, or resetting all 64 entries in a table.
- `decrement_type_two_counters`: Loops over 64 entries of a 10-byte-per-entry table.
- `decrement_type_one_counters`: Loops over 64 entries of a 10-byte-per-entry table.
- `process_object_records_by_range`: Loads a global pointer and compares it against three address thresholds to select different processing paths.
- `frag_cmpi_bne_beq_dbra_rts`: Short code fragment that compares the memory at an offset from a4 with 200, then branches if the last result was not zero, then compares the memory at an offset from a4 with 200, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `format_score_display_string`: Reads a type byte at offset 6 of the structure in a1 and selects two control bytes (either 252/253 or 254/255) along with a score value from a global variable.
- `initialize_five_sprite_pointers`: Loops five times to set up sprite entries in the structure pointed to by a4.
- `frag_movem_bra`: Short code fragment that saves registers on the stack, then jumps to another point in the code.
- `select_and_copy_display_data`: Counts non-zero bytes in a buffer pointed to by a0, derives an index from the count, computes a source address using multiplication and addition offsets into two global tables, then calls a copy routine three times with different source and destination pointer pairs (base, base plus 32768, and base plus an address) to transfer display data.
- `scatter_bytes_by_index_table`: Reads a list of indices from the buffer in a0 until a zero terminator, looks up each index in a byte table pointed to by a3, multiplies the result by 12 to form an offset into the structure in a6, and copies 11 consecutive bytes from that source location into the destination buffer in a1 at stride 40.
- `copy_six_byte_record_pair`: Multiplies d1 by 6 to index into a global table and adds d2 as an offset into another source location, then copies a longword followed by a word (six bytes total) from the source to the indexed destination.
- `smooth_color_values_from_table`: Iterates over a 16-by-7 grid of color entries starting at offset 840 in a global table, adjusting three 16-bit values at offsets 6, 10, and 14 of each entry toward targets from a separate table using the nibble-adjustment routine, with a 2047-iteration delay loop between each row.
- `adjust_nibbles_toward_target`: Compares each of three nibbles (bits 0-3, 4-7, and 8-11) of d0 against the corresponding nibble of d1; if they differ, increments or decrements the d0 nibble by one toward the d1 value.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `smooth_color_values_to_constant`: Iterates over a 16-by-7 grid of color entries starting at offset 846 in a global table, adjusting three 16-bit values at offsets 0, 4, and 8 of each entry toward the constant value 512 using the nibble-adjustment routine, with a 2047-iteration delay loop between each row.
- `initialize_and_smooth_display_state`: Copies color words from two source tables into a destination buffer, then iterates over a 16-by-32 grid adjusting values toward constant 512 and writing results to both a local table and offset 384 of the structure in a4, with additional smoothing passes on smaller arrays; finally tests bit 6 at offset 2 of the structure in a4 and conditionally initializes fields at offsets 84, 116, 64, 102, and 88.
- `copy_indexed_word_records`: Reads a word index from offset 4 of the structure in a1, uses it to look up a byte in a small table and multiply by 6 for one source address, and multiplies the original index by 10 for another.
- `read_keyboard_input_into_buffer`: Waits until the CIAA serial data register is not equal to 219 (break), then fills a 16-byte buffer pointed to by a global pointer with spaces.
- `frag_moveq_move_subi_bmi_lea_rts`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then subtracts 127 from d0, then branches if the last result was negative, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then returns, then loads 0 into d0, then returns.
- `frag_move_moveq_dbra_rts`: Short code fragment that copies d1 to the stack, then loads 255 into d1, then loops back while counting down d1, then loops back while counting down d0, then copies the top of the stack to d1, then returns.
- `read_joystick_port_state`: Tests bit 6 of the CIAA interrupt request register; if set, it reads a byte from the pointer stored in a global variable, splits it into two nibbles (high and low) into d5 and d6, advances the pointer, and stores it back.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rte`: Short code fragment that copies 112 to the memory at an offset from a4, then returns from the exception.
