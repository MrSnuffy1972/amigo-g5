# Game 3152 (Clik Clak): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03152). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922096 top-level bytes in 155 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 15 of 15 units identical (bytes and relocations), 19 raw-word lines |
| Functions named and described | pass, 395 of 395 named (0 author symbols), 395 of 395 described (86 by rule, 279 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2432 of 2432 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 119056 bytes, 48 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12147 of 12150 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 254056 |
| code | 12600 |
| data | 561257 |
| padding | 21479 |
| unused | 72704 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Clik Clak.adf:CLIK_TRAINER | 3 | 137 | 5 |
| Clik Clak.adf:CLIK | 5 | 252 | 6 |
| Clik Clak.adf:INTRO | 2 | 79 | 3 |
| Clik Clak.adf:addmem | 1 | 25 | 1 |
| Clik Clak.adf:addmem2 | 2 | 26 | 1 |
| Clik Clak.adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 558 | 23 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 615 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1777 | 34 |
| Clik Clak.adf:CLIK_TRAINER#unpacked | 1 | 1772 | 33 |
| Clik Clak.adf:CLIK#unpacked | 1 | 5857 | 222 |
| Clik Clak.adf:INTRO#unpacked | 1 | 1007 | 48 |
| Clik Clak.adf:fine1.bmap#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Clik Clak/Clik Clak.adf:fine2.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4192 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:logo.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2460 -> 8960 bytes)
- Clik Clak/Clik Clak.adf:fine1.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (7532 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:sidney.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3264 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:sfinge.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4396 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:fine6.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4704 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:bricks.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (13104 -> 40992 bytes)
- Clik Clak/Clik Clak.adf:fine5.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3500 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:bricks1.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (11784 -> 40992 bytes)
- Clik Clak/Clik Clak.adf:fine13.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10036 -> 19216 bytes)
- Clik Clak/Clik Clak.adf:pzarossa.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3820 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:bigbang.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3148 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:slot.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3284 -> 15392 bytes)
- Clik Clak/Clik Clak.adf:mod.game1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (35196 -> 56176 bytes)
- Clik Clak/Clik Clak.adf:mod.game2: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (36904 -> 51904 bytes)
- Clik Clak/Clik Clak.adf:panel.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1848 -> 8960 bytes)
- Clik Clak/Clik Clak.adf:fine3.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4796 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:fine11.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4792 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:mod.intro: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (37892 -> 51064 bytes)
- Clik Clak/Clik Clak.adf:fine10.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5660 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:mod.game: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (35456 -> 64484 bytes)
- Clik Clak/Clik Clak.adf:partenon.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3224 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:fine7.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5424 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:liberta.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3628 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:arena.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2932 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:eiffel.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2904 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:mod.gameover: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10260 -> 14208 bytes)
- Clik Clak/Clik Clak.adf:castello.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4116 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:incas.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2928 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:fine4.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (6092 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:icons.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4128 -> 40992 bytes)
- Clik Clak/Clik Clak.adf:mod.slot: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (8892 -> 21708 bytes)
- Clik Clak/Clik Clak.adf:fine12.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (7028 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:cina.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3428 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:mod.progetto: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (14224 -> 20048 bytes)
- Clik Clak/Clik Clak.adf:Pisa.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5016 -> 32000 bytes)
- Clik Clak/Clik Clak.adf:fine9.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5680 -> 20752 bytes)
- Clik Clak/Clik Clak.adf:loader.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (20876 -> 32032 bytes)
- Clik Clak/Clik Clak.adf:fine8.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5576 -> 20752 bytes)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 4EB8) A7=an address (A7)=an address, slid to exec.library -an address): 494 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- runtime segment an address (play-lgpc01): 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 528 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 342 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1078 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Clik Clak/Clik Clak.adf:CLIK_TRAINER: crunched executable decrunched by XFDMaster (CrunchMania Normal (xfd), 25228 -> 163368 bytes), 21 of 22 windows confirmed in reference RAM: recovered as a hunk executable
- Clik Clak/Clik Clak.adf:CLIK: crunched executable decrunched by XFDMaster (Imploder (xfd), 65536 -> 163716 bytes), 40 of 53 windows confirmed in reference RAM: recovered as a hunk executable
- Clik Clak/Clik Clak.adf:INTRO: crunched executable unpacked with ancient scan (ByteKiller 2.0 (xfd), 18952 -> 98304 bytes), 17 of 17 windows confirmed in reference RAM, loaded at an address: recovered as u13
- Clik Clak/Clik Clak.adf:fine1.bmap#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- Clik Clak/Clik Clak.adf:CLIK_TRAINER: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- Clik Clak/Clik Clak.adf:CLIK: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 2 never-loaded region(s), 119056 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Clik Clak.adf:CLIK_TRAINER
- Clik Clak.adf:INTRO
- Clik Clak.adf:CLIK_TRAINER#unpacked
- Clik Clak.adf:INTRO#unpacked

## Copy protection found

- none found

## Functions


### Clik Clak.adf:CLIK_TRAINER

- `initialize_program_entry`: The routine calls another routine multiple times and invokes a function pointer stored in a global variable.
- `decrement_to_minus_one`: The routine loads a short value from a register, repeatedly decrements it until it reaches -1, and then returns.
- `decode_bitstream_into_buffer`: Reads a bit-packed word from an inline data block, extracts bits one at a time via repeated calls to a random-bit helper, and uses each extracted value as an index into a mask table to select a run length and source offset.
- `select_half_or_input_word`: Returns half of a second word when a flag equals one, otherwise returns the input word unchanged.
- `compute_masked_value`: Performs arithmetic and bitwise operations on d6 and d7, then masks the result in d0 with a value from a table indexed by d1 before returning.

### Clik Clak.adf:CLIK

- `init_and_check_pattern`: Invokes several routines and loops three times, then clears a memory location and, when a value matches a specific pattern, stores it and zeroes a global variable.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `decompress_and_load_resources`: Loops twice, calling a function pointer in a4 to fetch parameters and an LZW decompression routine to decode data into a buffer.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `decompress_lzw_stream`: Decodes an LZW-compressed data stream from the source buffer pointed to by a0 into the destination buffer pointed to by a3, using a sliding window of size d4 with wraparound.
- `frag_or_ori_move_movem_bra`: Short code fragment that merges d0 into d0, then merges 178 into d0, then copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Clik Clak.adf:INTRO

- `unpack_intro_bit_buffer`: Decodes a packed bitstream into the chip memory starting at address a fixed address using two opcodes: opcode 0 reads 3 bits as a count, then copies that many bytes from an offset within the last 8 bytes (a LZ77-style back-reference), and opcode 1 reads 8 bits as a literal byte stored directly.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Clik Clak.adf:addmem

- `open_intuition_and_set_window`: Opens the intuition.library via OpenLibrary, stores the returned pointer in a global variable, then calls two function pointers from the library structure (at offsets -552 and -318 relative to the base) with arguments including width 5, height 5, and -1 for position.

### Clik Clak.adf:addmem2

- `initialize_libraries_and_cleanup`: The routine calls library functions via base pointers, writes a byte through a pointer chain, and then calls additional library functions before returning.

