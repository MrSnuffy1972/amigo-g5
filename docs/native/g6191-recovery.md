# Game 6191 (edd the duck! (1990)(impulze)[cr angels - defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06191). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (937552 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 230 of 230 named (0 author symbols), 230 of 230 described (47 by rule, 105 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3141 of 3141 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4096 bytes, 6 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4875 of 4875 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 39068 |
| code | 32232 |
| data | 773028 |
| padding | 40 |
| unused | 93184 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf:bootblock | 1 | 23 | 1 |
| logged disk load from Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf boot-block load | 1 | 648 | 52 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4131 | 171 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 687104-687616 (code never loaded by a reference run) | 1 | 55 | 3 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 689152-690688 (code never loaded by a reference run) | 1 | 10 | 1 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 691200-691712 (code never loaded by a reference run) | 1 | 8 | 2 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 713216-714240 (code never loaded by a reference run) | 1 | 0 | 0 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 719360-719872 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: custom-format (non-DOS) disk, 1538 non-empty blocks: matched against track-loaded segments
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: the boot block reads 32768 bytes from disk offset 745472 to an address (found statically); recovered as a unit
- runtime segment an address (play-deep-routesrp): 3130 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 687104-687616 look like code no run loaded: recovered position-independently (load address unknown)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 689152-690688 look like code no run loaded: recovered position-independently (load address unknown)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 691200-691712 look like code no run loaded: recovered position-independently (load address unknown)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 713216-714240 look like code no run loaded: recovered position-independently (load address unknown)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 719360-719872 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: 6 logged loads cover 36864 bytes of the image
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: 46 track-loaded blocks found in recovered runtime segments and classified through them
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 22-115 (bytes 11264-59392) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.48)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 125-131 (bytes 64000-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.87)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 141-153 (bytes 72192-78848) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.93)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 157-169 (bytes 80384-87040) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.75)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 173-184 (bytes 88576-94720) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.70)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 189-200 (bytes 96768-102912) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.71)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 204-233 (bytes 104448-119808) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.09)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 235-263 (bytes 120320-135168) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.46)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 266-301 (bytes 136192-154624) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.59)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 303-327 (bytes 155136-167936) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.70)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 329-332 (bytes 168448-170496) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.54)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 334-564 (bytes 171008-289280) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.11)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 566-598 (bytes 289792-306688) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.17)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 600-602 (bytes 307200-308736) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.13)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 604-608 (bytes 309248-311808) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.97)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 610-634 (bytes 312320-325120) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.01)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 636-751 (bytes 325632-385024) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.73)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 756-836 (bytes 387072-428544) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.11)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 852-865 (bytes 436224-443392) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.66)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 868-880 (bytes 444416-451072) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.51)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 883-896 (bytes 452096-459264) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.08)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 899-901 (bytes 460288-461824) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.59)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 903-912 (bytes 462336-467456) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.02)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 915-927 (bytes 468480-475136) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.63)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 930-995 (bytes 476160-509952) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.16)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 997-1002 (bytes 510464-513536) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.34)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1009-1018 (bytes 516608-521728) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.00)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1025-1103 (bytes 524800-565248) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.13)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1106-1134 (bytes 566272-581120) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.04)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1136-1138 (bytes 581632-583168) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.13)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1140-1144 (bytes 583680-586240) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.97)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1146-1170 (bytes 586752-599552) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.01)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1172-1298 (bytes 600064-665088) outside the filesystem hold data, not code (opcode density 0.001, entropy 7.05)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1332-1332 (bytes 681984-682496) outside the filesystem hold data, not code (opcode density 0.008, entropy 0.25)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1334-1334 (bytes 683008-683520) outside the filesystem hold data, not code (opcode density 0.059, entropy 3.00)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1337-1337 (bytes 684544-685056) outside the filesystem hold data, not code (opcode density 0.039, entropy 4.90)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1358-1358 (bytes 695296-695808) outside the filesystem hold data, not code (opcode density 0.043, entropy 4.81)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1360-1362 (bytes 696320-697856) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.05)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1371-1371 (bytes 701952-702464) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.93)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1375-1375 (bytes 704000-704512) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.35)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1383-1383 (bytes 708096-708608) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.42)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1396-1397 (bytes 714752-715776) outside the filesystem hold data, not code (opcode density 0.045, entropy 5.31)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1434-1436 (bytes 734208-735744) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.75)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1444-1447 (bytes 739328-741376) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.30)
- 4 never-loaded region(s), 3584 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 129536 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf:bootblock

