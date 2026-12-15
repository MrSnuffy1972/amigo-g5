# Game 5068 (U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05068). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901504 top-level bytes in 77 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 53 of 53 named (0 author symbols), 53 of 53 described (16 by rule, 23 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 134 of 134 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 225731 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1665 of 1714 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 228652 |
| code | 5774 |
| data | 635804 |
| padding | 19498 |
| unused | 11776 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:Super! | 2 | 83 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:type | 2 | 363 | 12 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:load | 1 | 58 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:wait | 2 | 395 | 13 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 74 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:A.PRG (raw code file, load address unknown) | 1 | 660 | 17 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:SINE.TAB (raw code file, load address unknown) | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:B.PRG (raw code file, load address unknown) | 1 | 71 | 1 |

## Cases handled

- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:POW_BAR.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:CHR5.HUF: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:MISSION.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:SEL_BITS.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:CHR3.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:SINE.TAB: high-entropy data file (7.88 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:SHIN_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:GAMEOVER.SPR: high-entropy data file (7.91 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:PLANEBOB.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:BADDY_3.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:BACK8_5.SPR: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:MINI_PRO.SPR: high-entropy data file (7.83 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:STATUS.SPR: high-entropy data file (7.89 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:A_SPRITE.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:MAP9.HUF: high-entropy data file (7.64 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:BADDY_10.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:CHR6.HUF: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:BADDY_8.SPR: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:MICK_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:GREG_PRO.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:BACK8.SPR: high-entropy data file (7.73 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:CHR4.HUF: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:BADDY_6.SPR: high-entropy data file (7.61 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:PROFILE2.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:PROFILES.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:BADDY_4.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:SHOP.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:CHR9.HUF: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:CHR7.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- runtime segment an address: 56 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:Super!: ByteKiller 1.3 (xfd) stream found by ancient scan (1672 -> 1748 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:A.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:SINE.TAB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:B.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf: blocks 861-861 (bytes 440832-441344) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.77)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf: blocks 1730-1737 (bytes 885760-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.17)
- 2 never-loaded region(s), 187895 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 13824 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:Super!

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_mission_dialogue_state`: Initializes dialogue state fields in a mission structure by resetting counters at offsets 208, 212, 604, 608, and 612, then loads specific string pointers from a table indexed by the mission ID into offsets 600, 604, and 608.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_scroll_offset_and_read_byte`: Computes an index by shifting a long at offset 220 of the structure in a1 left by 2, adding the value at offset 224, then reads a byte from a buffer in a0 at that computed index into d2.
- `compute_scroll_index_dispatch`: Computes an index by shifting the long at offset 220 of the structure in a1 left by two bits, adds the value at offset 224, reads a byte from the table in a0 at that computed offset, then calls through a5 with function code 240 and the pointer at offset 300 of the structure in a2.
- `advance_dialogue_and_check_triggers`: Increments a counter at offset 224 of the structure in a1, reads a byte from a table indexed by offset 220 and compares it to the counter.
- `initialize_game_state_flags`: Stores 1 at offset 616 of the structure in a2 and 1 at offset 208 of the structure in a1, then repeatedly calls the routine pointed to by a5 with size 232 in d0 and source pointers loaded from offsets within the a2 structure.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:load

- `load_and_jump_to_program`: Disables DMA, allocates a fixed address bytes of chip memory via the kernel, opens dos.library, reads a file into the allocated buffer, closes the file, restores interrupts and DMA, sets supervisor state, copies 1000 bytes of initialization data to address 60000, then jumps to that address with the loaded buffer offset by 28 as its argument.
- `copy_memory_backwards_block`: Copies a block of 40000 bytes backwards by setting a1 to address a fixed address and advancing both a0 and a1 downward from that destination using a loop that moves bytes from negative offsets of a0 to negative offsets of a1.
- `frag_move_subq_bne_jmp_eori_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code, then exclusive-ors 112 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:wait

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a global pointer, tracking the maximum value found in a field indexed by each entry's count.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `resolve_mission_dialogue_index`: Reads a word from hardware register 29188, computes an index by adding a value to the structure pointer in a1, shifting right by two, and storing it back at offset 0 of that structure.
- `parse_digit_string_from_table`: Reads a byte from a table indexed by a value at offset 220 of the structure in a1, stores it as a count at offset 224, then loops reading successive bytes and converting ASCII digits (values 48 to 57) into a numeric result stored at offset 216.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `initialize_scroll_position_fields`: Reads the long at offset 216 of the structure in a1, halves it via a logical right shift by 1, calls two library routines with constants 30 and 60 as arguments, and stores results into offsets 212, 220, and 208 of the same structure.
- `parse_mission_dialogue_digits`: Reads a pointer from a table indexed by the mission index at offset 0 of the structure in a1, stores it at offset 220, then iterates over bytes in that data reading ASCII digit characters (values 48 to 57) and converting them into numeric values stored at offsets 236, 240, and 244.
- `parse_digit_from_sprite_table`: Reads a byte from a sprite data table indexed by two offsets stored in a structure, checks whether it falls between decimal 48 and 57 (ASCII digits), and if so calls another routine with function code 3 and value 260 before incrementing the offset and branching back to the loop start.
- `update_scroll_offset_with_clamp_2`: Reads two ASCII digit bytes from a table indexed by a counter at offset 220 of the structure in a1, converts them to a numeric value by subtracting 48 and combining via multiplication by 10, then stores the result at offset 224.
- `update_scroll_offset_with_clamp`: Reads a byte from a table indexed by a counter at offset 220 of the structure in a1, subtracts 48, and stores the result at offset 224; if the value exceeds 24 it calls another routine through a5.
- `run_timed_dialogue_loop`: Stores 60 at offset 228 and 1 at offset 232 of the structure in a1, then enters a loop that makes several library calls through a5 (with function codes from d0 values 248 and 10) while checking a return value.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_lea_bsr_btst_bne_bra`: Short code fragment that saves registers on the stack, then copies 135 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_buffers_and_structures`: Clears a large memory area with zeros, fills another area with 65535, calls another routine in a loop, and then populates several fields in a structure using values from a table and a pointer in a6.
- `load_sprite_data_from_resource`: Clears 100 longwords starting at offset 400 of the structure in a0, then reads bytes from a global stream pointer and matches them against a lookup table at an absolute address.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:A.PRG (raw code file, load address unknown)

- `frag_bra_ori_jmp`: Short code fragment that jumps to another point in the code, then merges 0 into d7, then jumps to another point in the code.
- `load_disk_data_records`: Retries up to three times by calling an external routine; on success it initializes Amiga hardware registers, reads a disk sector into a buffer at global offset a fixed address, searches for a matching record by comparing case-insensitive strings from the input structure and the read buffer, then copies 32-byte data records from the matched entry into a global output buffer.
- `seek_disk_track_by_division`: Divides the input value in d0 by 11 (using divu), compares the quotient with a global variable at offset a fixed address, and returns immediately if they match.
- `decode_disk_sector_data`: Configures the floppy disk controller registers (disk length, DMA control, ADKCON, sync word) and waits for the drive motor to be ready by polling a status bit.
- `read_joystick_and_set_mode`: Reads a global variable at address a fixed address into d6, tests bit 1 of CIAB_PRB and bit 0 of d6 to decide whether to decrement or increment the counter, then writes it back and toggles bit 2 of CIAB_PRB.
- `set_floppy_disk_stepping_rate`: Validates that the input in d6 is at most 165, then drives CIA-B handshake and step pulses to move the floppy head toward a target track stored in a global variable, using delay loops between steps.
- `configure_cia_port_b_output`: Sets bits 3, 6, 5, and 4 while clearing bits 7 and 3 in the CIA-PRB register at a fixed address to establish a specific output line configuration.
- `reset_floppy_controller_state`: Sets bit 1 of CIA-PRB, then polls bit 4 of CIAA-PRA in a loop while pulsing bit 0 of CIA-PRB with delay loops; once the polled bit clears it zeroes two global variables and sets bit 2 of CIA-PRB.
- `parse_string_to_hash_value`: Counts the length of a null-terminated string pointed to by a0, then iterates over each character converting lowercase letters to uppercase by subtracting 32, accumulating a running value that is multiplied by 13 per character with sign tracking via XOR against 13.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_bsr_rts_lea_move`: Short code fragment that calls another routine, then returns, then loads the address of a fixed memory address into a0, then calls another routine, then copies 65535 to the memory at a0 (advancing a0), then copies 65534 to the memory at a0 (advancing a0), then returns.
- `build_copperlist_display_entries`: Calls another routine to set up a buffer pointer in a0, then writes three blocks of copper-move instructions into that buffer.
- `build_display_list_entries`: Writes display list move and load commands into a buffer pointed to by a0: first three entries with y-coordinate starting at 224 incrementing by 4 and data addresses spaced 40 bytes apart, then seven entries with y-coordinate starting at 288 incrementing by 4 pointing to a second data block.
- `set_agnes_display_mode_registers`: Writes to Amiga custom registers to configure a 32-color non-interlaced display mode, sets window start and stop positions, sets BPL1MOD and BPL2MOD to 120, then enables DMA for bitplane and color fetches.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies an address to the memory at an offset from a6, then copies the memory at an offset from a6 to d2, then returns, then copies an address to a fixed memory address, then copies 49184 to the memory at an offset from a6, then returns.
- `copy_bitplane_data_from_buffer`: Copies word-sized entries from a global source table at a fixed address into a destination starting at a fixed address using nested loops over 200 rows and 3 columns, then contains an interrupt handler that saves registers, acknowledges interrupts via INTREQ, and re-enables DMA.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok].adf:B.PRG (raw code file, load address unknown)

- `save_registers_init_chip`: Writes 135 to the CIA PRB register, stores all CPU data and address registers into consecutive global variables starting at offset a fixed address, calls another routine, then polls bit 6 of CIAA PRA in a loop until it clears.
