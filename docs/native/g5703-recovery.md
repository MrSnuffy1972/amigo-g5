# Game 5703 (Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05703). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915056 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 20 raw-word lines |
| Functions named and described | pass, 68 of 68 named (0 author symbols), 68 of 68 described (28 by rule, 35 by the local model) |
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
| Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf:bootblock | 1 | 27 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 788 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 621 | 43 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 79 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 59 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 151 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 580 | 10 |
| Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf bytes 1024-1536 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: custom-format (non-DOS) disk, 1081 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 497 of the 1007 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 120784 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120784 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 182 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 830 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 5 first-run image unit(s) in 1 version group(s); 312 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: bytes 1024-1536 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: 1 logged loads cover 512 bytes of the image
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: 12 track-loaded blocks found in recovered runtime segments and classified through them
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: blocks 15-33 (bytes 7680-17408) outside the filesystem hold data, not code (opcode density 0.018, entropy 3.70)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: blocks 88-116 (bytes 45056-59904) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.67)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: blocks 120-651 (bytes 61440-333824) outside the filesystem hold data, not code (opcode density 0.039, entropy 6.03)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: blocks 660-1079 (bytes 337920-552960) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.90)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: blocks 1210-1210 (bytes 619520-620032) outside the filesystem hold data, not code (opcode density 0.023, entropy 0.49)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: blocks 1212-1213 (bytes 620544-621568) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.66)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: blocks 1298-1302 (bytes 664576-667136) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.18)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf: blocks 1309-1320 (bytes 670208-676352) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.23)
- 1 never-loaded region(s), 512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 24576 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f save Eurosoft][t +3 FSN].adf:bootblock

