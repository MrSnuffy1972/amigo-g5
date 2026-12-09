# Game 5627 (Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05627). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2715216 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 137 of 137 named (0 author symbols), 137 of 137 described (55 by rule, 46 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1016 of 1016 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2560 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2788 of 2788 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 108766 |
| code | 12664 |
| data | 2588139 |
| padding | 15 |
| unused | 5632 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf:bootblock | 1 | 53 | 2 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf boot-block load | 1 | 556 | 39 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf boot-block load | 1 | 374 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1231 | 46 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 90 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 144 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 227 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 99 | 5 |
| Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf bytes 5632-8192 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf: custom-format (non-DOS) disk, 1739 non-empty blocks: matched against track-loaded segments
- Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 2 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 3 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf: the boot block reads 108544 bytes from disk offset 792576 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500-unpk00): 706 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 82 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 50 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 138 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf: bytes 5632-8192 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate, 1 address+address
- Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf: 3 logged loads cover 115712 bytes of the image
- Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Leander (1991)(Psygnosis)[cr Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf: blocks 19-19 (bytes 9728-10240) outside the filesystem hold data, not code (opcode density 0.020, entropy 0.57)
- 1 never-loaded region(s), 2560 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 2576896 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf:bootblock

- `load_and_execute_game_code`: Sets up an IO request for a file load operation targeting memory at address 70000, then attempts to allocate chip memory in three decreasing sizes (an address, an address, and an address bytes) using exec.AllocMem.
- `frag_move_bra`: Short code fragment that copies 384 to a fixed memory address, then copies 0 to a fixed memory address, then jumps to another point in the code.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf boot-block load

- `frag_cmpi_beq_bra`: Short code fragment that compares d1 with 5, then branches if the last result was zero, then compares d1 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `store_buffer_params_and_call`: Stores the address in a0 into a global pointer, sets a second global to that address plus 4194, stores 4096 and 5632 into two other globals, then calls a sub-routine and returns.
- `frag_movea_bset_bclr_btst_bne_rts`: Short code fragment that copies a fixed memory address to a6, then sets bit 3 of a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bset_movea_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies a fixed memory address to a6, then returns.
- `poll_disk_drive_ready`: Calls another routine, then sets bit 1 of the CIA secondary port B register.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (asr.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `seek_and_read_disk_track`: Seeks the floppy drive to a target track by stepping the head one track at a time with delay loops, sets the disk side via CIA-B bit 2, then programs the Amiga custom chip DMA registers and waits for the data-request interrupt.
- `frag_move_and_lsl_or_rts_bra`: Short code fragment that copies the memory at a3 (advancing a3) to d4, then copies the memory at a3 (advancing a3) to d5, then masks d4 with d2, then masks d5 with d2, then shifts d4 left by 1, then merges d4 into d5, then returns, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `frag_ori_asr_bne_jsr_rts`: Short code fragment that merges 191 into d6, then shifts d1 right by 8, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_move_nop_movea_cmpa_bne_jmp`: Short code fragment that copies 20085 to a fixed memory address, then pauses for one no-operation step, then copies an address to a0, then copies 23702 to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a0 with an address, then branches if the last result was not zero, then copies 24806 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_movem_cmpi_beq_bra`: Short code fragment that saves registers on the stack, then compares d1 with 5, then branches if the last result was zero, then compares d1 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_addi`: Short code fragment that copies a0 to a fixed memory address, then copies 4096 to a fixed memory address, then copies a0 to d7, then adds 4258 to d7, then copies d7 to a fixed memory address, then copies 5632 to a fixed memory address.
- `frag_bsr_movem_clr_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then clears d0, then returns.
- `compare_descriptor_and_load_params`: Stores a1 into a global pointer at offset 22, then computes a table base by subtracting 4258 from the value at offset 18.
- `wait_vpos_and_reset_disk`: Advances a counter in d0 and pointer in a2 by 4 each iteration until the counter reaches 80, then copies the vertical beam position from VHPOSR bits into COLOR00 for a border flash effect and waits until bit 7 of CIAA_PRA (disk motor) is clear.
- `frag_bset_bclr_btst_bne_rts`: Short code fragment that sets bit 3 of a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bset_bclr_rts`: Short code fragment that sets bit 3 of a fixed memory address, then sets bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then returns.
- `frag_jsr_bset_btst_beq_bclr_move_dbra_b`: Short code fragment that calls another routine, then sets bit 1 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 2304 to d0, then loops back while counting down d0, then jumps to another point in the code.
- `frag_clr_jsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then returns.
- `seek_track_and_read_sector`: Computes a target track number by repeatedly subtracting 5632 from a global value until it goes negative, then stores the resulting track and side into globals.
- `poll_disk_ready_and_retry`: Clears bits 0 and 1 then sets bit 0 of the CIA parallel port register to start a disk operation, then enters a loop that decrements d7 from 3600 down to zero while incrementing a global counter at an absolute address.
- `read_disk_sector_block`: Reads a block of sectors from the floppy disk by programming the Amiga custom chips (disk track, sync, length, DMA audio) and polling for sector interrupts, then decodes each 512-byte sector using an MFM-style deinterleave with mask a fixed address and XOR checksum verification against a header word.
- `decode_disk_sector_block`: Reads a 32-bit header word via a subroutine, extracts a track offset into a pointer and a sector count, stores the source address into a table at 24756 indexed by a counter in d3, then decodes 128 longwords of data from the buffer in a3 using a mask in d2 with an XOR-based checksum verification against the header value.
- `frag_clr_movea_tst_beq_adda_bra`: Short code fragment that clears a fixed memory address, then copies a fixed memory address to a0, then copies 24760 to a1, then tests the memory at a1, then branches if the last result was zero, then adds 4 to a1, then jumps to another point in the code.
- `frag_move_suba_cmpa_bne`: Short code fragment that copies the memory at a1 to d0, then subtracts 4 from a1, then compares a1 with 24756, then branches if the last result was not zero.
- `frag_movea_andi_clr_move_tst_beq_subi_b`: Short code fragment that copies 24800 to a1, then masks d0 with an address, then copies d0 to a2, then clears d0, then copies the memory at a2 (advancing a2) to d1, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `store_byte_and_check_sector_buffer`: Stores a byte from d1 through the pointer in a0, increments a global byte counter at offset 23322 and decrements a global longword counter at offset 23306; when the latter reaches zero it branches to another routine.
- `frag_clr_bclr_bset_move_dbra_bra`: Short code fragment that clears a fixed memory address, then clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 2304 to d7, then loops back while counting down d7, then jumps to another point in the code.
- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `frag_move_and_lsl_or_rts`: Short code fragment that copies the memory at a3 (advancing a3) to d4, then copies the memory at a3 (advancing a3) to d5, then masks d4 with d2, then masks d5 with d2, then shifts d4 left by 1, then merges d4 into d5, then returns.
- `frag_move_bra_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `frag_ori_asr_bne_jsr_rts_2`: Short code fragment that merges 191 into d6, then shifts d1 right by 8, then branches if the last result was not zero, then calls another routine, then returns.
- `configure_disk_and_interrupts`: Stores constants into global variables, calls a disk seek routine, then writes to DMACON and INTENA registers with bit 15 set to enable DMA and interrupts.
- `frag_not_cmp_bne_move`: Short code fragment that inverts d0, then compares d0 with 80, then branches if the last result was not zero, then copies 1 to a fixed memory address.
- `dispatch_key_code_actions`: Compares the low byte of d0 against ASCII values from 'Q' through 'W' in sequence, storing a corresponding value from 2 to 6 into a global byte at offset 1 in a chip-resident table when a match is found.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][t +8 Two Live Crew].adf boot-block load

- `fill_bitplane_with_first_word`: For each of three bitplanes (starting at offsets 1028, 1060, and 1092), reads a 32-bit word from the base address and writes it to 29 consecutive 32-byte-strided locations within that plane's memory region, advancing by one byte per iteration over eight iterations, then returns.
- `toggle_and_clear_bit_planes`: Toggles bit 0 of each byte across three separate global bitmask tables (approximately 30 bytes each) by XOR-ing with 1, then tests one sentinel byte from the first table; if it is zero, decrements all bytes in that first table and returns, otherwise decrements all bytes in both the first and second tables.
- `start_blt_dma_transfer`: Waits until bit 6 of the DMA control register clears, then sets up a blitter DMA transfer by loading source and destination pointers from registers a3 and a4, configuring modulo, size, and control registers, and writing a mask value before returning.
- `frag_movea_jsr_adda_rts`: Short code fragment that copies a2 to a4, then calls another routine, then adds 5120 to a3, then adds 4096 to a4, then calls another routine, then adds 5120 to a3, then adds 4096 to a4, then calls another routine, then returns.
- `scan_table_entries_looping`: Loops reading bytes from a table indexed by a 16-bit counter in a global variable, branching based on whether the byte at offset 0 is negative one or the byte at offset 1 equals one.
- `frag_move_addq_st_bra`: Short code fragment that copies an indexed entry from a0 to a fixed memory address (2 times in a row), then adds 4 to a fixed memory address, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `parse_character_data_table`: Loops reading bytes from a buffer indexed by d0, converts space characters to a different code, computes a row offset using division and multiplication, calls another routine with the computed address, increments a global counter, and resets it when it reaches 1125.
- `frag_addi_bra`: Short code fragment that adds 4 to d0, then jumps to another point in the code.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `frag_tst_beq_clr_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_subi_cmpi_beq_rts`: Short code fragment that subtracts 64 from a fixed memory address, then compares a fixed memory address with 200, then branches if the last result was zero, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then copies 2 to a fixed memory address (3 times in a row), then returns.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address (3 times in a row), then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_fire_button_and_dispatch`: Calls several subroutines with decimal constants 100, 10, 100, 100, and 100 as arguments, then checks a global variable against zero and an address; if the variable is nonzero and below that threshold it resets the variable to zero.
- `search_buffer_for_matching_entry`: Dispatches on d1: if 5, it stores a0 as a source pointer, advances a global end-pointer by 4258 bytes, sets size globals to 5632 and 4096, and calls another routine.
- `frag_bset_bclr_btst_bne_rts_2`: Short code fragment that sets bit 3 of a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bset_bclr_rts_2`: Short code fragment that sets bit 3 of a fixed memory address, then sets bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then returns.
- `poll_disk_drive_status`: Calls another routine, sets bit 1 of a hardware port, then loops testing bit 4 of the disk status register; while set it clears and sets bits on another port with a delay loop of 2304 iterations, then clears a global variable and calls another routine before returning.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `seek_disk_verify_decode_track`: Seeks the disk drive to a target track computed from a global position by stepping the CIAB parallel port motor/direction lines with a 2304-iteration delay loop, then sets the side-select line based on a parity flag.
- `combine_masked_words_update_color`: Reads two longwords from the pointer in a3, masks each with the value in d2, shifts the first left by one bit, and ORs them into d5.
- `frag_ori_asr_bne_jsr_rts_3`: Short code fragment that merges 191 into d6, then shifts d1 right by 8, then branches if the last result was not zero, then calls another routine, then returns.
- `load_sector_and_jump_to_loader`: Loads an address from a table indexed by d0 into a1, sets three global parameters (a sector address of an address, sizes of 4096 and 1312), and calls another routine to perform the disk read.
- `decompress_arithmetic_coded_stream`: Decodes an arithmetic-coded compressed stream by reading variable-length bit decisions from a packed bitstream (source pointer in a0, read backward) and writing decompressed bytes to a destination buffer (pointer in a1).
- `frag_moveq_jsr_rts`: Short code fragment that loads 0 into d1, then calls another routine, then returns.
- `call_another_routine_repeatedly`: Calls another routine six times in sequence and then returns.
- `frag_move_lea_jsr_tst_bne_rts`: Short code fragment that copies 0 to d2, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `retry_call_then_update_globals`: Calls a routine with a0 pointing to a work-area address and a1 pointing to a buffer, retrying in a loop until it returns zero.
- `retry_load_then_initialize`: Repeatedly calls a loading routine with source and destination pointers until it returns zero, then calls four additional initialization routines in sequence including one that takes the value 40 as an argument.
- `retry_copy_and_finalize`: Loops calling a copy routine with a source pointer and destination pointer until it returns zero, then calls another routine to copy from one chip memory address to another before returning.
- `retry_copy_with_first_source`: Calls a copy routine with a0 loaded from a work-area address at offset 5C36 and a1 pointing to a buffer at absolute address 7CE0, looping until it returns zero.
- `retry_copy_with_second_source`: Calls a copy routine with a0 loaded from a work-area address at offset 5C3E and a1 pointing to the same buffer at absolute address 7CE0, looping until it returns zero.
- `retry_copy_with_third_source`: Calls a copy routine with a0 loaded from a work-area address at offset 5C46 and a1 pointing to the same buffer at absolute address 7CE0, looping until it returns zero.
- `retry_load_with_intermediate_calls`: Repeatedly calls a loading routine with a source and destination pointer until it returns zero, then calls two additional routines before performing a final copy between two addresses and returning.
- `wait_and_call_in_loops`: Sets a counter to 63, then for each count waits until a global variable reads minus one, calls a subroutine 32 times, and decrements the counter until it reaches minus one.
- `count_up_waiting_and_calling`: Sets a counter to zero and counts up to 64, and each pass waits until a global variable reads minus one, then calls a subroutine 32 times.
- `wait_for_global_then_spin`: Waits until a global variable equals minus two, then spins forever in an empty loop.
- `lookup_nibbles_into_word`: Uses three fields of a source word as indices into a byte table at a computed base, combines the looked-up bytes with carries into one word, and stores it through a destination pointer.
- `initialize_blitter_and_memory`: Copies eight longwords from a fixed source into a fixed destination, clears 10000 longwords of memory, advances a counter with wrap-around, and writes a set of constants to blitter registers.
- `frag_cmpi_bne_move_lea_clr_rts`: Short code fragment that compares a fixed memory address with 144, then branches if the last result was not zero, then copies 992 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 33792 to a fixed memory address, then copies 33760 to a fixed memory address, then returns.
- `install_vector_and_enable_interrupts`: Stores a routine address into a global variable and then writes a constant value to another global variable.
- `handle_interrupt_request_flags`: Checks bit five of a global byte to call gated subroutines, otherwise writes bit six or bit four to the global variable while touching interrupt and custom registers.
- `perform_table_operations`: Clears a block of memory, copies a series of values from one table to another, calls another routine repeatedly, and then writes several zeroed longwords to a series of memory locations.
- `scan_and_allocate_audio_blocks`: Scans 128 bytes from offset 952 of a structure for the highest value, computes an allocation address based on that value, then loops 30 times clearing longs and storing pointers into a table while advancing through the structure; finally sets bit 1 of a hardware port, clears all four audio volume registers, resets several global variables, and stores 4 into a state byte.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels_loop`: Processes four audio channels in a loop, reading per-channel parameters from a command structure at offsets 0 through 18 including sample pointer, length, period, and volume fields, then writes the computed values to the AUD0LCH, AUD1LCH, AUD2LCH, and AUD3LCH hardware registers via a subroutine call for each channel.
- `process_audio_playback_command`: Reads a command entry from a buffer indexed by a counter in d1, extracts a channel number from the high nibble of offset 2 and computes an index into a table pointed to by a3 using a multiply-by-30 formula.
- `update_limit_status`: Compares a value from a pointer against a threshold and updates a byte in a structure to indicate if the value is less than that threshold.
- `process_command_dispatch_table`: Reads a command type from the low nibble of offset 2 in the structure pointed to by a6 and dispatches to one of several handlers selected by that value.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies a0 to a fixed memory address, then calls another routine (5 times in a row), then returns.
- `frag_move_ori_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (4 times in a row), then copies 16 to a fixed memory address, then copies 2 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 33024 to a fixed memory address, then merges 120 into a fixed memory address, then returns.
- `frag_bclr_moveq_dbra_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then loops back while counting down d0, then calls another routine, then returns.
- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 3000 to d6, then loops back while counting down d6, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bclr_bsr_bra_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code, then returns.
- `wait_for_disk_ready_and_pulse`: Tests bit 4 of a hardware port and calls another routine in a loop while it is set; once clear, it pulses bits on the disk control port by clearing bit 1, then clearing and setting bit 0 with delays between each, calls another routine, decrements a counter, and repeats until the counter reaches zero.
- `configure_dma_and_poll_interrupt`: Calls a disk-ready routine, clears bit 2 of the CIA port B register, sets DMACON to enable DMA channels, writes a track address from a global variable to DSKPTH, and programs DSKLEN with values 0, 16384, and 46968.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d6 (2 times in a row), then tests bit 4 of d6, then branches if the last result was zero, then returns.
- `enable_interrupts_and_dma_channels`: Sets bits 7 and 3 then clears bit 3 of a hardware port, then reads three global variable values, sets bit 15 on each to enable interrupts and DMA, and writes them to the interrupt enable, DMA control, and audio control registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_intro_tables_and_interrupts`: Fills a 127-entry longword table with an increasing sequence, finds the largest value in a byte table to derive a scale, and builds thirty records from a source table.
- `initialize_dma_and_audio`: Stores a value from a memory location into a global variable and writes several values to DMA and audio volume registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_display_and_coppper_list`: Calls a font expansion routine with d2 equal to 8 and a3 pointing to a global data area, then stores the address of that data area split into two 16-bit halves at consecutive global word variables.
- `clear_dma_memory`: Clears a 719-byte memory block starting at a fixed address, configures DMA control registers and coprocessor pointers using fixed addresses and values, then enables interrupts and DMA channels.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies 49208 to a fixed memory address, then returns.
- `frag_btst_bne_move_rte`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was not zero, then copies 64 to a fixed memory address, then returns from the exception.
- `frag_move_rte`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_movem_jsr_rte`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_btst_bne_move_rte_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was not zero, then copies 64 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_movem_jsr_rte_2`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `setup_display_dma`: Writes the same value to multiple memory locations in a display-related structure, then configures DMA channels and interrupt settings for video processing using fixed addresses and values.
- `expand_font_data_rows`: Loops 40 times reading a byte from an index table; if the byte equals 32 it stores zeros at eight positions spaced 40 bytes apart in the destination, otherwise it subtracts 33 to get a source offset and copies eight bytes from a font data area into the same spaced positions of the destination.
- `wait_for_variable`: Polls a global variable in a loop until it equals negative one, then writes two values to a global variable.
- `frag_move`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0 (5 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jmp`: Short code fragment that copies 32 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_global_values`: Calls another routine and then performs a series of writes to a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decode_packed_string_table`: Reads a bit-packed table of codes and copies the matching text string into a destination buffer, decoding one packed byte at a time.
- `wait_for_disk_read_completion`: Loops calling another routine until it returns zero, then calls two more routines and busy-waits on bit 7 of the CIAA PRA register clearing before setting a global flag to one and returning.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then returns.
- `frag_lea_adda_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies a1 to a fixed memory address, then returns.
- `frag_lea_move_rts_4`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then returns.
- `frag_cmpi_bne_jsr_move_lea_moveq_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then calls another routine, then copies 200 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 1 into d1, then calls another routine, then returns.
- `frag_jsr_lea_moveq_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 0 into d1, then calls another routine, then returns.
- `frag_movem_moveq_jsr_tst_bne_move_rts`: Short code fragment that saves registers on the stack, then loads 0 into d1, then calls another routine, then restores saved registers from the stack, then tests d0, then branches if the last result was not zero, then copies 628 to d4, then returns.
- `load_resources_and_reset_flag`: Checks a global variable for equality with 1; if not equal it calls two subroutines, then unconditionally calls three more routines including one that expands font data with d2 set to 0 and a3 pointing to a global buffer.
- `frag_movea_bra`: Short code fragment that copies a fixed memory address to a0, then jumps to another point in the code.
- `load_secondary_resources_and_return`: Checks a global variable for equality with 1; if not equal it calls two subroutines, then unconditionally calls three more routines including one that expands font data with d2 set to 21 and a3 pointing to a global buffer.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_jsr_lea_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine (2 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state_and_dispatch`: Disables interrupts, sets up copper lists, enables DMA and specific interrupts, initializes joysticks, and calls several subroutines.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `handle_copper_interrupt_dispatch`: Checks bits 5 and 4 of the custom interrupt request register; on bit 5 it acknowledges the interrupt, saves all registers, reads a global state variable, and calls one of three different subroutines based on whether that value is zero, four, or another number (with an additional check of a byte flag before the first call).
- `frag_lea_bclr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears bit 1 of the memory at a0, then copies 127 to the memory at an offset from a0, then copies 136 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then returns.
