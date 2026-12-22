# Game 5128 (Street Racer (1997)(Guildhall)(AGA)[2884]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05128). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4920196 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 38 of 38 named (0 author symbols), 38 of 38 described (10 by rule, 22 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 809 of 809 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1180 of 1180 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2103651 |
| code | 3928 |
| data | 2812509 |
| padding | 108 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Street Racer (1997)(Guildhall)(AGA)[2884].adf:bootblock | 1 | 34 | 3 |
| Street Racer (1997)(Guildhall)(AGA)[2884].ipf#adf:bootblock | 1 | 34 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 849 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 258 | 11 |

## Cases handled

- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 538 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- RAM snapshot an address: 3 executed PCs whose RAM was overwritten before any snapshot match its bytes 125968-126032: recovered as a unit run at an address
- 258 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 18 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Street Racer (1997)(Guildhall)(AGA)[2884].adf:bootblock

- `disable_interrupts_copy_chip_memory`: Writes 32767 to both DMACON and INTENA to disable all DMA and interrupts.
- `obfuscate_stack_with_checksum_loop`: Loads a PC-relative address into a4, then loops 415 times decrementing through the stack: each iteration pops a word, XORs it with a running value seeded from constants 22322 and 43690, adds the status register masked to 40991, pushes the result back, and calls another routine.
- `call_cache_clear_u`: Library stub: loads its arguments and the exec library base, calls CacheClearU and returns its result to the caller.

### Street Racer (1997)(Guildhall)(AGA)[2884].ipf#adf:bootblock

