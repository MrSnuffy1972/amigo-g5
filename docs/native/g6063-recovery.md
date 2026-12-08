# Game 6063 (beyond the ice palace (1988)(elite)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06063). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (914224 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 64 raw-word lines |
| Functions named and described | pass, 112 of 112 named (0 author symbols), 112 of 112 described (37 by rule, 70 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 908 of 908 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 243840 bytes, 56 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4843 of 4874 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5641 |
| code | 4370 |
| data | 129411 |
| padding | 658 |
| unused | 774144 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Beyond the Ice Palace (1988)(Elite)[cr].adf:Ice | 2 | 83 | 3 |
| Beyond the Ice Palace (1988)(Elite)[cr].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 460 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 82 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 46 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 512 | 27 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 2 |
| Beyond the Ice Palace (1988)(Elite)[cr].adf:Ice#unpacked | 1 | 3648 | 56 |

## Cases handled

- runtime segment an address: 345 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 58 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 46 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 363 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- beyond the ice palace (1988)(elite)[cr]/Beyond the Ice Palace (1988)(Elite)[cr].adf:Ice: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 115540 -> 243840 bytes), 88 of 88 windows confirmed in reference RAM, loaded at an address: recovered as u7
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 branch displacement, 1 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Beyond the Ice Palace (1988)(Elite)[cr].adf:Ice