- `allocate_memory_and_send_disk_command`: Allocates 32768 bytes of fast memory with the clear flag, stores the pointer into an IO request structure at offset 40, sets fields for a disk read command (command 2, length 32768, data address), calls DoIO to execute it, and jumps to the loaded code if no error occurred or returns minus one on failure.

### logged disk load from Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf boot-block load

- `disable_interrupts_and_copy_boot_code`: Disables all custom chip interrupts by writing 32767 to both interrupt control and enable registers, disables DMA, stores a value into the Kickstart jump table, then copies 28 longwords from a source in the ROM area to address a fixed address and jumps there.
- `frag_moveq_move_lea_bsr_tst_bne_rts`: Short code fragment that loads 0 into d0, then copies 336 to d1, then copies 63 to d2, then copies 0 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_moveq_move_lea_bsr_tst_bne_rts_2`: Short code fragment that loads 0 into d0, then copies 740 to d1, then copies 712 to d2, then copies 32768 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `load_disk_sector_data`: Saves registers, computes a track or sector offset from d0 by rotating right two bits and masking bit 2, then divides a position value in d1 by 11 to derive row and column indices.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `initialize_game_loop`: Loops four times, clearing three word-sized stack variables each pass and testing CIAA port bit 2 for a fire button press.
- `retry_disk_read_with_motor_timing`: Loops up to four times attempting a disk read: it calls a delay routine, checks CIAA port bit 3 for drive readiness, configures DMA and disk track registers in the custom chip area, sets ADKCON for audio/disk control, triggers an interrupt request, and retries on failure before giving up.
- `loop_copy_blocks_with_validation`: Loads ten into d2 as a loop counter, then repeatedly loads an address from offset 6 of a5 into a0, copies 64 bytes via a subroutine call, calls another routine that may branch on failure, and decrements the counter in a dbra loop until all ten iterations complete.
- `validate_sector_data_and_store_offsets`: Calls a verification routine, checks that a returned value matches a global at offset minus 18 of a6, validates two byte values against the constant 11, then decrements one value by 1 and stores it along with a computed difference into two word-sized fields in the structure.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `process_object_collision_and_update`: Loads a base pointer from a stack frame offset, advances past 1024 bytes, then scales another stack value by 1088 and adds it to reach an object structure.
- `compare_and_copy_object_block`: Loads an address at offset 64 from a5 into a0, copies 1024 bytes via a helper call, saves the result on the stack, then calls another routine to read from offset 56 of a5 and compares the two results.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts_2`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `compute_longword_xor_checksum`: XORs together (d1 divided by 4) longwords from the buffer pointed to by a0, accumulates the result starting from zero, masks it with a fixed address to keep only even bit positions, and returns the checksum in d0.
- `fill_memory_with_pattern`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `poll_joystick_fire_button`: Tests CIAA port bit 4 for a fire button press; if pressed, it loops five times calling another routine with parameters d0 equals 3 and d1 equals 255, otherwise it sets d0 to 30 and branches to a shared exit path.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `write_trap_vectors_and_copy_code`: Writes four longwords containing trap instruction values into consecutive fixed memory addresses starting at 53944, then copies eighty longwords from a PC-relative source to a destination at address 7ff00 using a dbra loop, and finally jumps through a pointer stored at address 50006.
- `check_joystick_port_and_clear_state`: Waits in a loop until the low 9 bits of a longword at offset 4 of a6 match d0, then checks CIAA bit 6; if clear it zeroes a global word, and if POTGOR bit 2 is also clear it writes two NOP instructions into two consecutive longwords in RAM.
- `frag_move_lea_clr_dbra_rts_2`: Short code fragment that copies 15 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_level_and_reset_state`: Decrements a global counter until it wraps to -1, then loads a word from a table indexed by that value and computes a base address by multiplying it by 800 and adding a constant.
- `frag_cmpi_beq_rts_bne_move`: Short code fragment that compares a fixed memory address with 25, then branches if the last result was zero, then returns, then compares a fixed memory address with 16, then branches if the last result was zero, then compares a fixed memory address with 64, then branches if the last result was not zero, then returns, then copies 1 to a fixed memory address, then returns.
- `initialize_game_state_and_copy_data`: Returns immediately if a global flag at offset 50494 is nonzero, otherwise calls several initialization subroutines, sets a state variable to 1, and configures display parameters in globals starting at offset 7CF4.
- `update_sprite_attributes`: Reads a global index, looks up a pointer from a table indexed by that value scaled by four, then compares the current frame counter against a threshold stored at offset 0 of the entry.
- `initialize_four_sprite_entries`: Calls a sprite initialization routine four times in sequence, each time setting d0, d1, d2 to different source and destination address constants, writing 4096 to a global word at offset 5004c, loading d5 with 4042, clearing d4, then invoking the helper.
- `initialize_two_sprite_entries`: Calls a sprite initialization routine twice, setting d0 to chip memory address an address and d1 to an address for the first call and an address for the second, with d2 as an address.
- `initialize_sprite_structure`: Loops three times, storing register values d0, d1, d2, d5, and d4 into word offsets 64 through 84 of the structure in a6, setting fixed constants at offsets 96 through 102, then calls another routine to compute coordinates.
- `initialize_level_and_wait_input`: Calls several initialization subroutines, copies memory blocks from chip address an address to an address using a copy helper with parameters in d0 through d3, then tests bit 7 of the CIAA PRA register.
- `initialize_level_and_poll_joystick`: Calls several initialization subroutines, copies three memory blocks from chip address using a copy helper, reads two word values from tables indexed by a global variable and passes them to another routine.
- `process_animation_frames`: Loops twice reading two counts from a data block, calls another routine with values 160 and 158 in an inner loop, then clears a region of 304 rows of five words each starting at address a fixed address.
- `frag_move_movea_bsr_rts`: Short code fragment that copies 32 to d0, then copies 104 to d1, then copies 3 to d2, then copies 80 to d3, then copies an address to a1, then copies an address to a0, then calls another routine, then returns.
- `frag_move_movea_bsr_rts_2`: Short code fragment that copies 14 to d0, then copies 152 to d1, then copies 4 to d2, then copies 48 to d3, then copies an address to a1, then copies an address to a0, then calls another routine, then returns.
- `frag_move_movea_bsr_rts_3`: Short code fragment that copies 26 to d0, then copies 184 to d1, then copies 5 to d2, then copies 16 to d3, then copies an address to a1, then copies an address to a0, then calls another routine, then returns.
- `copy_memory_blocks`: Computes source and destination addresses from d0, d1, and d2, then loops three times copying word values between memory regions.
- `initialize_level_and_update_score`: Calls multiple initialization subroutines, runs a delay loop of 60 iterations calling two subroutines each time, then waits for the fire button in CIAA_PRA while running another delay loop of up to 490 iterations.
- `transfer_screen_data`: Computes an offset from a global variable subtracted from 3 and doubled, then copies words from a source region at a fixed address into two separate destination buffers at a fixed address and a fixed address.
- `copy_screen_data_blocks`: Copies longword data from chip memory at address an address into two destination buffers at an address and an address using a triple-nested loop: an inner loop of 9 iterations copying one longword each, a middle loop of 23 rows advancing both destinations by 120 bytes, and an outer loop of 3 planes advancing the source by 7048 bytes.
- `update_frame_counter`: Tests a global counter for zero; if nonzero it sets another global to 1, then indexes into a word table using the counter doubled.
- `update_text_display`: Updates character positions in a text buffer based on input from a global variable, with conditional resets and cursor adjustments.
- `advance_text_scroll_position`: Returns if a global counter at offset 504F6 is zero, otherwise sets a flag at 504F8 to 1, reads a word from a table indexed by the counter doubled, and compares it to -60.
- `check_object_proximity_and_activate`: Returns if either of two global flags is nonzero.
- `check_proximity_and_update_object_state`: Returns if a global flag at offset 504EA is zero.
- `handle_input_state`: Tests bit 7 of CIAA_PRA and returns immediately if set.
- `frag_lea_moveq_tst_beq_subi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d0, then tests the memory at a0, then branches if the last result was zero, then subtracts 1 from the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `manage_timer_values`: Tests a global activation flag for zero and exits if clear.
- `check_object_proximity_removal`: Tests a global flag and exits if nonzero, then loops seven times over parallel tables of word values at offsets 503b2, 503c6, 503da, and 503ee.
- `update_object_state`: Saves all registers, reads an index from d1 into a table at a fixed address to look up a pointer in another table scaled by four, then uses a sub-index from offset a fixed address to read a word from the pointed-to entry.
- `update_object_counters_loop`: Loops 31 times over an array of word entries starting at offset 50112.
- `process_game_data`: Uses an index in d1 to look up a pointer from a table at a fixed address scaled by four, then reads a word from the entry using a sub-index at offset a fixed address.
- `frag_move_rts_5`: Short code fragment that copies 128 to the memory at an offset from a6, then returns.
- `frag_move_lea_rts`: Short code fragment that copies 128 to the memory at an offset from a6, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a6, then copies 32896 to the memory at an offset from a6, then returns.
- `configure_display_and_call_loader_2`: Clears a global flag, calls an initialization routine, then programs three display configurations by writing width, height, depth and memory address values into a set of global registers followed by a configuration call each time.
- `configure_display_and_call_loader`: Calls two subroutines, runs a delay loop calling two more subroutines with values 200 and 195, then stores four display parameters (570, 166, 32768, and an address) into consecutive globals starting at offset 7CF4.
- `frag_move_clr_tst_beq_btst_dbra_rts`: Short code fragment that copies 511 to d0, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then tests bit 7 of a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `frag_bset_rts`: Short code fragment that sets bit 0 of a fixed memory address, then returns.
- `copy_memory_blocks_between_regions`: Copies long word values from chip memory at address a fixed address into a destination region at a fixed address using nested loops: an inner loop of 9 iterations transfers four longs per block (at offsets 8008, 16016, 24024, and 0 from the source) and advances both pointers, while an outer loop of 199 iterations steps through blocks with a stride of 120 bytes in the destination.
- `load_and_wait_for_input`: Reads a word from a data table and stores it into a global variable; if the value is negative one it returns immediately.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_sprite_data`: Copies sprite-related data from one memory region to another, processing multiple blocks and updating pointers during the transfer.
- `process_data_tables_copy`: Loops nine times copying four bytes from source rows indexed by a byte table at offset 1A2C into a destination buffer at 48C2, advancing the destination by 16 each row.
- `sort_byte_pairs_bubble`: Performs a bubble sort on an array of 8 byte pairs in a global table, comparing each adjacent pair by looking up their values as word indices in a separate lookup table and swapping the bytes when the first value is greater than the second.
- `update_counter_array_from_threshold`: Clears a 4-byte counter array, then iterates over 3 entries comparing each against a 16-bit threshold in d6; when the threshold is greater than or equal to an entry it subtracts that entry from the threshold and increments the corresponding counter byte.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (btst.l, btst.l) and then falls through into the code that follows, with no return of its own.
- `process_indexed_entries_with_counters`: Loops over 8 word-indexed entries (indices 0 to 14 step 2), skipping those that are zero.
- `update_and_validate_single_entry`: Compares two global word values; if they differ it clears a sub-index counter, copies one value into the other's slot, then uses the updated index to look up a pointer through a table and reads a word from that structure.
- `clear_and_update_tables`: Clears multiple memory regions and updates data in tables based on comparisons with a global variable, then returns.
- `process_movement_sequence`: Checks multiple global state variables to decide whether to begin a movement sequence.
- `clamp_global_word_value`: Clamps a global word variable between a minimum of 3 and a maximum of 294.
- `handle_menu_selection_input`: Tests two global flags and exits if either is nonzero, then reads a byte from offset 50504 masked to its low nibble.
- `compute_scaled_coordinate_values`: Saves all registers, calls another routine, then reads a global word variable and stores its value shifted right by 3 bits into one memory location.
- `check_and_update_flag`: Checks conditions based on global variables and memory values, updates a flag variable, and calls another routine multiple times during loop iterations.
- `adjust_game_counters`: Stores a default value of 5 into a global word, then compares another global word at offset 4 from it with 1; if equal, overwrites the first global with 4 and calls a joystick decoding routine.
- `validate_coordinates_clear_flag`: Saves all registers, calls a coordinate computation routine, then computes an offset by multiplying a global word at offset 70 by 40 and adding a global word at offset 68.
- `adjust_animation_frame_counter`: Checks a global flag at offset a fixed address and returns if nonzero; otherwise it reads a global word at offset a fixed address and, when that value is not zero, increments a counter at a global variable while it is below 100, calling another routine each step.
- `format_and_display_hud_values`: Computes a value from three global words by adding them, adding 8, then shifting right by 3, and writes its high byte and low byte as ASCII digits into two separate display buffers via repeated calls to a number-to-string routine.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 15998 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `decode_joystick_direction_bits`: Initializes a global byte to 255, then reads a word from offset 12 of the structure in a6 and conditionally clears specific bits (3, 2, 1, and 0) of that global byte based on individual bit tests against the input word and its Gray-code-converted form.
- `copy_animation_frame_data`: Reads a byte from the stream pointed to by a5, masks it with 127, uses it as an index into a word-offset table at a fixed address to locate a source block in chip memory, then copies 64 longwords (four groups of four longwords spaced 8008 bytes apart) from that block into the destination buffer pointed to by a0, advancing both pointers by 160 bytes per group.
- `advance_animation_frame_counter`: Checks a global state variable against 69 and returns if equal.
- `copy_data_with_offset_twice`: Loads a source pointer from a global variable, advances it by 120 bytes, then copies 10 four-byte items from a destination table into the source via a subroutine call in a loop.
- `copy_data_blocks_without_offset`: Loads a source pointer from a global variable and copies 10 four-byte items from a destination table via a subroutine call in a loop.
- `frag_lea_move_andi_asl_adda_rts`: Short code fragment that loads the address of a fixed memory address into a3, then copies the memory at a5 (advancing a5) to d5, then masks d5 with 255, then shifts d5 left by 3, then adds d5 to a3, then copies the memory at a3 to the memory at a0, then copies the memory at an offset from a3 to the memory at an offset from a0, then returns.
- `copy_animation_frames_with_offset`: Loads a source pointer from a global at offset 20, adds 120 to it, then loads a destination pointer from a global at offset 12.
- `decrement_frame_countdown_timers`: Checks a global word at offset 5003C and returns if zero, otherwise increments two counters and decrements countdown timers at offsets 5004E and 50034.
- `copy_animation_frames_no_offset`: Loads a source pointer from a global at offset 20 and a destination pointer from a global at offset 12 without any added offset to the source.
- `frag_move_asl_add_mulu_rts`: Short code fragment that copies an address to a fixed memory address, then copies a fixed memory address to d0, then shifts d0 left by 4, then adds a fixed memory address to d0, then multiplies d0 by 160 (unsigned), then adds d0 to a fixed memory address, then returns.
- `frag_move_mulu_add_rts`: Short code fragment that copies an address to a fixed memory address, then copies a fixed memory address to d0, then multiplies d0 by 2560 (unsigned), then adds d0 to a fixed memory address, then copies an address to a fixed memory address, then copies a fixed memory address to d0, then multiplies d0 by 80 (unsigned), then adds d0 to a fixed memory address, then returns.
- `toggle_index_and_copy_coordinates`: Toggles bit 0 of a global word variable to select one of two table entries, then copies four-byte values from that entry into three consecutive eight-byte slots in a local buffer, storing the low and high words at offsets 6 and 2 respectively, advancing the source by 40 bytes each iteration.
- `frag_or_bra`: Short code fragment that merges d0 into d0, then jumps to another point in the code.
- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 60 to d2, then copies 240 to d0, then calls another routine, then copies 238 to d0, then calls another routine, then loops back while counting down d2, then returns.
- `initialize_graphics_structure_fields`: Calls a table initialization routine, then stores the address of a local data table into offset 128 of the structure in a6.
- `initialize_three_tables_from_chip`: Reads four-byte values starting from chip memory address an address and writes them into three separate local buffers simultaneously, storing the low word at offset 6 and high word at offset 2 of each eight-byte entry, looping four times with source advancing by 40 bytes and destinations by 8.
- `frag_move_rts_2`: Short code fragment that copies 32767 to the memory at an offset from a6 (2 times in a row), then copies 127 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 136 to a fixed memory address, then copies 32767 to the memory at an offset from a6, then copies 49208 to the memory at an offset from a6, then returns.
- `handle_interrupt_request_bits`: Saves all registers, reads the custom chip's interrupt request enable register at offset 28 and ANDs it with the interrupt request register at offset 30, masks the result to bits 4-6 (value 112), and writes that back to the interrupt request register at offset 156.
- `handle_keyboard_input`: Reads CIAA interrupt flag, sets bit 6 of CIAA_CRA, waits 16 iterations, clears bit 6, reads CIAA_SDR, rotates it right by 1 after complementing, stores result in a global variable, calls another routine, then writes 8 to INTREQ.
- `frag_andi_cmp_beq_move_lea_clr_rts`: Short code fragment that masks d0 with 127, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then copies a fixed memory address to d2, then loads the address of a fixed memory address into a0, then compares d0 with an indexed entry from a0, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_lea_move_adda_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `frag_lea_move_clr_adda_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a fixed memory address into a2, then copies 15 to d0, then copies 0 to the memory at an offset from a1, then clears the memory at a2 (advancing a2), then adds 4 to a1, then loops back while counting down d0, then returns.
- `frag_movem_move_bsr_dbra_rts`: Short code fragment that saves registers on the stack, then copies 15 to d1, then copies 250 to d0, then calls another routine (2 times in a row), then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `decrement_bcd_digit_once`: Reads a 16-bit value from offset 2 of a structure pointed to by a global address, then conditionally subtracts 256 if the high nibble is nonzero, otherwise subtracts 16 if the mid nibble is nonzero, otherwise subtracts 1 if the low nibble is nonzero, and stores the result back.
- `frag_movem_move_bsr_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 17 to d1, then copies 240 to d0, then calls another routine, then copies 238 to d0, then calls another routine (2 times in a row), then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `decrement_bcd_by_counter_once`: Reads a 16-bit value from the address in a4 and uses a counter in d1 to repeatedly subtract 1 from the low nibble, 16 from the mid nibble, and 256 from the high nibble, combining results with OR operations and storing the final value at offset 2 of a structure pointed to by a global address.
- `frag_move_bsr_dbra_rts_2`: Short code fragment that copies 17 to d1, then copies 240 to d0, then calls another routine, then copies 238 to d0, then calls another routine (2 times in a row), then loops back while counting down d1, then returns.
- `decrement_bcd_table_from_a4`: Loops 16 times reading a 16-bit value from the address in a4, subtracting 1 from the low nibble, 16 from the mid nibble, and 256 from the high nibble using counter d1 for each subtraction, OR-combining results and storing to offset 2 of successive four-byte entries in a destination table, advancing both source and destination pointers.
- `frag_move_bsr_dbra_rts_3`: Short code fragment that copies 17 to d1, then copies 238 to d0, then calls another routine (2 times in a row), then loops back while counting down d1, then returns.
- `decrement_bcd_table_from_local`: Loops 16 times reading a 16-bit value from a local data table, subtracting 1 from the low nibble, 16 from the mid nibble, and 256 from the high nibble using counter d1 for each subtraction, OR-combining results and storing to offset 2 of successive four-byte entries in a destination buffer.
- `frag_move_bsr_dbra_rts_4`: Short code fragment that copies 15 to d1, then copies 250 to d0, then calls another routine (2 times in a row), then loops back while counting down d1, then returns.
- `decrement_bcd_table_conditional_once`: Saves registers, then loops 16 times reading a 16-bit value from offset 2 of each four-byte entry in a table, conditionally subtracting 256 if the high nibble is nonzero, else 16 if the mid nibble is nonzero, else 1 if the low nibble is nonzero, storing the result back and advancing by 4 bytes each iteration.
- `frag_move_jsr_nop_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then pauses for one no-operation step (4 times in a row), then copies the top of the stack to d1, then returns.
- `process_sprite_coordinates_by_range`: Loops from index 30 down to 0 in steps of 2, reading words from three parallel tables and storing them into global variables.
- `load_sprite_coordinates`: Calculates sprite position coordinates using global variables and table lookups, stores the results into fields of the structure in a6 (including color and size values), and calls another routine four times with progressively offset coordinates between each store.
- `update_sprite_data`: Calculates sprite coordinates and attributes based on global variables, then stores the results into a structure pointed to by a6.
- `compute_parallax_scroll_offset`: Reads a vertical scroll position from a global variable, applies a conditional adjustment if it falls within a specific range (subtracting 40 and recalculating), then computes a horizontal offset using a lookup table indexed by a frame counter.
- `wait_while_bit6_set`: Loops while bit 6 of the byte at offset 2 of the structure in a6 is set, and otherwise returns.
- `initialize_render_data`: Computes rendering parameters from global variables including a tile index and a lookup table selected by a parity flag, then stores position, size, color, and scroll values into a structure in a6.
- `process_second_sprite_table_entries`: Loops from index 14 down to 0 in steps of 2, reading words from three tables at offsets 503DA, 504D2, 503B2, and 503C6, storing them into globals.
- `compute_sprite_position_and_store`: Computes a pixel position from two global coordinate variables using a lookup table indexed by a hardware register value, then stores the result along with fixed constants into a sprite structure pointed to by a6 at offsets 64 through 102.
- `update_sprite_data_repeatedly`: Repeatedly stores position coordinates from d0, d1, and d2 along with fixed dimensions (38 by 158) and velocity values into a sprite structure at offsets 64 through 102 in a6, then calls another routine to process the data.
- `compute_scroll_offset_and_update_sprite`: Reads a global word, subtracts 199, and if the result is at most 15 computes a scaled offset stored into a global variable and decrements the original global by 40.
- `compute_transition_offset_and_update`: Reads a global word, subtracts it from 40, and if the difference is at most 15 stores a scaled value into two separate globals.
- `initialize_object_properties`: Calls another routine, then reads a word from a hardware register, inverts bit 0, shifts left by 2, and uses the result as an index into a table to load a long value at offset 84 of the structure in a6.
- `fill_chip_memory_block`: Loads d7 with an incremented value, sets a0 to address an address, and writes the 32-bit value from d7 repeatedly in groups of 16 longs per iteration, looping 400 times via dbra on d0 initialized to 399.
- `process_sprite_data`: Reads byte values from a table using indexed addressing, compares them against specific constants (negative one and negative two), and conditionally updates a global variable while performing address calculations for memory access.
- `copy_interleaved_bitplane_rows`: Computes a source pointer in a table at a fixed address by subtracting 20 repeatedly from d0 and advancing the pointer by 640 bytes each time, then doubles the remainder as a byte offset.
- `copy_bitplane_rows_dual_bank`: Computes a source pointer from a table at a fixed address using repeated subtraction of 20 and stride 320, then copies 8 bytes at stride 40 to destination offsets spaced 160 apart starting at a1.
- `process_sprite_command_stream`: Reads a pointer from a table indexed by d0 shifted left by 2, then loops reading command bytes.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 7999 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then copies 7999 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `generate_pattern_table`: Generates a table of 16-bit values by adding incrementing counters to a base value, storing results in memory with specific offset patterns through nested loops.
- `generate_offset_lookup_table`: Fills a table starting at a fixed address with 13 rows of 10 sixteen-bit values each.
- `generate_alternate_offset_table`: Fills a table starting at a different fixed address with 13 rows of 20 sixteen-bit values each.
- `apply_bitmask_to_display`: Computes a destination address in chip memory at an address using two global word values for column and row offsets scaled by 4 and 2560 respectively.
- `frag_move_lsr_lea_andi_rts`: Short code fragment that copies d0 to d1, then shifts d0 right by 4, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to the memory at a0 (advancing a0), then masks d1 with 15, then copies an indexed entry from a1 to the memory at a0, then returns.
- `transform_and_clear_coordinate_tables`: Reads a pointer from a table indexed by a global word, then loops 32 times extracting three words per entry: masks the first with 511 and subtracts 24, subtracts 40 from the second, and shifts the third right by 8, storing each result into separate destination tables.
- `setup_shifted_control_values`: Reads two pointers from tables indexed by a global word, then loops 20 times.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then copies an address to a fixed memory address, then returns, then copies an address to a fixed memory address, then returns.
- `frag_jsr_move_rts`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_movea_jsr_rts`: Short code fragment that copies a fixed memory address to a0, then calls the routine whose address is in a0, then returns.
- `frag_jsr_move_rts_2`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_move_lea_bsr_dbra_rts`: Short code fragment that copies 11 to d1, then loads the address of a fixed memory address into a0, then calls another routine, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then loops back while counting down d1, then returns.
- `update_color_register_loop`: Clears specific bits from two bytes at offsets -2 and -3 relative to a0 using a mask derived from d7, then sets corresponding bits in separate byte locations pointed to by a5 and a2.
- `frag_move_lea_bsr_dbra_rts_2`: Short code fragment that copies 16 to d1, then loads the address of a fixed memory address into a0, then calls another routine, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then loops back while counting down d1, then returns.
- `frag_move_andi_cmp_blt_bgt_rts`: Short code fragment that copies a fixed memory address to d2, then masks d2 with 255, then compares d2 with 50, then branches if the comparison was less, then copies a fixed memory address to d2, then masks d2 with 255, then compares d2 with 40, then branches if the comparison was greater, then returns.
- `frag_movem_clr_move_bsr_rts`: Short code fragment that saves registers on the stack, then clears a fixed memory address, then copies 100 to d0, then calls another routine, then copies 96 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `copy_pattern_data_to_buffer`: Saves all registers, clears a global flag at address a fixed address, initializes audio channels with values 100 and 96, then copies pattern data from a source table indexed by d0 into a buffer at a fixed address.
- `initialize_audio_channels`: Searches a byte table for the smallest entry, computes values based on this minimum, fills an integer table with these computed values, clears multiple memory blocks, and sets audio volume registers to zero.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `process_audio_channels_tick`: Increments a global tick counter that cycles through values 0 to 4; on each tick it processes up to four audio channels by checking an active flag at offset 3 of each channel descriptor and calling a sub-routine with the corresponding CIA register base address.
- `decode_input_packet`: Reads a command byte and a data byte from a packed input packet, then updates stored axis values with clamping so they stay within fixed limits.
- `decode_input_packet_2`: Reads a packed input packet from a buffer, decoding the axis bytes and applying them to stored values while advancing a running total when the packet carries a delta.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `run_level_loading_loop`: Stores a constant value into a global variable, calls an initialization routine that waits for input, then checks the return value.
- `advance_blitter_cell_copy`: Divides a position by eleven to find a cell and offset, then copies a run of cells with the blitter, advancing until the count is used up.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_object_turn_cycle`: Loops up to eleven times over an object slot indexed by a global counter multiplied by 1088, calling helper routines each iteration to check collision conditions and update movement state.
- `frag_move_sub_mulu_rts_2`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte_2`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern_2`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state_2`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms_2`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr_2`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_2`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `bitwise_mix_store_word_2`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read_2`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `frag_move_tst_rts_2`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq_2`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts_2`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts_2`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry_2`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_port_into_status_byte_2`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table_2`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts_2`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq_2`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts_4`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_moveq_and_rte`: Short code fragment that loads 119 into d1, then masks d3 with a location in the code, then returns from the exception.

### Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 687104-687616 (code never loaded by a reference run)

- `check_proximity_and_activate_entry`: Loops over parallel arrays pointed to by a0 through a3, computing absolute differences between coordinate pairs and comparing them against thresholds of 16 and 21.
- `frag_btst_beq_rts`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_position_from_globals`: Checks two global words for zero; if both are zero it copies two values from fixed addresses adding offsets of 8 and 18 respectively, sets an active flag to one, stores constants 16 and negative 6 into subsequent globals, and conditionally overwrites the last constant with 6 based on a comparison against another global.

### Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 689152-690688 (code never loaded by a reference run)

- `store_word_to_four_tables`: Stores the word in d5 and three words read from offsets within the structure pointed to by a3 into four separate fixed-address tables indexed by d1, then increments the value at the last table entry by 8 before returning.

### Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 691200-691712 (code never loaded by a reference run)

- `frag_cmpi_blt_move_rts`: Short code fragment that compares a fixed memory address with 293, then branches if the comparison was less, then copies 294 to a fixed memory address, then returns.
- `frag_cmpi_bgt_move_rts`: Short code fragment that compares a fixed memory address with 3, then branches if the comparison was greater, then copies 3 to a fixed memory address, then returns.
