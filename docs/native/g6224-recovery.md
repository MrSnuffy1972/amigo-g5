# Game 6224 (Football Tactician v1.02 (1992-02-13)(Talking Birds)[h ATX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06224). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (904032 top-level bytes in 74 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 20 of 20 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 747 of 747 named (0 author symbols), 747 of 747 described (246 by rule, 375 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 9357 of 9357 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 28640 of 28640 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 526573 |
| code | 114920 |
| data | 186575 |
| padding | 17084 |
| unused | 58880 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Run | 6 | 235 | 18 |
| Type | 2 | 117 | 2 |
| ShortCut | 2 | 243 | 10 |
| dir | 3 | 156 | 13 |
| cls | 2 | 20 | 1 |
| Disk-Validator | 1 | 386 | 1 |
| Football Tactician v1.02 (1992-02-13)(Talking Birds)[h ATX].adf:football | 1 | 21636 | 310 |
| icon.library | 15 | 1460 | 109 |
| info.library | 25 | 2994 | 181 |
| diskfont.library | 15 | 1021 | 75 |
| Football Tactician v1.02 (1992-02-13)(Talking Birds)[h ATX].adf:anthrox | 2 | 25 | 1 |
| Football Tactician v1.02 (1992-02-13)(Talking Birds)[h ATX].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 227 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 93 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |

## Cases handled

- 21 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Football Tactician v1.02 (1992-02-13)(Talking Birds)[h ATX]/Football Tactician v1.02 (1992-02-13)(Talking Birds)[h ATX].adf:c/Run: Imploder (xfd) stream found by ancient scan (2376 -> 2568 bytes) but only 0 of 2 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Run

- `frag_movem_movea_jsr`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then calls another routine.
- `release_memory_blocks`: Releases memory blocks through the system FreeMem entry in a loop, writes a fixed value, and ends with a Permit call that re-enables multitasking.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `process_two_items_via_callbacks`: Initializes a counter in d5 to zero and loops twice, each iteration calling a function through a pointer in a4 three times while advancing an address register by 165 bytes between the first two calls.
- `process_items_via_callback_loop`: Doubles d0 and tests its sign; if negative it enters a loop that calls a helper routine, checks for zero, reads a word into d6, calls through the pointer in a4, then accumulates values by repeatedly calling the helper, adding results to an index in d2, and storing a value from a1 into a table at a3 indexed by d2.
- `frag_beq_movea_bsr_bra`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_cmpa_beq_move_subq_bne_rts`: Short code fragment that compares a2 with a6, then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to the memory at a1 (advancing a1) (4 times in a row), then subtracts 2 from d0, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d0, then returns.
- `decode_arithmetic_coded_block`: Decodes an arithmetic-coded data block by reading a 16-bit literal count, two frequency parameters, and a low-byte flag from a table pointed to by a4.
- `frag_moveq_add_bne_move_addx_dbra_addq`: Short code fragment that loads 2 into d7, then adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d0 and the extend flag to d0, then loops back while counting down d7, then adds 6 to d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_arithmetic_coded_token`: Initializes a bit counter to 2 and a table index to 0, then decodes an arithmetic-coded token by reading bits from the backward-growing buffer in a0 via shift-and-refill loops.
- `frag_add_bne_move_addx_bra`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_arithmetic_bitstream`: Reads bits sequentially from a backward-growing bit buffer pointed to by a0, using them as arithmetic-coding decisions against cumulative probability values stored in a global table indexed via d3.
- `decode_rle_block_copy`: Decodes an RLE-compressed block by reading a control byte, expanding run-length or literal bytes into a circular buffer pointed to by a3 with wraparound via a2 and d4, then copies the decoded data from a2 back through a1 in four-byte chunks until the source pointer reaches a6.
- `frag_move_movem_bra`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### ShortCut

- `run_installer_from_workbench`: Program entry that checks whether the task has a CLI and, when it was started from Workbench, fetches the startup message.
- `run_shortcut_main_loop`: Opens a file by trying two filename strings in sequence, reads its entire contents into an allocated memory buffer after determining the file size via seeking, then calls several sub-routines to process it and enters a message-waiting loop before cleaning up.
- `frag_mulu_subq_addi_movea_move_jsr_rts`: Short code fragment that multiplies d0 by 8 (unsigned), then subtracts 4 from d0, then adds 316 to d0, then copies d0 to a0, then copies the memory at a0 to d1, then copies a fixed memory address to d2, then copies d2 to d3, then copies a fixed memory address to a6, then calls another routine, then returns.
- `open_application_window`: Calls intuition.OpenWindow with a NewWindow structure from the code segment, stores the returned window pointer in a global variable, then calls intuition.SetWindowTitles to set its title.
- `call_close_window`: Wrapper that calls the intuition library function CloseWindow and returns its result to the caller.
- `build_menu_strip_entries`: Loops over a count stored in a global byte, building 54-byte menu item structures in a linked list at a global pointer: each entry is initialized with type 1, position computed as the index times 10, dimensions 10 by 86, a label character derived from 'A' plus the index, and a pointer copied from a table of eight-byte entries.
- `call_clear_menu_strip`: Wrapper that calls the intuition library function ClearMenuStrip and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `count_hash_delimited_strings`: Scans a buffer pointed to by a global pointer for bytes equal to 35 (hash character), replacing each found hash with a null terminator and storing the string start address into a table of long-word pointers.

### dir

- `frag_movem_bsr_movea_rts`: Short code fragment that copies several registers to or from memory, then calls another routine (7 times in a row), then copies a fixed memory address to a7, then returns.
- `frag_clr_lea_movea_jsr_move_beq_rts`: Short code fragment that clears d0, then loads the address of a fixed memory address into a1, then copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `frag_tst_beq_movea_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a1, then copies a fixed memory address to a6, then calls another routine, then returns.
- `frag_movea_jsr_move_beq_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `lock_dos_lock_call`: Saves registers d0 and a0 on the stack, adds a global offset to a0 then decrements it by one and writes a zero byte at that address.
- `frag_move_beq_movea_jsr_rts`: Short code fragment that copies a fixed memory address to d1, then branches if the last result was zero, then copies a fixed memory address to a6, then calls another routine, then returns.
- `examine_and_copy_filename_path`: Calls dos.Examine on a file handle stored in a global, passing a FileInfoBlock buffer.
- `write_escape_sequences_to_buffer`: Loops calling another routine that returns a status in d0, exiting when it returns zero.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `frag_lea_move_bne_suba_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 32 to the memory at a0 (advancing a0), then copies 8 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `format_number_as_decimal_digits`: Converts a 32-bit value in d0 into an ASCII decimal string by repeatedly dividing it by eight divisor values loaded from a table at a fixed address.
- `frag_move_sub_movea_jsr_rts`: Short code fragment that copies a fixed memory address to d1, then copies 288 to d2, then copies a fixed memory address to d3, then subtracts 288 from d3, then copies a fixed memory address to a6, then calls another routine, then returns.

### cls

- `open_dos_library`: Opens the DOS library through a function pointer stored in a global and calls a library entry on the result, returning the outcome of a second call or a fixed code of twenty when a flag is set.

### Disk-Validator

- `initialize_match_state`: Initializes match state by writing player number digits into a display buffer, resetting counters at offsets 664, 680, 728, and 764 in a global structure, then iterates over a range of entries to set sentinel values and compute bitmask fields including shift amounts and word indices for each entry.

