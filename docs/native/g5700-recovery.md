# Game 5700 (Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05700). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908382 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 97 of 97 named (0 author symbols), 97 of 97 described (40 by rule, 35 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1199 of 1199 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 512 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3859 of 3859 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9759 |
| code | 14896 |
| data | 550409 |
| padding | 6 |
| unused | 333312 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf:bootblock | 1 | 27 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1811 | 2 |
| logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf | 1 | 547 | 10 |
| logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf | 1 | 986 | 64 |
| logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf | 1 | 481 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf bytes 1024-1536 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: custom-format (non-DOS) disk, 1101 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 589 of the 1201 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 120682 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120682 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: 373 executed PCs whose RAM was overwritten before any snapshot match its bytes 642560-644528: recovered as a unit run at an address
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: 385 executed PCs whose RAM was overwritten before any snapshot match its bytes 1056-9504: recovered as a unit run at an address
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: 393 executed PCs whose RAM was overwritten before any snapshot match its bytes 619520-627136: recovered as a unit run at an address
- 7 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 3 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: bytes 1024-1536 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: 4 logged loads cover 18064 bytes of the image
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: blocks 19-33 (bytes 9728-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.64)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: blocks 88-116 (bytes 45056-59904) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.67)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: blocks 120-651 (bytes 61440-333824) outside the filesystem hold data, not code (opcode density 0.039, entropy 6.03)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: blocks 660-1079 (bytes 337920-552960) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.90)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: blocks 1225-1254 (bytes 627200-642560) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.53)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: blocks 1259-1272 (bytes 644608-651776) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.02)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: blocks 1278-1286 (bytes 654336-658944) outside the filesystem hold data, not code (opcode density 0.003, entropy 1.21)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: blocks 1293-1302 (bytes 662016-667136) outside the filesystem hold data, not code (opcode density 0.002, entropy 1.26)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf: blocks 1309-1320 (bytes 670208-676352) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.23)
- 1 never-loaded region(s), 512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf:bootblock

- `frag_lea_movea_move_cmpa_bne_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a4, then loads the address of a fixed memory address into a2, then copies a2 to a3, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then compares a4 with a0, then branches if the last result was not zero, then jumps to the address in a3.
- `load_and_jump_to_code`: Sets up two IO requests via the system library: the first loads a file into memory at offset 57344 with length an address, then calls that loaded code; after it returns, sets up a second IO request to load another file into memory at offset 16384 with length 1024 and calls it.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_misidentified_data_words`: Consists entirely of zero-immediate OR instructions that change no register, indicating this range is a data table decoded as code rather than executable logic.
- `contains_misidentified_data_words_2`: Comprises twenty-one identical no-op OR instructions to data register zero, representing data words that were incorrectly disassembled as code.

### logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_movem_bsr_rts`: Short code fragment that jumps to another point in the code, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `select_and_copy_data_entry`: Calls another routine to obtain an index; if nonzero, masks the index to 8 bits, subtracts 1, multiplies by 6, and uses it as an offset into a table in a global variable.
- `init_level_data_pointers`: If a guard flag is zero, sets it to one, sets bit 1 of CIAA_PRA, then computes and stores eight pointers into a data block by walking through sub-tables using stride values read from the block header (strides of 64, width times height, 12, 6, and 30 bytes per entry).
- `update_audio_and_dma_parameters`: Updates a series of global variables or table entries with new audio register values and pointer-based offsets, while decrementing counters to trigger conditional updates to DMA or graphics-related pointers.
- `update_bitmapped_sprite_attributes`: Updates a pointer-based data structure or table, calculating new offsets and copying byte-sequences from a source buffer to a destination buffer.
- `parse_graphics_command_stream`: Parses a custom bytecode stream to update graphics or DMA-related parameters, such as pointer offsets, or setting bitmasks in a global variable.
- `configure_dma_and_interrupts`: Configures the DMA controller and interrupt enable or disable settings via the custom chip registers.
- `frag_bclr_ori_addi`: Short code fragment that clears bit d2 of the memory at a0, then merges 100 into the memory just below a0 (moving a0 down), then merges 50 into an indexed entry from a4, then adds 0 to an indexed entry from a0, then merges 0 into d0, then merges 1 into d0, then merges 0 into d3.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, btst.l) and then falls through into the code that follows, with no return of its own.

### logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf

