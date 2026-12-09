# Game 6191 (edd the duck! (1990)(impulze)[cr angels - defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06191). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (927968 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 20 raw-word lines |
| Functions named and described | pass, 202 of 202 named (0 author symbols), 202 of 202 described (42 by rule, 87 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1616 of 1616 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4096 bytes, 5 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4132 of 4132 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 27666 |
| code | 27064 |
| data | 780016 |
| padding | 38 |
| unused | 93184 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf:bootblock | 1 | 23 | 1 |
| logged disk load from Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf boot-block load | 1 | 648 | 52 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2425 | 91 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 941 | 52 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 683008-684032 (code never loaded by a reference run) | 1 | 0 | 0 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 687104-687616 (code never loaded by a reference run) | 1 | 52 | 2 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 689152-690688 (code never loaded by a reference run) | 1 | 10 | 1 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 691200-691712 (code never loaded by a reference run) | 1 | 8 | 2 |
| Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 719360-719872 (code never loaded by a reference run) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |

## Cases handled

- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: custom-format (non-DOS) disk, 1538 non-empty blocks: matched against track-loaded segments
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: the boot block reads 32768 bytes from disk offset 745472 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500): 1187 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 418 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 683008-684032 look like code no run loaded: recovered position-independently (load address unknown)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 687104-687616 look like code no run loaded: recovered position-independently (load address unknown)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 689152-690688 look like code no run loaded: recovered position-independently (load address unknown)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 691200-691712 look like code no run loaded: recovered position-independently (load address unknown)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: bytes 719360-719872 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: 6 logged loads cover 36864 bytes of the image
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: 36 track-loaded blocks found in recovered runtime segments and classified through them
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
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1337-1337 (bytes 684544-685056) outside the filesystem hold data, not code (opcode density 0.039, entropy 4.90)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1358-1358 (bytes 695296-695808) outside the filesystem hold data, not code (opcode density 0.043, entropy 4.81)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1360-1362 (bytes 696320-697856) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.05)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1371-1371 (bytes 701952-702464) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.93)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1375-1375 (bytes 704000-704512) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.35)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1383-1394 (bytes 708096-714240) outside the filesystem hold data, not code (opcode density 0.018, entropy 4.29)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1396-1397 (bytes 714752-715776) outside the filesystem hold data, not code (opcode density 0.045, entropy 5.31)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1434-1436 (bytes 734208-735744) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.75)
- edd the duck! (1990)(impulze)[cr angels - defjam]/Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf: blocks 1444-1447 (bytes 739328-741376) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.30)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 96 bytes, added as run-time units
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

