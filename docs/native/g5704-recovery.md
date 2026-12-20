# Game 5704 (Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05704). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915056 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 20 raw-word lines |
| Functions named and described | pass, 68 of 68 named (0 author symbols), 68 of 68 described (23 by rule, 24 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1061 of 1062 (99.91%) |
| Recovered without load address (counted in proof 1, flagged) | 512 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2327 of 2331 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 8090 |
| code | 10692 |
| data | 549636 |
| padding | 14 |
| unused | 346624 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf:bootblock | 1 | 27 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 788 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 621 | 43 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 79 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 59 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 151 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 580 | 10 |
| Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf bytes 1024-1536 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: custom-format (non-DOS) disk, 1081 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 497 of the 1007 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 120784 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120784 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 182 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 830 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 5 first-run image unit(s) in 1 version group(s); 312 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: bytes 1024-1536 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: 1 logged loads cover 512 bytes of the image
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: 12 track-loaded blocks found in recovered runtime segments and classified through them
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: blocks 15-33 (bytes 7680-17408) outside the filesystem hold data, not code (opcode density 0.018, entropy 3.70)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: blocks 88-116 (bytes 45056-59904) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.67)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: blocks 120-651 (bytes 61440-333824) outside the filesystem hold data, not code (opcode density 0.039, entropy 6.03)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: blocks 660-1079 (bytes 337920-552960) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.90)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: blocks 1210-1210 (bytes 619520-620032) outside the filesystem hold data, not code (opcode density 0.023, entropy 0.49)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: blocks 1212-1213 (bytes 620544-621568) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.66)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: blocks 1298-1302 (bytes 664576-667136) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.18)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf: blocks 1309-1320 (bytes 670208-676352) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.23)
- 1 never-loaded region(s), 512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 24576 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN][a].adf:bootblock

