# Game 3567 (evolution cryser (1989)(kingsoft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03567). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (917456 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 294 of 294 named (0 author symbols), 294 of 294 described (150 by rule, 124 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1191 of 1191 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1024 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3813 of 3813 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 23198 |
| code | 28660 |
| data | 807739 |
| padding | 3 |
| unused | 57856 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Evolution Cryser (1989)(Kingsoft).adf:bootblock | 1 | 97 | 5 |
| logged disk load from Evolution Cryser (1989)(Kingsoft).adf boot-block load | 1 | 94 | 3 |
| logged disk load from Evolution Cryser (1989)(Kingsoft).adf boot-block load | 1 | 117 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3351 | 260 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 243 | 15 |
| Evolution Cryser (1989)(Kingsoft).adf bytes 290816-291328 (code never loaded by a reference run) | 1 | 2 | 1 |
| Evolution Cryser (1989)(Kingsoft).adf bytes 293376-293888 (code never loaded by a reference run) | 1 | 33 | 0 |

## Cases handled

- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: custom-format (non-DOS) disk, 1645 non-empty blocks: matched against track-loaded segments
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 4E75) A7=an address (A7)=an address, slid to exec.library -an address): 552 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: the boot block reads 22528 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: the boot block reads 512 bytes from disk offset 867328 to an address (found statically); recovered as a unit
- 4 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-rs-m1500): 716 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 130 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: bytes 290816-291328 look like code no run loaded: recovered position-independently (load address unknown)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: bytes 293376-293888 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target, 1 immediate+address
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: 4 logged loads cover 24064 bytes of the image
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: 27 track-loaded blocks found in recovered runtime segments and classified through them
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 2-29 (bytes 1024-15360) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.23)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 31-31 (bytes 15872-16384) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 33-33 (bytes 16896-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 35-35 (bytes 17920-18432) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 37-37 (bytes 18944-19456) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 39-97 (bytes 19968-50176) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.00)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 99-99 (bytes 50688-51200) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 101-101 (bytes 51712-52224) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 103-103 (bytes 52736-53248) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 105-105 (bytes 53760-54272) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 107-107 (bytes 54784-55296) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 109-109 (bytes 55808-56320) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 111-111 (bytes 56832-57344) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 113-171 (bytes 57856-88064) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.16)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 173-173 (bytes 88576-89088) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 175-175 (bytes 89600-90112) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 177-177 (bytes 90624-91136) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 179-179 (bytes 91648-92160) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 181-181 (bytes 92672-93184) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 183-183 (bytes 93696-94208) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 185-185 (bytes 94720-95232) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.08)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 187-381 (bytes 95744-195584) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.05)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 391-437 (bytes 200192-224256) outside the filesystem hold data, not code (opcode density 0.013, entropy 5.27)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 439-484 (bytes 224768-248320) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.42)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 487-505 (bytes 249344-259072) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.64)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 507-507 (bytes 259584-260096) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.73)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 509-523 (bytes 260608-268288) outside the filesystem hold data, not code (opcode density 0.005, entropy 1.81)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 527-528 (bytes 269824-270848) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.16)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 531-538 (bytes 271872-275968) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.05)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 540-555 (bytes 276480-284672) outside the filesystem hold data, not code (opcode density 0.003, entropy 1.80)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 557-558 (bytes 285184-286208) outside the filesystem hold data, not code (opcode density 0.045, entropy 3.62)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 566-566 (bytes 289792-290304) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.01)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 595-709 (bytes 304640-363520) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.49)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 712-832 (bytes 364544-426496) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.92)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 838-924 (bytes 429056-473600) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.44)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 938-956 (bytes 480256-489984) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.24)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 962-1048 (bytes 492544-537088) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.85)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 1062-1250 (bytes 543744-640512) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.94)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 1259-1447 (bytes 644608-741376) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.33)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 1456-1549 (bytes 745472-793600) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.48)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 1552-1644 (bytes 794624-842240) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.95)
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 1653-1693 (bytes 846336-867328) hold ASCII text
- evolution cryser (1989)(kingsoft)/Evolution Cryser (1989)(Kingsoft).adf: blocks 1696-1715 (bytes 868352-878592) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.30)
- 1 never-loaded region(s), 512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Evolution Cryser (1989)(Kingsoft).adf:bootblock

- `load_disk_blocks_via_doio`: Loads two disk blocks by filling an IORequest in a1 with command 2, setting offsets at bytes 36, 40, and 44 to source addresses and lengths, then calling the DoIO dispatch at offset -456 from the Exec base loaded from absolute address 4.
- `initialize_disk_dma_and_start_motor`: Writes values to ADKCON, DSKLEN, DSKPTH, DSKSYNC, and INTREQ hardware registers, sets the DMA control register to enable DMA channels with a buffer address of an address, calls another routine, then tests bit 1 of the disk track register; if set, it writes to INTREQ and DMACON before returning.
- `frag_bclr_bset_move_dbra_bsr_rts_4`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 7096 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `frag_btst_bne_rts_4`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `decode_disk_sector_data_buffer`: Validates a header at address an address by checking two consecutive 16-bit words for the value 17545, then extracts and combines nibbles masked with 85 from bytes at offsets 2 and 6 to compare against d3; if they match, it loops up to 511 times decoding pairs of bytes from the data area by masking each with 85, shifting one left by 1, and OR-ing them together, storing each decoded byte into the buffer pointed to by a0.

### logged disk load from Evolution Cryser (1989)(Kingsoft).adf boot-block load

- `decompress_bitpacked_data_block`: Decompresses a bit-packed stream into a buffer starting at chip RAM address a fixed address by reading control bits one at a time and calling helper routines to refill the bit buffer and extract multi-bit fields.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Evolution Cryser (1989)(Kingsoft).adf boot-block load