### Football Tactician v1.02 (1992-02-13)(Talking Birds)[h ATX].adf:football

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `init_match_data_pointers`: Initializes a match state structure by reading team data from a global pointer: checks a two-byte identifier and version byte, extracts a half or period value, scans a table of four-byte entries to find the maximum word value, then computes a base address into a player or lineup array using that maximum multiplied by 48 plus an offset derived from another field.
- `update_audio_channels_and_dma`: Loops over four entries spaced 32 bytes apart in a source table, advancing each entry's word at offset 0 by the signed byte at offset 12, then writes position and pointer fields into a chip register block.
- `process_match_event_data`: Loops over four event slots, reading 4-byte records from a data buffer indexed by a current position counter and a sub-index stored in the game state at offset 20 of a6, then dispatches on each record's command byte to update sprite properties, CIAA_PRA fire-button bits, and match-state fields.
- `setup_display_entity_from_template`: Clears bit 15 of the structure pointed to by a2, copies eight longs from a pointer array if non-null, then reads a template entry (32-byte stride) from a global table indexed by byte at offset 3.
- `frag_lea_ext_asl_move_rts`: Short code fragment that loads the address of a location in the code into a4, then sign-extends d4, then shifts d4 left by 1, then copies an indexed entry from a4 to the memory at an offset from a1, then returns.
- `update_animation_state_entries`: Iterates four entries spaced 32 bytes apart starting from a table in program data, checking byte 26 of each entry.
- `process_animation_frame_sequence`: Processes three sequential animation frame stages for an entity indexed by the byte at offset 3 of the structure in a2, computing per-frame values from lookup tables via a3 and writing results to offsets 8, 6, and 28 of the output structure in a1.
- `allocate_buffers_initialize_match`: Allocates two large memory blocks for display planes and match data, installs a custom COP1 jumper, configures blitter registers, enables interrupts, initializes match state variables including timers and screen coordinates, generates a random value from the time-of-day clock, and enters a main dispatch loop that processes input events by comparing codes against a table of handlers.
- `initialize_match_display_state`: Sets a global word to 6, calls several routines to free memory and reinitialize the display, waits for mouse button press with a counter of 50000, then sets another global word to 30.
- `initialize_display_and_sprite_data`: Stores a pointer into a global, sets a word to 552, loads sprite and bitmap pointers, computes an offset by multiplying by 40 then shifting left 3, calls a sprite-copy routine with those pointers, sets bit 0 of a flag byte, writes 70 to a hardware register, clears the CIAA serial data register, calls two more routines, restores the saved pointer, clears the flag bit, and calls a final cleanup routine.
- `dispatch_menu_keypress`: Computes a bitmap pointer by subtracting 32000 from a global address, calls two subroutines with it, clears the CIAA serial data register, then compares the returned byte against 'P' and 'Q' to branch to different handlers; for other values it loads an alternate global pointer, calls a subroutine, and branches away.
- `dispatch_info_menu_page`: Computes a bitmap pointer by adding 32000 to a global address, calls two subroutines with it, clears the CIAA serial data register, then checks for key codes 'P' and 'Q'. Depending on the key pressed, it loads one of several text message pointers (referencing soccer classics and game information) into a global variable and calls a display routine to render the selected page.
- `dispatch_menu_selection_index`: Calls a routine that returns a value in d0, masks it to 8 bits, saves registers d0-d7 and a1-a6 on the stack, then calls a second routine with d0 as argument and d1 set to 10.
- `frag_movea_bra`: Short code fragment that copies an address to a0, then jumps to another point in the code.
- `load_screen_text_and_init`: Loads a base address into a0, restores registers d0-d7 and a1-a6 from the stack, clears a byte at offset 2 of the structure, sets d1 to 2 and loads a word from a global variable into d0, then calls two subroutines.
- `process_match_state_dispatch`: Reads a global match state variable and dispatches through a switch table, handling states 2, 3, and 4 by loading formation data from fixed tables into entity arrays, setting team identifiers and a state counter, then clearing player records in a loop of 29 iterations.
- `setup_match_teams_and_render_screen`: Reads two global team identifiers and returns immediately if either equals 99; otherwise stores them into global variables, sets a flag bit, initializes display buffers via a setup call, and conditionally loads team data by calling another routine with each identifier and an offset of 40 or 80.
- `initialize_match_screen_and_input`: Saves all registers, sets a display control word to 14, computes a source-buffer offset from a global value multiplied by 40 and shifted left 3, adds it to a chip-memory pointer, calls a screen-copy routine, then calls two additional setup routines and writes zero to the CIAA serial data register.
- `dispatch_screen_mode_handler`: Reads a global mode word and branches to one of several screen-setup paths: for modes 1, 2, or default it stores a display control value (7, 14, or 4) into a global word, computes a source-buffer offset by multiplying 6 by 40 then shifting left 3, adds that offset to a chip-memory pointer, sets up register pairs, and calls a screen-copy routine.
- `frag_move_movea_jsr`: Short code fragment that copies 0 to d0, then copies an address to a0, then calls another routine.
- `copy_strips_to_destination_offset_640`: Clears a global long and a word at offset 600 of the structure in a0, then copies five interleaved strips of 87 words each from a source buffer to a destination buffer starting at offset 640, with a row stride of 20 bytes across 5 outer passes.
- `frag_move_movea_jsr_2`: Short code fragment that copies 0 to d0, then copies an address to a0, then calls another routine.
- `copy_strips_to_destination_offset_644`: Clears a global long and a word at offset 600 of the structure in a0, then copies five interleaved strips of 87 words each from a source buffer to a destination buffer starting at offset 644, with a row stride of 20 bytes across 6 outer passes.
- `frag_move_movea_jsr_3`: Short code fragment that copies 0 to d0, then copies an address to a0, then calls another routine.
- `copy_strips_to_destination_offset_654`: Clears a global long and a word at offset 600 of the structure in a0, then copies five interleaved strips of 87 words each from a source buffer to a destination buffer starting at offset 654, with a row stride of 20 bytes across 6 outer passes.
- `frag_move_movea_jsr_4`: Short code fragment that copies 0 to d0, then copies an address to a0, then calls another routine.
- `copy_bitplane_rows_between_buffers`: Clears two longwords at the start of a global buffer, then copies interleaved 4-plane bitplane data between two chip-memory buffers using nested loops: an inner loop of 87 iterations copies single words at offsets 0, 8000, 16000, and 24000 with stride 40 bytes per row, while an outer loop of 6 passes advances both pointers by a cumulative offset.
- `load_tactics_screen_assets`: Loads multiple bitmap files via a file-loading routine with a size of 32000 bytes each, copies word data between two buffers in a nested loop (10 outer by 49 inner iterations at offsets 8000, 16000 and 24000 apart), then conditionally loads three additional bitmap files if a global flag bit is set, and finally sets two global state variables to one and zero.
- `frag_movea_btst_beq_bra_move_jsr_rts`: Short code fragment that copies an address to a0, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a3, then jumps to another point in the code, then copies a fixed memory address to a3, then copies 32000 to a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bra`: Short code fragment that sets bit 0 of a fixed memory address, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `render_team_rosters_with_name_entry`: Loops 21 times over team record structures spaced 512 bytes apart, copying each 20-byte name string into a display buffer and calling a sprite-drawing routine with either plane mode 11 (if the record's flag byte at offset 20 is nonzero) or mode 15.
- `handle_tactics_screen_input`: Initializes display state by setting global flags and either copying 7996 bytes of bitmap data from a source buffer to a destination or loading a file via disk I/O, then enters an input loop waiting for specific key codes.
- `run_player_rename_flow`: Manages the player renaming workflow by checking global flags to select between two data sources, rendering text strings for prompts such as "Procedure to rename a player" and club names like ARSENAL, polling for mouse button presses (scancodes 249 and 250) or keyboard input via CIAA, and copying selected player data records into a temporary buffer for editing.
- `clear_sprite_descriptor_block`: Calls another routine with index zero and a data pointer, then retrieves a table base address from a global variable.
- `update_animation_frame_counters`: Stores state value 18 into a global word, then loops: if a selection flag is nonzero it selects an entity record using a global index shifted left by 9 bits and increments the byte at offset 180 of that record (wrapping to zero when it exceeds 7), otherwise it increments the byte at offset 181 with the same wrap.
- `copy_team_sprite_bitmaps`: Sets a global state word to 19, then copies two blocks of sprite bitmap data (a larger block of 7 rows by 10 columns and a smaller block of 1 row by 10 columns) from a source buffer at a fixed offset into a destination buffer whose base address depends on bit 0 of a global flag, copying four words per row spaced 8000 bytes apart with a stride of 40 bytes.
- `select_and_render_sprite_entry`: Tests bit 0 of a global flag and returns if set, otherwise stores 21 into a state variable and calls another routine.
- `set_state_value_conditionally`: Stores the constant 21 into a global word at offset 39D20, then tests a global word; if it is nonzero the routine returns immediately.
- `frag_move_jsr_cmp_bne_rts`: Short code fragment that copies 22 to a fixed memory address, then calls another routine, then compares d0 with 250, then branches if the last result was not zero, then returns.
- `load_and_copy_bitmap_data`: Tests bit 0 of a global flag; if clear it stores 32000 into a global variable and calls another routine to open a file, otherwise it copies 8000 bytes from one of two source buffers (selected by whether d2 is less than 12) into a destination buffer.
- `frag_lea_lsl_adda_movea_mulu_clr_move_j`: Short code fragment that loads the address of a fixed memory address into a0, then shifts d2 left by 4, then adds d2 to a0, then copies a fixed memory address to a1, then copies a fixed memory address to a2, then multiplies d3 by 40 (unsigned), then clears d2, then copies d3 to d2, then calls another routine, then returns.
- `copy_sprite_template_and_blit`: Copies three longwords and a zero terminator byte from a template table indexed by d2 shifted left by 4 into a global buffer at offset 3A930.
- `copy_dynamic_block_to_destination`: Selects a source pointer from one of two global pointers based on bit 0 of a flag, then computes a source offset from the first argument and a destination offset from the second argument plus 8960.
- `frag_move_movea_jsr_bsr_rts`: Short code fragment that copies 26 to a fixed memory address, then copies 0 to d0, then copies an address to a0, then calls another routine (3 times in a row), then returns.
- `draw_three_sprite_layers`: Stores 27 into a state variable at offset 39D20, then calls another routine three times in succession with the same source template pointer and destination pointers from globals but different sizes: 640, 1120, and 1600 bytes respectively.
- `initialize_and_fill_entry_pool`: Sets a global word to 1792 and stores 28 into a state variable.
- `fill_entry_pool_with_alternate_data`: Calls another routine, stores 29 into a state variable, complements a global word in place each iteration, and loops while a counter at offset 2A752 is less than or equal to 119.
- `update_entity_state_fields_in_loop`: Stores 30 into a global word, calls another routine to clear registers, then loops 440 times over a table of 64-byte records.
- `reset_entity_fields_for_state_seven`: Stores 31 into a global word, calls another routine to clear registers, then loops 440 times over a table of 64-byte records.
- `promote_low_rank_entries_to_nine`: Stores state value 32 into a global word, then iterates over up to 440 entries of a 64-byte-stride table starting at a global base.
- `increment_selected_entry_counters_2`: Stores 33 into a state variable, then loops while a counter at offset 2A752 is greater than or equal to 12.
- `scan_table_for_matching_entry`: Iterates up to 21 entries of a table with stride 512 bytes, checking each entry's byte at offset 150 for a non-negative value; for each qualifying entry it calls another routine to obtain an index into a second table (stride 64), reads the byte at offset 47 of that record and requires it to equal 99, then divides the index by 20 and compares the quotient with the current iteration counter.
- `advance_pseudo_random_number_generator`: Reads the CIAA time-of-day low register and adds it to a global long seed, then iterates five times multiplying the seed by 5 and adding an address.
- `accumulate_statistics_into_team_records`: Stores 35 into a global word, calls another routine to clear registers, then loops 21 times over a table of 64-byte records summing the word at offset 18 of each record.
- `conditionally_draw_team_graphics`: Stores state value 36 into a global word, then reads two global values at offsets 42 and 44.
- `initialize_match_lineup_entries`: Loops 11 times over a lineup table at a fixed base address, reading two bytes per entry (team index and player number), calling a helper routine twice to process each field with constants 16 and 37, then checking a flag at offset 20 of two separate tables indexed by those values to set or clear bit 0 of a global status byte.
- `prepare_and_copy_two_sprite_blocks`: Reads a byte from a global at offset 39C77, adds 48 to it, stores the result followed by a zero terminator into a buffer at offset 3A930, then calls another routine with size 666.
- `reset_match_state_and_parse_lineup`: Sets a global word to 40, loads a tactics filename string, and calls another routine.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `manage_season_fixture_display_state`: Loads a pointer from a global address, calls a routine on it, then initializes display state by clearing a global word at offset 39F90 and setting another global to zero.
- `initialize_match_scene_state_3`: Sets a global state word to 42, clears several global words, then computes a table offset by multiplying a global index by 768 and checks it against a bound; if out of range it toggles a flag and returns.
- `update_comparison_counters_in_structures`: Stores 43 into a global word, reads two global bytes into d1 and d2, adds them to byte fields at offsets 164 and 165 of the structure in a0 and offsets 169 and 170 of the structure in a2, then increments byte 160 in both structures.
- `initialize_entry_table_and_find_minimum`: Stores 44 into a global variable, then loops 21 times to initialize a table of 4-byte entries at a fixed address, writing an incrementing index byte at offset 0, a byte from a source structure with stride 512 at offset 1, and zeroing offsets 2 and 3.
- `copy_bitmap_data_to_display_buffer`: Stores 45 into a global variable, then tests a flag; if nonzero it copies from one source pointer, otherwise from an alternate source.
- `clear_display_buffer_regions`: Computes two pointers from a global base address adjusted by d0 shifted right by 2, then loops 32 times writing zero bytes at eight offsets (four per pointer, spaced 8000 apart) across 10 rows with stride 1 between columns and 30 added to one pointer while subtracting 50 from the other.
- `initialize_match_scene_state_2`: Sets a global state word to 47, clears nine display parameter words, initializes scroll-related globals, computes clamped camera offsets from two position values by shifting right 4 and subtracting 60, then draws two sprite blocks via helper calls with bit 0 of a flag toggled between them.
- `handle_match_scene_transitions_2`: Sets a global state word to 51, clears a secondary counter, initializes four display parameter words at a structure offset, then repeatedly waits for input or a timer before transitioning between match scenes by copying one of two global values into a display selector and setting it to 25.
- `adjust_sprite_state_bytes`: Calls a routine with values 90 and 26, then if bit 0 of a global flag is set calls four more routines and stores constants 275, 56, 56, and 91 into global variables.
- `check_counter_and_process_sprite`: Reads the low byte of a global counter and compares it against a threshold derived from another global (offset by 80 decimal, shifted right by 3); if the counter is not below that threshold it returns immediately.
- `process_sprite_interaction_pair`: Checks that a flag at offset 20 of the structure in a0 is zero, then loops over sprite descriptors indexed through a table in a3, looking for one whose byte at offset 42 is at least 7 and another whose byte at offset 29 equals 8.
- `frag_cmpi_bne_rts`: Short code fragment that compares a fixed memory address with 46, then branches if the last result was not zero, then returns.
- `copy_structs_and_refresh_display`: Copies three longwords and a zero byte from the structure in a2 into a global buffer at offsets 14 through 26, then copies three longwords and a zero byte from the structure in a5 into offsets 28 through 40 of the same buffer.
- `set_state_and_compute_offset`: Stores 49 into a global state word and calls a positioning routine with arguments 180 and 27.
- `set_state_and_clear_offset`: Stores 50 into a global state word and calls a positioning routine with the current value of a global variable, argument 28, and zero in d5.
- `handle_match_scene_transitions`: Sets a global state word to 51, clears a secondary counter, initializes four display parameter words at a structure offset, then repeatedly polls an input routine until it returns 250 and the state word reaches zero.
- `initialize_display_parameters`: Calls another routine, then stores four word values (79, 230, 57, 113) into consecutive offsets of a structure at address 264B6.
- `reset_match_scene_state`: Sets a global state word to 6, calls a routine with index zero and a data pointer, clears that data area, resets the state word to zero, sets a counter to 20, saves and clears bit 0 of a flag word, then calls multiple sub-routines to reinitialize subsystems including stopping music, copying sprite data, resetting bitmap pointers, and clearing display buffers.
- `copy_descriptor_and_select_source`: Stores 53 into a global state word, toggles bit 0 of a flag around two calls to another routine, then tests a global word and branches based on bit 0 of two different status flags.
- `compute_adjusted_scroll_offsets`: Loads two global bytes, adds 5 to each, and stores the results into two consecutive word-sized globals.
- `frag_move_bclr_bsr_rts`: Short code fragment that copies 54 to a fixed memory address, then copies 60 to a fixed memory address, then clears bit 0 of a fixed memory address, then copies a fixed memory address to d0, then calls another routine, then returns.
- `compute_camera_scroll_positions`: Stores 55 into a global state word, clears bit 0 of a flag byte, then reads two three-byte coordinate pairs from separate tables and selects a display mode based on a global value compared against 41 and 81.
- `clear_and_initialize_two_sprite_blocks`: Clears two sprite data blocks by zeroing five entries per block across four rows with a stride of forty bytes, then for each block loads two word values from global variables and calls a subroutine on each to process associated word values, storing the results into a structure at offset 0 and offset 4 with a terminator byte at offset 8, before calling another routine with the structure pointer and a size parameter.
- `clear_and_load_sprite_sets`: Clears two sprite bitmap areas by zeroing four 32768-byte blocks each across five interleaved rows, then loads sprite data from global word values using a helper routine and stores results into a structure at offset 3A930, populating pointer and size fields for each set.
- `clear_four_planes_and_display_value`: Loops four times writing zero to four longwords spaced 8000 bytes apart starting from a global pointer plus offset 4324, advancing by 40 bytes each iteration.
- `clear_wider_planes_and_display_two_values`: Loops four times writing zero to eight words (a longword plus an adjacent word) spaced 8000 bytes apart starting from a global pointer plus offset 4604, advancing by 40 bytes each iteration.
- `dispatch_match_event_type`: Reads two bytes from each of two team data structures at offsets 180 and 181, stores them into globals, then dispatches on a match event code returned by another routine using a large comparison chain covering values such as 4 through 7, 34 through 56, and others.
- `process_foul_card_event`: Selects a foul message text pointer and a player-name pointer based on two flag bits (clearing one flag after use), displays a five-line scrolling text via a text-display routine, copies the selected message into a global display buffer at offset 3A930 along with three words from a secondary data source, then calls sprite-copy and screen-update routines twice.
- `initialize_display_with_block_five`: Stores 65 into a global state word, then calls a block-copy routine with d2 set to 5 and d3 cleared.
- `initialize_display_with_block_nine`: Stores 66 into a global state word, then calls a block-copy routine with d2 set to 9 and d3 cleared.
- `frag_btst_beq_cmpi`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 46, then branches if the last result was zero.
- `register_text_and_initialize_display`: Registers text from a global buffer at address loaded into a0 with type code 14 and an offset of 4 added to a base word.
- `conditionally_initialize_display_block`: Calls a positioning routine using a global variable as the first argument and 60 as the second.
- `frag_bset_btst_beq_cmpi_jsr_movea_addi`: Short code fragment that sets bit 0 of a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 46, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a1, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `process_match_event_state`: Dispatches match event processing based on a global state word, branching into ranges for different event types (foul, goal, miss, penalty, injury).
- `select_tactics_entry_and_refresh_display`: Selects between two data tables based on whether d1 is less than 22; if not, indexes the second table by shifting d1 left by four.
- `frag_move_lea_dbra_movea_rts`: Short code fragment that copies a6 to the stack, then copies d6 to the stack, then loads the address of a fixed memory address into a6, then copies 53 to d6, then copies 32 to the memory at a6 (advancing a6), then loops back while counting down d6, then copies the top of the stack to d6, then copies the top of the stack to a6, then returns.
- `sum_attribute_bytes_from_structure`: Stores 75 into a global variable, calls another routine, then reads the byte at offset 32 of the structure in a0 as an initial sum.
- `sum_attribute_bytes_below_threshold`: Stores 74 into a global variable, then loops from index 1 to 10 reading bytes from a table in a5 and using each as an offset shifted left by six into a structure pointed to by a6.
- `frag_movea_lea_bsr_move_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a5, then calls another routine, then copies d4 to a fixed memory address, then copies a fixed memory address to a6, then loads the address of a fixed memory address into a5, then calls another routine, then copies d4 to a fixed memory address, then returns.
- `copy_sprite_planes_and_register_text`: Sets a global flag to 76, initializes a sprite descriptor table, then copies two blocks of five interleaved four-plane sprite descriptors (each plane row spaced 8000 bytes apart, descriptor stride 40 bytes) from the same source region to two separate destination regions within the chip memory buffer.
- `generate_random_value_modulo_fifteen`: Stores 77 into a global variable, reads the CIA Time of Day Low register and adds it to a global seed.
- `generate_random_value_modulo_thirty_two`: Reads the CIA Time of Day Low register and adds it to a global seed, then applies five iterations of multiply-by-5-plus-constant hashing.
- `generate_random_value_modulo_sixty_four`: Reads the CIA Time of Day Low register and adds it to a global seed, then applies five iterations of multiply-by-5-plus-constant hashing.
- `generate_random_value_modulo_hundred`: Stores 78 into a global variable, reads the CIA Time of Day Low register and adds it to a global seed, then applies five iterations of multiply-by-5-plus-constant hashing.
- `generate_random_value_in_caller_range`: Stores 79 into a global variable, reads both the CIA Time of Day Low register and the CIA Serial Data Register, adds both along with d1 to a global seed, then applies five iterations of multiply-by-5-plus-constant hashing.
- `compute_hash_from_timer`: Stores a command code into a global variable, reads the CIA time-of-day low register and adds it to a global seed value.
- `compute_hash_with_keyboard_input`: Stores a command code into a global variable, then compares two byte arguments; if they are equal it returns immediately, and if the second is less than the first it returns that value directly.
- `advance_display_frame_counter`: Stores 82 into a global state word, then checks whether a global counter is at least 94 and its bit 0 is clear.
- `increment_frame_and_cycle_counter`: Stores 83 into a global state word, then checks whether a status bit is set and a comparison value differs from 46.
- `display_halved_global_word_value`: Stores 84 into a global variable, reads a word from a global address, shifts it right by one, and passes it to a number-conversion routine with type 10.
- `initialize_sprite_descriptor_and_copy`: Stores 85 into a global state word, then if a status bit is set it selects a 32-byte descriptor slot from a table at a global base address, writes the input index to offset 14 and the constant 268 to offset 12, computes the input index multiplied by 160 and stores the result as a longword at offset 4.
- `adjust_counter_and_update_descriptor`: Stores 86 into a global state word.
- `copy_sprite_data_and_wait_raster`: Stores 87 into a global state word, then calls three copy routines in sequence: the first with a source buffer address, the second copying from a global pointer to that buffer, and the third copying between two other global pointers.
- `update_facing_direction_fields`: Stores a command code into a global variable, then loads two structure pointers from global variables.
- `frag_move_movea_tst_bne_lea_bra_rts`: Short code fragment that copies 89 to a fixed memory address, then copies a fixed memory address to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then jumps to another point in the code, then returns.
- `update_three_player_stance_bytes`: Sets a global state variable to 90, loads a base pointer from one of two global addresses depending on whether a byte at offset 20 of the first structure is zero (calling another routine and switching the state variable to 91 if it is), then loops three times.
- `handle_goal_kick_restart`: Stores 92 into a global state word, then if bit 0 of a flag is set clears it and calls a routine with parameters from globals.
- `compare_two_team_scores`: Reads a 16-bit global value, subtracts four times a byte at offset 3 of a nearby global (the home team's score), and compares the result against a 16-bit threshold; if the adjusted value exceeds that threshold it branches away.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `compare_team_scores_trigger_goal`: Stores 93 into a global word and sets bit 0 of a global flag, then compares two team score bytes; if they differ it stores 100 into one of two global words depending on which score is greater, toggling corresponding display bits at two other globals, then branches to another routine.
- `manage_goal_scorer_display`: Manages the display state for goal celebrations by checking a half-second timer against a threshold (adjusted by four if a team flag at offset 180 of the entity record equals one), then switching between two teams based on a status bit, incrementing a per-team counter, resetting the timer, and setting a match phase value.
- `compute_hash_and_adjust_position`: Stores 97 into a global state word, then reads two CIA chip registers (CIAA_TODLO and CIAA_SDR) and adds their values along with an existing global longword.
- `build_shot_message_display_block`: Stores 98 into a global state word and calls a display routine, then tests bit 0 of a status byte to choose between two source data pointers.
- `frag_move_add_subi_andi`: Short code fragment that copies 99 to a fixed memory address, then copies a fixed memory address to d0, then adds d0 to d0, then subtracts 1 from d0, then masks d0 with 31, then copies d0 to a fixed memory address.
- `conditionally_display_missed_message`: Tests bit 0 of a global flag and returns if clear.
- `frag_move_lea_bra`: Short code fragment that copies 100 to a fixed memory address, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_nop_move_addi_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code, then pauses for one no-operation step, then copies a fixed memory address to d0, then adds 4 to d0, then copies 3 to d1, then calls another routine (2 times in a row), then returns.
- `randomly_select_player_and_check`: Calls another routine to generate a random value, then tests bit 0 of a global flag.
- `frag_movem_lea_clr_move_lsl_adda_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then clears d1, then copies d0 to d1, then shifts d1 left by 8, then shifts d1 left by 1, then adds d1 to a0, then copies a0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `compute_table_entry_pointer`: Takes an index in the low byte of d0, multiplies it by 1280 (by shifting left 8 bits for one component and left 2 bits then adding the shifted value to get ten times that component), adds the resulting offset to a base table address loaded into a0, and stores the computed pointer into a global variable.
- `frag_move_movea_jsr_rts`: Short code fragment that copies 0 to d0, then copies an address to a0, then calls another routine, then returns.
- `frag_jsr_move_movea_rts`: Short code fragment that calls another routine, then copies 0 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then returns.
- `frag_move_movea_jsr_rts_2`: Short code fragment that copies 0 to d0, then copies a fixed memory address to a0, then copies an address to a1, then calls another routine, then returns.
- `render_weekly_fixtures_screen`: Sets a global screen-mode variable to 35, clears another global word, then draws three text panels via a shared panel-drawing routine using different string pointers and row offsets.
- `advance_week_fixture_loop`: Main loop reading joystick input to adjust a week counter between 1 and 41, then copying fixture data from a saved buffer into the active team structure at offset 16000, clearing per-team fields across 21 entries, populating match results via nested loops over teams and fixtures, restoring the saved buffer, and resetting the week number before returning.
- `copy_bitplane_data_blocks`: Copies six blocks of word data from two source bitplane buffers into a destination bitplane buffer, using interleaved row copying with 8000-byte stride offsets to handle chunky-to-planar or planar layout conversion.
- `conditionally_load_tactics_file_path`: Tests bit 0 of a global byte; if clear, copies one global pointer to another global variable, otherwise copies a different global pointer.
- `build_team_display_list`: Optionally copies a 7996-byte block between two global buffers, clears a display area with spaces, then loops 21 times to build team entries by copying sprite data from indexed tables and resolving player attributes through a lookup routine for each of twelve indices per team.
- `render_transfer_list_page`: Sets a global screen-mode variable to 25, clears three row counters, then loops over player entries from a source table, copying each player's name, club abbreviation, position code, form rating and value into a display buffer with space-padded fields.
- `copy_interleaved_words_first_block`: Copies 10 iterations of 4 interleaved 16-bit words (at offsets 0, 8000, 16000, and 24000) from a source buffer pointed to by the first global pointer with an offset of 5376 bytes into a destination buffer pointed to by the second global pointer, advancing both pointers by 40 bytes per iteration.
- `copy_interleaved_words_second_block`: Copies 10 iterations of 4 interleaved 16-bit words (at offsets 0, 8000, 16000, and 24000) from a source buffer pointed to by the first global pointer with an offset of 5378 bytes into a destination buffer pointed to by the second global pointer, advancing both pointers by 40 bytes per iteration.
- `copy_interleaved_words_dynamic_source`: Selects a source base offset of either 21504 or 21512 depending on whether the low byte of d4 equals 1, and computes a destination offset from d0 by shifting it left by 2 bits and adding 72.
- `copy_bitplane_data_blocks_2`: Performs five sequential block copies of word data between two chip memory bitplanes (one global pointer as source/destination base).
- `copy_word_blocks_between_bitmaps`: Copies word data from a source bitmap to a destination bitmap in an outer loop controlled by a global variable, advancing the destination offset by 1280 each pass.
- `compute_byte_sum_difference_and_display`: Sums bytes at offsets 32 through 46 of the structure in a0, then subtracts bytes at offsets 48 through 53 from that total.
- `display_word_from_structure_offset`: Reads a word from offset 20 of the structure in a0 and passes it to a number-conversion routine with type 10.
- `classify_entries_into_two_lists`: Clears two word arrays of 79 entries each, then iterates over 440 records of 64 bytes starting at a global table.
- `pick_random_entry_from_away_list`: Checks that a global counter does not exceed 39, then reads CIAA_TODLO to seed a linear congruential generator stored in a global variable (multiplied by 5 plus an address, repeated five times).
- `pick_random_entry_from_home_list`: Reads CIAA_TODLO to seed a linear congruential generator in a global variable (multiplied by 5 plus an address, repeated five times).
- `process_transfer_window`: Reads a player index from a lookup table using a row offset, computes a destination column by dividing that index by 20, then validates bounds against two team rosters before transferring data between them.
- `select_and_copy_display_variant`: Reads a global word selector and compares it against values 2 through 5 to choose one of four offsets (0, 26, 76, or 172 decimal) added to a base address in a0.
- `compose_transfer_display_entry`: Checks that two global long values are equal and returns early if not.
- `copy_bitmap_blocks_between_buffers`: Repeatedly copies rectangular blocks of 16-bit words between two chip-memory buffers using interleaved offsets (0, 8000, 16000, 24000) per row with a stride of 40 bytes, advancing the source pointer by 2 bytes between column passes.
- `blit_sprite_rows_to_bitmaps`: Repeatedly copies interleaved sprite word data from source bitmaps into destination bitmaps via four parallel 8000-byte-stride word copies per row, iterating over rows with a column-offset increment of two between passes.
- `copy_bitplane_tiles_to_screen`: Copies 16-bit tile data from two source bitplane memory areas into destination bitplane memory using interleaved word copies at offsets of 8000, 16000, and 24000 bytes across multiple row blocks.
- `copy_bitplane_data_between_buffers`: Repeatedly copies interleaved word data between two bitplane buffers, using four parallel word offsets (0, 8000, 16000, 24000 bytes) per row with a row stride of 40 bytes.
- `select_speed_text_pointer`: Reads a 16-bit global variable and compares it against 4 and 67 to select one of three text string addresses in a0, corresponding to the strings 'fast', 'normal', or 'slow'. It then loads coordinates 1780 and 9 into d0 and d1 and calls another routine to display the selected text.
- `select_commentary_mode_pointer`: Reads a 16-bit global variable and compares it against 46 and 44 to select one of three text string addresses in a0, corresponding to 'commentary', 'goals only', or 'highlights'. It then loads coordinates 2260 and 9 into d0 and d1 and calls another routine to display the selected text.
- `copy_team_sprite_bitmaps_2`: Calls another routine, then checks a global flag to choose between two destination bitplane buffers and copies a 120-row by 10-column block of word data from a source table into the selected buffer using four interleaved plane offsets.
- `decrement_timer_for_first_entity`: Reads an index byte from a global variable at offset 1179C, uses it to select a 64-byte record from the entity table pointed to by a global pointer at offset 39C8E, then decrements the signed byte at offset 42 of that record.
- `decrement_timer_for_second_entity`: Reads an index byte from a global variable at offset 117B2, uses it to select a 64-byte record from the entity table pointed to by a global pointer at offset 39C92, then decrements the signed byte at offset 42 of that record.
- `copy_longwords_and_word_blocks`: First copies 1999 longwords from a source buffer pointed to by a global pointer at offset 2AA80 to a destination at offset 2AA6C using post-increment addressing in a loop.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `copy_sprite_bitmaps_to_screen_buffer`: Checks a global flag and if clear, copies multiple interleaved 4-plane sprite bitmap blocks from two source chip-memory buffers into a single destination screen buffer at fixed offsets using nested loops that transfer words at 8000-byte plane strides.
- `process_match_input_and_camera`: Reads an input code from a global variable and dispatches on its value: code 250 triggers camera scrolling by computing a sprite index from a position variable, calling update_scroll_offset_and_invert_bitmaps and render_transfer_list_screen; codes in the range 97 to 102 set selection flags or call resolve_tackle_outcome_states.
- `update_scroll_offset_and_invert_bitmaps`: Increments a global frame counter and uses it with a scroll position value to compute new horizontal and vertical scroll offsets (scroll position minus 16, shifted right by 3); when the computed offset reaches 11 or more, the counter resets.
- `resolve_tackle_outcome_states`: Checks that a global word equals 2, then clears it and reads two indices from globals.
- `reset_flag_and_refresh_display`: Clears a global word at offset 73402 to zero, then calls three routines in sequence: one that copies data from a fixed source address to a destination buffer, one that processes display state, and one that blits graphics using two pointer tables loaded from globals.
- `dispatch_sprite_state_transitions_2`: Clears bit 0 of a global flag, computes an index from d2 by subtracting 16 and shifting right by 3, reads a byte from a lookup table at that index into a global word, then uses the value shifted left by 6 to locate a 64-byte sprite descriptor.
- `dispatch_sprite_state_transitions`: A conditional chain dispatches on values in d4 (ranging from 2 to 5) and d5 to set byte at offset 29 of the descriptor in a0 to specific constants such as 2, 3, 8, or 9.
- `search_table_and_update_descriptor`: Clears a global flag, calls a display routine, then scans up to 21 byte entries in a table at offset 73606 comparing each against a target value; on match it computes an offset by shifting the index left 3 bits and adding 14, writes that offset and a constant 128 into a descriptor entry spaced 32 bytes apart from a base at offset an address, multiplies the index by 160 to set a size field, then calls two blit routines.
- `render_transfer_list_screen`: Renders the transfer list screen by copying sprite data from a source bitmap into four regions of the destination display buffer using interleaved word copies at 8000-byte plane offsets, then builds text strings for team names and player information from a global structure, formats numeric values as decimal strings, and calls scroll-update and number-formatting helpers to compose the full screen layout.
- `sum_attribute_bytes_across_records`: Selects a base address by testing bit 0 of a global flag to choose between two index values, multiplies the chosen index by 1280 to compute an offset into a data table and stores the result in a global pointer.
- `update_player_formation_states`: Iterates over 20 player structures (stride 64 bytes), adjusting each player's energy at offset 48 (clamped between 0 and 10) based on their index, resetting stamina fields at offsets 42, 53, and 55, and updating formation role values at offset 29 with specific rules for goalkeepers (indices 11-12) and defenders.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `copy_words_from_indexed_table`: Reads a word from a table at a global base address using an index from one global variable shifted left by 2, and stores it to a global destination.
- `compute_average_and_add_to_team`: Reads two indices from global variables, looks up corresponding 16-bit values from a table at a global base, computes their average by halving one value and adding it to the other, then doubles and divides by 100.
- `update_timer_countdown_fields`: Selects one of two global base addresses based on bit 0 of a flag, looks up a sprite descriptor using an index from a table and multiplies the selected base by 1280 to form the address.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `process_news_ticker_messages`: Increments a global message counter (resetting it past 100), decrements a countdown timer, generates a random index from CIAA time-of-day entropy via a multiply-by-5 mixing loop to select one entry from a table of 64-byte records, then dispatches on the command byte at offset 54 of that record.
- `generate_random_table_entry_index`: Reads a global seed, adds the CIAA time-of-day low byte as entropy, then mixes it through a loop of 5 iterations multiplying by 5 and adding a constant.
- `generate_random_index_and_set_pointers`: Reads CIAA_TODLO as entropy, mixes it into a global seed via repeated multiply-by-5-and-add over 5 iterations, extracts bits 10 through 25 and takes modulo 22 to produce an index.
- `select_random_entry_and_copy_data`: Generates a random index using CIAA_TODLO entropy and the same multiply-by-5 mixing loop, takes modulo 19, then retries if a global flag is set and a byte at offset 7 of the selected entry equals 1 or if a byte at offset 29 exceeds 11.
- `decrement_selected_entry_counters`: Loads a pointer from a global variable into a2, subtracts d7 from the byte at offset 35 of that structure (clamping to 0 if negative), and writes back.
- `increment_selected_entry_counters`: Loads a pointer from a global variable into a2, adds d7 to the byte at offset 35 (clamping to 10 if it exceeds that), and writes back.
- `copy_display_buffer_planes`: Sets a global word to 7200, then loops 7 times over planes of a display buffer.
- `initialize_match_scene_state`: Copies a word between two global variables, calls two setup routines, then stores constants into several global configuration words and writes values 115 and 999 into a structure at offset 0 and 2.
- `wait_for_vertical_blank_periods`: Saves a global word, zeroes it, then loops twice.
- `copy_sprites_toggle_display_flag`: Calls another routine, then copies two sets of sprite data from a source buffer to a destination using nested loops: an outer loop of 6 or 1 iterations and an inner loop of 9 rows, each row copying four words at offsets 0, 8000, 16000, and 24000 bytes apart.
- `cycle_commentary_mode_copy_sprites`: Calls another routine, then copies two sets of sprite data from a source buffer to a destination using nested loops of 6 or 1 outer iterations and 9 inner rows with four word offsets each.
- `toggle_zoom_copy_sprites`: Calls another routine, then copies two sets of sprite data from a source buffer to a destination using nested loops of 6 or 1 outer iterations and 9 inner rows with four word offsets each.
- `copy_sprite_blocks_and_cycle_speed`: Calls a setup routine, then copies two sprite blocks from a source buffer to a destination using nested loops: the first block has 6 outer iterations and 9 inner rows of four word copies each at offsets 0, 8000, 16000, and 24000 with a stride of 40 bytes; the second block has 1 outer iteration and 9 inner rows with the same four word offsets.
- `toggle_display_flag_copy_sprites`: Calls another routine, then copies two sets of sprite data from a source buffer to a destination using nested loops of 6 or 1 outer iterations and 9 inner rows with four word offsets each.
- `compute_row_from_pointer_offset`: Subtracts a global base address at offset an address from the pointer in a0, shifts the byte offset right by 6 to get an element index, divides that index by 20 to compute a row number, stores the result into a global word at offset an address, sets bit 0 of a flag byte, copies d0 into d6, and calls another routine.
- `compute_row_and_store_index_minus_one`: Decrements d0 by 1, subtracts a global base address at offset an address from the pointer in a0, shifts right by 6 to get an element index, divides by 20 to compute a row number stored at global offset an address, stores the decremented d0 byte into a global word at offset an address, sets bit 0 of a flag byte, and calls another routine.
- `adjust_team_stat_by_selection`: Computes an index into a table by reading a global word, shifting it left by 9 to form a byte offset, and adding it to a base address.
- `process_match_event_queue`: Reads two team identifiers from a table indexed by a global counter, compares each against 22 to decide whether a lookup or direct assignment path is taken for the corresponding score globals, then loops over an event queue of 8-byte entries dispatched by a type byte in the first field.
- `search_table_for_matching_word`: Scans a table starting at a global base address, comparing the word at offset 22 of each 64-byte entry against d0.
- `store_record_into_ring_buffer`: Checks if a global counter exceeds 93; if not, increments it.
- `store_entry_in_indexed_table`: Checks a global counter against 93, increments it if below the limit, then selects a stride of 12 or from a global variable based on bit 0 of a flag.
- `update_scroll_offset_wait_vpos`: Calls another routine, then stores two global word values into a data structure at offsets 12 and 14, multiplies the second value by 160 and stores the result as a long at offset 4.
- `display_league_table_with_input`: Clears a buffer of 53 bytes to spaces, then scans a table of 64-byte entries starting from a global pointer to find the entry with the highest value at offset 26.
- `render_top_scorers_screen`: Clears global state variables, sets screen mode values, then calls a setup routine with a template pointer and two bitmap pointers before performing three sequential block-copy passes that transfer word data from a source bitmap to destination bitmaps using four interleaved planes per row.
- `copy_team_data_to_display_buffer`: Copies team record fields (a byte, a period character, and three longwords) from a 64-byte-per-entry table indexed by d7 into a display buffer at a fixed address, then converts the index to a decimal string via a number-to-string routine and copies the result back into the buffer.
- `render_team_statistics_screen`: Selects a team record by testing bit 0 of a global flag to choose between two index values, multiplies the chosen index by 1280 to compute an offset into a data table, and stores the resulting pointer in two globals.
- `find_and_copy_team_entry`: Loops up to 19 entries of 64 bytes each, checking for a type byte of 3 at offset 56; when found, copies three longs from the entry into a global structure at offsets 14, 18 and 22, then indexes a second table by shifting d4 left by 5 and copies five longs plus a zero byte into that structure at offsets 30 through 50, calls another routine twice, and returns.
- `render_results_and_wait_input`: Sets a global word to 25, stores a bitmap pointer, clears another global, and calls several setup routines including one that initializes screen coordinates at fixed addresses.
- `format_fixture_result_line`: Clears a status byte at offset 19 of a 32-byte entry in a table indexed by d6, then calls a clearing routine twice for two screen regions.
- `frag_move_bset_jsr_addi_cmpi_bmi_clr_rt`: Short code fragment that copies 0 to a fixed memory address, then sets bit 0 of a fixed memory address, then copies 1 to a fixed memory address, then calls another routine (2 times in a row), then adds 1 to a fixed memory address, then compares a fixed memory address with 21, then branches if the last result was negative, then clears a fixed memory address, then returns.
- `count_active_entries_in_table`: Sets a global byte to 1, then loops 21 times over a table with stride 512 bytes, checking byte at offset 22 of each entry.
- `render_financial_report_screen`: Copies the current team's financial data into a working buffer, then draws a formatted financial report screen with labeled line items including gate receipts, TV deals, fines, bank balance, disposals, acquisitions, sponsorships, and wages.
- `compute_data_pointers_from_index`: Selects an index value from one of two global variables based on a flag and another condition, then computes two pointer offsets: one multiplied by 1280 stored in a global variable, and one shifted left by 9 (multiplied by 512) stored in another global variable.
- `count_qualifying_entries_per_team`: Clears two bytes at offsets 150 and 151 of the structure in a1, then loops 19 times over entries with stride 64 in a0.
- `frag_move_movea_jsr_rts_3`: Short code fragment that copies 0 to d0, then copies an address to a0, then calls another routine (2 times in a row), then copies 0 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then returns.
- `tick_timers_and_check_vblank`: Saves all registers, then calls another routine.
- `frag_move_movea_jsr_rts_4`: Short code fragment that copies 0 to d0, then copies an address to a0, then calls another routine, then returns.
- `frag_move_movea_jsr_rts_5`: Short code fragment that copies 0 to d0, then copies a fixed memory address to a0, then copies an address to a1, then calls another routine, then copies 0 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then returns.
- `decrement_counter_and_update_structure`: Calls another routine, then decrements a global word counter if nonzero.
- `copy_sprite_entry_to_buffer`: Selects a word index from one of three global variables based on flags, computes an offset by shifting left 9 bits, and adds it to a table base in a2.
- `render_display_elements_conditionally`: Calls another routine, loads a pointer from a global variable into a0 with d1 set to 12 and d0 loaded from a global word, then calls another routine.
- `run_match_simulation_loop`: Initializes display and audio state by calling a routine eight times, then enters a loop that reads two coordinate values from a data table indexed by a global phase variable, clamps them to a maximum of 22, and conditionally invokes scrolling or boundary-adjustment subroutines for each axis.
- `compare_adjacent_pairs_and_copy_results`: Reads a global index and uses it to locate two adjacent groups of 8-byte entries via offset tables.
- `render_team_lineup_sprites`: Clears a 1000-byte global buffer, then reads a team roster count and data offset from a table indexed by a global phase variable, copying each player's 16-byte sprite entry into a fixed scratch area with color byte set to 32, and blits it via a sprite-copy routine at vertically spaced positions of 400 pixels apart; when the phase equals 10 only one sprite per roster entry is rendered.
- `poll_mouse_until_button_press`: Decrements a counter in d7 and loops, calling another routine to read the mouse delta each iteration.
- `initialize_team_data_structures`: Uses a global index multiplied by 1280 to locate a destination, then copies 320 longwords from a template table.
- `save_team_data_to_backup_buffers`: Uses a global index multiplied by 1280 to locate a destination region, then copies 320 longwords from a working buffer into it.
- `select_next_available_team_slot`: Reads a byte at offset 15 of an entry indexed by a global value shifted left by 4, then uses that byte as an index into a lookup table.
- `initialize_two_configuration_blocks`: Writes a series of immediate constants (longwords, words, and bytes) into two consecutive 32-byte blocks starting at a fixed address.
- `write_data_files_to_disk`: Opens four files by name from a table of filename strings, writing each to disk in sequence.
- `frag_lea_jsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a3, then loads the address of a fixed memory address into a0, then calls another routine, then copies 1542 to d3, then copies d3 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_lea_move_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a3, then copies 28160 to a fixed memory address, then calls another routine, then returns.
- `frag_lea_move_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a3, then copies 11264 to a fixed memory address, then calls another routine, then returns.
- `frag_lea_move_jsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a3, then copies 2236 to a fixed memory address, then calls another routine, then returns.
- `frag_lea_move_jsr_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a3, then copies 9984 to a fixed memory address, then calls another routine, then returns.
- `frag_lea_move_jsr_rts_5`: Short code fragment that loads the address of a fixed memory address into a3, then copies 1542 to a fixed memory address, then calls another routine, then returns.
- `copy_flag_bytes_across_records`: Loops 21 times, reading a byte at offset 20 of each record pointed to by a0 (advancing by 512 bytes each iteration) and writing either zero or one into consecutive bytes of an output buffer starting at a fixed address plus 2208.
- `frag_lea_adda_move_tst_bne_bra`: Short code fragment that loads the address of a fixed memory address into a1, then adds 2208 to a1, then loads the address of a fixed memory address into a0, then copies 21 to d7, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 0 to the memory at a1 (advancing a1), then jumps to another point in the code.
- `frag_move_adda_dbra_rts`: Short code fragment that copies 1 to the memory at a1 (advancing a1), then adds 512 to a0, then loops back while counting down d7, then returns.
- `zero_buffer_and_reinitialize_hardware`: Clears 8000 bytes of the buffer pointed to by a global pointer in 16-byte chunks using a dbra loop, then writes 8 to a global variable at offset 26D02 and 3840 to another at offset 26F50, and calls another routine.
- `wait_vpos_with_blitter_disable`: Saves all registers and a global word, zeroes that global, then loops twice waiting for VPOSR bits masked by a fixed address to equal 32768, repeating each wait 8 times.
- `wait_vpos_with_blitter_disable_doubled`: Saves all registers and a global word, zeroes that global, then loops twice waiting for VPOSR bits masked by a fixed address to equal 32768, repeating each wait 16 times.
- `wait_vpos_twenty_four_lines`: Saves registers, sets a counter to 24 (3 shifted left by 3), and loops reading VPOSR until bits masked by a fixed address equal 32768, decrementing the counter each iteration.
- `wait_vpos_fifty_six_lines`: Saves registers, sets a counter to 56 (7 shifted left by 3), and loops reading VPOSR until bits masked by a fixed address equal 32768, decrementing the counter each iteration.
- `wait_vpos_one_hundred_twenty_lines`: Saves registers, sets a counter to 120 (15 shifted left by 3), and loops reading VPOSR until bits masked by a fixed address equal 32768, decrementing the counter each iteration.
- `wait_vpos_two_hundred_lines`: Saves registers, sets a counter to 200 (25 shifted left by 3), and loops reading VPOSR until bits masked by a fixed address equal 32768, decrementing the counter each iteration.
- `wait_vpos_two_hundred_eighty_lines`: Saves registers, sets a counter to 280 (35 shifted left by 3), and loops reading VPOSR until bits masked by a fixed address equal 32768, decrementing the counter each iteration.
- `wait_vpos_four_hundred_lines`: Saves registers, sets a counter to 400 (50 shifted left by 3), and loops reading VPOSR until bits masked by a fixed address equal 32768, decrementing the counter each iteration.
- `free_memory_and_reinitialize_display`: Calls another routine, clears bit 0 of a global flag, copies a word from one global address to another, then frees two memory blocks via exec.FreeMem (sizes an address and an address bytes) if the second pointer is nonzero.
- `frag_lea_movea_move_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies a fixed memory address to a2, then copies 640 to d2, then calls another routine, then returns.
- `frag_lea_movea_move_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies a fixed memory address to a2, then copies 1480 to d2, then calls another routine, then returns.
- `process_audio_event_queue_entries`: Walks a table of 16-bit entries starting at a global address, checking each for values 999 or 1.
- `configure_audio_dma_channel`: Computes an audio channel number from d1 (bit shifted into a nibble), selects a DMA descriptor pointer from a table indexed by d1, then writes the channel enable word to DMACON. Copies a long from one table and a word from another into the descriptor at offsets 0 and 4, stores d4 at offset 6 and the constant 65 at offset 8, sets ADKCON to 255, and finally enables audio DMA by ORing 33280 into DMACON.
- `queue_audio_event_with_mask_21`: Clears a global word at offset 1A79E to zero, sets up a table entry at a global address with values 5, 5, 21, and 999, then calls another routine to configure an audio DMA channel with d0=0, d1=3, d4=400.
- `frag_move_lea_jsr_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 1 to d0, then copies 2 to d1, then copies 400 to d4, then loads the address of a fixed memory address into a0, then copies 15 to the memory at a0, then copies 35 to the memory at an offset from a0, then copies 999 to the memory at an offset from a0, then calls another routine, then returns.
- `queue_audio_event_with_mask_15`: Sets a global word at offset 1A79E to 2, writes values 5, 5, 15, and 999 into the table entry at a global address, then calls another routine to configure an audio DMA channel with d0=0, d1=3, d4=400.
- `initialize_custom_hardware_and_graphics`: Clears bit 0 of a global flag, calls another routine, toggles bit 1 of the CIAA PRA register, then opens the graphics.library via OldOpenLibrary.
- `copy_rectangular_block_of_longwords`: Copies a two-dimensional block of longwords from a source buffer to a destination buffer.
- `frag_jsr_bchg_btst_bne_move_rts`: Short code fragment that calls another routine, then flips bit 0 of a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns, then copies 32 to a fixed memory address, then returns.
- `read_keyboard_scancodes_to_buffer`: Fills a 20-byte buffer in a0 with spaces (32), then polls the CIAA keyboard data register each raster line until 16 characters are collected or a terminator key is pressed.
- `frag_movea_bsr_rts`: Short code fragment that copies an address to a0, then calls another routine, then returns.
- `fill_bitmap_planes_from_nibble_mask`: Fills a four-plane planar bitmap region by testing bits 0 through 3 of d0 and writing either zero or 255 to each of the four bitplane rows (at offsets 0, 8000, 16000, and 24000 from a base pointer).
- `clear_global_buffer_to_zero`: Clears a large global buffer starting at the address stored in a global variable by writing four zero longwords per iteration across 2000 iterations, effectively zeroing 32000 bytes of memory.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `frag_move_movea_jsr_tst_rts`: Short code fragment that copies 1005 to d2, then copies a fixed memory address to a6, then copies a0 to d1, then calls another routine, then copies d0 to a fixed memory address, then tests d0, then returns.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `open_dos_library_and_read_file`: Saves pointers from a0 and a3 into global variables, opens the dos.library via OldOpenLibrary, then calls another routine to open a file handle.
- `frag_movea_move_jsr_tst_rts`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to d1, then calls another routine, then copies d0 to a fixed memory address, then tests d0, then returns.
- `call_close_2`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_read_2`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `open_dos_library_and_write_file`: Saves pointers from a0 and a3 into global variables, opens the dos.library via OldOpenLibrary, then calls another routine to open a file handle.
- `frag_move_rts`: Short code fragment that copies 3874 to a fixed memory address, then returns.
- `call_write_2`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `frag_movea_lea_clr_jsr_move_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then clears d0, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_move_nop_rts`: Short code fragment that copies 255 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 135 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 255 to a fixed memory address, then returns.
- `decrement_bcd_counter_array_with_raster`: Iterates over 16 entries of a 16-element word array, decrementing each non-zero entry as a BCD-like value by subtracting 1 from the hundreds, tens, and units nibbles independently.
- `convert_bcd_grid_using_lookup_table`: Clears 32 words at offset 2 in a global array, then iterates over a 16-by-16 grid of word entries.
- `test_point_against_bounding_rectangle`: Compares coordinates in d1 and d2 against a four-word bounding rectangle pointed to by a0 (left, right, top, bottom).
- `convert_number_to_decimal_string`: Converts the integer in d0 to an ASCII decimal or hexadecimal string written backward into a fixed buffer.
- `merge_shifted_sprite_words_into_bitmaps`: Iterates over a list of byte indices from a table in a2, using each index to look up a word offset in a jump table at a6 and compute a source pointer into the sprite data pointed to by a global variable.
- `frag_bset_bra`: Short code fragment that sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `merge_sprite_words_into_bitmaps_without`: Clears bit 0 of a global flag first and iterates over 5 entries (counter d7) from a byte list in a2.
- `frag_clr_move_not_ror_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then inverts d0, then rotates d0 right by 1, then returns.
- `read_mouse_delta_and_clamp_position`: Reads the JOY0DAT register at custom address to get horizontal and vertical mouse movement, computes the difference from stored previous values, and adds or subtracts that delta from global horizontal and vertical position variables respectively, clamping each between two bounds loaded from a table.
- `frag_clr_rts`: Short code fragment that clears d0, then clears d1, then clears d2, then clears d3, then clears d4, then clears d5, then clears d6, then clears d7, then returns.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `blit_packed_bitplane_data_with_shift`: Uses a descriptor index in d0 to locate a 32-byte entry in a global table, then reads packed source bitplane data from four planes spaced 8000 bytes apart.
- `copy_packed_bitplane_data_to_buffer`: Uses a descriptor index in d0 to locate a 32-byte entry in a global table, computes the source address from packed data fields with a nibble shift offset, stores the computed pointer into the output list at a1, then copies four longwords per row (from bitplanes spaced 8000 bytes apart) across multiple rows using nested dbra loops.
- `copy_packed_sprite_data_to_destination`: Uses d0 as an index multiplied by 32 to locate a descriptor in a table at a global base address.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `read_serial_data_from_cia_register`: Waits for bit 0 of the CIAA_SDR register at a fixed address to go high (data ready), then waits for it to go low, then reads the byte from that register.
- `format_signed_integer_as_five_digit`: Writes a space or minus sign character into the buffer at a0 depending on whether d0 is non-negative, then advances a0 by 4 bytes.
- `format_integer_and_blank_trailing_zeros`: Performs the same signed-to-string conversion as another formatting routine: writes a space or minus sign at a0, then converts the absolute value of d0 into four right-aligned decimal digits using repeated division by 10.
- `initialize_display_and_draw_screen`: Calls another routine with a local string pointer, stores 8 into a global word at offset 8, computes an offset of 3840 plus 4 to advance the bitplane pointer in a1, copies buffer pointers from globals into working registers a4, a5, and a6, clears d2 and d3, then calls another routine to render or transfer the display data.
- `handle_sprite_slot_action`: Saves all registers, converts the value 10 to a decimal string via a number-to-string routine, then branches based on whether the value equals 2 or 10; otherwise it loads a default data pointer and jumps onward.
- `frag_movea_bra_2`: Short code fragment that copies an address to a0, then jumps to another point in the code.
- `render_sprite_frame_for_slot`: Computes a destination address by indexing into a sprite position table at offset 40 per entry shifted left 3 bits, then calls a sprite-row copy routine to blit one frame of sprite data from a compressed byte stream.
- `store_bitmap_pointer_and_compute_plane`: Stores the 32-bit value from d0 into a global variable used as a base bitmap pointer.
- `zero_fill_buffer_block`: Advances the pointer in a0 forward by 32000 bytes, then zeroes all data registers d0 through d6 and address registers a1 through a6, and pushes those thirteen zeroed registers onto the stack repeatedly in a loop of fifteen iterations (each iteration writing 52 bytes), followed by one final push of d0 through d4 (16 more bytes), effectively writing zeros into a large block of memory below the adjusted pointer.
- `copy_sprite_rows_from_bitmap_data`: Reads bytes from a byte stream in a6, using each non-terminator byte as an index into a lookup table to compute a source offset added to a4.
- `frag_addi_bra_btst_bne_adda_rts`: Short code fragment that adds 1 to d2, then jumps to another point in the code, then adds 3 to d2, then tests bit 0 of d2, then branches if the last result was not zero, then jumps to another point in the code, then adds 1 to d2, then adds d2 to a6, then returns.
- `copy_sprite_blocks_from_template`: Iterates through a byte stream in a0, using each non-terminator byte as an index into a lookup table to compute a source offset added to a1.
- `frag_movea_move_adda_dbra_rts`: Short code fragment that copies an address to a1, then copies 15 to d0, then copies the memory at a0 to the memory at a1, then adds 2 to a0, then adds 4 to a1, then loops back while counting down d0, then returns.

### icon.library

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `increment_counter_clear_bit`: Library code that increments a 16-bit value at a specific offset from a base pointer and clears a single bit in a byte at another offset from the same pointer.
- `decrement_library_refcount`: The library code decrements a reference counter in a global structure.
- `remove_node_from_linked_list`: Library code that checks a flag at offset 32 of the structure in a6; if zero it calls a library function at offset -210 to free memory computed from fields at offsets 16 and 18, then unlinks the node by patching the forward and backward pointers through the links at offsets 0 and 4.
- `frag_bset_moveq_rts`: Short code fragment that sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_icon_structure_and_open`: Library code that stores a0 into offset 42 and a6 into offset 34 of the structure in d0, then calls a library function at offset -552 to open a resource.
- `copy_two_pointers_from_table`: Library code that copies two 32-bit values from an address derived from a register into two global variables.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_2`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_3`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_3`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_4`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movem_move_jsr_lea_rts_4`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `icon_library_call_782_with_a0_a6`: Pushes a0 and a6 onto the stack, calls the library routine at offset 782, then discards both saved registers and returns.
- `icon_lib_push_a0_a6_call_second_helper`: Pushes a0 and a6 onto the stack, calls a different library helper, adds eight to the stack pointer to drop them and returns.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `update_data_field`: Library code that calls another routine via a function pointer table using a passed parameter, then stores a second parameter into a memory location at an offset from the returned pointer.
- `allocate_and_initialize_icon_node_2`: Allocates a 65536-byte node via an allocation helper, then validates the icon tag and version at offset 0 of the structure in a2.
- `copy_icon_data_into_structure`: Library code that copies 44 bytes from a source at offset -74 of a6 to offset 96 of the structure in a2, then transfers a byte and seven longwords from negative offsets of a6 into fields at offsets 61, 72, 92, 84, 88, 76, 156, and 160.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `copy_icon_data_to_stack`: The routine copies a fixed number of bytes from a structure pointed to by the third argument into a local stack buffer, then copies several fields from the same structure into local stack slots and calls another routine with the first two arguments and a pointer to a two-word stack header.
- `open_icon_from_stream_2`: Validates that the icon tag at offset 0 of the structure in a2 equals -7392 and the version field at offset 2 equals 1, then calls an allocation routine with tag 1005 to create an icon object.
- `open_icon_from_stream`: Validates that the icon tag at offset 0 of the structure in a2 equals -7392 and the version field at offset 2 equals 1, then calls an allocation routine to create a 65538-byte buffer stored at offset 66 of the icon structure.
- `load_icon_data_from_stream`: Library code that reads icon data from a stream by calling an allocation function twice to fill fields at offsets 18 and 22 of a structure, then conditionally reads additional blocks through function pointers in a4 and d4 into fields at offsets 50 and 54 of another structure, allocating memory via a read callback and storing results, with early exit on any allocation failure.
- `read_icon_entries_from_stream`: Library code that loops up to four times, each iteration calling two functions via pointers in a4 and d4 to read data into successive slots pointed to by a3, decrementing a counter at offset -4 of a6.
- `frag_moveq_bra_4`: Short code fragment that loads 0 into d6, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `read_icon_data_with_tags`: Reads icon data by calling a library function with tag identifiers 1006, 1004, and 78, then conditionally reads additional fields using tags.
- `read_icon_data`: Reads icon data by calling a library function with tag identifiers 1006, 1004, and 78, then conditionally reads additional fields using tags 56 and 3 based on flags at offsets 17 and 66 of the structure in a2.
- `validate_and_read_icon_fields`: Validates two pointers from offsets 22 and 26 of the structure in a2 by calling a validation routine on each, then reads a string at offset 50 via a size function and two read callbacks through a3.
- `count_null_terminated_pointer_list`: Loops through a null-terminated list of pointers starting from a pointer in a4, incrementing both the pointer and a counter at offset minus 8 from a6 by 4 on each iteration until a null entry is found.
- `process_icon_list_with_callbacks`: Library code that iterates through a null-terminated list of pointers starting at a4, calling a size function and two read functions via pointers in a3 for each entry.
- `recursively_free_linked_nodes`: Loops by calling a helper routine with the pointer at offset 2 of the argument structure in a0, and when that call returns zero it exits; otherwise it pushes the returned value onto the stack and calls another helper to process it, then repeats.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `call_icon_cleanup_with_offset`: Saves d2, loads the second stack argument into d2 and the third into a0, then calls the routine at offset 140 of that structure with d2 pushed, restores the stack and d2, and returns.
- `allocate_and_register_icon_node`: Allocates a node of 65536 bytes via a helper call, then initializes fields at offsets 142 and 140 of the allocated block.
- `decrement_counter_and_allocate_node`: Pushes constants 168 and the address at offset 140 of a2 along with a2 itself onto the stack, then calls another routine to decrement a short counter through that pointer.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `decrement_counter_and_store_pair_2`: Decrements a short counter through a pointer in a2; if it reaches zero or was already non-positive, calls an allocation routine and returns zero on failure.
- `decrement_counter_and_store_pair`: The routine decrements a short counter through a pointer, computes an address from a table base and the counter, and stores two 32-bit values from registers and the stack into consecutive slots of that table.
- `allocate_and_register_icon_node_2`: Allocates a 65536-byte memory block with tag constant 94, then initializes fields at offset 78 of the block.
- `frag_move_bra_2`: Short code fragment that copies d6 to d0, then jumps to another point in the code.
- `call_hook_and_return_zero`: Pushes a small constant and d6 onto the stack, calls a library hook through a jump table, then returns zero in d0 after restoring d2-d6 and a2.
- `icon_call_with_offset_4e`: Saves d2-d4, loads two arguments from the stack, adds 78 to the second argument, pushes both and calls a library routine, then restores registers and returns.
- `search_string_list_for_equals_sign`: Computes a string length via a helper call, then iterates through a null-terminated array of string pointers.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `compare_strings_with_length_check_2`: Computes the length of a string at offset 28 on the stack via a helper call, then if the string pointer at offset 24 is nonzero, allocates a buffer of size 124 and computes the difference between the allocated end and the string start.
- `compare_strings_with_length_check`: Computes the length of a string in d2 via a helper call and compares it against an expected length in d5.
- `frag_tst_beq_move_addq_bra`: Short code fragment that tests d4, then branches if the last result was zero, then copies d4 to d0, then adds 1 to d0, then copies d0 to d2, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 0 into d2, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `parse_and_copy_icon_data`: Clears a byte at offset 30 of the structure pointed to by one argument, then parses a decimal number from the string in the other argument using helper routines.
- `parse_decimal_from_string_field`: Advances a2 by 5 bytes, pushes constants 3 and 28 along with the updated pointer onto the stack, then calls another routine to parse decimal digits from the string.
- `frag_moveq_bra_6`: Short code fragment that loads 0 into d5, then jumps to another point in the code.
- `parse_decimal_digits_from_string`: Accumulates a decimal number by repeatedly reading bytes from a string pointer in a2, converting each digit character via a helper routine, and adding it into an accumulator in d5 using a multiply-by-ten strategy (shift left plus add).
- `validate_character_is_digit`: Loads a byte from offset 4 of the stack into d1, checks whether it falls between decimal 48 and 56 inclusive (ASCII characters '0' through '8'), and if so subtracts 48 from it to return the numeric value in d0; otherwise it branches away to another routine.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `run_two_step_setup`: In the Icon.Library shared library, runs a first routine on the last two arguments and, when it returns a value, runs a second routine with that value.
- `allocate_and_initialize_icon_node`: Library code that allocates 65536 bytes of memory via a helper call, then if successful writes the value 10 to offset 14 of the allocated block and to the caller's output pointer, and calls another helper with the new node and a pointer to offset 2 of the output parameter.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `validate_result_against_expected_value`: Library code that pushes three arguments onto the stack and calls a library function at offset -42.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `validate_second_result_against_expected`: Library code that pushes three arguments onto the stack and calls a library function at offset -48.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `divide_packed_pair_by_divisor`: Compares the divisor in d2 against decimal 65535; if less or equal, it splits the 32-bit value in d1 into two 16-bit halves and divides each half unsigned by the low word of d2 using divu, placing the two 16-bit remainders into d0.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `frag_move_bsr_rts`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies the top of the stack to d2, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies d1 to d0, then copies the top of the stack to d2, then returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `frag_movem_movea_lea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a7 into a1, then loads the address of a location in the code into a2, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `compute_string_checksum`: The library code iterates through a null-terminated byte string, updating a 32-bit accumulator with a decrementing 1s-complement-style pattern for each character.
- `frag_movea_move_beq_cmp_bne_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then subtracts 1 from a0, then copies a0 to d0, then returns.
- `frag_moveq_bra_7`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_movem_move_bne_rts`: Short code fragment that copies several registers to or from memory, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movem_tst_bne_subq_bra`: Short code fragment that copies several registers to or from memory, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then jumps to another point in the code.
- `compare_byte_strings_for_match`: Loads two pointers from offsets 4 and 8 of the stack, decrements a count at offset 12 by one, then compares bytes pointed to by each pointer with post-increment.
- `frag_moveq_bgt_rts`: Short code fragment that loads 1 into d0, then branches if the comparison was greater, then loads 255 into d0, then returns.
- `frag_movem_move_tst_beq_subq_bgt_bra`: Short code fragment that copies several registers to or from memory, then copies the memory at an offset from a7 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then subtracts 1 from d0, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_subq_bsr_rts`: Short code fragment that subtracts 1 from a0, then calls another routine, then returns.
- `frag_subq_blt_move_bne_ble_clr_bra`: Short code fragment that subtracts 1 from d0, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from d0, then branches if the comparison was less or equal, then clears the memory at a0 (advancing a0), then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `conditional_library_branching`: The library code checks a parameter and, if non-zero, calls another routine and potentially calls a third routine using a value from a pointer offset.
- `validate_linked_icon_node_chain`: Walks a linked list of icon nodes, allocating and validating each node by calling a validation routine with a size of 16 bytes, then reading the byte at offset 7 to compute a data size (shifted left by 4) and calling again to validate that data block.
- `frag_moveq_bra_8`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_and_initialize_icon_structure`: Allocates a 20-byte structure via a helper call with a size of 65536, then validates it against another buffer.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_linked_icon_data_chain`: Loops to build a linked chain of icon data blocks: each iteration allocates a 16-byte node via a memory allocation call, links it by storing the next pointer at offset 12 of the previous node, reads a byte count from offset 7 of the new node to compute a size, then allocates and copies that data block.
- `allocate_and_link_icon_data_block`: Stores a next-pointer into offset 12 of the current node, then allocates a data block whose size is computed from the byte at offset 7 of the source node (shifted left by 4).
- `frag_move_bra_3`: Short code fragment that copies a3 to d0, then jumps to another point in the code.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.

### info.library

- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (illegal) and then falls through into the code that follows, with no return of its own.
- `store_library_state`: Stores the a6 register and the d0 register into two global variables, writes the a0 pointer into the field at offset 34 of the structure pointed to by d0, and then stores the a0 pointer into a third global variable and returns.
- `frag_move_jsr_addq_rts_5`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_jsr_addq_rts_6`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_jsr_addq`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_jsr_addq_rts_7`: Short code fragment that copies a1 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `clear_flag_and_increment_counter_2`: Clears bit 3 of the byte at offset 14 of the structure whose pointer is passed on the stack, adds 1 to the 16-bit word at offset 32 of that structure, and returns the pointer in d0.
- `frag_movem_movea_jsr_tst_bls_ori_moveq`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then calls another routine, then tests the memory at an offset from a2, then branches if the comparison was lower or same (unsigned), then merges 8 into the memory at an offset from a2, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `invoke_library_functions_with_offsets`: Loads a value from a global variable at offset 192 into d2, saves a2 on the stack, and calls a helper routine.
- `frag_movea_subq_bne_btst_beq_move_jsr_a`: Short code fragment that copies the memory at an offset from a7 to a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then tests bit 3 of the memory at an offset from a0, then branches if the last result was zero, then copies a0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `info_lib_release_queued_resources`: Saves d2 and a2, then conditionally calls cleanup routines for the argument pointers and for global pointers at offsets 124, 80, 72, 76 and 84, freeing each non-null resource before returning.
- `allocate_and_initialize_info_data`: Allocates 944 bytes of memory via an allocation helper, stores the pointer into a global base variable, then initializes multiple sub-structures at fixed offsets within the allocated block by copying template data from a global table and setting cross-references between fields.
- `initialize_info_library_struct`: Initializes a structure or table by calculating and storing several offsets or pointers derived from a base address.
- `open_dos_library_and_init`: Calls a function through a loaded address with a global data address and zero, storing the result at offset 84 of a global block.
- `frag_clr_pea_jsr_move_addq_bne_bra`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack, then calls the routine whose address is in a2, then copies d0 to a fixed memory address, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_clr_pea_jsr_move_addq_bne_bra_2`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack, then calls the routine whose address is in a2, then copies d0 to a fixed memory address, then adds 8 to a7, then branches if the last result was not zero, then clears the stack (2 times in a row), then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `try_open_and_release_resource`: Calls a function through a pointer in a2 with the address of a global variable, storing the result into a global long-word at offset 76.
- `function_epilogue_13`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_move_movea_tst_bne_bra`: Short code fragment that copies a2 to the stack, then copies 88 to a1, then tests the memory at a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movea_cmpi_bne_bra`: Short code fragment that copies the memory at a1 to a0, then compares the memory at an offset from a0 with 7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movea_tst_beq_move_bra`: Short code fragment that copies the memory at a1 to a0, then copies the memory at an offset from a0 to a2, then tests the memory at an offset from a0, then branches if the last result was zero, then copies the memory at a1 to a0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_movea_cmpi_bne_move_bra`: Short code fragment that copies the memory at a1 to a0, then compares the memory at an offset from a0 with 1, then branches if the last result was not zero, then copies the memory at a1 to a0, then copies the memory at an offset from a0 to a0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_move_beq_movea_bra`: Short code fragment that copies a2 to d0, then branches if the last result was zero, then copies the memory at an offset from a2 to a0, then jumps to another point in the code.
- `function_epilogue_14`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `initialize_info_structure_from_disk`: Allocates memory via a helper call with zero size, stores the result at offset 152 of the allocated block, then checks byte 61 of a global structure for value 1.
- `check_library_status_and_set_flag`: Calls two library functions using a pointer from the structure at a2 and a local buffer on the stack, clearing a global word at offset 360 of a global variable.
- `allocate_buffers_and_copy_info_data`: Allocates two buffers of 65536 bytes each (sizes 36 and 256 decimal) via a helper routine, storing them in global variables.
- `frag_move_pea_jsr_lea_bne_bra`: Short code fragment that copies 65536 to the stack, then pushes the address of a fixed memory address onto the stack, then copies d3 to the stack, then calls another routine, then copies d0 to the memory at a4, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then jumps to another point in the code.
- `check_type_and_call_vector`: Loads a pointer from d4 into a1, dereferences it into a0, and compares byte at offset 61 of that structure against 1; if not equal it branches away.
- `frag_tst_beq_move_jsr_addq_bne_bra`: Short code fragment that tests d2, then branches if the last result was zero, then copies the memory at a4 to the stack, then copies d2 to the stack, then calls another routine, then copies d0 to d0, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `copy_strings_and_allocate_buffer`: Copies a string from one structure into another, then counts bytes in a string at offset 72 of a source structure and stores the count plus one at offset 100 of the destination.
- `copy_library_strings_and_data`: This library routine copies a string using a library function and then copies certain dwords or even dwords from one structure to another.
- `initialize_info_library_globals`: Clears five global longword variables at offsets 72, 76, 80, 84, and 124 of a global data area, stores the second argument into offset 88, loads a function pointer table address into a2, then calls an initialization routine.
- `invoke_library_function_with_constant`: Pushes the constant 65538 as an argument along with a word-sized value and a pointer from offset minus 4 of the structure in a6, then calls a library vector.
- `frag_pea_jsr_tst_addq_bne_move_bra`: Short code fragment that pushes the address of the memory at an offset from a6 onto the stack, then calls another routine, then tests d0, then adds 4 to a7, then branches if the last result was not zero, then copies a3 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_jsr_movea_move_bne_bra`: Short code fragment that calls another routine, then copies d0 to a3, then copies a3 to d2, then branches if the last result was not zero, then jumps to another point in the code.
- `call_library_function_store_result`: Pushes a longword value of 68 decimal onto the stack and calls a library vector at offset minus 72.
- `validate_entry_and_invoke_callback`: Pushes a pointer from offset 50 of the structure in a3 and a value from a4 onto the stack, calls another routine to validate them, and if the result is zero branches away.
- `frag_jsr_move_beq_pea_tst_addq_bne_bra`: Short code fragment that calls another routine, then copies d0 to d2, then branches if the last result was zero, then copies d2 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then calls another routine, then tests d0, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `validate_and_dispatch_callback`: Checks a global word flag and tests whether a parameter in d2 is nonzero, branching to exit if either check fails.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_234`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_246_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_252`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_42_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_228_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_396`: Library stub: loads a library base from a global variable and calls the library function at offset minus 396 of that base, returning its result to the caller.
- `call_library_vector_408`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_234_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_240`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_270_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_342`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `call_library_vector_354_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `build_structure_and_invoke_functions`: Builds a 48-byte structure on the stack with fixed dimension values (width 604, height 190), color constants, a pointer to a global variable, and other fields, then passes it to one library function.
- `dispatch_info_node_by_type`: Reads a type word at offset 38 of the sub-structure pointed to by offset 28 of the node in a2, bounds-checks it between 0 and 17, then jumps through a jump table.
- `function_epilogue_15`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `dispatch_bitmask_toggle_via_jump_table`: Reads a word from offset 38 of the structure in a2 and checks whether it is between 6 and 19 inclusive.
- `frag_ori_moveq_bra`: Short code fragment that merges 32 into the memory at a4 (advancing a4), then merges 40 into the memory just below a4 (moving a4 down), then merges 56 into a fixed memory address (2 times in a row), then merges 44 into a fixed memory address, then merges 8 into an indexed entry from a4, then loads 4 into d0, then jumps to another point in the code.
- `frag_moveq_bra_9`: Short code fragment that loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_10`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_moveq_bra_11`: Short code fragment that loads 16 into d0, then jumps to another point in the code.
- `frag_moveq_bra_12`: Short code fragment that loads 32 into d0, then jumps to another point in the code.
- `xor_store_and_call_template`: Library code that exclusive-ORs d0 with d1, stores the result at offset 112 of a global structure, and calls another routine with a longword read from offset 44 of the structure in a1, then returns.
- `load_info_node_data`: Loads data for an info.library node by dispatching on a type byte at offset 61 of the node structure: for types 3 and 4 it copies a field from the parent node to offset 160, then compares existing child data against new data using string comparison routines; for other types it allocates memory via a buffer routine, copies strings into the allocated block, and stores the resulting pointer at offset 72 of the node.
- `frag_movea_cmpi_bne_pea_bra`: Short code fragment that copies the memory at a3 to a0, then compares the memory at an offset from a0 with 1, then branches if the last result was not zero, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `build_info_file_name_and_check`: Formats a file name string with the text pattern into a stack buffer, calls several library functions on the structure in a3 and its fields, compares results against zero, and returns 1 in d2 unless one of the checks yields zero, in which case it returns 0.
- `invoke_vector_with_global_args`: Saves registers d2-d3 and a2, loads a caller argument from offset 16 of the stack into d2, sets up a2 to point to a local routine, pushes minus one and a global value at offset 208 of a base structure along with d2 onto the stack, then calls through a2.
- `frag_moveq_move_jsr_cmp_lea_bne_bra`: Short code fragment that loads 255 into d3, then copies d3 to the stack, then copies a fixed memory address to the stack, then copies d2 to the stack, then calls the routine whose address is in a2, then loads 255 into d1, then compares d1 with d0, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then jumps to another point in the code.
- `invoke_vector_with_second_global`: Loads minus one into d3, pushes it along with a global value at offset 316 and d2 onto the stack, then calls through a2.
- `invoke_vector_and_check_result`: Pushes minus one and a global value onto the stack along with d2, then calls through a2.
- `call_114_vector_return_one`: Pushes d2, calls the routine whose vector is at address 276, sets d0 to one, discards the pushed d2, restores d2, d3 and a2 and returns.
- `initialize_info_library_tables`: Loads a pointer from offset 50 of the input structure and calls another routine with it and the constant 2, then repeatedly calls a table-registration routine many times passing the input pointer paired with different sets of five constant arguments.
- `register_status_type_entries`: Loads the input parameter into d2, then calls a registration routine seven times with that pointer and varying constant argument pairs.
- `register_display_palette_entries`: Loads the input parameter into d2, then calls a registration routine seven times with that pointer.
- `register_info_table_entries`: Loads a pointer from the input structure into d2, then calls another routine ten times passing that pointer with a fixed set of integer constants that vary each time, zeroing the stack for some of the calls, and returns.
- `set_info_table_entries`: Loads a pointer from the input structure into d2, then calls another routine ten times passing that pointer with a fixed set of six integer constants that vary each time, zeroing the stack for some of the calls, and returns.
- `frag_movem_movea_move_cmpi_beq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a7 to d2, then copies 100 to a3, then copies a fixed memory address to a0, then compares the memory at an offset from a0 with 4, then branches if the last result was zero, then copies 131 to d1, then jumps to another point in the code.
- `dispatch_object_with_parameters`: Checks whether the current node pointer at offset 4 of the structure pointed to by a global base equals the head pointer, branching away if so.
- `execute_multiple_library_calls`: Library code that calls a library function or routine multiple times using a pointer from a structure.
- `allocate_and_initialize_entry_list`: Saves registers d2-d3 and a2-a4, retrieves a parameter from the stack, then calls another routine with size 65536, flags 14, and that parameter to allocate an entry, storing the result at offset 234 of the structure pointed to by a global base.
- `initialize_entry_list_pointers`: Sets the current pointer at offset 0 and a secondary pointer at offset 8 of the structure referenced by a global base to point past the head node.
- `frag_move_pea_jsr_movea_lea_bne_bra`: Short code fragment that copies 65536 to the stack, then pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then copies d0 to a2, then copies a2 to d3, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then jumps to another point in the code.
- `allocate_and_link_entries_in_loop`: Loops by allocating memory of size 65536 with flags 128 via a sub-routine, stores the result at offset 10 of a structure, copies a string into it, then calls another routine passing a field from offset 234 of a global structure.
- `update_entry_by_matching_first_field`: Loads a pointer to a global structure, reads a value at offset 0 of a sub-structure at offset 234, and compares it against a cached value at offset 238.
- `update_pointer_from_structure`: Library code that calls a routine with a pointer from a structure, then updates that structure member with a value from another pointer.
- `update_entry_by_matching_fourth_field`: Similar to R9 but compares the field at offset 8 of a sub-structure (accessed via offset 234 of a global structure) against a cached value at offset 238, and also checks whether offset 4 of that sub-structure matches.
- `update_pointer_dereference`: Library code that calls a routine and then replaces a structure member with a value retrieved by dereferencing a pointer.
- `create_node_and_update_global`: Sets a global variable at offset 242 to one, then checks whether the pointer at offset 234 plus four equals the value stored there; if not equal it calls two routines with arguments from the structure.
- `process_node_with_callbacks`: Sets a status flag to 1 in the library base structure, then compares the current node pointer against the head.
- `remove_node_from_list_head`: Reads the first word from the node pointed to by the global pointer at offset 238 and calls a deallocation routine with that node.
- `execute_sequential_callbacks`: Calls one routine, then calls two more routines with fields read from the structure at offsets 46 and 62.
- `frag_movem_move_movea_tst_bne_bra`: Short code fragment that saves registers on the stack, then copies 100 to d3, then copies 88 to a4, then copies d3 to a1, then copies the memory at a1 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `clear_linked_list_entry_field`: Loads a node pointer from the structure in d3, reads a field at offset 234 of that node, and compares it against the address four bytes past that field.
- `copy_string_and_prepare_list_count`: Pushes a global longword value, copies d3 into a5, dereferences it to get a node pointer in a2, loads a field from offset 238 of that node into a0, then pushes the contents at offset 10 of a0 onto the stack and calls a string-copy routine.
- `count_list_nodes_and_allocate_buffer`: Increments a counter in d4 while walking a linked list through a3 until it reaches a null node pointer, then shifts the count left by 2 bits and calls another routine with that size and a constant of 65536 to allocate memory.
- `copy_linked_list_entries_to_buffer`: Copies a string from offset 140 of a structure pointed to by a4 into a buffer at offset 140 of another structure.
- `allocate_entries_in_loop`: Calls a routine to get a size value, defaulting to 4 if zero.
- `iterate_linked_list_copy_entries`: Walks a linked list starting from a node pointer, calling a string-copy routine and another routine for each entry while incrementing an index in d4.
- `call_library_vector_84`: Library stub: loads a library base from a global variable and calls the library function at offset minus 84 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_102`: Library stub: loads a library base from a global variable and calls the library function at offset minus 102 of that base, returning its result to the caller.
- `call_library_vector_114`: Library stub: loads a library base from a global variable and calls the library function at offset minus 114 of that base, returning its result to the caller.
- `call_library_vector_180`: Library stub: loads a library base from a global variable and calls the library function at offset minus 180 of that base, returning its result to the caller.
- `call_library_vector_186`: Library stub: loads a library base from a global variable and calls the library function at offset minus 186 of that base, returning its result to the caller.
- `dispatch_screen_layout_by_mode`: Reads a mode byte at offset 61 of a global structure pointer, validates it as between 1 and 6 inclusive (otherwise returns), then uses a jump table to dispatch to one of six screen-layout handlers.
- `register_info_table_entries_2`: Registers multiple info-table entries by pushing string pointers and integer constants onto the stack and calling a registration function through a3 ten times, then registers four additional entries through a4 using fields at offsets 8, 12, 16, and 20 of an input structure.
- `frag_movea_bra_3`: Short code fragment that copies 96 to a0, then jumps to another point in the code.
- `frag_movea_bra_4`: Short code fragment that copies 106 to a0, then jumps to another point in the code.
- `frag_movea_bra_5`: Short code fragment that copies 118 to a0, then jumps to another point in the code.
- `frag_movea_move_pea_bra`: Short code fragment that copies 130 to a0, then copies a0 to the stack, then pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `register_drawer_tool_types`: Registers four tool-type entries by pushing string pointers and constant pairs (type codes 1, 2, 50, and 1) with a2 as the object pointer, calling through a3 for each.
- `register_extended_tool_types`: Registers seven tool-type entries by pushing string pointers and constant argument pairs (type codes including 44, 54, 63, 72, 114, 90, and 137) through a3.
- `register_project_tool_types`: Registers eight tool-type entries by pushing string pointers and constant argument pairs (type codes including 44, 54, 63, 72, 114, 90, 137, and 160) through a3.
- `register_drawer_tool_type_entries`: Registers three tool-type entries by pushing string pointers from a table along with constant type codes (90, 28), (90, 44), and (1, 114) through the callback in a3.
- `frag_pea_move_jsr_lea_movem_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a2 to the stack, then calls the routine whose address is in a3, then loads the address of the memory at an offset from a7 into a7, then restores saved registers from the stack, then returns.
- `allocate_handles_and_initialize_screen`: Allocates four chip memory bitplane handles via tag-based allocation, validates them, then allocates four more handles for additional display buffers.
- `allocate_and_validate_handles`: Calls through a3 four times with constant size 65538 and different tag values (44, 36, 116, 116), storing each returned handle into global variables at offsets 248, 252, 256, and into the pointer in a4.
- `frag_movea_moveq_move_cmpi_blt_bgt_add`: Short code fragment that copies a fixed memory address to a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then compares d0 with 1, then branches if the comparison was less, then compares d0 with 5, then branches if the comparison was greater, then adds d0 to d0, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_movem_unlk_rts`: Short code fragment that copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `frag_movem_move_movea_tst_bne_clr_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies a fixed memory address to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies a fixed memory address to a0, then clears the memory at a0, then jumps to another point in the code.
- `format_string_and_send_message`: Loads a field at offset 104 from a global structure pointer, pushes it with a format string and an argument pointer, then calls a formatting routine.
- `function_epilogue_16`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `send_port_messages_to_devices`: Checks a byte at offset 61 of a global structure against value 4, and if not equal writes command codes 118, 125, and 117 to word offsets 6 of four separate global message structures.
- `send_message_check_result`: Pushes minus one, a global value at offset 340, and the value in d2 onto the stack, then calls through a2.
- `send_message_via_vector`: Loads minus one into d3, pushes it along with a global value at offset 340 and d2 onto the stack, then calls through a2.
- `send_message_return_zero_on_success`: Pushes -1, a global pointer, and a value from d2 onto the stack, then calls a routine through a2.
- `function_epilogue_17`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `iterate_and_process_children`: Saves registers d2-d4 and a2, loads a structure pointer from offset 20 of the stack into a2 and an argument from offset 24 into d2.
- `function_epilogue_18`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `dispatch_handler_by_type_code`: Saves registers d2-d3 and a2, loads a type field from offset 20 of the structure in a2 and compares it against constants 4, 64, and 512.
- `frag_move_jsr_addq_bra`: Short code fragment that copies d2 to the stack, then copies a2 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_jsr_moveq_bra`: Short code fragment that copies a2 to the stack, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `call_b8_then_d4_return_one`: Pushes d3, calls the routine at offset b8, discards the argument, pushes a2, calls the routine at offset d4, sets d0 to one, restores d2-d3/a2 and returns.
- `execute_multiple_callbacks`: Library code that calls another routine or a global function pointer multiple times based on a condition checked against a global variable, then calls another routine with a specific pointer and constant, and finally calls another routine with a certain pointer and a constant.
- `format_attribute_string_entries`: Saves registers d2-d3 and a2, loads a caller argument from offset 16 into d2, and reads a longword at offset 112 of a global structure pointed to by a base at offset 100.
- `format_object_name_string`: Allocates a stack frame, reads parameters from the caller's frame including a byte at offset 15 and a longword at offset 16.
- `format_string_arguments`: prepares a pointer-based argument list or a temporary buffer for a string-formatting routine that uses a pattern or template string and multiple string arguments.
- `frag_move_moveq_movea_bra`: Short code fragment that copies the memory at an offset from a7 to d0, then loads 0 into d1, then copies d1 to a1, then jumps to another point in the code.
- `advance_pointer_to_null_byte`: Increments a1 until the byte at the address formed by a1 plus d0 is zero, then returns the final value of a1 in d0.
- `copy_cstring_to_buffer`: Copies bytes from the source pointer at offset 8 on the stack to the destination pointer at offset 4, advancing both, until a zero byte has been copied.
- `frag_movea_move_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then loads 0 into d1, then jumps to another point in the code.
- `copy_byte_block`: Copies bytes one at a time from the pointer in a0 to the pointer in a1, advancing both and incrementing d1, and repeats while d1 is below d0, then returns.
- `frag_movea_bra_6`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then jumps to another point in the code.
- `compare_strings`: Library code that compares two null-terminated strings and returns true if they are equal.
- `count_string_bytes`: Reads the string pointer from the stack at offset 4 and counts bytes from its start until a zero byte is found, returning the count, which includes the terminator, in d0.
- `execute_library_operations`: Library code that calls several other library functions, including a routine that initializes a structure array and routines that use conditional logic or call library vectors.
- `call_string_formatter`: Library code that calls another routine using a pointer to a global variable and a local buffer.
- `copy_bytes_with_terminator_2`: Saves registers d2 and a2-a3, loads a destination pointer from the caller's stack at offset 16 into a0 and a count from offset 14 into d0.
- `copy_bytes_with_terminator`: Copies bytes from the source pointed to by a2 (offset by a3) to the destination pointed to by a0 (offset by d0), looping while the source pointer is at or below the limit in d1.
- `initialize_and_register_object_entry`: Saves registers, loads parameters from the caller's stack frame, and populates two structures: one pointed to by a0 receives fields at offsets 0, 4, 8, 10, and 12; another pointed to by a2 is initialized with numerous fields including values derived from parameters, constants 10, 1, and 4, and several zeroed longwords.
- `call_library_function_fixed`: Pushes a zero longword and the library base in a3, then pushes a pointer loaded from a global structure at offset 62 and calls the library vector at offset minus 168.
- `execute_library_calls`: Library code that calls a library function or another routine multiple times using a pointer retrieved from a structure member.
- `icon_library_format_string_via_rawdofmt`: Saves a2-a4/a6, loads format string and argument pointer from the stack, loads a format template from pc-relative memory, calls exec RawDoFmt through a6, then restores registers and returns.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `call_library_vector_36_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_72_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.

### diskfont.library

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `open_library_initialize_node`: Saves the caller's library base, stores the incoming library pointer in d0 into two global variables, then calls OpenLibrary twice through the saved base vector at offset minus 552 for two different library name strings.
- `close_library_and_free_memory`: Calls exec.CloseLibrary on a library handle stored in a global variable, then computes an adjusted pointer using word values at offsets 16 and 18 of the structure in a6, and calls exec.FreeMem to release that memory.
- `unload_unused_font_segments`: Loops through a linked list starting from offset 42 of the structure in a6, checking each node's word at offset 84 for a non-positive value.
- `close_font_and_unlink_node`: Checks that the word at offset 38 of the structure in a6 is zero and the word at offset 40 is not positive; if either fails it branches away.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `frag_subq_beq_btst_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `build_diskfont_entry_list`: Builds a list of font entry records into an output buffer, writing a 16-bit count at the start.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a4 to a1, then loads 1 into d4, then jumps to another point in the code.
- `count_null_terminated_font_strings`: Counts characters in null-terminated strings by incrementing a counter in d4 until a zero terminator byte is found, then adjusts output buffer pointers (d5 and d2) by subtracting the accumulated character count plus 10 bytes per entry.
- `copy_font_data_emit_entries`: Copies bytes from a source buffer into an output buffer indexed by a running offset, then emits 10-byte font entry records containing a type tag, offset, and attributes read from a linked structure.
- `parse_font_escape_sequences`: Looks up tag 46 in a font table associated with the structure at offset 8 of the object in a4, then scans the resulting string for escape sequences by searching for tag 1005 and processing entries that begin with a specific two-byte marker.
- `count_null_terminated_string_length`: Counts characters by incrementing a word counter in d4 until a null byte is found scanning forward through the string pointed to by a1, then subtracts that length from both d5 and d2 as remaining-space adjustments.
- `copy_bytes_and_check_status`: Copies bytes one at a time from a source pointer into a destination buffer indexed by a register, looping until a word-sized length counter is reached.
- `read_directory_entries_into_buffer`: Loops calling a read routine with tag 260 and a 260-byte stack buffer, and when it succeeds and at least 10 bytes remain in the available space counter, writes a 10-byte entry (type 2, a pointer from d5, a word and two bytes from the frame) into the output buffer pointed to by a2, advances the buffer by 10 bytes and increments an index.
- `frag_moveq_movem_unlk_rts`: Short code fragment that loads 0 into d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `compute_diskfont_mask_checksum`: Computes a checksum value starting from 32767, adjusted by the difference between a word at offset 256 of the second argument structure and a word at offset 4 of the first argument structure (scaled by either 64 or -256 depending on sign).
- `compute_masked_table_checksum`: Subtracts the high byte of d5 shifted left by 8 from d2, then XORs two bytes from offset 6 of the structure in a0 with corresponding bytes at offsets 258 and 259 of the structure in a1 to form two mask values.
- `accumulate_table_entries_with_mask`: Multiplies d4 by four to index into a table at a global address, subtracts the indexed long from d2, then tests bits of d3 against d6.
- `frag_move_asl_movea_sub_add_addq_cmpi_b`: Short code fragment that copies d4 to d0, then shifts d0 left by 2, then copies 72 to a0, then subtracts an indexed entry from a0 from d2, then adds d3 to d3, then adds 1 to d4, then compares d4 with 7, then branches if the comparison was less, then jumps to another point in the code.
- `return_constant_value`: This library routine returns a constant value without using any arguments or registers.
- `load_font_and_build_entries`: Opens a font file by resource identifier 1005, reads its header containing an entry count of 260-byte records, allocates memory for the table, then loops over each entry to find the widest character glyph and stores it into the font entry slot, clearing the slot word at offset 256 when no wider glyph is found.
- `load_font_data_and_build_entries`: Opens a font file by resource identifier 1005, reads its 4-byte header containing a count of entries each 260 bytes wide, allocates memory for all entries, and reads the full data.
- `frag_clr_moveq_bra`: Short code fragment that clears d4, then loads 255 into d2, then clears d3, then jumps to another point in the code.
- `scan_font_entries_find_best`: Loops over font table entries indexed by a counter multiplied by 260, calling a comparison routine on each entry's data pointer and tracking the index with the highest result.
- `clear_font_entry_word`: Calls another routine via a jump through an absolute long address, then sign-extends the 16-bit value in d2, multiplies it by 260 to compute a byte offset into a table base held in d5, and clears the 16-bit word at offset 256 of that table entry.
- `allocate_font_entry_slot`: Clears the word at offset 256 of a 260-byte table entry indexed by d2, then if the index is negative it releases several previously held resources (a font, two memory blocks, and a directory lock) via library stub calls before returning.
- `build_disk_font_table`: Opens a font file, reads its disk font header and iterates over glyph entries in a loop, copying each glyph's bitmap data and metadata into a dynamically allocated font table structure with a 260-byte stride per entry.
- `load_disk_font_table`: As library code, this routine builds a table for a disk font.
- `frag_movea_move_jsr_addq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory just below a0 (moving a0 down) to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close_3`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read_3`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next_2`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_parent_dir`: Library stub: loads its arguments and the dos library base, calls ParentDir and returns its result to the caller.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_addq_tst_bne_move_jsr_rts`: Short code fragment that adds 1 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies d0 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movea_moveq_bra_2`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_addq_tst_bne_rts`: Short code fragment that adds 1 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movea_bra_7`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests the memory at a0 (advancing a0), then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_cmp_beq_bge_moveq_bra`: Short code fragment that copies the memory at a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was zero, then copies the memory just below a1 (moving a1 down) to d0, then compares d0 with the memory at a0, then branches if the comparison was greater or equal, then loads 255 into d0, then jumps to another point in the code.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d1 with d0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_addq_move_bne_moveq_rts`: Short code fragment that adds 1 to a0, then copies the memory at a0 to d1, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `call_function_with_offset_argument`: Saves registers d2 and d3 on the stack, loads a parameter from offset twelve of the stack frame into d3 and a byte from offset nineteen into d2.
- `frag_cmp_bne_move_bra_2`: Short code fragment that compares d2 with the memory at a0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_subq_cmpa_bge_moveq_movem_rts`: Short code fragment that subtracts 1 from a0, then compares a0 with d3, then branches if the comparison was greater or equal, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `try_lookup_two_character_codes`: Saves a pointer from the stack frame, then calls another routine with word value forty-seven (slash) and that pointer, testing the result.
- `frag_addq_move_rts`: Short code fragment that adds 1 to d0, then copies d0 to d2, then copies d2 to d0, then copies the top of the stack to d2, then returns.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then calls another routine, then adds 12 to a7, then returns.
- `frag_move_jsr_addq_rts_8`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movem_jsr_addq_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_9`: Short code fragment that copies a1 to the stack, then calls another routine, then adds 4 to a7, then returns.

### Football Tactician v1.02 (1992-02-13)(Talking Birds)[h ATX].adf:anthrox

- `open_dos_library_entry`: Program entry point that opens the dos.library via exec.OpenLibrary using a name string from the code segment, calls its initialization function through the library's negative offset, then closes the library with exec.CloseLibrary and returns zero.

### Football Tactician v1.02 (1992-02-13)(Talking Birds)[h ATX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_stub_2`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_cmp_bgt_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at a0 to d0, then compares d0 with 39, then branches if the comparison was greater, then returns.
- `advance_random_and_increment_entry`: Reads the CIAA time-of-day low register, adds it to a global seed, and runs a five-iteration loop multiplying the seed by five and adding a large constant.
- `advance_random_and_decrement_entry`: Reads the CIAA time-of-day low register, adds it to a global seed, and runs a five-iteration loop multiplying by five and adding a large constant.
- `lookup_formation_slot_entry`: Tests bit 0 of a global flag; if clear, subtracts 12 from d2, masks with 255, shifts right by 3 to get an index (0–21), adds a base offset from a global word, and reads a 16-bit entry from a table at that computed address.
- `frag_clr_move_divu_andi_btst_beq_bra`: Short code fragment that clears d5, then copies d4 to d5, then divides d5 by 20 (unsigned), then masks d5 with 31, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d6, then jumps to another point in the code.
- `frag_move_bclr_cmp_bgt_bne_bra`: Short code fragment that copies a fixed memory address to d6, then clears bit 0 of a fixed memory address, then compares d4 with 440, then branches if the comparison was greater, then compares d6 with d5, then branches if the last result was not zero, then copies 3 to a fixed memory address, then jumps to another point in the code.
- `validate_turn_and_swap_sides`: Reads a 16-bit value from a table indexed by d4 (stride 64) and stores it globally, then checks whether the byte at offset 150 of a player record indexed by d5 is less than 15; if so sets a global state to 4.
- `validate_turn_and_select_slot`: Computes a table address by multiplying d6 by 1280, compares a global value against a word at offset 220 of the structure in a1, checks bit 0 of a flag byte, and if both pass sets a state variable to 2; otherwise branches to a continuation routine.
- `frag_clr_move_cmp_bmi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a1 to d0, then compares d0 with 21, then branches if the last result was negative, then copies 5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_clr_cmp_beq_adda_dbra_bra`: Short code fragment that copies 19 to d7, then clears d0, then copies the memory at an offset from a3 to d0, then compares d0 with 12, then branches if the last result was zero, then adds 64 to a3, then loops back while counting down d7, then copies 5 to a fixed memory address, then jumps to another point in the code.
- `swap_team_data_and_adjust_counters`: Adjusts byte counters at offset 150 of two team structures, applies a delta from d1 to word fields at offsets 200, 210, and 220 in both structures, conditionally sets a flag byte at offset 151 and copies a global byte to offset 29, then clamps that byte to a maximum of 9.
- `reset_state_and_call_helpers`: Sets a global word to 1638, calls another routine twice, resets that global word to zero, sets a second global word to 1, clears a third global long-word to zero, then calls two more routines before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_stub_3`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `blend_bitmapped_layers_with_shift`: Loops over four rows, reading source pixel data from a layer buffer at offsets 0, 8000, 16000, and 24000 bytes apart, shifting each word right by a per-row shift amount from a table.
- `frag_clr_adda_bra`: Short code fragment that clears a fixed memory address, then adds 2 to a1, then adds 2 to a4, then jumps to another point in the code.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_6`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.
