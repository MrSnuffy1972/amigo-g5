# Game 4839 (Space Ace (1990)(ReadySoft)(2)[cr QTX][m baddump]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04839). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4510862 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 46 of 46 named (0 author symbols), 46 of 46 described (18 by rule, 23 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 115 of 115 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 792 of 792 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2735 |
| code | 2706 |
| data | 4091666 |
| padding | 1083 |
| unused | 412672 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 117 | 2 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf:SpaceAce | 2 | 141 | 9 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 494 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- Space Ace (1990)(ReadySoft)(2)[cr QTX][m baddump]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX][m baddump].adf: custom-format (non-DOS) disk, 1719 non-empty blocks: matched against track-loaded segments
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: custom-format (non-DOS) disk, 1721 non-empty blocks: matched against track-loaded segments
- space ace (1990)(readysoft)(disk 4 of 5)(3)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr QTX].adf: custom-format (non-DOS) disk, 1724 non-empty blocks: matched against track-loaded segments
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: custom-format (non-DOS) disk, 1719 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 707 of the 865 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 121136 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121136 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 41 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 10 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 2 first-run image unit(s) in 1 version group(s); 6 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Space Ace (1990)(ReadySoft)(2)[cr QTX][m baddump]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX][m baddump].adf: blocks 2-115 (bytes 1024-59392) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.78)
- Space Ace (1990)(ReadySoft)(2)[cr QTX][m baddump]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX][m baddump].adf: blocks 117-1015 (bytes 59904-520192) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.86)
- Space Ace (1990)(ReadySoft)(2)[cr QTX][m baddump]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX][m baddump].adf: blocks 1019-1497 (bytes 521728-766976) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.95)
- Space Ace (1990)(ReadySoft)(2)[cr QTX][m baddump]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX][m baddump].adf: blocks 1500-1725 (bytes 768000-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.65)
- Space Ace (1990)(ReadySoft)(2)[cr QTX][m baddump]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX][m baddump].adf: blocks 1755-1755 (bytes 898560-899072) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.18)
- space ace (1990)(readysoft)(disk 1 of 5)(boot & 5)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 22-247 (bytes 11264-126976) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.00)
- space ace (1990)(readysoft)(disk 1 of 5)(boot & 5)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 264-539 (bytes 135168-276480) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.09)
- space ace (1990)(readysoft)(disk 1 of 5)(boot & 5)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 550-640 (bytes 281600-328192) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.87)
- space ace (1990)(readysoft)(disk 1 of 5)(boot & 5)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 643-825 (bytes 329216-422912) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.35)
- space ace (1990)(readysoft)(disk 1 of 5)(boot & 5)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf: blocks 1320-1595 (bytes 675840-817152) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.56)
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 2-1085 (bytes 1024-556032) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.94)
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 1087-1469 (bytes 556544-752640) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.09)
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 1472-1725 (bytes 753664-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.80)
- space ace (1990)(readysoft)(disk 4 of 5)(3)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr QTX].adf: blocks 2-1725 (bytes 1024-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.72)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 2-553 (bytes 1024-283648) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.67)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 556-1542 (bytes 284672-790016) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.94)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 1544-1559 (bytes 790528-798720) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.09)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 1562-1725 (bytes 799744-883712) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.64)
- 1 packed track region(s), 512 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf:SpaceAce

