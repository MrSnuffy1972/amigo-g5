# Game 5781 (Out Run (1988)(U.S. Gold)[cr Defjam - CCS]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05781). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (911184 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 114 of 114 named (0 author symbols), 114 of 114 described (44 by rule, 41 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 926 of 926 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2573 of 2573 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1916 |
| code | 14572 |
| data | 893672 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf:bootblock | 1 | 15 | 1 |
| logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf boot-block load | 1 | 123 | 5 |
| logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf boot-block load | 1 | 227 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1896 | 78 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 304 | 10 |

## Cases handled

- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: custom-format (non-DOS) disk, 1756 non-empty blocks: matched against track-loaded segments
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: the boot block reads 1024 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 471 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 196 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 immediate, 1 immediate+address
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: 2 logged loads cover 2048 bytes of the image
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: 15 track-loaded blocks found in recovered runtime segments and classified through them
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 6-119 (bytes 3072-61440) outside the filesystem hold data, not code (opcode density 0.028, entropy 5.69)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.18)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 143-155 (bytes 73216-79872) outside the filesystem hold data, not code (opcode density 0.017, entropy 4.36)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 157-376 (bytes 80384-193024) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.74)
- Out Run (1988)(U.S. Gold)[cr Defjam - CCS]/Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf: blocks 379-1681 (bytes 194048-861184) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.89)
- 2 packed track region(s), 38912 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf:bootblock

- `load_chip_via_disk_then_jump`: Sets up an Exec disk I/O request with command 2, loads one track of 1024 longwords from a sector at chip memory address a fixed address (length 2048 bytes), then calls the loaded code at that address.

### logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf boot-block load

- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `frag_move_addi_rts`: Short code fragment that copies d0 to the memory at a2 (advancing a2), then copies an address to the memory at a2 (advancing a2), then copies d1 to the memory at a2 (advancing a2), then adds 256 to d0, then returns.
- `initialize_display_and_sprites`: Calls a helper to build a command list, then allocates chip memory via three library calls and stores the resulting pointers into linked structures.
- `frag_andi_movea_moveq_rts`: Short code fragment that masks the memory at an offset from a7 with 20142, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then returns.
- `call_library_pair_twice`: Calls two library functions at fixed offsets from a base, alternating between them twice.

### logged disk load from Out Run (1988)(U.S. Gold)[cr Defjam - CCS].adf boot-block load