- `depack_bytekiller_stream_checksum`: Depacks a ByteKiller-compressed stream backwards from the end of a packed data block into chip memory at a fixed address, reading control bits via the bit-reader helpers and copying either literal bytes or back-references for LZ-style compression.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Beyond the Ice Palace (1988)(Elite)[cr].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_invert_longwords`: Copies 97 blocks of 5 longwords from a source table to a destination area organized as five interleaved segments of 32 bytes each, inverting the first longword of each block with a bitwise NOT. The outer loop repeats for 97 iterations and the inner loop for 32 iterations per pass.
- `frag_bsr_movem_lea_movea_bra`: Short code fragment that calls another routine, then saves registers on the stack, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a2, then jumps to another point in the code.
- `save_registers_and_compute_address`: Pushes registers d0 through d7 and a0 through a3 onto the stack, loads the Custom chip base address into a0 and a pointer from global address a fixed address into a2, initializes d3 to 1026, d4 to 36, d5 to 254, d6 to 255, and d7 to 0, multiplies d2 by 160 and adds a constant offset to form an address in a1, then branches into another routine.
- `compute_blt_mask_and_offset`: Computes a bitmask width and blit offset from two coordinate inputs, adjusting for boundary conditions where either coordinate is below 64 or above 176.
- `compute_bitmask_and_offset_values`: Compares d1 against 177; if above or equal it computes d3 as (192 minus d1) times 64 plus 2.
- `update_structure_fields`: Computes a bitmask from the low nibble of d0 shifted into d7, derives an address offset from d1 by combining shifts and adds, then writes several computed values into fields at offsets 64 through 102 of the structure pointed to by a0.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `copy_and_invert_words`: Copies 49 blocks of 5 words from a source table to a destination area organized as five interleaved segments of 16 words each, inverting the first word of each block with a bitwise NOT. The outer loop repeats for 49 iterations and the inner loop for 16 iterations per pass.
- `frag_bclr_move_rts`: Short code fragment that clears bit 6 of a fixed memory address, then copies 127 to a fixed memory address, then copies 136 to a fixed memory address, then returns.
- `handle_keyboard_interrupt`: Reads a byte from the CIAA interrupt control register, acknowledges the interrupt via the custom chip interrupt request register, then reads the keyboard serial data register.
- `process_joystick_input`: Reads the joystick data port and CIAA parallel register, computes a directional bitmask from edge detection on the movement lines, combines it with the fire button state, and stores the result in a global byte.
- `frag_move_movea_bsr`: Short code fragment that copies a0 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a0, then copies a fixed memory address to a6.
- `execute_blt_graphics_sequence`: Reads two words from the parameter block in a0 to compute a source bitmap offset and a destination pointer, calls another routine to set up initial state, then clears and configures several Custom chip blitter registers including BLTCON1, BLTAFM, BLTALWM, BLTBMOD, BLTAMOD, and BLTDMOD.
- `wait_for_bit_clear`: Loops while bit 6 of the byte at offset 2 of the structure pointed to by a5 is set, calling another routine each iteration via a code fragment that saves registers, loads a fixed address into a6, and branches.
- `initialize_and_copy_data_buffers`: Clears a large block of memory starting at a global variable and populates several structured buffers by copying data from a table.
- `trigger_trap_and_check_value`: Executes a software trap instruction number 0, clears a word at an absolute memory location, compares it to 3, and branches backward if the value is less than 3, otherwise it returns immediately.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_tst_bne_beq_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then calls another routine, then tests d0, then branches if the last result was zero, then returns.
- `map_character_to_uppercase`: Scans downward through a 128-byte table starting at index 127 looking for a non-zero byte or the character 'b'. Once found, it looks up a secondary mapping for that character: carriage return and backspace pass through unchanged, characters below space become question mark, characters above opening brace become question mark, lowercase letters are converted to uppercase by subtracting 32, and all others pass through.
- `transform_bytes_via_logic`: Reads two bytes from consecutive global locations, performs a series of bitwise rotations, XOR operations, and extended shifts mixing both bytes together to produce new values, then writes the two modified bytes back to the same global locations.
- `frag_move_rts`: Short code fragment that copies 53800 to a fixed memory address, then returns.
- `update_display_list_pointers`: Reads a longword from a global variable and stores it as four consecutive word entries at offsets 0, 8, 16, and 24 of a buffer at an absolute address, each incremented by 8000 from the previous.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_helper_and_clear_flag`: Calls a routine to copy data blocks, then executes a trap instruction.
- `copy_and_or_data_blocks`: Performs multiple nested loops to copy 16-bit words from a source table to a destination structure at specific offsets (0, 7998, 15998, 23998), and then performs bitwise OR operations between a second source table and the same destination structure starting at offset 812.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_5`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_6`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `set_fire_button_and_populate_entries`: Sets bit 1 of the CIAA_PRA register to activate the joystick fire button, calls two subroutines, then loops four times filling a structure with values read from a table indexed by a counter multiplied by 10.
- `reset_audio_hardware`: Clears several memory locations using set-flag instructions and word clears, writes value 15 to DMACON to enable DMA channels, sets ADKCON to 255, and zeroes all four audio volume registers.
- `set_status_flags`: Checks four bytes at specific offsets from a pointer in a3 and, if each byte is non-zero, sets a corresponding byte to 1 at a different offset six bytes earlier from the same base pointer.
- `enable_audio_and_dma_channels`: Checks a global byte flag at offset 1463 of a local data area; if nonzero, writes decimal 255 to the ADKCON register to configure audio, then builds a value starting from decimal 33024 with bits 3 through 0 set via a loop, writes it to DMACON to enable DMA channels, and sets the flag byte at offset 1465 to signal completion.
- `update_music_channel_state`: Updates a four-channel music player state by cycling through channels, reading event bytes from data streams, calculating note frequencies via a lookup table, setting hardware audio period registers for each channel, and writing alternating color values to a copper list buffer while managing a global frame counter.
- `advance_music_event_pointer`: Reads a word from offset 10 of the structure in a0 into d0, loads a word from offset 8 into a2, adds d0 to a2, then increments d0 by 2.
- `frag_clr_move_bset_bra`: Short code fragment that clears the memory at an offset from a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then sets bit 1 of the memory at an offset from a0, then jumps to another point in the code.
- `copy_channel_state_to_buffer`: Copies the word at offset 28 of the structure in a0 to offset 30, stores a1 into offset 4, then writes a longword from a PC-relative address into offset 0 of the structure in a4 and sets the word at offset 4 of that structure to 32.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_sf_bra`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_st_move_clr_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_sf_bra_2`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then copies 0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then sign-extends d0, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `parse_hunk_table`: If a byte at offset 1464 of a3 is zero, it iterates through a table of 7 entries to calculate and store values in a structure using division by a fixed address, then fills two memory areas with patterns 49344 and 16191 and updates several offsets in a3.
- `configure_audio_dma_channels`: Sets bit 1 of CIAA_PRA, writes 255 to the ADKCON register to disable all four audio channels, calls a subroutine whose return value is stored at offset 4278 of a global structure.
- `copy_and_update_structure`: Clears a byte at offset 24 of a1, writes d2 to DMACON, copies 11 words from a source table to the structure pointed by a1, updates fields including a table-lookup pointer at offset 26, and runs a delay loop before setting a completion flag.
- `process_bitmask_and_configure_dma`: Reads a global byte, masks it with decimal 72, adds decimal 56, shifts left by 2, then performs a rotate-left-through-carry on two words at offsets 3828 and 3826 of a table pointed to by a3.
- `decrement_and_copy_fields`: Decrements a byte at offset 18 of a1 and branches if non-zero, otherwise writes d2 to DMACON, clears a byte in a4, conditionally copies four fields from the structure in a4 to offsets in a0, and sets bit 15 in d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32767 to the memory at an offset from a0 (2 times in a row), then loads the address of a location in the code into a1, then copies a1 to a fixed memory address.
- `copy_chip_memory_block`: Sets the supervisor interrupt level, then loops copying words from chip memory at address a fixed address to low memory starting at 256 while writing each source address to the COLOR00 register, and if a byte at a fixed address equals 116 patches several vectors with an RTI instruction before jumping to address 256.

