# Game 5701 (Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05701). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908382 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 97 of 97 named (0 author symbols), 97 of 97 described (40 by rule, 34 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1199 of 1199 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 512 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3859 of 3859 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9759 |
| code | 14896 |
| data | 550921 |
| padding | 6 |
| unused | 332800 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf:bootblock | 1 | 27 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1811 | 2 |
| logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf | 1 | 547 | 10 |
| logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf | 1 | 986 | 64 |
| logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf | 1 | 481 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf bytes 1024-1536 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: custom-format (non-DOS) disk, 1102 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 589 of the 1201 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 120682 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120682 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: 373 executed PCs whose RAM was overwritten before any snapshot match its bytes 642560-644528: recovered as a unit run at an address
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: 385 executed PCs whose RAM was overwritten before any snapshot match its bytes 1056-9504: recovered as a unit run at an address
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: 393 executed PCs whose RAM was overwritten before any snapshot match its bytes 619520-627136: recovered as a unit run at an address
- 7 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 3 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: bytes 1024-1536 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: 4 logged loads cover 18064 bytes of the image
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 19-33 (bytes 9728-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.64)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 88-116 (bytes 45056-59904) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.67)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 120-651 (bytes 61440-333824) outside the filesystem hold data, not code (opcode density 0.039, entropy 6.03)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 660-1079 (bytes 337920-552960) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.90)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 1225-1254 (bytes 627200-642560) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.53)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 1259-1272 (bytes 644608-651776) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.02)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 1278-1286 (bytes 654336-658944) outside the filesystem hold data, not code (opcode density 0.003, entropy 1.21)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 1293-1302 (bytes 662016-667136) outside the filesystem hold data, not code (opcode density 0.002, entropy 1.26)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 1309-1320 (bytes 670208-676352) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.23)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf: blocks 1340-1340 (bytes 686080-686592) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.66)
- 1 never-loaded region(s), 512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf:bootblock

- `frag_lea_movea_move_cmpa_bne_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a4, then loads the address of a fixed memory address into a2, then copies a2 to a3, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then compares a4 with a0, then branches if the last result was not zero, then jumps to the address in a3.
- `load_two_segments_and_jump`: Sets up two IO requests (command 2 for load) via the DOS structure pointed to by a1, each specifying a different load address and length, stores the request pointer in a global variable, and calls DoIO through the exec base.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words`: This range holds a block of data words rather than executable code; every word decodes as an ori.b immediate-to-data-register form that would write zero to a register, but the bytes are actually static data referenced by address elsewhere in the program.
- `data_table_zero_words`: This range contains twenty-one sixteen-bit words whose value is zero, decoded as ori.b #0 to various data registers; these are no-op operations that leave all registers unchanged.

### logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_movem_bsr_rts`: Short code fragment that jumps to another point in the code, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_table_entry_to_dma_buffer`: Calls another routine that returns a value in d0; if zero, sets a global flag word to one and returns.
- `initialize_resource_pointers_once`: Checks a global flag and returns if already set; otherwise sets the flag, sets bit 1 of the CIA-A Parallel Register, then computes eight pointer values from dimension fields at offsets 4 through 18 of a data table and stores them into global variables, each pointer advancing by one plus the corresponding dimension multiplied by a fixed stride (64, 64, product of two dimensions, 12, 6, or 30).
- `update_audio_and_dma_parameters`: Updates a series of global variables or table entries with new audio register values and pointer-based offsets, while decrementing counters to trigger conditional updates to DMA or graphics-related pointers.
- `update_bitmapped_sprite_attributes`: Updates a pointer-based data structure or table, calculating new offsets and copying byte-sequences from a source buffer to a destination buffer.
- `parse_graphics_command_stream`: Parses a custom bytecode stream to update graphics or DMA-related parameters, such as pointer offsets, or setting bitmasks in a global variable.
- `configure_dma_and_interrupts`: Configures the DMA controller and interrupt enable or disable settings via the custom chip registers.
- `frag_bclr_ori_addi`: Short code fragment that clears bit d2 of the memory at a0, then merges 100 into the memory just below a0 (moving a0 down), then merges 50 into an indexed entry from a4, then adds 0 to an indexed entry from a0, then merges 0 into d0, then merges 1 into d0, then merges 0 into d3.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, btst.l) and then falls through into the code that follows, with no return of its own.

### logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf

- `frag_bsr_move_lea`: Short code fragment that calls another routine, then copies 32767 to a fixed memory address (3 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `init_chipset_and_copy_table`: Probes chip memory via TypeOfMem, sets the chipset base pointer, configures display registers including DMA and CIA for AGA or non-AGA mode, then copies a 1504-byte table from ROM to RAM at a fixed address and jumps to the loaded code.
- `frag_movem_btst_bne_tst_beq_cmpi_bhi_mo`: Short code fragment that saves registers on the stack, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then tests d0, then branches if the last result was zero, then compares d0 with 90, then branches if the comparison was higher (unsigned), then copies d0 to d1, then jumps to another point in the code.
- `programs_cia_timer_registers`: Loads 90 into d1, subtracts it from d0, multiplies d1 by 716, then raises the interrupt priority level to 7 by setting bits in the status register.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `load_scaled_cia_timer`: Waits until a CIA control flag is clear, scales the input by a fixed multiplier with rounding, and writes the high bytes to the timer if they are nonzero.
- `polls_disk_drive_status`: Saves d0-d1, writes two values to the audio divider control register, then toggles bits in the CIA-B parallel register several times while calling a helper routine.
- `frag_bsr_ori_bra`: Short code fragment that calls another routine, then merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `frag_move_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 135 to a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `frag_move_bsr_btst_bne_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 247 to a fixed memory address, then calls another routine, then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then copies 255 to a fixed memory address, then returns.
- `frag_movem_movea_nop_rts`: Short code fragment that saves registers on the stack, then copies 0 to a1, then pauses for one no-operation step (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts_2`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `reads_and_verifies_disk_sectors`: Saves registers d0-d4 and a0-a3, checks bits 5 and 2 of a fixed memory address to confirm the drive is ready, then calls a helper routine.
- `frag_andi_movem_rts_3`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b_2`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra_2`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts_4`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `writes_track_data_to_disk`: Saves d0-d1, checks bits 5, 2, and 3 of a fixed memory address to verify the drive state, then calls a helper routine.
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
- `run_frame_update_loop`: Initializes a frame context by storing a pointer, computing a screen address as base plus a word multiplied by 6144, saving a direction byte, and clearing two flag bytes, then calls an initialization routine through the table.
- `process_input_via_dispatch_loop`: Advances a pointer in a2 by d5 and compares it against a global limit; if below the limit it calls a routine through an offset in a3, restores registers from the stack, and returns.
- `adjust_direction_counter_toggle_bit`: When the signed byte at offset 501 of the structure in a3 equals -1, calls a routine through an offset table entry at decimal 140 from a3.
- `resets_cia_and_decodes_chunks`: Clears then sets bit 0 of the CIA parallel register through a4, busy-waits for 2560 iterations using dbra on d7, then writes several control words to offsets in the structure at a5.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `conditionally_set_byte_flags`: Clears the 16-bit value in d0, loads 3 into d1, and returns immediately when d0 is zero.
- `frag_ori`: Short code fragment that merges 243 into d0, then merges 0 into d0, then merges 1 into d0, then merges 0 into d0 (2 times in a row), then merges 162 into d0, then merges 233 into d0, then merges 162 into d0.
- `initialize_display_hardware_registers`: Saves all registers on the stack, loads a dispatch table address into a3 and the custom chip base into a6, then calls three routines through offsets in the dispatch table.
- `set_trap_vectors_and_flags`: Saves the current trap vector from offset 108 of a3 into a global variable, copies two words from the structure in a6 to offsets 7994 and 7996 of a3 with bit 15 set on each, stores a code pointer at offset 132 of a6, sets word values at offsets 150 and 154 of a6, then replaces the trap vector at offset 108 of a3 with a pointer to another routine.
- `calls_dispatch_table_entries`: Calls ten routines by jumping through function pointers stored at fixed offsets in the table addressed by a3, loading a PC-relative address into a5 between the second call.
- `frag_move_rts_2`: Short code fragment that copies 32767 to the memory at an offset from a6 (2 times in a row), then copies a location in the code to a fixed memory address, then copies a location in the code to the memory at an offset from a6 (2 times in a row), then copies the memory at an offset from a6 to d0, then returns.
- `frag_movem_move_rte`: Short code fragment that saves registers on the stack, then restores saved registers from the stack, then copies 112 to the memory at an offset from a6, then returns from the exception.
- `scans_table_for_entry_type`: Loads a PC-relative address into a0, advances it by 40 bytes, then loops up to sixteen times checking whether the byte at the current pointer equals 3.
- `update_tile_visibility_strip`: Reads a 16-bit index from offset 7998 of the structure in a3 and returns immediately if it equals negative one; otherwise loops sixteen times over a table at PC-relative offset 150 (starting at entry plus 10, stepping by 12 bytes), writing the constant 74 into each word unless the loop counter matches the remaining distance from the index to 16, in which case it writes 255 instead.
- `delay_loop_then_process_tile_state`: Begins with a 65536-iteration delay loop using dbra on d0.
- `increment_decimal_with_carry`: Loops d0 times incrementing a 16-bit BCD counter in d1, handling carry from the lower nibble (when it equals nine) and upper nibble (when it equals nine), resetting each to zero and adding one to the next position on overflow.
- `frag_andi_addi_bra`: Short code fragment that masks d1 with 240, then adds 16 to d1, then jumps to another point in the code.
- `convert_binary_to_decimal_digits`: Increments a word in d1 inside an outer loop controlled by dbra on d0, then extracts four nibbles from d1 over three iterations using lsr and roxr shifts, adds the ASCII offset a fixed address to convert each nibble to a digit character, then checks for leading spaces (8240) and replaces them with zeros or adjusts padding by comparing against the character '0' and rewriting with 8224 fill.
- `frag_ror_move_swap_bra`: Short code fragment that rotates d1 right by 8, then copies 32 to d1, then swaps the halves of d1, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_lea_suba_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then subtracts 8192 from a0, then loads the address of a location in the code into a1, then copies 5599 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `copy_words_with_delay_to_chip_registers`: For 14 iterations, busy-waits with a countdown loop of 28672 iterations, then copies three consecutive words from a source table into chip registers at offsets 38, 3A and 3C, advancing the source pointer by 6 bytes each iteration.
- `copy_words_backwards_to_chip_registers`: For 14 iterations, busy-waits with a countdown loop of 28672 iterations, then copies three words backwards from a source table (using pre-decrement addressing) into chip registers at offsets 36, 3A and 3E, moving the source pointer backward by 6 bytes each iteration.
- `replicate_words_to_spaced_offsets`: Reads 11 words sequentially from a source table and, for each word, writes it to 16 destination locations spaced 12 bytes apart starting at a base address, with a delay loop of 49152 iterations between each write.
- `copy_11_words_to_16_sprite_rows`: Reads 11 words backwards from a table near pc, waits in a delay loop, then writes each word into 16 consecutive sprite row slots spaced 12 bytes apart in chip memory.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 6144 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `render_character_tiles_to_bitmap`: Reads 16 rows of 40 character codes from a buffer pointed to by a5, maps each code through a lookup table near the program counter to find an 8-byte-tall glyph pattern, and copies 8 bytes per glyph into a bitmap at address an address with a source stride of 80 bytes and destination stride of 40 bytes.

### logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels][a].adf

- `init_custom_and_call_init_subroutines`: Saves the current interrupt-enable and DMA-control register values into global storage, disables all interrupts and DMA by writing 32767 to both registers, clears the background color, then calls seven initialization subroutines.
- `vbi_handler_check_joystick`: Saves all registers, sets a6 to the custom chip base, then calls several subroutines including one that updates display and loads bitmap data, initializes a sprite position table, copies block between global buffers, and toggles a counter.
- `frag_lea_moveq_addq_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 38 into d0, then loads 96 into d1, then adds 1 to the memory at a0, then adds 2 to the memory at an offset from a0, then adds 3 to the memory at an offset from a0, then adds 4 to the memory at an offset from a0, then adds d1 to a0, then loops back while counting down d0, then returns.
- `update_display_and_load_bitmap_data`: Checks a flag at offset 426 in the structure pointed to by a5; if zero and bit 14 of a status byte at offset 2 in a6 is clear, it sets several fields in the a6 structure including offsets 64, 68, 80, 84, 88 and clears offset 100.
- `frag_lea_move_clr_subq_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then clears the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 2180 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_moveq_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then loads 0 into d2, then loads 0 into d3, then loads 0 into d4, then loads 0 into d5, then loads 0 into d6, then loads 0 into d7, then returns.
- `frag_move_rts_3`: Short code fragment that copies an address to the memory at an offset from a6, then returns.
- `init_sprite_position_table`: Loops nineteen times building a table of sprite positions in a structure pointed to by a6, writing pairs of long-word coordinates at offsets 80, 76 and 84 and word values at offsets 88 and 68.
- `copy_block_between_global_buffers`: Copies 87 longwords from a source buffer to a destination buffer using post-increment addressing on both pointers, then copies two additional longwords that were saved before the loop.
- `toggle_counter_and_configure_display`: Reads a word from a global variable and stores it at three offsets (2, 6 and 10) in a local structure.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `build_sprite_animation_tables`: Builds three sprite animation tables in memory by writing blitter instruction words with computed source addresses, color registers, and coordinate offsets across 159 entries total using loops over 159, 38, and 21 iterations.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 7599 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (2 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `translate_level_tile_codes`: Reads a sequence of bytes from a global source table at a fixed address, matches each against a lookup table of key-value pairs terminated by 255, and writes the corresponding 16-bit value into a buffer at a fixed address; once the source is exhausted (null byte), it appends an 65535 sentinel.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_move_rts`: Small routine of 2 instructions that copies d1 to (a0)+, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bclr_bset_rts`: Short code fragment that clears bit d1 of the memory at a4, then sets bit d1 of the memory at a4, then returns.
