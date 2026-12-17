# Game 1659 (space harrier (1989)(grandstand)[cr melnok]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01659). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (913308 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 124 of 124 named (0 author symbols), 124 of 124 described (44 by rule, 54 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1293 of 1293 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4608 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3211 of 3211 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 562 |
| code | 20954 |
| data | 876428 |
| padding | 4 |
| unused | 15360 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Harrier (1989)(Grandstand)[cr Melnok].adf:bootblock | 1 | 41 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2653 | 84 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 355 | 20 |
| Space Harrier (1989)(Grandstand)[cr Melnok].adf bytes 20480-25088 (code never loaded by a reference run) | 1 | 57 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 31 | 3 |

## Cases handled

- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: custom-format (non-DOS) disk, 1728 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run play-lgpc01 slid through memory (an address: 48 64 KB pages each with >= 29491 distinct PCs executed, 778609 of its 778761 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-lgpc02 slid through memory (an address: 48 64 KB pages each with >= 29491 distinct PCs executed, 778609 of its 778761 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-lgpc03 slid through memory (an address: 48 64 KB pages each with >= 29491 distinct PCs executed, 778609 of its 778761 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-m1500 slid through memory (an address: 48 64 KB pages each with >= 29491 distinct PCs executed, 778609 of its 778761 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-m3000 slid through memory (an address: 48 64 KB pages each with >= 29491 distinct PCs executed, 778609 of its 778761 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-menu slid through memory (an address: 48 64 KB pages each with >= 29491 distinct PCs executed, 778609 of its 778761 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-mixed slid through memory (an address: 48 64 KB pages each with >= 29491 distinct PCs executed, 778609 of its 778761 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- runtime segment an address: 1027 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 266 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: bytes 20480-25088 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: 1 logged loads cover 4608 bytes of the image
- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: 22 track-loaded blocks found in recovered runtime segments and classified through them
- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: blocks 2-27 (bytes 1024-14336) outside the filesystem hold data, not code (opcode density 0.027, entropy 5.35)
- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: blocks 29-36 (bytes 14848-18944) outside the filesystem hold data, not code (opcode density 0.058, entropy 5.97)
- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: blocks 66-89 (bytes 33792-46080) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.62)
- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: blocks 118-119 (bytes 60416-61440) outside the filesystem hold data, not code (opcode density 0.035, entropy 2.69)
- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: blocks 122-635 (bytes 62464-325632) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.13)
- space harrier (1989)(grandstand)[cr melnok]/Space Harrier (1989)(Grandstand)[cr Melnok].adf: blocks 637-1759 (bytes 326144-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.94)
- RAMSCAN: 4 confirmed routine segment(s) from the run-end RAM image, 764 bytes, added as run-time units
- 1 never-loaded region(s), 4608 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Harrier (1989)(Grandstand)[cr Melnok].adf:bootblock

- `call_single_boot_subroutine`: Seven-instruction boot block entry that makes a single call to one unnamed routine.
- `pass_control_to_routine`: Single-instruction routine whose address is taken by a PC-relative load.
- `update_interrupt_registers_and_io`: Writes the interrupt enable and request hardware registers and issues an Exec DoIO request.
- `issue_io_request_then_call`: Issues an Exec DoIO request within a twelve-instruction routine and then calls one unnamed routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clears_and_initializes_blt_buffers`: Clears two chip-memory regions via Blitter DMA fill (zero-fill and 65535-fill) using BLTDPTH, BLTADAT, and BLTSIZE registers, then computes a table of eight 16-bit values at offset 88 of the structure in a6 by dividing a scaled range into evenly spaced entries.
- `render_frame_with_conditional_helpers`: Calls four unconditional helpers, then conditionally calls two more when counters at offsets 778 and 776 of the structure in a6 are positive (the second also requires offset 124 to exceed 665), then calls two final helpers and wraps a counter at offset 122 modulo 10.
- `parses_blit_command_stream`: Loads a base pointer from offset 54 of the structure in a6, adds 1408 to it, then reads a signed count byte from the stream in a5; if negative it branches away.
- `compute_blit_offsets_loop`: Subtracts 7 from a counter in d0, doubles it to form a word index, computes a source address by indexing into a table relative to a6, and calls a blit routine.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `run_score_name_entry_loop`: Initializes state fields in the game structure (timers, counters, palette data via blitter fill), then loops drawing letter sprites for a name-entry screen, stepping a letter index through capital A to Z as joystick input changes direction, with a countdown timer that decrements each frame.
- `compact_sorted_entry_table`: Scans up to 8 entries at offset 788 from a6, comparing each long word against a threshold at offset 780, then shifts remaining table entries and data records downward by one slot to remove the matched entry.
- `frag_move_subq_clr_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then subtracts 3 from a2, then clears the memory at a2 (advancing a2) (3 times in a row), then returns.
- `frag_btst_beq_movem_jmp`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then jumps to another point in the code.
- `frag_movem_move_rte`: Short code fragment that restores saved registers from the stack, then copies 4 to a fixed memory address, then returns from the exception.
- `update_camera_and_render_frame`: If a flag at offset 44 of the structure in a6 is nonzero, stores a handler pointer at offset 140, computes two parallax scroll offsets from values at offsets 28 and 26 into offsets 84 and 86, then calls three sub-routines conditionally based on flags at offsets 122 and 138.
- `check_timer_wrap_and_reset`: Subtracts a 16-bit counter at offset 48 from a6 by another at offset 48; if the difference is less than 3 it copies the first value into the second, inverts a word at offset 42, and either stores a constant or loads a code address depending on whether the inverted result was zero.
- `frag_move_lea_clr_bra`: Short code fragment that copies 58652 to the memory at an offset from a6, then loads the address of a location in the code into a1, then copies a1 to a fixed memory address, then clears the memory at an offset from a6, then loads the address of a location in the code into a1, then copies a1 to the memory at an offset from a6, then jumps to another point in the code.
- `add_bcd_digit_bytes`: Adds four packed BCD digit bytes from a source area starting at offset 304 from a6 into a destination area starting at offset 284, processing from least significant to most significant byte using the abcd instruction for decimal carry adjustment.
- `find_empty_sprite_slot_and_init`: Clears a long word at a1, then scans up to 16 five-word entries in a table at offset 2172 from a6 for one whose first word is zero; when found it copies three words from the structure at a1 into that slot, writes constants 8 and 0, and calls an external routine with mode 3.
- `frag_lea_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a2 into a2, then loops back while counting down d5, then returns.
- `frag_moveq_bsr_rts`: Short code fragment that loads 0 into d4, then loads 7 into d3, then calls another routine, then returns.
- `frag_moveq_lsl_swap_clr_bsr_rts`: Short code fragment that loads 0 into d4, then loads 1 into d3, then shifts d2 left by 8, then swaps the halves of d2, then clears d2, then calls another routine, then returns.
- `blit_chip_bitmaps_to_display`: Loops over rows controlled by d3, rotating d2 left by 4 bits each iteration to extract a nibble that selects one of several source bitmap patterns; for each row it copies 8 scan lines of chip memory into the display using masked AND and OR operations at a stride of 10616 bytes between bitplanes.
- `blit_four_planes_with_loop`: Waits for the blitter to be idle by polling bit 6 of DMACONR before each pass, programs BLTCON0 to decimal 4010 and clears BLTCON1, sets first-word mask to -1 and modulo registers, then loops over pairs of planes setting blitter source and destination pointers with offsets of 10648 bytes between passes and a size from d4, decrementing a plane-pair counter in d6 by 2 each iteration until it is exhausted.
- `decode_keyboard_scancode`: Reads a keyboard serial byte when the CIA A interrupt flag is set, configures the control register for input handshake by toggling bits, waits for the acknowledge bit to clear, inverts and rotates the received code, then stores the raw code and a table lookup result into consecutive bytes of a global variable.
- `copy_frame_set_background_colour`: Enables DMA, acknowledges interrupts masked by 112, increments a frame counter at offset 46 of the structure in a6 and resets offset 44 to -1, then calls two helpers.
- `poll_fire_button_state`: Tests bit 6 of CIAA_PRA and bit 2 of POTGOR; if either is clear it sets a word at offset 36 from a6 to -1, otherwise if bit 7 of CIAA_PRA is set it returns immediately, else it clears that word; in the non-return path it also writes -1 as a byte at offset 18.
- `setup_audio_channels_and_wait`: Writes period and volume values from d2 and d3 into both audio channel registers, sets DMA control to enable audio, then polls INTREQR until both audio interrupt flags are set; after they fire it clears the audio pointers, sets length to 2, and restores DMA control.
- `debounce_fire_button_release_press`: Waits for bit 6 of CIAA_PRA to go low, runs a 65536-iteration delay loop with nop instructions, then waits for the same bit to go high followed by another identical delay loop, producing a fixed-duration debounce sequence on the fire button line.
- `set_color_and_debounce_button`: Writes d1 to the background color register at offset 384 from the custom chip base, then performs the same two-phase debounce as a similar routine: waits for bit 6 of CIAA_PRA to clear, delays via a 65536-count loop, waits for it to set, and delays again before returning.
- `zero_four_word_fields`: Clears four consecutive 16-bit fields at offsets 32, 34, 40, and 44 of a table pointed to by a4 (computed as PC plus an offset), writing zero to each word.
- `read_joystick_and_update_scroll`: Reads joystick or mouse input from CIAA_PRA and POTGOR, computes horizontal and vertical scroll deltas with clamping (horizontal range -23 to 23, vertical range 105 to 206), stores them at offsets 30 and 32 of the structure in a6, then applies smoothing toward those targets and selects a sound effect index based on the resulting velocity.
- `frag_moveq_add_not_and_tst_bne_sub_clr`: Short code fragment that loads 15 into d6, then adds d6 to d3, then inverts d6, then masks d3 with d6, then tests d2, then branches if the last result was not zero, then subtracts the memory at an offset from a6 from d1, then clears the memory at an offset from a6, then jumps to another point in the code.
- `blit_scroll_window_copper_sync_2`: Computes source and destination pointers for a scrolling window region based on horizontal and vertical scroll offsets, then programs the Amiga blitter to copy the visible portion of a tiled bitmap into a temporary buffer at offset 7848 in the data structure pointed to by a6.
- `blit_scroll_window_copper_sync`: Computes source and destination pointers for a scrolling window region based on horizontal and vertical scroll offsets, then programs the Amiga blitter through multiple copper-synced passes.
- `blit_object_planes_with_masked_passes`: Waits for the blitter to be idle before each pass, then programs a sequence of blits: an initial full-mask pass from three source pointers derived from a1 with increments of d7 into a destination at offset 7848 from a6, followed by passes using control value 3580 and 4042 with modulo values from d1.
- `blit_fixed_block_to_bitplane_offsets`: Waits for the blitter to be idle, then programs a blit with control value 4042, constant modulo values of 66 for A and B and 42 for C and D, and size 961.
- `unpack_level_data_block`: Clears a large scratch buffer at absolute address a fixed address (2048 longwords zeroed), then reads a packed data block from a source table at a fixed address and unpacks it into the scratch buffer and various fields of the game state structure pointed to by a6.
- `expand_color_palette_data`: Reads groups of three bytes from two source regions in the structure pointed to by a6 (offsets 152 and 194) and expands them into a packed word table starting at a global address, applying nibble-interleaving transforms with multiply-by-three-and-shift-right-two and simple halving operations.
- `scale_and_rasterize_bitmap_block`: Reads a width parameter from the data stream, optionally clamps it via a color-setting subroutine if above thresholds of 112 or 126, and stores derived dimensions into a global structure at offsets 7828 through 7840.
- `write_bitmask_to_sprite_planes`: Translates a character code in d0 into a sprite index, then loops four times to write a bitmask pattern from a table into the bitplane memory at offset 54 of a6 plus an offset in d1.
- `frag_move_moveq_beq_bsr_addq_bra_rts`: Short code fragment that copies d0 to the stack, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then adds 1 to d1, then jumps to another point in the code, then copies the top of the stack to d0, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_rol_bsr_rts`: Short code fragment that saves registers on the stack, then rotates d2 left by 8, then calls another routine, then rotates d2 left by 8, then calls another routine, then restores saved registers from the stack, then returns.
- `convert_four_bytes_via_helper`: Saves registers d0, d2 and d3 on the stack, then rotates register d2 left by 8 bits four times calling a helper routine after each rotation to process one byte of d2 at a time, restores the saved registers and returns.
- `convert_nibbles_to_sprite_codes`: Loops twice, rotating d2 left by four bits each iteration to extract a nibble into d0, adds 48 to form an ASCII digit, and adds 7 more if the result exceeds 57.
- `convert_byte_to_eight_sprite_codes`: Loops eight times rotating d0 left by four bits to extract each nibble, adds 48 to form an ASCII digit, and calls another routine to write the sprite bitmask.
- `frag_movea_move_jsr_rts`: Short code fragment that copies the memory at a1 (advancing a1) to a0, then copies the memory at a1 (advancing a1) to d0, then calls another routine, then returns.
- `frag_movea_jsr_rts`: Short code fragment that copies the memory at a0 to a0, then calls another routine, then returns.
- `frag_andi_bsr_movem_rts`: Short code fragment that masks d1 with an address, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_disk_and_call_handler`: Saves registers, loads addresses for Custom chipsets and CIA hardware, writes a value to a global variable, calls another routine, sets d0 to 84 and calls a second routine, then clears the global variable before restoring registers and returning.
- `initialize_hardware_registers`: Saves a register value to the stack, modifies hardware control registers related to CIA timers and interrupts, and restores the saved value before returning.
- `initialize_scroll_timer_state`: Calls another routine to obtain a value in d0, divides it by 6000, and stores the quotient and remainder into fields of a structure pointed to by a3 at offsets 2, 4, 8, 12, and 16.
- `frag_move_bsr_moveq_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then calls another routine, then jumps to another point in the code.
- `copy_bytes_from_source_buffer`: Copies a count of bytes from d0 from a source buffer indexed by an offset at offset 8 of a structure in a3 to a destination pointer stored at offset 12 of that structure, then increments the destination index and stores the updated pointer back.
- `frag_move_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then calls another routine (2 times in a row), then adds 1 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_btst_beq_bsr_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_lsr_cmp_beq_blt_sub_subq_dbra`: Short code fragment that calls another routine, then shifts d0 right by 1, then compares d0 with the memory at an offset from a3, then branches if the last result was zero, then branches if the comparison was less, then subtracts the memory at an offset from a3 from d0, then subtracts 1 from d0, then calls another routine, then loops back while counting down d0, then returns.
- `frag_move_sub_subq_bsr_dbra_rts`: Short code fragment that copies the memory at an offset from a3 to d1, then subtracts d0 from d1, then copies d1 to d0, then subtracts 1 from d0, then calls another routine, then loops back while counting down d0, then returns.
- `reset_chip_and_wait_for_signal`: Writes a sequence of values to offsets within a hardware register block pointed to by a0, waits for bit 1 of the register at offset 30 to become set, then checks chip RAM at address 128 for specific marker patterns before entering a wait loop on a flag at offset 32.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_btst_beq_bsr_bra_2`: Short code fragment that tests bit 4 of the memory at a2, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_bset_subq_bra`: Short code fragment that sets bit 1 of the memory at a1, then subtracts 1 from the memory at an offset from a3, then jumps to another point in the code.
- `update_hardware_status`: Clears bits 0 and 1 of a byte at address in a1, sets bit 0, reads a byte from a memory address, masks it with 192, sets bit 3, writes it back, then writes fixed values to several hardware registers, and finally returns.
- `frag_bclr_bra`: Short code fragment that clears bit 2 of the memory at a1, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 2 of the memory at a1, then jumps to another point in the code.
- `frag_move_nop_btst_bne_rts`: Short code fragment that copies 119 to d0, then copies 127 to a fixed memory address, then pauses for one no-operation step (3 times in a row), then copies d0 to a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 135 to a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `unpack_and_update_frame_data`: First checks a magic value at chip memory address 128; if present it loops 750 times unpacking interleaved bit fields from source data into destination words using a mask of alternating bits.
- `frag_bsr`: Short code fragment that calls another routine.
- `configure_blt_and_copy_bitplanes`: Computes Blitter dimensions and modulo values from parameters in d0, d1, and the structure in a0, stores them in global tables indexed by a value from another structure, waits for the DMA request bit to clear, programs the Blitter control registers, then calls a sub-routine five times to copy data between chip memory addresses.
- `frag_btst_bne_add_move_rts`: Short code fragment that tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then adds d3 to d7, then copies a1 to the memory at an offset from a5, then copies d7 to the memory at an offset from a5 (2 times in a row), then copies d5 to the memory at an offset from a5, then returns.
- `frag_movem_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads 0 into d2, then calls another routine, then loads 1 into d2, then calls another routine, then loads 2 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `blit_from_stored_modulo_values`: Reads previously stored Blitter modulo and size values from global tables indexed by d2, exits early if the modulo is zero, otherwise waits for DMA availability, programs the Blitter control registers with fixed control word 2544, and calls a sub-routine five times to copy data between hardcoded chip memory addresses.
- `frag_btst_bne_add_adda_move_rts`: Short code fragment that tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then adds d3 to d7, then adds d3 to a1, then copies a1 to the memory at an offset from a5, then copies d7 to the memory at an offset from a5, then copies d5 to the memory at an offset from a5, then returns.
- `set_blitter_region_parameters`: Waits for the blitter, sets its control and mask registers, and writes three address and size values for the region.
- `relocate_table_entry_pointers`: Reads a count from a global variable at address 53276, uses it to index into a table, then loops through entries adding a base address of 53280 to each pointer value stored in the table.
- `decompress_sprite_data_blocks`: Loops 199 times, each iteration calling another routine five times to decompress or copy data blocks into five destination buffers at addresses starting from an address spaced 8800 bytes apart, reading compressed data sequentially from a source buffer at address an address.
- `copy_bytes_with_length_prefix`: Reads a length byte from the buffer in a0; if negative it branches away, otherwise it uses the length as a loop counter to copy that many bytes from a0 to the buffer in a1, decrementing a running total in d5 by the length plus one each iteration.
- `frag_cmp_beq_neg_sub_subq_move_dbra_bra`: Short code fragment that compares d1 with 128, then branches if the last result was zero, then negates d1, then subtracts d1 from d5, then subtracts 1 from d5, then copies the memory at a0 (advancing a0) to d0, then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `extract_packed_color_values`: Loops 32 times reading three bytes at a time from chip memory starting at address 17408, combines them into a 16-bit color value by shifting and masking nibbles, then stores the result into two separate global tables.
- `adjust_and_copy_color_table`: Loops 16 times processing 32 entries in a global table, decrementing each 16-bit value's individual nibbles by one if they are nonzero, waits for the vertical blank flag at VHPOSR to clear and then set again, then copies the processed table to a second global table.
- `clear_table_process_vbi_copy`: Clears a 64-byte global table to zero, then iterates 16 times over 32 entries comparing nibbles of two parallel tables and incrementing mismatched values.
- `handle_ciaa_input_interrupt`: Checks bit 5 of INTENAR and reads CIAA_PRA to set bytes at offsets 12 and 36 in the structure pointed to by a6 based on fire button states.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_scroll_and_command`: Sets interrupt enables, then updates a scroll counter at offset 4 of a structure in a3 and adjusts a ping-pong direction byte at offset 10, writing a brightness value into a sprite data table indexed by a global counter.
- `advance_table_stepped_counter`: Decrements a counter at offset fourteen of the addressed structure and reloads it from a lookup table when it reaches zero, then adds a table entry to a byte at offset fifteen.
- `update_sprite_position_and_frame`: Computes a sprite's horizontal position by reading a signed index from a lookup table at offset 27 of the structure in A0, combining it with speed and acceleration bytes at offsets 20 and 24, multiplying through a direction-dependent table, and writing the result as a word to offset 6 of the hardware sprite entry in chip memory (base a fixed address plus byte offset 38).
- `clear_and_set_globals`: Clears several global variables and writes fixed values into two more of them.
- `advance_sprite_frame_index`: Reads a byte from offset 1 of the structure in a0, adds 2 to it, compares against the byte at offset 6 and branches if equal, otherwise reads a byte from offset 7 and a word from offset 4, combines them to index into a table via a3, stores the incremented value back to offset 1, then branches to another routine's code.
- `frag_bset_bra_2`: Short code fragment that sets bit 5 of the memory at a0, then sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bset_bra_3`: Short code fragment that sets bit 5 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then sets bit 2 of the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_add_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds d0 to d0, then copies d0 to the memory at an offset from a0, then sets bit 6 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_bra_4`: Short code fragment that sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears the memory at a0, then jumps to another point in the code.
- `frag_move_ext_andi_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then sign-extends d1, then masks d1 with 32895, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `processes_command_byte_stream`: Decrements a repeat counter at offset 17 of the structure in a0, returning early if nonzero; otherwise masks the flags byte with 80, reads command bytes from a buffer pointed to by a3 plus a word offset stored at offset 2, and dispatches each byte by comparing it against a threshold in d2.
- `dispatches_command_byte_stream`: Reads two bytes from the buffer in a1 into offsets 168 and 169 of the structure in a3, then reads a third byte, increments it by one, and stores the result as a word at offset 5452 of that structure.
- `reset_stream_position_state`: When a flag at offset 36 of the structure addressed by A0 is clear, it resets a counter field, sets a state byte to two and stores a value into a global.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a2, then copies an indexed entry from a2 to d0, then copies an indexed entry from a2 to d1, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `decrement_counter_and_write_dma`: Multiplies a value from a register by ten, then, when a counter byte at offset 37 of the structure addressed by A0 is nonzero, decrements that counter.
- `clear_and_set_globals_2`: It clears several global variables and writes fixed values into two more of them.

### Space Harrier (1989)(Grandstand)[cr Melnok].adf bytes 20480-25088 (code never loaded by a reference run)

- `add_bcd_digit_pairs`: Adds four BCD byte values from a source area at offsets 784 through 787 of the structure in a6 to corresponding destination bytes at offsets 780 through 783 using abcd, processing least-significant byte first.
- `blit_column_pairs_with_masks`: Waits for the blitter idle bit, sets BLTCON0 to 4042 and mask/modulo registers, then loops over pairs of columns performing four blits per iteration with source pointers offset by 10648, 21296, and 31944 bytes from a base in a0, advancing the base by 2 each pass until a counter in d6 is exhausted.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unpack_disk_sector_header`: Multiplies an index in d0 by 6 to address a table entry, reads a 32-bit value from the table, and stores it at offset minus 4 from a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_and_ori_rts`: Short code fragment that copies a fixed memory address to d4, then masks d4 with 192, then merges 8 into d4, then copies d4 to a fixed memory address, then copies 127 to a fixed memory address, then returns.
- `frag_move_moveq_addq_bclr_ori_andi_and`: Short code fragment that copies the memory at an offset from a4 to d4, then loads 255 into d1, then adds 3 to d4, then clears bit d4 of d1, then merges 249 into the memory at a5, then masks the memory at a5 with 135, then merges 120 into the memory at a5, then masks the memory at a5 with 127, then masks the memory at a5 with d1, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_and_lsr_btst_beq_rts`: Short code fragment that copies d7 to d6, then masks d7 with 255, then copies d7 to a fixed memory address, then shifts d6 right by 8, then copies d6 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `compute_track_and_sector_index`: Divides a position counter by eleven to get a track value, sets a flag when the track has not changed since last time, and stores the remainder as the current sector and the following index as the next sector.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `configure_floppy_disk_controller`: Writes DSKLEN to 16384, DSKSYNC to 17545, and loads DSKPTH from the pointer at offset 12 of a4, then configures ADKCON in two steps (26112 then 38144), enables DMA via DMACON with value 33296, sets INTREQ to request interrupt 2, writes DSKLEN twice more with 39168, and calls a subroutine.
- `frag_move_btst_beq_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then tests bit 1 of d1, then branches if the last result was zero, then copies 2 to the memory at an offset from a0, then copies 16384 to the memory at an offset from a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `pack_interleaved_bit_pairs`: Computes a destination pointer from a word at offset 28 of a4 subtracted from another value, multiplied by 512, then loops 128 times reading longwords from two source buffers at offsets 48 and 512 of a0, masking each with d5, shifting the first left by one bit, OR-ing them together, and storing the result to consecutive longwords at the computed destination.
- `copy_sector_bytes_with_count`: Copies bytes from a source buffer to a destination buffer until a remaining count reaches zero or the 512-byte limit is hit, then stores the updated pointer and remaining count.
- `frag_ori_andi_rts`: Short code fragment that merges 248 into the memory at a5, then masks the memory at a5 with 135, then merges 248 into the memory at a5, then returns.