- `frag_lea_move_trap`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 0.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a location in the code into a0, then copies 242 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `load_boot_code_and_jump`: Calls a delay routine twice, loads a pointer to an embedded data block and reads one sector from disk into it with retry parameters of 1 track and 1 attempt, then repeats the read for 39 tracks and 3 attempts into chip RAM at address 1024.
- `initialize_interrupt_and_blitter_vectors`: Populates a table of six function pointers with two specific routine addresses and configures the custom chip interrupt enable and DMA control registers.
- `load_colors_and_bitmaps`: Reads 16 color entries from the data in a0, doubles each value, and writes them to the custom chip color registers starting at offset 0.
- `set_bpl_concurrent_mode`: Tests bit 5 of the custom chip interrupt request register; if set, it saves d0 on the stack, writes consecutive display pointers at 77f00 with increments of 8000 decimal into the four BPLxPTH registers to configure concurrent mode, restores d0, and sets bit 5 in the interrupt request register to trigger a re-trigger.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `read_disk_with_retry_loop`: Calls a disk initialization routine followed by a delay routine, then enters a retry loop that calls a track-read routine up to a count in d2.
- `frag_andi_bset_bra`: Short code fragment that masks a fixed memory address with 252, then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_bsr_subq_dbra_rts`: Short code fragment that sets bit 2 of a fixed memory address, then calls another routine (2 times in a row), then subtracts 1 from d7, then calls another routine, then loops back while counting down d7, then returns.
- `read_disk_track_data`: Saves registers, disables interrupts via the interrupt request register, sets up DMA and disk registers pointing at address 58000, then polls the interrupt request register for bit 1.
- `interleave_bits_into_output_buffer`: Masks d0 with 25, shifts left by one, then masks with alternating bit patterns (a fixed address and a fixed address) to interleave bits, storing the result through a pointer in a0.
- `frag_bclr_ori_nop_andi_bra`: Short code fragment that clears bit 7 of a fixed memory address, then merges 120 into a fixed memory address, then pauses for one no-operation step (2 times in a row), then masks a fixed memory address with 119, then jumps to another point in the code.
- `frag_ori_nop_andi_bsr`: Short code fragment that merges 248 into a fixed memory address, then pauses for one no-operation step (2 times in a row), then masks a fixed memory address with 247, then calls another routine.
- `frag_move_dbra_rts`: Short code fragment that copies d7 to the stack, then copies 4000 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_bsr_bra`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bset_bclr_bra`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies 127 to a fixed memory address, then copies an address to a fixed memory address, then copies 16384 to a fixed memory address, then copies 17545 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 46336 to a fixed memory address, then returns.

### runtime segment an address (play-lgpwide.tmp)

- `sub_0000`: undescribed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `sub_000A`: undescribed.

### runtime segment an address (play-lgpwide.tmp)

- `sub_000E`: undescribed.

### runtime segment an address

- `sub_0002`: undescribed.

### runtime segment an address (play-lgpwide.tmp)

- `sub_0000`: undescribed.
- `sub_0008`: undescribed.
- `sub_00E6`: undescribed.
- `sub_0140`: undescribed.
- `sub_01C8`: undescribed.
- `sub_01FC`: undescribed.
- `sub_02D2`: undescribed.
- `sub_0306`: undescribed.
- `sub_05DC`: undescribed.
- `sub_0656`: undescribed.
- `sub_07A2`: undescribed.
- `sub_08C2`: undescribed.
- `sub_0A2E`: undescribed.
- `sub_0A42`: undescribed.
- `sub_0B02`: undescribed.
- `sub_0B70`: undescribed.
- `sub_0B8C`: undescribed.
- `sub_0CAC`: undescribed.
- `sub_0CAE`: undescribed.
- `sub_104C`: undescribed.
- `sub_13FA`: undescribed.
- `sub_1434`: undescribed.
- `sub_1462`: undescribed.
- `sub_14CE`: undescribed.
- `sub_14F6`: undescribed.
- `sub_157C`: undescribed.
- `sub_15C0`: undescribed.
- `sub_1854`: undescribed.
- `sub_198E`: undescribed.
- `sub_19A2`: undescribed.
- `sub_19C4`: undescribed.
- `sub_1A08`: undescribed.
- `sub_1A4E`: undescribed.
- `sub_1A78`: undescribed.
- `sub_1B16`: undescribed.
- `sub_1B38`: undescribed.
- `sub_1B9C`: undescribed.
- `sub_1D04`: undescribed.
- `sub_1DCC`: undescribed.
- `sub_1F0E`: undescribed.
- `sub_1F3A`: undescribed.
- `sub_20AA`: undescribed.
- `sub_20D8`: undescribed.
- `sub_20FA`: undescribed.
- `sub_2104`: undescribed.
- `sub_210A`: undescribed.
- `sub_2110`: undescribed.
- `sub_2126`: undescribed.
- `sub_213C`: undescribed.
- `sub_2142`: undescribed.
- `sub_214C`: undescribed.
- `sub_2150`: undescribed.
- `sub_2160`: undescribed.
- `sub_219C`: undescribed.
- `sub_21E0`: undescribed.
- `sub_2250`: undescribed.
- `sub_226C`: undescribed.
- `sub_22B8`: undescribed.
- `sub_231E`: undescribed.
- `sub_34BA`: undescribed.
- `sub_34D6`: undescribed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `sub_0002`: undescribed.
- `sub_001E`: undescribed.
- `sub_00FC`: undescribed.
- `sub_012E`: undescribed.
- `sub_014A`: undescribed.
- `sub_01B6`: undescribed.
- `sub_02DC`: undescribed.
- `sub_0452`: undescribed.
- `sub_0522`: undescribed.
- `sub_0538`: undescribed.
