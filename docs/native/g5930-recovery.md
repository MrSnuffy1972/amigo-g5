# Game 5930 (beach volley (1989)(ocean)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05930). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (976944 top-level bytes in 109 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 14 of 14 units identical (bytes and relocations), 52 raw-word lines |
| Functions named and described | pass, 371 of 371 named (0 author symbols), 371 of 371 described (94 by rule, 246 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 7014 of 7014 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 88502 bytes, 119 functions |
| Independent decoder cross-check (Ghidra against capstone) | 15866 of 15875 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 78341 |
| code | 83938 |
| data | 786747 |
| padding | 13582 |
| unused | 14336 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Beach Volley (1989)(Ocean)[cr].adf:volley | 2 | 30 | 3 |
| Beach Volley (1989)(Ocean)[cr].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 911 | 30 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 274 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7823 | 163 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2201 | 47 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| Beach Volley (1989)(Ocean)[cr].adf:animation.code (raw code file, load address unknown) | 1 | 1471 | 52 |
| Beach Volley (1989)(Ocean)[cr].adf:final.code (raw code file, load address unknown) | 1 | 307 | 4 |
| Beach Volley (1989)(Ocean)[cr].adf:volley.code (raw code file, load address unknown) | 1 | 1374 | 1 |
| Beach Volley (1989)(Ocean)[cr].adf:score.code (raw code file, load address unknown) | 1 | 364 | 11 |
| Beach Volley (1989)(Ocean)[cr].adf:intro.code (raw code file, load address unknown) | 1 | 1067 | 51 |

## Cases handled

- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:dnv4: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (6296 -> 7970 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:dnv5: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (6632 -> 8002 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:anim4.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10632 -> 24112 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:dnv6: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (6052 -> 7778 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:dnv7: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (7204 -> 7778 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:terrain7.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (14780 -> 66816 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:score.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10792 -> 53112 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music12.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (596 -> 3872 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music8.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (924 -> 9816 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:anim2.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (14388 -> 21312 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:terrain5.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (50460 -> 66816 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music10.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (492 -> 4696 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music7.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (508 -> 4696 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:anim0.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5920 -> 8128 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:terrain3.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (34760 -> 66816 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:carte.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (21288 -> 40000 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music5.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (588 -> 5720 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:introp2.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (49124 -> 67164 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:musicfinal.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1280 -> 7768 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:terrain1.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (22596 -> 66816 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:trophe.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (15124 -> 44688 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:animation2.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (53868 -> 76898 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:Icon&Install.lha: high-entropy data file (7.89 bits/byte), classified as packed data
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music3.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (648 -> 5720 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:anim7.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (9740 -> 22272 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music1.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1372 -> 7768 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:anim5.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (16960 -> 21696 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:terrain8.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (16808 -> 66816 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music13.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (860 -> 4696 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music9.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (468 -> 5720 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:anim3.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (15680 -> 25792 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:terrain6.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (26152 -> 66816 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music11.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (900 -> 3872 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:anim1.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (14212 -> 21712 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:terrain4.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (27152 -> 66816 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music6.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (560 -> 6744 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:terrain2.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (28304 -> 66816 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:final.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1676 -> 16384 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music4.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1200 -> 12888 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:introp1.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (60156 -> 120000 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:animation1.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (37776 -> 76898 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:music2.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1144 -> 6744 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:anim6.cru: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (16016 -> 23408 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:dnv0: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (6708 -> 7906 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:dnv1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (7340 -> 8034 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:dnv2: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (6804 -> 7746 bytes)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:dnv3: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (7368 -> 8034 bytes)
- runtime segment an address: 465 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 230 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 5634 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk03): 658 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:animation.code: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:final.code: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:volley.code: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:score.code: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- beach volley (1989)(ocean)[cr]/Beach Volley (1989)(Ocean)[cr].adf:intro.code: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 8 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate, 3 immediate+address, 1 displacement, 1 immediate+displacement

## Cracktros (kept, not protection)

- Beach Volley (1989)(Ocean)[cr].adf:intro.code (raw code file, load address unknown)

## Copy protection found

- none found

## Functions


### Beach Volley (1989)(Ocean)[cr].adf:volley

- `open_dos_library_jump_to_loaded_code`: Opens dos.library using a filename string at offset 148, stores the returned handle in a global variable at offset 140, then calls a helper routine that attempts to open a file from df0: with access mode 1005 and falls back to a delay loop of 32000 iterations adjusting a background colour register on failure.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `open_file_or_shift_color`: Opens a file using a name passed in d1 with access mode 1005; if the result is zero, loops 32000 times adding 256 to the background colour register.

### Beach Volley (1989)(Ocean)[cr].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_keyboard_and_run_frame_loop`: Loops reading the CIAA keyboard serial data register, branching to a quit path when the value equals 93 or 95; otherwise, if a global flag is zero it calls several subroutines that increment frame and animation counters at fixed offsets and conditionally trigger sprite or blit updates, then checks two other global flags calling further subroutines.
- `configure_audio_channel_three`: Writes constants to global variables and memory fields, interleaved with calls to helper routines, then programs audio channel three six times by disabling DMA, setting its sample address, length, period, and volume registers, re-enabling DMA, calling a helper, and stopping playback by writing one to the length register.
- `frag_move_dbra_rts_2`: Short code fragment that copies 100 to d0, then copies 15000 to d1, then loops back while counting down d1, then loops back while counting down d0, then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies 400 to d0, then loops back while counting down d0, then returns.
- `adjust_two_counters_below_limit`: When a global frame counter is below 599, decrements one global word at offset 2 of a structure pointed by a0 if that word is at least 95, and increments another global word at offset 2 of a different structure if it is below 46.
- `advance_frame_counter_and_adjust`: Advances a global frame counter word and, while it lies between 600 and 999 inclusive, decrements three global words at offsets from a sprite table, calls another routine to set up a blitter copy, adjusts a fourth word by subtracting one from its second field, and conditionally subtracts 256 from a global word.
- `queue_blitter_transfers_in_loop`: Sets BLTALWM to 65535 and BLTCON0 to a fixed address, then loops four times writing a source pointer from a global into BLTAPTH, a destination pointer offset by 8 from another global into BLTDPTH, and a size value shifted left by 6 with bits 14 ORed in to BLTSIZE, advancing the source by 11172 bytes and destination by 10240 bytes each iteration.
- `frag_cmpi_bpl_addi_bmi_clr_subi_rts`: Short code fragment that compares a fixed memory address with 255, then branches if the last result was not negative, then adds 1 to a fixed memory address, then compares a fixed memory address with 2, then branches if the last result was negative, then clears a fixed memory address, then adds 1 to a fixed memory address, then subtracts 28 from a fixed memory address, then returns.
- `blit_four_planes_then_advance_counter`: Sets blitter masks and control registers, computes a destination address by multiplying a global word by 40 and adding it to a base pointer, then performs four consecutive blits with the same size register value while advancing source and destination pointers; finally increments one global counter if another is below 83 and decrements the second.
- `blit_four_bitmaps_full_width`: Sets the blitter first and last word masks to all-ones, configures a single-bit-per-pixel source depth with no modulo, then issues four identical blit operations of 10260 words each from successive bitmaps spaced 10240 bytes apart in chip memory, starting from a pointer stored in a global variable.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `setup_blt_for_sprite_copy`: Computes sprite dimensions and source address from a descriptor structure, adjusts for boundary wrapping using a signed offset field, then programs the Amiga blitter registers through four sequential copy passes to transfer sprite data into chip memory at calculated destination pointers spaced by ten kilobytes each.
- `interleave_three_tables_into_global`: Loops sixteen times, writing a running offset word starting at 384 and incrementing by two, followed by one word from each of three source tables pointed to by a1, a2, and a3, into three separate global destination areas.
- `save_custom_registers_then_set`: Reads five custom chip registers (DMA control, audio control, interrupt enable, interrupt request, and DMA configuration) into consecutive global fields starting at offset 3068, then saves the current vector-table entry for level one interrupts.
- `restore_saved_custom_registers`: Writes 32767 to DMACON and INTENA, then restores four saved values from global memory into ADKCON, INTENA, INTREQ, and DMACON with bit 15 set on each, and stores a fifth saved value back to a global variable.
- `acknowledge_custom_interrupt_request`: Saves all registers and the status register, then reads the custom chip interrupt-request register.
- `set_copper_list_pointers`: Writes four address pairs (chip memory addresses split into high and low words) into fixed global fields, enables DMA via DMACON, copies a long from a pointer table, waits until the vertical position register reads minus one, then stores a copper list address into COP1LCH, clears COPJMP1, and re-enables DMA.
- `swap_copper_list_buffers`: Tests a global flag to choose between two chip memory buffer addresses, stores the chosen address into another global, waits for a counter at a fixed location to reach a threshold, clears it, then waits for the vertical position register to read minus one before writing four address pairs derived from the selected buffer and toggling the flag.
- `scan_audio_volume_table`: Scans up to 128 bytes starting at offset 470 of a structure pointed to by a global pointer, looking for a byte greater than a running threshold; if none is found it clears all four audio volume registers and several global words, then copies one byte from the structure into a global variable.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `poll_audio_channel_active_flags`: Increments a global tick counter and, when it reaches 5, resets it to zero and calls another routine three times before returning.
- `apply_channel_command_nibble_2`: Decodes the low nibble of a command byte at offset 2 in the structure pointed to by a6: codes one and two call another routine then decrement or increment a word via a4 with clamping at 113 and 856, storing the result at offset 6 of the structure in a5; code twelve stores a byte from offset 3 into offset 8 of that structure; code fifteen stores the nibble into a global word.
- `update_audio_channels_and_advance_sample`: First checks whether a6 matches one of three global addresses and, if so, loads a corresponding pointer into a4 and returns immediately.
- `load_audio_channel_from_table`: Copies a long from a source buffer into a channel structure, then uses the high nibble of a control byte to select a 30-byte table entry and copies its fields into the channel.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (or.l, ori.b, ori.w) and then falls through into the code that follows, with no return of its own.
- `load_audio_samples_from_disk`: Opens dos.library, reads five audio sample files of 76368 bytes each from disk into chip memory buffers at fixed addresses using a file-loading helper, stores each file's length and buffer pointer in a table of entries starting at offset a fixed address, then closes the library and calls another routine to finalize.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `open_read_file_to_buffer`: Opens a file using mode 1005 via the DOS library, storing the returned handle in a global variable; if the open fails it branches away and returns.
- `increment_colors_and_copy_code`: Loops 32000 times adding 256 to the background color register, then in a second section copies 73 words from a fixed source address in chip RAM to address a fixed address and jumps to that address.
- `frag_movea_lea_jsr_move`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then copies an address to d0, then copies d0 to d4, then copies an address to d1, then calls another routine, then copies a fixed memory address to a1, then copies a fixed memory address to a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_variables_and_display`: Initializes game variables, configures DMA, waits for vertical blanking synchronization, executes delay loops, and resets a large block of memory addresses to zero or specific initial values.
- `frag_movea_clr_cmpa_bne_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then clears the memory at a0 (advancing a0), then compares a1 with a0, then branches if the last result was not zero, then returns.
- `install_trapdoor_handler`: Raises the processor interrupt priority to level 4, saves the supervisor stack pointer into a global variable, and calls a vector-table installation routine with a handler address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_lea_moveq_dbra_rts`: Short code fragment that copies an address to a fixed memory address, then loads the address of a fixed memory address into a0, then loads 16 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_rts`: Short code fragment that copies an address to d0, then copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `swap_data_structures`: If a global word is zero, toggles bit 0 of another global word, then swaps the contents of two pairs of data structures by exchanging words at offsets 0, 2, 16, and 18 plus a long at offset 4, swaps two global words, and swaps two more small structures.
- `swap_sprite_descriptor_pairs`: Toggles a global word by XORing with one, then performs six pairs of 16-bit swaps between descriptor fields at offsets in two regions of memory.
- `configure_blt_for_display`: Computes source addresses from a parameter structure, then programs the Amiga blitter registers through multiple passes to set up display copying: configures BLTCON0/1, BLTA/B/C/DPTH, BLTSIZE, and modulo registers, then loops four times advancing pointers by fixed increments to issue successive blit operations.
- `clear_global_state_variables_to_defaults`: Writes zero or small default constants into twenty-six distinct global word variables across the data segment, setting most to zero but assigning specific non-zero values such as 10, 4, 1, 2, and 1000 to a few of them, then returns without calling any other routine.
- `reset_state_and_initialize_scene`: Calls several subroutines to clear multiple global words to zero, set specific values into global variables (including decimal 16 and 148), and then performs two separate calls with different register and memory values loaded in sequence.
- `frag_move_dbra_rts_4`: Short code fragment that copies 64 to d0, then copies 30000 to d1, then loops back while counting down d1, then copies d0 to a fixed memory address, then loops back while counting down d0, then copies 1 to a fixed memory address, then returns.
- `update_counters_by_condition`: Compares a global word against constants 3 and 1, and also checks another global for values 3 or 4; based on which comparison succeeds it increments one of two global counters and writes either 1 or 2 to a third global variable.
- `copy_two_structured_data_blocks`: Reads two global index words, shifts each left by two to form a byte offset, adds that offset to a base table address to retrieve a source pointer, then calls another routine to copy structured data from that source into chip memory at fixed destination offsets 4960 and 4964 decimal from a common base.
- `copy_structured_data`: Runs a nested loop with an outer count of four and inner count of ten, copying one word per iteration from source pointers advancing by 40 bytes to destination pointers advancing by 72 bytes, then advances the base source pointer by 8000 bytes and the base destination pointer by 16704 bytes between outer iterations.
- `initialize_sprite_descriptors_and_blitter`: Clears several global state words, calls two setup routines, then populates eight sprite descriptor structures with hardcoded coordinate, dimension, and source-address values.
- `frag_move_jsr_rts`: Short code fragment that copies 34 to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine (3 times in a row), then returns.
- `prepare_sprite_positions_for_rendering`: For each of four sprite descriptor pairs, computes a destination x-coordinate by adding three to the source x and a destination y-coordinate by adding the value at offset eighteen of the source structure.
- `manage_sprite_layer_ordering`: Tests a global state word and a comparison flag to decide whether two sprite descriptors should swap rendering order by comparing their y-coordinates.
- `execute_animation_sequence_and_effects`: Checks two global flags, then increments a counter; when it reaches five it resets the counter and toggles a visibility bit.
- `reset_match_state_and_init_sprites`: Checks two global state flags and toggles a third; if conditions are met, resets twenty-six global word variables to defaults or small constants, calls clear_global_state_variables_to_defaults, initialize_sprite_descriptors_and_blitter, update_sprite_table_and_counters, and other setup routines.
- `frag_bra_clr_jsr_lea_move`: Short code fragment that jumps to another point in the code, then clears a fixed memory address, then calls another routine, then clears a fixed memory address, then calls another routine, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a1 to a fixed memory address, then jumps to another point in the code.
- `update_sprite_table_and_counters`: Manages sprite animation by iterating through a table of data to update a structure's pointer, width, and height values while managing several counters.
- `check_value_range_set_flags`: Compares two 16-bit values from offset 2 of two different memory locations and, if the first value is greater than or equal to the second and the second plus 30 is greater than the first, sets two separate 16-bit global words to 1.
- `initialize_sprite_structures_and_render`: Calls another routine, then loads eight different global structure addresses into a0 one at a time, calling the blitter rendering routine for each.
- `initialize_structure_and_branch_forward`: Branches forward if the condition code is not equal, otherwise clears a global word, sets two adjacent global words to 1, loads a pointer into a0, stores a long word from a global address into offset 4 of that structure, writes decimal values 48 and 57 at offsets 16 and 18, increments the words at offsets 0 and 2 by 11 and 12 respectively, then branches unconditionally to a later address.
- `copy_data_and_advance_offset`: Copies a long word from the address in a1 to offset 4 of a global structure at B17C, then copies two words from offsets 4 and 6 of a1 to offsets 16 and 18 of that structure.
- `verify_offset_bounds_set_flag`: Compares a 16-bit word from offset 2 of one memory location with a 16-bit word from offset 2 of another location and, if the first value is greater than or equal to the second and the second plus 30 is greater than the first, sets a single 16-bit global variable to 1.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_structures_and_render_sprites`: Writes constants 18, 166, 48, and 31 to fields at offsets 0, 2, 16, and 18 of a global structure at B280.
- `frag_lea_cmpi_bne_bmi_subi_bra`: Short code fragment that loads the address of a fixed memory address into a0, then compares a fixed memory address with 1, then branches if the last result was not zero, then compares the memory at an offset from a0 with 52, then branches if the last result was negative, then subtracts 2 from the memory at an offset from a0, then subtracts 2 from a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_bpl_addi_rts`: Short code fragment that compares a fixed memory address with 4, then branches if the last result was not zero, then compares the memory at an offset from a0 with 87, then branches if the last result was not negative, then adds 2 to the memory at an offset from a0, then adds 2 to a fixed memory address, then returns.
- `initialize_game_state_2`: Clears numerous global variables, sets initial values for game parameters including positions and timers, then enters a main loop that repeatedly calls sub-routines, updates sprite coordinates based on player input or AI, and checks collision conditions to modify game state.
- `frag_tst_bne_move_bmi_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then tests d0, then branches if the last result was negative, then copies 1 to a fixed memory address, then returns.
- `frag_move_andi_bne_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 64, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `compare_boundary_values`: Compares values from a structure in a0 (offsets 0, 2, and 18) against four boundary values loaded from a table at a fixed address, setting four 16-bit global flags to 1 when each comparison indicates the value is within range.
- `populate_data_table`: Calculates an offset into a pointer table using a global index variable, then loops 15 times writing alternating values: first an incrementing 16-bit counter starting at 384 that increases by 2 each iteration, then a word read sequentially from the source table pointed to by the resolved pointer.
- `frag_sub_ori`: Short code fragment that subtracts d0 from the memory at a0, then merges 176 into d2, then merges 208 into d2, then merges 240 into d2, then merges 16 into d2, then merges 48 into d2, then merges 80 into d2, then merges 112 into d2.
- `save_restore_interrupt_vectors`: Reads DMACONR, ADKCONR, INTENAR, and INTREQR into consecutive global words starting at a fixed address, saves the current custom interrupt and exception vectors from memory locations 108 and 104 into adjacent globals, disables all DMA and interrupts by writing 32767 to DMACON and INTENA, installs two new handler addresses into those vector slots, then re-enables DMA and interrupts with specific bit patterns.
- `configure_interrupt_masks`: Writes 32767 to DMACON and INTENA to disable all DMA and interrupts, stores two values from a global table into two other globals, then re-enables DMA and interrupts by ORing bit 15 into four stored mask values before writing them to INTENA, INTREQ, DMACON, and ADKCON, and finally overwrites the two earlier globals with the same table values.
- `handle_cia_fire_button`: On a CIA-A fire-button interrupt, reads the joystick port register, stores a rotated inverted copy in a global variable, pulses the disk-drive motor for about 100 iterations, and clears the interrupt request.
- `read_joysticks_manage_volume`: This interrupt handler first reads JOY0DAT and JOY1DAT, decoding each port's fire button, up/down direction, and left/right transitions into two global status words using bitwise tests.
- `adjust_global_counters_conditionally`: Reads a word from a table indexed by a global offset, checks for value 255, then performs conditional checks on several global variables including a mode selector and a position value at structure B21C compared against 160 to determine a signed delta of 4 or -4.
- `data_words_for_blt_setup`: A sequence of data words used as parameters or constants for blitter register setup, containing repeated byte values such as 4, 3, 2, 1, and 255 packed into 16-bit words.
- `setup_blt_consecutive_mode`: Configures the Amiga blitter by writing a control word to BLTCON0 derived from a global value shifted left 12 bits ORed with 2544, conditionally clears BLTCON1 when a global equals 3200, sets BLTAMOD to 34 and BLTDMOD to 0, then loops 3 times writing incrementing source and destination addresses into BLTAPTH, BLTDPTH, and BLTSIZE with fixed increments of 16704 for the source path and 8816 for the destination.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `initialize_data_tables`: Stores four 32-bit constant values into a global table by splitting each into high and low 16-bit words, then checks bit 1 of VHPOSR; if it equals 255, disables DMA via DMACON, sets the COP1 jumper address to a code segment, clears COPJMP1, and re-enables DMA with a new mask.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies 4497 to a fixed memory address, then copies 500 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32776 to a fixed memory address, then returns.
- `frag_move_dbra_rts_5`: Short code fragment that copies an address to a fixed memory address, then copies 625 to a fixed memory address, then copies 200 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32776 to a fixed memory address, then copies 200 to d0, then loops back while counting down d0, then copies 1 to a fixed memory address, then returns.
- `play_audio_sequence_one`: Sets AUD3LEN to 1 and enables audio DMA via DMACON, calls another routine for a delay, then configures audio channel 3 by writing a length of 600, a period of 580, and a volume of 64 to the AUD3 registers, re-enables DMA with bit 15 set, calls the delay routine again, and finally resets AUD3LEN to 1.
- `frag_move_jsr_rts_2`: Short code fragment that copies 8 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies 600 to a fixed memory address, then copies 480 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32776 to a fixed memory address, then calls another routine, then copies 1 to a fixed memory address, then returns.
- `frag_move_jsr_rts_3`: Short code fragment that copies 2 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies 1041 to a fixed memory address, then copies 600 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32770 to a fixed memory address, then calls another routine, then copies 1 to a fixed memory address, then returns.
- `frag_move_jsr_rts_4`: Short code fragment that copies 8 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies 625 to a fixed memory address, then copies 160 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32776 to a fixed memory address, then calls another routine, then copies 1 to a fixed memory address, then returns.
- `configure_and_play_audio_sample`: Sets the audio channel enable, volume, and period for channel 3, calls a delay routine, then updates the audio sample pointer, length, volume, and period before calling the delay routine again and resetting the audio channel length to stop playback.
- `frag_move_jsr_rts_5`: Short code fragment that copies 8 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies 700 to a fixed memory address, then copies 150 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32776 to a fixed memory address, then calls another routine, then copies 1 to a fixed memory address, then returns.
- `frag_move_jsr_rts_6`: Short code fragment that copies 8 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies 625 to a fixed memory address, then copies 80 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32776 to a fixed memory address, then calls another routine, then copies 1 to a fixed memory address, then returns.
- `frag_move_dbra_rts_6`: Short code fragment that copies 300 to d0, then loops back while counting down d0, then returns.
- `dispatch_camera_event`: Checks several global event flags in sequence and configures a camera structure at a fixed address with speed, direction, and duration parameters accordingly.
- `update_fade_parameters_by_timer`: Checks a global mode variable for equality with 4, clears two globals when matched, then compares a global timer value against a series of thresholds (317, 330, 360, 390, 430, 420, etc.) to select one of several three-word fade parameter sets stored in a global structure at offsets 0, 2, and 4, calling another routine each time to apply the chosen parameters.
- `configure_fade_parameters`: Checks a global mode variable; if it equals 3, clears several globals and selects fade parameters by comparing a timer against thresholds 350, 400, 420, and 320, writing values into the structure at a0.
- `compute_fade_speed_value`: Computes a 16-bit value at offset 6 of the structure in a0 by subtracting a field from one of several global variables against fixed thresholds, then stores a related constant into a global variable.
- `fade_color_register`: Writes white to the color register through nested loops of 100 iterations each, incrementing the register by 273 on each inner iteration.
- `frag_lea_move_addi_rts`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then copies the memory at an offset from a5 to the memory at an offset from a6, then adds 8 to the memory at an offset from a6, then returns.
- `frag_cmpi_beq_move_clr_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was zero, then copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `search_and_increment_table`: Iterates through a table using a pointer derived from a global variable until a zero word is found, copies that word to another global variable, and then increments the index by 2 if a specific condition flag is zero.
- `calculate_position_offsets`: Updates several global variables by performing arithmetic on a value from a structure in a0, including a conditional calculation involving bit shifts and additions based on whether that value is negative, and computes a pointer offset masked to an even boundary.
- `calculate_division_result`: Performs an unsigned division of a global variable by the absolute value at offset 6 of the structure in a0, sets a direction flag based on the sign of that value, stores the quotient plus one into a global variable, and clears another global word.
- `compute_difference_and_store`: Subtracts a 16-bit word at offset 2 of the structure in a2 from a 16-bit word at offset 2 of the structure in a1, stores the negated result at offset 6 of the structure in a0, and ensures the stored value is at least 1 by replacing zero with 1.
- `find_matching_table_entry`: Scans a table starting from a global variable, comparing each entry against a target value while counting matches of -1, then stores a subsequent word into a global variable and copies a longword from a second table indexed by the match count into another global variable.
- `update_camera_position_and_effects`: Updates camera position based on a game state variable, adjusting horizontal offset by values of 8, 12, or 15 depending on the state, and manages vertical oscillation using a pointer and counter.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (2 times in a row), then copies an address to the memory at an offset from a1, then copies 1 to a fixed memory address, then returns.
- `update_counter_based_on_conditions`: Checks a global variable against 2 or 4; if not matching, it checks a value at offset 2 of a structure pointed to by a0.
- `update_position_and_state`: Checks several global status and mode variables to determine a signed offset based on a lookup table or conditional branches, then adds this offset (negated if a flag is set) to both a global coordinate at offset 0 of a structure and a secondary global value.
- `frag_clr_add_tst_bne_subi_eori_rts`: Short code fragment that clears d0, then adds a fixed memory address to d0, then tests a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then exclusive-ors 1 into a fixed memory address, then returns.
- `decrement_and_process_buffer`: Decrements a global 16-bit counter; if it reaches zero, it resets it to 3 and searches through a table via an index in a global variable to find a non-negative longword, then copies that value into a structure at offset 4, sets two words at offsets 16 and 18 of the same structure, and increments the index by 4.
- `update_joystick_position`: Checks four global variables for zero, then reads the JOY1DAT register.
- `adjust_position_from_joystick`: Reads the JOY1DAT register and uses a Gray-code XOR to detect horizontal movement.
- `update_mouse_position`: Checks four global flags for zero, then reads JOY0DAT to detect mouse movement.
- `dispatch_object_type_and_cycle`: Checks four global status flags and returns early if any are nonzero; otherwise reads a bitmask from a global variable, tests it against pairs of bits (3, 6, 9, 12) and individual bits (8, 2, 1, 4) to select one of several object-type handlers.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (eor.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fetch_object_data_from_bitmask`: Checks several global status flags and returns early if any are set; otherwise tests individual bits of a bitmask in a global variable to select one of several object tables, each with its own cursor pointer.
- `fetch_object_data_from_bitmask_2`: Checks eight global status flags and returns early if any are set; otherwise tests individual bits of a bitmask loaded from a global variable, dispatching to different object-fetch paths based on which bit pattern matches.
- `fetch_object_data_from_table`: Checks several global status flags and, based on a bitmask in a register, decrements a counter in a global variable and fetches a 32-bit pointer and two 16-bit values from a table into a structure.
- `validate_and_reset_audio_state`: Checks a global flag equals one and a status variable is non-zero, then performs range checks on two structures at offsets of 10, 5, 28, and 32 to set a direction flag.
- `check_proximity_and_set_flag`: Compares coordinates between two structures using offsets of 20 and 32 for horizontal distance and 20 and 30 for vertical distance, checks a global value against 46, then sets a flag at offset 68F8 to 1 and returns with d7 equal to 1 if all conditions pass.
- `validate_range_and_set_flag`: Compares the x-coordinate of a structure pointed to by a3 against the x-coordinate of a structure pointed to by a4, checking that they are within 20 and 32 units of each other.
- `check_proximity_set_flag`: Loads the 16-bit value at offset 2 of two structures (one at absolute address B17C, one at B1A4) and checks whether the difference between them falls within a window of plus or minus 20.
- `advance_scroll_with_wraparound`: Tests a global flag word; if zero, sets it to one and increments two scroll-offset globals by 23 each.
- `initialize_sprite_and_scroll_offsets`: Stores a long from a global pointer into offset 4 of the structure in a0, then sets words at offsets 16 and 18 to 64 and 34.
- `manage_camera_pan_sequences`: Checks several global event flags and countdown timers to determine whether a camera pan sequence should be updated, decremented, or reset.
- `load_sequence_data`: Checks three global words; if they are zero, it clears many globals and sets a global word to 2.
- `reset_globals_on_sentinel`: Checks two global flags; if the first is zero and the second is nonzero, reads a word from a table indexed by a global counter and compares it to 255.
- `select_and_copy_sprite_frame`: Checks a global selection index against values 0, 6, 12, 20, and 24 to pick the correct source offset from a table in a1, then copies a long word and two words into the destination structure at offsets 4, 16, and 18 of a0.
- `decrement_values_copy_and_update`: Subtracts 16 from a word at a fixed address and another global word, copies two words between structures at offsets 0 and 2, sets globals to 1 and 6, calls an update routine, then adds a value from the stack to a local structure field.
- `process_animation_frame_sequence`: Checks several global flags and status variables before selecting a set of three values (a long at offset 4, a word at offset 16, and a word at offset 18) from a table based on an index stored in a global counter.
- `clear_audio_parameters_on_threshold`: Checks if a distance calculation between two structures exceeds a threshold of 10 and clears multiple global parameter words at offsets 25CA, 25B6, 7DEC, and 5342 if the condition is met, then calls an update routine.
- `check_proximity_and_set_flag_2`: Checks that a global variable equals 3 and another global is nonzero, then loads two structures into a0 and a1, adds 10 to the x-coordinate at offset 0 of the first structure, and compares it with the x-coordinate of the second; if the second is not greater or equal, it sets a global flag to 1.
- `check_proximity_and_trigger_event`: Clears a global word at the start, then compares the y-coordinate at offset 2 of structures in a1 and a0 with thresholds of 5 and 45 to check vertical proximity.
- `frag_move_subi_cmp_bmi_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies the memory at an offset from a0 to d0, then subtracts 32 from d0, then compares d1 with d0, then branches if the last result was negative, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `initialize_state_and_play_audio`: Tests two global flags for zero; if both are zero, clears three globals, sets a flag and a counter to 1, calls an audio sequence routine, clears another global, then calls the camera update routine.
- `process_game_state_machine`: Checks a series of global state flags in sequence and dispatches to different handlers based on which flag is set, implementing a game-state machine.
- `frag_move_bra`: Short code fragment that copies 1 to a fixed memory address, then copies 20 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `compare_distance_set_flags`: Computes a distance as the value at offset 2 of the structure in a3 minus the sum of values at offsets 2 and 18 of the structure in a1.
- `frag_move_bra_2`: Short code fragment that copies 1 to a fixed memory address, then copies 20 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `check_distance_and_set_flags`: Computes the difference between a value at one global address plus 32 and a value at another global address; if the result is negative it branches away.
- `frag_move_addi_sub_bmi_bra`: Short code fragment that copies the memory at an offset from a3 to d3, then adds 16 to d3, then copies the memory at an offset from a1 to d1, then subtracts d3 from d1, then branches if the last result was negative, then copies 1 to a fixed memory address, then copies 20 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `iterate_counter_and_call_helpers`: Calls an external routine via jsr, loads a table address into a0, reads a global word into d0, calls another routine to process it, stores the result back, decrements a global counter, and branches forward if not zero.
- `reset_counters_on_sentinel`: Loads a global counter as an index into a table address; if the word at that indexed location equals negative one, it sets a global word to 2 and clears five other global words to zero, then branches onward.
- `frag_lea_move_addi_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at a1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0 (2 times in a row), then adds 8 to a fixed memory address, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_subi_bne_clr_move_bra`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then copies 0 to a fixed memory address (4 times in a row), then jumps to another point in the code.
- `manage_sprite_position_and_state`: Loads sprite data into a structure at offset 4, performs range checks on coordinates relative to offsets 20 and 16, sets state flags based on proximity conditions, clears multiple globals, and calls audio and camera routines.
- `decrement_counter_and_reset_globals`: Decrements a word at a fixed address by 1 and branches away if the result is nonzero.
- `check_proximity_and_update_position`: Compares coordinates of two structures at fixed addresses using thresholds of 20, 16, and 10 in both axes; when all conditions pass and a global flag is zero, clears several state variables, sets the flag to one, and calls two subroutines.
- `manage_complex_state_transitions`: Evaluates multiple global words and compares a counter against eighty-eight, then performs conditional updates to structure members including setting values at offsets 4, 16, and 18.
- `process_index_list`: Checks a 16-bit global flag; if non-zero, it updates a structure with a pointer loaded from another global and two constants (32 and 69), then reads a signed word from a table indexed by a global offset.
- `spawn_structure_from_table`: Checks a global flag for non-zero, then reads a word from a table indexed by a global counter.
- `spawn_second_structure_from_table`: Checks a global flag for non-zero, then reads a word from a table indexed by a second global counter.
- `advance_dialog_and_check_termination`: Tests a global flag for nonzero; if set, it loads a pointer to a fixed structure in a0, stores a value from another routine's return and two constants (32 and 69) into the structure.
- `frag_move_add_addi_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then adds d0 to the memory at an offset from a0, then adds 2 to a fixed memory address, then returns.
- `process_camera_pan_sequence`: Checks several global flags and counters before iterating through a camera pan sequence structure by incrementing an index counter and updating scroll offset and sprite parameters based on the current index.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (eor.b) and then falls through into the code that follows, with no return of its own.
- `advance_camera_pan_state`: Advances a pan state machine by reading a signed delta from a table indexed by a phase counter, adding it to a horizontal scroll offset, and setting vertical scroll parameters based on the phase value (0, 4, or 82), adjusting a secondary offset up or down by 10 accordingly.
- `update_entity_phase_and_position`: Adds the word at offset 0 of the structure in a1 to the word at offset 2 of the structure in a0, then uses a global phase variable to select different values for the longword at offset 4 and words at offsets 16 and 18 of the structure in a0, adjusting the x-coordinate by plus or minus 10 depending on the phase value.
- `check_proximity_and_reset_state`: Compares the coordinates at offsets 0 and 2 of two structures with thresholds of 16, 40, and 10 to check spatial proximity.
- `fall_through_entry_10`: Entry point part-way through straight-line code: runs one instruction (cmp.w) and then falls through into the code that follows, with no return of its own.
- `advance_dialog_and_check_trigger`: Tests a global flag for nonzero, then indexes into a table using a global offset, accumulating values into a running total and storing constants into a structure.
- `fall_through_entry_11`: Entry point part-way through straight-line code: runs one instruction (cmp.w) and then falls through into the code that follows, with no return of its own.
- `handle_countdown_and_position_update`: Checks multiple global conditions including a flag being zero, a counter below 470, and performs range checks on coordinates with thresholds of 60.
- `process_serve_and_camera_events`: Checks global event flags and game mode; when serving, calls a boundary-check routine on a structure, then based on a distance comparison selects one of three sprite pointers and sets animation parameters at offsets 16 and 18.
- `adjust_coordinate_ranges`: Clears a direction flag and checks several global conditions before proceeding.
- `manage_dynamic_offsets`: Clears a direction flag and performs complex conditional checks on multiple global mode variables and state flags.
- `update_range_parameters`: Checks several global variables for non-zero values and exits early if any are set.
- `fall_through_entry_12`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_13`: Entry point part-way through straight-line code: runs one instruction (ori.w) and then falls through into the code that follows, with no return of its own.
- `search_and_update_table_pointer`: Checks a global word; if zero, it searches a table for the first non-zero word by incrementing an offset, updates two globals with words from the source structure and the found entry, and sets a global flag to one.
- `update_global_value_from_difference`: Calculates the absolute difference between two 16-bit words at offset 2 of structures in a3 and a2, then stores a value (36, 38, or 42) in a global variable based on that difference.
- `update_coordinate_offset_table`: Reads a three-word structure from a pointer in a0, storing fields at offsets 2 and 4 into globals and adding the field at offset 6 to a global coordinate value.
- `calculate_squared_sum_distances`: Clears registers d1 through d5, then computes the sum of squares of two absolute differences (horizontal and vertical) between a table entry in a3 and each of two input structures in a1 and a2.
- `calculate_toggle_sum`: Clears a 16-bit global variable, then enters a loop that runs a number of times determined by a value loaded from a global.
- `render_blitter_sprite_sequence`: Calculates blitter dimensions and source/destination coordinates based on input structure values, clamping them against screen boundaries of 200 and 336 pixels, then performs a series of blitter operations to draw multiple sprite or tile segments using a sequence of calls to a drawing routine.
- `copy_table_entries_to_destination`: Multiplies d0 by 4 to index into a pointer table, loads the entry pointer into a1, and builds a destination address in a2 from a global structure.
- `copy_data_block`: Copies eight bytes from a source table at absolute address to a destination structure pointed to by a2, using a loop that runs four times.
- `subtract_from_globals`: Subtracts the value in register d0 from nine different global word variables at fixed addresses, performing the subtraction sequentially without a loop.
- `toggle_address_table`: Waits for a global word to become zero, then selects one of two base addresses based on another global word and stores the result in a global pointer.
- `find_max_byte`: Iterates through a block of memory starting at an offset from a global pointer to find the maximum byte value among 128 entries.
- `processes_audio_channel_commands`: Increments a global tick counter and, when it reaches four, resets it to zero and performs additional processing including resetting audio channel length registers.
- `apply_channel_command_nibble`: Decodes the low nibble of a command byte at offset 2 of the structure in a6: codes one and two call another routine then decrement or increment a word pointed to by a4 with clamping at 113 and 856, storing the result at offset 6 of the structure in a5; code twelve stores a byte from offset 3 into offset 8 of a5's structure; code fifteen stores a nibble into a global word.
- `update_audio_registers`: Checks a6 against three specific addresses to return a pointer in a4, otherwise it calculates a value from a table using a byte indexed by two global counters, calls a subroutine to load audio channel data into hardware registers at DMA audio addresses, waits in a delay loop, then updates DMA control and audio length registers.
- `load_audio_channel_from_table_2`: Copies a long from a source buffer into a channel structure, then uses the high nibble of a control byte to select a 30-byte table entry and copies its fields into the channel.
- `load_scene_resources`: Dispatches on a global scene index (1 through 8) to load and decompress compressed resource data for that scene, opening the dos.library to read files from disk via a helper routine.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `open_read_file`: Clears a global flag, opens a file using the DosOpen library call with mode 1005, and if successful reads 69631 bytes into a buffer then closes the file.
- `decompress_bitpacked_data`: Checks a global flag and returns if set, otherwise reads packed data from a stack-based parameter block using bit-reading subroutines.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `set_bit_pattern_loop`: Clears an index global, sets a flag word to one, then loops through two parallel tables indexed by that counter.
- `blit_memory_block`: Configures the Amiga blitter by setting BLTAFWM and BLTCON0 registers, then loops four times to transfer blocks of memory.
- `clear_bit_pattern_multi_table`: Sets a flag word to zero, then iterates through two parallel tables indexed by a global counter, calling another routine three times per non-zero entry with incrementing coordinates over two rows.
- `set_bit_pattern`: Calculates an offset into a table at absolute address based on input values in d0 and d1, then sets a specific bit computed from d0 at that offset and three other positions spaced 8000 bytes apart.
- `clear_bit_pattern`: Calculates an offset into a table at absolute address using input values in d0 and d1 with the same formula as its counterpart, then clears a specific bit computed from d0 at that offset and at two positions spaced 8000 bytes apart, while setting the bit at the fourth position 24000 bytes from the base.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_level_assets_and_graphics_2`: Clears a global selector variable, decrements it, zeroes a 40000-byte block starting at chip RAM address 32000, calls three initialization routines, then enables DMA and sets a state flag.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_move_dbra_rts_7`: Short code fragment that copies 32000 to d7, then copies 2 to d6, then loops back while counting down d6, then loops back while counting down d7, then returns.
- `process_list_with_blitter`: Clears a global word, then loops through a list of entries pointed to by a0.
- `frag_move_cmpi_beq_jsr_adda_bra_rts`: Short code fragment that copies 1 to a fixed memory address, then compares the memory at a0 with 65535, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then calls another routine, then adds 4 to a0, then jumps to another point in the code, then returns.
- `blit_screen_with_mask_set`: Configures the blitter with mask and control registers, then loops 16 times copying a source buffer to chip RAM at address a fixed address in blocks of 4 rows by 50 pixels wide (size register 12801), advancing both pointers by 10000 bytes per block.
- `blit_screen_with_mask_clear`: Configures the blitter similarly to R1 but first sets a global word to all ones, then each of the 16 outer iterations shifts that word right by one and writes it to the blitter mask register.
- `decrement_and_update_counters`: Decrements a value at a global variable by 17 in a loop; if the result is negative it resets the value to 255 and increments five other global variables by 2, then calls another routine that waits for a raster line followed by a delay loop of 1000 iterations.
- `increment_and_update_counters`: Increments a value at a global variable by 17 in a loop; if the result reaches or exceeds 272 it resets the value to zero and decrements five other global variables by 2, then calls another routine that waits for a raster line followed by a delay loop of 1000 iterations.
- `blit_sprite_with_position`: Computes a source address from two input values (d0 and d1) by multiplying d1 by 50, shifting d0 left by 4 then right by 7 for an offset, and selecting between chip RAM at a fixed address or a global buffer based on a flag.
- `frag_move_rts_3`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies an address to a fixed memory address, then copies 49184 to a fixed memory address, then returns.
- `restore_saved_interrupt_state`: Writes back the interrupt-control value saved earlier and then writes the enable bits to the interrupt control register again.
- `handle_audio_dma_interrupt`: Saves all registers and the status register, reads INTREQR and tests bit 5; if set and a global word is nonzero it calls another routine, then writes 32 to INTREQ to clear the audio DMA request before returning via RTE; if bit 5 is not set it writes 4063 to INTREQ instead, clearing other interrupt sources.
- `fall_through_entry_14`: Entry point part-way through straight-line code: runs one instruction (movea.w) and then falls through into the code that follows, with no return of its own.
- `initialize_hardware_parameters`: Stores four pairs of 16-bit values (low word then high word via swap) into consecutive global variables at offsets forming a table.
- `configure_audio_hardware`: Clears a word at memory address a fixed address, then sets audio channel 3 registers: length from d0, period to 428, volume to 64.
- `frag_lea_move_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 15 to d0, then copies 384 to d1, then copies d1 to the memory at a0 (advancing a0), then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then adds 2 to d1, then loops back while counting down d0, then returns.
- `frag_move_cmpi_bne_jsr_dbra_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 0 to a fixed memory address, then copies 120 to d0, then compares a fixed memory address with 200, then branches if the last result was not zero, then calls another routine, then loops back while counting down d0, then returns.
- `performs_graphics_initialization_sequence`: Writes a 16-bit value to a global structure, calls three routines, populates a structure pointed to by a0 with four 16-bit words at offsets 0, 2, 16, and 18, sets a global flag to one then calls another routine and clears the flag, calls two more routines, and returns with d0 set to a constant.
- `update_graphics_and_table_values`: Initializes several blitter structures with width, height, and source address parameters, then enters a loop that performs multiple blitter operations to draw graphics while decrementing and updating coordinate values based on data read from a table.
- `frag_move_dbra_rts_8`: Short code fragment that copies 1000 to d0, then copies 2000 to d1, then loops back while counting down d1, then loops back while counting down d0, then returns.
- `update_graphics_tables_and_blitter`: Initializes three blitter structures with coordinate and size data pointing into chip memory, then executes three distinct loops that repeatedly copy values from global coordinate tables into the blitter structures and call a blit routine to draw graphics.
- `update_graphics_and_table_parameters`: Initializes four blitter structures with coordinate, size, and source-pointer data from chip RAM, sets six global position variables to defaults, then enters a loop that updates those positions using signed offsets read cyclically from three tables (resetting each index when it encounters a sentinel of negative one), calling the blitter update routine after each table-driven adjustment.
- `update_graphics_and_scroll_tables`: Initializes several graphics structures with coordinates and dimensions, then enters a loop that updates these structures and calls a routine to perform blitter operations.
- `frag_move_dbra_rts`: Short code fragment that copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `initialize_graphics_and_scroll_tables`: Initializes four graphics structures with coordinate pairs, dimensions, and bitmap pointers from chip memory, then enters a loop that toggles a direction flag every six iterations to adjust scroll offsets and swap between two sets of background bitmaps.
- `update_graphics_and_counters_2`: Initializes several blitter structures with coordinate and size data pointing into chip graphics memory, then enters a loop that decrements two primary counters while performing blitter operations to update screen graphics.
- `update_graphics_and_counters`: Initializes several blitter descriptor structures with screen positions, dimensions, and source addresses, then enters a main loop that alternates between two background sprites every nine frames by toggling a flag counter.
- `blit_from_fixed_source`: Configures the blitter with mask set to all ones and control register a fixed address, source modulo 0 and destination modulo 10.
- `scatter_table_values_to_buffer`: Multiplies d0 by 4 to index into a pointer table, loads the resulting pointer, then loops through entries until it encounters negative one.
- `scatter_table_values`: Copies 17 consecutive words from a source table pointed to by a3 into a destination buffer pointed to by a2 at increasing offsets of 50, 100, 150, up to 750 bytes.
- `setup_blt_copper_display`: Computes display dimensions and line-pitch values from a structure passed in a0, clamps coordinates against boundary constants 130 and 200, then programs the Amiga blitter registers with source and destination pointers and control words for a four-iteration copy loop that transfers a rectangular region using copper-list-style bit-plane manipulation.
- `frag_lea_move_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 15 to d0, then copies 4 to the memory at an offset from a0, then adds 4 to a0, then loops back while counting down d0, then returns.
- `frag_move_tst_bne_bsr_rts`: Short code fragment that copies d0 to the stack, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then copies the top of the stack to d0, then returns.
- `decrement_and_copy_table`: Decrements a global counter and, upon reaching zero, copies a sequence of 16 words from one location to another, then calls another routine.
- `frag_subq_bne_move_moveq`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies 2 to a fixed memory address, then loads 1 into d5.
- `process_bitmask_table`: Performs a nested loop to modify values in a table using bitwise operations and increments a global counter until it reaches a threshold.
- `load_and_decompress_data_files`: Opens the dos.library, then based on a global selector value (0 through 7 or default) loads and decompresses three packed data files from disk into memory buffers at fixed addresses using file-loading and decompression subroutines.
- `load_file_into_buffer`: Opens a file by name using mode 1005, reads up to an address bytes into a buffer pointed to by d4, and closes the file handle.
- `select_audio_volume_from_table`: Scans a table of up to 128 bytes for the first entry greater than the current value, then clears several global words and loads a byte from another table field.
- `update_audio_channel_state`: Increments a global frame counter and when it reaches 6, resets it to zero, calls another routine three times, runs a delay loop counting down from 400, then checks four channel state flags; for each active channel it loads the corresponding hardware audio output address into a5 and calls an audio parameter update subroutine.
- `update_audio_parameters`: Reads a byte from a structure in a6 and compares it against several constants to either update a value in a4, copy a word from a table to a structure in a5, or store a byte in a structure in a5.
- `update_audio_channel_params`: Compares the pointer in a6 against three global addresses to select an output pointer, then sets up source pointers from a buffer, computes a sample offset, and calls a subroutine for each of three audio channels with corresponding DMA register bases.
- `load_audio_channel_from_table_3`: Copies a long from a source buffer indexed by d1 into the channel structure in a6, then uses the high nibble of byte 2 to index into two parallel tables.
- `decompress_packed_data_block`: Decompresses a packed data block by reading control flags bit-by-bit from a compressed stream using two subroutines: one refills the bit buffer and one extracts a variable number of bits.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_code_file_and_jump`: Opens dos.library via exec.OldOpenLibrary using the filename string at offset 120, stores the handle in a global variable, then calls a helper routine that opens the file 'df0:volley.code' with read/write access and reads up to an address bytes into the buffer at address an address.
- `read_file_via_dos`: Opens a file by name passed in d1 with access mode 1006 (read/write), reads up to an address bytes into a buffer pointed to by d4, then closes the file handle.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_4`: Short code fragment that copies an address to d0, then copies d0 to a fixed memory address, then returns.

### Beach Volley (1989)(Ocean)[cr].adf:animation.code (raw code file, load address unknown)

- `initialize_level_assets_and_graphics`: Clears a memory block starting at chip address 32000 (9999 longwords), decrements a global variable loaded from a saved value, then executes a series of conditional calls to routines that initialize graphics structures and perform blitter operations based on the value of that global variable.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `blit_copper_list_repeatedly`: Sets up BLT control registers for source and destination, configures a shrinking window mask, then performs a triple-nested loop of four BLT operations per iteration across 24 rows and 15 passes, calling a wait routine between each pass.
- `increment_and_update_counters_2`: Increments a value at a global address by 17 each iteration; when it reaches or exceeds 272, resets it to zero and decrements five other globals by 2, then calls a wait routine and busy-loops 1000 times before repeating.
- `frag_move_rts_6`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies an address to a fixed memory address, then copies 49184 to a fixed memory address, then returns.
- `initialize_hardware_parameters_2`: Stores four pairs of 16-bit values into consecutive global words starting at two addresses, writes 47 to DMACON, copies a long from a pointer stored in a global into another global, sets COP1LCH to a fixed address, then overwrites DMACON with 33952.
- `configure_audio_hardware_2`: Clears a word at absolute address a fixed address, sets AUD3LCH to that address, writes d0 to AUD3LEN, sets AUD3PER to 428 and AUD3VOL to 64, enables DMA channel for audio via DMACON, busy-loops 400 times, then sets AUD3LEN to 1.
- `run_sunset_scene_animation`: Initializes three sprite structures with positions and graphic pointers from chip memory, then runs a multi-phase animation loop that moves sprites downward across the screen in two phases (first one sprite, then all three together) using raster-synchronized blitting.
- `advance_animation_frame_state`: Increments a global word by 2 and adds d0 to another global accumulator, then increments two separate global counters.
- `initiate_sunset_sequence`: Initializes four sprite descriptor structures with coordinates and dimensions derived from a fixed memory address, sets up global variables for position and color values, and enters a main loop that waits for vertical blanking to update these descriptors, decrementing the primary Y-coordinate over time to create a downward animation effect.
- `frag_lea_adda_move_cmpi_bne_clr_bra`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies the memory at an offset from a1 to d0, then compares d0 with 255, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `advance_sunset_scroll_offset_2`: Increments a global frame counter by two, adds it to an accumulated offset stored at offset 2 of the structure pointed to by a0, then calls another routine via a jump table.
- `advance_sunset_scroll_offset`: Increments a global frame counter by two, adds it to an accumulated offset stored at offset 2 of the structure pointed to by a0, then calls a display setup routine.
- `advance_sunset_animation_frame`: Adds two to a word at offset 2 of the structure pointed to by a0, increments a global frame counter, then checks whether a signed global timer value is less than -70.
- `update_graphics_and_scroll_tables_2`: Initializes several graphics structures with coordinates and dimensions from a sprite or bitmap data area, then enters a loop that updates these structures and calls a routine to perform blitter operations.
- `frag_move_dbra_rts_9`: Short code fragment that copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `setup_scoreboard_display`: Clears a global flag, sets up three blit structures with source addresses offset 11200, 11584, and 11968 from a graphics table base at increasing screen positions, initializes two coordinate pairs in globals, then calls copper-list and display routines.
- `update_scoreboard_display`: Sets up two blit structures pointing into a sprite or graphics table at offsets 11200 and 11664, then loops decrementing a global frame counter from 225 toward zero while calling a display-update routine each iteration.
- `increment_wrapping_counters`: Compares a global word variable against 290 and branches away if it is non-negative, otherwise increments a first global counter and resets it to zero when it reaches four.
- `initialize_animation_state_entry`: Loads two global addresses into a0 and a1, then checks whether a global word variable equals 1; if not, branches away.
- `frag_cmpi_bne_lea_move_bra`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then loads the address of the memory at an offset from a1 into a1, then copies a1 to the memory at an offset from a0, then copies 31 to the memory at an offset from a0, then jumps to another point in the code.
- `check_transition_state_and_return`: Checks whether a global state variable equals 3; if so, advances a pointer by 13184 bytes into a structure passed in a0 and sets a field at offset 18 to 31.
- `initialize_scene_and_start_animation`: Initializes three blit structures with source pointers and coordinates, sets two global position variables to 350 and 75, then enters a loop waiting for raster lines and updating sprite positions based on a counter.
- `update_ball_flight_position_2`: Sets up a blit source pointer and two 16-bit screen coordinates (57 and 151), then calls a display routine.
- `update_ball_flight_position`: Adds d0 to a global horizontal position word and increments a global frame counter by 2, then branches based on a countdown value at offset 4 of the ball state structure.
- `frag_add_addi_bra`: Short code fragment that adds d0 to a fixed memory address, then adds 2 to a fixed memory address, then jumps to another point in the code.
- `init_and_run_ball_flight`: Checks a global initialization flag; if zero, it sets up two blit structures with different source addresses (offset 11744 and 12800 from a base), dimensions, and position offsets, calls the blit setup routine for each, performs nested delay loops of 10 iterations with inner counts of 5000 and 9000, then sets the flag to one.
- `frag_lea_adda_cmpi_bne_clr_bra`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then compares the memory at an offset from a1 with 255, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `accumulate_scaled_coords_blit`: Reads two 16-bit values from the structure pointed to by a1, multiplies them by 5 and 4 respectively, adds each product to accumulated coordinates at a global buffer, increments a global counter by 4, and calls a blit setup routine.
- `initialize_display_and_blitter_state`: Stores a word value into a global variable, calls several subroutines including one that sets up a blit with mask clear and another that scatters table values to a buffer, then writes four word constants (134, 30, 112, 142) at offsets 0, 2, 16, and 18 of a global structure.
- `configure_blitter_for_multi_line_copy`: Sets the blitter mask to all-ones (BLTAFWM), configures BLTAMOD for no source shift and BLTDMOD for a destination modulo of 10, then computes a source pointer from a global bitmap address and a destination pointer from a base address adjusted by a value read from a global variable.
- `compute_blt_clip_and_dimensions`: Reads a sprite descriptor structure pointed to by a0, computing a blitter source offset as width times height divided by 8, storing it along with a horizontal position and a vertical scroll value into global variables.
- `setup_blitter_from_sprite_data`: Computes a source address by indexing into a chip-memory table at a fixed address using a global frame index multiplied by 50, then writes blitter control words (offsets 64-103) in the structure pointed to by a5 with clip boundaries of -2 and a color pattern derived from d4.
- `frag_lea_move_adda_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 15 to d0, then copies 4 to the memory at an offset from a0, then adds 4 to a0, then loops back while counting down d0, then returns.
- `decrement_and_copy_table_2`: Decrements a global counter and, upon reaching zero, copies a sequence of 16 words from one location to another, then calls another routine.
- `conditionally_subtract_counter_value`: Loads a 16-bit word from a global variable, masks it with 15, and compares the result against a value in d5.
- `clears_nibble_mask_bits`: Iterates over a two-dimensional grid of words pointed to by a0 using nested loops (d7 outer rows, d6 inner columns), clearing individual 4-bit nibbles from each word based on a bitmask in d3 that shifts left by 4 each iteration.
- `open_library_and_decompress_graphics`: Calls OldOpenLibrary through the executive base pointer loaded from a global variable, stores the returned handle into another global variable, loads an address into d0 and d4, calls a decompression routine once, then checks whether a global variable equals 0 and if so performs three additional load-and-decompress pairs before branching onward.
- `decompress_graphics_for_mode_one`: Checks whether a global variable equals 1 and branches away if not, otherwise loads the value an address into d0 and d4, then three times calls a decompression routine with different source pointer addresses before calling another routine to copy each compressed block from a source address in a0 to a destination address in a1.
- `decompress_graphics_for_mode_two`: Checks whether a global variable equals 2 and branches away if not, otherwise loads the value an address into d0 and d4, then three times calls a decompression routine with different source pointer addresses before calling another routine to copy each compressed block from a source address in a0 to a destination address in a1.
- `decompress_three_graphics_blocks`: Checks whether a global variable equals 3; if not, branches away.
- `decompress_three_data_blocks_2`: Checks whether a global variable equals 4 and branches away if not; otherwise it loads three compressed data blocks from fixed source addresses into destination buffers at offset a fixed address, decompressing each block via a helper routine, then falls through to another routine.
- `decompress_three_data_blocks`: Checks whether a global variable equals 5 and branches away if not.
- `decompresses_three_data_blocks`: Checks whether a global variable equals 6; if so, it decompresses three packed data blocks by repeatedly loading the size constant 32000 into d0 and d4, setting a source address in d1, calling a decompression routine, then copying from a source buffer to a destination buffer via another routine.
- `decompresses_three_packed_data_blocks`: Repeatedly loads the constant value 20480 into d0 and copies it to d4, sets a source address in d1, calls a decompression routine, then loads a source pointer into a0 and a destination pointer into a1 and calls another routine.
- `frag_movea_jsr_rts`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then returns.
- `selects_audio_volume_from_table`: Loads a pointer from a global variable, offsets it by 468 bytes, then scans up to 128 consecutive bytes looking for the first entry greater than the current value stored in d1.
- `decode_bitstream_segment_to_buffer`: Decodes a compressed bitstream segment into the downward-growing buffer pointed to by a2, reading run-length and literal tokens via bit-refill and bit-read helper routines.
- `frag_moveq_jmp_2`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `decompress_bitstream_conditionally`: Loads 2 into d1 and calls a decompression routine, then compares the byte result in d2 against 2.
- `decompress_bitstream_to_buffer`: Decodes a compressed bitstream into a destination buffer pointed to by a2, growing downward: it reads run-length and literal tokens from a bit buffer via helper calls at a fixed address, copying bytes backward from earlier positions in the same buffer for matches or writing decoded literal bytes.
- `frag_move_subi_bne_rts_4`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then subtracts 1 from d0, then branches if the last result was not zero, then returns.

### Beach Volley (1989)(Ocean)[cr].adf:final.code (raw code file, load address unknown)

- `init_game_and_main_loop`: Initializes hardware by disabling DMA, clearing chip RAM at address 32000, and setting audio volumes.
- `frag_move_rts_7`: Short code fragment that copies 49152 to a fixed memory address, then returns.
- `scan_volume_table_and_reset_audio`: Scans a table of up to 128 bytes starting at offset 470 from a global pointer for the first entry greater than the running maximum, then clears all four audio channel volume registers and several global words, and loads a byte from offset 470 of the structure into a global variable.
- `configure_blt_for_display_mode`: Computes bitplane dimensions from a descriptor in a0, calculates chip-memory addresses by indexing into a table at a fixed base, then programs the blitter modulo, control, path-length, and size registers for a display mode with two source and two destination pointers.

### Beach Volley (1989)(Ocean)[cr].adf:volley.code (raw code file, load address unknown)

- `initialize_game_state`: Clears numerous global variables to zero or initial values, configures DMA control registers for display operations, waits for vertical blank interrupts using the video horizontal position status register, executes timed delay loops, and initializes game state parameters including a timer set to ten thousand.

### Beach Volley (1989)(Ocean)[cr].adf:score.code (raw code file, load address unknown)

- `run_match_round_loop`: Initializes match state variables including a game-state counter set to 108, a serve timer at 4416, and two sets of 21; then enters a vertical-blank-synchronized main loop that reads CIAA_PRA for joystick fire button input.
- `frag_move_rts_8`: Short code fragment that copies 49152 to a fixed memory address, then returns.
- `set_blt_registers_for_score_screen`: Computes bitplane dimensions from a descriptor in a0, derives chip-memory addresses using global offsets, then programs the blitter control, modulo, path, and size registers three times in sequence to set up display for the score screen layout.
- `load_file_or_clear_color_register`: Calls the graphics library to open a file of 1005 decimal bytes; if successful it reads the data into memory and closes the handle, otherwise it loops 32000 times incrementing the color register by 256 each iteration.
- `frag_move_addi_dbra_rts`: Short code fragment that copies 32000 to d0, then adds 256 to a fixed memory address, then loops back while counting down d0, then returns.
- `decompress_and_display_chunk`: Reads a compression control word from the stack, tests its bits to select between a literal-copy path and an RLE-style decode path that builds bytes by shifting in random bits, writing them backward into a buffer pointed to by a1.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `dispatch_copy_by_type`: Sets d1 to 2 and calls a copy routine at a fixed address, then branches based on the value of d2: if less than 2 it jumps elsewhere, if equal to 3 it jumps elsewhere.
- `copy_bytes_backward_loop`: Adds 9 to d1 and advances d2 by 2, then loops backward copying bytes from offset d2 relative to a2 down into the buffer at a2, decrementing a2 each iteration.
- `frag_move_subi_bne_rts_3`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `scan_volume_table_and_reset_audio_2`: Scans a table of up to 128 bytes starting at offset 470 from a global pointer for the first entry greater than the running maximum, then clears all four audio channel volume registers and several global words, and loads a byte from offset 470 into a global variable.

### Beach Volley (1989)(Ocean)[cr].adf:intro.code (raw code file, load address unknown)

- `wait_keys_init_audio`: Polls the keyboard serial register for two scan codes in a loop, then sets a global flag to 2 upon detecting one.
- `blit_four_bitplane_chunks_to_screen`: Sets the blitter to copy mode with no masking, then loops four times copying chunks of bitplane data from a source pointer to a destination pointer, advancing each by fixed increments and setting the blitter size register from a global word shifted left by 6.
- `advance_bitplane_scroll_counter`: Checks whether a global word is negative; if so it increments a second counter and resets it to zero when it reaches 2, then increments the first word and subtracts 28 from a base address pointer.
- `blit_four_bitplane_pages_with_wait`: Sets blitter masks to all-ones and configures a single source-to-destination copy, then performs four consecutive blits of size 16276 pixels each, advancing the destination by 10240 bytes between each, waiting for blitter completion after the last one by polling bit 6 of the DMA control register.
- `compute_blt_sprite_strip`: Computes sprite strip dimensions and blit parameters from a descriptor structure in a0, handling negative horizontal offsets by clamping against a width limit of 255 pixels, then programs five sequential copper-move BLT passes to render the sprite strip using custom chip registers for control, position, and size.
- `compute_sprite_strip_pointers`: Clamps a start coordinate against 255, computes a sprite strip base address from a global table using a row index scaled by 40 and a column offset derived from another index, then writes four sets of pointer values into a structure at offsets 72 through 88 in a5, stepping each successive set by adding a global stride to the background pointer and 10240 to the sprite strip pointer.
- `interleave_words_into_pairs`: Loops a counter in d0 times, writing the value of d1 followed by a word from each of four source pointers (a1, a2, a3) into three destination buffers (a0, a4, a5), then increments d1 by 2 each iteration.
- `save_custom_registers_and_reenable`: Copies five values from the DMA control, audio control, interrupt enable, and interrupt request registers into global fields, disables DMA and interrupts by writing 32767 to DMACON and INTENA, stores a routine address into a global variable, then writes new constants 34535 and 49192 to re-enable them.
- `restore_saved_custom_registers_2`: Writes 32767 to DMACON and INTENA, then restores four saved values from a global table back into DMACON, ADKCON, INTENA, and INTREQ by setting bit 15 in each and clearing bit 9 of the first.
- `handle_interrupt_with_movem_rte`: Saves all registers, reads INTREQ at offset 30 of custom chips, tests bit 5, and if set increments a global counter, calls another routine, writes 32 to INTREQ, then restores registers and returns via RTE.
- `frag_move_movem_rte`: Short code fragment that copies the top of the stack to the status register, then restores saved registers from the stack, then copies 4063 to a fixed memory address, then returns from the exception.
- `set_copper_list_pointers_and_wait`: Writes four pairs of high and low words from fixed addresses into consecutive global fields, disables DMA by writing 32767 to DMACON, copies a pointer value between two globals, then polls the vertical position register until it reads minus one before loading a copper list address into COP1LCH, clearing COPJMP1, and re-enabling DMA with 34791.
- `store_sprite_pointer_table`: Clears a global counter, waits until the vertical blank bit of VHPOSR is set, then stores the pointer in a0 and three successive pointers each offset by 10240 bytes into a table of four pairs of 16-bit word entries (low word first, high word second), and finally toggles bit 0 of another global flag before returning.
- `select_audio_volume_from_table_2`: Scans a table of up to 128 bytes for the first entry greater than the current value, then clears several global words and loads a byte from another table field.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `dispatch_command_from_selector`: Reads byte at offset 2 of the structure in a6, masks with 15, and branches to different handlers based on whether the value is 0, 1, 2, 12, 14, or 15; returns if none match.
- `branch_on_global_selector_value`: Compares a global word at offset 24614 against the values 1 through 5 and branches to one of three code fragments depending on which value matches, then returns if none match.
- `frag_clr_move_lsr_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `frag_lsl_clr_move_lea_cmp_beq_addq_bra`: Short code fragment that shifts d0 left by 1, then clears d1, then copies the memory at an offset from a6 to d1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d2, then compares d1 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_move_rts_5`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_add_cmpi_bmi_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then adds d0 to the memory at a4, then compares the memory at a4 with 856, then branches if the last result was negative, then copies 856 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_sub_cmpi_bpl_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at a4, then compares the memory at a4 with 113, then branches if the last result was not negative, then copies 113 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `frag_move_rts_9`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_move_andi_rts`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then copies d0 to a fixed memory address, then returns.
- `frag_cmpa_bne_lea_rts`: Short code fragment that compares a6 with an address, then branches if the last result was not zero, then loads the address of a fixed memory address into a4, then returns.
- `frag_cmpa_bne_lea_rts_2`: Short code fragment that compares a6 with an address, then branches if the last result was not zero, then loads the address of a fixed memory address into a4, then returns.
- `frag_cmpa_bne_lea_rts_3`: Short code fragment that compares a6 with an address, then branches if the last result was not zero, then loads the address of a fixed memory address into a4, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `update_audio_playback_state`: Clears a global word, computes a DMA sample offset from a byte index and a running position, then calls another routine three times to set up audio channel parameters for channels 0 through 2.
- `process_dma_entry_from_table`: Reads a 4-byte entry from a table indexed by d1 into a6, extracts a high-nibble index and if nonzero uses it to look up values from two tables (one at a fixed address, one via a3) and writes them into fields of the a6 structure.
- `update_dma_and_registers`: Updates DMA control registers and various memory locations with values from indexed arrays, performs conditional operations based on register states, and calls another routine before returning a word value.
- `open_library_and_load_resources`: Calls another routine, opens a library via exec.OldOpenLibrary using a name from a global pointer and stores the result, then repeatedly calls two helper routines to register resource entries with source addresses and destination sizes before closing the library via exec.CloseLibrary and calling another routine.
- `open_file_and_read_to_buffer`: Opens a file with access mode 1005 using the graphics base pointer stored at a global address, stores the returned handle in another global variable, and if the handle is nonzero reads up to an address bytes into the buffer pointed to by d4 before closing the file.
- `increment_color_register_in_loop`: Loops 32001 times adding 256 to the COLOR00 hardware register each iteration, then separately copies 73 words from a source table into memory at address a fixed address and jumps there; another path opens a library, loads a resource, closes it, and jumps to an address.
- `decompress_bitpacked_byte_stream`: Reads a length word and an XOR mask from the compressed stream, then decodes bytes bit-by-bit using a helper to fetch additional bits when the shift register is exhausted.
- `frag_moveq_jmp`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `dispatch_copy_by_type_code`: Loads 2 into d1 and calls another routine, then compares the type code in d2 against 2 and 3.
- `copy_block_backward_with_offset`: Adds 9 to d1 and advances d2 by 2, then loops backward copying bytes from offset d2 relative to a2 down into the buffer at a2, decrementing a2 each iteration.
- `frag_move_subi_bne_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_move_eor_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `bitstream_shift_loop_refill_from_stack`: Repeats a count in d1: shifts d0 right, refilling from longwords popped via a0 and XORed into d5, accumulating shifted-out bits in d2, then returns.
- `decode_backward_compressed_chunk`: Decodes a backward-compressed chunk into the output buffer pointed to by a2 (computed as a1 plus an offset popped from the stack via a0).
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `dispatch_decompress_by_type_code`: Loads 2 into d1 and calls a bit-reading subroutine, then compares the type code in d2 against 2 and 3.
- `decompress_chunk_backward`: Decompresses a chunk of data backwards into the output buffer pointed to by a2, reading packed bitstream tokens via a depacker bit reader.
- `frag_move_subi_bne_rts_2`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `bk_refill_bit_buffer_3`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_3`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