### Beyond the Ice Palace (1988)(Elite)[cr].adf:Ice#unpacked

- `initialize_amiga_hardware_and_display`: Sets up the Amiga hardware by configuring display registers, clearing chip memory regions, loading color palette data into custom registers, and reading the vertical beam position to determine a screen-related value stored in a global variable.
- `copy_display_list_and_set_interrupts`: Copies 30 longwords from a source table into a buffer starting at absolute address 8 using a counted loop with DBRA.
- `initialize_and_halt_processor`: Stores the value 12338 into a global variable and sets another global byte to 15, then calls two other routines in sequence.
- `frag_moveq_clr_tst_beq_subq_dbra_rts`: Short code fragment that loads 50 into d0, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then loops back while counting down d0, then returns.
- `update_display_list_pointers_2`: Computes a source chip-memory address from two global coordinates, then compares it against a stored previous address.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_moveq_bsr_lea_move_subq_adda_dbra`: Short code fragment that loads 8 into d6, then calls another routine, then loads the address of the memory at an offset from a1 into a1, then copies a fixed memory address to d0, then subtracts 1 from d0, then adds d0 to a2, then loops back while counting down d6, then returns.
- `frag_moveq_bsr_lea_dbra_rts`: Short code fragment that loads 20 into d6, then calls another routine, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d6, then returns.
- `initialize_display_entry`: Reads a byte from a2 and compares it to 32; if below 32 stores 256 at offset 64 of a6, otherwise computes an address by shifting the byte left by 7 and adding to a3 storing it at offset 80 with value 2544 at offset 64, then loops three times storing a1 at offset 84 and 1025 at offset 88 while calling another routine.
- `copy_word_table_interleaved`: Copies 16-bit words from a source table into four interleaved destination rows spaced 32 bytes apart, repeating for 100 outer iterations with an inner loop of 15 copies per row.
- `process_display_entries_and_scroll`: Clears several global counters, conditionally writes display control bytes at offsets 92 and 93 of a structure pointer and decrements a counter, then if an active-entry flag and two sub-counters are positive calls a blitter setup routine, copies fourteen words from a table at absolute address into the returned buffer, stores adjusted screen coordinates, and clears the active-entry flag.
- `process_display_entry_list`: Iterates through a linked list of 34-byte display entries starting at offset 34 of the structure in a0, checking each entry's type byte at offset 6 and coordinate fields at offsets 4, 8, and 10 against screen bounds.
- `check_pair_proximity_bounds_2`: Compares two pairs of unsigned 16-bit values (d2/d3 and d5/d6) with wrap-around using a delta in d4, returning zero if the first pair's difference exceeds 28 or the second pair's difference exceeds 32, or minus one if either is out of range.
- `check_pair_proximity_bounds`: Compares two pairs of unsigned 16-bit values, returning zero if the first pair's difference exceeds 28 or the second pair's difference exceeds 16, and returning minus one when the second pair is within those thresholds.
- `advance_and_check_counter`: Increments a byte counter at offset 19 of a0 and compares it to the word at offset 20; when the counter wraps, increments d2 stored at offset 4, then checks whether the new value falls in specific ranges or exceeds a limit at offset 24 before potentially replacing it with the value at offset 22.
- `scan_table_entries_for_sentinel`: Reads a word from a data table indexed by the offset stored at offset 12 of the structure in a0, comparing it against the constants 1234 and 5678.
- `initialize_display_state_variables`: Loops from address 15880 to 18294 in steps of 34 bytes, writing the value 65504 at offset 8 of each entry.
- `process_display_list_commands`: Iterates through a command stream, decoding opcodes to determine operation types.
- `poll_hardware_device_status_table`: Scans a fixed block of hardware registers starting at absolute address 15880 in steps of 34 bytes, checking the word at offset 8 of each entry.
- `process_sprite_entries_and_update`: Iterates over multiple tables of sprite entries selected by a global index, checking each entry's X and Y coordinates against screen center values (with a threshold of 40 pixels), and when in range calls another routine to copy a 14-word template into the display list buffer and stores the entry data.
- `update_display_list_pointers_3`: Iterates over a table of 34-byte entries starting from a global pointer, checking each entry's validity flags and position bounds against two global coordinates.
- `frag_lea_moveq_move_bsr_addi_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 0 into d2, then loads 5 into d7, then copies 208 to d0, then loads 8 into d1, then copies the memory at a0 (advancing a0) to d2, then calls another routine, then adds 16 to d0, then loops back while counting down d7, then returns.
- `configure_blt_display_parameters`: Computes Amiga Blitter control registers (BLTCON0/1), modulo values, dimensions, and pointer addresses from two input parameters, stores them into a hardware-independent structure at offsets 64 through 102, then calls a sub-routine three times to program the Blitter channels for a display operation.
- `frag_btst_bne_rts_3`: Short code fragment that tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `copy_invert_longword_display_data`: Copies five longwords from a source table at address a fixed address into five interleaved destination buffers starting at a fixed address, inverting the first longword with a bitwise NOT. Repeats this for 16 entries across five parallel streams per outer iteration, looping 97 times total.
- `frag_bsr_movem_lea_movea_bra_2`: Short code fragment that calls another routine, then saves registers on the stack, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a2, then jumps to another point in the code.
- `setup_blt_sprite_block`: Saves registers d0 through d7 and a0 through a3 on the stack, loads the Custom chip base address into a0, reads a global pointer from a2, sets up fixed Blitter modulo values (d5 equals 254, d4 equals 36), multiplies d2 by 160 and adds a constant offset to form a source pointer in a1, then branches into another routine at an interior address.
- `initialize_blt_sprite_block`: Computes Blitter A and B pointers, modulo values, mask registers (BLTAFWM, BLTALWM), control words (BLTCON0, BLTCON1), and size from parameters in d0 and d1, then stores these into a sprite structure at offsets 64 through 102 of the Custom base.
- `frag_btst_bne_rts_4`: Short code fragment that tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `copy_invert_word_display_data`: Copies five words from a source table at address a fixed address into five interleaved destination buffers starting at a fixed address, inverting the first word with a bitwise NOT. Repeats this for 16 entries across five parallel streams per outer iteration, looping 49 times total.
- `set_bitplane_scroll_masks`: Checks that the scroll index in d1 is below 160 (after optionally calling another routine for values below 192), then loops 30 times to set or clear individual bit-plane scroll masks.
- `acknowledge_ciaa_keyboard_interrupt`: Clears bit 6 of CIAA Control Register A, then writes 127 followed by 136 to the CIAA Interrupt Control Register to acknowledge pending interrupts and restore the keyboard read direction.
- `read_joyport_and_update_globals`: Reads JOY1DAT and CIAA_PRA to detect joystick direction changes and fire button state, storing the combined result into a global byte at 19800.
- `process_input_and_update_camera`: Calls another routine to initialize display state variables and reads joystick input, then processes directional flags to adjust camera scroll positions by four pixels per step with boundary clamping against global limits.
- `run_title_screen_input_loop`: Clears two global counters, waits until a flag at offset 69 of a data structure becomes nonzero, then sets up display parameters via a helper routine and enters a loop that increments a frame counter up to 320.
- `render_blt_text_string`: Copies two words from the input buffer in a0 into a global parameter block (subtracting 8 from the first word), clears a global state variable, sets a mode byte to 8 and calls another routine, then sets the mode to 9.
- `check_input_key_sequence`: Calls another routine to get a character code, increments it by 1, then compares it against two consecutive bytes from a local table indexed by a global position variable.
- `load_and_wait_for_input`: Clears a global counter, calls an external routine via JSR, then loads seven data tables by calling a helper routine with each table address in a0 after setting two global words to 8/3 and later 7/15.
- `frag_bsr_move_andi_or_rts`: Short code fragment that calls another routine (2 times in a row), then copies a fixed memory address to d1, then masks d1 with 143, then merges d1 into d0, then returns.
- `frag_move_movea_bsr_2`: Short code fragment that copies a0 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a0, then copies a fixed memory address to a6.
- `render_blt_character_string`: Reads two words from the input buffer in a0 to compute a Blitter source pointer and control word, then sets BLTCON0, BLTCON1, BLTA/B/DPTH, BLTAMOD, BLTBMOD, BLTDMD, BLTAFWM, BLTALWM, and BLTSIZE registers.
- `frag_btst_bne_rts_5`: Short code fragment that tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 31 to d7, then loads the address of a fixed memory address into a0, then clears the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `frag_lea_move_adda_cmpa_bcs_clr_moveq_a`: Short code fragment that loads the address of a location in the code into a3, then copies a location in the code to d7, then adds d7 to a3, then compares a3 with 24238, then branches if the carry flag is set, then clears a fixed memory address, then loads the address of a location in the code into a3, then loads 7 into d7, then adds 4096 to a fixed memory address, then jumps to another point in the code.
- `build_display_word_table`: Loops 32 times, each iteration computing an offset from d0 and d1, calling an external routine via JSR at 53720 with a value from global 53782, then writing eight words per iteration into a table starting at a PC-relative address.
- `decode_display_list_entries`: Processes up to 32 entries of a table at 23726, where each entry holds an offset pair, four data words, a size, and a shift count.
- `frag_tst_bne_move_suba_clr_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then subtracts a5 from a5, then clears a fixed memory address, then calls another routine, then clears a fixed memory address, then returns.
- `search_and_insert_sprite_entry`: Searches a table of 26-byte entries starting at 25443 for a lexicographic match against a 5-byte key in a1, then shifts subsequent entries upward by 26 bytes to make room and copies the new key into the vacated slot, padding remaining bytes with periods (46).
- `clear_bitmaps_and_run_name_entry`: Clears two 32768-byte chip-memory regions word by word in a loop of 1999 iterations, then either draws five fixed text strings or builds a scrolling name-entry field with backspace and cursor handling via keyboard polling.
- `frag_move_bsr_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then returns.
- `frag_move_movea_bsr_bra`: Short code fragment that copies a0 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a0, then copies a fixed memory address to a6, then jumps to another point in the code.
- `handle_joystick_and_menu_input`: Computes Blitter source coordinates from two global position words using shifts and multiplies, calls another routine twice with different parameters, then polls joystick input via another routine.
- `initialize_display_and_render_text`: Clears four interleaved display buffers (each 8000 bytes apart) by zeroing longwords across all planes, copies color data from a template table into every fourth row of each plane, then bulk-copies the full buffer region to a secondary buffer.
- `execute_trap_and_check_flag`: Executes a trap instruction, clears the word at global address 1150, and compares it to three; if the unsigned value is below three it branches forward, otherwise it returns.
- `frag_bsr_tst_bne_beq_rts_2`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then calls another routine, then tests d0, then branches if the last result was zero, then returns.
- `sanitize_character_from_buffer`: Scans backward through a 128-byte global buffer for the last non-null character, then maps it through a translation table; control characters below 32 and above 122 become 63, lowercase letters are converted to uppercase by subtracting 32, and carriage return or backspace pass through unchanged.