- `frag_move_lea_bsr_jmp`: Short code fragment that copies 493 to d0, then copies 37888 to d7, then loads the address of a fixed memory address into a0, then calls another routine, then jumps to another point in the code.
- `frag_move_movem_bsr_ori_rts`: Short code fragment that copies a fixed memory address to d5, then copies 32767 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then merges 32768 into d5, then copies d5 to a fixed memory address, then returns.
- `manage_disk_motor_and_track`: Sets bit 2 of CIAB port B, calls subroutines to read track data and divide by 11, then conditionally clears or sets that bit based on the quotient's parity.
- `initialize_dma_channels`: Sets up multiple hardware registers related to disk and DMA control, including enabling specific DMA channels and configuring data transfer parameters.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d6, then loops back while counting down d6, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_bclr_bset_move_dbra_bsr_rts`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 7096 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bsr_bra_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code, then returns.
- `decode_data_block_checksum_match`: Scans a table at chip RAM address a fixed address for two consecutive words equal to 17545, then extracts and combines bits masked with 85 from bytes at offsets 2 and 6 of the matching entry, comparing the result against d3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `swap_vectors_run_main_loop`: Saves the current VBI and horizontal-blank vector handlers into global storage, installs replacement handlers, then calls several initialization subroutines that set up game state flags, entity counters, and display buffers.
- `frag_movem_move_btst_bne_bra`: Short code fragment that saves registers on the stack, then copies the status register to the stack, then copies a fixed memory address to d0, then tests bit 3 of d0, then branches if the last result was not zero, then jumps to another point in the code.
- `read_cia_serial_data`: Reads the CIAA serial data register, rotates it right by one bit, complements it, clears the serial data register, stores the result into a global variable, then restores registers from the stack and jumps to another routine.
- `frag_lea_move_nop_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 50400 to d7, then copies 617 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 50400 to d7, then copies 716 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies 63000 to d7, then copies 815 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies 63000 to d7, then copies 939 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d7, then returns.
- `scan_memory_for_data_tag`: Calls another routine with a1 pointing to chip RAM, d0 and d1 set to 1, and d2 loaded with 10385.
- `tiny_st_rts`: Small routine of 2 instructions that sets d7 to all ones, then returns.
- `frag_lea_move_nop_bsr_rts_5`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d7, then copies 1063 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_6`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d7, then copies 1260 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_7`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d7, then copies 1457 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_8`: Short code fragment that loads the address of a fixed memory address into a0, then copies 37800 to d7, then copies 22 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_9`: Short code fragment that loads the address of a fixed memory address into a0, then copies 37800 to d7, then copies 96 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_10`: Short code fragment that loads the address of a fixed memory address into a0, then copies 37800 to d7, then copies 170 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_11`: Short code fragment that loads the address of a fixed memory address into a0, then copies 75600 to d7, then copies 244 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `frag_lea_move_nop_bsr_rts_12`: Short code fragment that loads the address of a fixed memory address into a0, then copies 50400 to d7, then copies 392 to d0, then pauses for one no-operation step, then calls another routine, then returns.
- `load_and_dispatch_game_level`: Copies 109 bytes from chip RAM at address 60000 into a global table using a byte loop, then returns.
- `frag_bsr_clr_bra`: Short code fragment that calls another routine (2 times in a row), then clears a fixed memory address, then jumps to another point in the code.
- `frag_bsr_clr_bra_2`: Short code fragment that calls another routine (2 times in a row), then clears a fixed memory address, then jumps to another point in the code.
- `frag_bsr_move_bra`: Short code fragment that calls another routine (2 times in a row), then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_move_bra_2`: Short code fragment that calls another routine (2 times in a row), then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_move_bra_3`: Short code fragment that calls another routine (2 times in a row), then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_bchg_ori`: Short code fragment that flips bit d2 of the memory at a0, then merges 98 into d3, then merges 116 into d3, then merges 138 into d3, then merges 160 into d3.
- `decrement_nibble_table_entries`: Loops over an array of 16-bit words pointed to by a2, testing each word's high-nibble, middle-nibble, and low-nibble independently; for each non-zero nibble it subtracts the corresponding power-of-256, 16, or 1 value from that word in place and sets d4 as a flag.
- `initialize_and_clear_display_buffers`: Calls several subroutines to copy data blocks between chip RAM addresses, then polls CIAA port B bit 7 waiting for it to clear followed by a delay loop.
- `transfer_nibbles_between_two_tables`: Loops over an array of 16-bit words at a0, testing each word's three nibbles; for each non-zero nibble it subtracts that nibble's value from the source word at a0 and adds it to the destination word at a1, setting d4 as a flag.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `reset_and_clear_buffers_with_delay`: Calls subroutines to copy data between chip RAM tables, then busy-waits for 5000 iterations.
- `blit_two_sprite_strips`: Configures the Amiga blitter: sets BLTCON0 to 10, BLTAMOD to a fixed value, and BLTDPTH to all ones.
- `dispatch_init_by_mode_byte`: Tests a global byte at a fixed address against values 0 through 3; depending on which value matches, it calls four different sub-routines in sequence (each of which loads a fixed address into a5 and performs small memory writes or clears).
- `frag_move_moveq_lea_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then loads 5 into d7, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a1, then loads 5 into d7, then calls another routine, then returns.
- `frag_move_moveq_lea_bsr_rts_2`: Short code fragment that copies a fixed memory address to d0, then loads 1 into d7, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a1, then loads 1 into d7, then calls another routine, then returns.
- `frag_move_moveq_lea_bsr_rts_3`: Short code fragment that copies a fixed memory address to d0, then loads 1 into d7, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a1, then loads 1 into d7, then calls another routine, then returns.
- `copy_sprite_tiles_to_screen`: Reads a byte index from a global table, multiplies it by 21 to offset into a tile data source at a fixed address, then copies 6 bytes per row across 6 rows (advancing the destination by 40 bytes each row) and 2 rows (advancing by 800 bytes), repeating for d7 outer iterations while advancing the destination base pointer by 1 byte each time.
- `extract_decimal_digits_backward`: Loops d7 times, dividing the value in d0 by 10 using a 32-bit unsigned division with overflow handling via swap and re-division.
- `populate_entity_descriptor_array`: Loops 20 times, reading a 16-bit word and two bytes from a source table at a fixed address (indexed by a counter multiplied by 6) and writing them into a 48-byte descriptor entry in an array starting at offset 12 of a global structure.
- `compute_entity_offset_and_initialize`: Loads the address of chip RAM at 403c0 into a0, reads a global word from absolute address 34d54, multiplies it by 972, adds the product to a0, and stores the result into a global variable.
- `initialize_four_entity_slots`: Calls an initialization routine four times in sequence, each time loading a different structure address into a5 (at offsets 33e88, 33ebc, 33ef0, and 33f24) and setting d4 to 0, 504, 1008, or 1512 respectively before the call.
- `copy_sprite_data_blocks`: Calls a memory-copy routine five times in sequence, each time loading a different source address from chip RAM into a0 and a different destination address in fast RAM into a1.
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one word at a time, using a dbra loop counter, and returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 4799 to d7, then clears the memory at a0 (advancing a0), then clears the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `initialize_sprite_structure_fields`: Clears the first three longwords of the structure in a5, stores a computed address (a constant plus d4) at offset 12, sets offsets 20 and 28 to 6 and 2 respectively, clears offsets 24 through 44, writes byte 1 at offset 48, then calls another routine.
- `initialize_alternate_sprite_structure`: Writes 150 decimal into offsets 0 and 4 of the structure in a5, clears offset 8, sets offsets 20, 24 to 2 and offset 28 to 6, writes 1 at offsets 36 and 40, clears offsets 32, 44 and byte 48, then calls another routine.
- `frag_movem_move_btst_bne_bra_2`: Short code fragment that saves registers on the stack, then copies the status register to the stack, then copies a fixed memory address to d0, then tests bit 5 of d0, then branches if the last result was not zero, then jumps to another point in the code.
- `check_flags_run_entity_updates`: Tests a global byte and branches if zero; then tests two other global bytes, branching to another routine if either is nonzero; then tests a third global byte, branching locally if nonzero.
- `frag_lea_bsr_tst_beq_cmpi_bhi_bra`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine (3 times in a row), then tests a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 50, then branches if the comparison was higher (unsigned), then calls another routine, then jumps to another point in the code.
- `run_main_interrupt_handler`: Calls six subroutines in sequence to process entities and game state, then tests a global byte; if it is zero it calls two more subroutines.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_lea_move_asl_bpl_clr_beq_addq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then shifts d0 left by 1, then copies an indexed entry from a0 to d2, then branches if the last result was not negative, then clears a fixed memory address, then branches if the last result was zero, then copies d2 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `advance_event_queue_index`: Reads a global index from a fixed address, shifts it left by 1 to form a byte offset, then loads a 16-bit word from the table at a fixed address using that offset.
- `check_dma_interrupt_pending`: Tests a flag at offset 14 of the structure in a5 and returns if nonzero, otherwise reads INTREQR and masks it with the DMA enable word at offset 10 rotated left by 7; if any matching bits are set, writes that word to DMACON and clears the flag at offset 14.
- `start_blitter_dma_transfer`: Disables DMA via DMACON using the word at offset 10 of a5, computes an address from the custom chip base plus a value at offset 12, writes 40 decimal to offset 6 of that address, then copies four words and one longword from the structure into blitter registers; re-enables DMA with bit 15 set, waits two loops of 80 iterations each, sets INTREQ with the rotated DMA mask, and stores 1 at offset 14.
- `frag_tst_beq_clr_bsr_move_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then returns.
- `advance_entity_spawn_cycle`: Loops up to 20 times over a table of 48-byte entries starting at offset 12 of the structure pointed to by a global pointer, checking byte 17 of each entry and branching if nonzero.
- `advance_entity_animation_frames`: Loads a global structure pointer, clears an index field at offset 4, then iterates up to 20 entries of a table at offset 12 with stride 48 decimal; for each active entry it calls a function pointer from a global table, increments a byte counter at offset 37, and when that counter matches the value at offset 38 it resets the counter and advances a frame index at offset 8, wrapping to zero at 8.
- `select_entity_by_index_and_check_flag`: Loads a global pointer into a3, adds 12 to it to form a base in a6, reads a count from offset 4 of that pointer into d6, multiplies by 48, and indexes into the array to get an entity address in a5.
- `check_entity_flag_and_iterate`: Tests byte at offset 16 of the structure in a5 and branches if nonzero, then tests byte at offset 17; if zero it stores 2 into that byte and calls another routine.
- `iterate_entity_slots_conditionally`: Loops backward from a count stored at offset 4 of the structure in a3, computing each slot address by multiplying the index by 48 and adding to offset 12 of that structure.
- `load_entity_sprite_parameters`: Loads three longwords from offsets 0, 4, and 8 of the structure in a5 into d0, d1, and d2 respectively, masks d2 with 15, then loads a pointer from offset 12 into a0.
- `store_params_build_mask_call`: Stores d0 and d1 into offsets 28 and 32 of the structure in a5, shifts d2 left by 8 and adds it to a0, then adds 192 to form a pointer in a1.
- `frag_tst_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a5 to d1, then jumps to another point in the code.
- `frag_move_movea_mulu_adda_asr_bsr_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then copies the memory at an offset from a5 to d1, then copies a fixed memory address to a2, then multiplies d1 by 40 (unsigned), then adds d1 to a2, then shifts d0 right by 3, then adds d0 to a2, then copies an address to d0, then calls another routine, then returns.
- `call_entity_routine_and_check_state`: Loads the address of a global structure at 33e54 into a6, calls a subroutine, then tests d7 for zero and branches if so.
- `reset_entity_state_and_decrement_timer`: Sets a global byte to all-ones, clears two other global words/bytes, saves a5 on the stack, loads a fixed address into a5, calls another routine, restores a5, stores 8 into offset 8 of the structure in a6, and decrements a global longword at the end before returning.
- `process_entity_collision_checks`: Clears bytes at offsets 16 and 36 of the structure in a5, increments a global byte, adds 200 to a global longword, saves a5 and calls another routine with a fixed pointer.
- `frag_bsr_lea_tst_beq_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a6, then calls another routine, then tests d7, then branches if the last result was zero, then calls another routine, then returns.
- `frag_clr_st_bra`: Short code fragment that clears the memory at an offset from a6, then sets d4 to all ones, then jumps to another point in the code.
- `frag_clr_cmpi_beq_tst_subq_bra`: Short code fragment that clears d4, then compares the memory at an offset from a5 with 8, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addq_addi_lea_bsr_movea_bra`: Short code fragment that copies 8 to the memory at an offset from a5, then adds 1 to a fixed memory address, then adds 100 to a fixed memory address, then copies a5 to the stack, then loads the address of a fixed memory address into a5, then calls another routine, then copies the top of the stack to a5, then jumps to another point in the code.
- `validate_and_activate_entity_descriptor`: Tests byte at offset 40 of the structure in a6 and branches if nonzero.
- `test_collision_with_entity_list`: Checks three conditions on the structure in a6 (byte at offset 40 is zero, longword at offset 8 is zero, longword at offset 36 is nonzero), then iterates up to 20 entries of a global table; for each active entry it compares the x and y coordinates from a6 (offsets 0 and 4) against the entry's position with bounding-box margins of 13 and 10 in x and 16 and 10 in y, setting d7 to true on overlap.
- `frag_addq_cmpi_bne_sf_clr_rts`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 20, then branches if the last result was not zero, then clears d7, then clears the memory at an offset from a3, then returns.
- `test_collision_alternate_entity_list`: Similar to another collision routine but checks only the longword at offset 36 of a6 for nonzero, then iterates up to 20 entries of a global table; it compares coordinates from a6 against each entry using different bounding-box margins (23 and 18 in x, 20 and 16 in y), setting d7 true on overlap.
- `frag_addq_cmpi_bne_sf_clr_rts_2`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 20, then branches if the last result was not zero, then clears d7, then clears the memory at an offset from a3, then returns.
- `blit_sprite_data_via_hardware`: Writes blitter control registers (BLTAMOD to a fixed address, BLTCON0 to 36, BLTAPTH from d0, BLTBPTH to all-ones), then checks the longword at offset 8 of a5 against 8 and byte 37 against 1.
- `copy_bitplane_data_via_blitter`: Loops three times, waiting for the blitter busy bit (bit 14 of DMACONR) to clear before each pass; sets BLTAPTH from a1, BLTBPTH from a0, BLTCPTH and BLTDPTH from a2, and BLTSIZE to 1026 decimal, then advances a2 by 6400 and a0 by 64 between iterations.
- `clear_bitplane_via_blitter_fill`: Sets BLTCON0 to 36 decimal, writes d0 to BLTAHUNTPTR, sets BLTAMOD to all-ones and BLTAFWM to zero for a fill operation, then loops three times waiting for the blitter busy bit before writing BLTDPTH from a2 and BLTSIZE as 1026 decimal, advancing a2 by 6400 each iteration.
- `frag_tst_beq_sf_bne_bsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_bra_2`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_bra_3`: Short code fragment that compares a fixed memory address with 3, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_entity_slot_second`: Tests the active flag at offset 36 of the entity slot at a fixed address; if free it copies two longwords from a template table into the slot, advances the source pointer by 8, sets the active flag to 1, calls a blitter DMA routine, then saves the slot pointer and calls another routine with a different global structure before restoring and returning.
- `initialize_first_entity_slot`: Tests the active flag at offset 36 of the entity slot at a fixed address; if free, copies two longwords from a template table into the slot, advances the source pointer by 8, sets the active flag to 1, calls a blitter DMA routine, then saves the slot pointer and calls another routine with a different global structure before restoring and returning.
- `initialize_entity_slot_from_template`: Checks if a global flag at offset 36 of a structure in address register a5 is zero; if so, copies two words from a template table into the structure, increments the second word by 8, sets the flag to 1, calls a subroutine, and then calls another routine with the structure pointer.
- `initialize_entity_slot_from_source`: Loads the address of a structure at 33f24 into a5, tests the longword at offset 36; if nonzero it exits.
- `initialize_paired_entity_slots`: Checks the active flag at offset 36 of two global entity structures and, if both are free, copies data from a source structure pointed to by a6 into each slot (setting pointers with offsets of 20 and 8 added), marks them active, calls two sub-routines on the first slot, then initializes a third slot from the same source and calls another sub-routine.
- `initialize_entity_slot_if_free`: Loads the address of a global structure into a5, tests the longword at offset 36; if zero it copies two longwords from the pointer in a6 into offsets 0 and 4 of that structure, adds 8 to the value at offset 4, stores 1 at offset 36, calls another routine, then saves a5 on the stack, loads a fixed address into a5, calls another routine, and restores a5.
- `initialize_entity_slot_second_variant`: Tests the active flag at offset 36 of the same entity slot as another routine; if free it copies two longwords from a template table, advances the source pointer by 8, sets the active flag to 1, calls a blitter DMA transfer routine, then saves the slot pointer and calls another routine with a different global structure before restoring and returning.
- `initialize_entity_slot_variant`: Tests the active flag at offset 36 of the same first entity slot as another routine; if free it copies two longwords from a template table, advances the source pointer by 8, sets the active flag to 1, calls a blitter DMA transfer routine, then saves the slot pointer and calls another routine with a different global structure before restoring and returning.
- `initialize_entity_with_offset_adjustment`: Loads the address of a global entity slot into a5, tests the active flag at offset 36, and if free copies two longwords from a template structure into offsets 0 and 4 of the slot, adds 8 to the second longword, then adds 36 to the first longword pointer in a5 itself, sets the active flag at offset 36 to 1, calls an initialization subroutine, and returns.
- `initialize_single_entity_slot`: Tests the active flag at offset 36 of a global entity structure; if free, copies two longwords from a source structure in a6 into the slot (adding 8 to the second pointer), sets the active flag to 1, calls a sub-routine, then saves a5 and loads another address before calling a second sub-routine.
- `initialize_three_entity_slots`: Checks two global entity structures for free slots via offset 36; if both are free it copies data from the source in a6 into each (with offsets of 20 and 8), marks them active, calls two sub-routines, then initializes a third slot with an additional offset of 54 added to its pointer, calls another sub-routine, and finally initializes a fourth slot similarly to R2.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then loads the address of a fixed memory address into a5, then calls another routine, then loads the address of a fixed memory address into a5, then calls another routine, then loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `frag_lea_clr_move_rts`: Short code fragment that loads the address of a fixed memory address into a5, then clears the memory at an offset from a5, then copies 6 to the memory at an offset from a5, then copies an address to the memory at an offset from a5, then clears the memory at an offset from a5, then returns.
- `frag_lea_clr_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a5, then clears the memory at an offset from a5, then copies 6 to the memory at an offset from a5, then copies an address to the memory at an offset from a5, then clears the memory at an offset from a5, then returns.
- `frag_lea_clr_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a5, then clears the memory at an offset from a5, then copies 6 to the memory at an offset from a5, then copies an address to the memory at an offset from a5, then clears the memory at an offset from a5, then returns.
- `frag_lea_clr_move_rts_4`: Short code fragment that loads the address of a fixed memory address into a5, then clears the memory at an offset from a5, then copies 6 to the memory at an offset from a5, then copies an address to the memory at an offset from a5, then clears the memory at an offset from a5, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies an address to the memory at an offset from a5, then copies 4 to the memory at an offset from a5, then copies an address to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a5, then copies 4 to the memory at an offset from a5 (2 times in a row), then copies an address to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then returns.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 0 to the memory at an offset from a5 (2 times in a row), then copies an address to the memory at an offset from a5, then copies 2 to the memory at an offset from a5, then clears a fixed memory address, then returns.
- `advance_entity_animation_frame`: Checks that the entity in a5 is active via offset 36 and that the flag at offset 40 is nonzero; increments a tick counter at offset 32, compares it to a limit at offset 28, resets it when equal, then advances the frame index at offset 8 and wraps it at 7.
- `process_entity_state_type_one`: Tests a byte at offset 48 of the structure in a5; if zero it branches away.
- `frag_cmpi_bcs_move_subi_bra`: Short code fragment that compares the memory at an offset from a5 with 228, then branches if the carry flag is set, then copies an address to the memory at an offset from a5, then subtracts 504 from the memory at an offset from a5, then jumps to another point in the code.
- `load_velocity_from_table_entry`: Reads a global index into a0 by adding it to a base address, copies two longwords from that indexed location into offsets 20 and 24 of the entity in a5, then if a global byte equals 4 increments offset 20; finally advances the global index by 8 and wraps it to zero when it exceeds 511.
- `apply_velocity_and_wrap_position`: Reads the longword at offset 20 of the structure in a5 and adds it to the longword at offset 0, then reads offset 24 and adds it to offset 4.
- `frag_tst_bne_btst_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `frag_sf_move_andi_cmpi_bne_bsr_rts`: Short code fragment that clears a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 771, then compares d0 with 256, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_cmpi_bne_bsr_rts`: Short code fragment that compares d0 with 259, then branches if the last result was not zero, then calls another routine (2 times in a row), then returns.
- `frag_cmpi_bne_bsr_rts_2`: Short code fragment that compares d0 with 3, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_cmpi_bne_bsr_rts_3`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then calls another routine (2 times in a row), then returns.
- `frag_cmpi_bne_bsr_rts_4`: Short code fragment that compares d0 with 1, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_cmpi_bne_bsr_rts_5`: Short code fragment that compares d0 with 769, then branches if the last result was not zero, then calls another routine (2 times in a row), then returns.
- `frag_cmpi_bne_bsr_rts_6`: Short code fragment that compares d0 with 768, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_cmpi_bne_bsr_rts_7`: Short code fragment that compares d0 with 512, then branches if the last result was not zero, then calls another routine (2 times in a row), then returns.
- `frag_cmpi_bhi_move_rts`: Short code fragment that compares the memory at an offset from a5 with 85, then branches if the comparison was higher (unsigned), then copies 85 to the memory at an offset from a5, then returns.
- `frag_move_sub_cmpi_beq_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then subtracts d0 from the memory at an offset from a5, then compares a fixed memory address with 2, then branches if the last result was zero, then compares a fixed memory address with 3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_sub_rts`: Short code fragment that loads the address of a fixed memory address into a0, then subtracts d0 from the memory at an offset from a0, then returns.
- `frag_cmpi_bcs_move_rts`: Short code fragment that compares the memory at a5 with 416, then branches if the carry flag is set, then copies 416 to the memory at a5, then returns.
- `frag_move_add_cmpi_beq_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then adds d0 to the memory at a5, then compares a fixed memory address with 2, then branches if the last result was zero, then compares a fixed memory address with 3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_add_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds d0 to the memory at a0, then returns.
- `frag_cmpi_bcs_move_rts_2`: Short code fragment that compares the memory at an offset from a5 with 219, then branches if the carry flag is set, then copies 219 to the memory at an offset from a5, then returns.
- `frag_move_add_cmpi_beq_bra_2`: Short code fragment that copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then compares a fixed memory address with 2, then branches if the last result was zero, then compares a fixed memory address with 3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_add_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then adds d0 to the memory at an offset from a0, then returns.
- `frag_cmpi_bhi_move_rts_2`: Short code fragment that compares the memory at a5 with 146, then branches if the comparison was higher (unsigned), then copies 146 to the memory at a5, then returns.
- `frag_move_sub_cmpi_beq_bra_2`: Short code fragment that copies the memory at an offset from a5 to d0, then subtracts d0 from the memory at a5, then compares a fixed memory address with 2, then branches if the last result was zero, then compares a fixed memory address with 3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_sub_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then subtracts d0 from the memory at a0, then returns.
- `frag_addq_cmpi_bcs_clr_bsr_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 2, then branches if the carry flag is set, then clears a fixed memory address, then adds 1 to a fixed memory address, then compares a fixed memory address with 1280, then branches if the carry flag is set, then clears a fixed memory address, then calls another routine, then returns.
- `frag_lea_moveq_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 2 into d7, then copies 6400 to d2, then calls another routine, then returns.
- `frag_lea_moveq_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 2 into d7, then copies 6400 to d2, then calls another routine, then returns.
- `decompress_coprocessor_data_tables`: Calls another routine four times to decompress or copy four separate blocks: from chip memory at offset an address to offset an address (size 1200), from offset an address to offset an address (size 32000), from offset an address to offset an address (size 6400), and from offset an address to offset an address (size 800); finally writes the address of a buffer at offset an address to COP2LCH and triggers COPJMP2 with value 255.
- `frag_move_swap_adda_addq_dbra_rts`: Short code fragment that copies a0 to d0, then copies d0 to the memory at an offset from a1, then swaps the halves of d0, then copies d0 to the memory at a1, then adds d2 to a0, then adds 8 to a1, then loops back while counting down d7, then returns.
- `frag_moveq_move_addq_dbra_rts`: Short code fragment that loads 7 into d7, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `decompress_rotated_tile_data_block`: Reads a global word, rotates it right by 4 and left by 1 to compute an offset into a chip memory buffer at offset an address; extracts a nibble from the global value, subtracts it from 15 and stores the result at offset an address, then calls another routine to copy or decompress 32000 bytes of data for two iterations.
- `write_blitter_control_words`: Reads coordinates and an index from the structure in a5, computes a pointer into a table with stride 72 decimal, then writes four bytes: the y-coordinate, the x-coordinate shifted right by 1, the y-coordinate plus 16, and bit 0 of the x-coordinate; finally stores the computed pointer as two words into the blitter destination path registers via the pointer at offset 16 of a5.
- `advance_entity_frame_and_check_limit`: Tests whether the structure in a5 is null; if not, increments a counter at offset 32 and compares it against a limit at offset 28, resetting the counter to zero when exceeded.
- `frag_bsr_tst_beq_lea_bra`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a5, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bcs_clr_rts`: Short code fragment that compares the memory at an offset from a5 with 8, then branches if the carry flag is set, then clears the memory at an offset from a5, then returns.
- `write_sprite_attribute_entries`: Computes a source pointer by multiplying an index from the structure at a5 by 544 and adding it to a base address, then derives four byte values: the original value, its right-shifted half, that value plus 32, and bit 0 as a flag.
- `update_entity_with_direction_logic`: Checks an active flag at offset 36 and a cooldown word at offset 16, incrementing a counter at offset 44 against a threshold at offset 46 to reset the cooldown.
- `update_entity_without_direction`: Checks an active flag at offset 36 and a cooldown word at offset 16, incrementing a counter at offset 44 against a threshold at offset 46 to reset the cooldown.
- `decrement_timer_with_rate`: If the active flag at offset 9 of the structure in a5 is set and the cooldown word at offset 4 is zero, increments a tick counter at offset 22 and compares it against a threshold at offset 46; if the counter reaches or exceeds the threshold, resets the counter to zero and sets the cooldown word to -1.
- `update_entity_movement_with_direction`: Tests byte at offset 36 of the structure in a5 and branches if zero.
- `frag_clr_asl_cmpi_beq_adda_movem_add_ad`: Short code fragment that clears d1, then shifts d0 left by 3, then compares d0 with 928, then branches if the last result was zero, then adds d0 to a0, then copies several registers to or from memory, then adds d2 to the memory at a5, then adds d3 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `decrement_coordinate_with_bounds_check`: Subtracts a rate byte at offset 40 from the primary coordinate at offset 0 unless a mode field at offset 8 equals 8 or a flag in d1 is nonzero.
- `update_entity_scroll_position`: Decrements the vertical position at offset 0 of the structure in a5 by the byte at offset 40, and adjusts the horizontal position at offset 4 by the byte at offset 41 with a direction flag at offset 19 toggling every 30 ticks via a counter at offset 42.
- `frag_clr_bra_2`: Short code fragment that clears d6, then clears d5, then jumps to another point in the code.
- `frag_moveq_clr_bra`: Short code fragment that loads 1 into d6, then clears d5, then jumps to another point in the code.
- `frag_clr_bra_3`: Short code fragment that clears d6, then jumps to another point in the code.
- `frag_clr_bra_4`: Short code fragment that clears d6, then jumps to another point in the code.
- `frag_clr_bra_5`: Short code fragment that clears d6, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_clr_bra_6`: Short code fragment that clears d6, then jumps to another point in the code.
- `update_entity_movement_second_table`: Tests byte at offset 36 of the structure in a5 and branches if zero.
- `frag_clr_asl_cmpi_beq_adda_movem_add_ad_2`: Short code fragment that clears d1, then shifts d0 left by 3, then compares d0 with 256, then branches if the last result was zero, then adds d0 to a0, then copies several registers to or from memory, then adds d2 to the memory at a5, then adds d3 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_bra_7`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `clamp_struct_value_lower_bound`: Reads a byte from offset 40 of the structure in a5 into d0, then subtracts it from the long at offset 0 if the long at offset 8 equals 8 or d1 is zero.
- `update_entity_animation_and_movement`: Checks the active flag at offset 36 of the entity in a5; if active and the byte at offset 16 is zero, increments a word counter at offset 44 and compares it to a threshold at offset 46, resetting both when exceeded.
- `apply_scaled_displacement_to_position`: Clears d1, shifts d0 left by 3 bits, and if the result is not 896 adds it as an offset to a0 then loads two longwords from that address.
- `frag_clr_bra_8`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `adjust_and_clamp_counter`: Reads a byte from offset 40 of the structure in a5 into d0, then if the word at offset 8 equals 8 or d1 is zero, subtracts that byte value from the longword at offset 0.
- `update_position_and_check_bounds`: Tests byte flags at offsets 36 and 16 of the structure in a5; if the flag at 16 is clear it increments a word counter at offset 44, compares it against a limit at offset 46, resets the counter and sets the flag to -1 when exceeded.
- `apply_delta_from_lookup_table`: Shifts d0 left by 3 bits and compares it to 512; if equal it skips ahead, otherwise it adds the shifted value as an offset to a0, loads two words from that address into d2 and d3, arithmetic-right-shifts d2 by d6, then adds d2 to the primary coordinate at offset 0 of the structure in a5 and d3 to the secondary coordinate at offset 4, and increments a byte counter at offset 42.
- `frag_clr_bra_9`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_cmpi_bne_bra`: Short code fragment that copies 1 to d0, then compares the memory at an offset from a5 with 8, then branches if the last result was not zero, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `decrement_coordinate_with_reset_on_bounds`: Subtracts d0 from the primary coordinate at offset 0 of the structure in a5.
- `advance_entity_movement_and_bounds`: Tests a status byte at offset 36 of the structure in a5 and returns if zero, then manages a frame counter at offset 44 against a limit at offset 46, resetting it and clearing a flag at offset 16 when the limit is exceeded.
- `apply_displacement_from_direction_table`: Clears d1, shifts d0 left by 3 bits, and if the result is not 896 adds it as an offset to a base pointer in a0, loads two longwords (x and y displacements), shifts the x-displacement by d6 bits, adds both to offsets 0 and 4 of the entity in a5, increments a byte counter at offset 42, then checks a flag at offset 19 and a byte at offset 43 against 250 to conditionally clear that flag.
- `frag_addq_bra`: Short code fragment that adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_bra_10`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `subtract_speed_and_check_bounds`: Loads the byte at offset 40 of the structure in a5 into d0; if the word at offset 8 equals 8 or d1 is zero it subtracts that value from the longword at offset 0.
- `check_counter_threshold_and_reset`: Compares the longword at offset 0 of the structure in a5 against 100 and the byte at offset 43 against -6, setting the byte at offset 19 to all-ones if both conditions pass.
- `update_sprite_position`: Updates the position of the sprite structure in a5 by reading velocity from a table at offset a fixed address, applying directional modifiers, and handling boundary wrapping or reset when coordinates exceed thresholds.
- `load_data_and_add_to_structure`: Clears d1, shifts d0 left by 3 bits, compares the result against 960, and if not equal adds d0 to a0 then loads two longwords from that address into d2 and d3.
- `frag_add_addq_tst_beq_cmpi_bcs_sf_bra`: Short code fragment that adds d3 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 250, then branches if the carry flag is set, then clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_addq_bra_2`: Short code fragment that adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_bra_11`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `decrement_speed_with_flag_check`: Loads the byte at offset 40 of the structure in a5 into d0; if the word at offset 8 equals 8 or d1 is zero, it checks whether the byte at offset 19 and a global flag are both clear, and if so increments the speed by 1 before subtracting from the position at offset 0.
- `check_counter_limit_and_reset`: Compares the longword at offset 0 of the structure in a5 against 160 and the byte at offset 43 against -6, setting the byte at offset 19 to all-ones if both conditions pass.
- `update_sprite_frame_position`: Advances a frame counter at offset 44 of the structure in a5, resetting it and toggling a flag at offset 16 when it reaches a limit stored at offset 46.
- `apply_half_shifted_displacement`: Clears d1, shifts d0 left by 3 bits, and if the result is not 912 adds it as an offset to a0 then loads two longwords.
- `frag_clr_bra_12`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `subtract_speed_from_position`: Loads the byte at offset 40 of a5 into d0, checks if the longword at offset 8 equals 8 or if d1 is zero, and subtracts d0 from the value at offset 0 of a5 when either condition holds.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_data_and_fill_spaces`: Copies 109 bytes from a source at address a fixed address to the buffer at a fixed address using a byte loop.
- `frag_ori_jsr_move_movea_bsr_rts`: Short code fragment that merges 249 into the memory just below a0 (moving a0 down), then merges 0 into d7, then calls another routine, then copies 1 to d1, then copies 0 to a1, then calls another routine, then returns.
- `initialize_buffer_and_encode_blocks`: Fills 250 longwords at the address in a1 with the pattern a fixed address, then writes three additional longwords (a fixed address, a fixed address, a fixed address).
- `encode_clock_bits_longword`: Merges the data bits of one longword with clock bits computed from its neighbouring bits using an alternating-bit mask, clearing the top bit when a flag in the preceding byte is set.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a1 to d0, then tests bit 0 of the memory at an offset from a1, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a1, then returns.
- `frag_move_movem_bsr_ori_rts_2`: Short code fragment that copies a fixed memory address to d5, then copies 32767 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then merges 32768 into d5, then copies d5 to a fixed memory address, then returns.
- `manage_disk_motor_and_step`: Sets bit 2 of the CIA PRB port register, calls subroutines to configure DMA and read track data, then divides d0 by 11 to get a quotient in d3 and remainder.
- `initialize_dma_channels_2`: Sets up multiple hardware registers related to disk and DMA control, including enabling specific DMA channels and configuring data transfer parameters.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d6, then loops back while counting down d6, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_bclr_bset_move_dbra_bsr_rts_2`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 7096 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bsr_bra_rts_2`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code, then returns.
- `decode_data_block_header`: Scans memory at a fixed address for a word equal to 17545 followed by another non-17545 word, then extracts two bytes at offsets 2 and 6 from the found position, masks each with 85, shifts one left by 1, ORs them, and compares against d3.
- `frag_move_nop_dbra_rts_4`: Short code fragment that copies 2800 to d2, then pauses for one no-operation step, then loops back while counting down d2, then returns.
- `initialize_game_state_and_display`: Disables DMA via DMACON, clears a 21-byte global buffer, saves the current VBI vector into a global variable and installs a new handler.
- `decrement_bcd_counter_table`: Loops over 32 entries in a table starting at a global address, reading each 16-bit word and decrementing it by 256, 16, or 1 depending on which nibbles are nonzero, setting a flag if any entry was modified.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `copy_font_data_to_vic_grid`: Loops five times using an outer counter in d5.
- `divide_longword_by_word`: Divides the 32-bit value in d0 by the 16-bit divisor in d6 using unsigned division, handling overflow by splitting into high and low halves.
- `frag_movem_move_btst_bne_bra_3`: Short code fragment that saves registers on the stack, then copies the status register to the stack, then copies a fixed memory address to d0, then tests bit 5 of d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_cmpi_beq_subi_bra`: Short code fragment that compares a fixed memory address with 54, then branches if the last result was zero, then subtracts 2 from a fixed memory address, then jumps to another point in the code.
- `update_display_character_cell`: Checks two global flags, calls a subroutine, then computes an address in a display buffer by multiplying a counter by 22 and adding offsets.
- `frag_addi_move_cmpi_beq_addq_sf_bsr_bra`: Short code fragment that adds 96 to d0, then copies d0 to the memory at a0, then compares a fixed memory address with 18, then branches if the last result was zero, then adds 1 to a fixed memory address, then clears a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_sf_st_move_movem_rte`: Short code fragment that clears a fixed memory address, then sets a fixed memory address to all ones, then copies the top of the stack to the status register, then restores saved registers from the stack, then copies 112 to a fixed memory address, then returns from the exception.
- `frag_tst_bne_move_andi_cmpi_beq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then masks d0 with 771, then compares d0 with 768, then branches if the last result was zero, then compares d0 with 3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_bne_cmpi_beq_addq_st_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then compares a fixed memory address with 28, then branches if the last result was zero, then adds 1 to a fixed memory address, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `frag_tst_bne_beq_subq_st_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `frag_sf_clr_bra`: Short code fragment that clears a fixed memory address (4 times in a row), then jumps to another point in the code.
- `frag_tst_beq_addq_cmpi_bcs_clr_sf_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then compares a fixed memory address with 4, then branches if the carry flag is set, then clears a fixed memory address (2 times in a row), then jumps to another point in the code.
- `increment_timer_and_poll_fire_button`: Increments a longword counter at absolute address 305C; when it reaches 25 it clears the counter and sets a global byte to -1.
- `frag_sf_rts`: Short code fragment that clears a fixed memory address, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `copy_bytes_to_strided_grid`: Copies bytes from a source buffer in a0 (indexed by d0 multiplied by 80) into a 5-by-7 grid at a1, advancing the source by 2 bytes and the destination by 40 bytes per copy, then advances the destination base by 8000 bytes per row.
- `install_cop2_jump_list`: Writes four 32-bit source addresses starting at chip memory offset a fixed address and another four starting at offset a fixed address, each spaced 8000 bytes apart, into two separate tables of 8-byte entries in a global data area.
- `initialize_game_and_wait_for_start`: Calls three initialization subroutines, writes 32 to DMACON to disable DMA, saves the current VBI vector from absolute address 6C into a global and installs a new handler.
- `decrement_nonzero_table_entries`: Loops over 32 word entries in a table, subtracting 256, 16, or 1 from each entry when the corresponding nibble of its value is nonzero.
- `increment_table_to_match_chipmem`: Loops over 32 word entries in a table, comparing each against the corresponding word at chip memory starting at address 60000.
- `wait_for_raster_line_3`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_movem_move_btst_bne_bra_4`: Short code fragment that saves registers on the stack, then copies the status register to the stack, then copies a fixed memory address to d0, then tests bit 5 of d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_tst_beq_bsr_move_movem_rte`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies the top of the stack to the status register, then restores saved registers from the stack, then copies 112 to a fixed memory address, then returns from the exception.
- `install_four_plane_copper_pointers`: Loops four times, writing each successive bitplane address (starting at chip memory offset an address and incrementing by 8000 bytes) as a high-low word pair into consecutive copper move-instruction fields in a table.
- `initialize_second_game_and_wait`: Calls three initialization subroutines, writes 32 to DMACON to disable DMA, saves the current VBI vector from absolute address 6C into a global at 3A9C and installs a new handler.
- `initialize_audio_volumes`: Initializes audio volume registers to zero for four sound channels and clears multiple global variables while processing a data buffer with looped comparisons and calculations.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `tick_music_channels_and_dma`: Increments a global tick counter; when it reaches 6, resets it, updates DMA control and audio channel lengths for four channels, advances a pattern position with loop-back logic, then calls a sub-routine for each of four music channel descriptors whose active flag is set.
- `dispatch_command_nibble`: Reads a byte at offset 2 of the structure in a6, masks it with 15, and branches to one of several handlers based on whether the result is 0, 1, 2, 12, 14, or 15; if none match it returns.
- `branch_on_global_state_value`: Compares a global word variable against values 1 through 5 and branches to one of several target addresses depending on which value matches.
- `frag_clr_move_lsr_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `frag_lsl_clr_move_lea_cmp_beq_addq_bra`: Short code fragment that shifts d0 left by 1, then clears d1, then copies the memory at an offset from a6 to d1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d2, then compares d1 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_add_cmpi_bmi_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then adds d0 to the memory at a4, then compares the memory at a4 with 856, then branches if the last result was negative, then copies 856 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_sub_cmpi_bpl_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at a4, then compares the memory at a4 with 113, then branches if the last result was not negative, then copies 113 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `set_flag_bit_from_command`: Sets bit value 2 of a global variable from bit zero of a command byte, leaving the other bits unchanged.
- `store_masked_byte`: Extracts the lower four bits from a byte at a memory location and stores the result in a global variable.
- `frag_cmpa_bne_lea_rts`: Short code fragment that compares a6 with an address, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_cmpa_bne_lea_rts_2`: Short code fragment that compares a6 with an address, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_cmpa_bne_lea_rts_3`: Short code fragment that compares a6 with an address, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a location in the code into a4, then returns.
- `update_audio_channels_and_advance_music`: Clears DMA control state, loads entity descriptor pointers from globals, computes an audio sample offset by indexing a byte table and shifting left by 10 bits.
- `frag_clr_movem_rts`: Short code fragment that clears a fixed memory address, then restores saved registers from the stack, then returns.
- `load_entity_from_descriptor_table`: Reads a pointer from an indexed array via a0 and d1 into a6, extracts the upper nibble of byte 2 as an index, then loads sprite data from a table at a1 and word pairs from an indexed array at a3 into offsets 4, 8, and 18 of the structure; if the lower nibble equals 12 it copies a byte to offset 8 of a5, otherwise it copies a word.
- `update_dma_and_register_state`: Reads values from an indexed array via a3 and d4 into a structure at a6, computing a long-word sum stored at offset 10 of that structure.
- `decrement_nonzero_table_entries_b`: Loops over 32 word entries in a second table, subtracting 256, 16, or 1 from each entry when the corresponding nibble of its value is nonzero.
- `increment_table_to_match_chipmem_b`: Loops over 32 word entries in a second table, comparing each against the corresponding word at chip memory starting at address 60000.
- `wait_for_raster_line_4`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_movem_move_btst_bne_bra_5`: Short code fragment that saves registers on the stack, then copies the status register to the stack, then copies a fixed memory address to d0, then tests bit 5 of d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_tst_beq_bsr_move_movem_rte_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies the top of the stack to the status register, then restores saved registers from the stack, then copies 112 to a fixed memory address, then returns from the exception.
- `install_four_plane_copper_pointers_2`: Loops four times, writing each successive bitplane address (starting from a source table and incrementing by 8000 bytes) as high and low words into copper move-instruction pointer fields at a destination buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_and_trap_loop`: Writes a longword value into absolute address 80 (the reset vector area), then enters an infinite loop executing trap 0 followed by trap 1, with two nops between them, repeating forever.
- `initialize_coppper_and_load_chip`: Raises the interrupt priority level, clears a table of 16 words, calls setup routines, then fills display registers with copper move values in repeated loops.
- `frag_move_movem_bsr_ori_rts_3`: Short code fragment that copies a fixed memory address to d5, then copies 32767 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then merges 32768 into d5, then copies d5 to a fixed memory address, then returns.
- `step_disk_motor_and_seek`: Sets bit 2 of CIAB_PRB to engage the disk drive motor, calls a routine that reads track data, divides the result by 11 to get a target track quotient and remainder.
- `initialize_disk_dma_registers`: Sets ADKCON, DSKSYNC, DSKLEN, DSKPTH, DMACON and INTREQ registers to configure disk DMA transfer parameters, then polls INTREQR for bit 1 to become set before acknowledging the interrupt and resetting DSKLEN.
- `frag_move_nop_dbra_rts_3`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d6, then loops back while counting down d6, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_bclr_bset_move_dbra_bsr_rts_3`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 7096 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `frag_btst_bne_rts_3`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bsr_bra_rts_3`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code, then returns.
- `decode_disk_sector_data`: Scans a buffer at chip RAM address for two consecutive words equal to 17545, validates a checksum by extracting and combining nibble-masked bytes with mask 85, then loops up to 511 times decoding each byte pair from the sector data into the output buffer pointed to by a0.
- `decrement_nibble_table_entries_2`: Loops over an array of 16-bit words starting at a global address, testing each word's high-nibble, middle-nibble, and low-nibble independently; for each non-zero nibble it subtracts that nibble's value from the word and sets a flag.
- `transfer_nibbles_between_two_tables_2`: Loops over an array of 16-bit words at a0 and a parallel array at a global address, comparing each word's three nibbles; for each mismatch it adds that nibble's value to the destination word and sets a flag.
- `wait_for_raster_line_5`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `setup_coppper_jumper_table`: Loops three times writing a source address from chip RAM into an 8-byte entry in a table at chip RAM, incrementing the source by 8000 each iteration.

### Evolution Cryser (1989)(Kingsoft).adf bytes 290816-291328 (code never loaded by a reference run)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
