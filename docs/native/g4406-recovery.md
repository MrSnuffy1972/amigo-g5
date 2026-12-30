# Game 4406 (Millenium - Return to Earth (USA)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04406). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3971553 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 14 of 14 units identical (bytes and relocations), 27 raw-word lines |
| Functions named and described | pass, 125 of 125 named (0 author symbols), 125 of 125 described (42 by rule, 46 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 444 of 444 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 46080 bytes, 35 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2190 of 2195 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2014637 |
| code | 10428 |
| data | 1934695 |
| padding | 17 |
| unused | 11776 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Millenium - Return to Earth (USA).adf:bootblock | 1 | 31 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 129 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 933 | 53 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 47 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 209 | 5 |
| Millenium - Return to Earth (USA).adf bytes 18944-38912 (code never loaded by a reference run) | 1 | 165 | 11 |
| Millenium - Return to Earth (USA).adf bytes 55808-81920 (code never loaded by a reference run) | 1 | 572 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 34 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |

## Cases handled

- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: custom-format (non-DOS) disk, 1735 non-empty blocks: matched against track-loaded segments
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).ipf: IPF taken as a container (oddisk): every formatted sector read (160 tracks, 111 of them with extra sector-header bytes that only the IPF keeps; 0 unformatted); the same image lies beside it as Millenium - Return to Earth (USA).adf
- runtime segment an address: 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 210 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 205 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: bytes 18944-38912 look like code no run loaded: recovered position-independently (load address unknown)
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: bytes 55808-81920 look like code no run loaded: recovered position-independently (load address unknown)
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: 2 logged loads cover 46080 bytes of the image
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: 10 track-loaded blocks found in recovered runtime segments and classified through them
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: blocks 2-23 (bytes 1024-12288) outside the filesystem hold data, not code (opcode density 0.011, entropy 5.51)
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: blocks 26-29 (bytes 13312-15360) outside the filesystem hold data, not code (opcode density 0.049, entropy 4.76)
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: blocks 83-86 (bytes 42496-44544) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.74)
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: blocks 88-92 (bytes 45056-47616) outside the filesystem hold data, not code (opcode density 0.023, entropy 4.65)
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: blocks 98-103 (bytes 50176-53248) outside the filesystem hold data, not code (opcode density 0.037, entropy 4.20)
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: blocks 162-179 (bytes 82944-92160) outside the filesystem hold data, not code (opcode density 0.044, entropy 6.55)
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: blocks 181-866 (bytes 92672-443904) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.57)
- Millenium - Return to Earth (USA)/Millenium - Return to Earth (USA).adf: blocks 1136-1759 (bytes 581632-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.36)
- RAMSCAN: 6 confirmed routine segment(s) from the run-end RAM image, 364 bytes, added as run-time units
- 1 never-loaded region(s), 19968 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 136192 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Millenium - Return to Earth (USA).adf:bootblock

