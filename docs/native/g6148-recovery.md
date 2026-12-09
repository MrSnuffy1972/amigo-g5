# Game 6148 (crazy cones (1992)(dakamar software)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06148). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (919872 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 144 raw-word lines |
| Functions named and described | pass, 164 of 164 named (0 author symbols), 164 of 164 described (110 by rule, 50 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 607 of 607 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 23040 bytes, 23 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2397 of 2436 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 13586 |
| code | 16138 |
| data | 776981 |
| padding | 15 |
| unused | 113152 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Crazy Cones (1992)(Dakamar Software).adf:bootblock | 1 | 193 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1602 | 120 |
| Crazy Cones (1992)(Dakamar Software).adf bytes 514048-519168 (code never loaded by a reference run) | 1 | 206 | 1 |
| Crazy Cones (1992)(Dakamar Software).adf bytes 521216-536576 (code never loaded by a reference run) | 1 | 390 | 16 |
| Crazy Cones (1992)(Dakamar Software).adf bytes 538112-538624 (code never loaded by a reference run) | 1 | 1 | 1 |
| Crazy Cones (1992)(Dakamar Software).adf bytes 541184-542208 (code never loaded by a reference run) | 1 | 37 | 4 |
| Crazy Cones (1992)(Dakamar Software).adf bytes 544256-544768 (code never loaded by a reference run) | 1 | 7 | 1 |
| Crazy Cones (1992)(Dakamar Software).adf bytes 548864-549376 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: custom-format (non-DOS) disk, 1537 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 607 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: bytes 514048-519168 look like code no run loaded: recovered position-independently (load address unknown)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: bytes 521216-536576 look like code no run loaded: recovered position-independently (load address unknown)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: bytes 538112-538624 look like code no run loaded: recovered position-independently (load address unknown)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: bytes 541184-542208 look like code no run loaded: recovered position-independently (load address unknown)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: bytes 544256-544768 look like code no run loaded: recovered position-independently (load address unknown)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: bytes 548864-549376 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement, 1 immediate
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: 6 logged loads cover 23040 bytes of the image
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: 26 track-loaded blocks found in recovered runtime segments and classified through them
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 2-61 (bytes 1024-31744) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.82)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 64-211 (bytes 32768-108544) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.96)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 214-361 (bytes 109568-185344) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.83)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 364-461 (bytes 186368-236544) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.90)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 463-473 (bytes 237056-242688) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.27)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 476-487 (bytes 243712-249856) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.39)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 489-497 (bytes 250368-254976) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.65)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 499-499 (bytes 255488-256000) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.51)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 502-509 (bytes 257024-261120) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.21)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 512-512 (bytes 262144-262656) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.39)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 515-523 (bytes 263680-268288) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.47)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 525-525 (bytes 268800-269312) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.79)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 528-535 (bytes 270336-274432) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.29)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 538-538 (bytes 275456-275968) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.21)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 541-547 (bytes 276992-280576) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.04)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 550-560 (bytes 281600-287232) outside the filesystem hold data, not code (opcode density 0.016, entropy 4.53)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 564-564 (bytes 288768-289280) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.20)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 567-796 (bytes 290304-408064) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.13)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 818-944 (bytes 418816-483840) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.88)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 949-994 (bytes 485888-509440) outside the filesystem hold data, not code (opcode density 0.008, entropy 4.55)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 1061-1061 (bytes 543232-543744) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.32)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 1065-1065 (bytes 545280-545792) outside the filesystem hold data, not code (opcode density 0.059, entropy 5.39)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 1070-1070 (bytes 547840-548352) outside the filesystem hold data, not code (opcode density 0.051, entropy 3.11)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 1074-1074 (bytes 549888-550400) outside the filesystem hold data, not code (opcode density 0.039, entropy 3.14)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 1076-1077 (bytes 550912-551936) outside the filesystem hold data, not code (opcode density 0.053, entropy 5.71)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 1083-1088 (bytes 554496-557568) outside the filesystem hold data, not code (opcode density 0.015, entropy 4.93)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 1090-1183 (bytes 558080-606208) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.39)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 1186-1357 (bytes 607232-695296) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.81)
- crazy cones (1992)(dakamar software)/Crazy Cones (1992)(Dakamar Software).adf: blocks 1359-1609 (bytes 695808-824320) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.51)
- 3 never-loaded region(s), 1536 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Crazy Cones (1992)(Dakamar Software).adf:bootblock

- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 1023 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then jumps to another point in the code.
- `frag_lea_move_bsr_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6 (2 times in a row), then copies 33296 to the memory at an offset from a6, then copies 4095 to the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `copy_track_data_to_buffer`: Calls two setup routines, then reads a global counter divided by 11 to select one of eleven source blocks at an absolute address, copying 128 longwords from the selected block into a destination buffer.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `verify_and_unpack_bootblock_tracks`: Scans track data at an absolute address for marker value 17545, computes a masked checksum from two longwords and compares it against a stored value; on mismatch it calls a seek routine and restarts the scan, otherwise it combines 128 pairs of bitplane longwords into a destination buffer using mask-and-shift operations, then advances through markers for up to 10 iterations before dividing a global counter by 11.
- `unpack_bitplane_data`: Unpacks interleaved bit-plane data by masking with a fixed address, shifting, and combining pairs of longs into a destination buffer at absolute address a fixed address.
- `frag_subq_moveq_move_eor_dbra_andi_rts`: Short code fragment that subtracts 1 from d7, then loads 0 into d0, then copies the memory at a3 (advancing a3) to d1, then exclusive-ors d1 into d0, then loops back while counting down d7, then masks d0 with an address, then returns.
- `frag_move_andi_cmp_beq_bgt_bsr_bra`: Short code fragment that copies a location in the code to d0, then copies a location in the code to d1, then masks d0 with 254, then masks d1 with 254, then compares d1 with d0, then branches if the last result was zero, then branches if the comparison was greater, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies a location in the code to d0, then tests bit 0 of d0, then branches if the last result was not zero, then sets bit 2 of a fixed memory address, then jumps to another point in the code.
- `initialize_blitter_and_wait`: Clears bit 2 of the CIAB port B register, then writes several hardware values into offsets 158, 126, 32, and 36 of the structure in a6.
- `frag_move_nop_bsr_rts`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_move_nop_bsr_rts_2`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 231 to a fixed memory address, then calls another routine, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bsr_btst_beq_bra`: Short code fragment that calls another routine, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then returns.
- `frag_bclr_bset_lea_addi_bsr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then loads the address of a location in the code into a0, then adds 2 to the memory at a0, then calls another routine (2 times in a row), then returns.
- `frag_bset_bclr_lea_subi_bsr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then loads the address of a location in the code into a0, then subtracts 2 from the memory at a0, then calls another routine (2 times in a row), then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 8000 to d7, then loops back while counting down d7, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_lea_move_jmp`: Short code fragment that merges 0 into d6, then loads the address of a fixed memory address into a0, then copies an address to the memory at a0 (advancing a0), then copies 0 to the memory at a0 (advancing a0), then copies an address to the memory at a0 (advancing a0), then copies an address to the memory at a0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_move_movea_bsr_rts`: Short code fragment that loads 0 into d3, then copies d3 to d4, then copies an address to a4, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then calls another routine, then copies a0 to a fixed memory address, then returns.
- `frag_lea_movea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a4, then copies a fixed memory address to a0, then calls another routine, then returns.
- `frag_bsr_tst_bne_move_cmp_beq_rts`: Short code fragment that calls another routine, then tests d6, then branches if the last result was not zero, then copies a fixed memory address to d0, then compares d0 with the memory at a2, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `frag_bsr_tst_bne_move_cmp_beq_rts_2`: Short code fragment that calls another routine, then tests d6, then branches if the last result was not zero, then copies a fixed memory address to d0, then compares d0 with the memory at a2, then branches if the last result was zero, then copies 2 to a fixed memory address, then returns.
- `frag_bsr_tst_bne_move_cmp_beq_rts_3`: Short code fragment that calls another routine, then tests d6, then branches if the last result was not zero, then copies a fixed memory address to d0, then compares d0 with the memory at a2, then branches if the last result was zero, then copies 3 to a fixed memory address, then returns.
- `frag_bsr_tst_bne_move_cmp_beq_rts_4`: Short code fragment that calls another routine, then tests d6, then branches if the last result was not zero, then copies a fixed memory address to d0, then compares d0 with the memory at a2, then branches if the last result was zero, then copies 4 to a fixed memory address, then returns.
- `check_two_corner_tile_collisions`: Reads two global coordinate words into d0 and d1, subtracts 6 from d0 and 5 from d1, calls a collision-check routine; if the result flag in d6 is zero, reloads the coordinates, adds 24 to d1 (keeping d0 minus 6), and calls the same routine again before returning.
- `check_right_corner_tile_collisions`: Reads two global coordinate words into d0 and d1, adds 28 to d0 and subtracts 5 from d1, calls a collision-check routine; if the result flag in d6 is zero, reloads the coordinates, adds 28 to d0 and 24 to d1, and calls the same routine again before returning.
- `check_two_offset_tile_collisions`: Reads a global x and y coordinate pair into d0 and d1, subtracts 4 from x and 7 from y, then calls the tile collision checker.
- `check_two_offset_tile_collisions_2`: Reads a global x and y coordinate pair into d0 and d1, subtracts 4 from x and adds 28 to y, then calls the tile collision checker.
- `check_tile_collision_flags`: Computes a tile index by shifting d0 and d1 right by 5, multiplying the shifted d1 by 16, and adding the result.
- `initialize_six_object_structures`: Loops six times over a base array at absolute address with stride 78 bytes.
- `scan_six_object_records`: Scans six records spaced 78 bytes apart starting from a global base, skipping each record whose status byte at offset 72 is not set to one.
- `frag_lea_move_tst_bne_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 5 to d7, then tests the memory at an offset from a5, then branches if the last result was not zero, then adds 78 to a5, then loops back while counting down d7, then returns.
- `frag_movea_moveq_move_bsr_adda_dbra_rts`: Short code fragment that copies the memory at an offset from a5 to a3, then copies the memory at an offset from a5 to a4, then loads 0 into d3, then copies d3 to d4, then copies the memory at an offset from a5 to d3, then copies the memory at an offset from a5 to d4, then calls another routine, then adds 78 to a5, then loops back while counting down d7, then returns.
- `scan_five_object_records`: Loops five times over a table of records spaced 78 bytes apart in a5, checking the status byte at offset 72 of each record.
- `scan_objects_checking_flag`: Loads a base address into a5, a PC-relative address into a2, and an absolute address into a3, then loops six times checking the byte at offset 72 of each 78-byte entry.
- `frag_movea_bsr_adda_addq_dbra_rts`: Short code fragment that copies a3 to a4, then copies the memory at a2 to a0, then calls another routine, then adds 78 to a5, then adds 4 to a2, then adds 576 to a3, then loops back while counting down d7, then returns.
- `frag_lea_moveq_tst_bne_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a5, then loads 5 into d7, then tests the memory at an offset from a5, then branches if the last result was not zero, then adds 78 to a5, then loops back while counting down d7, then returns.
- `resolve_object_data_pointers`: Decrements byte 74 at offset 74 of the entry in a5; when it reaches zero, reloads it from offset 73.
- `frag_cmpi_beq_clr_adda_dbra_rts`: Short code fragment that compares the memory at an offset from a5 with 3, then branches if the last result was zero, then clears the memory at an offset from a5, then adds 78 to a5, then loops back while counting down d7, then returns.
- `frag_clr_adda_dbra_rts`: Short code fragment that clears the memory at an offset from a5, then adds 78 to a5, then loops back while counting down d7, then returns.
- `test_single_tile_flag`: Shifts d0 and d1 right by 5, multiplies shifted d1 by 16, adds the result to shifted d0, sign-extends it into d5, then adds it to a PC-relative base address in a0.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 1 into d6, then returns.
- `allocate_buffer_if_needed`: Tests a global word; if zero it returns immediately.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 115 to d7, then copies an address to the memory at a0 (advancing a0), then loops back while counting down d7, then copies an address to a fixed memory address, then returns.
- `configure_four_blit_blocks`: Derives a source pointer from d3 and d4 by multiplying d4 by 352, dividing d3 by 16 for row offset, and using the remainder to index a PC-relative table for a color value.
- `configure_single_blit_block`: Computes a source pointer from d4 multiplied by 352 and d3 divided by 16 for the row, adds twice the remainder to index into a base table.
- `frag_moveq_move_lea_mulu_adda_divu_lsl`: Short code fragment that loads 0 into d2, then copies d2 to d6, then loads the address of a fixed memory address into a0, then multiplies d4 by 352 (unsigned), then adds d4 to a0, then divides d3 by 16 (unsigned), then copies d3 to d1, then shifts d1 left by 1, then adds d1 to a0.
- `submit_fixed_blit_block`: Waits on bit 6 of the byte at offset 2 in a6, then writes blit parameters into the structure: clears offset 100, stores 82 at offset 102, sets offset 68 to negative one, stores a4 at offset 80 and a0 at offset 84, writes 2544 at offset 40, clears offset 42, and sets control word 6147 at offset 88.
- `configure_four_blit_blocks_2`: Derives a source pointer from d3 and d4 into a table at an absolute address, then waits on bit 6 of the status byte at offset 2 through a6 before writing blitter fields for four blocks.
- `configure_single_blit_forward`: Computes a source pointer from d3 and d4 into a table at an absolute address, waits on bit 6 of the status byte through a6, then writes blitter fields: control word 8211 at offset 88, dimensions 2544 by 0 at offsets 64 and 66, mask all-ones at offset 68, source pointer in a0 at offset 80, destination from a4 at offset 84, and clears the word at offset 102.
- `configure_single_blit_reversed`: Computes a source pointer from d3 and d4 into a table at an absolute address, waits on bit 6 of the status byte through a6, then writes blitter fields with the roles of source and destination swapped compared to R2: a4 is stored as the source at offset 80 and the computed pointer goes to the destination at offset 84.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_subi_beq_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_movea_cmpi_beq_addi_rts`: Short code fragment that copies 10 to a fixed memory address, then copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then compares the memory at an offset from a0 with an address, then branches if the last result was zero, then adds 4 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies 30644 to a fixed memory address, then returns.
- `frag_tst_beq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `queue_two_optional_blits`: Loads a pointer from the first global variable and, if nonzero, waits on bit 6 through a6 then writes blitter fields: control word 8194 at offset 88, dimensions 2544 by 0, mask all-ones, a global value as source at offset 80, and the loaded pointer as destination at offset 84.
- `copy_word_columns_to_buffer`: Tests a global flag to select one of two source pointer tables and a destination buffer address.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `decrement_audio_channel_timers`: Returns immediately if a global flag is nonzero.
- `expire_audio_channel_countdowns`: Returns early when a global flag is nonzero; otherwise scans four six-word channel records starting at a table, skipping inactive entries whose active-state word is zero, decrements the timer word of each active record, and when a timer reaches zero clears that record's active-state word and accumulates the corresponding power-of-two bit mask into the 16-bit value at offset 150 of the structure in a6.
- `frag_tst_beq_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `select_audio_channel_by_priority`: Scans up to four audio channel slots spaced 6 bytes apart in a local table, building a bitmask in d0 by doubling it for each slot examined.
- `program_selected_audio_channel`: Stores the channel mask from d0 at offset 150 of a6, then busy-waits with a countdown loop of 300 iterations in d6.
- `install_interrupt_handler`: Writes 32767 to the INTENA register to enable interrupts, stores its own address into a global vector variable, then writes 49184 to INTENA to set the interrupt mask bits while keeping interrupts enabled.
- `frag_bne_movea_lea_move_cmpi_beq_dbra_r`: Short code fragment that branches if the last result was not zero, then copies an address to a5, then loads the address of a fixed memory address into a0, then copies 6312 to d7, then compares the memory at a0 (advancing a0) with 37449, then branches if the last result was zero, then loops back while counting down d7, then returns.
- `tiny_suba_rts`: Small routine of 2 instructions that subtracts a5 from a5, then returns.
- `frag_ori_move_subi_beq_btst_rts`: Short code fragment that merges an address into the memory just below a0 (moving a0 down), then copies an address to d7, then subtracts 1 from d7, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then tests bit 1 of d0, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then returns.
- `frag_movea_rts`: Short code fragment that copies an address to a5, then returns.
- `frag_move_nop_bsr_rts_3`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_move_nop_bsr_rts_4`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 231 to a fixed memory address, then calls another routine, then returns.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bsr_btst_beq_bra_2`: Short code fragment that calls another routine, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_lea_clr_rts_2`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then returns.
- `frag_bclr_bset_lea_addi_bsr_rts_2`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then loads the address of a location in the code into a0, then adds 2 to the memory at a0, then calls another routine (2 times in a row), then returns.
- `frag_bset_bclr_lea_subi_bsr_rts_2`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then loads the address of a location in the code into a0, then subtracts 2 from the memory at a0, then calls another routine (2 times in a row), then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies 8000 to d7, then loops back while counting down d7, then returns.
- `dispatch_blit_or_input_command`: Masks d0 to a byte and compares it against a global mode byte: values 1 and 2 store d0 into different global variables and change the mode, value 110 resets a column counter, and value 115 sets the mode to 1.
- `frag_clr_addi_rts`: Short code fragment that clears a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies d0 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_move_clr_rts`: Short code fragment that copies d0 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_btst_beq_movem_tst_bsr_move_rte`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then tests a fixed memory address, then branches if the last result was zero, then calls another routine (2 times in a row), then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_lea_clr_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then clears the memory at an offset from a6, then copies 15 to a fixed memory address, then clears a fixed memory address (4 times in a row), then copies the top of the stack to a6, then returns.
- `frag_move_lea_eori_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0, then exclusive-ors 15 into d0, then copies the top of the stack to a6, then returns.
- `frag_move_lea_andi_eori_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then masks d0 with 15, then copies d0 to a fixed memory address, then exclusive-ors 15 into d0, then copies d0 to the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `frag_move_lea_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0, then copies the top of the stack to a6, then returns.
- `copy_multiple_tables_to_pointer`: Copies four blocks of four longwords each from entries in a table into the destination pointed to by a0, zeroing the fourth longword of each block.
- `initialize_and_tick_music_engine`: Initializes masked control fields at offset 34 of a global structure, sets a countdown word to -1 and clears a flag at offset 32.
- `decode_stream_command_byte`: Clears multiple word fields of the object in a0, then reads command bytes from the stream buffer pointed to by offset 0 of that object.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `store_packed_nibble_fields`: If the value in d1 is nonzero, stores its low nibble at offset 40 and high nibble at offset 42 of the object in a0, sets the word at offset 38 to -1 and clears the word at offset 44; if d1 is zero it negates d1 and stores the result at offset 36.
- `parse_object_effect_parameters`: Stores d1 into offset 36 of the object in a0, then reads a byte from the stream buffer at a5, masks it to 6 bits, and if not all-ones stores that value into offsets 16 and 20, doubles it to index a table via a4, and stores the resulting word into offset 60.
- `frag_move_bra_clr`: Short code fragment that copies 65535 to the memory at an offset from a0, then jumps to another point in the code, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code, then copies 2 to the memory at an offset from a6, then clears the memory at an offset from a0, then jumps to another point in the code.
- `dispatch_stream_command_cases`: A multi-case dispatcher that calls another routine, then based on d1 either stores masked nibbles into offsets 34 and 32 with a sign flag in d7, writes -1 to offset 40 of the structure in a6 and increments a counter at offset 54, clamps d1 to 64 and stores it at offset 30, sets offset 26 to 2 for small values, or jumps through a word-sized jump table indexed by the high nibble of d1.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_tst_bne_bclr_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_neg_move_bra`: Short code fragment that negates d1, then copies d1 to the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_tst_beq`: Short code fragment that copies d1 to the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code, then tests d1, then branches if the last result was zero, then copies d1 to the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.
- `finalize_stream_effect_and_advance`: Stores signed effect values and flags into fields of the object in a0, optionally decodes a sample via a subroutine call, advances a5 by the command size read from a global variable, and updates the stream pointer stored at offset 0 of the object.
- `copy_record_fields_to_table`: Stores a word from the D0 register into a field of the object pointed to by the A0 register, then loads a word from a table indexed by D0 into another field.
- `restart_selected_audio_dma_channels`: Reads a channel mask from a global variable, clears it, writes it to DMACON to disable selected DMA channels, waits six times via a subroutine, then loads first sample pointers and lengths for each selected audio channel.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `update_object_motion_state`: Advances a per-object state record each frame: applies velocity fields to position with clamping, steps a cyclic index and selects from a table via a rotated word pointer, computes a derived offset from a global table and divisor, decrements a countdown that conditionally sets flags in another record, and writes clamped results into a linked display record.
- `advance_and_reset_audio_volumes`: Tests a global word at offset 36 of the structure in a6 and if nonzero skips ahead; otherwise copies the value from offset 34 into offset 36, increments a counter at offset 32, and when that counter reaches 65 writes to DMACON with bit 15 set and clears both AUD0VOL and AUD1VOL to zero.

### Crazy Cones (1992)(Dakamar Software).adf bytes 514048-519168 (code never loaded by a reference run)

- `disable_interrupts_store_constants`: Disables all interrupts by writing zero to the custom chip interrupt enable register, stores two 16-bit constants (36222 and 40894) into consecutive global word variables, re-enables interrupts by writing a value with bit 15 set to the interrupt enable register, then returns the result of ORing a byte from data register D0 with 243.

### Crazy Cones (1992)(Dakamar Software).adf bytes 521216-536576 (code never loaded by a reference run)

- `set_hardware_constants_and_call_init`: Stores the value 101 into a global byte, loads an absolute address into a register, calls another routine, then stores 1 into a global word before returning.
- `copy_selected_disk_graphics_blocks`: Disables DMA, initializes loader state, then repeatedly copies 512-byte blocks selected by division by 11 into a destination buffer, advancing source and destination counters until done, then restores DMA.
- `decode_and_verify_disk_tracks`: Scans for track markers, verifies masked XOR data against a checksum, toggles a retry word on mismatch, combines bitplanes into 128 longwords per track, and stores the quotient of a global value divided by 11.
- `frag_subq_moveq_move_eor_dbra_andi_rts_2`: Short code fragment that subtracts 1 from d7, then loads 0 into d0, then copies the memory at a3 (advancing a3) to d1, then exclusive-ors d1 into d0, then loops back while counting down d7, then masks d0 with an address, then returns.
- `seek_track_and_start_disk_dma`: Loops comparing two global track positions masked to even values, calling a helper routine for each step until they match.
- `frag_move_nop_bsr_rts_5`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_move_nop_bsr_rts_6`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 231 to a fixed memory address, then calls another routine, then returns.
- `frag_btst_bne_rts_bsr_beq_bra_clr`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns, then calls another routine, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears a fixed memory address, then returns.
- `frag_bclr_bset_addi_bsr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then adds 2 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_bset_bclr_subi_bsr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then subtracts 2 from a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies 8000 to d7, then loops back while counting down d7, then returns.
- `initialize_raw_display_pointers`: Sets DMA state via offset 150 of a6, writes white to COLOR00, stores 512 at offset 256 of a6, then copies five pairs of split bitmap pointers (each pair from a source address with the high word swapped) into consecutive global word locations; finally installs a pointer through offset 128 of a6, clears the companion word at offset 136, and restores DMA state.
- `draw_indexed_glyph_column`: Uses the byte at a3 as an index into a table of four-byte pointers to select a source glyph structure, computes a destination offset in the bitmap from two global bytes (row multiplied by 400 plus column), and copies 16 bytes spaced 54 apart in the source into 16 destination positions spaced 40 apart.
- `frag_divu_swap_addi_move_clr_tst_bne_rt`: Short code fragment that divides d0 by 10 (unsigned), then swaps the halves of d0, then adds 48 to d0, then copies d0 to the memory just below a0 (moving a0 down), then clears d0, then swaps the halves of d0, then tests d0, then branches if the last result was not zero, then returns.
- `clear_bitmap_and_draw_digits`: Clears 50688 consecutive longwords starting at an absolute address using d7 as a decrementing counter initialized to -14849, then returns.
- `compute_bitmap_offset_and_set_dma`: Computes a bitmap address by multiplying d4 by 160, adding it to a base address, then dividing d3 by 16, shifting the remainder left by 1, and adding that as a sub-offset; if bit 6 of the word at offset 2 of a6 is clear, it writes DMA control values (offsets 100, 102, 68, 80, 84, 64, 66, 88) through the structure in a6.

### Crazy Cones (1992)(Dakamar Software).adf bytes 538112-538624 (code never loaded by a reference run)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### Crazy Cones (1992)(Dakamar Software).adf bytes 541184-542208 (code never loaded by a reference run)

- `frag_tst_bne_adda_dbra_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then adds 78 to a5, then loops back while counting down d7, then returns.
- `resolve_sprite_pointer_table`: Decrements a countdown byte at offset 74 of the structure in a5; when it reaches zero, reloads it from offset 73 and looks up an entry indexed by a counter at offset 70 in a table pointed to by offset 28.
- `frag_cmpi_beq_clr_adda_dbra_rts_2`: Short code fragment that compares the memory at an offset from a5 with 3, then branches if the last result was zero, then clears the memory at an offset from a5, then adds 78 to a5, then loops back while counting down d7, then returns.
- `frag_clr_adda_dbra_rts_2`: Short code fragment that clears the memory at an offset from a5, then adds 78 to a5, then loops back while counting down d7, then returns.

### Crazy Cones (1992)(Dakamar Software).adf bytes 544256-544768 (code never loaded by a reference run)

- `frag_move_add_subi_beq_rts_clr`: Short code fragment that copies a fixed memory address to d0, then adds d0 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns, then clears a fixed memory address, then returns.
