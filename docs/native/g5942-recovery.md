# Game 5942 (powermonger (1990)(electronic arts)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05942). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 1 of 1 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 11 of 11 named (0 author symbols), 11 of 11 described (3 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 12 of 12 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 231 of 231 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 984 |
| data | 845860 |
| padding | 4 |
| unused | 54272 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| PowerMonger (1990)(Electronic Arts).adf:bootblock | 1 | 231 | 11 |

## Cases handled

- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: custom-format (non-DOS) disk, 1652 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 106 of the 201 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 121199 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121199 PCs the canonical run never executed (not a prefix of it)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.30)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 22-55 (bytes 11264-28672) outside the filesystem hold data, not code (opcode density 0.047, entropy 5.21)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 57-79 (bytes 29184-40960) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.43)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 81-88 (bytes 41472-45568) outside the filesystem hold data, not code (opcode density 0.006, entropy 3.16)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 91-100 (bytes 46592-51712) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.04)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 103-111 (bytes 52736-57344) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.08)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 121-820 (bytes 61952-420352) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.11)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 825-954 (bytes 422400-488960) hold 1 packed streams (BK: ByteKiller) found by scanning, 98% of the bytes
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 957-972 (bytes 489984-498176) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.17)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 1012-1019 (bytes 518144-522240) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.03)
- powermonger (1990)(electronic arts)/PowerMonger (1990)(Electronic Arts).adf: blocks 1023-1040 (bytes 523776-532992) outside the filesystem hold data, not code (opcode density 0.008, entropy 7.06)
- 9 packed track region(s), 355840 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### PowerMonger (1990)(Electronic Arts).adf:bootblock

- `initialize_and_clear_chip_memory`: Disables interrupts by writing 32767 to both INTENA and DMACON, sets both CIA interrupt control registers to 127, then copies 256 longwords from a source table pointed to by a0 into chip memory at address 1024 using a loop with d0 as counter.
- `load_and_execute_program_blocks`: Raises the interrupt priority to level 2 via the status register, sets the stack pointer to a fixed address, then repeatedly loads data blocks from embedded addresses into memory at a fixed address and 4096 using a search-and-copy routine.
- `search_table_then_copy_blocks`: Disables interrupts by writing 32767 to INTENA, clears the background colour register, sets a global flag to 1, then calls several setup routines including floppy read and sector decode.
- `start_floppy_track_read`: Configures the floppy controller by writing ADKCON, DSKSYNC with value 17545, DMACON, and INTREQ to clear pending interrupts, then sets DSKPTH to the DMA buffer address at a fixed address.
- `frag_tst_btst_bne_rts`: Short code fragment that tests a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `decode_mfm_sector_data`: Scans raw disk data at a fixed address for the sync word 17545, then decodes interleaved odd and even MFM bit streams by masking with a fixed address and shifting to reconstruct bytes.
- `frag_move_tst_beq_bra_jsr_rts`: Short code fragment that copies 125 to a fixed memory address, then tests d0, then branches if the last result was zero, then copies 113 to a fixed memory address, then jumps to another point in the code, then copies 117 to a fixed memory address, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_rts`: Short code fragment that copies 253 to a fixed memory address, then copies 231 to a fixed memory address, then returns.
- `wait_clear_drive_status_bits`: While bit 4 of the first CIA parallel register A is set, repeatedly writes a fixed pattern to the second CIA port B data register by setting bit 1, clearing bit 0, then setting bit 0, and calls a timer configuration routine each iteration.
- `seek_drive_head_to_position`: Compares the even-masked target track in d0 with the current track stored in a global variable, stepping by two toward the target in a loop.
- `configure_cia_b_timer`: Reads CIAB control register B, preserves bits 6 and 7 while setting bit 3, then writes it back.