- `bootblock_load_runtime_sectors`: Issues three device requests through a6, waits 50000 decrements, loads 11264 bytes into memory, restores a1, clears three globals, and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `shift_keyboard_queue_left`: When the queue count is nonzero, copies 20 successive bytes one position toward the start, decrements the count, and returns the first byte in d0.
- `initialize_text_input_dispatch`: Stores the input limit, clears the text length and buffer, calls two routines, then branches according to printable, return, or backspace byte values.
- `reject_character_at_or_above_123`: Compares the low byte of d0 with 123, branches to acceptance when lower, and otherwise returns to the input loop.
- `erase_previous_input_character`: Loads the text length into d7, skips when zero, otherwise decrements it, writes a terminator and space through a6, stores the new length, and branches.
- `append_character_with_limit`: Loads the current length into d7, compares its low byte with the limit, stores d0 and a trailing zero when space remains, then increments the length.
- `return_input_length_and_buffer`: Loads the input length into d0, places the text buffer pointer in a3 and d3, then returns.
- `read_text_and_test_result`: Calls an external routine, passes 30 in d0 to the text-input routine, tests the returned low byte, branches for low or equal status, otherwise returns.
- `copy_one_byte_and_terminate`: Clears d2 and d0, saves a5 in d5, copies one byte from a3 to a5, then writes a zero terminator and returns.
- `probe_signature_and_mask`: Calls an external probe with the original d0 saved, masks the result to a sixteen-byte boundary, compares a fixed signature, tests saved bits, and may return zero.
- `probe_signature_then_tail_jump`: Loads d7 with a fixed pointer, calls the probe while preserving d0 in d2, validates the masked signature, then moves d2 to d0 and tail-jumps.
- `format_failure_status_word`: Copies d7 into d0, replaces low byte 205 with 223, sets the top bit of d0, tests the result, and returns.
- `load_saved_longword_into_d1`: Loads one saved longword into d1 and returns without modifying any other listed register or memory.
- `read_or_initialize_display_coordinates`: Tests a status byte; when set it returns cached words in d1 through d3, otherwise reads live coordinates, shifts d2 by three, caches them, and returns one.
- `return_when_display_flag_set`: Tests one display flag byte, returns immediately when nonzero, and otherwise branches to the synchronization path.
- `wait_for_display_phase_zero`: Repeatedly reads a display word into d1, masks its low byte with three, and returns only when the masked value becomes zero.
- `delay_when_display_flag_set`: Tests a display flag, branches to synchronization when clear, otherwise counts d1 down from an address and returns.
- `spin_until_display_phase_zero`: Reads a display word into d1, masks its low byte with three, and branches back while the result remains nonzero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_update_restore_regs_return_zero`: Saves d2 through d7 and a2 through a5, calls one routine, restores those registers, clears d0, and returns.
- `advance_timed_scene_and_palette`: Calls an update routine, periodically derives three color nibbles for a library call, advances counters by four, wraps limits, selects one of three callbacks, and returns zero.
- `install_level_five_interrupt`: Fills an interrupt structure with priority, code and data pointers, loads interrupt number five in d0, calls the executive service, and returns.
- `call_rem_int_server`: Wrapper that calls the exec library function RemIntServer and returns its result to the caller.
- `initialize_large_scene_counter`: Clears two flags, stores 12000 as the limit, copies the saved position into the current position, selects a callback pointer, and returns.
- `select_first_small_scene_callback`: Saves the current position, selects the first callback, sets both limit and position to 64, clears the completion flag, and returns.
- `select_second_small_scene_callback`: Saves the current position, selects the second callback, writes 64 to both limit and position, clears the completion flag, and returns.
- `enable_sixteen_step_scene_mode`: Saves the current position, clears the mode counter, sets position to one and limit to 16, clears completion, enables the alternate flag, and returns.
- `call_add_int_server`: Library stub: loads its arguments and the exec library base, calls AddIntServer and returns its result to the caller.
- `copy_timer_longword_return_zero`: Copies the stored timer longword into memory addressed by a0, clears d0, and returns.
- `copy_six_configuration_bytes`: Copies six bytes from the source through a4 to the destination through a5, clears one state byte, sets another to 31, and returns.
- `dispatch_pending_scene_callback`: Returns when the completion byte is zero; otherwise loads the callback pointer, exits if null, pushes a return target, and jumps indirectly through a0.
- `finish_scene_and_clear_completion`: Tests a state byte, conditionally calls one routine, always calls a second, clears the completion byte, and returns.
- `increment_seconds_wrap_at_sixty`: Clears two state fields, increments the byte through a0, returns while below 60, and otherwise clears that byte before falling through.
- `increment_minutes_wrap_at_twenty_four`: Stores 51 in the state word, increments the byte through a0, returns while below 24, and otherwise clears that byte before falling through.
- `advance_calendar_counters`: Updates state codes 52 through 54, increments several calendar bytes, wraps one at 13 using a lookup table, updates the limit byte, and increments a final word.
- `call_calendar_step_set_state_three`: Calls the calendar-step routine, writes three to the state byte, and returns.
- `call_calendar_reset_set_state_one`: Calls the calendar-reset routine, writes one to the state byte, and returns.
- `zero_d0_and_branch_to_renderer`: Clears d0, ORs its low byte into d4 five times without effect, clears d0 again, copies it to itself, then branches to rendering code.
- `render_calendar_values_as_glyphs`: Calls a library service, splits day and month bytes into decimal digits, renders a separator and three name glyphs, then emits four digits from a word.
- `draw_indexed_glyph_with_library`: Masks d0 to 16 bits, scales it by 14 to select glyph data, reads d2 and d3 through a6, sets drawing registers, calls the library, and restores a6.
- `initialize_sprite_position_block`: Stores four computed 16-bit values into a structure starting at a fixed global address: the base position from d1 shifted left by 4, an offset from d0 plus d2 minus 1, another offset from d3 shifted left by 4 added to the first, and d0 itself.
- `copy_four_planes_forward`: Copies four blocks of 1520 longwords each from a source buffer at a global pointer plus offsets 1440, 9440, 17440, and 25440 into a destination buffer at another global pointer.
- `copy_four_planes_reverse`: Calls another routine first, then copies four blocks of 1520 longwords each from a global source buffer at offsets 1440, 9440, 17440, and 25440 into a destination buffer at another global pointer.
- `process_sprite_entry_from_table`: Calls two routines, then uses d0 masked to 8 bits multiplied by 12 as an index into a table at a fixed address.
- `fill_planar_bitplane_columns`: Computes a destination address in a global bitmap by multiplying d0 by 40 and adding d1, then writes four bytes from a source table into four bitplanes spaced 8000 bytes apart at that address.
- `frag_movea_bra`: Short code fragment that copies an address to a1, then jumps to another point in the code.
- `expand_bitplane_rows_from_source`: Reads groups of four bytes from a source buffer pointed to by a6 and writes them into four bitplanes spaced 8000 bytes apart at the address in a4.
- `frag_move_jsr_bra`: Short code fragment that copies d0 to the stack, then calls another routine (2 times in a row), then jumps to another point in the code.
- `render_bitplane_columns_from_source`: Pops a return address into d0, indexes into a 12-byte-per-entry table, reads parameters, and calls a routine.
- `build_display_list_from_blob`: Parses a binary blob retrieved via a function call, skipping header fields by reading length-prefixed offsets, then iterates over entries to build a display list in a global buffer at offset 4606.
- `frag_andi_subq_movea_move_bne_rts`: Short code fragment that masks d4 with 255, then subtracts 8 from d4, then copies 81810 to a5, then copies an indexed entry from a5 to d0, then copies d0 to a fixed memory address, then masks d0 with 255, then branches if the last result was not zero, then returns.
- `scan_table_and_build_label_list`: Stores a global address, increments d4 by 8, then iterates over entries in a table pointed to by a global pointer, advancing by 80 per entry.
- `iterate_tables_calling_handlers`: Reads a byte count from a global variable and loops that many times, each iteration loading two words from a table pointed to by a4, calling two subroutines with computed parameters (offset by 111 and 308), then advancing the pointer.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `advance_wrapped_position_counters`: Loops over a count in d2, loading a pointer from a4 each iteration.
- `frag_movea_move_jmp`: Short code fragment that copies an address to a4, then copies an address to d1, then copies 9 to d2, then jumps to another point in the code.
- `frag_move_movea_jsr_subq_bne_rts`: Short code fragment that copies d2 to the stack, then copies an address to a4, then copies an address to d1, then copies 29 to d2, then calls another routine, then copies the top of the stack to d2, then subtracts 1 from d2, then branches if the last result was not zero, then returns.
- `frag_jsr_move_jmp`: Short code fragment that calls another routine, then copies 1 to d2, then jumps to another point in the code.
- `frag_jsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_movea_move_subq_bne_rts`: Short code fragment that copies an address to a4, then copies an address to a5, then copies 80 to d2, then copies the memory at a4 (advancing a4) to the memory at a5 (advancing a5), then subtracts 1 from d2, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `frag_movea_move_cmp_bne_rts`: Short code fragment that copies an address to a3, then copies a fixed memory address to a4, then copies the memory at a4 (advancing a4) to d6, then compares d6 with 0, then branches if the last result was not zero, then returns.
- `blit_bitplane_rows_via_library`: Reads a byte from a table pointed to by a4, shifts left by 2 for indexing, and retrieves dimension words from two parallel tables.
- `fetch_bytes_via_graphics_library`: Sets up a nested loop of 6 outer and 8 inner iterations.
- `write_pixels_via_graphics_library`: Runs a nested loop of 6 outer and 8 inner iterations, calling two Amiga graphics library functions (offsets -324 and -342 from the library base) each iteration with a fixed address constant and an incrementing column parameter.
- `frag_move_addq_jsr_jmp`: Short code fragment that copies a fixed memory address to a fixed memory address (3 times in a row), then copies 38 to d0, then adds 8 to d0, then calls another routine (3 times in a row), then copies 0 to a fixed memory address, then jumps to another point in the code.
- `frag_ori_jmp_move`: Short code fragment that merges 31 into d0, then jumps to another point in the code, then copies 0 to a fixed memory address, then jumps to another point in the code, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `empty_stub_returns_immediately`: A stub consisting of a single return instruction with no data movement, register writes, or calls; the address is taken by another routine for dispatch purposes.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `test_point_against_bounding_boxes`: Loops over a count in d6, comparing two global coordinate values (from addresses a fixed address and a fixed address) against four-word bounding box entries pointed to by a4.
- `frag_sub_move_jmp`: Short code fragment that subtracts d0 from d0, then copies d0 to a fixed memory address (2 times in a row), then copies 47 to d0, then jumps to another point in the code.
- `dispatch_dialog_state_machine`: Reads a global state byte, resets it to zero if it exceeds 11, then uses it as an index into a jump table of 12 entries to dispatch to the appropriate handler.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_state_machine_step`: Tests a global byte flag and branches to an alternate path if nonzero, otherwise jumps through a pointer table.
- `frag_cmpi_beq_rts`: Short code fragment that compares a fixed memory address with 10, then branches if the last result was zero, then returns.
- `initialize_hardware_register_block`: Writes a sequence of constant values to consecutive global memory locations: several zeros, then 239, then more zeros, then 1, then 16, then 0, then 1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_bra`: Short code fragment that calls another routine (4 times in a row), then jumps to another point in the code.
- `frag_move_jsr_swap_jmp`: Short code fragment that copies d0 to the stack, then copies d1 to d0, then calls another routine, then copies the top of the stack to d0, then swaps the halves of d0, then calls another routine, then copies the top of the stack to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_audio_dma_registers_and_start`: Copies four groups of five words from a source table at a fixed address into the Amiga custom chip audio DMA registers (AUD0LCH through AUD3VOL) at base a fixed address, skipping six bytes between each group.
- `copy_audio_sample_data_to_hardware`: Sets a global flag to 1, then indexes into a table at a fixed address using the low byte of d0 multiplied by 18.
- `copy_audio_params_and_write_registers`: Checks a global flag and returns if nonzero; otherwise advances a word counter at offset 14 of a data block by 14, masks it to an even boundary, and copies three longwords from the indexed table into a global buffer.
- `advance_sample_playback_position`: Reads a word from the structure in a0, shifts it left by 3 to index into an eight-byte sub-entry.
- `advance_sprite_frame_counter`: Advances a frame counter at offset 2 of a sprite structure indexed from a0, comparing it against a limit at offset 0 and wrapping to zero when the current value equals a target read from offset 6.