- `initialize_system_on_startup`: Sets the supervisor state vector at address zero, opens the dos.library using a name string from a local table, calls two library functions to obtain handles stored in global variables, and writes a 79-byte block from a local buffer through a pointer.
- `frag_move_subq_bne_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `decompress_packed_data_block`: Calls a bit-buffer refill routine and a bit-reading subroutine repeatedly to decode tokens from a packed stream.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `read_two_bit_depacker_token`: Reads 2 bits from the packed bit stream via a subroutine call and compares the result in d2 against 2; if less it branches forward, and if equal to 3 it branches backward.
- `copy_unpacked_block_bytes`: Adds 9 plus the current offset in d2 to form a bit count in d1, advances d2 by 2, then calls a subroutine.
- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_jump`: Disables interrupts, restores all registers from a saved block, acknowledges CIA-B interrupts, configures both CIA timer control registers, enables DMA, sets the COP jumper to a handler address, programs display registers including BPLCON0 and DIWSTRT/DDFSTRT, clears color registers, then jumps to another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_hardware_and_jump_obfuscated`: Disables interrupts and DMA, resets CIA parallel and interrupt registers, sets audio and disk control registers, clears eight sprite control words, then copies a block of data from chip memory to low work RAM in a loop.
- `update_disk_led_timing`: Sets bits 0-2 of CIAB_PRB to enable disk activity LED, then reads a signed 16-bit global counter; if negative it decrements another counter and checks CIAA_PRA bit 4 for joystick fire.
- `frag_tst_beq_andi_sf_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then masks a fixed memory address with 251, then tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address (2 times in a row), then returns.
- `frag_move_beq_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 56797 to d0, then jumps to another point in the code.
- `frag_bclr_beq_jsr_nop_moveq_move_bra`: Short code fragment that clears bit 7 of a fixed memory address, then branches if the last result was zero, then calls another routine, then pauses for one no-operation step (2 times in a row), then loads 243 into d0, then copies a fixed memory address to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_move_lea_jmp`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `frag_move_lea_andi_ori_lsr_rts`: Short code fragment that copies a0 to a fixed memory address, then loads the address of a fixed memory address into a0, then masks the memory at an offset from a0 with 192, then merges 8 into the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then shifts d0 right by 8, then copies 129 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then returns.
- `set_ciab_timer_compare_value`: Masks bits 6 and 7 of CIAB Control Register B preserving the lower six bits, then sets bit 3 to enable Timer A. Loads the low byte from d1 into the Timer A lower compare register and the high byte into the upper compare register, acknowledges pending interrupts by writing 130 to the interrupt control register, then branches back if a global flag at offset 744 is nonzero.
- `frag_sf_rts`: Short code fragment that clears a fixed memory address, then returns.
- `scan_slot_table_check_distances`: Scans up to four signed-byte entries starting at a pointer stored in a global variable, counting non-negative entries and recording the last index.
- `check_wrap_around_distance_threshold`: Computes the circular distance between two position values modulo 86400, scales a word difference by 1600 to form a threshold, and stores a boolean flag in a global byte at offset 748 indicating whether the distance exceeds that threshold.
- `compute_distance_check_threshold`: Loads a global long value and adds 19952 to it; if another global byte at offset 633 is zero it uses that sum, otherwise subtracts one global from another.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `configure_blitter_coppper_registers`: Clears a status byte at offset 750 of a global variable, then programs the custom chip blitter: sets the A pointer from a global long value, adds 8640 to it for the B pointer, writes a fixed control value to the blitter control register, clears the modulo table, and sets the size register to 51201.
- `blt_copy_display_list_entries`: Reads source pointer and word-sized size from tables at chip RAM offsets 128 and 156, programs the blitter to copy each entry, and waits for DMA completion.
- `frag_moveq_bra_2`: Short code fragment that loads 252 into d0, then jumps to another point in the code.
- `handle_input_event_codes`: Tests a 16-bit event code in d0 against several negative sentinel values, branching to different handlers for each.
- `increment_counter_check_wraparound`: If a byte in d3 is zero, clears a word-sized global flag, adds the value in d4 to a 16-bit global counter at offset 13624, and compares it against 1600.
- `decode_chunky_bitmap_frame`: Decodes a compressed bitmap frame from the source buffer pointed to by a6 into chip memory via a plane-pointer table, reading the VPOSR register for beam-position tracking.
- `frag_dbra_bra`: Short code fragment that loops back while counting down d5, then jumps to another point in the code.
- `decode_strided_bitmap_rows`: Decodes compressed bitmap data into a destination buffer using a stride, processing rows controlled by counters in d5 and d7.
- `decompresses_strided_bitmap_rows`: Decodes compressed bitmap data from a source buffer into a destination using a stride, processing rows controlled by counters in d5 and d7.
- `copy_bytes_with_stride`: Subtracts 129 from d0, then copies that many bytes sequentially from the source buffer in a6 to the destination in a1, advancing the destination by the stride in d4 after each byte.
- `decode_chunk_header_and_scanlines`: If bit 5 of the byte before the data pointer in a6 is set, reads a four-byte big-endian fill value from the stream and writes it repeatedly (four longwords per iteration, 652 iterations) into each of sixteen planar bitmaps obtained from a table at global variable 628.
- `decode_run_length_planes_3`: Decodes run-length-encoded data into four separate planar bitmaps pointed to by offsets in a table at a0, writing one byte per plane per pixel.
- `decode_run_length_planes_2`: Decodes run-length-encoded data into four separate planar bitmaps pointed to by offsets in a table at a0, writing one byte per plane per pixel.
- `decode_run_length_planes`: Decodes run-length-encoded data into four separate planar bitmaps pointed to by offsets in a table at a0, writing one byte per plane per pixel with stride d6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_moveq_movea_jsr_ori`: Short code fragment that copies 18440 to d1, then loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then merges 0 into d0.
- `frag_moveq_movea_jsr`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