- `frag_bsr_move_lea`: Short code fragment that calls another routine, then copies 32767 to a fixed memory address (3 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `bootstrap_load_and_configure_system`: Raises the interrupt priority to 7, sets up a supervisor stack, then calls TypeOfMem three times via the exec library to probe chip RAM availability at addresses a fixed address, a fixed address, and a fixed address.
- `frag_movem_btst_bne_tst_beq_cmpi_bhi_mo`: Short code fragment that saves registers on the stack, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then tests d0, then branches if the last result was zero, then compares d0 with 90, then branches if the comparison was higher (unsigned), then copies d0 to d1, then jumps to another point in the code.
- `sets_cia_timer_interval`: Computes a value by subtracting a constant from an input, multiplies it, and writes the low and high bytes to CIA timer A hi/lo registers after raising the interrupt priority.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `load_scaled_cia_timer`: Waits until a CIA control flag is clear, scales the input by a fixed multiplier with rounding, and writes the high bytes to the timer if they are nonzero.
- `polls_disk_drive_status`: Configures the audio divider control and CIA-B parallel port, calls a helper routine, then polls CIA-A bit 2 in a loop that decrements a counter.
- `frag_bsr_ori_bra`: Short code fragment that calls another routine, then merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `frag_move_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 135 to a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `frag_move_bsr_btst_bne_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 247 to a fixed memory address, then calls another routine, then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then copies 255 to a fixed memory address, then returns.
- `frag_movem_movea_nop_rts`: Short code fragment that saves registers on the stack, then copies 0 to a1, then pauses for one no-operation step (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts_2`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `verifies_disk_sector_checksum`: Checks two bits in CIA-A port register, calls a helper, then loops up to four times searching for sync markers.
- `frag_andi_movem_rts_3`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b_2`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra_2`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts_4`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `reads_disk_track_data`: Tests three bits in CIA-A port register and exits if any condition fails, otherwise calls a helper and loops up to four times.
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
- `initialize_and_run_disk_driver`: Saves all registers, sets up a local control block with source pointer, computed destination address (base plus track times 6144), initial sector number, and zeroed status fields.
- `process_disk_with_status_polling`: Adds a value in d5 to a2 and compares against a limit; if below, calls a routine through a3 at offset 458 and returns after restoring registers.
- `adjust_disk_step_direction`: Checks if the byte at offset 501 of the structure in a3 equals -1, and if so calls a function pointer at offset 140 of that structure.
- `resets_cia_and_decodes_chunks`: Clears then sets bit 0 of the CIA register pointed to by a4 and busy-waits for 2560 iterations.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `conditionally_set_byte_flags`: Clears the 16-bit value in d0, loads 3 into d1, and returns immediately when d0 is zero.
- `frag_ori`: Short code fragment that merges 243 into d0, then merges 0 into d0, then merges 1 into d0, then merges 0 into d0 (2 times in a row), then merges 162 into d0, then merges 233 into d0, then merges 162 into d0.
- `call_three_init_subroutines`: Saves all registers on the stack, loads its own address into a3 and the custom chip base into a6, then calls three subroutines through offsets 46, 126, and 172 of the table at a3.
- `saves_state_and_installs_handler`: Copies values from two structures into offsets in the structure at a3, sets sentinel values at offsets 150 and 154 of the structure at a6, ORs bit 15 into saved words, stores a code address at offset 132, and replaces a global function pointer with another routine's address before returning.
- `dispatches_vector_table_calls`: Calls ten routines sequentially through offsets in the jump table pointed to by a3, loading a5 with a PC-relative address between the second and third calls.
- `frag_move_rts_2`: Short code fragment that copies 32767 to the memory at an offset from a6 (2 times in a row), then copies a location in the code to a fixed memory address, then copies a location in the code to the memory at an offset from a6 (2 times in a row), then copies the memory at an offset from a6 to d0, then returns.
- `frag_movem_move_rte`: Short code fragment that saves registers on the stack, then restores saved registers from the stack, then copies 112 to the memory at an offset from a6, then returns from the exception.
- `scans_for_marker_byte`: Loads a PC-relative base address, then loops up to sixteen times stepping by 41 bytes each iteration, comparing each target byte against the value 3.
- `scan_table_for_active_entries`: Reads a word at offset 7998 of the structure in a3; if not -1, it loads a table pointer and loops up to 16 times writing either 74 or 255 into each entry spaced 12 bytes apart.
- `delay_loop_then_dispatch_action`: First performs a busy-wait delay by decrementing a 16-bit counter with dbra.
- `increment_bcd_counter_and_format`: Takes a count in d0 and increments a BCD-like value in d1 that many times, handling carry from nibble to nibble when a digit reaches 9.
- `frag_andi_addi_bra`: Short code fragment that masks d1 with 240, then adds 16 to d1, then jumps to another point in the code.
- `convert_binary_to_decimal_digits`: Increments a BCD-like accumulator in d1 and loops with dbra over d0.
- `frag_ror_move_swap_bra`: Short code fragment that rotates d1 right by 8, then copies 32 to d1, then swaps the halves of d1, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_lea_suba_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then subtracts 8192 from a0, then loads the address of a location in the code into a1, then copies 5599 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `copy_words_with_delay_to_chip`: For 14 iterations, busy-waits with a countdown loop of 28672 iterations, then copies three consecutive words from a source table into chip memory at offsets 3055c, 30560 and 30564 spaced 4 bytes apart.
- `copy_words_backwards_to_chip`: For 14 iterations, busy-waits with a countdown loop of 28672 iterations, then copies three words backwards from a source table into chip memory at offsets 3055c, 30560 and 30564 using pre-decrement addressing.
- `replicate_words_to_spaced_offsets`: Reads 11 words sequentially from a source table near the program counter and, for each word, writes it to 16 consecutive offsets spaced 12 bytes apart in chip memory starting at offset 3055c.
- `replicate_words_backwards_to_offsets`: Reads 11 words backwards from a source table near the program counter and, for each word, writes it to 16 consecutive offsets spaced 12 bytes apart in chip memory starting at offset 3055c.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 6144 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `render_char_tiles_to_bitmap`: Reads 16 rows of 40 character codes from the buffer in a5, maps each code by searching a 40-entry lookup table for a match, then copies 8 bytes of glyph data per character into a bitmap at address 52000 with source stride 80 and destination stride 40.

### logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][f AGA SR][t +2 Angels].adf

- `save_state_and_initialize_hardware`: Saves all registers, stores the current vector table address and custom chip INTENA and DMACON values into global variables with bit 15 set.
- `vblank_interrupt_handler`: Saves all data and address registers, loads the custom chip base into a6, calls five subroutines for display and input processing, then tests bit 10 of the joystick control register at custom offset 22; if set it calls one more subroutine.
- `frag_lea_moveq_addq_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 38 into d0, then loads 96 into d1, then adds 1 to the memory at a0, then adds 2 to the memory at an offset from a0, then adds 3 to the memory at an offset from a0, then adds 4 to the memory at an offset from a0, then adds d1 to a0, then loops back while counting down d0, then returns.
- `update_display_and_load_tiles`: Checks a flag at offset 426 of the structure in a5 and bit 14 of a status byte; if clear, initializes display registers in a6 including offsets 64, 68, 80, 84, 88 and 100.
- `frag_lea_move_clr_subq_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then clears the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 2180 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_moveq_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then loads 0 into d2, then loads 0 into d3, then loads 0 into d4, then loads 0 into d5, then loads 0 into d6, then loads 0 into d7, then returns.
- `frag_move_rts_3`: Short code fragment that copies an address to the memory at an offset from a6, then returns.
- `init_bitplane_scroll_tables`: Loops 20 times building scroll or parallax offset tables for four bitplanes, writing x and y coordinate pairs into a work structure at offsets 68 through 102 relative to a6.
- `copy_block_between_addresses`: Saves two words from a source address, then copies 87 longwords from the source to a destination address using post-increment on both pointers.
- `toggle_and_set_display_mode`: Reads a global word value and stores it at three offsets (2, 6, 10) of a local structure.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (addq.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `build_display_tables`: Initializes three display-related tables by writing hardware register values into them.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 7599 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (2 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `translate_keycode_table`: Reads a null-terminated sequence of bytes from a global source, maps each byte through a lookup table of key-code pairs into 16-bit values stored at a work buffer, terminates that buffer with a sentinel value of negative one, then converts each 16-bit entry in the buffer through a range-based formula (multiplying by four and adding an offset per range) into a second output buffer terminated by another sentinel.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_move_rts`: Small routine of 2 instructions that copies d1 to (a0)+, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bclr_bset_rts`: Short code fragment that clears bit d1 of the memory at a4, then sets bit d1 of the memory at a4, then returns.
