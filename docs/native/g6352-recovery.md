# Game 6352 (my funny maze (1989)(softouch)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06352). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901984 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 11 raw-word lines |
| Functions named and described | pass, 25 of 25 named (0 author symbols), 25 of 25 described (9 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 176 of 176 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 277 of 283 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 1710 |
| data | 890544 |
| padding | 2 |
| unused | 9728 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| My Funny Maze (1989)(Softouch).adf:bootblock | 1 | 25 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 128 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| logged disk load from My Funny Maze (1989)(Softouch).adf | 1 | 82 | 13 |

## Cases handled

- my funny maze (1989)(softouch)/My Funny Maze (1989)(Softouch).adf: custom-format (non-DOS) disk, 1739 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 99 of the 738 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op C00E) A7=an address (A7)=an address, slid to exec.library -an address): 556 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- prefix run f150 ignored: it logged 120655 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120655 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 99 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- my funny maze (1989)(softouch)/My Funny Maze (1989)(Softouch).adf: 56 executed PCs whose RAM was overwritten before any snapshot match its bytes 6144-6544: recovered as a unit run at an address
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- my funny maze (1989)(softouch)/My Funny Maze (1989)(Softouch).adf: 1 logged loads cover 400 bytes of the image
- my funny maze (1989)(softouch)/My Funny Maze (1989)(Softouch).adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- my funny maze (1989)(softouch)/My Funny Maze (1989)(Softouch).adf: blocks 2-10 (bytes 1024-5632) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.09)
- my funny maze (1989)(softouch)/My Funny Maze (1989)(Softouch).adf: blocks 13-14 (bytes 6656-7680) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.66)
- my funny maze (1989)(softouch)/My Funny Maze (1989)(Softouch).adf: blocks 22-141 (bytes 11264-72704) outside the filesystem hold data, not code (opcode density 0.021, entropy 6.32)
- my funny maze (1989)(softouch)/My Funny Maze (1989)(Softouch).adf: blocks 153-635 (bytes 78336-325632) outside the filesystem hold data, not code (opcode density 0.007, entropy 3.99)
- my funny maze (1989)(softouch)/My Funny Maze (1989)(Softouch).adf: blocks 637-1759 (bytes 326144-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.29)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### My Funny Maze (1989)(Softouch).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `frag_move_jsr_clr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 5632 to the memory at an offset from a1 (2 times in a row), then calls another routine, then copies 9 to the memory at an offset from a1, then clears the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `install_interrupt_handler_and_jump`: Saves the current interrupt enable state to a global variable, disables interrupts, installs a new handler address into the vector table, re-enables interrupts with bit 15 set, clears a longword at address zero, calls two subroutines with setup values, then jumps to an absolute address 8192.
- `initialize_and_process_tiles`: Enables interrupts via INTENA, stores input parameters into global variables, then processes tile data through conditional loops that compare a counter against a threshold, calling helper routines for each step and advancing a pointer by 5632 bytes per iteration until the counter reaches zero.
- `unpack_bitwise_tile_data`: Scans memory for a marker word, then unpacks 127 longwords of interleaved bit-plane data from two source buffers into a destination computed from the marker's payload.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `configure_disk_drive_hardware`: Writes a disk track address to DSKPTH, sets DMA audio and disk parameters via DMACON, DSKLEN, and DSKSYNC registers, then polls INTENAR for bit 1 up to 98304 times before clearing the interrupt and writing a final value to another hardware register.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_zero_words`: Contains eighteen consecutive no-op instructions that modify nothing; this range is a data table of zero-valued words referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_bclr`: Short code fragment that merges 160 into d6, then merges 0 into d0 (3 times in a row), then does the same 3 steps again, then merges 0 into d0, then clears bit d5 of the memory at a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_zero_words_extended`: Contains twenty-one consecutive no-op instructions identical in nature to the previous table; these are zero-valued data words decoded as code, performing no operations and calling nothing.

### logged disk load from My Funny Maze (1989)(Softouch).adf

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_ori_andi_nop_rts`: Short code fragment that merges 120 into a fixed memory address, then masks a fixed memory address with 127, then pauses for one no-operation step (2 times in a row), then masks a fixed memory address with 247, then returns.
- `frag_ori_nop_andi_rts`: Short code fragment that merges 120 into a fixed memory address, then merges 128 into a fixed memory address, then pauses for one no-operation step (2 times in a row), then masks a fixed memory address with 247, then returns.
- `frag_ori_andi_rts`: Short code fragment that merges 120 into a fixed memory address, then masks a fixed memory address with 127, then masks a fixed memory address with 247, then returns.
- `toggle_ciab_prb_bits_in_loop`: Decrements a counter in d0 and for each iteration clears bits 1 and 0 then sets bit 0 of the CIAB port B register at address a fixed address, calls a short delay routine after each toggle, and loops via dbra until the counter reaches zero.
- `frag_bclr_bset_bsr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_bclr_bsr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_btst_beq_bclr_bsr_bra_rts`: Short code fragment that sets bit 1 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code, then returns.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 4000 to d2, then pauses for one no-operation step, then loops back while counting down d2, then returns.
- `frag_move_bclr_or_rts`: Short code fragment that copies a fixed memory address to d1, then clears bit 2 of d1, then merges d0 into d1, then copies d1 to a fixed memory address, then returns.
- `frag_move_asl_andi_or_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then shifts d0 left by 1, then masks d0 with an address, then masks d1 with an address, then merges d0 into d1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `setup_dma_descriptors_and_cop`: Writes two 16-bit halves of a pointer into a table at offsets 0 and 4 for two entries spaced 8 bytes apart, then sets COP1LCH to a code address, triggers COPJMP1 with 65535, and writes 33184 to DMACON to enable DMA channels.
- `frag_move_rte`: Short code fragment that copies 112 to a fixed memory address, then returns from the exception.
