# Game 1390 (lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01390). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3606216 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 13 raw-word lines |
| Functions named and described | pass, 19 of 19 named (0 author symbols), 19 of 19 described (8 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 338 of 340 (99.41%) |
| Recovered without load address (counted in proof 1, flagged) | 304 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 423 of 423 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 1558 |
| data | 3569324 |
| padding | 6 |
| unused | 35328 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| logged disk load from Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf | 1 | 41 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 67 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 124 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 129 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf bytes 78848-79040 beside a logged load (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf bytes 79248-79360 beside a logged load (code never loaded by a reference run, load address unknown) | 1 | 4 | 1 |

## Cases handled

- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: custom-format (non-DOS) disk, 1731 non-empty blocks: matched against track-loaded segments
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: custom-format (non-DOS) disk, 1735 non-empty blocks: matched against track-loaded segments
- lure of the temptress (1992)(virgin)[cr csl](disk 3 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 3 of 4).adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- lure of the temptress (1992)(virgin)[cr csl](disk 4 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 4 of 4).adf: custom-format (non-DOS) disk, 1748 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 160 of the 340 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 121114 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121114 PCs the canonical run never executed (not a prefix of it)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: 13 executed PCs whose RAM was overwritten before any snapshot match its bytes 79040-79248: recovered as a unit run at an address
- 327 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 7 first-run image unit(s) in 1 version group(s); 538 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf bytes 78848-79040 beside a logged load (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 192 bytes decode)
- Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf bytes 79248-79360 beside a logged load (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 10 of 112 bytes decode)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: 3 logged loads cover 208 bytes of the image
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: blocks 10-10 (bytes 5120-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: blocks 12-28 (bytes 6144-14848) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.14)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: blocks 34-34 (bytes 17408-17920) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.40)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: blocks 36-37 (bytes 18432-19456) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.84)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: blocks 40-41 (bytes 20480-21504) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.88)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: blocks 46-153 (bytes 23552-78848) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.21)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: blocks 1327-1523 (bytes 679424-780288) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.27)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: blocks 1525-1733 (bytes 780800-887808) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.45)
- lure of the temptress (1992)(virgin)(de)[cr tkk](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf: blocks 1738-1759 (bytes 889856-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.70)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 10-10 (bytes 5120-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 12-28 (bytes 6144-14848) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.14)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 34-34 (bytes 17408-17920) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.40)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 36-37 (bytes 18432-19456) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.84)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 40-41 (bytes 20480-21504) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.88)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 1327-1523 (bytes 679424-780288) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.27)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 1525-1759 (bytes 780800-901120) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.19)
- lure of the temptress (1992)(virgin)[cr csl](disk 3 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 3 of 4).adf: blocks 8-8 (bytes 4096-4608) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.16)
- lure of the temptress (1992)(virgin)[cr csl](disk 3 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 3 of 4).adf: blocks 10-10 (bytes 5120-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- lure of the temptress (1992)(virgin)[cr csl](disk 3 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 3 of 4).adf: blocks 12-14 (bytes 6144-7680) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.29)
- lure of the temptress (1992)(virgin)[cr csl](disk 4 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 4 of 4).adf: blocks 10-10 (bytes 5120-5632) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.87)
- lure of the temptress (1992)(virgin)[cr csl](disk 4 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 4 of 4).adf: blocks 12-14 (bytes 6144-7680) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.44)
- 2 never-loaded region(s), 304 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 3040768 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### logged disk load from Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf

- `tiny_clr_rts`: Small routine of 2 instructions that clears (a3), then returns.
- `update_animation_frame_counters`: Calls another routine, then if a global flag is zero and a frame counter at offset 4 of a structure is nonzero, decrements a delay counter at offset 6; when the delay reaches zero it resets it to 2, computes an entry address from a pointer table using a row index multiplied by 72, and calls another routine with that address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_lea_move_cmp_beq_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies the memory at a0 to d0, then copies the memory at a0 to d1, then compares d1 with d0, then branches if the last result was zero, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_bsr_dbra`: Short code fragment that tests the memory at a1, then branches if the last result was not zero, then calls another routine, then loops back while counting down d7.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_mouse_port_input`: Reads POTGOR and CIAA_PRA hardware registers, then reads JOY0DAT twice to extract mouse movement deltas by computing differences between successive readings with sign-extension shifts.
- `check_disk_side_bit`: Reads the disk side bit from the Amiga disk hardware register and branches if it is set, otherwise falls through to a secondary path that clears a global flag, calls another routine via branch-to-subroutine and jump-to-routine, then writes sixteen to the interrupt request register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_sprite_entry_and_link`: Takes coordinates in d2-d4 and dimensions in d0-d1, applies offsets of 128 and 64, packs two color or attribute words into memory at a0 with bit-testing and conditional OR operations, then stores the pointer to that entry into a global table at address 3E3A6 indexed by d7 doubled twice (multiplied by 4).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `polls_custom_interrupt_requests`: Loops reading the custom interrupt request register, checking bits 7 through 10 (values 128, 256, 512, and 1024) in sequence; for each pending bit it clears that bit by writing to the interrupt request register, then reads the corresponding enable mask from the interrupt enable register and calls another routine if the matching enable bit is set.
- `store_position_and_clear_flag`: Decrements a counter at offset 14 of the structure in a1, then if the value at offset 36 is non-negative computes a position from offsets 28, 38 and 40 and stores it into the pointer at offset 8, writing a word from offset 6 to offset 154 of the structure in a0.
- `frag_tst_bne_movem_lea_movea_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies a0 to a5, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then does the same 2 steps again (2 more times), then loads the address of a fixed memory address into a4.
- `apply_audio_state_to_hardware`: Updates a state structure via pointer at offset 8 of the context in a4, then if a flag at offset 46 is set, writes DMACON and INTREQ from context fields to the custom chips and sets INTENA based on sign tests of offsets 36 and 38.
- `frag_lea_bsr_2`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then does the same 2 steps again (2 more times), then loads the address of a fixed memory address into a4.
- `frag_tst_beq_move_ori_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then copies the memory at an offset from a4 to d0, then branches if the last result was zero, then merges 0 into d0 (4 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_command_list`: Iterates over four sprite structures, reading command bytes from a linked list; for each non-negative command it programs copper-list DMA via DMACON/INTENA/INTREQ, loads a word from a lookup table into the structure at offset 34, and recursively processes further commands.
- `frag_move_mulu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies the memory at a6 to d1, then multiplies d0 by d1 (unsigned), then copies d0 to the memory at an offset from a4, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_movea_move_addq_dbra_rts`: Short code fragment that loads 2 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `frag_moveq_movea_move_addq_dbra_rts_2`: Short code fragment that loads 1 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.

### Lure of the Temptress (1992)(Virgin)(De)[cr TKK](Disk 1 of 4).adf bytes 79248-79360 beside a logged load (code never loaded by a reference run, load address unknown)

- `copy_memory_block`: Copies a block of memory (16 longwords, from the count loaded into d0) from the address in a0 to the address in a1 one longword at a time, using a dbra loop counter, and returns.