- `disable_interrupts_copy_chip_memory_2`: Identical code to R6: writes 32767 to DMACON and INTENA to disable DMA and interrupts, then loops copying words from a PC-relative source to the address a fixed address until the end pointer is reached.
- `obfuscate_stack_with_checksum_loop_2`: Identical code to R1: loads a PC-relative address into a4, then loops 415 times decrementing through the stack, each iteration popping a word, XORing it with a running value seeded from constants 22322 and 43690, adding the status register masked to 40991, pushing the result back, and calling another routine.
- `call_cache_clear_u_2`: Library stub: loads its arguments and the exec library base, calls CacheClearU and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrypt_chipset_patch_table`: Writes a four-byte magic signature into a buffer in fast RAM, then clears thirty-one words starting at the custom chipset's configuration register block.
- `load_and_execute_chipset_patch`: Calls a decompression routine to unpack data into chip RAM, checks the disk-drive bit in the disk-control register and if set writes to DMA control registers, then compares two color tables byte-by-byte over 95 entries and converts three bytes per entry from packed hex nibbles into 16-bit words written to the hardware color registers.
- `initialize_disk_drive_and_process`: Stores input registers into a local data block, loads addresses for CIA hardware registers and custom chip registers, writes to DMA control at offset minus 10 of the custom base and audio control at offsets minus 6 and minus 2.
- `verify_checksum_and_copy_data`: Reads a pointer from offset 18 of the structure in a6, advances it by 4, then calls another routine with a mask in d4 to read a 32-bit value and compares it against an address.
- `decode_obfuscated_32_bit_values`: Reads two 32-bit words from the buffer in a1, XORs a global mask in d4 with constant an address, ANDs each word with that masked value, shifts the second word left by one bit, ORs them together into d0, then restores the mask by XORing d4 again with the same constant before returning.
- `handle_joystick_direction_change`: Compares d0 against a 16-bit value at offset 14 of the structure in a6; if different, calls another routine to check for timeout.
- `frag_bsr_tst_bne_bclr_nop_bset_rts`: Short code fragment that calls another routine, then tests d7, then branches if the last result was not zero, then clears bit 0 of the memory at an offset from a5, then pauses for one no-operation step (3 times in a row), then sets bit 0 of the memory at an offset from a5, then returns.
- `read_floppy_disk_track`: Compares two 16-bit fields at offsets 14 and 16 of the structure in a6; if different, programs the floppy DMA with a sector address from offset 18, reads a word from a pointer at offset 24 (replacing it with a default if zero), stores it as the sync value, then polls CIA-B interrupt control register bit 4 up to 10 times while checking for DMA completion.
- `clear_cia_port_and_wait`: Reads a 16-bit value from offset 22 of the structure in a6, adds 3, clears that bit position in a byte initialized to 125, and writes both values to the CIA port at offset -1024 from a5.
- `clear_cia_port_bit`: Reads a 16-bit value from offset 22 of the structure in a6, adds 3 to it, and uses the result as a bit index to clear that bit in a byte initialized to 253.
- `wait_for_cia_time_target`: Clears the CIA time-of-day registers and control register, then polls the three TOD counters in a loop until their combined 24-bit value reaches 128 or exceeds the threshold in d6.
- `poll_joystick_fire_button`: Checks bit 5 of the byte at offset -512 from a4 (joystick direction); if clear, returns immediately.
- `toggle_joystick_direction_bits`: Calls another routine with d6 set to 768, then sets bit 1 in the hardware register at a5 minus 1024.
- `reconstruct_and_copy_buffer`: This routine reconstructs a sequence of 16-bit or 32-bit values from a source memory range and copies or copies-back a block of data to a stack-allocated buffer.
- `extract_flag_bit_from_table`: Scans a table of word pairs until a condition on a global mask is met, then reads a byte from a table entry and uses it as an index into a global mask to extract a bit, calling another routine if a borrow condition is detected.
- `frag_and_sub_bge_bsr_lsr_rts`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `frag_moveq_lsl_move_dbra_rts`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `decode_and_fill_table`: The routine reads a count, fills a buffer from another routine, then iterates over a stack buffer and a table, writing bit masks and derived values into table entries based on matching bytes.
- `call_cache_clear_u_3`: Library stub: loads its arguments and the exec library base, calls CacheClearU and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_cache_clear_u_4`: Library stub: loads its arguments and the exec library base, calls CacheClearU and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrypt_code_blocks_in_loops`: Contains a series of dbra-driven loops that walk backward through memory regions, applying various transformations to words and bytes at each address: XOR with constants, rotate right by 4, decrement, NOT, negate, swap adjacent bytes, and EOR with the status register masked to 40991.
- `transform_code_bytes_backward`: Loads two PC-relative addresses into a5 and a1, then reads two bytes from memory pointed to by a5 in reverse order, XORs them, subtracts one from the other, and writes the result back.
- `transform_code_with_rotate_loop`: Contains a dbra loop of 256 iterations that loads words from a data area via a0, rotates each left by one bit, and calls another routine.
- `transform_code_with_loops`: Contains three sequential dbra-driven loops that load words from a data area via a5, apply transformations (XOR with constant 236, negate, XOR/add with status register masked to 40991 and constant 5417), and call another routine for each iteration.
- `frag_lea_move_bsr_cmpa_blt`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a location in the code into a0, then copies the memory just below a5 (moving a5 down) to d0, then copies the memory at a0 to d1, then copies d0 to the memory at a0 (advancing a0), then copies d1 to the memory at a5, then calls another routine, then compares a0 with a5, then branches if the comparison was less.
- `frag_lea_eori_bsr_cmpa_bne`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a location in the code into a1, then exclusive-ors 37203 into the memory just below a5 (moving a5 down), then calls another routine, then compares a5 with a1, then branches if the last result was not zero.
- `transform_code_with_checksum`: Contains three dbra-driven loops that load words from a data area via a5, apply byte swaps, rotate-right-by-4, and add-immediate transformations, calling another routine each iteration.
- `frag_lea_bsr_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then loads the address of a fixed memory address into a0, then calls another routine, then jumps to another point in the code.
- `read_disk_sector_data`: Configures Custom chip DMA and audio registers, sets CIA-B parallel register, waits for CIA-A bit 5 to clear, then programs the floppy controller with DMA parameters and a sync value.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
