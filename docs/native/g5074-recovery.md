# Game 5074 (U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05074). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901872 top-level bytes in 78 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 63 of 63 named (0 author symbols), 63 of 63 described (16 by rule, 30 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 145 of 145 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 225731 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1843 of 1892 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 229958 |
| code | 6270 |
| data | 618214 |
| padding | 19782 |
| unused | 27648 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:Super! | 2 | 83 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:type | 2 | 363 | 12 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:unsqmtr.exe | 2 | 68 | 4 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:load | 1 | 58 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:wait | 2 | 395 | 13 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 184 | 9 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:A.PRG (raw code file, load address unknown) | 1 | 660 | 17 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:SINE.TAB (raw code file, load address unknown) | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:B.PRG (raw code file, load address unknown) | 1 | 71 | 1 |

## Cases handled

- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:POW_BAR.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:CHR5.HUF: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:MISSION.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:SEL_BITS.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:CHR3.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:SINE.TAB: high-entropy data file (7.88 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:SHIN_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:GAMEOVER.SPR: high-entropy data file (7.91 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:PLANEBOB.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:BADDY_3.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:BACK8_5.SPR: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:MINI_PRO.SPR: high-entropy data file (7.83 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:STATUS.SPR: high-entropy data file (7.89 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:A_SPRITE.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:MAP9.HUF: high-entropy data file (7.64 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:BADDY_10.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:CHR6.HUF: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:BADDY_8.SPR: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:MICK_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:GREG_PRO.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:BACK8.SPR: high-entropy data file (7.73 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:CHR4.HUF: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:BADDY_6.SPR: high-entropy data file (7.61 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:PROFILE2.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:PROFILES.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:BADDY_4.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:SHOP.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:CHR9.HUF: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:CHR7.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- runtime segment an address: 78 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:Super!: ByteKiller 1.3 (xfd) stream found by ancient scan (1672 -> 1748 bytes) but only 0 of 1 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:A.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:SINE.TAB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:B.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 2 never-loaded region(s), 187895 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:Super!

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_mission_dialog_state`: Initializes mission dialog state by clearing counters at offsets 208, 212, 604, 608, 612 and 632 of a global structure, then loads sprite or graphic data for the current mission entry from a table indexed through a0.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_byte_offset_and_dispatch`: Reads a long from offset 220 of the structure in a1, shifts it left by 2, adds the value at offset 224, then reads a byte from a table indexed through a0 using that computed offset into d2.
- `compute_byte_offset_and_dispatch_2`: Computes a byte offset by reading a long at offset 220 of the structure in a1, shifting it left by two bits, adding the value at offset 224, then reads a byte from a table indexed by that offset.
- `advance_dialog_and_check_flags`: Increments a counter at offset 224 of the structure in a1, then compares it against a byte value from a table indexed through a0.
- `initialize_game_state_fields`: Stores 1 at offset 616 of the structure in a2, then repeatedly calls through a5 with d0 set to 232 and various source pointers loaded from offsets in a2 (216, 220, 148, 248, 292) or derived by adding 1000 to a previous pointer.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:unsqmtr.exe

- `decompress_byte_stream`: Reads compressed tokens from a source region pointed to by a1, using helper routines to fetch bits or bytes.
- `frag_moveq_bsr_addx_dbra_rts`: Short code fragment that loads 0 into d2, then calls another routine, then adds d2 and the extend flag to d2, then loops back while counting down d1, then returns.
- `frag_move_lsr_bne_bsr_roxr_rts`: Short code fragment that copies d0 to a fixed memory address, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then rotates d0 right through the extend flag by 1, then returns.
- `pop_longword_from_stack`: Reads a longword from the address pointed to by a0 minus 4 (the top of the stack), XORs it with d5, and returns.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:load

- `load_game_from_disk`: Disables DMA and interrupts, allocates an address bytes of chip memory, opens "dos.library", opens the file "df0:a.prg" in exclusive mode, reads its entire contents into the allocated buffer, then closes the file.
- `copy_memory_block_backwards`: Loads the constant a fixed address into a1 and 40000 into d0, then compares a0 against a1; if a0 is greater or equal it skips ahead.
- `frag_move_subq_bne_jmp_eori_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code, then exclusive-ors 112 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:wait

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries to find the maximum value stored in a field, then if allocation succeeds writes a small header containing that maximum, fills a buffer with sequential words starting from 3 and incrementing by 2, and sets up a stack frame.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_mission_string_fields`: Reads a base index from the structure in a1, looks up a string pointer from a table via a0, then parses fields from that string: it extracts numeric values by scanning for digit characters (ASCII 48-57) and stores them at offsets 208, 212, and 216 of the structure.
- `parse_digit_string_loop`: Reads a base index from the structure in a1, looks up a byte value from a table indexed by that value through a0, and stores it at offset 224.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_timing_offsets_and_branch`: Reads the long at offset 216 of the structure in a1, shifts it right by 1, passes that value with d2 set to 30 through a call via a5 at offset 18, and stores the result at offset 212.
- `parse_digit_string_table_entry`: Reads a pointer from a table indexed by the value at offset 0 of the structure in a1 and stores it at offset 220, then clears offsets 224 and 228 to zero.
- `validate_digit_pair`: Reads two consecutive bytes from a display-character table indexed by a counter at offset 220 of the structure in a1 plus an offset at 244, and checks that both are ASCII digits (between 48 and 57).
- `compute_queue_position_offsets_2`: Reads two ASCII digit bytes from a table indexed by a counter at offset 220 of the structure in a1, subtracting 48 to convert them to numeric values, and combines them (tens digit multiplied by 10 plus ones digit) to compute a position value stored at offset 224.
- `compute_queue_position_offsets`: Reads two ASCII digit bytes from a table indexed by counters in the structure at a1, subtracting 48 to convert them to numeric values and storing results at offsets 224 and 228.
- `allocate_and_initialize_entries`: Stores 60 at offset 228 of the structure in a1 and 1 at offset 232, then compares them.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_jump_to_loaded`: Calls sub-routines to load game data from disk, then sets the custom interrupt-enable and DMA-control registers to allow all interrupts and DMA channels.
- `frag_move_jmp`: Short code fragment that copies 208 to a fixed memory address, then jumps to another point in the code.
- `patch_trap_vectors_conditionally`: Loads a constant long word (two NOP instructions) into d0 and reads a table of 16-bit patch selectors from a data block pointed to by a0 via PC-relative addressing.
- `clear_memory_area_and_initialize`: Copies two words from offsets 2 and 28 of the structure in a6 into the structure at a4, stores 32767 at offsets 154 and 150 of the structure in a6, sets offset 128 to point to offset 720 of a4, then clears 2000 longwords starting at offset 3072 of a4 using a loop.
- `process_joystick_input_byte`: Tests bit 3 of a word at offset 30 of the structure in a6 and reads a byte from CIA port B at offset 7169 of a5.
- `copy_data_with_loop_and_finalize`: Sets up source and destination pointers from offsets in a4 and two index tables, then loops 6 times calling a subroutine that copies word pairs using the indices.
- `copy_seven_longwords_at_stride`: Copies seven longwords from a source area into the destination at spacing of 40 bytes.
- `copy_bytes_in_nested_loops`: Sets up source, destination, and index pointers from offsets in a4, then runs a nested loop: the inner loop iterates 40 times reading bytes from the index table at offset 944 of a4 and calling a copy subroutine for each byte, incrementing a column counter d3.
- `copy_seven_bytes_at_stride`: Copies seven bytes from a source area into destination positions spaced 40 bytes apart.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:A.PRG (raw code file, load address unknown)

- `frag_bra_ori_jmp`: Short code fragment that jumps to another point in the code, then merges 0 into d7, then jumps to another point in the code.
- `process_floppy_disk_command_records`: Retries a hardware operation up to three times by calling an external routine at a fixed address.
- `seek_disk_track_by_division`: Divides the input value in d0 by 11 (using divu), compares the quotient with a global variable at offset a fixed address, and returns immediately if they match.
- `decode_disk_track_nibbles`: Configures Amiga disk hardware registers (DMACON, ADKCON, DSKSYNC, DSKLEN) to read a track, waits for the disk-ready signal via CIAA_PRA bit 5, then calls a sub-routine to initiate the read.
- `poll_joystick_and_toggle_disk`: Reads CIAB_PRB to check the fire button state, increments or decrements a global counter based on bit 0, then toggles bit 2 of CIAA_PRA. It computes an address by adding 14080 to a global pointer and stores it at offset 32 of the structure in a6, waits for bit 5 of CIAA_PRA to clear, writes 39408 twice to offset 36, stores 2 at offset 156, sets a global byte to 255, and returns zero.
- `set_floppy_disk_stepping_rate`: Validates that the input in d6 is at most 165, then drives CIA-B handshake and step pulses to move the floppy head toward a target track stored in a global variable, using delay loops between steps.
- `configure_cia_port_b_output`: Sets bits 3, 6, 5, and 4 while clearing bits 7 and 3 in the CIA-PRB register at a fixed address to establish a specific output line configuration.
- `reset_floppy_controller_state`: Sets bit 1 of CIA-PRB, then polls bit 4 of CIAA-PRA in a loop while pulsing bit 0 of CIA-PRB with delay loops; once the polled bit clears it zeroes two global variables and sets bit 2 of CIA-PRB.
- `parse_string_into_numeric_value`: Counts the length of a null-terminated string pointed to by a0, then iterates through each character multiplying the running total by 13 and adding the character value (converting lowercase letters to uppercase by subtracting 32), masking the result with 2047.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_bsr_rts_lea_move`: Short code fragment that calls another routine, then returns, then loads the address of a fixed memory address into a0, then calls another routine, then copies 65535 to the memory at a0 (advancing a0), then copies 65534 to the memory at a0 (advancing a0), then returns.
- `build_copperlist_display_entries`: Calls another routine to set up a buffer pointer, then writes three blocks of copper-move instructions into that buffer.
- `build_blitter_list_in_memory`: Writes copper-move and blitter-command word pairs into a buffer pointed to by a0 using two sequential loops.
- `set_agnes_display_mode_registers`: Writes to Amiga custom registers to configure a 32-color non-interlaced display mode, sets window start and stop positions, sets BPL1MOD and BPL2MOD to 120, then enables DMA for bitplane and color fetches.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies an address to the memory at an offset from a6, then copies the memory at an offset from a6 to d2, then returns, then copies an address to a fixed memory address, then copies 49184 to the memory at an offset from a6, then returns.
- `copy_bitplane_data_from_buffer`: Copies word-sized entries from a global source table at a fixed address into a destination starting at a fixed address using nested loops over 200 rows and 3 columns, then contains an interrupt handler that saves registers, acknowledges interrupts via INTREQ, and re-enables DMA.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Earok][t +7 SR - Valhalla].adf:B.PRG (raw code file, load address unknown)

- `save_registers_init_chip`: Writes 135 to the CIA PRB register, stores all CPU data and address registers into consecutive global variables starting at offset a fixed address, calls another routine, then polls bit 6 of CIAA PRA in a loop until it clears.
