# Game 5562 (Shadow of the Beast II (1990)(Psygnosis)[cr Angels]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05562). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1815076 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 107 of 107 named (0 author symbols), 107 of 107 described (59 by rule, 40 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2243 of 2243 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 33280 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3455 of 3455 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 180905 |
| code | 14258 |
| data | 1516295 |
| padding | 194 |
| unused | 103424 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf:bootblock | 1 | 24 | 2 |
| logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf boot-block load | 1 | 937 | 77 |
| logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf boot-block load | 1 | 97 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 306 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2085 | 1 |
| Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf bytes 476160-509440 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Shadow of the Beast II (1990)(Psygnosis)[cr Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf: custom-format (non-DOS) disk, 1574 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[cr Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 2 of 2)[cr Angels].adf: custom-format (non-DOS) disk, 1740 non-empty blocks: matched against track-loaded segments
- Shadow of the Beast II (1990)(Psygnosis)[cr Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf: the boot block reads 164352 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- Shadow of the Beast II (1990)(Psygnosis)[cr Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf: the boot block reads 18944 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500): 152 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 2085 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Shadow of the Beast II (1990)(Psygnosis)[cr Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf: bytes 476160-509440 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow of the Beast II (1990)(Psygnosis)[cr Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf: 3 logged loads cover 216576 bytes of the image
- Shadow of the Beast II (1990)(Psygnosis)[cr Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf: 7 track-loaded blocks found in recovered runtime segments and classified through them
- Shadow of the Beast II (1990)(Psygnosis)[cr Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf: blocks 343-926 (bytes 175616-474624) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.00)
- Shadow of the Beast II (1990)(Psygnosis)[cr Angels]/Shadow of the Beast II (1990)(Psygnosis)(Disk 2 of 2)[cr Angels].adf: blocks 1749-1750 (bytes 895488-896512) outside the filesystem hold data, not code (opcode density 0.053, entropy 6.48)
- 1 never-loaded region(s), 33280 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 6 packed track region(s), 1176576 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf:bootblock

- `loads_boot_disk_and_jumps`: Calls a setup subroutine, then fills an IORequest structure pointed to by a1 with command 2 (read), buffer at a fixed address, task at a fixed address, and unit/mask fields, then calls DoIO via the Exec base.
- `issue_disk_read_and_enable_dma`: Sets the command field of an IORequest to 2, fills in address fields at offsets 36, 40, and 44 of the structure pointed to by a1, then calls DoIO through the Exec base.

### logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf boot-block load

- `frag_move_bsr_jmp`: Short code fragment that copies a fixed memory address to a fixed memory address, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 9880 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `saves_registers_and_divides_coordinate`: Pushes all data and address registers onto the stack, copies a0 plus d1 into a5, clears d3 and d4, divides d0 by 5632 (unsigned) placing the quotient in d3 and remainder in d4, then calls four subroutines before restoring all registers and returning.
- `frag_move_nop_bclr_bsr_clr_rts`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then clears bit 3 of a fixed memory address, then calls another routine, then clears d0, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies d1 to the stack, then copies 45056 to d1, then loops back while counting down d1, then copies the top of the stack to d1, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies d1 to the stack, then copies 12288 to d1, then loops back while counting down d1, then copies the top of the stack to d1, then returns.
- `frag_btst_beq_bset_bsr_bne_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `tiny_clr_rts`: Small routine of 2 instructions that clears (a2), then returns.
- `poll_cia_port_and_toggle_motor`: Reads a byte from the address in a2, increments it, and stores it back.
- `frag_bclr_bsr`: Short code fragment that clears bit 2 of a fixed memory address, then calls another routine.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bclr_nop_bset_bsr_btst_bne_rts`: Short code fragment that clears bit 0 of a fixed memory address, then pauses for one no-operation step (2 times in a row), then sets bit 0 of a fixed memory address, then calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `adjust_direction_via_ciab_port_b`: If the byte at a2 equals 255, calls another routine and clears that byte, then reads it back into d1 along with d3 into d2.
- `frag_bclr_bsr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_neg_bset_bsr_subq_bne_move_movem_r`: Short code fragment that negates d2, then sets bit 1 of a fixed memory address, then calls another routine (2 times in a row), then subtracts 1 from d2, then branches if the last result was not zero, then copies d3 to the memory at a2, then restores saved registers from the stack, then returns.
- `frag_move_nop_bclr_bsr_rts`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then clears bit 3 of a fixed memory address, then calls another routine, then returns.
- `frag_bsr_tst_bne_cmpa_ble_bra`: Short code fragment that calls another routine (2 times in a row), then tests d0, then branches if the last result was not zero, then compares a5 with a0, then branches if the comparison was less or equal, then calls another routine, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_floppy_and_seek_track_zero`: Saves registers, loads the Custom base into a6, sets DSKPTH from a global pointer, writes to DMACON, ADKCON, DSKLEN, and DSKSYNC to configure the floppy drive.
- `frag_moveq_cmpi_bne_move_movem_rts`: Short code fragment that loads 0 into d0, then compares the memory at a1 with 17545, then branches if the last result was not zero, then copies 16384 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at a1 (advancing a1) to d0, then copies the memory at a1 (advancing a1) to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `deinterleave_bit_pattern_buffer`: Checks a global pointer for the magic value 17545, then loops ten times calling another routine to fill a buffer.
- `fills_buffer_with_interleaved_values`: Advances a pointer in a2 by 4 bytes each iteration, subtracts d4 from it, compares against a5 as a bound, and stores d0 into the result when within range.
- `frag_movea_moveq_bra`: Short code fragment that copies a4 to a0, then loads 255 into d0, then jumps to another point in the code.
- `validate_disk_sector_checksum`: Scans forward through the buffer in a1 looking for two consecutive 16-bit words equal to 17545 (sector sync marks).
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `dispatch_command_table_loop`: Stores a pointer from a0 into a global at offset 2306, adds 93188 to it for a second global at 2298, clears several state words, and sets a counter to 3.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_lea_bsr_bra`: Short code fragment that copies a fixed memory address to a1, then loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `frag_movea_lea_bsr_bra_2`: Short code fragment that copies a fixed memory address to a1, then loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `initialize_and_decompress_chunk`: Stores the input pointer in a global at offset 2304, clears two state words at offsets 2988 and 2986, and copies the word at offset 4 of the input structure into a global at offset 3044.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_lea_move_clr_bra`: Short code fragment that copies a fixed memory address to a0, then loads the address of the memory at an offset from a0 into a0, then copies a0 to a fixed memory address (2 times in a row), then clears a fixed memory address, then copies 2490 to a fixed memory address, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then jumps to another point in the code.
- `frag_bsr_move_cmp_bne_tst_beq_subq_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then copies 2538 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies 2614 to a fixed memory address, then returns.
- `frag_movea_bsr_move_addq_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine (2 times in a row), then copies a0 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `decompress_run_length_encoded_data`: Reads a count byte from a0 into d7 and loops for each record.
- `frag_cmp_beq_moveq_move_adda_bra`: Short code fragment that compares d7 with 255, then branches if the last result was zero, then compares d7 with 254, then branches if the last result was zero, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then adds d0 to a1, then jumps to another point in the code.
- `frag_move_lea_dbra_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d6, then copies d6 to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then loops back while counting down d7, then loads the address of the memory at an offset from a2 into a1, then jumps to another point in the code.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lsl_adda_dbra_lea_bra`: Short code fragment that shifts d0 left by 1, then adds a location in the code to a1, then loops back while counting down d7, then loads the address of the memory at an offset from a2 into a1, then jumps to another point in the code.
- `frag_move_cmp_blt_rts`: Short code fragment that copies 0 to a fixed memory address, then copies a fixed memory address to d1, then compares d1 with d0, then branches if the comparison was less, then returns.
- `compute_display_position_registers`: Reads a word from a global variable, rotates it right by 4, ORs with 512, and stores the result.
- `frag_tst_beq_bsr_clr_eori_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then clears a fixed memory address, then exclusive-ors 1 into a fixed memory address, then branches if the last result was zero, then copies an address to a fixed memory address, then copies an address to d0, then jumps to another point in the code.
- `set_chip_memory_boundaries`: Stores the constant a fixed address into a global longword, loads a fixed address into d0 and stores it in another global.
- `decompress_level_data_with_palette`: Reads two words from a0 into globals and stores 65535 in a third.
- `frag_andi_move_dbra_rts`: Short code fragment that masks d0 with 127, then copies the memory at a0 (advancing a0) to d6, then copies d6 to the memory at a1 (advancing a1), then loops back while counting down d0, then loops back while counting down d7, then returns.
- `copy_structured_blocks`: Copies 200 blocks of 50 bytes each (10,000 bytes total) from a source buffer pointed to by a0 to a destination buffer pointed to by a1, advancing both pointers by 50 bytes per iteration.
- `configure_blitter_dma_transfer`: Waits for the DMA bit in DMACONR to clear, then sets up blitter control registers (BLTCON0 to 2544, BLTAFWM and BLTALWM to 65535, AMOD and DMOD to zero), stores a0 as the source pointer and a1 as the destination pointer, enables DMA via DMACON, sets BLTSIZE to 64020, waits again for the DMA bit to clear, then writes DMACON with only bit 10 set to disable DMA.
- `blend_chip_memory_blocks`: Loops 2000 times over two pointer arrays in a0 and a1, each spaced 32768 bytes apart.
- `frag_move_dbra_rts_3`: Short code fragment that copies 9999 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_move_bsr_addq_cmp_bne_rts`: Short code fragment that copies a fixed memory address to d0, then calls another routine, then copies d0 to the stack, then copies 2 to d0, then calls another routine, then copies the top of the stack to d0, then adds 1 to d0, then compares d0 with 17, then branches if the last result was not zero, then returns.
- `frag_move_bsr_subq_bne_rts`: Short code fragment that copies a fixed memory address to d0, then calls another routine, then copies d0 to the stack, then copies 2 to d0, then calls another routine, then copies the top of the stack to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `iterates_bits_calling_per_set_bit`: Loads a longword from a global variable at 2996 into d6, sets up two pointers (a0 to 7876, a1 to 7940), and loops 32 times over the bits of d6.
- `scale_and_clamp_nibble_values`: Extracts three nibbles (bits 0-3, 4-7, 8-11) from a word at pointer a0, multiplies each by the scale factor in d0, shifts right by 4, and clamps each result to its nibble maximum (15, 240, 3840 respectively).
- `unpacks_chunky_data_and_body_sections`: Scans for a four-character tag 'CAMP' in the buffer pointed to by a0, then unpacks 32 three-byte chunks into 16-bit words at a5 by combining nibbles (shift left 4 on first byte, shift right 4 on third, OR with middle byte).
- `copy_bytes_with_sign_check`: Initializes d0 and d5 to zero, decrements d7, reads a byte from a0 into d5, and if that byte is negative negates it and decrements d7 again.
- `frag_subq_move_addq_dbra_cmp_bne_rts`: Short code fragment that subtracts 1 from d7, then copies the memory at a0 (advancing a0) to d2, then copies d2 to the memory at a6 (advancing a6), then adds 1 to d0, then loops back while counting down d5, then compares d0 with 40, then branches if the last result was not zero, then returns.
- `boot_initializes_hardware_and_jumps`: Disables interrupts, zeroes chip memory at offset 5590 for 32 longs, stores six values into a jump table in chip RAM, resets the disk drive via CIA registers, sets the coprocessor list and enables DMA and interrupts, calls a subroutine twice with two chip-memory addresses as arguments, lowers the interrupt mask, then jumps to a routine at offset 1432 in chip RAM.
- `initialize_audio_channels_and_clear_state`: Stores a pointer in a global variable, sets bit 1 of CIAA_PRA, then scans up to 128 bytes at offset 470 from that pointer for the first value exceeding a running maximum.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_tst_bne_addq_cmpi_clr_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was not zero, then clears a fixed memory address, then calls another routine, then returns.
- `start_audio_playback_for_channels`: Sets bit 15 of DMACON by OR-ing with a saved value, then checks four channel structures at offsets 14 from pointers in a6; when the flag equals 1 it loads the corresponding AUDnLCH from offset 10 and sets AUDnLEN to 1.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_move_andi_cmp_beq_rts`: Short code fragment that compares a fixed memory address with 5, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with 1, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then returns.
- `subtract_byte_clamp_copy`: Subtracts the byte at offset 3 of the structure in a6 from the word at offset 22 of that structure, forces the result to a minimum of 113 if it falls below, and copies it to offset 6 of the structure in a5.
- `frag_moveq_move_add_cmpi_bmi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then adds d0 to the memory at an offset from a6, then compares the memory at an offset from a6 with 856, then branches if the last result was negative, then copies 856 to the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `update_audio_channel_pattern_data`: Loads a base pointer from a global at offset 7430, computes an index into a byte table at offset 472 from that base using a pattern counter at offset 7438, multiplies the byte by 1024 (shift left 8 then 2), adds it to a position counter at offset 7434, and stores the result at offset 7446.
- `manages_global_state_counter`: Compares a global longword at 7438 against 9; if equal it branches away.
- `frag_move_bra`: Short code fragment that copies 1 to a fixed memory address, then jumps to another point in the code.
- `loads_audio_channel_parameters`: Reads a longword from a table indexed by d1 into a6, advances the index by 4, then extracts a nibble from byte offset 2 of the structure (masked with 240, shifted right 4).
- `update_audio_channel_parameters`: Computes an end address by adding d3 to a longword at offset 4 of the structure in a6 and stores it at offset 10.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `frag_move_andi_beq_clr_add_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then branches if the last result was zero, then clears a fixed memory address, then adds a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.

### logged disk load from Shadow of the Beast II (1990)(Psygnosis)(Disk 1 of 2)[cr Angels].adf boot-block load

- `extract_bit_from_stack_word`: Pops a longword from the stack pointed to by a0 into d0, copies its low byte into d7, stores that byte as a word into the address in a5, sets the CCR extend flag to 1 by writing 16 to the condition code register, then rotates d0 right through extend by one bit and returns.
- `counts_bits_with_refill_callback`: Decrements d1 as a bit counter, clears d2 as an accumulator, then loops: shifts d0 right by 1, and if d0 becomes zero calls another subroutine to refill it, then rotate-left-shifts d2 to accumulate the carry.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_and_copy_graphics_data`: Sets a global flag, calls another routine, then configures DMACON, COP1LCH, BPLCON0, DIWSTRT, DDFSTRT, and BPL1MOD. It clears 2000 longwords starting at a global address, copies a 6-by-13 block of words from one memory region to another with stride differences, then copies a 6-by-21 block of bytes similarly.
- `frag_beq_moveq_tst_move_addq_dbra_rts`: Short code fragment that branches if the last result was zero, then loads 6 into d0, then tests d3, then branches if the last result was zero, then loads 5 into d0, then copies the memory at a3 (advancing a3) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `frag_move_beq_moveq_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d3, then branches if the last result was zero, then copies 404 to d0, then loads 5 into d1, then jumps to another point in the code.
- `frag_move_moveq_addq_dbra_rts`: Short code fragment that copies 386 to d0, then loads 6 into d1, then copies d0 to the memory at a1, then adds 4 to a1, then adds 2 to d0, then loops back while counting down d1, then returns.
- `read_joystick_and_set_input_flags`: Saves all registers, optionally calls a hook function from a global pointer, then reads JOY1DAT to determine direction and fire button states.
- `decode_keyboard_scan_code_from_cia`: Saves registers, performs a serial handshake with the CIA-A keyboard interface by toggling control register bits and reading the data register, then reads the scan code.
- `tiny_clr_rts_2`: Small routine of 2 instructions that clears d0, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine (5 times in a row), then jumps to another point in the code.
- `frag_move_ori_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (4 times in a row), then copies 16 to a fixed memory address, then copies 2 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 33024 to a fixed memory address, then merges 120 into a fixed memory address, then returns.
- `frag_bclr_moveq_dbra_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then loops back while counting down d0, then calls another routine, then returns.
- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 3000 to d6, then loops back while counting down d6, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bclr_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_btst_beq_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `pulse_disk_select_lines_on_ciab`: Loads zero into d2, tests it (which is always zero so the branch to exit is taken immediately), making this routine effectively return without executing the loop body.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `read_disk_sector_via_dma_transfer`: Calls another routine, clears bit 2 of CIAB_PRB to select the disk drive, enables disk DMA by writing DMACON, loads DSKPTH from a stored pointer, and writes DSKLEN three times with values 0, 16384, and 46456.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d6 (2 times in a row), then tests bit 4 of d6, then branches if the last result was zero, then returns.
- `restore_disk_and_interrupt_dma_state`: Sets bits 7 and 3 of CIAB_PRB then clears bit 3, restoring disk select lines.
- `searches_table_for_tag_match`: Loads a pointer from a global variable at 6168 into a0, sets an outer counter of 14176 (d3), then loops reading longwords and checking whether the upper 16 bits equal 17492.
- `search_table_for_matching_longword`: Initializes d5 to zero, then loops over entries pointed to by a0 (counted by d3).
- `frag_subi_bmi_clr_rts`: Short code fragment that subtracts 6700 from d5, then branches if the last result was negative, then clears d0, then returns.
- `return_constant_2`: Returns the constant 1 in d0 to the caller without any other effect.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_dbra_jmp_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 9880 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_static_data_table`: This range contains no executable logic; every word decodes as an ori.b of zero to a data register, which is a no-op, indicating the bytes are a static data table referenced by address from other code rather than instructions that run sequentially.