### Millenium - Return to Earth (USA).adf bytes 18944-38912 (code never loaded by a reference run)

- `read_keyboard_input_loop`: Stores d0 into a global byte, zeroes a length counter and a buffer position, then enters a loop that calls a character-reading routine.
- `frag_cmp_bcs_bra`: Short code fragment that compares d0 with 123, then branches if the carry flag is set, then jumps to another point in the code.
- `frag_move_beq_subq_bra`: Short code fragment that copies a fixed memory address to d7, then branches if the last result was zero, then subtracts 1 from d7, then copies 0 to an indexed entry from a6, then copies 32 to an indexed entry from a6, then copies d7 to a fixed memory address, then jumps to another point in the code.
- `frag_move_cmp_beq_addq_bra`: Short code fragment that copies a fixed memory address to d7, then compares d7 with a fixed memory address, then branches if the last result was zero, then copies d0 to an indexed entry from a6, then copies 0 to an indexed entry from a6, then adds 1 to d7, then copies d7 to a fixed memory address, then jumps to another point in the code.
- `parse_command_buffer_entry`: Loads a word from a global variable and sets up pointer registers, then calls a memory allocation routine.
- `dispatch_on_d7_opcode`: Tests the low byte of d7 against decimal 205; if equal, it loads a constant with bit 31 set and returns.
- `frag_move_andi_bne_rts_tst_beq_subq`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 3, then branches if the last result was not zero, then returns, then tests a fixed memory address, then branches if the last result was zero, then copies an address to d1, then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `frag_move_andi_bne_lsr_bcc_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 3, then branches if the last result was not zero, then copies a fixed memory address to d1, then shifts d1 right by 1, then branches if the carry flag is clear, then returns.
- `allocate_and_open_gfx_window`: Shifts d2 right by 1 bit, saves d0 on the stack, then calls the graphics library OpenTagItem function (offset -342) with a tag list at a fixed address and size 15.
- `wait_for_io_completion_loop`: Calls a routine via jsr, then shifts d1 right by 1 bit and branches back to that same call if the carry flag is set, forming a busy-wait loop.
- `abort_io_request_via_doio`: Loads an IORequest pointer from a global variable, sets its message node link field to one (active), sets the command field to 9 (ABORTIO) and clears the flags byte, then calls exec.DoIO to abort the request.

### Millenium - Return to Earth (USA).adf bytes 55808-81920 (code never loaded by a reference run)

- `xor_value_into_global_state`: XORs the incoming d0 value with a longword at offset -4 relative to a2 and stores the result back.
- `frag_andi_lsl_movea_adda_move_rts`: Short code fragment that masks d0 with 255, then shifts d0 left by 2, then copies an address to a6, then adds d0 to a6, then copies the memory at a6 to d0, then returns.
- `frag_andi_lsl_movea_adda_move_rts_2`: Short code fragment that masks d0 with 255, then shifts d0 left by 2, then copies an address to a6, then adds d0 to a6, then copies the memory at a6 to d0, then returns.
- `process_entity_and_trigger_effects`: Reads a global byte, loads d0 with 160 and calls a routine, then calls another routine that returns a pointer stored into a global variable.
- `emit_effects_from_entity_structs`: Walks through four sub-structures at offsets 8, 12, 18, and 24 from a5, reading word fields and testing byte flags to compute effect type and channel parameters.
- `emit_two_sound_effects_by_type`: Saves a5, adds decimal 44 to it, reads a byte at offset 7, and calls a sound routine with d0 set to 4 and d1 adjusted downward if the byte is below 100 or below 1.
- `frag_tst_beq_move_jsr_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 0 to a fixed memory address, then calls another routine (3 times in a row), then copies 0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `configure_sprite_with_two_images`: Loads a pointer from a global variable, adds decimal 26, and compares the byte at that offset against 3 and 2 to adjust d0 downward.
- `initialize_next_level_state`: Calls a routine with d0 equal to 4, then indexes into a table at a fixed address using a global word shifted left by 2 to obtain a pointer in a5 and sets byte 26 of that structure to 1.
- `frag_jsr_move_tst_bne_rts`: Short code fragment that calls another routine (2 times in a row), then copies 0 to d0, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `reset_level_and_clear_counters`: Calls four routines in sequence, then calls one with d0 equal to 23, followed by two more calls and a tail-jump.
- `frag_move_tst_bne_rts`: Short code fragment that copies 0 to a fixed memory address, then copies a fixed memory address to d0, then tests d0, then branches if the last result was not zero, then returns.
- `frag_cmp_beq_addq_move_andi_addi_tst_js`: Short code fragment that compares d0 with 5, then branches if the last result was zero, then adds 1 to d0, then copies d0 to a fixed memory address, then masks d0 with 15, then adds 201 to d0, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then returns.
- `advance_dialog_and_transition_scene`: Calls a hardware initialization routine, clears a global byte, then calls another routine whose result is masked to 3 bits and offset by 3.
- `load_sprite_and_jump_handler`: Tests a global byte; if nonzero it calls three routines in sequence with d0 values of 3, 15, and decimal 9234, clears a byte at a fixed address, loads a pointer from a global into a5, reads a word at offset 32, and passes it to another routine.
- `initialize_object_with_delay_loop`: Reads a count from a global variable, clears it, then runs a nested delay loop calling another routine and decrementing a counter from a fixed address for each iteration.
- `frag_cmpi_bcs_move_clr_bra`: Short code fragment that compares a fixed memory address with 12, then branches if the carry flag is set, then copies the memory at an offset from a5 to d1, then clears d0, then jumps to another point in the code.
- `compute_object_displacement_values`: Calls a random-number routine, masks the result with 7, multiplies d7 by 4 and adds the random value to compute an offset.
- `frag_move_jsr_andi_movea_adda_bra`: Short code fragment that copies d7 to the stack, then calls another routine, then copies the top of the stack to d7, then masks d0 with 15, then copies a5 to a4, then adds 62 to a4, then copies 15 to d6, then jumps to another point in the code.
- `frag_move_lsl_tst_bne_addq_andi_cmp_beq`: Short code fragment that copies d0 to d1, then shifts d1 left by 1, then tests an indexed entry from a4, then branches if the last result was not zero, then adds 3 to d0, then masks d0 with 15, then compares d0 with 15, then branches if the last result was zero, then loops back while counting down d6, then jumps to another point in the code.
- `frag_move_lsr_addq_subq_bne_rts`: Short code fragment that copies an indexed entry from a4 to d0, then shifts d0 right by 2, then copies d0 to an indexed entry from a4, then shifts d1 right by 1, then adds 1 to d1, then copies d1 to the memory at an offset from a6, then subtracts 1 from d7, then branches if the last result was not zero, then returns.
- `frag_adda_cmpi_bne_clr_rts`: Short code fragment that adds 18 to a5, then compares the memory at an offset from a5 with 0, then branches if the last result was not zero, then clears d0, then returns.
- `frag_move_andi_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then copies 0 to the memory at an offset from a5, then masks d0 with 255, then copies d0 to the memory at an offset from a6, then returns.
- `setup_screen_and_load_resources`: Calls several initialization routines in sequence, loads command 35 into another routine, then conditionally issues two more commands based on whether a global byte is nonzero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_to_global_buffer`: Saves registers a0 and a6 on the stack, calls a setup routine, then copies four 16-bit words from the structure pointed to by a6 into a fixed global buffer at address a fixed address with a two-word gap between pairs.
- `frag_jsr_move_rts`: Short code fragment that calls another routine, then copies 0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_indexed_pointer_to_global`: Compares a global word against 2; if equal, sets d0 to 1, otherwise d0 is unchanged.
- `store_second_indexed_pointer_global`: Compares a global word against 2; if equal, clears d0 to zero, otherwise d0 is unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movea_jsr_rts`: Short code fragment that copies a4 to the stack, then copies an address to a4, then copies d0 to the memory at a4, then calls another routine, then copies the top of the stack to a4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_move_add_adda_jsr_rts`: Short code fragment that copies a fixed memory address to a4, then copies d0 to the stack, then adds d0 to d0, then copies an indexed entry from a4 to d0, then adds d0 to a4, then calls another routine, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `scale_and_negate_coordinates`: Calls another routine twice, multiplying each returned value by a saved multiplier from d2 or d3, rounds up when bit 7 of the high word is set, and conditionally negates the result based on the sign byte in d3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_change_sprite`: Library stub: loads its arguments and the graphics library base, calls ChangeSprite and returns its result to the caller.