### Clik Clak.adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_library_and_forbid_exec`: Sets several global variables to constants including 65535, 1, and a fixed address, then makes four calls to another routine followed by calls through function pointers and direct subroutines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_moveq_lsl_move_rts`: Short code fragment that saves registers on the stack, then copies an address to a2, then loads 1 into d2, then shifts d2 left by d0, then shifts d0 left by 4, then copies an address to an indexed entry from a2, then copies 1 to an indexed entry from a2, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_interrupt_state_and_blit_scene`: Sets bit 1 of the CIA joystick/mouse port register, saves the current DMA control and interrupt enable registers (with bit 15 forced set) into global variables, then clears all DMA and interrupts by writing 32767 to each.
- `int_handler_blit_scene_advance`: Saves all registers, enables DMA by writing 33792 to DMACON, then calls three subroutines in sequence: one that decrements a global counter and returns if still positive, one that waits for the blitter to be idle and sets up two consecutive blit operations, and one that checks whether a global scene counter exceeds 20 (resetting it to zero) or otherwise loads a pointer and ten word values from a table.
- `populate_pointer_table_from_bytes`: Loops reading bytes from a table pointed to by a0, using each nonzero byte as an index shifted left by 2 into a second table pointed to by a1.
- `blit_sprite_rows_to_screen_buffer`: Reads bytes from a command list indexed by a global counter, and when a byte equals 1 it advances the counter and adjusts a destination offset by adding 600.
- `process_command_list_with_delay`: Decrements a global counter and returns if still positive.
- `blit_two_bitplane_copies_via_blt`: Waits for bit 6 of DMACONR to clear (no blitter active), then sets up two consecutive blit operations.
- `copy_word_table_with_countdown`: Decrements a global counter and returns if still positive.
- `mask_bytes_toggle_bit`: Masks three consecutive bytes at offsets minus one, minus two and minus three from a pointer in a2 with constants seventeen, fifty-one and sixty-eight respectively, then toggles bit (d2 modulo eight) of the byte pointed to by a5 via XOR.
- `read_scroll_values_from_first_table`: Uses two global indices to offset into two separate tables, reads a word from the second table, doubles it and adds 100 to store in one global, then reads a word from the first table and if negative adds 360 before storing in another global.
- `read_scroll_values_from_second_table`: Identical logic to the previous routine but uses a different pair of global indices and writes results to different destination globals.
- `advance_grid_indices_and_compute_values`: Advances two global byte-offset indices by 2 each, wrapping the first at 200 and the second at 100.
- `advance_scene_and_copy_bitmaps`: Checks whether a global scene counter exceeds 20, resetting it to zero if so; otherwise loads a pointer and ten word values from a table indexed by the counter, advances the counter by 4, calls four sub-routines, then performs three lookups storing results into consecutive globals.
- `render_first_scene_runtime_variant`: Identical in logic to R4 but uses runtime-segment-relative addresses for all seven data-table pointers, the structure count, and the projection-coefficient source.
- `render_second_scene_runtime_variant`: Identical in logic to R5 but uses runtime-segment-relative addresses for all seven data-table pointers, the structure count, and the projection-coefficient source.
- `render_third_scene_runtime_variant`: Identical in logic to R6 but uses runtime-segment-relative addresses for all seven data-table pointers, the structure count, and the projection-coefficient source.
- `frag_clr_move_subq_lsl_movea_jmp`: Short code fragment that clears d5, then copies the memory at a0 (advancing a0) to d5, then subtracts 1 from d5, then shifts d5 left by 2, then copies an indexed entry from a3 to a4, then jumps to the address in a4.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (cmpa.w) and then falls through into the code that follows, with no return of its own.
- `compute_blitter_bounds_and_program`: Compares coordinate pairs in d3/d1 and d2/d0 to determine which orientation yields the smaller span, swapping registers and setting bits in d4 as flags.
- `program_blitter_for_bitplane_copy`: Compares d3 against d1 and d2 against d0 to decide whether to skip; if both pairs differ, calls another routine that returns control values in upper and lower registers.
- `transform_coordinates_with_matrix`: Loops over d0 iterations, applying a 2D affine transform to pairs of 16-bit source coordinates pointed to by a6 using two sets of matrix coefficients from tables in a0 and a1.
- `lookup_value_from_table`: Loads the address of a lookup table at chip-memory offset a fixed address into a1, doubles the input value in d0, and compares it against 540.
- `project_points_with_perspective_division`: Loops over a count read from the structure in a4 minus one, performing perspective projection on pairs of 16-bit coordinates from three source tables.
- `frag_btst_bne_move_addq_rts`: Short code fragment that tests bit 14 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then adds 2 to d0, then copies d0 to a fixed memory address, then copies 6 to a fixed memory address, then copies 256 to a fixed memory address, then copies 0 to a fixed memory address, then copies 4817 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `toggle_disk_motor_and_install_vblank`: Toggles bit 1 of CIAA_PRA (disk motor side), calls a routine that saves registers, manages audio channel state, and reads CIAB interrupt control, then disables interrupts via DMACON.
- `frag_move_bchg_rts`: Short code fragment that copies 16384 to a fixed memory address, then copies 8192 to a fixed memory address, then copies a location in the code to a fixed memory address, then copies 15 to a fixed memory address, then copies 1 to a fixed memory address, then copies 49152 to a fixed memory address, then flips bit 1 of a fixed memory address, then returns.
- `handle_interrupt_and_mute_audio`: Saves all data and address registers, calls another routine to manage audio channel state, reads the CIAB interrupt control register into d0, writes 8192 to the INTREQ register to acknowledge the interrupt, restores registers, and returns from exception.
- `initialize_four_data_structures`: Saves registers a0 through a3 on the stack, then makes four consecutive calls to initialize_object_from_template, each time loading the address of a different source template table into a0 before the call.
- `initialize_object_from_template`: Clears multiple byte fields at offsets 48 through 61, word fields at offsets 40, 42, and 44, and long fields at offsets 20, 24, and 28 of the structure in a0, then sets byte offset 58 to 1.
- `process_sprite_channel_commands`: Processes a command stream for a sprite channel structure pointed to by a0, handling opcode bytes 128 through 132 to load graphics data into chip memory via DMACON writes, set animation frame pointers, configure collision masks, and reset state.
- `initialize_timer_and_interrupts`: Calls another routine, disables DMA by writing 16384 to DMACON, clears CIAB CRA, sets timer low byte to 80 and high byte to 49, acknowledges pending interrupts by writing 129 to CIAB ICR, sets CIAB CRA to 17 for timer-driven mode, stores a code address into a global variable, enables custom interrupts with 49152 in INTENA, and enables DMA channels with 32783 in DMACON.
- `frag_move_rts`: Short code fragment that copies 16384 to a fixed memory address, then copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 49152 to a fixed memory address, then copies 15 to a fixed memory address, then returns.
- `frag_move_lea_tst_bne_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_lea_eori_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then exclusive-ors 1 into the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `toggle_channel_active_flag`: Selects one of four channel entries from a pointer table using the low two bits of d0, then toggles the active flag at offset 61.
- `initialize_channel_from_template`: Checks a global gate byte at offset 5 of a control structure; if zero, selects one of four channel entries from a pointer table using bits 4-5 of d0 and verifies its active flag at offset 61 is clear.
- `enqueue_input_event_code`: Clears the byte at offset 2 of a control structure, then if the byte at offset 3 is nonzero copies it to offset 1 and clears offset 3.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d0, then copies 8192 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `manage_audio_channel_state`: Checks a global flag word and clears all four audio channel volume registers at offsets 160, 176, 192, and 208 of the custom chip when set, then manages a multi-phase state machine using byte fields in a local structure to control playback transitions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `read_dmaconr_intreqr_snapshot`: Loads the base of the custom chip register set into a6, then reads three 16-bit registers from offsets 2, 28 and 30 (DMACONR, INTENAR, INTREQR) and stores them sequentially into a buffer pointed to by a0.
- `initialize_display_tables`: Computes a base address by adding an offset to the program counter, stores it as a pointer in a global variable, then writes that address plus successive increments of 11760 into a series of word-sized fields at offsets within a table.
- `parse_body_chunk_and_init`: Walks a linked chunk list by following relative offsets until it finds a chunk tagged with the four-character identifier 'BODY', then extracts width, height, and stride fields from that chunk to compute pixel buffer dimensions and total size.
- `init_sprite_pointers_and_main_loop`: Builds an array of six pointers into a data block by repeatedly adding a stride value from a global variable, then iterates over entries in that array calling a subroutine on each pointer and storing the result back.
- `copy_run_length_encoded_data`: Decodes a run-length encoded byte stream from a source buffer into a destination buffer, using a word counter in a global variable as the total output length.
- `reset_state_on_negative_flags`: Tests five consecutive global bytes at offsets 240 through 244; when any is negative it writes a sentinel byte (74 or 96) to specific offsets in the structure pointed to by a6 and updates related word fields.
- `frag_subq_cmpi_bne_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then compares a fixed memory address with 153, then branches if the last result was not zero, then copies 10 to a fixed memory address, then returns.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then copies 32 to a fixed memory address, then returns.
- `copy_data_blocks_to_layout`: Copies 16-bit words from two source tables in the data area forward into destination blocks using dbra loops of 88 and 38 iterations, preserving the first word.
- `track_mouse_scroll_position`: Reads JOY0DAT for mouse movement and compares the delta against a stored byte at offset 74; if the absolute difference is outside the range -15 to +240 it returns.
- `blit_sprites_via_blitter`: Compares two global bytes and branches accordingly, adjusting a global offset by 42 in either direction to select source and destination pointers for blitting.
- `update_mouse_scroll_position`: Sets two global flags (a byte to 1 and a word to 4), then looks up a long entry from a table indexed by a global state byte and stores it into a pointer field.
- `configure_blitter_operations_2`: Reads a global index byte and if nonzero, looks up an offset from a table at twice the index, adds it to a base pointer for one operand and combines three other global offsets for a second operand.
- `process_animation_frame_state`: Reads a byte at offset 70 of a global data structure and compares it to 7; if equal, decrements a word at offset 176 and calls another routine.
- `blit_animation_frame_sprites_2`: Computes a pixel offset from two global byte values, looks up a word from a table indexed by that offset and stores it as a blitter base address.
- `blit_animation_frame_sprites`: Computes a pixel offset from two global byte values, then calls configure_blitter_operations twice to blit two sprite layers onto the bitmap using control words 513 with size constants 2544 and 35834.
- `configure_blitter_operations`: Loops four times, calling another routine each iteration to wait for the blitter, then writes BLTCON0 from d2, BLTCON1 as zero, both first-word masks as 65535, sets A-path and C-path pointers from a1 and a3 with modulo 40, D-path pointer from a2 with modulo 40, and BLTSIZE from d1.
- `setup_blitter_dma_transfer`: Loops four times, calling another routine to wait for the blitter, then writes BLTCON0 from d1, BLTCON1 from d4, both first-word masks as 65535, A-path pointer from a1 with modulo from d3, D-path pointer from a2 with modulo from d3, and BLTSIZE from d2.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `initialize_sprite_layout_and_mute`: Stores a pointer to a data block at offset 4906, then scans 127 bytes starting at offset 952 from that block looking for the first value exceeding a running maximum.
- `mute_all_audio_channels`: The routine sets the volume registers for all four audio channels to zero, effectively silencing the sound hardware.
- `frag_lea_sf_bsr_move_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then calls another routine, then copies 15 to a fixed memory address, then returns.
- `advance_scroll_sequence_position`: Checks a gate flag in a global variable and exits if clear, otherwise increments a byte counter and compares it against a limit; when the limit is reached the counter resets to zero.
- `update_audio_channels_scroll_sprites`: Calls process_scroll_command_entry for four hardware registers starting at a fixed address using command structures from a table, then computes an audio period value from a byte index into a lookup table and writes it to AUD3PER, before calling dispatch_scroll_command_nibble for the same four registers.
- `process_scroll_command_entry`: Processes a scroll command structure in a6 by looking up its type in a table, copying sprite or display parameters (position, size, flags) into the structure fields, then dispatching to sub-handlers based on command nibbles 3, 5, 9, 11 and 13.
- `dispatch_scroll_command_nibble`: Calls another routine, then reads the low nibble of the command-type word at offset 2 of the structure in a6 and branches to one of several handlers (nibbles 0 through 7, A, and E).
- `process_scroll_command_nibble`: Processes a scroll command by reading a direction nibble from offset 3 of the structure in a6, adjusting a 12-bit scroll position at offset 16 of that structure by adding or subtracting the masked value, clamping it between two bounds (113 and 856), and writing the result to offset 6 of the structure in a5.
- `lookup_scroll_table_entry`: Reads a 12-bit position from offset 0 of the structure in a6, multiplies the byte at offset 18 by 74 to index into a table at a global address, then loops through up to 37 word entries comparing each against the position.
- `update_scroll_position_and_lookup`: Reads a 16-bit value at offset 24 of the structure in a6 and returns if it is zero.
- `handle_input_and_scroll_state`: A large dispatch routine that reads byte fields from a structure in a6 at offsets 27, 30, 26, 16, 3, 28, 29, and 19 to compute scroll deltas using a lookup table and multiply operations.
- `dispatch_command_nibble_handlers`: Calls another routine, then reads the low nibble of the command-type byte at offset 2 of the structure in a6 and branches to one of six handlers for values 9 through 15; if none match it returns.
- `dispatch_input_command_handler`: A large dispatch routine that reads the low nibble of the byte at offset 3 of the structure in a6 and branches to one of many handlers.
- `update_position_limit`: Checks a byte at offset 31 of a structure, increments a value at offset 35 if a bit is set, and compares a calculated limit against a value to potentially update pointers in a structure and a global variable.

### Clik Clak.adf:CLIK_TRAINER#unpacked

- `save_custom_registers_and_enable`: Loads the Custom chip base address into a6 and a data buffer from a PC-relative offset into a0.
- `initialize_graphics_and_load_resources`: Computes a base address via PC-relative offset and stores it along with stride-derived word offsets into a global table.
- `parse_body_chunk_and_init_2`: Locates a chunk tagged with a four-character identifier by walking chained offsets, reads width, height, and pixel-data fields from it, computes derived row-stride and total-size values into global variables, then processes sub-chunks in a loop before configuring custom chip registers including copper-list pointer, DMA control, interrupt masks, and joystick data.
- `initialize_game_data_and_cop`: Builds two parallel tables of five pointers into a data block using a stride from a global variable, then iterates over entries in a source region calling a run-length decoding subroutine on each pointer and storing the result back.
- `copy_run_length_encoded_data_2`: Performs the same run-length decoding as R1 but on a separate copy of the game data: it reads a word counter from a global variable at a different offset, decodes bytes from one source pointer into another destination, and treats negative source bytes as repeat counts with a following fill byte.
- `patch_chip_registers_from_flags`: Tests five global flag bytes and, when each is negative, writes a fixed value to a specific offset in the structure pointed to by a6.
- `frag_subq_cmpi_bne_move_rts_2`: Short code fragment that subtracts 1 from a fixed memory address, then compares a fixed memory address with 153, then branches if the last result was not zero, then copies 10 to a fixed memory address, then returns.
- `frag_move_andi_beq_rts_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then copies 32 to a fixed memory address, then returns.
- `copy_data_blocks_to_destinations`: Copies word-sized data from multiple source tables into destination buffers in a structured pattern using four separate loops.
- `process_mouse_scroll_input`: Reads the JOY0DAT register for mouse movement and compares it against a stored previous value.
- `blit_four_tile_strip`: Compares two global bytes and branches if equal; otherwise adjusts a pointer offset by 42, then calls a blitter setup routine four times in a loop to copy tile strips from source bitmaps into a destination bitmap.
- `update_mouse_scroll_position_2`: Reads the mouse movement byte from JOY0DAT and adjusts a global scroll position accordingly, clamping it within bounds of -21 to +20 relative to the current value.
- `update_blitter_parameters`: Loops over a table indexed by a global counter, computing source and destination pointers from offsets stored in globals.
- `process_game_state_transitions`: Reads a global byte as a state index and dispatches on it: when the value is 7, decrements a long word at a global address and calls another routine; otherwise, if the value is not 10, checks a signed byte in a table indexed by (state minus 1) for negativity before calling a sprite-related routine with a direction byte from a second table.
- `compute_scroll_offset_and_draw_sprites`: Computes a vertical scroll offset by subtracting two global byte values, uses it as an index into a word table to look up a pixel offset stored in a global variable, then conditionally calls a sprite blit routine three times with different destination offsets within a graphics structure.
- `render_sprite_pair_with_blitter`: Computes a vertical offset from two global byte values, looks up a word from a table indexed by that offset, then resolves two sprite entries through an index table and a base pointer to compute source addresses.
- `configure_blitter_operations_with_fixed`: Loops four times, each iteration calling another routine then writing fixed values to blitter hardware registers: BLTCON0 from d2, BLTCON1 as zero, both first-word masks as 65535, and pointer registers for channels A, C, and D from a1, a3, and a2 respectively with modulo 40.
- `setup_blitter_dma_with_variable_params`: Loops four times, each iteration calling another routine then writing blitter registers with values supplied in data registers: BLTCON0 from d1, BLTCON1 from d4, both first-word masks as 65535, BLTAPTH from a1, BLTDPTH from a2, modulo values from d3 for both A and D channels, and BLTSIZE from d2.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `initialize_wall_data_and_mute_audio`: Scans a table of 127 bytes to find the first entry greater than zero, then computes an offset into a data area using that index multiplied by 1024 plus a base.
- `mute_all_audio_channels_2`: The routine sets the volume registers for all four audio channels to zero, effectively silencing the sound hardware.
- `frag_lea_sf_bsr_move_rts_2`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then calls another routine, then copies 15 to a fixed memory address, then returns.
- `advance_train_sequence_position`: Checks an enable byte in a global variable and exits if zero, otherwise increments a counter compared against a threshold; on reaching the threshold it resets the counter to zero and calls an audio-update subroutine (which writes DMA control with bit 15 set and four audio channel length/position registers) or a second path based on another flag.
- `update_train_audio_channels`: Updates four audio channels by reading command nibbles from entity structures at hardware addresses starting at a fixed address, computing period values from a table of 36-byte entries indexed by a global counter, and writing the results to AUD0LCH through AUD3LCH; also calls a train entity initialization routine for each channel before processing audio.
- `process_and_dispatch_train_entity`: Initializes an entity structure in a6 by looking up its type and direction in tables, then dispatches command nibbles to subroutines for movement or state changes.
- `dispatch_train_command_nibbles_2`: Calls another routine, then reads the low nibble of the 16-bit word at offset 2 of the structure in a6 as a command selector, branching to one of several handlers (values 0 through 7, 10, and 14).
- `process_train_command_nibbles`: Reads a command selector from offset 2 of the structure in a6, then branches on a direction flag at a global variable (divided by 3) to extract either the high or low nibble of byte 3 of that structure.
- `find_next_boundary_position`: Searches a word table of up to 37 entries (indexed by a byte at offset 18 of the structure in a6 multiplied by 74) for the first entry greater than the masked 12-bit value at offset 0 of that structure, falling back to the last entry if none is found and optionally stepping back one entry when bit 3 of the same byte is set.
- `update_scroll_position_and_sprite`: Updates a 16-bit scroll position at offset 16 of the structure in a6 by adding or subtracting the byte at offset 23 (direction determined by the sign byte at offset 22), clamping it against the value at offset 24 and clearing that pending value.
- `handle_input_and_scroll_state_2`: A large dispatch routine reading byte fields from a structure in a6 at offsets 27, 30, 26, 16, 3, 28, 29, and 19 to compute scroll deltas using a lookup table and multiply.
- `dispatch_train_command_nibbles`: Calls another routine, then reads the low nibble of byte offset 2 of the structure in a6 as a command selector, branching to handlers for values 9 through 15; each handler further dispatches on the high and low nibbles of byte offset 3 to perform actions such as setting CIAA_PRA bit 1, updating half-byte fields at offsets 30 and 31, adjusting scroll positions, or writing speed and direction values into the structure.
- `dispatch_train_event_handlers`: Dispatches on the low nibble of byte offset 3 in the structure pointed to by a6, branching through many handler paths: one stores the nibble directly to offset 18 and returns; others guard on a global flag at offset 2ADD before reading offsets 30, 31, 33, 34 or incrementing a counter at offset 2AE3.
- `update_position_limit_2`: Checks a byte at offset 31 of a structure, increments a value at offset 35 if a bit is set, and compares a calculated limit against a value to potentially update pointers in a structure and a global variable.

