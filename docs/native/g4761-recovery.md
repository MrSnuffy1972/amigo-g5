# Game 4761 (Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04761). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (5408336 top-level bytes in 21 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 20 of 20 named (0 author symbols), 20 of 20 described (8 by rule, 12 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 343 of 343 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 420 of 420 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 41784 |
| code | 1688 |
| data | 5306456 |
| padding | 1064 |
| unused | 57344 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf:bootblock | 1 | 7 | 1 |
| logged disk load from Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf boot-block load | 1 | 81 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 138 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 89 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 72 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |

## Cases handled

- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: custom-format (non-DOS) disk, 1735 non-empty blocks: matched against track-loaded segments
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 2 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: custom-format (non-DOS) disk, 1750 non-empty blocks: matched against track-loaded segments
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 3 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: custom-format (non-DOS) disk, 1702 non-empty blocks: matched against track-loaded segments
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 4 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 5 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: custom-format (non-DOS) disk, 1746 non-empty blocks: matched against track-loaded segments
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 6 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 199 of the 920 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 4ED0) A7=an address (A7)=an address, slid to exec.library -an address): 556 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: the boot block reads 56320 bytes from disk offset 844800 to an address (found statically); recovered as a unit
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 120573 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120573 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-rs-m1500): 115 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 76 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 53 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: runtime segment an address (play-rs-m1500) +2A6, runtime segment an address (play-rs-m1500) +29A, runtime segment an address (play-rs-m1500) +2B0, runtime segment an address (play-rs-m1500) +28A
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: runtime segment an address (play-rs-m1500) +2A6, runtime segment an address (play-rs-m1500) +29A, runtime segment an address (play-rs-m1500) +2B0, runtime segment an address (play-rs-m1500) +28A
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 call target, 1 jump target
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: 1 logged loads cover 56320 bytes of the image
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.012, entropy 0.87)
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 11-366 (bytes 5632-187904) hold 1 packed streams (BK: ByteKiller) found by scanning, 99% of the bytes
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 374-1065 (bytes 191488-545792) hold 1 packed streams (BK: ByteKiller) found by scanning, 99% of the bytes
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 1067-1522 (bytes 546304-779776) hold 1 packed streams (BK: ByteKiller) found by scanning, 99% of the bytes
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 2 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 2-313 (bytes 1024-160768) hold 1 packed streams (BK: ByteKiller) found by scanning, 96% of the bytes
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 3 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.012, entropy 0.73)
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 3 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 11-662 (bytes 5632-339456) hold 1 packed streams (BK: ByteKiller) found by scanning, 99% of the bytes
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 3 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 671-766 (bytes 343552-392704) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.04)
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 3 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 770-1523 (bytes 394240-780288) hold 1 packed streams (BK: ByteKiller) found by scanning, 99% of the bytes
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 3 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 1529-1727 (bytes 782848-884736) hold 1 packed streams (BK: ByteKiller) found by scanning, 99% of the bytes
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 5 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 1166-1504 (bytes 596992-770560) hold 1 packed streams (BK: ByteKiller) found by scanning, 99% of the bytes
- Dragon's Lair (1989)(ReadySoft)[cr TSK - ACC][t +2 TSK - ACC]/Dragon's Lair (1989)(ReadySoft)(Disk 6 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf: blocks 1540-1758 (bytes 788480-900608) hold 1 packed streams (BK: ByteKiller) found by scanning, 99% of the bytes
- 7 packed track region(s), 3199488 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf:bootblock

- `frag_move_movea_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 56320 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine, then jumps to another point in the code.

### logged disk load from Dragon's Lair (1989)(ReadySoft)(Disk 1 of 6)[cr TSK - ACC][t +2 TSK - ACC].adf boot-block load

- `jump_to_decompress_and_draw_pixels`: Jump stub: passes control straight on to decompress_and_draw_pixels.
- `decompress_and_draw_pixels`: Decodes a compressed pixel stream from a source buffer pointed to by a0 into a destination buffer, handling literal bytes, run-length encoded blocks with a count byte and repeat value, and back-reference copy blocks with offset and length.
- `frag_move_dbra_movem_jmp`: Short code fragment that copies 4949 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then copies several registers to or from memory, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_graphics_and_patch_library`: Disables DMA, opens graphics.library, clears chip memory at a fixed address (14080 longs), initializes a 320x200 bitmap and rastport, loads a font, draws four text strings via a helper, then patches the library vectors with custom values before restoring DMACON and calling Permit.
- `wait_for_vertical_blank_redraw`: Polls DMACONR until bit 6 clears, then polls VPOSR until the vertical position reaches line 304, synchronizing to the start of vertical blank.
- `read_mouse_and_fire_button`: Reads the JOY0DAT register, clamps its value to a range of 0 through 63 by zeroing JOYTEST when out of bounds, right-shifts by 4, and stores the result in a global variable.
- `frag_tst_bne_lea_addq_cmpi_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 84, then branches if the last result was not zero, then copies 65 to the memory at an offset from a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_no_operations`: A block of fifteen no-op data words, each decoded as an OR immediate zero to a data register, which leaves every register unchanged and performs no memory access or control flow.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies 16 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `update_display_state_by_mode`: Branches on a global mode variable: when zero it increments a character at offset 17 of a data block wrapping from 'T' back to 'A'; when one it copies three bytes from one of two source tables into a destination buffer depending on whether a flag byte equals 'Y'; when two it returns immediately; otherwise it writes 255 to a global variable.
- `compute_four_byte_color_table`: Masks the low nibble of d0, multiplies it by 15, adds the result to a base value of 129 in d6, then stores four bytes at offsets 0, 8, 16, and 24 of a table starting at a fixed address with values derived from successive additions of 2, 12, and 2 to that base.
- `measure_string_set_blit_params`: Counts the length of a null-terminated string pointed to by a0, then computes a blitter width as 160 minus half the byte count and stores it along with a word from d1 into a chip-memory parameter block at offset 36 and 38.
- `cycle_text_message_display`: Decrements a global countdown variable every call and reloads it with 4 when it reaches zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_move_trap`: Short code fragment that pauses for one no-operation step (2 times in a row), then copies an address to a fixed memory address, then raises software trap 0.
- `check_cia_and_compute_checksum`: After a long run of nops, compares byte 82 against a global flag at absolute address a fixed address; if equal it branches forward past the main body.
- `poll_cia_registers`: Reads hardware registers from a CIA chip, performing multiple register accesses across nineteen instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_dbra_jsr_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 1023 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_blocks_to_chip_ram`: Copies 64 longwords from the source at absolute address a fixed address to the destination at absolute address 256, then copies 2048 longwords from the source at absolute address a fixed address to the destination at absolute address a fixed address using two dbra-driven loops.