- `frag_lea_movea_move_cmpa_bne_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a4, then loads the address of a fixed memory address into a2, then copies a2 to a3, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then compares a4 with a0, then branches if the last result was not zero, then jumps to the address in a3.
- `load_chip_code_via_doio`: Issues two consecutive reset (command 2) DoIO requests through the exec library: the first loads a block of length 57344 from chip memory offset a fixed address to address a fixed address and calls that loaded routine, then the second loads a block of length 1024 from chip memory offset 1024 to address a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_display_and_joystick_poll`: Forbids tasks, zeroes chip memory at address a fixed address for the number of longwords returned by an Exec vector, then programs Agnus DMA wait and stop, Denise display control to H-320 mode with 256 colors, and a copper list that sets background color registers and bitplane data modulo/shift values.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code`: Consists entirely of twenty no-op instructions (ori.b with immediate zero to d0), which are actually data words misinterpreted as code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_move_lea`: Short code fragment that pauses for one no-operation step (2 times in a row), then copies 32767 to a fixed memory address (3 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `probe_chip_ram_and_init_hardware`: Raises the processor interrupt priority, switches to a small supervisor stack, then probes for chip RAM at three possible base addresses using the memory-type query and selects the first available region as the blitter destination.
- `frag_movem_btst_bne_tst_beq_cmpi_bhi_mo`: Short code fragment that saves registers on the stack, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then tests d0, then branches if the last result was zero, then compares d0 with 90, then branches if the comparison was higher (unsigned), then copies d0 to d1, then jumps to another point in the code.
- `write_cia_timer_low_byte`: Subtracts a constant from the input in d0, multiplies that constant by 716 to form a value, then writes the low byte of that value to the CIA timer A low register and the high byte to the timer A high register with interrupts disabled.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `load_scaled_cia_timer`: Waits until bit 0 of the CIA control register is clear, then multiplies the input word in d0 by 46918 with rounding via adding 32768, and if the resulting high word is nonzero writes its two bytes to the timer A low and high registers with interrupts disabled.
- `reset_disk_and_wait_motor`: Writes to the ADKCON register, pulses the CIA B data register through several values to reset the floppy drive, calls a delay routine, then checks bit 2 of the CIA A peripheral data register.
- `frag_bsr_ori_bra`: Short code fragment that calls another routine, then merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `frag_move_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 135 to a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `frag_move_bsr_btst_bne_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 247 to a fixed memory address, then calls another routine, then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then copies 255 to a fixed memory address, then returns.
- `frag_movem_movea_ori_rts`: Short code fragment that saves registers on the stack, then copies 0 to a1, then merges 8 into the condition codes, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts_2`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `verify_disk_sector_header`: Checks bits 5 and 2 of the CIA A peripheral data register to confirm drive readiness, then calls a routine that reads disk sectors into a buffer.
- `frag_andi_movem_rts_3`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b_2`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra_2`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts_4`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `read_disk_track_with_retry`: Checks bits 5, 2, and 3 of the CIA A peripheral data register for drive readiness.
- `frag_andi_movem_rts_5`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `fill_track_buffer_with_sync`: Fills a buffer with 371 words of alternating pattern 43690 (hex AAAA), then writes a sync marker consisting of two copies of value 18065 followed by value 17577.
- `frag_movem_btst_beq_bsr_bra`: Short code fragment that saves registers on the stack, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bset_move_movem_rts`: Short code fragment that sets bit 2 of a fixed memory address, then copies 0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_move_btst_beq_bclr_bra`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies d0 to a fixed memory address, then tests bit 0 of d0, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_lsr_sub_beq_bmi_bsr_subq_bne`: Short code fragment that sets bit 2 of a fixed memory address, then shifts d0 right by 1, then shifts d1 right by 1, then subtracts d1 from d0, then branches if the last result was zero, then branches if the last result was negative, then calls another routine, then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_addq_bne_movem_rts`: Short code fragment that calls another routine, then adds 1 to d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `set_disk_control_bits_one`: Reads the CIA B peripheral data register, clears bits 1 and 0, then sets bit 0, leaving the low two control bits as binary 01.
- `set_disk_control_bits_three`: Reads the CIA B peripheral data register, sets bit 1 and clears bit 0, then sets bit 0, leaving the low two control bits as binary 11.
- `start_disk_dma_transfer`: Clears pending interrupt requests, stores the DMA pointer from a0 and sync word from d1, programs audio and disk control registers, then writes a length value derived from d0 with bit 15 set to the disk length register.
- `start_disk_dma_with_helper`: Clears a specific interrupt request bit, stores the DMA pointer from a0, programs disk length and DMA control registers, then writes a length value derived from d0 with bits 15 and 14 set.
- `unpack_interleaved_bit_pairs`: Loops over a block of words specified by a count in d0, reading each word from the source buffer at a1.
- `encode_bit_pairs_in_place`: Loops over a block of words in place at a0, carrying the masked low bit of the previous word forward.
- `interleave_bit_fields`: Loops over two input buffers pointed to by a0 and a2 (offset into the same region), reading one word from each.
- `frag_movem_move_andi_asl_or_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 to d1, then copies the memory at an offset from a0 to d0, then masks d0 with an address, then masks d1 with an address, then shifts d1 left by 1, then merges d1 into d0, then restores saved registers from the stack, then returns.
- `compute_xor_checksum_longwords`: XORs every longword in a block pointed to by a0 together, iterating (d0 divided by 4) times starting from zero.
- `initialize_disk_drive_state`: Saves all registers, stores the source pointer from a0 at offset 490 of its own data area, computes a destination address by multiplying d1 by 6144 and adding to a1, storing the result at offset 494.
- `step_disk_position_callback`: Adds a stride value from d5 to an address pointer in a2 and compares against a global limit; if below, it calls a function through a pointer at offset 366 of the structure in a3.
- `adjust_disk_step_direction`: Compares a byte at offset 501 of the structure in a3 against 255; if equal, it calls a function through a pointer at offset 140.
- `reset_cia_and_decode_chunks`: Clears then sets bit 0 of the CIA parallel register through a4, busy-waits for 2560 iterations using dbra on d7, then writes several control words to offsets in the structure at a5.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `conditionally_set_cia_port_bits`: Clears d0, loads 3 into d1, and tests d0; when d0 is zero it sets bit 3, sets bit 7, clears bit 3, then sets bit 3 of the byte at a4 (the CIA parallel register) before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_jsr_move_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then copies a fixed memory address to a fixed memory address, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decompress_bitstream_to_chip_buffer`: Decodes a compressed bitstream into a chip-RAM output buffer starting at address a fixed address, reading packed data from a table pointed to by a0 and writing decompressed bytes backward through the output pointer in a2.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_jsr`: Short code fragment that saves registers on the stack, then copies 65538 to d1, then copies 20052 to d0, then calls another routine.
- `install_coplist_and_load_sprite_rows`: Copies 52 bytes from a table at offset 51 into the buffer in a3 using a loop, then scans chip RAM starting at address a fixed address for a longword equal to a fixed address.
- `set_coplist_and_blit_sprite_rows`: Stores the longword at offset 38 of the structure in a4 into the copilot list high register, clears the copilot jump register, then calls an OS library function at offset -210 with the buffer in a3 as argument.
- `frag_move_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decode_arithmetic_bitstream`: Reads a bitstream from a packed data source pointed to by a stack entry, using a bit-refill helper routine whenever the shift register empties.
- `read_byte_shift_and_store`: Pops a longword from the stack into d0, extracts its low byte into d7, stores that word at the address in a5, sets the extend flag via a condition code write of sixteen, and rotates d0 right by one before returning.
- `shift_bits_and_call_helper`: Loops a count from d1, shifting d0 right by one each iteration and calling another routine when d0 reaches zero, accumulating shifted-in bits into d2 via addx.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_jsr_ori`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then calls another routine, then merges 0 into d0.
- `frag_clr_jsr_ori`: Short code fragment that clears d0, then calls another routine, then merges 0 into d0.
- `init_coplist_and_audio_channels`: Clears chip memory at a fixed address, waits for DMA idle, writes a COP list and audio channel parameters into chip RAM, then sets display window and copper registers and enables blitter/DMA. Enters a vertical-blank wait loop that counts frames; every third frame it rotates a table of word entries by four bytes downward.
- `frag_clr_move_bclr_rts`: Short code fragment that clears a fixed memory address (5 times in a row), then copies 15 to a fixed memory address, then clears bit 1 of a fixed memory address, then returns.
- `initialize_sprite_audio_channels`: Initializes three sprite data structures by copying values from source tables, computing offsets via division and multiplication, setting up audio channel registers in hardware address space with length 256 and zero volume/period, assigning bitmap pointers scaled by a left-shift factor of 6, and populating per-sprite fields including flags and dimension bytes across a loop of three iterations with stride 74.
- `update_audio_channel_registers`: Checks a global counter and reloads four channel parameter tables when it expires, calling helpers to parse each table.
- `parse_dma_sound_command`: Reads a two-byte command from a data buffer indexed by an offset stored at offset 40 of the structure in a0, resets several fields to zero, stores bytes from the command into offsets 8, 9, and 31, then enables a DMA channel by setting the corresponding bit in DMACON.
- `process_channel_event_queue`: Reads event bytes from a command queue pointed to by offset 18 of the structure in a0, dispatching on opcodes: for opcode 224 it sets an audio DMA channel bit in DMACON (a fixed address) and loads a voice descriptor (address, length, period, volume) from a table into a playback slot at offset 60; for opcode 227 it stores the event byte at offset 43 and advances the queue pointer.
- `process_audio_channel_event`: Processes one event for an audio channel by enabling the corresponding DMA bit in DMACON, loading frequency and volume from a data table into the channel structure at offsets 60 through 72, then advancing through a command byte stream where specific marker bytes trigger multi-word writes or further DMA enable bits.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