### Clik Clak.adf:CLIK#unpacked

- `initialize_game_startup_sequence`: Initializes four indexed entries via repeated calls with indices 0 through 3, opens a library by name, forbids tasks, allocates buffers and builds copper lists, loads level data into screen buffers, then enters an infinite loop that resets global counters and indices to zero, sets three values to 5, and jumps back to the main game loop.
- `run_level_cycle_loop`: Loops through up to 12 entries by incrementing a global index at offset 588, loading the next target value from a word table at offset 1912A into offset 58A, and repeating until the current counter at offset 586 matches that target.
- `initialize_level_and_poll_input`: Initializes level data by copying configuration words into a structure, loading map pointers based on global indices, resetting scroll offsets and timers, and initializing audio channels.
- `frag_subq_clr_move_bra`: Short code fragment that subtracts 1 from a fixed memory address, then clears a fixed memory address (3 times in a row), then copies 5 to a fixed memory address (3 times in a row), then jumps to another point in the code.
- `filter_and_store_event_records`: Reads longwords from the buffer in a0 until it finds the sentinel value -2.
- `frag_lea_tst_blt_movea_move_bra`: Short code fragment that loads the address of a fixed memory address into a1, then tests the memory at a1, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to a0, then copies the memory at a1 (advancing a1) to the memory at a0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_lea_lsl_move_rts`: Short code fragment that copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then shifts d0 left by 1, then copies an indexed entry from a1 to the memory at an offset from a0 (2 times in a row), then returns.
- `copy_word_table_and_lookup_entry`: Copies 16 consecutive words from the buffer pointed to by a global pointer into a fixed destination table.
- `fill_interleaved_word_pairs_from_table`: Writes interleaved pairs of words into two separate destination buffers pointed to by global pointers.
- `frag_tst_beq_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_move_andi_bne_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then branches if the last result was not zero, then returns.
- `frag_move_cmpi_bne_btst_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 0, then branches if the last result was not zero, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_movem_movea_adda_bsr_rts`: Short code fragment that saves registers on the stack, then copies a1 to a0, then adds d0 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `decode_compressed_byte_stream`: Reads packed data from a bit stream using two helper routines that refill a bit buffer and extract variable-length codes.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `load_map_data_file`: Constructs a filename from two global byte values offset by decimal 97 and 48 respectively, opens the file via dos.Open with mode 1005, reads it in two chunks of 3206 and 1280 bytes into two separate buffers, then closes the file.
- `load_panel_bitmaps`: Opens a bitmap file via dos.Open with mode 1005, reads 1848 bytes into a global buffer pointer, closes the file, and calls another routine to process the loaded data at that buffer.
- `load_clock_bird_bitmaps`: Sequentially opens three bitmap files via dos.Open with mode 1005, reading 6176 bytes at offset 0, 3072 bytes at offset 6176, and 6144 bytes at offset 9248 into a single global buffer pointer, closing each file after reading.
- `load_handle_siren_bitmaps`: Opens four bitmap files via dos.Open with mode 1005, reading 3284 bytes at offset 0 and calling another routine to process it, then 1024 bytes at offset 15392, 3584 bytes at offset 16416 into the same buffer, and finally 4608 bytes into a separate global buffer pointer.
- `load_indexed_level_data`: Uses a global index shifted left by 2 to look up a filename from one table and a size from another, opens the file via dos.Open with mode 1005, reads that many bytes into a global buffer, closes the file, and calls another routine to process the data.
- `load_preservation_data`: Opens a data file via dos.Open with mode 1005, reads it in two chunks of 3206 and 1280 bytes into two separate global buffers, then closes the file.
- `load_logo_bitmaps`: Opens a bitmap file via dos.Open with mode 1005, reads 2460 bytes into a global buffer pointer, closes the file, and calls another routine to process the loaded data at that buffer.
- `open_read_and_process_file`: Reads a filename pointer from a table indexed by a global counter, calls dos.Open with mode 1005 to open it, then reads up to 41000 bytes into a buffer via dos.Read and closes the file with dos.Close.
- `frag_moveq_move_divu_swap_ext_lsl_addi`: Short code fragment that loads 0 into d1, then copies a fixed memory address to d1, then divides d1 by 3 (unsigned), then swaps the halves of d1, then sign-extends d1, then shifts d1 left by 3, then adds 3864 to d1, then copies d1 to a2.
- `load_file_into_buffer`: Opens the file whose path is pointed to by the first field of the parameter structure in a2 with read access (mode 1005), reads up to 65000 bytes into a global buffer, and closes the file handle stored in a global variable.
- `load_large_data_block`: Opens a file whose name is passed in register d1 via dos.Open with mode 1005, reads 36694 bytes into a global buffer, then closes the file without any post-processing call.
- `load_indexed_data_with_pointer`: Uses a global index shifted left by 2 to look up a filename from one table and a size from another, stores a pointer from a third table into a global variable, opens the file via dos.Open with mode 1005, reads that many bytes into a global buffer, closes the file, and calls another routine to process the data.
- `load_loader_bitmaps`: Opens a bitmap file via dos.Open with mode 1005, reads 20876 bytes into a global buffer pointer, closes the file, and calls another routine to process the loaded data at that buffer.
- `allocate_buffers_build_copper_lists`: Allocates five memory blocks via AllocMem, initializes global pointers to chip and copper memory regions, writes hardcoded copper list instructions including display fetch parameters and color values into the allocated copper buffer, then opens graphics.library and sets the copper pointer in the system structure.
- `fill_display_word_list`: Loops a number of times given by d0, writing four words per iteration into the buffer at a1: an accumulated value from d3 shifted left by 8 plus 1, the constant -256, the constant 384, and a running total from d1.
- `frag_move_btst_beq_movea_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 3 of d0, then branches if the last result was zero, then copies a fixed memory address to a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then returns.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then returns.
- `update_sprite_position_and_swap_list`: Calls a blit routine, then computes a destination offset from the constant 319 by extracting nibbles and doubling, storing it into a global word at offset 6154.
- `blit_four_screen_strips`: Configures the blitter for a full-width copy with both A and D modulo set to 42, then loops four times copying from a source pointer derived from a global base plus offset 38 to a destination offset 4 bytes ahead.
- `count_active_entries_in_grid`: Clears a global word, computes two pointers into separate tables by multiplying the input in d0 by 36 and storing them as globals, then calls two subroutines.
- `initialize_audio_channels_and_start_dma`: Loops twice over a channel table starting at a global address, setting the word at offset 14 to 32767 and clearing the word at offset 8 in each 16-byte entry.
- `render_frame_with_blitter`: Updates camera scroll offsets, computes parallax positions for three layers from a global scroll value, then performs multiple blit passes to compose the visible screen from bitmap sources and tile-map data using custom modulo and mask settings.
- `frag_movea_move_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `blit_screen_with_descriptor`: First blits four strips from a fixed chip-memory source to a destination derived from a global base plus offset 440.
- `blit_indexed_screen_pair`: Configures the blitter for a full-width copy with A modulo 28 and D modulo 36, then loops four times.
- `blit_two_screen_tile_rows`: Loads a base pointer from a global, adds offset 838, divides an input value in d0 by 1000, and calls a blitter setup routine with the quotient as a parameter.
- `frag_moveq_move_movea_adda`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then copies a fixed memory address to a0, then adds 808 to a0, then copies 0 to d4.
- `blit_tiled_screen_grid`: Configures the blitter with A modulo 18 and D modulo 38, then runs a nested loop: the outer loop iterates d4 times and the inner loop four times.
- `frag_movea_adda_move_lsr_bra`: Short code fragment that copies a fixed memory address to a0, then adds 1876 to a0, then copies a fixed memory address to d0, then shifts d0 right by 1, then jumps to another point in the code.
- `copy_three_table_entries_by_index`: Loads a base pointer from a global at offset 16664, adds offset 1857, reads a 16-bit index from the global at offset 16680, and calls a copy routine.
- `copy_two_table_entries`: Divides d0 by 10 to get a quotient and remainder, then calls another routine twice: first with a source pointer from a table indexed by the quotient, copying to the address in a0, then with a source indexed by the remainder, copying to a0 plus 1.
- `frag_moveq_move_adda_dbra_rts`: Short code fragment that loads 3 into d3, then loads 7 into d2, then copies the memory at a1 to the memory at a0, then adds 40 to a0, then adds 10 to a1, then loops back while counting down d2, then adds 1920 to a0, then loops back while counting down d3, then returns.
- `save_and_set_interrupt_enable`: Stores the current value of the interrupt enable register into a global variable, then writes a new interrupt vector and a control word with bit 15 set to the interrupt enable register, turning interrupts on.
- `restore_saved_interrupt_state`: Writes back the interrupt-control value saved earlier and then writes the enable bits to the interrupt control register again.
- `run_main_game_frame_handler`: Saves all registers, then if a longword at offset 180A is nonzero calls another routine with it, stores the word at offset 180E into offset 2 of the structure pointed to by the pointer at offset 40E0, and clears offset 180A. Calls the frame-tick routine, then if a flag at offset 25D88 is zero calls two more subroutines, followed by two additional subroutine calls.
- `accumulate_and_clamp_pairs`: Loops over two parallel word arrays starting at fixed addresses, adding each word from the second array into the corresponding word of the first.
- `frag_cmpi_ble_move_clr_dbra_rts`: Short code fragment that compares the memory at an offset from a0 with 64, then branches if the comparison was less or equal, then copies 64 to the memory at an offset from a0, then clears the memory at an offset from a1, then loops back while counting down d1, then returns.
- `decode_packed_nibble_triples_2`: Clears a global word at offset a fixed address, then checks a flag at offset a fixed address and branches to another routine if zero.
- `decode_packed_nibble_triples`: Loops while the long at a0 is non-negative, reading a pointer and a 16-bit value from the input stream.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `handle_audio_dma_and_countdown_timer`: Tests a global word at offset a fixed address, then calls an audio start routine with d0 set to 3.
- `advance_frame_tick_counters`: Clears the global word at offset 6E4, increments a counter at offset 1D0A masked to 4 bits, and sets offset 6E4 to 1 when the lower two bits are zero.
- `poll_input_and_manage_scroll_state`: Tests the global word at offset 4136 for zero; if nonzero it adds stored deltas from offsets 4132 and 4134 into position accumulators at offsets 412E and 4130, then decrements the counter.
- `frag_tst_beq_moveq_clr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests d1, then branches if the last result was zero, then loads 0 into d0, then loads 0 into d1, then clears a fixed memory address, then jumps to another point in the code.
- `update_scroll_direction_counter`: Tests d0 for zero and exits if so; otherwise compares the global word at offset 4156 with the one at offset 4158, and if equal recomputes it as the negation of (global word at offset 415A minus 1).
- `decrement_scroll_frame_counter`: Checks if a global word at offset 415A is not equal to -2, then calls another routine with d0 set to 3 and a pointer to a table at offset 1CB70.
- `apply_scroll_offset_over_frames`: Stores the scroll delta values from d0 and d1 into two global words and sets a frame counter to 8, then loops eight times adding those deltas to accumulated position globals while decrementing the counter.
- `check_audio_channel_bounds_and_queue`: Adds 8 to two input coordinates in d0 and d1, then loops once over a single audio channel entry.
- `advance_scroll_offset_and_call_handler`: Reads a global long at offset 16704 and exits if it is negative, if a flag at offset 13486 is nonzero, or if the value is at least an address.
- `process_input_and_update_state`: Reads CIAA_PRA for fire button, computes a grid index from two coordinate globals multiplied by 182, then branches on a game-state variable to handle three cases: spawning an object at a computed position with a timer of 50, clearing bit 7 or bits 3-4 in a table entry and decrementing a counter, or calling subroutines for collision and animation.
- `update_display_page_pointers`: Updates three 8-byte display page descriptors at a global pointer, selecting source bitmap data based on a mode variable and a secondary state flag.
- `build_display_word_table`: Stores the buffer pointer from a1 into a global variable, then writes a sequence of word pairs into the buffer: six entries pairing incrementing indices starting at 288 with two different constant high words, followed by two more entries using a third constant.
- `append_indexed_word_records`: Reads a pointer from a global variable and loops twice, each time reading a 32-bit value from a table at 16-byte strides.
- `write_indexed_word_pairs_to_buffer`: Loops over a counter in d1, advancing a source pointer in a2 by 16 bytes each iteration.
- `set_sprite_dimensions_and_fill_entries`: Stores four word values (38, 38, 48, 32) at offsets 6, 10, 14, and 18 of the structure pointed to by a global pointer.
- `set_sprite_dimensions_and_fill_entries_2`: Stores four word values (40, 40, 56, 32800) at offsets 6, 10, 14, and 18 of the structure pointed to by a global pointer.
- `fill_display_entries_from_pointer`: Loops three times writing pairs of words into the buffer pointed to by a1, starting at offset 224.
- `match_entries_against_table_flags_2`: Computes an offset into a global data structure using two coordinate globals, reads a word from that structure and checks bit 6 and the low 2 bits.
- `frag_moveq_move_btst_beq_tst_bgt_bra`: Short code fragment that loads 1 into d5, then copies the memory at a5 to d4, then tests bit 5 of d4, then branches if the last result was zero, then tests d3, then branches if the last result was zero, then branches if the comparison was greater, then tests bit 4 of d4, then branches if the last result was zero, then jumps to another point in the code.
- `frag_btst_bne_bra`: Short code fragment that tests bit 4 of d4, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_btst_beq_bra`: Short code fragment that copies 1 to d3, then tests bit 4 of d4, then branches if the last result was zero, then copies 65535 to d3, then jumps to another point in the code.
- `match_entries_against_table_flags`: Reads word values from the buffer in a3, using 32767 as an end sentinel.
- `frag_tst_beq_moveq_move_bsr_rts`: Short code fragment that tests d5, then branches if the last result was zero, then loads 0 into d0, then copies a fixed memory address to d0, then calls another routine, then returns.
- `frag_moveq_bsr_rts`: Short code fragment that loads 7 into d0, then calls another routine, then returns.
- `process_sprite_collisions_and_advance`: Checks a display entry for bit 6 set and lower two bits clear, then iterates over a linked list of collision records (offset word plus type word terminated by zero) to test each target address in the range from 17130 to 18586 for matching type and flag bits, setting a collision status variable on match or returning early on conflicting flags.
- `process_sprite_collision_interactions`: Iterates over an 8-by-19 grid of 16-bit sprite entries, checking each entry with bit 6 set and bit 5 clear for collisions against a table of interaction rules indexed by the lower two bits of the entry.
- `scan_display_data_for_collisions`: Clears a global word flag, then iterates over 8 rows of 19 words each in the display buffer pointed to by a global pointer.
- `process_input_and_update_scroll`: Reads a 16-bit status word from a global pointer, checks its lower two bits for activity and bit 3 for direction, then selects a speed value (50, 200, 300, or 500) based on the byte at offset one of that word.
- `clear_flag_bits_in_display_data`: Clears a global word at one location, then iterates over 8 rows of 18 words each in the display buffer starting at offset 2 of a global pointer, masking out bits 4 and 5 (AND with 65487) from every word.
- `apply_direction_flags_to_tile`: Reads pairs of 16-bit values from the list pointed to by a4, using the first as an index into the tile data in a2 and the second as a direction value; when the direction matches the low 2 bits of the tile byte and bit 5 is set, it sets bit 2 of that tile byte.
- `frag_moveq_ori_bra`: Short code fragment that loads 1 into d3, then loads 0 into d6, then merges 4 into the memory at a2, then jumps to another point in the code.
- `count_matching_words_compare`: Iterates over eight groups of nineteen 16-bit words (stride of 74 words between group starts) read through a pointer from a global variable, counting words that have both bit 3 and bit 5 set.
- `update_entity_sprite_frame_2`: Loads an entity pointer into a1, checks a sentinel value at offset 14, and if a global countdown is positive calls a sub-routine then decrements the countdown; when the countdown reaches zero it sets the sentinel at offset 14 to 32767 and clears offset 8.
- `update_entity_sprite_and_direction`: If a global countdown is positive, advances a word index at offset 14 of the entity structure in a1, wraps it to zero on overflow, and uses it to look up a sprite table entry whose value is multiplied by 144 and added to a base address to set a pointer at offset 4; when the countdown reaches zero it sets a direction word at offset 8 to one.
- `update_entity_sprite_animation`: Reads the type word at offset 8 of the entity structure in a1; for type 32 it optionally calls another routine, clears the animation index at offset 14, and converts coordinates by shifting right four bits before calling a map-cell validation routine.
- `update_entity_sprite_frame`: Divides coordinates by 16, calls another routine, then selects a sprite frame from a table using an index at offset 14 and stores the multiplied result at offset 4 of the structure in a1.
- `frag_addi_lea_move_tst_bgt_blt_bra`: Short code fragment that adds 94880 to the memory at an offset from a1, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a1 to d0, then loads the address of an indexed entry from a0 into a0, then tests the memory at an offset from a0, then branches if the comparison was greater, then branches if the comparison was less, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_subq_bra`: Short code fragment that subtracts 1 from the memory at an offset from a1, then jumps to another point in the code.
- `frag_tst_bgt_beq_subq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the comparison was greater, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a1, then jumps to another point in the code.
- `update_sprite_frame_positions`: Loops over an array of 16-byte sprite records, incrementing each frame counter at offset 2, subtracting a value from a lookup table indexed by the field at offset 8 (shifted left by one), and passing the adjusted position along with a stride of 16 to a subroutine.
- `select_sprite_frame_offset`: Reads a word index at offset 14 of the structure in a1, uses it to look up a signed value from a table, resets the index to zero if the value is negative, multiplies the result by 144, and stores the product as a long at offset 4 of the structure.
- `frag_addi_move_bra`: Short code fragment that adds 94880 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then jumps to another point in the code.
- `update_entity_direction_and_movement`: Increments a 16-bit frame counter at offset 2 of the entity record in a1, checks a tile property from a lookup table indexed by position and animation phase, then advances the direction index at offset 10 by 12 with wraparound modulo 24.
- `find_free_direction_slot`: Advances the entity's direction index at offset 10 by 12, wrapping modulo 24, then calls the pseudo-random generator to pick a random starting slot and loops through all 6 slots (stepping by 4) checking a tile lookup table for bit 6; when a free slot is found it stores that slot index into the entity's direction field at offset 10.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `check_entity_type_transition`: Checks boundary conditions on an entity's velocity or direction values (offsets 0 and 2) against thresholds of 112 and 288, comparing them with signed values from a lookup table indexed by a global offset; if all checks pass, it stores the adjusted offset at word offset 10, sets the entity type at offset 8 to 183, clears the animation index at offset 14, and branches to the sprite animation update routine.
- `frag_move_clr_bra`: Short code fragment that copies 32767 to the memory at an offset from a1, then clears the memory at an offset from a1, then jumps to another point in the code.
- `update_sprite_frame_position`: Stores one of two constant values at offset 4 of the sprite record in a1 depending on bit 0 of d7, increments the frame counter at offset 2 by 3, and if non-negative increments the countdown at offset 8 by 2.
- `frag_move_bra`: Short code fragment that copies 100 to the memory at an offset from a1, then copies 65506 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `reset_sprite_frame_and_reinitialize`: Sets the frame counter at offset 2 of the sprite record in a1 to -30, decrements the countdown at offset 8, and when it reaches zero clears offset 14, calls a routine returning a value in d0, stores (result+1)*16 as the new base pointer at offset 0, sets frame counter to -52, clears offset 10, resets offset 8 to -1, then conditionally loads a data table address into offset 4 before branching onward.
- `frag_move_bra_2`: Short code fragment that copies 93440 to the memory at an offset from a1, then jumps to another point in the code.
- `read_joystick_direction_state`: Reads the JOY1DAT register, computes a Gray-code transition mask by shifting and XORing, then tests specific bits to determine directional input.
- `advance_pseudo_random_generator`: Loads a 32-bit global seed, doubles it, XORs with a constant if the high bit was set or result is zero, stores back to the global, then divides the low word by the value in d1 and returns the remainder in the high word of d0.
- `pack_coordinates_into_structure_bytes`: Adds 137 to d0 and 52 to d1, combines with d2, then stores the resulting values as individual bytes at offsets 0, 1, 2, and 3 of the structure pointed to by a0, packing carry bits from additions into specific bit positions of byte 3.
- `pack_coordinates_and_set_flag_word`: Adds 137 to d0 and 52 to d1, combines with d2, stores the resulting bytes at offsets 0 through 3 of the structure in a0 with carry bits packed into byte 3, then copies the longword at offset 0 to offset 72 and sets bit 7 of that copy.
- `wait_for_blitter_3`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 303 to d0, then copies 64 to the memory at a0 (advancing a0), then loops back while counting down d0, then copies 106 to a fixed memory address, then returns.
- `initialize_two_entry_structures`: Loops twice, each iteration copying a longword from a source table to offset 4 of a destination structure, writing 32767 at offset 14, storing an incrementing counter (starting at 50, step 50) at offset 8, and writing -30 at offset 2, advancing the destination pointer by 16 bytes each pass.
- `validate_and_activate_map_cell`: Doubles the row index in d0, loads a base pointer from a global table, and computes an offset using column index times 182 plus the doubled row.
- `finalize_list_entry_and_accumulate_delta`: Reads a global pointer to a word, sets bit 7 of its low byte and writes it back, stores -1 to another global, clears the pointer global, then if bit 5 was set computes the difference between two globals and adds that difference to a third accumulator global.
- `validate_and_store_map_cell`: Doubles the column in d0, multiplies the row in d1 by 182 and adds the column to index into a table via a5, then reads the word at that offset.
- `blit_visible_map_region_with_bltcon`: Reads row and column coordinates from globals, clears bit 6 of the current map entry, then configures BLTCON0 to 2544 with full-word masking and calls a blit subroutine four times at computed source offsets.
- `blit_four_rows_from_source_map`: Reads a signed offset from a table indexed by d2, skips if negative, otherwise loads a base address from a global, computes a chip-memory source pointer, then loops four times writing BLTAPTH, BLTDPTH, and BLTSIZE registers to copy 1025 words per row with source stride 10240 and destination stride 5760, calling another routine to wait for blitter completion.
- `blit_full_screen_region_in_loops`: Configures BLTCON0 to 2544 with full-word masking, then runs a triple-nested loop (8 outer iterations by 19 inner by 3 innermost) that sets BLTAPTH from a table entry plus offset, BLTDPTH to the destination in a0, and BLTSIZE to 1025, calling a blit helper each time.
- `blit_four_rows_from_dual_sources`: Reads a global base address, sets BLTAPTH to it and BLTBPTH to base plus 128, sets both BLTCPTH and BLTDPTH to the destination in a0, writes BLTSIZE as 514 words, then loops four times advancing source pointers by 32 bytes and destination by 5760 bytes, calling another routine to wait for blitter completion each iteration.
- `fill_display_buffer_from_pattern_table`: Loops four times over a global pattern table at offset 3 plus an outer counter, reading one byte per entry and writing it 37 times consecutively into a destination buffer pointed to by a global plus an offset in d5.
- `scatter_pattern_bytes_to_display_buffer`: Loads a global pattern table pointer into a4, optionally calls another routine if d0 exceeds 30, adjusts the source pointer based on whether d0 is between 15 and 30, then computes four destination pointers spaced 2240 apart from a global base plus offset 81 plus d0.
- `or_combine_four_bitmaps`: Combines four source bitmaps into a destination by OR-ing four longwords per iteration across three separate loops.
- `build_animation_entry_table`: Iterates over a 9-by-20 grid of word entries read from a global data pointer, and for each negative entry stores an incrementing offset, a computed source address derived from the negated value, and clears two adjacent words in a 12-byte output record.
- `blit_animation_frames_via_blitter`: Configures the blitter for full-word masking and OR mode, then walks a linked list of animation entries, decrementing a countdown per entry.
- `initialize_and_load_screen_data`: Copies a global chip-memory address to two other globals with an offset of 11520 bytes added to the second, then clears 5760 longwords at that base address in a loop.
- `blit_sprite_with_mode_select`: Configures the blitter for full-word masking and OR mode, then checks a global flag to choose between two sets of blitter modulo values, source table pointers, line increments, and control words.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (bclr.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori`: Short code fragment that merges 0 into d0, then merges 10 into d0, then merges 20 into d0, then merges 30 into d0, then merges 128 into d0, then merges 138 into d0, then merges 148 into d0, then merges 158 into d0.
- `run_title_screen_sequence`: Swaps two global pointers, stores a pointer to a data block and sets a countdown counter to 20, then calls several initialization routines.
- `run_main_game_loop`: Initializes display buffers, loads level layout data, then enters a loop reading joystick left/right from JOY1DAT to cycle through five menu or selection entries via a wrapping index.
- `update_scroll_position_and_wrap`: Adds a velocity word to a position accumulator, then checks whether the result falls within a range bounded by 148 and 188; if so it reverses the velocity and sets a direction flag.
- `frag_move_moveq_jsr_rts`: Short code fragment that copies 1 to a fixed memory address, then loads 0 into d0, then calls another routine, then returns.
- `initialize_level_layout_data`: Clears a global word, calls a grid-counting routine with index 1, sets several global words to specific values (1, 0, 0, 8, and 7), then loads two text pointers from a table into registers d0 and d1 along with a source address in a1 and a destination buffer in a0, and calls a text-rendering routine before returning.
- `process_keypad_digit_entry`: Reads the CIAA serial data register for keypad input, converts scancode values into decimal digits stored in a packed base-10 global variable, then performs a bitwise boolean operation across four 40-byte-wide bitmaps separated by 5760 bytes each.
- `read_joystick_and_cycle_char`: Reads the joystick port data register, detects direction changes via bit comparison, and on a rightward transition increments a character code stored through a global pointer, wrapping from 'Z' back to 'A'. On a leftward transition it decrements the character with the same wrap-around.
- `insert_high_score_entry`: Scans an 8-entry table of 8-byte records for a slot whose score field is less than or equal to a global score value, shifting subsequent entries down by one record and inserting the new score with three space characters as initials.
- `render_high_score_list`: Clears a global word, calls a grid-counting routine, then renders a header line from a table.
- `display_copyright_screen`: Clears a global word, calls a grid-counting routine, then loads two text pointers from a table and renders them at two positions by calling a text-rendering routine with different coordinate globals.
- `update_parallax_background_layers`: Clears a global word, writes initial color values to four chip-memory slots, calls a grid-counting routine, then reads the VHPOSR register to compute a scroll value stored in a global variable.
- `verify_nibble_checksum_match`: Loads a 32-bit value from a global variable and compares each of its four nibbles against the low two bits of corresponding words at offsets 0, 8, 16, and 24 of a structure pointed to by a0.
- `process_joystick_directional_input`: Reads JOY1DAT and compares it with a stored previous value, returning early if unchanged.
- `frag_movem_addq_move_jsr_rts`: Short code fragment that saves registers on the stack, then adds 1 to d1, then copies a fixed memory address to d2, then calls another routine, then restores saved registers from the stack, then copies a fixed memory address to d2, then calls another routine, then returns.
- `frag_clr_moveq_cmp_bne_bsr_addq_rts`: Short code fragment that clears d1, then loads 1 into d0, then compares d1 with a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then calls another routine, then adds 1 to d1, then compares d1 with 5, then branches if the last result was not zero, then returns.
- `blit_four_bitmapped_rows_to_screen`: Computes a source address from a base pointer in a global variable multiplied by 20 plus an offset and a sub-index scaled by 4, and a destination address from another global base via a lookup table.
- `initialize_level_one_state`: Clears 8000 longs of chip memory to zero, copies a level data block into the screen buffer via a blit helper, computes two ASCII digit characters from a global counter with wraparound at 57, sets two word globals to 11 and 2, calls a setup routine and a sprite blit routine, then busy-waits in two loops polling bit 7 of CIAA_PRA for a fire-button press before storing a pointer into a structure at offset 50.
- `clear_screen_and_load_level`: Clears 8000 longwords starting at a global chip-memory pointer to zero, calls a loading routine, then calls three sub-routines that set up bitmaps and blit data using pointers from global variables.
- `blit_sprite_command_sequences`: Loops from zero to 95 inclusive, each iteration extracting the high nibble of the counter as a command index, calling a setup routine, then jumping through another routine.
- `load_and_initialize_scene_data`: Calls a routine, then opens a file using a path from a global structure pointer via another routine.
- `blit_copper_list_repeatedly`: Configures the blitter with full first-word mask, zero last-word mask, AMOD 2, CMOD 34, DMOD 34, and BLTCON1 0.
- `frag_move_subq_bsr_adda_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then subtracts 1 from d1, then calls another routine, then adds 4 to a0, then loops back while counting down d1, then returns.
- `blit_tiles_with_mask_select`: Reads a word from the address in a0, optionally subtracts 2 when a global flag is zero, and uses it to compute BLTCON0 and a destination pointer from a global base plus offsets scaled by the value.
- `blit_full_screen_buffer`: Calls a loader routine, copies a level data block into the screen buffer via a helper, then configures the blitter with full masks, zero modulo values, BLTCON0 of 2544, and a size word of 51238 to copy the entire chip-memory screen buffer in one operation, waits for completion, and stores a pointer at offset 50 of a global structure.
- `run_game_round_loop`: Clears a large screen buffer, loads sound files from disk, initializes three random slot positions, then enters a main loop polling CIAA_PRA for joystick input and updating slot reel positions with countdown timers.
- `update_timer_and_blit_rows`: Tests a negative word register; if non-negative it decrements it and compares against thresholds 50, 40, 20, and 10, passing a computed value to another routine at each match.
- `frag_addi_andi_cmp_bne_moveq_rts`: Short code fragment that adds 16 to d0, then masks d0 with 65504, then compares d0 with 192, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_addq_cmpi_blt_subi_rts`: Short code fragment that adds 4 to the memory at a4, then compares the memory at a4 with 192, then branches if the comparison was less, then subtracts 192 from the memory at a4, then returns.
- `frag_move_btst_beq_bne_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was zero, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then returns.
- `fill_command_list_with_pattern`: Loops 400 times, each iteration calling a sprite blit helper, incrementing a global counter that wraps from 13 back to -13, then computing a pattern value by taking the absolute value of the counter, shifting and OR-ing it through three stages with shifts of 1, 4, and 4 bits, adding 2, and storing the result as a word into the command list buffer.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was zero, then returns.
- `frag_move_addq_dbra_rts`: Short code fragment that copies 384 to d1, then copies 31 to d0, then copies d1 to the memory at a1 (advancing a1), then adds 2 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_movea_move_addq_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies 384 to d1, then copies 7 to d0, then copies d1 to the memory at a1 (advancing a1), then adds 2 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `delay_then_render_block_sequence`: Executes a busy-wait loop decrementing from an address down to zero.
- `blit_four_rows_from_chip_base`: Sets up a blitter transfer from a source at a global chip-memory pointer plus offset 1454 to a fixed destination at another global pointer plus 32.
- `blit_four_rows_to_indexed_dest`: Configures the blitter with full masks, AMOD 44, DMOD 36, BLTCON0 2544, and a source at a global chip pointer plus offset 4018.
- `blit_sprite_with_audio_trigger`: If the input in d0 equals 5 and a global flag is zero, sets the flag to 1 and calls an audio DMA request routine; otherwise clears the flag.
- `blit_four_rows_wide_to_dest`: Sets up a blitter transfer from a global chip-memory pointer plus offset 1280 to a fixed destination at another global pointer plus 32.
- `blit_four_blocks_to_screen`: Configures the blitter with AMOD 4, DMOD 36, BLTCON0 2544, and a source address from a table indexed by d0 shifted left by 2 plus an offset of 15392.
- `draw_lives_score_and_coins`: Converts three global word values and one more into two-digit ASCII pairs by dividing by 10 and adding the character zero, stores them into label buffers near strings for LIVES and SCORE. Also converts a large score value by dividing by 1000 and extracting individual digits via repeated division by 10 in a loop.
- `draw_grid_and_word_labels`: Loops eight times drawing strings from a table of pointers at incrementing column positions spaced 17 pixels apart.
- `draw_coin_count_display`: Converts a global word value into two ASCII digit characters by dividing by 10 and adding the character zero, storing them into a buffer.
- `blit_four_rows_from_word_table`: Saves a0 and a1 on the stack, then configures the blitter with full masks, AMOD 12, DMOD 38, BLTCON0 2544.
- `blit_four_rows_from_low_offset`: Configures the blitter with full masks, AMOD 8, DMOD 36, BLTCON0 2544, sourcing from a global chip-memory pointer plus offset 22.
- `blit_tiles_from_offset_table`: Configures the blitter for a copy with full word masks, destination modulo 36, and control register 2544, then loops over two rows using an offset table to compute source addresses.
- `draw_string_with_inversion`: Computes a screen position from row and column inputs scaled by 40 pixels per cell, then reads characters from a null-terminated string in a0.
- `blit_string_with_bitmask`: Computes a screen position from row and column inputs scaled by 40 pixels per cell, then reads characters from a null-terminated string in a0.
- `write_copper_list_from_global`: Loops three times writing pairs of 16-bit values to a copper list buffer pointed to by a1.
- `swap_and_write_copper_list`: Swaps two global 32-bit pointers, then loops twice writing pairs of 16-bit values to a copper list buffer.
- `queue_audio_dma_request`: Compares an input pointer in a1 against two global bounds; if it is greater than the current pending pointer and at least the lower bound, it stores the pointer and channel number globally.
- `start_pending_audio_dma`: Checks that a pending audio pointer exists and no other is already active, then copies length, period, and volume fields from the structure into the appropriate AUD0 channel registers scaled by the channel number.
- `frag_movem_movea_moveq_lsl_move_rts_2`: Short code fragment that saves registers on the stack, then copies an address to a2, then loads 1 into d2, then shifts d2 left by d0, then shifts d0 left by 4, then copies an address to an indexed entry from a2, then copies 1 to an indexed entry from a2, then restores saved registers from the stack, then returns.
- `reset_audio_and_find_max_sample`: Initializes three volume globals to 64, clears two other globals, then scans 127 bytes from offset 952 of a data structure to find the maximum byte value.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (3 times in a row), then copies 7 to a fixed memory address, then returns.
- `frag_movem_movea_addq_move_cmp_blt_clr`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then adds 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less, then clears a fixed memory address, then jumps to another point in the code.
- `initialize_audio_channel_descriptors`: Calls a descriptor setup routine four times, each time passing a source data table via a6 and a destination address via a5 (three destinations in chip RAM at consecutive 16-byte offsets, one in another data area), advancing the output pointer by two bytes after each call, then branches to a continuation routine.
- `dispatch_input_by_mode_and_key`: Reads a byte from a global variable, divides it by 3 using signed division, then branches on the quotient: if zero it jumps to one handler path, if two it jumps to another.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `search_table_for_matching_entry`: Doubles the input value in d0 to form a word index, loads a word from offset 16 of a6 into d1, then loops up to 36 times comparing that value against words in a table indexed by a0.
- `frag_move_rts_3`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `configure_audio_dma_channels`: Loads a global pointer into a0, computes offsets at plus 12, plus 952, and plus 1084 for three pointers.
- `process_display_command_entry`: Reads a 4-byte command entry from a table indexed by a counter, extracts a nibble-packed type code from its first two bytes, looks up associated parameters from a pointer table and a word data table, computes display dimensions with clamping against a maximum value, then writes the result into an output structure at a5.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `compare_and_store_clamped_value`: Adds d3 to the long at offset 4 of a6 structure and stores the result at offset 10, then copies a word from a table indexed by d4 into offset 14.
- `frag_move_cmp_blt_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at a4, then branches if the comparison was less, then copies the memory at a4 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_andi_beq_cmp_bne_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at a6 to d0, then masks d0 with 4095, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with 3, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `write_dma_control_and_dispatch_command`: Copies the word at offset 0 of the structure in a6 to offset 16, masks it with 4095, reads the word at offset 20, clears bit 3, and writes the result to DMACON. It clears byte 27, loads a pointer from offset 4 into a5, stores words from offsets 8 and 16 of the structure into a5, ORs the word at offset 20 into a global, then branches to another routine that dispatches on the low nibble of the command byte at offset 2.
- `update_audio_dma_and_pattern`: Delays with two loops of 300 iterations each, then enables DMA via DMACON and writes audio channel lengths from three descriptor tables into the AUD0/AUD1/AUD2 length registers.
- `frag_move_andi_clr_cmp_beq_bge_rts`: Short code fragment that copies the memory at a6 to d2, then masks d2 with 4095, then copies d2 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then compares d2 with d0, then branches if the last result was zero, then branches if the comparison was greater or equal, then copies 1 to the memory at an offset from a6, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `update_timer_with_step_value`: If the byte at offset 3 of the structure in a6 is nonzero, it copies it to offset 23 and clears offset 3.
- `clamp_timer_and_store_result`: Subtracts a word from the value at offset 16 of the structure in a6, then compares it against the word at offset 24; if the result is less than that bound, the word at offset 24 replaces it.
- `compute_phase_offset_value`: Reads a byte at offset 3 of the structure in a6 and stores it at offset 26 if nonzero, then looks up a multiplier from a table indexed by bits 2-6 of the byte at offset 27, multiplies it by the low nibble of offset 26, shifts right by 6, and adds the result (negated when bit 7 of offset 27 is set) to the word at offset 16 of a6.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `dispatch_fragment_mode_handler`: Reads the low nibble of the command byte at offset 2 of the structure in a6 and branches to one of five mode handlers (0 through 4); if the full word masked to twelve bits is zero it copies the 16-bit value at offset 16 of a6 to offset 6 of a5 and returns.
- `adjust_timer_with_nibble_increment_or`: Reads the high nibble of the byte at offset 3 of the structure in a6; if nonzero, adds it to the word at offset 18 and clamps the result to a maximum of 64.
- `frag_move_rts_5`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `decrement_and_compare_timer`: Reads the low nibble of a byte at offset 3 of the structure in a6, subtracts it from a word at offset 18 of that structure, and clears the word if the result is negative.
- `frag_move_rts_6`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `decrement_position_clamp_minimum`: Subtracts a byte parameter from a 16-bit position.
- `increment_position_clamp_maximum`: Adds a byte parameter to a 16-bit position.
- `dispatch_on_low_nibble_command_byte`: Reads the byte at offset 2 of the structure in a6, masks it with 15, and branches to one of five handlers based on whether the result is 14, 13, 11, 12, or 15; otherwise returns.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `frag_not_rts`: Short code fragment that inverts a fixed memory address, then returns.
- `frag_move_subq_not_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then inverts a fixed memory address, then returns.
- `clamp_and_compare_timer`: Clamps the byte at offset 3 of the structure in a6 to a maximum of 64 if it exceeds that value, then compares the byte against a word pointed to by a4.
- `frag_move_rts_7`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `clamp_byte_and_copy`: Clamps a byte at an offset from a pointer to a maximum value and, if the byte is non-zero, copies it to a global variable.

### Clik Clak.adf:INTRO#unpacked

- `initialize_coppper_and_display`: Saves the current DMA and interrupt enable registers into globals, disables all DMA and interrupts by writing 32767 to each, then clears a zero-filled region from chip RAM address a fixed address up to a fixed address.
- `scatter_pointers_by_index_table`: Loops through a byte index table, reading each byte and stopping when it encounters zero.
- `copy_sprite_rows_to_buffer`: Reads command bytes from a table indexed by a global counter; when the byte is 1 it advances the counter twice and adjusts a destination offset by 600.
- `decrement_delay_and_copy_sprites`: Decrements a global word counter and returns immediately if still positive.
- `blit_two_screen_regions`: Waits for the blitter by polling bit 6 of DMACONR in a loop, then sets up two consecutive blits: each uses the same source and destination address pair (two fixed chip memory locations), zero modulo for both A and D paths, a control word from a global variable, BLTCON1 set to 2, and BLTSIZE set to 533.
- `advance_first_index_pair`: Reads a word from the second table indexed by one global offset, doubles it, adds 100, and stores the result to a global variable.
- `advance_second_index_pair`: Identical logic to the first index-pair routine but uses a different set of global offset variables and writes results to different output globals.
- `advance_third_index_pair`: Same structure as the other two index-pair routines but operates on a third pair of global offset variables and writes to yet another set of output globals.
- `load_scene_entry_and_configure_blitter`: Checks if a global index exceeds 20; if so it resets it to zero.
- `render_first_scene_with_blitter`: Loads seven data-table pointers into registers, calls an affine transform routine on the point count from the first structure minus one, copies four words of projection coefficients between global locations, then calls another routine to process the structure.
- `render_second_scene_with_blitter`: Loads seven data-table pointers from different base addresses than the first scene, calls an affine transform on the point count from its structure minus one, copies four projection-coefficient words from a different source range into the same global destinations, then processes the structure.
- `render_third_scene_with_blitter`: Loads seven data-table pointers from a third set of addresses, calls an affine transform on the point count from its structure minus one, copies four projection-coefficient words from yet another source range into the shared global destinations, then processes the structure.
- `dispatch_via_jump_table`: Reads a word from the pointer in a0, subtracts 1, multiplies by 4 to form an index into a jump table addressed through a3, then performs an indirect jump through that table entry.
- `configure_blit_from_rectangle`: Normalizes two rectangles given in registers d0-d3 by swapping coordinates to ensure positive width and height, setting a three-bit flag in d4 for each swap.
- `configure_blit_dma_registers`: Compares input coordinates in d0-d3 and exits early if they match, otherwise calls a blit configuration routine and writes the resulting parameters into the custom chip BLT registers: sets BLTAMOD to the difference of two values, BLTSIZE from a computed word count, BLTCON0 from the returned control word, BLTCPTH and BLTDPTH both to the same source address in d1, and BLTAPTH to d3.
- `transform_2d_coordinates_loop`: Loops d0 times, reading two 16-bit values from the structure pointed to by a6 each iteration.
- `lookup_table_conditional_access`: Doubles the input value in d0 and loads a lookup table base address into a1.
- `scale_and_offset_coordinate_loop`: Loops over a count read from the pointer in a4 minus 1 iterations.
- `wait_blt_idle_set_bitblt`: Polls bit 6 of the DMA control register until it clears, indicating no pending blitter operation.
- `install_ciab_timer_interrupt`: Toggles bit 1 of CIAA PRA, calls another routine via an absolute address, disables DMA and interrupts, configures CIAB timer A with a reload value of 12624 and control register to run as timer with interrupt on compare, saves the old vector at offset 120 into a global variable, installs the CIAB acknowledge handler as the new vector, then re-enables DMA and interrupts.
- `remove_ciab_timer_interrupt_handler`: Disables interrupts, restores the previously saved vector-table entry from offset 120 back into the timer interrupt vector, clears DMA channels, acknowledges any pending CIAB interrupt by writing to its ICR, re-enables interrupts, and toggles bit 1 of CIAA port A.
- `interrupt_handler_ciab_acknowledge`: Saves all registers on the supervisor stack, calls another routine at a fixed address, reads the CIA-A interrupt control register into d0, clears the custom interrupt request bit 13 by writing 8192 to the interrupt request register, restores all registers, and returns from exception with rte.
- `initialize_sprite_object_fields`: Clears multiple byte fields at offsets 48 through 52, 53 through 55, 57, and 59 through 61 of the structure in a0, sets offset 58 to 1, clears word fields at offsets 40, 42, and 44, and clears long fields at offsets 20, 24, and 28.
- `update_intro_animation_state`: Processes intro animation state by copying sprite data through pointers, writing a position word to an output buffer with horizontal clamping against boundary values from a table, decrementing frame counters, and enabling DMA via the DMACON register when starting playback.
- `apply_intro_frame_dma_state`: Clears the byte at offset 59 of the state structure in a0, then if a global flag at offset 4 of a table pointed to by PC-relative address is zero, stores a byte from offset 8 of the command pointer in a1 into offset 58 and copies 6 bytes (a long and two words) from the source block pointed to by that command into the destination in a3.
- `frag_tst_beq_subq_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_clr_tst_beq_subq_bra`: Short code fragment that clears d0, then tests the memory at an offset from a1, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `update_sprite_animation_state_2`: Decrements a frame counter at offset 54 of the structure in a0, then writes a color byte from offset 22 into a bitmap row computed from the pointer chain through a1, advancing or reversing a sub-frame index stored at offsets 22 and 23 based on a doubled width value at offset 10.
- `update_sprite_animation_state`: Updates sprite animation state for two objects: decrements a frame counter at offset 24 of the structure in a1, writes a color byte from offset 22 into a palette buffer indexed by that counter, and toggles two bytes when the counter wraps to zero.
- `frag_add_cmp_bpl_move_tst_bne_bra`: Short code fragment that adds d0 to d2, then compares d1 with d2, then branches if the last result was not negative, then copies d1 to d2, then copies d2 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies d2 to the memory at an offset from a3, then jumps to another point in the code.
- `update_sprite_position_and_frame_2`: Reads a frame index from offset 44 of the sprite structure in a0, looks up a word from a table at offset 20 using that index plus a byte at offset 48 and a base word at offset 32, doubles the result to index a second lookup table, and stores the resulting word back to offset 36.
- `update_sprite_position_and_frame`: Reads a word index from offset 42 of the structure in a0, uses it to look up a byte in a table pointed to by a1 and multiplies it by a factor at offset 12 of that structure, adding the result to a base value at offset 36.
- `frag_lea_add_cmp_bmi_move_bra`: Short code fragment that loads the address of a location in the code into a1, then adds d2 to d3, then compares d3 with the memory at an offset from a1, then branches if the last result was negative, then copies the memory at an offset from a1 to d3, then jumps to another point in the code.
- `frag_cmp_bpl_move_bra`: Short code fragment that compares d1 with d3, then branches if the last result was not negative, then copies d1 to d3, then jumps to another point in the code.
- `frag_move_tst_bne_andi_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then copies d3 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then masks d3 with 63, then copies d3 to the memory at an offset from a3, then returns.
- `parse_sprite_command_stream`: Parses a stream of opcodes from the script pointer in a2, handling command bytes 128 through 132 that configure sprite animation frame data, blitter source pointers, DMA control words, and playback speed within the structure at a0.
- `process_sprite_command_byte`: Checks for opcode 132 at the script pointer in a2; if matched, stores the next byte into offset 51 of the structure in a0 and advances the pointer.
- `handle_sprite_command_byte`: Checks for opcode 132 at the script pointer in a2; if matched, stores the next byte into offset 51 of the structure in a0 and advances the pointer by two bytes.
- `advance_script_frame`: Advances the current frame pointer at offset 12 of the structure in a0 by 12 bytes, copies the word at offset 10 of the new frame into the countdown field at offset 34 and decrements it.
- `load_sprite_frame_from_table`: Reads a byte from the pointer in a2; if nonzero, branches out.
- `init_sprite_frame_and_dma`: Initializes fields of a sprite or blitter structure in a0: stores a computed value at offset 49, clears the word at offset 40, copies a byte from the data pointer in a2 to offset 48, and looks up a word from a table indexed by the sum of the value at offset 32 and that byte, storing it at offset 36.
- `write_dma_control_and_copy_descriptor`: Writes a word from offset 46 of the structure in a0 to the DMACON register, then copies a 6-byte blitter descriptor from the address pointed to by a1 into the buffer in a3 and advances a2 by 2.
- `frag_movem_bsr_move_rte_2`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d0, then copies 8192 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `advance_intro_animation_state`: Manages intro animation state from a control structure at offset 41192, toggling a byte at offset 4 and clearing four word fields in the custom chip area when a global flag is set.
- `frag_move_clr_lea_bra`: Short code fragment that copies 1 to the memory at a0, then copies the memory at an offset from a0 to the memory at an offset from a0, then clears the memory at an offset from a0 (2 times in a row), then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0 (4 times in a row), then jumps to another point in the code.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls update_intro_animation_state, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then jumps to another point in the code.
- `initialize_intro_animation_frame`: If the word at offset 8 of the structure in a0 is nonzero, copies 64 longs from one table to another, sets DMACON to enable DMA channels, selects a frame entry using the low nibble of that word, and initializes four sprite objects from it.
- `initialize_blitter_descriptors_and_clear`: If a word at offset 6 of the structure in a0 is nonzero, copies 64 longs from one table to another using a dbra loop, then for each of four descriptor blocks writes a DMA control word from offset 46 of a source structure to DMACON, copies a 6-byte blitter descriptor through a pointer chain, and stores a byte from offset 57 at offset 8 of the destination.
