# Game 4874 (Creatures (1993-02-08)(Thalamus)[1764]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04874). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (8892089 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 45 of 45 named (0 author symbols), 45 of 45 described (18 by rule, 23 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 601 of 601 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 879 of 879 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3555165 |
| code | 3144 |
| data | 5333776 |
| padding | 4 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Creatures (1993-02-08)(Thalamus)[1764](Disk 1 of 2).adf:bootblock | 1 | 31 | 3 |
| Creatures (1993-02-08)(Thalamus)[1764](Disk 1 of 2).ipf#adf:bootblock | 1 | 31 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 291 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 526 | 28 |

## Cases handled

- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted; T1.0-72.1: Unformatted*; T73.0-79.1: Unformatted)
- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-61.1: Unformatted*; T62.0-79.1: Unformatted)
- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address (play-lgpwide): 146 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 455 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 1 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 1 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Creatures (1993-02-08)(Thalamus)[1764]/Creatures (1993-02-08)(Thalamus)[1764](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Creatures (1993-02-08)(Thalamus)[1764](Disk 1 of 2).adf:bootblock

- `frag_move_moveq_movea_jsr_addq_andi_lea`: Short code fragment that copies an address to d0, then loads 4 into d1, then copies a fixed memory address to a6, then calls another routine, then adds 1 to d0, then masks d0 with 65534, then copies d0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `frag_move_lea`: Short code fragment that copies 9984 to the status register, then copies 32767 to a fixed memory address (3 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `xor_decode_and_jump_buffer`: Sets the stack pointer to chip RAM at a fixed address, clears a global variable, then loops 367 times XORing each word from a table at one address with a cycling entry from a 32-word table (index masked to 0–31) and writing the result into a buffer at a fixed address.

### Creatures (1993-02-08)(Thalamus)[1764](Disk 1 of 2).ipf#adf:bootblock

- `frag_move_moveq_movea_jsr_addq_andi_lea_2`: Short code fragment that copies an address to d0, then loads 4 into d1, then copies a fixed memory address to a6, then calls another routine, then adds 1 to d0, then masks d0 with 65534, then copies d0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `frag_move_lea_2`: Short code fragment that copies 9984 to the status register, then copies 32767 to a fixed memory address (3 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `xor_decode_and_jump_buffer_2`: Sets the stack pointer to chip RAM at a fixed address, clears a global variable, then loops 367 times XORing each word from a table at one address with a cycling entry from a 32-word table (index masked to 0–31) and writing the result into a buffer at a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then returns.
- `increment_counters_set_intreq`: Stores 255 into a global byte, increments a word counter, checks a hardware register at custom chip address 54270; if zero it increments another counter and when that exceeds 49 resets it to zero and writes 255 to the INTENAR register, then calls two sub-routines and sets bit 4 of the INTREQ register.
- `poll_keyboard_via_cia`: Tests bit 3 of the CIA-A interrupt control register; if set, reads the keyboard serial data register into d0, sets CIA-A control register A to 64 and control register B to 25, then stores the bitwise complement of d0 rotated right by one into a byte at offset 13625 from a5.
- `nudge_values_toward_targets`: Loops d7 times, each iteration reading a 12-bit value from the address in a0 and a target from the address in a1, then adjusts the source value toward the target by adding or subtracting 256 for the top nibble, 16 for the middle nibble, and 1 for the low nibble independently.
- `initialize_entry_and_cycle_counters`: Checks that the byte at offset 60 of a5 is nonzero; if zero it returns.
- `store_entry_and_update_counters`: Adds 20 to d0 and 5 to d1, stores them at offsets 2 and 4 of the structure in a0, writes 192 at offset 0 and clears the byte at offset 18.
- `setup_room_graphic_objects`: Populates an array of graphic object descriptors by copying sprite data pointers, calculating dimensions based on room type flags (checking for values 76 and 82), and setting position coordinates relative to a base offset stored in the global state.
- `compute_pra_table_value`: Reads a 16-bit word at offset 12 of the structure in a6, masks it with 771, then computes an index via a right-shift-by-one XOR folded into the value, a rotate-right-by-2, and a shift-right-by-6.
- `store_pointer_and_loop_sixteen_times`: Stores its own address into a global variable, then enters a loop that iterates 16 times.
- `advance_timer_and_clear_interrupt`: Saves all registers, sets a global byte at offset 10 of a structure to 255, increments a global word counter at offset 0, then calls two subroutines.
- `copy_eight_words_bidirectional`: Checks bit 0 of the byte at offset 1 of the structure in a5 and returns immediately if set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_bytes_from_source_buffer`: Repeatedly reads bytes from a source buffer pointed to by a5, pushing them onto a destination stack growing downward from a6, with a count in d1 controlling how many bytes are copied per iteration.
- `frag_moveq_rol_move_dbra_rts`: Short code fragment that loads 3 into d1, then rotates d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `frag_add_beq_rts`: Short code fragment that adds d7 to d7, then branches if the last result was zero, then returns.
- `shift_multi_byte_value_left`: Shifts a 16-bit value in d7 left by d0 bit positions, pulling in new bytes from memory below the stack pointer in a5 when all bits of d7 have been shifted out.
- `frag_moveq_bsr_subq_bpl_rts`: Short code fragment that loads 1 into d0, then calls another routine, then subtracts 1 from d1, then branches if the last result was not negative, then loads 0 into d0, then returns.
- `evaluate_expression_tree_recursively`: Recursively evaluates a prefix-encoded expression tree stored in memory pointed to by a3, using d0 as an opcode selector passed to another routine and d1 as a running offset.
- `read_disk_sector_with_retries`: Stores a 16-bit value from d0 into offset 13734 and a long from a0 into offset 13736 of the global structure, then repeatedly calls disk read routines (seek, find matching entry, install cop1, read sector) in a retry loop.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a0, then calls another routine, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then returns.
- `frag_move_and_btst_bne_clr_rts`: Short code fragment that copies 253 to d0, then copies d0 to a fixed memory address, then masks d0 with the memory at an offset from a0, then copies d0 to a fixed memory address, then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then clears the memory at an offset from a0, then copies 253 to a fixed memory address, then returns.
- `initialize_four_disk_drive_structures`: Calls another routine to prepare each of four disk drive parameter blocks at offsets 13766, 13774, 13782, and 13790 relative to a5, passing the address of each block in a0 to the disk read routine.
- `read_floppy_disk_sector_data`: Reads a 32-track floppy disk sector by stepping the head via CIAB_PRB writes, polling bit 5 of CIAA_PRA for index pulse detection, then reading sectors through helper routines.
- `find_matching_entry_in_table`: Loops over up to 2 entries indexed from a table selected by a global word at offset 13734 of a5 multiplied by 12.
- `seek_and_read_disk_track_data`: Copies a write pointer from offset 13736 to offset 13740 of a global structure, computes a table entry by multiplying the value at offset 13734 by 12 and indexing into a local table, then divides a long value by 6232 to derive a track number stored at offset 13756 and an offset stored at offset 13762.
- `initialize_disk_and_wait_timer`: Loads the Amiga custom chip base into a6, sets INTREQ to clear pending interrupts, writes a pointer from offset 13758 of a5 into DSKPTH, configures DMACON, DSKSYNC, ADKCON, and DSKLEN, then sets CIAB timer low and high bytes to 212 and 139.
- `verify_and_unpack_bitwise_data`: Reads a pointer from offset 13758 of a5 and uses it as both source and destination.
- `reset_cia_and_poll_disk_ready`: Writes 125 to CIAB_PRB, then writes the masked value of byte at offset 1 of a0 (ANDed with 125) back to CIAB_PRB. Calls another routine, sets CIAB timer low and high bytes to 212 and 139, then polls up to 19 times: each iteration reads CIAB_ICR, sets bit 0 of CIAB_CRA, checks bit 5 of CIAA_PRA (disk ready), and if set clears bit 0 of CIAB_CRA and returns 0.
- `frag_move_nop_bsr_rts`: Short code fragment that copies 249 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 129 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 249 to a fixed memory address, then calls another routine, then returns.
- `frag_bset_bsr_rts`: Short code fragment that sets bit 2 of a fixed memory address, then calls another routine, then returns.
- `frag_bclr_bsr_rts`: Short code fragment that clears bit 2 of a fixed memory address, then calls another routine, then returns.
- `frag_bclr_bset_addq_bsr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then adds 2 to the memory at an offset from a0, then calls another routine, then returns.
- `frag_bset_bclr_subq_bsr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then subtracts 2 from the memory at an offset from a0, then calls another routine, then returns.
- `step_to_target_offset_with_flags`: Masks d0 with 65534 and subtracts the word at offset 2 of a0 to compute a signed difference.
- `frag_bsr_moveq_btst_beq_dbra_clr_rts`: Short code fragment that calls another routine, then loads 127 into d0, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then loops back while counting down d0, then clears the memory at an offset from a0, then returns.
- `frag_move_tst_bset_btst_beq_rts`: Short code fragment that copies 100 to a fixed memory address, then copies 8 to a fixed memory address, then tests a fixed memory address, then sets bit 0 of a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_tst_bset_btst_beq_rts_2`: Short code fragment that copies 87 to a fixed memory address, then copies 50 to a fixed memory address, then tests a fixed memory address, then sets bit 0 of a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_tst_bset_btst_beq_rts_3`: Short code fragment that copies 102 to a fixed memory address, then copies 1 to a fixed memory address, then tests a fixed memory address, then sets bit 0 of a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_moveq_tst_bset_btst_beq_dbra`: Short code fragment that copies 212 to a fixed memory address, then copies 139 to a fixed memory address, then loads 9 into d0, then tests a fixed memory address, then sets bit 0 of a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `install_cop1_and_enable_dma`: Reads a word from offset 13748 of a5, shifts it left by 3, and uses it to index into a source table.