- `run_main_game_loop`: Clears a global word variable then enters a loop that repeatedly calls many subroutines for object updates, collision checks, table processing, and input handling.
- `frag_cmpi_beq_rts_bne_move`: Short code fragment that compares a fixed memory address with 25, then branches if the last result was zero, then returns, then compares a fixed memory address with 16, then branches if the last result was zero, then compares a fixed memory address with 64, then branches if the last result was not zero, then returns, then copies 1 to a fixed memory address, then returns.
- `initialize_game_state`: Checks a global flag for zero before proceeding; if clear it calls several setup helpers, stores constants into globals including chip memory addresses, then loops 200 times copying four longwords per iteration from a source region at 60000 to a destination at 70000 with stride-based offsets.
- `update_sprite_attributes_from_table`: Reads a global index, uses it to select a pointer from a table of attribute entries, compares a position value against the first word of that entry, and if within range copies four consecutive words (offsets 2 through 8) from the entry into four global variables.
- `initialize_four_sprite_entries`: Calls a sprite initialization subroutine four times with different position coordinates loaded into d0, d1, and d2, storing the value 4096 to a global word before each call and setting d5 to 4026 and clearing d4 before every invocation.
- `set_display_param_and_call_twice`: Sets a global word to 4096, loads two different values into d1 while keeping d0 and d2 constant, clears d4, loads -54 into d5, and calls another routine; then repeats the same sequence with a different value in d1 before returning.
- `initialize_sprite_structure_fields`: Loops three times filling a structure in a6 with position data from registers d0, d1, and d2, sets fixed word values at offsets 64 through 102 including dimensions of 32 by 152, reads a global into offset 88, calls another routine to compute coordinates, adds offsets of 8008 and 40 to the results, and decrements the loop counter.
- `wait_for_fire_button_release`: Calls multiple subroutines in sequence, then enters a loop that reads the CIAA_PRA register and continues calling two subroutines repeatedly while bit 7 of that register is set.
- `copy_word_data_between_memory_blocks`: Computes source and destination addresses from input parameters scaled by 40 and 28 bytes respectively, then uses nested loops controlled by counters in d3 and d2 to copy words from the source block into the destination block, advancing both pointers by row strides of 40 and 160 bytes between rows.
- `advance_frame_table_index`: Tests a global index for zero and sets another global to one if non-zero, then uses the index to look up a word in a table.
- `handle_joystick_text_selection`: Initializes a five-character buffer starting with letter A followed by four periods, then enters a loop reading a joystick code from a global byte and the CIAA_PRA fire button.
- `copy_four_bytes_strided`: Copies 4 bytes from a fixed source buffer to a destination address computed by adding a byte-scaled offset (multiplied by 5) to a base pointer, using a loop of four post-increment byte moves controlled by a dbra counter.
- `advance_single_table_entry`: Checks a global counter for zero and returns if so; otherwise reads a word from a table indexed by that counter, compares it to negative 60, and either adds the value to a global accumulator and increments the counter or sets a different global flag to 1.
- `check_proximity_and_spawn_object`: Returns immediately if two global flags are nonzero; otherwise loops five times over parallel tables computing absolute differences between position values, and when both horizontal and vertical distances are within thresholds and a validity flag is set and a status table entry is zero, it calls a routine, sets a flag to 1, clears a global word, and updates loop pointers from the returned registers.
- `process_collision_and_update_table`: Returns if a global counter is zero; otherwise loops five times checking absolute distance thresholds between position pairs from parallel tables.
- `initialize_position_on_button`: Tests bit 7 of CIAA_PRA and returns if set; otherwise checks two global flags for zero and, when both are zero, copies two coordinate globals into position variables with offsets of 8 and 18 added, then sets several state globals to specific constants including a direction value that depends on another flag.
- `frag_lea_moveq_tst_beq_subi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d0, then tests the memory at a0, then branches if the last result was zero, then subtracts 1 from the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `update_timer_and_bounds_check`: Tests a global active flag for zero and returns if clear; otherwise adds a velocity word to a position word, checks whether the result falls outside the range 7 to 304, decrements a countdown timer, and clears the active flag when the timer reaches zero.
- `check_inactive_object_proximity`: Returns immediately if a global flag is nonzero; otherwise loops seven times over parallel tables checking whether an active flag is zero and computing absolute distances between two position pairs.
- `lookup_and_store_table_value`: Saves all registers, then uses an index in d1 to look up a pointer from a table at offset 50312 and reads a word from the pointed-to structure using a counter stored at offset 502d2; if that word equals -1 the counter is reset to zero.
- `update_object_counters_from_table`: Loops 31 times over a type table checking for the value 1; when found it verifies a state word is zero, calls two subroutines, then adds values from two source tables into corresponding destination tables and decrements the state counter.
- `load_next_record_from_table`: Uses an index in d1 to look up a pointer from a table at offset a fixed address via a base address table, reads a word at a sub-index; if that word is -1 it resets the sub-index to zero and loops back, otherwise it copies four words from offsets 0, 2, 4, and 6 of the record into separate global arrays and adds 8 to the sub-index.
- `frag_move_rts_5`: Short code fragment that copies 128 to the memory at an offset from a6, then returns.
- `frag_move_lea_rts`: Short code fragment that copies 128 to the memory at an offset from a6, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a6, then copies 32896 to the memory at an offset from a6, then returns.
- `decompose_value_into_byte_array`: Clears a byte array at a global address, then iterates over three entries in a word table, repeatedly subtracting each threshold from a remainder value in d6 and incrementing the corresponding byte until the threshold exceeds it; finally stores the leftover remainder as the last byte.
- `process_eight_table_entries`: Loops over 8 entries (byte offsets 0 to 14 stepping by 2), checking a flag for each; when set, it reads an index from one table, resolves a pointer through two levels of indirection, looks up a word using another sub-index, resets the sub-index if the value is -1 or increments it otherwise, and stores the result into an output array.
- `advance_table_entry_skip_sentinel`: Compares two global indices; if they differ it clears a sub-index to zero and copies the second index into the first, then resolves a pointer from a table using the index scaled by 4 and reads a word at offset equal to the sub-index doubled.
- `clear_and_update_tables`: Clears multiple memory regions and updates data in tables based on comparisons with a global variable, then returns.
- `process_scroll_table_entries`: Checks that two global flags are zero or one, sets a state flag to 1, then iterates over entries in a table of longword pointers indexed by a global counter.
- `clamp_global_variable`: Clamps a global word variable between minimum value 4 and maximum value 295.
- `process_joystick_input_and_scroll`: Returns if a global flag is nonzero or another condition word is set; otherwise reads a joystick code masked to the lower 4 bits and dispatches on values 14, 10, and 6 to set state variables and flags.
- `compute_and_store_coordinates`: Calls another routine, then reads a global word variable, shifts it right by 3 bits, and stores the result at one memory location.
- `check_and_update_scroll_flag`: Checks that two global state variables are zero, then calls a helper routine and computes an address by multiplying a global word by 40 and adding another global, indexing into a structure via a base pointer.
- `adjust_game_counters`: Stores a default value of 5 into a global word, then compares another global word to 1 and conditionally sets the first to 4 and calls a processing routine.
- `validate_coordinates_and_clear`: Saves registers, calls a helper routine, then computes an address by multiplying a global word at offset 70 by 40 and adding a global word at offset 68 to a base pointer from offset 28.
- `adjust_animation_values`: Checks a global flag at address a fixed address and returns if nonzero, then tests another global state variable: when it is nonzero and not equal to 69, it increments a counter up to 100 and calls a forward-update routine; when the state variable is not zero and not 69, it decrements the same counter down from 150 by calling a reverse-update routine.
- `format_and_display_values`: Reads several global words, shifts or masks them, and calls a formatting routine six times to store results into consecutive buffer locations.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 15998 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `conditionally_clear_global_byte_bits`: Initializes a global byte to 255, reads a 16-bit value from offset 12 of the structure in a6, then conditionally clears bits 3, 2, 1, and 0 of the global byte based on tests of that value and its Gray-code variant (value XOR value shifted right by one).
- `copy_animation_frame_data`: Reads a byte from the stream pointed to by a5, masks it with 127, uses it as an index into a word-offset table at a global address, and adds the resulting offset to a base address of 33792.
- `advance_forward_animation_counters`: Checks whether a global state variable equals 69 and returns early if so.
- `copy_two_batches_via_subroutine`: Loads a source pointer from a global variable, advances it by 120 bytes, then calls a subroutine ten times to copy four-byte items from a destination table into the source data, advancing both pointers each iteration.
- `copy_data_without_offset`: Loads a source pointer from a global variable and copies 10 four-byte items to a destination table via a subroutine call.
- `frag_lea_move_andi_asl_adda_rts`: Short code fragment that loads the address of a fixed memory address into a3, then copies the memory at a5 (advancing a5) to d5, then masks d5 with 255, then shifts d5 left by 3, then adds d5 to a3, then copies the memory at a3 to the memory at a0, then copies the memory at an offset from a3 to the memory at an offset from a0, then returns.
- `copy_animation_frames_offset`: Loads a source pointer from a global address at offset 20, adds 120 to it, loads a destination pointer from offset 12, then loops 10 times calling a frame-copy routine and advancing the destination by 4 each iteration.
- `advance_reverse_animation_counters`: Checks whether a global state variable is zero and returns early if so.
- `copy_animation_sequences_base`: Loads a source pointer from a global address at offset 20 and a destination pointer from offset 12 without any offset addition, then loops 10 times calling a frame-copy routine and advancing the destination by 4 each iteration.
- `frag_move_asl_add_mulu_rts`: Short code fragment that copies an address to a fixed memory address, then copies a fixed memory address to d0, then shifts d0 left by 4, then adds a fixed memory address to d0, then multiplies d0 by 160 (unsigned), then adds d0 to a fixed memory address, then returns.
- `frag_move_mulu_add_rts`: Short code fragment that copies an address to a fixed memory address, then copies a fixed memory address to d0, then multiplies d0 by 2560 (unsigned), then adds d0 to a fixed memory address, then copies an address to a fixed memory address, then copies a fixed memory address to d0, then multiplies d0 by 80 (unsigned), then adds d0 to a fixed memory address, then returns.
- `toggle_and_copy_coordinates`: Toggles bit 0 of a global word variable, uses it as an index into a table of long pointers (each entry spaced 4 bytes apart), then copies 16-bit halves of the pointed-to data into offsets 2 and 6 of three consecutive 8-byte entries in a destination table, advancing the source by 40 bytes per iteration.
- `frag_or_bra`: Short code fragment that merges d0 into d0, then jumps to another point in the code.
- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 60 to d2, then copies 240 to d0, then calls another routine, then copies 238 to d0, then calls another routine, then loops back while counting down d2, then returns.
- `initialize_graphics_data`: Calls a table-initialization routine, then stores the address of a local data table into offset 128 of the structure in a6.
- `initialize_three_tables_from_chip`: Reads a 32-bit value from chip memory at address an address and stores its upper and lower 16-bit halves into offsets 2 and 6 of three parallel destination tables simultaneously, looping 4 times with the source advancing by 40 bytes and each destination advancing by 8 bytes per iteration.
- `frag_move_rts_2`: Short code fragment that copies 32767 to the memory at an offset from a6 (2 times in a row), then copies 127 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 136 to a fixed memory address, then copies 32767 to the memory at an offset from a6, then copies 49208 to the memory at an offset from a6, then returns.
- `handle_interrupt_request`: Reads the interrupt-enable register and the interrupt-request register from custom chips, masks them together with bits 4 through 6, and writes the result back to clear those pending interrupts.
- `handle_keyboard_input`: Checks CIAA interrupt control register bit 3; if set, toggles CIAA CRA bit 6, delays via a 16-iteration loop, reads the keyboard serial data register, bit-rotates it right by one with complement, stores the result in a global variable, calls another routine, and clears the custom interrupt request for bit 3.
- `frag_andi_cmp_beq_move_lea_clr_rts`: Short code fragment that masks d0 with 127, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then copies a fixed memory address to d2, then loads the address of a fixed memory address into a0, then compares d0 with an indexed entry from a0, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_lea_move_clr_adda_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a fixed memory address into a2, then copies 15 to d0, then copies 0 to the memory at an offset from a1, then clears the memory at a2 (advancing a2), then adds 4 to a1, then loops back while counting down d0, then returns.
- `frag_move_bsr_dbra_rts_2`: Short code fragment that copies 17 to d1, then copies 240 to d0, then calls another routine, then copies 238 to d0, then calls another routine (2 times in a row), then loops back while counting down d1, then returns.
- `decrement_nibble_groups_from_pointer`: Loops 16 times reading a 16-bit word from the address in a4, conditionally subtracting 1, 16, or 256 from the low, middle, and high nibbles respectively based on a count in d1, then OR-combines the three results and stores the combined value at offset 2 of consecutive entries in a destination table, advancing the source pointer by 2 bytes each outer iteration.
- `frag_move_bsr_dbra_rts_3`: Short code fragment that copies 17 to d1, then copies 238 to d0, then calls another routine (2 times in a row), then loops back while counting down d1, then returns.
- `decrement_nibble_groups_from_table`: Loops 16 times reading a 16-bit word from a fixed local table, conditionally subtracting 1, 16, or 256 from the low, middle, and high nibbles based on a count in d1, then OR-combines the results and stores them at offset 2 of consecutive entries in a destination table, advancing both source and destination pointers each iteration.
- `frag_move_bsr_dbra_rts_4`: Short code fragment that copies 15 to d1, then copies 250 to d0, then calls another routine (2 times in a row), then loops back while counting down d1, then returns.
- `decrement_nonzero_nibble_groups`: Saves registers d0-d5 and a0-a2, then loops 16 times over a table reading the word at offset 2 of each entry; if the high nibble is nonzero it subtracts 256, otherwise checks the middle nibble for subtraction of 16, otherwise checks the low nibble for subtraction of 1, storing the modified word back and advancing by 4 bytes per iteration before restoring registers.
- `frag_move_jsr_nop_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then pauses for one no-operation step (4 times in a row), then copies the top of the stack to d1, then returns.
- `process_sprite_coordinates_from_tables`: Loops backward from index 30 down to 0 in steps of 2, reading words from three parallel tables at each index.
- `load_sprite_coordinates`: Calculates sprite position coordinates using global variables and table lookups, stores the results in a structure pointed to by a6 (including color and dimension fields at offsets 96 through 102), and calls another routine four times with progressively offset values.
- `update_sprite_data`: Computes sprite coordinates and attributes based on global variables, then stores the results into a structure pointed to by a6.
- `compute_parallax_scroll_offset`: Computes a horizontal scroll offset by reading a global position, subtracting 183, and if the result is at most 31, negating it, scaling by 64, adding 3, and storing the value in a global variable; then adjusts the global position downward by 40.
- `wait_while_bit6_set`: Loops while bit 6 of the byte at offset 2 of the structure in a6 is set, and otherwise returns.
- `init_sprite_render_blocks`: Reads a global variable to compute color values and a base position from a lookup table indexed by a parity flag toggled against another global, then stores rendering parameters (position offsets at 72 and 84, dimensions at 96-102, color fields at 64-70, and a control value at 88) into the structure in a6.
- `process_sprite_data_from_tables`: Loops backward from index 14 down to 0 in steps of 2, reading words from three parallel tables at each index.
- `compute_sprite_position`: Computes a pixel position from two global coordinate values (one shifted right by 3, one multiplied by 160) combined with a base address from a lookup table indexed by a toggled flag, then stores the resulting x and y coordinates into multiple offsets of a structure pointed to by a6, along with fixed tile or color constants.
- `update_sprite_data_repeatedly`: Stores position and size data into a structure pointed to by a6 across offsets 64 to 102, then calls another routine four times in sequence, each time updating the stored coordinates with an offset of 8008 horizontally and 40 vertically from the previous call's result.
- `compute_scroll_offset_and_render`: Reads a global word, subtracts 199, and if the result is at most 15 it negates it, adds 16, multiplies by 64, adds 1, stores the result to a global variable, then decrements the original global by 40.
- `compute_reverse_scroll_and_render`: Reads a global word, subtracts it from 40, and if the result is at most 15 it negates it, adds 16, stores that value to another global, multiplies by 64 plus 1 into a scroll variable, then computes an inverse offset as (16 minus stored value) times 40.
- `initialize_object_state_fields`: Calls another routine, then reads a word from a fixed address, inverts bit 0, shifts left by 2, and uses the result as an index into a table to load a long value into offset 84 of the structure in a6.
- `fill_chip_memory_block`: Loads a value into d7 by adding a constant to its current contents, then writes that long value repeatedly from address a fixed address for 400 iterations of 16 longs each (6400 bytes total), using dbra on a counter initialized to 399.
- `process_command_byte_stream`: Looks up a pointer from a table indexed by d0, reads the first byte and checks for marker values: if it is 255 it branches away, if it is 254 it reads additional bytes to compute a destination address in chip memory at a fixed address using row and column offsets with multiplication by 160, then reads a source index byte masked to 6 bits.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_cmp_bcs_subi_adda_bra`: Short code fragment that loads the address of a fixed memory address into a2, then compares d0 with 20, then branches if the carry flag is set, then subtracts 20 from d0, then adds 640 to a2, then jumps to another point in the code.
- `copy_interleaved_bitmap_columns`: Advances a2 by twice d0, then copies 17 bytes from source at a2 using stride 40 into destination at a1 using stride 160, covering offsets 0 through 600.
- `frag_lea_cmp_bcs_subi_adda_bra_2`: Short code fragment that loads the address of a fixed memory address into a2, then compares d0 with 20, then branches if the carry flag is set, then subtracts 20 from d0, then adds 320 to a2, then jumps to another point in the code.
- `copy_bitmap_to_dual_planes`: Advances a2 by twice d0, copies 8 bytes from source at stride 40 into destination at stride 160 for offsets 0 through 280.
- `process_sprite_command_sequence`: Looks up a pointer from a table indexed by d0, reads bytes in a loop: if the byte is 255 it exits, if 254 it reads position and source-index bytes to compute a destination address in chip memory at a fixed address using row multiplied by 8 then by 160 plus a column offset.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 7999 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then copies 7999 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_move_lsr_lea_andi_rts`: Short code fragment that copies d0 to d1, then shifts d0 right by 4, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to the memory at a0 (advancing a0), then masks d1 with 15, then copies an indexed entry from a1 to the memory at a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then copies an address to a fixed memory address, then returns, then copies an address to a fixed memory address, then returns.
- `frag_jsr_move_rts`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_movea_jsr_rts`: Short code fragment that copies a fixed memory address to a0, then calls the routine whose address is in a0, then returns.
- `frag_jsr_move_rts_2`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_move_lea_bsr_dbra_rts`: Short code fragment that copies 11 to d1, then loads the address of a fixed memory address into a0, then calls another routine, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then loops back while counting down d1, then returns.
- `update_color_register_bits`: Clears specific bits in two byte locations relative to a0 using bit positions from d7, sets bits in memory pointed to by a5 and a2, then enters a loop that calls another routine and writes the result to the COLOR01 hardware register, repeating while the returned value is nonzero.
- `frag_move_lea_bsr_dbra_rts_2`: Short code fragment that copies 16 to d1, then loads the address of a fixed memory address into a0, then calls another routine, then copies the memory at a0 (advancing a0) to d3, then copies d3 to a fixed memory address, then loops back while counting down d1, then returns.
- `frag_move_andi_cmp_blt_bgt_rts`: Short code fragment that copies a fixed memory address to d2, then masks d2 with 255, then compares d2 with 50, then branches if the comparison was less, then copies a fixed memory address to d2, then masks d2 with 255, then compares d2 with 40, then branches if the comparison was greater, then returns.
- `frag_movem_clr_move_bsr_rts`: Short code fragment that saves registers on the stack, then clears a fixed memory address, then copies 100 to d0, then calls another routine, then copies 96 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels_and_mix`: Increments a global frame counter; when it reaches five, resets it and triggers DMA audio playback for four channels by writing period lengths from stored values into AUD0LCH through AUD3LCH with length one each, then advances a sample pointer wrapping at 1024 and cycling through a pattern table.
- `decode_input_packet`: Reads a command byte and a data byte from a packed input packet, then updates stored axis values with clamping so they stay within fixed limits.
- `decode_input_packet_2`: Reads a packed input packet from a buffer, decoding the axis bytes and applying them to stored values while advancing a running total when the packet carries a delta.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `validate_signature_and_dispatch`: Clears a longword at a fixed location, stores the constant value an address into it as a signature, then checks whether that longword still matches.
- `advance_blitter_cell_copy`: Divides a position value by eleven to derive a cell index and offset, then loops copying runs of cells via blitter calls, advancing the source pointer and decrementing the remaining count until it is exhausted.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_object_rendering_loop`: Loops up to eleven times over objects indexed by a counter in the stack frame, selecting each object's data block by multiplying the index by 1088 and adding it to a base pointer.
- `frag_move_sub_mulu_rts_2`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte_2`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern_2`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state_2`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms_2`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr_2`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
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
- `initialize_position_from_globals`: Checks two global words for zero; if both are zero it copies two values from fixed addresses adding offsets of 8 and 18 respectively, sets an active flag to one, stores constants 16 and negative 6 into subsequent globals, and conditionally overwrites the last constant with 6 based on a comparison against another global.

### Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 689152-690688 (code never loaded by a reference run)

- `store_word_to_four_tables`: Stores the word in d5 and three words read from offsets within the structure pointed to by a3 into four separate fixed-address tables indexed by d1, then increments the value at the last table entry by 8 before returning.

### Edd the Duck! (1990)(Impulze)[cr Angels - Defjam].adf bytes 691200-691712 (code never loaded by a reference run)

- `frag_cmpi_blt_move_rts`: Short code fragment that compares a fixed memory address with 293, then branches if the comparison was less, then copies 294 to a fixed memory address, then returns.
- `frag_cmpi_bgt_move_rts`: Short code fragment that compares a fixed memory address with 3, then branches if the comparison was greater, then copies 3 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_control_data`: Reads an index from a global word, uses it to select pointers from two jump tables, then loops nineteen times reading words from both source arrays, shifting each left by 3 bits and masking with different bit patterns before writing the results into two output tables.