- `frag_lea_movea_move_cmpa_bne_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a4, then loads the address of a fixed memory address into a2, then copies a2 to a3, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then compares a4 with a0, then branches if the last result was not zero, then jumps to the address in a3.
- `load_and_jump_to_code`: Sets up two Exec IO requests: the first loads 57344 bytes of data from chip memory address a fixed address into fast memory at a fixed address, then calls that loaded code; the second loads 1024 bytes from chip memory address 1024 into fast memory at a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_chipset_and_main_loop`: Forbids tasks, zeroes chip memory starting at address a fixed address, then writes a long table of copper-list values into chipset registers and sets up display window, DMA, and coprocessor pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `is_data_table_not_code`: Consists entirely of twenty no-op instructions that OR zero into data registers, changing nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_move_lea`: Short code fragment that pauses for one no-operation step (2 times in a row), then copies 32767 to a fixed memory address (3 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `allocate_chip_and_init_hardware`: Calls TypeOfMem for three chip memory regions, selects the largest available base address, programs CIA and blitter registers, copies a 1536-long word table to a buffer, then patches NOP instructions with trap vectors and jumps to the copied code.
- `frag_movem_btst_bne_tst_beq_cmpi_bhi_mo`: Short code fragment that saves registers on the stack, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then tests d0, then branches if the last result was zero, then compares d0 with 90, then branches if the comparison was higher (unsigned), then copies d0 to d1, then jumps to another point in the code.
- `set_cia_timer_and_check_flag`: Computes a timer reload value by subtracting d0 from 90 and multiplying the result by 716, then stores the low byte to the CIA-A timer low register and the high byte to the CIA-A timer high register after raising the interrupt priority to level 7.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `load_scaled_cia_timer`: Waits until a CIA control flag is clear, scales the input by a fixed multiplier with rounding, and writes the high bytes to the timer if they are nonzero.
- `poll_disk_and_joystick_buttons`: Configures the audio control register, then toggles the disk drive motor through CIA-B port B writes.
- `frag_bsr_ori_bra`: Short code fragment that calls another routine, then merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `frag_move_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 135 to a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `frag_move_bsr_btst_bne_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 247 to a fixed memory address, then calls another routine, then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then copies 255 to a fixed memory address, then returns.
- `frag_movem_movea_ori_rts`: Short code fragment that saves registers on the stack, then copies 0 to a1, then merges 8 into the condition codes, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts_2`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `read_and_verify_disk_sector`: Checks CIA-A parallel register bits for disk readiness and write-protect status, then calls a helper before looping up to four times to read a sector via DMA.
- `frag_andi_movem_rts_3`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b_2`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra_2`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts_4`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `retry_disk_read_with_timeout`: Tests three bits of the CIA-A parallel register for disk readiness conditions, calls a helper, then loops up to four times decrementing d1.
- `frag_andi_movem_rts_5`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `fill_track_buffer_with_sync`: Fills a buffer of about three hundred seventy-two words with an alternating bit pattern, then writes a sync marker and a header and calls helpers to finish.
- `frag_movem_btst_beq_bsr_bra`: Short code fragment that saves registers on the stack, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bset_move_movem_rts`: Short code fragment that sets bit 2 of a fixed memory address, then copies 0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_move_btst_beq_bclr_bra`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies d0 to a fixed memory address, then tests bit 0 of d0, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_lsr_sub_beq_bmi_bsr_subq_bne`: Short code fragment that sets bit 2 of a fixed memory address, then shifts d0 right by 1, then shifts d1 right by 1, then subtracts d1 from d0, then branches if the last result was zero, then branches if the last result was negative, then calls another routine, then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_addq_bne_movem_rts`: Short code fragment that calls another routine, then adds 1 to d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `set_disk_control_bits_one`: Clears the two low control bits of a CIA port, sets the lowest bit and calls a helper.
- `set_disk_control_bits_three`: Sets the two low control bits of a CIA port to one and calls a helper.
- `start_disk_dma_transfer`: Writes a DMA pointer and length, waits for a request bit, then programs the sync word and DMA control registers to start a transfer.
- `start_disk_dma_with_helper`: Waits for a request bit, writes DMA control and length values, stores a pointer and calls a helper.
- `unpack_interleaved_bit_pairs`: Splits each 16-bit word of an input block into two outputs, each holding alternating bit positions from the source word.
- `encode_bit_pairs_in_place`: Walks a block of words, combining each masked word with the bit carried from the previous one, and rewrites the block in place.
- `interleave_bit_fields`: Merges two masked input streams into one output by shifting the bits of the first into the upper positions and OR-ing in the second, word by word.
- `frag_movem_move_andi_asl_or_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 to d1, then copies the memory at an offset from a0 to d0, then masks d0 with an address, then masks d1 with an address, then shifts d1 left by 1, then merges d1 into d0, then restores saved registers from the stack, then returns.
- `compute_xor_checksum_longwords`: XORs every longword in a block together, using a count derived from the input length, and returns the combined result with alternating bits masked.
- `run_timed_direction_sequence`: Initializes a state structure with a starting pointer, a calculated target address derived from a 16-bit value multiplied by 6144, and a step counter, then calls an initialization routine via the structure.
- `poll_joystick_direction_with_timeout`: Loops calling a routine through a jump table at offset 230 of the structure in a3, checking a byte flag at offset 502 and toggling bit 2 of the CIA parallel register.
- `decrement_timer_with_direction_control`: Checks if a byte at offset 501 of the structure in a3 equals -1 and calls a routine through offset 140 if so.
- `reset_cia_and_decode_chunks`: Clears then sets bit 0 of the CIA parallel register through a4, busy-waits for 2560 iterations using dbra on d7, then writes several control words to offsets in the structure at a5.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `conditionally_set_byte_flags`: Clears the 16-bit value in d0, loads 3 into d1, and returns immediately when d0 is zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_jsr_move_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then copies a fixed memory address to a fixed memory address, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decode_bitstream_to_chip_memory`: Decodes a compressed bitstream into chip memory at address a fixed address by reading 1-bit flags via the depacker bit reader to select between literal bytes (read 3 or 8 bits at a time and stored directly) and back-references (a 2-bit type selects length, then an offset is read and matching bytes are copied from earlier in the output buffer).
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_jsr`: Short code fragment that saves registers on the stack, then copies 65538 to d1, then copies 20052 to d0, then calls another routine.
- `install_coplist_and_load_sprites`: Copies a value into two words at offsets 34 and 38 of a table pointed to by a0, then copies bytes from that table into the buffer in a3 using a loop of 52 iterations.
- `set_coplist_and_blit_sprites`: Writes a longword from offset 38 of the structure in a4 to the copilot instruction fetch register, clears the copilot wait register, then calls an OS library function at offset -210 with a string pointer in a1 and returns.
- `frag_move_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decompress_lz_tiles_to_chip`: Reads packed bitstream data from a source table, decodes it using a two-level scheme where a three-bit prefix selects between a literal byte and an extended match descriptor, then writes decoded bytes into chip memory through a pointer.
- `extract_bit_and_set_carry`: Pops a long from the stack into d0, copies its low byte to d7, stores that word to the address in a5, sets the Amiga status register to 16, and rotates d0 right through extended to produce a carry flag before returning.
- `decompress_and_copy_to_chip`: Counts bits by shifting d0 right and calling a helper to extract each bit into d2 over a loop controlled by d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_jsr_ori`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then calls another routine, then merges 0 into d0.
- `frag_clr_jsr_ori`: Short code fragment that clears d0, then calls another routine, then merges 0 into d0.
- `init_display_and_main_loop`: Clears chip memory at 60000, writes a COP1 instruction table starting at 55000 with display and color values, sets DIWSTRT/DIWSTOP/DDFSTRT/DDFSTOP/BPLCON0 for display geometry, loads the coprocessor list pointer into COP1LCH, enables blitter DMA via DMACON, then enters a vertical-blank wait loop that rotates three word entries in a small table every third frame and calls subroutines each iteration.
- `frag_clr_move_bclr_rts`: Short code fragment that clears a fixed memory address (5 times in a row), then copies 15 to a fixed memory address, then clears bit 1 of a fixed memory address, then returns.
- `initialize_sprite_audio_channels`: Initializes three sprite data structures by copying values from source tables, computing offsets via division and multiplication, setting up audio channel registers in hardware address space with length 256 and zero volume/period, assigning bitmap pointers scaled by a left-shift factor of 6, and populating per-sprite fields including flags and dimension bytes across a loop of three iterations with stride 74.
- `update_audio_channel_registers`: Checks a global counter and reloads four channel parameter tables when it expires, calling helpers to parse each table.
- `parse_dma_sound_command`: Reads a two-byte command from a data buffer indexed by an offset stored at offset 40 of the structure in a0, resets several fields to zero, stores bytes from the command into offsets 8, 9, and 31, then enables a DMA channel by setting the corresponding bit in DMACON.
- `process_audio_event_stream`: Reads opcode bytes from a stream pointed to by offset 18 with index at offset 50 in the structure passed in a0, dispatching on values such as 224, 225, 226, 227, and 232.
- `process_audio_channel_event`: Processes one event for an audio channel by enabling a DMA channel via the DMACON register, loading period and length parameters from a table indexed by a channel descriptor byte, then scanning an event data stream for command bytes that set volume registers or trigger further DMA operations.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
