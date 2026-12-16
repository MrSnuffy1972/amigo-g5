# Game 5066 (U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05066). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903664 top-level bytes in 78 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 108 of 108 named (0 author symbols), 108 of 108 described (20 by rule, 34 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 608 of 608 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 238019 bytes, 47 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2897 of 2947 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 219147 |
| code | 7780 |
| data | 644845 |
| padding | 19604 |
| unused | 12288 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:Super! | 2 | 83 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:Ask | 2 | 183 | 5 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:unsqmgtr | 1 | 155 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:EndIf | 1 | 2 | 1 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:If | 2 | 413 | 15 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:load | 1 | 58 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 649 | 30 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:unsqmgtr#unpacked | 1 | 666 | 29 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:A.PRG (raw code file, load address unknown) | 1 | 657 | 17 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:SINE.TAB (raw code file, load address unknown) | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:B.PRG (raw code file, load address unknown) | 1 | 71 | 1 |

## Cases handled

- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:POW_BAR.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:CHR5.HUF: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:MISSION.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:SEL_BITS.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:CHR3.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:SINE.TAB: high-entropy data file (7.88 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:SHIN_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:GAMEOVER.SPR: high-entropy data file (7.91 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:PLANEBOB.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:BADDY_3.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:BACK8_5.SPR: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:MINI_PRO.SPR: high-entropy data file (7.83 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:STATUS.SPR: high-entropy data file (7.89 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:A_SPRITE.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:MAP9.HUF: high-entropy data file (7.64 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:UNLOGO.SPR: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:BADDY_10.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:CHR6.HUF: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:BADDY_8.SPR: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:MICK_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:GREG_PRO.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:BACK8.SPR: high-entropy data file (7.73 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:CHR4.HUF: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:BADDY_6.SPR: high-entropy data file (7.61 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:PROFILE2.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:PROFILES.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:BADDY_4.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:SHOP.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:CHR9.HUF: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:CHR7.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- runtime segment an address: 467 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:Super!: ByteKiller 1.3 (xfd) stream found by ancient scan (1672 -> 1748 bytes) but only 0 of 1 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:unsqmgtr: crunched executable unpacked with ancient scan (DefJam Cruncher 3.2 (xfd), 3796 -> 12288 bytes), 3 of 3 windows confirmed in reference RAM, loaded at an address: recovered as u8
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:A.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:SINE.TAB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:B.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf: blocks 1730-1737 (bytes 885760-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.17)
- 2 never-loaded region(s), 187895 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 13824 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:Super!

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:Ask

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_structure_and_query_flags`: Stores shifted pointer values into offsets 0 and 328 of the structure in a1, clears offset 588, then calls through a5 twice with command code 572 to query flag states at offsets 208 and 220 of a sub-structure, branching based on whether the first call returns zero.
- `check_flag_set_timer_2`: Reads a word from offset 328 of the structure in a1, shifts it left by 2 to form an index, and tests the corresponding longword entry in a table pointed to by a0.
- `check_flag_set_timer`: Reads a word from offset 328 of the structure in a1, shifts it left by 2 to form an index, and tests the corresponding longword entry in a table pointed to by a0.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:unsqmgtr

- `decompress_and_copy_to_chip_2`: Copies bytes from a compressed source buffer in a1 to a chip-memory destination starting at address a fixed address, checking each byte for a marker value of 23.
- `decompress_single_byte_entry`: Pops a longword from the stack into d0, extracts the low byte into d7, stores that word at the address in a5, sets the extend flag via CCR, rotates d0 right by one bit, and returns.
- `decompress_and_copy_to_chip`: Reads bytes from a source buffer in a1, checking for a marker byte of 23.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:EndIf

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:If

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table pointer, tracking the maximum value stored at each entry's indexed field.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `resolve_weapon_slot_assignments`: Clears several fields at offsets 84 through 92 of the structure in a1, then repeatedly looks up weapon entries from a table indexed by a slot counter, checking each entry for validity against thresholds stored at offsets 548 and 576 of a global state.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 10 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra_2`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 20 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `resolve_fragment_type_and_link`: Reads an index from the structure in a1, shifts it left by two, and selects the first nonzero pointer among table entries at offsets 28, 24, and 20 (in that priority order), storing the result at offset 340 of the structure; then reads the entry at offset 16 into offset 336.
- `check_player_status_flags`: Reads three type bytes at offsets 1 within indexed entries of a table in a0 (using indices from offsets 336, 340, and 0 of the structure in a1) and compares each against 36; if any match, it calls a routine via a5 with a size of 372 bytes.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 1 into d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_moveq_cmp_beq_tst_bne_bra`: Short code fragment that loads 1 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `load_and_validate_entry_pointer`: Reads an index from the structure in a1, shifts it left by 2, and checks whether the longword at offset 36 of the table in a0 is nonzero; if so, loads that pointer, calls two routines via function pointers (offsets 432 and 436 of a2) with command codes 372 and 378, stores the first result at offset 360 of the structure in a1, and returns -1 on success or 0 if either pointer was null.
- `poll_input_device_state`: Clears a longword at offset 328 of the structure in a1, then indexes a table in a0 by the value at offset 0 of that structure (shifted left by 2) and tests the entry.
- `query_joystick_device_state`: Calls through a5 repeatedly with command code 380 to read joystick or input device state, storing results into fields at offsets 600, 360, 368, and 364 of structures in a2 and a1.
- `poll_input_device_with_retry`: Calls through a5 with command code 380 to read input device state into offset 600 of the structure in a2, then loops retrying if the result is 10 or -1, checking a flag at offset 364 before each retry, and finally calls again with command code 372 using a different sub-structure pointer.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:load

- `load_game_from_disk`: Disables DMA, allocates an address bytes of chip memory via Exec, opens dos.library and reads the file "df0:a.prg" (1005 bytes) into a temporary buffer, then reads that file's data into the allocated block.
- `copy_block_backward_loop`: Loads the address a fixed address into a1 and sets d0 to 39968, then enters a loop that copies bytes backward from memory at a0 to memory at a1, decrementing both pointers and d0 each iteration until d0 reaches zero.
- `frag_move_subq_bne_jmp_eori_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code, then exclusive-ors 112 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_exit`: Calls the OS library, clears chip memory at two addresses using counted loops, copies copper list data from a table to custom registers, loads plane and sprite pointers conditionally based on flag bytes, sets display control values including bitplane width and position, then installs an exception handler vector and executes a trap instruction.
- `frag_move_lea_clr_jmp`: Short code fragment that copies 32767 to a fixed memory address, then copies 9984 to the status register, then loads the address of a fixed memory address into a7, then copies an address to a fixed memory address, then clears d0, then jumps to another point in the code.
- `load_and_verify_disk_sector`: Configures the disk DMA controller and CIA parallel port B, waits for a joystick button press on CIAA port A bit 5, then reads a sector from chip memory at address a fixed address.
- `merge_alternating_source_bits`: Waits until the word at a6 is nonzero, combines alternating bits from longs at a6 and a4 into d0, updates d6, and returns.
- `verify_chip_memory_signature`: Initializes a DMA-controlled region at a fixed address by writing control words through a3, clears the buffer, then repeatedly reads 16-bit values waiting for a non-zero word that is not 17545.
- `frag_lea_bsr_movea_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a6, then calls another routine, then copies a6 to a4, then returns.
- `read_128_decoded_longs`: Preserves working registers, prepares disk decoding, repeatedly reads a valid sector and stores 128 decoded longs through a1, then restores registers and returns.
- `frag_ext_divu_move_swap_rts`: Short code fragment that sign-extends d0, then divides d0 by 11 (unsigned), then copies d0 to d4, then swaps the halves of d0, then copies d0 to d5, then returns.
- `frag_bset_btst_beq_bclr_rts`: Short code fragment that sets bit 2 of the memory at a5, then tests bit 0 of d4, then branches if the last result was zero, then clears bit 2 of the memory at a5, then returns.
- `adjust_status_bits_iteratively`: Compares two byte values, modifies bits of a target byte based on their comparison results, and continues until the values are equal while executing a delay loop.
- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies d0 to a fixed memory address (4 times in a row), then copies d1 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `frag_move_moveq_subi_bsr_dbra_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then loads 5 into d5, then subtracts 546 from d0, then subtracts 273 from d1, then calls another routine, then copies 32768 to d6, then loops back while counting down d6, then loops back while counting down d5, then returns.
- `frag_move_moveq_addi_bsr_dbra_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then loads 5 into d5, then adds 546 to d0, then adds 273 to d1, then calls another routine, then copies 32768 to d6, then loops back while counting down d6, then loops back while counting down d5, then returns.
- `build_plane_copper_entries`: Writes a copper header with a display control word derived from a count register, then writes one bitplane pointer move pair per plane.
- `build_sprite_copper_entries`: Writes eight sprite pointer move pairs into a copper list, one per sprite, taking each 32-bit pointer from a source table.
- `frag_move_clr_rts`: Short code fragment that copies 12417 to the memory at an offset from a5, then copies 63697 to the memory at an offset from a5, then copies 48 to the memory at an offset from a5, then copies 224 to the memory at an offset from a5, then clears the memory at an offset from a5 (2 times in a row), then copies 0 to the memory at an offset from a5 (2 times in a row), then returns.
- `frag_move_rts_2`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address (2 times in a row), then copies an address to a fixed memory address, then copies 32767 to a fixed memory address, then copies 49192 to a fixed memory address, then returns.
- `frag_move_bset_rts`: Short code fragment that copies 16384 to a fixed memory address, then sets bit 15 of a fixed memory address, then copies a fixed memory address to a fixed memory address (2 times in a row), then copies 49152 to a fixed memory address, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movea.w) and then falls through into the code that follows, with no return of its own.
- `frag_movem_tst_beq_subq_bsr_move_rte`: Short code fragment that saves registers on the stack, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then calls another routine (2 times in a row), then copies 112 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `clear_global_and_call_repeatedly`: Writes zero to a global and then calls one unnamed routine four times in sequence.
- `fill_seven_byte_records`: Fills a fixed number of seven-byte records, each holding bytes derived from a running value and an unnamed routine's result, a zero byte, and a longword taken from a register.
- `mix_seed_from_raster_position`: Updates a seed longword by XOR and addition with a table value and a constant, mixing in a value read from the vertical position register.
- `add_strided_table_offsets`: Adds 4, 3, 2 and 1 in turn to bytes at intervals of eight bytes across four separate tables, each with a fixed entry count.
- `read_keyboard_serial_with_delay`: When a delay counter is zero, reads the keyboard serial byte, inverts it, shifts it into a stored value, and reloads the counter with a long delay when the low bit is clear.
- `process_menu_selection_action`: Reads a selection index from a global word, subtracts 80 to get an item number, reads a type byte from a table indexed by that number, computes a record address using two offset bytes and a multiply by 44, then branches on the type byte: type 5 loads display values, type 1 toggles a flag in the record, type 254 increments a selection byte, and type 255 decrements it, clearing the global index before returning.
- `reset_shop_state_and_clear_selection`: Writes the value 3822 to two consecutive 16-bit global variables, sets a selection-index byte to 255 as a sentinel, and returns.
- `process_record_table_entries`: Reads a byte from the buffer in a0 and if it is not zero, multiplies it by 44 to index into a table at a fixed address, then reads additional bytes to compute an offset.
- `frag_lea_cmpi_bne_move_addq_cmp`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then compares d0 with 48, then branches if the last result was not zero, then copies 79 to d0, then adds 1 to a2, then compares d0 with the memory at a3 (advancing a3), then branches if the last result was not zero.
- `frag_moveq_movea_move_adda_dbra_addq_rt`: Short code fragment that loads 6 into d5, then copies a1 to a3, then copies the memory at a2 to the memory at a3, then adds 44 to a2, then adds 44 to a3, then loops back while counting down d5, then adds 1 to a1, then returns.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:unsqmgtr#unpacked

- `initialize_game_and_jump`: Forbids Exec, zeroes chip memory at two locations via loops, copies a 624-byte block from ROM to chip RAM, sets up copper list entries and display registers, checks joystick button on CIAA port A bit 5, conditionally loads additional data, builds sprite pointer table from flag bytes, configures DMA and interrupt control, then jumps to the loaded program at chip RAM offset 4.
- `load_and_verify_disk_sector_2`: Configures the disk DMA controller and CIA parallel port B, waits for joystick button 5 on CIAA port A, then reads a sector via a helper routine.
- `merge_alternating_source_bits_2`: Waits until the word at a6 is nonzero, combines alternating bits from longs at a6 and a4 into d0, updates d6, and returns.
- `verify_chip_memory_signature_2`: Initializes a DMA-controlled region at a fixed address by writing control words through a3, clears the buffer, then repeatedly reads 16-bit values waiting for a non-zero word that is not 17545.
- `frag_lea_bsr_movea_rts_2`: Short code fragment that loads the address of the memory at an offset from a4 into a6, then calls another routine, then copies a6 to a4, then returns.
- `read_128_decoded_longs_2`: Preserves working registers, prepares disk decoding, repeatedly reads a valid sector and stores 128 decoded longs through a1, then restores registers and returns.
- `frag_ext_divu_move_swap_rts_2`: Short code fragment that sign-extends d0, then divides d0 by 11 (unsigned), then copies d0 to d4, then swaps the halves of d0, then copies d0 to d5, then returns.
- `frag_bset_btst_beq_bclr_rts_2`: Short code fragment that sets bit 2 of the memory at a5, then tests bit 0 of d4, then branches if the last result was zero, then clears bit 2 of the memory at a5, then returns.
- `adjust_status_bits_iteratively_2`: Compares two byte values, modifies bits of a target byte based on their comparison results, and continues until the values are equal while executing a delay loop.
- `frag_move_rts_3`: Short code fragment that copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies d0 to a fixed memory address (4 times in a row), then copies d1 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `frag_move_moveq_subi_bsr_dbra_rts_2`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then loads 5 into d5, then subtracts 546 from d0, then subtracts 273 from d1, then calls another routine, then copies 32768 to d6, then loops back while counting down d6, then loops back while counting down d5, then returns.
- `frag_move_moveq_addi_bsr_dbra_rts_2`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then loads 5 into d5, then adds 546 to d0, then adds 273 to d1, then calls another routine, then copies 32768 to d6, then loops back while counting down d6, then loops back while counting down d5, then returns.
- `build_plane_copper_entries_2`: Writes a copper header with a display control word derived from a count register, then writes one bitplane pointer move pair per plane.
- `build_sprite_copper_entries_2`: Writes eight sprite pointer move pairs into a copper list, one per sprite, taking each 32-bit pointer from a source table.
- `set_display_window_registers`: Writes four display window and data fetch start and stop values, then clears four bitplane control and modulo words, all through one base register.
- `frag_move_rts_4`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address (2 times in a row), then copies an address to a fixed memory address, then copies 32767 to a fixed memory address, then copies 49192 to a fixed memory address, then returns.
- `frag_move_bset_rts_2`: Short code fragment that copies 16384 to a fixed memory address, then sets bit 15 of a fixed memory address, then copies a fixed memory address to a fixed memory address (2 times in a row), then copies 49152 to a fixed memory address, then returns.
- `frag_movem_tst_beq_subq_bsr_move_rte_2`: Short code fragment that saves registers on the stack, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then calls another routine (2 times in a row), then copies 112 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `clear_global_and_call_repeatedly_2`: Writes zero to a global and then calls one unnamed routine four times in sequence.
- `fill_seven_byte_records_2`: Fills a fixed number of seven-byte records, each holding bytes derived from a running value and an unnamed routine's result, a zero byte, and a longword taken from a register.
- `mix_seed_from_raster_position_2`: Updates a seed longword by XOR and addition with a table value and a constant, mixing in a value read from the vertical position register.
- `add_strided_table_offsets_2`: Adds 4, 3, 2 and 1 in turn to bytes at intervals of eight bytes across four separate tables, each with a fixed entry count.
- `read_keyboard_serial_with_delay_2`: When a delay counter is zero, reads the keyboard serial byte, inverts it, shifts it into a stored value, and reloads the counter with a long delay when the low bit is clear.
- `process_shop_menu_input`: Reads a global selection index, subtracts 50, then reads a type byte from a table at offset 46 and dispatches on it: type 5 or 1 branch to separate handlers; otherwise the remaining index value selects incrementing or decrementing a cursor byte in a table at offset 38, with boundary checks against sentinel values.
- `reset_shop_state_and_clear_selection_2`: Writes the value 3822 to two consecutive 16-bit global variables at a fixed address and a fixed address, sets a selection-index byte at a fixed address to 255 as a sentinel value, then returns.
- `parse_command_stream_a0`: Reads a null-terminated command stream from the buffer pointed to by a0, parsing it byte-by-byte in a loop.
- `frag_lea_cmpi_bne_move_addq_cmp_2`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then compares d0 with 48, then branches if the last result was not zero, then copies 79 to d0, then adds 1 to a2, then compares d0 with the memory at a3 (advancing a3), then branches if the last result was not zero.
- `frag_moveq_movea_move_adda_dbra_addq_rt_2`: Short code fragment that loads 6 into d5, then copies a1 to a3, then copies the memory at a2 to the memory at a3, then adds 44 to a2, then adds 44 to a3, then loops back while counting down d5, then adds 1 to a1, then returns.
- `reset_enemy_positions`: Calls another routine six times, stores 3000 into two global variables, sets two 16-bit globals to one, subtracts 64 from each of six global position values, then jumps to the main game loop via a vector.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:A.PRG (raw code file, load address unknown)

- `frag_bra_ori_jmp`: Short code fragment that jumps to another point in the code, then merges 0 into d7, then jumps to another point in the code.
- `load_disk_data_into_buffer`: Retries loading data up to three times, then configures floppy hardware via CIA registers and DMACON, searches a table for a matching entry by comparing case-insensitive strings, copies 32-byte records into a global buffer at the pointer stored in memory, and reinitializes DMA channels.
- `seek_disk_track_by_division`: Divides the input value in d0 by 11 (using divu), compares the quotient with a global variable at offset a fixed address, and returns immediately if they match.
- `decode_disk_sector_data`: Configures the floppy disk controller registers (disk length, DMA control, audio downmix, sync), waits for the drive ready signal via CIAA port A bit 5, then reads sectors from a buffer searching for a sync marker word of 17545.
- `toggle_bit_and_set_display`: Reads a global counter and CIAB_PRB, increments or decrements the counter based on bit 1 of CIAB_PRB, toggles bit 2 of CIAB_PRB, stores an offset from a global pointer into offset 32 of the structure in a6, waits for bit 5 of CIAA_PRA to clear, then writes value 39664 to offsets 36 and 156 of the structure and sets a global flag.
- `set_floppy_disk_stepping_rate`: Validates that the input in d6 is at most 165, then drives CIA-B handshake and step pulses to move the floppy head toward a target track stored in a global variable, using delay loops between steps.
- `configure_cia_port_b_output`: Sets bits 3, 6, 5, and 4 while clearing bits 7 and 3 in the CIA-PRB register at a fixed address to establish a specific output line configuration.
- `reset_floppy_controller_state`: Sets bit 1 of CIA-PRB, then polls bit 4 of CIAA-PRA in a loop while pulsing bit 0 of CIA-PRB with delay loops; once the polled bit clears it zeroes two global variables and sets bit 2 of CIA-PRB.
- `parse_string_to_hash_value`: Counts the length of a null-terminated string in a0, computes a hash by multiplying the length by 13 and adding each character (converting lowercase to uppercase), masks the result with 2047, then subtracts 72 from the low word and returns it in d1.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_bsr_rts_lea_move`: Short code fragment that calls another routine, then returns, then loads the address of a fixed memory address into a0, then calls another routine, then copies 65535 to the memory at a0 (advancing a0), then copies 65534 to the memory at a0 (advancing a0), then returns.
- `build_display_processor_lists`: Calls a helper routine that initializes a buffer pointed to by a0, then writes three blocks of 16 pairs into that buffer.
- `build_display_processor_lists_2`: Writes display processor list entries into memory at a0: first three move instructions referencing address a fixed address with increasing offsets, then seven wait-and-jump instructions referencing address a fixed address.
- `set_agnes_display_mode_registers`: Writes to Amiga custom registers to configure a 32-color non-interlaced display mode, sets window start and stop positions, sets BPL1MOD and BPL2MOD to 120, then enables DMA for bitplane and color fetches.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies an address to the memory at an offset from a6, then copies the memory at an offset from a6 to d2, then returns, then copies an address to a fixed memory address, then copies 49184 to the memory at an offset from a6, then returns.
- `copy_bitplane_data_from_buffer`: Copies word-sized entries from a global source table at a fixed address into a destination starting at a fixed address using nested loops over 200 rows and 3 columns, then contains an interrupt handler that saves registers, acknowledges interrupts via INTREQ, and re-enables DMA.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +25 Defjam - Genesis - Angels].adf:B.PRG (raw code file, load address unknown)

- `save_registers_init_chip`: Writes 135 to the CIA PRB register, stores all CPU data and address registers into consecutive global variables starting at offset a fixed address, calls another routine, then polls bit 6 of CIAA PRA in a loop until it clears.
