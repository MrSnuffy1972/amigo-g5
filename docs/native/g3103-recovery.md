# Game 3103 (bones brigade (1989)(genesis software)[t +2 atz]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03103). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (933008 top-level bytes in 28 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 31 of 31 units identical (bytes and relocations), 64 raw-word lines |
| Functions named and described | pass, 160 of 160 named (0 author symbols), 160 of 160 described (51 by rule, 107 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3545 of 3553 (99.77%) |
| Recovered without load address (counted in proof 1, flagged) | 1536 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5137 of 5138 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 12196 |
| code | 49196 |
| data | 317634 |
| padding | 510 |
| unused | 553472 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf:bootblock | 1 | 77 | 3 |
| logged disk load from Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf boot-block load | 1 | 92 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4821 | 126 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 2 |
| Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf bytes 73728-74752 (code never loaded by a reference run) | 1 | 6 | 1 |
| Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf bytes 112640-113152 (code never loaded by a reference run) | 1 | 1 | 0 |

## Cases handled

- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: custom-format (non-DOS) disk, 675 non-empty blocks: matched against track-loaded segments
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: the boot block reads 5632 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 3479 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 19 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-mixed): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 170 unexecuted gap bytes taken from the RAM snapshot; 2 not decodable
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: bytes 73728-74752 look like code no run loaded: recovered position-independently (load address unknown)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: bytes 112640-113152 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (19 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (16 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-rs-mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (28 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address (play-rs-mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (22 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-rs-mixed)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (23 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-rs-mixed) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-rs-mixed) and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address (play-rs-mixed) and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (19 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (26 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (27 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-k3r1s1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-k3r1s1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 call target
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: 3 logged loads cover 7168 bytes of the image
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: 55 track-loaded blocks found in recovered runtime segments and classified through them
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 150-152 (bytes 76800-78336) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.36)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 276-281 (bytes 141312-144384) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.13)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 322-327 (bytes 164864-167936) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.11)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 335-343 (bytes 171520-176128) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.69)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 366-371 (bytes 187392-190464) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.51)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 375-420 (bytes 192000-215552) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.68)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 477-508 (bytes 244224-260608) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.95)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 668-680 (bytes 342016-348672) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.92)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 682-787 (bytes 349184-403456) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.39)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 789-916 (bytes 403968-469504) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.16)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 924-938 (bytes 473088-480768) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.78)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 940-970 (bytes 481280-497152) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.34)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 1100-1187 (bytes 563200-608256) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.97)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 1398-1398 (bytes 715776-716288) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.69)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 1429-1429 (bytes 731648-732160) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.93)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 1436-1436 (bytes 735232-735744) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.23)
- bones brigade (1989)(genesis software)[t +2 atz]/Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf: blocks 1447-1447 (bytes 740864-741376) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.95)
- 4 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts
- 2 never-loaded region(s), 1536 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 58880 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf:bootblock

- `frag_bra_lea_move_dbra_jmp`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a2, then copies 358 to d0, then copies the memory at a2 (advancing a2) to the memory at a3 (advancing a3), then loops back while counting down d0, then jumps to another point in the code.
- `initialize_video_registers_2`: Writes zero values to multiple video hardware registers including display control and color settings, then calls a library routine to configure video modes.
- `initialize_video_registers`: Writes zero values to multiple video hardware registers including display control and color settings, then calls a library routine to configure display modes and sets up various register values for different display states.

### logged disk load from Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_game_state_machine`: Checks a global state flag; if zero it runs a sequence of initialization subroutines, waits for the vertical beam position to exceed raster line 244 by polling the beam position register, toggles a periodic flag every ten frames, and calls several update routines.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `run_countdown_and_level_intro`: Waits for the vertical beam to reach raster line 48 eight times by polling the beam position register, then sets blitter control and loads a source address into a global pointer.
- `render_countdown_screen_display`: Waits for the blitter via DMACONR bit 6, then performs a series of blit operations to copy screen regions.
- `check_flags_and_loop_backward`: Loads one into d0, then compares two words at separate global addresses against zero, branching backward within the routine if either is nonzero.
- `initialize_audio_channels_and_poll_input`: Loops nine times to configure each of four audio channels by writing DMACON to stop DMA, copying frequency and control words from a source table into hardware registers, then enabling DMA with bit 15 set.
- `scroll_position_and_blitter_setup`: Advances two scrolling pointer offsets by 10 and 8 bytes respectively, resetting each to a base address when the value at the new offset equals negative one.
- `configure_blit_for_tile`: Waits until the DMA is not busy by polling bit 6 of DMACONR, then computes a source address from d0 and d1 and sets up the blitter: BLTAPTH to a0, BLTBPTH to a fixed chip address, BLTCPTH and BLTDPTH to the computed address, with BLTCON0/BLTCON1 set for a specific bit-plane pattern, all four modulo registers set to 30, and BLTSIZE written as 3005 to start a single-word-wide blit.
- `clears_large_memory_block`: Clears a large contiguous block of longwords (approximately 1280 bytes) starting at offset 20760 from the pointer in a1, writing zero to each longword in a loop that decrements the pointer.
- `compare_nibbles_and_adjust_counters`: Loops seven times comparing masked nibbles of words from two global arrays at masks fifteen, two hundred forty, and three thousand eight hundred forty.
- `initialize_structures_with_pointers_and`: Calls another routine with twenty rows from a source table, then loops twenty-one times over a destination structure array.
- `fill_structure_offsets_with_increment`: Calls another routine to copy twenty rows from a source table, then loops twenty-one times writing an incrementing value starting at forty and increasing by seven each iteration into the longword at offset twenty-eight of successive two-hundred-eight-byte structures.
- `populate_structures_with_pointers_and`: Calls another routine to copy twenty rows from a source table, then loops twenty-one times storing a longword pointer from a global table into field twenty and an incrementing offset starting at forty and increasing by fourteen into field twenty-eight of successive two-hundred-eight-byte structures.
- `populate_structures_with_table_pointers`: Calls another routine to copy twenty rows from a source table, then loops twenty-one times storing a longword from a global pointer table into field twenty and an incrementing offset starting at forty and increasing by eight into field twenty-eight of successive two-hundred-eight-byte structures.
- `populate_structures_with_small_offsets`: Calls another routine to copy twenty rows from a source table, then loops twenty-one times storing a longword from a global pointer table into field twenty and an incrementing offset starting at forty and increasing by five into field twenty-eight of successive two-hundred-eight-byte structures.
- `initialize_entry_table_loop`: Calls a row-copy routine with a count of 20 and a source table, then loops 21 times over a structure array at a fixed address with stride 208 bytes.
- `copy_rows_to_buffer_variant`: Validates that the row count in d0 is between 1 and 23 and that a0 is nonzero, then copies that many groups of 52 longwords from source at a0+1 into a global buffer starting at a fixed address, appending a -1 sentinel longword at the end; returns -1 on invalid input or 0 on success.
- `copy_rows_to_buffer_direct`: Validates that the row count in d0 is between 1 and 23 and that a0 is nonzero, then copies that many groups of 52 longwords from source at a0 directly into a global buffer starting at a fixed address, appending a -1 sentinel longword; returns -1 on invalid input or 0 on success.
- `copy_rows_to_buffer_masked`: Validates that the row count in d0 (masked with 15) is between 1 and 23 and that a0 is nonzero, then copies that many groups of 52 longwords from source at a0 into a global buffer starting at a fixed address, appending a -1 sentinel longword; returns -1 on invalid input or 0 on success.
- `copy_rows_to_buffer_checked`: Validates that the row count in d0 is between 1 and 23 and that a0 is nonzero, then copies that many groups of 52 longwords from source at a0 into a global buffer starting at a fixed address using dbra loops, appending a -1 sentinel longword; returns -1 on invalid input or 0 on success.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies 0 to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `render_four_digit_number`: Extracts the thousands, hundreds, tens, and ones digits from a 16-bit value in d0 by successive division by 1000, 100, and 10.
- `check_bitplane_collision_result`: Calls a bitplane collision test using coordinates loaded from offsets 12 and 16 of a structure at a fixed address, adjusting them by subtracting 27 and adding 16 respectively.
- `test_bitplane_collision_flags`: Computes a pointer into a bitplane from d0, d1, and d2, then tests bit 7 at four positions (the base address, base+d3+d4, base+d4, and base+d3); sets d0 to 1 if any tested bit is set and places a direction code in d1 (3 for the base hit, 1 for the d4 offset, 2 for the d3 offset), returning 0 in both registers if no bits are set.
- `process_menu_selection_state`: Checks two global flags; if the first is set, sets up pointer pairs and calls a sub-routine, then conditionally sets transition and mode flags.
- `set_raster_line_value`: Stores the value in d0 into the 32-bit field at offset 16 of the structure pointed to by a0, then returns.
- `handle_menu_selection_input`: Checks three menu entries for collision; on match, either initializes a player entity from stored data or dispatches to one of four sub-modes based on a selection index, adjusting counters or calling animation and scroll helpers.
- `draw_digit_count_from_global`: Reads a count from a global variable, decrements it by 1, then loops that many times drawing characters at consecutive x-positions starting at 6 on row 1 using font glyphs from one table.
- `frag_lea_move_adda_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then adds d0 to a0, then copies 13 to d0, then copies 1 to d1, then calls another routine, then returns.
- `update_periodic_countdown_timers`: Increments a global tick counter and when it reaches 60 resets it to zero.
- `check_start_and_reset_game`: Reads the CIAA serial data register for a start key code and the joystick fire-button bits from the CIAA parallel register, gating on several global state flags; if conditions are met it decrements two countdown timers via subroutines, then resets numerous game-state globals to zero or initial values.
- `check_counter_and_dispatch`: Stores a word from d0 into offset 2 of a global structure, then loads coordinate arguments (16 and 1) and calls a copy routine to transfer two rows of font data.
- `dispatch_scene_by_state`: Reads a global scene-state byte; if nonzero, scrolls a 20-row text table by one entry via a copy routine, clears a companion word variable, then stores the state value into a global selector byte and calls one of several sub-routines depending on whether the value is 1 through 8.
- `process_entity_link_table_entries`: Increments a global counter and when it reaches 2 resets it and iterates over a structure array with stride 36 bytes.
- `decrement_timer_entries_with_wrap`: Loops over 8 entries in a table starting at a fixed address, decrementing each 16-bit value at offset 2 by 1 for every nonzero nibble (bits 0-3, 4-7, and 8-11), setting a dirty flag if any entry changed; after the loop it calls another routine five times to wait for raster lines, then repeats the entire pass if any entry was modified.
- `increment_timers_toward_targets`: Loops over 8 entries comparing 16-bit values at offset 2 of two tables (one at a fixed address and one 200 bytes later), incrementing each value by 1 for every nibble that does not match the corresponding target nibble, setting a dirty flag if any entry changed; after the loop it calls another routine five times to wait for raster lines, then repeats if any entry was modified.
- `update_entity_positions_and_spawn`: Reads two word values from a global structure at offset 2 and 6, combines them into a pointer, extracts bytes shifted right by eight bits and left by one bit to compute position offsets stored in globals at 710C through 7118 with constants 67, 90, 30, 20, and 100.
- `update_entity_timers_and_spawn`: Checks CIAA_PRA bit 7 for early exit, then initializes global counters and iterates over a table of 24-byte entity structures.
- `periodic_entity_flag_update`: Increments a global frame counter and when it reaches 10 resets it to zero, then iterates over up to 24 entries of a table at a fixed address with a stride of 36 bytes.
- `process_entity_list_with_respawn`: Checks that the entity at a global pointer has a nonzero word at offset 2, then loops over 24 entries advancing through a table at a fixed address by 36 bytes each iteration.
- `spawn_entities_from_template_table`: Checks a global entity pointer for a zero active flag and exits if inactive, then loops nine times calling another routine per iteration.
- `frag_move_sub_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then subtracts d0 from a fixed memory address, then copies the top of the stack to d0, then returns.
- `process_entity_frames_and_collisions`: Iterates over 24 entity slots of 36 bytes each, decrementing a countdown byte at offset 4 per frame; when it reaches zero the entity is deactivated and its position fields are copied into a new slot in a spawn table.
- `initialize_level_entities_and_display`: Calls another routine to draw text using a font table, then conditionally copies a global word value.
- `swap_pointers_around_callback`: Loads a global pointer into a0, saves the longwords at offsets 28 and 32 of that structure into two global variables, replaces them with fixed values 35340 and 34444, stores the pointer into another global, calls another routine as a callback, then reloads the pointer, zeroes offset 0 of the structure, and restores the saved longwords at offsets 28 and 32.
- `test_two_entity_overlaps`: Clears a global flag, loads pointers to two entity structures from global variables, and exits early if either has a zero word at offset 2.
- `test_entity_against_screen_bounds`: Clears a global flag, loads a pointer to an entity structure from a global variable, and exits early if the pointer is null.
- `update_entity_state_and_animation`: Checks several global flags for zero or specific values before proceeding.
- `process_game_state_and_input`: Calls another routine, copies word pairs from a source table into a display buffer in a loop of 180 iterations, then stores four pairs of words into a structure at a fixed address.
- `initialize_three_map_entries`: Loads an address into a0 and a constant value into a global variable, then three times stores that value as a word at offset 2 and another word from the next global slot at offset 6 of successive structures spaced 8 bytes apart, advancing the source pointer by 40 decimal bytes each iteration.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at an offset from a0 (4 times in a row), then does the same 4 steps again, then returns.
- `clear_eight_words_to_zero`: Calls another routine via bsr, then loads a fixed address into a0 and writes zero as a word at eight consecutive offsets from 2 through 30 in steps of 4, clearing a block of sixteen bytes starting at offset 2 of the structure.
- `spawn_brick_walls_by_type`: Checks a global flag at offset 42 of the structure at a fixed address; if clear, dispatches on a game-state variable to spawn two or four wall segments.
- `decrease_boundary_coordinates`: Loads four entity pointers spaced 36 bytes apart and checks the first for a zero active flag.
- `compute_chip_memory_display_addresses`: Increments a global word counter and resets it when it reaches two, then increments a pointer stored at offset 4 of a nearby global structure; if that pointer equals negative one it is replaced with a fixed address.
- `initialize_display_buffers_from_table`: Calls another routine, resets a global pointer to a fixed address, then sets up four destination pointers in Chip RAM at offsets 0, 256, 512, and 768 from a base.
- `copy_interleaved_word_pairs`: Loops 63 times, copying four pairs of words from a source structure pointed to by a4 into four separate destination buffers via a0, a1, a2, and a3.
- `compute_chip_memory_addresses`: Computes a base address starting at a fixed address, optionally adjusted by bit 0 and nibble fields from two global words, then stores four derived addresses into Chip RAM at offsets 0, 1000, 1200, and 1400 from the base at a fixed address, each separated by a fixed increment.
- `initialize_alternate_display_buffers`: Calls another routine, then sets up four destination pointers in Chip RAM at offsets 0, 1024, 512, and 1536 from a base address.
- `store_computed_screen_addresses`: Reads a global index, multiplies it by 1024, adds the result to the Chip RAM address a fixed address to form four addresses spaced 256 bytes apart, and stores each as a pair of 16-bit words into a table at offset 2 in a global structure.
- `store_register_values_to_table`: Stores the 32-bit values from registers a0 through a3 as pairs of 16-bit words into eight consecutive word slots starting at offset 2 within a global table, writing each high half-word before its corresponding low half-word.
- `copy_interleaved_data_by_type`: Selects one of four source pointers in Chip RAM based on a global type code compared against values 5, 6, or 7, then loops 48 times copying eight words per iteration from the selected source into four destination buffers via a0 through a3, advancing the source by 40 bytes each pass.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `check_state_and_trigger_scroll_init`: Checks a global flag at offset 724E and returns if nonzero, then tests two other global variables for specific values (1 or 3 at offset 71EE, thresholds 58 and 4 at offset 7216) to decide whether to set a global variable at offset 08E4 to 1 and a second variable at offset 7222 to either 1 or 2, then calls another routine with those values.
- `copy_word_pairs_to_display_slots`: Loads a pointer from a global variable and exits if it is zero, otherwise advances it by six bytes.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 15 to the memory at an offset from a1, then copies 9 to the memory at an offset from a1, then copies 5 to the memory at an offset from a1, then does the same 3 steps again, then returns.
- `handle_keyboard_cursor_selection`: Tests bit 0 of the CIAA serial data register and clears a global flag if not set.
- `handle_fire_button_input`: Checks the fire button on the joystick port; if pressed while a counter is non-zero, it stores that counter into a secondary variable and resets the primary one.
- `update_counters_with_wrapping`: Reads two global structure pointers, subtracts a doubled value from three fields in the first structure, resets them to zero if below a threshold, then increments two counters in a second table entry and applies periodic adjustments to two other fields with boundary checks at 30 and 330.
- `read_joystick_input_state`: Checks that a global mode equals 3 and the CIAA_PRA register reads 124, then clears JOYTEST and reads JOY1DAT to adjust two 16-bit values in a global structure: one is incremented or decremented within bounds of 40 and 320 based on horizontal direction, and the other is decremented by 2 when above 30 based on vertical direction.
- `dispatch_joystick_direction_actions`: Reads the JOY1DAT register and dispatches to pairs of action subroutines based on nine distinct directional bit patterns (including single directions and diagonals), after clearing a global variable and the JOYTEST register.
- `frag_move_cmp_beq_addi_bset_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then sets bit 0 of a fixed memory address, then returns.
- `frag_move_cmp_beq_subi_bset_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then sets bit 1 of a fixed memory address, then returns.
- `frag_move_cmp_beq_addi_bset_rts_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then sets bit 2 of a fixed memory address, then returns.
- `frag_move_cmp_beq_subi_bset_rts_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then sets bit 3 of a fixed memory address, then returns.
- `update_scroll_position_with_clamping`: Increments a frame counter that triggers input sampling every seventh call, adjusting two velocity values from directional flags, then adds each velocity to a horizontal and vertical scroll position while clamping them within bounds of 320 and 150 respectively, resetting the velocity when a boundary is hit.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to the memory at an offset from a0 (2 times in a row), then returns.
- `frag_cmpi_beq_bne_bsr_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then compares a fixed memory address with 0, then branches if the last result was not zero, then calls another routine, then returns, then does the same 2 steps again (2 more times).
- `initialize_level_display_state`: Calls three subroutines, stores the constant an address into a global variable and another subroutine, then sets three global variables to 1, 3, and 20 decimal.
- `initialize_game_and_start_polling`: Calls several initialization subroutines that clear memory regions, set up pointer tables, and configure display parameters, then stores constants one, three, twenty, and two into global variables at offsets 7090, 7094, 7060, and 7084 respectively.
- `dispatch_game_state_handler`: Reads a global state variable at offset 71EE and branches on its value (1-3, 4, 5-7, or 8) to call different subroutines; for states 1-3 it also checks a flag at offset 718A before calling three routines in sequence.
- `advance_timed_animation_frame_counter`: Increments a delay counter each call until it reaches 100, then advances a pointer into a table of row data (stepping by 21 bytes and wrapping to the start when a null byte is found) and sets an active flag.
- `update_scrolling_entity_positions`: Checks two global flags; if the first is zero and the second nonzero, increments a frame counter and on its first increment initializes two 36-byte entity structures at offset 24 apart with active flag, type value 1, speed 32, and position data from two globals.
- `frag_cmpi_beq_subi_bne_lea_move_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies an address to the memory at an offset from a0, then returns.
- `frag_movea_cmpi_beq_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then compares the memory at an offset from a0 with 0, then branches if the last result was zero, then calls another routine, then returns.
- `iterate_table_entries_refreshing_scroll`: Loads a pointer from a global variable, then loops over a table of entries spaced 36 bytes apart starting at that address; for each entry whose word at offset 2 is nonzero it calls another routine to refresh scroll state, advancing by 36 bytes until it encounters a longword sentinel value of negative one.
- `iterate_second_table_refreshing_scroll`: Identical in structure to the previous routine but starts from a different base address stored in the global pointer; loops over table entries spaced 36 bytes apart, calling another routine for each entry whose word at offset 2 is nonzero, and stops when it reads a longword sentinel of negative one.
- `refresh_scroll_state_from_structure`: Calls a routine to compute an offset, then copies six fields from a pointed structure into global variables at offsets corresponding to scroll or display parameters.
- `compute_offset_from_parameters`: Stores 38 minus twice a global value into another global, then computes a result by adding one to that same global plus three-halves of a second global rotated left by 6 bits in the low word, and stores the final sum into a third global.
- `calculate_byte_offset_address`: Copies a global base value, then adds seven times eight times a field at offset 16 of a pointed structure minus eight times three times that same field, plus a nibble-swapped and rotated version of the field at offset 12, storing the result into a global; finally stores the high word of the nibble swap into a separate byte-sized global.
- `configure_blitter_registers_from_globals`: Calls another routine to wait for the blitter, then writes four global values into the BLT first/last pixel and modulo registers.
- `initialize_blitter_pointer_pairs`: Loads a constant address into d0, then stores that address as two 16-bit halves (low and high via swap) at offsets 2 and 6 of a structure starting at a global address.
- `advance_scroll_row_with_wrap`: Checks if a global counter equals 400, resetting it to zero and advancing a pointer by 48000 when so.
- `poll_keyboard_at_raster_line`: Waits until the vertical beam position register reaches raster line 244, then reads the CIAA serial data register and sets a global flag to one if the value is decimal 81 or 79.
- `copy_word_rows_from_font_table`: Computes a destination address in a bitmap buffer by combining two coordinate arguments (d0 doubled, d1 multiplied by 800) with a base address.
- `copy_tile_rows_to_screen_buffer`: Computes a destination address in a screen buffer from two index values passed in d0 and d1, then reads a byte from the pointer in a0 to select a source tile row.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 549 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `initialize_game_data_structures`: Calls two memory-clearing subroutines on fixed chip-memory regions, then stores numerous longword constants into global variables at offsets such as 7054, 706C, 70A0, and 7284.
- `clear_entity_and_pointer_arrays`: Loops through a table of 36-byte entries, zeroing three longwords at offsets 4, 8, and 12 and writing -50 decimal as a longword at offset 16 in each entry, continuing until it finds a sentinel value of negative one.
- `open_graphics_library_and_set_bitplane`: Calls Forbid to prevent task switching, then opens the graphics.library via OldOpenLibrary using a stored library name string.
- `initialize_game_state`: Clears multiple memory regions, initializes pointer tables with source addresses for sprite or tile data, sets up display parameters and copper list pointers, clears large buffer areas, then calls sub-routines to configure hardware registers and load initial game state values.
- `decrement_nibble_fields_in_grid`: Copies 16-bit words from four source structures into a contiguous destination buffer with occasional two-byte gaps.
- `copy_word_arrays_to_four_structures`: Reads consecutive 16-bit words from a source table starting at a global address and distributes them into four separate destination structures.
- `increment_nibble_fields_toward_target`: Returns immediately if a global flag equals negative one.
- `decrement_grid_with_delay_passes`: Copies 16 bytes from the pointer in a0 into a fixed working buffer, then runs 16 outer passes.
- `decrement_grid_alt_callback_passes`: Copies 16 bytes from the pointer in a0 into a fixed working buffer, then runs 16 outer passes.
- `wait_blitter_then_set_copy_registers`: Polls bit 6 of DMACONR in a loop until the blitter is idle, then sets BLTAPTH to a chip memory address and BLTDPTH to another chip memory address.
- `frag_lea_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then clears the memory at an offset from a1 (4 times in a row), then does the same 4 steps again, then returns.
- `increment_grid_from_zeroed_buffer`: Clears a 16-byte working buffer to zero, then runs 16 outer passes.
- `store_eight_words_to_second_structure`: Copies eight consecutive 16-bit words from the buffer pointed to by a0 into a fixed global table starting at offset 2, writing each word at offsets 2, 6, 10, 14, 18, 22, 26, and 30 with 4-byte spacing between entries.
- `store_eight_words_to_first_structure`: Copies eight consecutive 16-bit words from the buffer pointed to by a0 into a different fixed global table starting at offset 2, writing each word at offsets 2, 6, 10, 14, 18, 22, 26, and 30 with 4-byte spacing between entries.
- `frag_move_sub_rts_2`: Short code fragment that copies a fixed memory address to d7, then copies the memory at an offset from a5 to a fixed memory address (2 times in a row), then subtracts d7 from a fixed memory address, then copies a fixed memory address to the memory at an offset from a5 (2 times in a row), then returns.
- `initialize_pointer_pairs_in_structure`: Writes a constant longword value into a global address, then stores that address as four pairs of 16-bit halves (low word from the address, high word via swap) at offsets 2/6, 10/14, 18/22, and 26/30 of a structure starting at another global address, populating four identical blitter pointer entries.
- `advance_scroll_and_copy_tile_data`: Advances a scroll offset by 512 bytes (or wraps it after reaching a threshold), writes four chip-memory addresses spaced 800 decimal apart into a display structure, calls a tile-copy routine four times with successive source pointers, then copies two words per row from a sprite data table at a fixed address into the display buffer for two rows, clearing unused slots.
- `initialize_scroll_position`: If a global flag is zero, clears a counter, writes four pairs of values into a table at offset 26 in RAM, computes a combined position from two global coordinates with offsets and shifts, stores it at four locations spaced 800 bytes apart and at another global variable, sets the flag to one, and stores three constants (2200, 2000, 1120) into consecutive globals.
- `initialize_copper_display_list`: Loops eight times to write coprocessor instruction pairs into a chip memory buffer at address a fixed address, setting each pair's wait condition and then loading a color value.
- `frag_move_movea_adda_jsr_rts`: Short code fragment that copies 128 to a fixed memory address, then copies a fixed memory address to a0, then adds 50 to a0, then copies a fixed memory address to the memory at a0, then copies 32896 to a fixed memory address, then copies a fixed memory address to a6, then calls another routine, then returns.
- `frag_cmpi_bne_beq_bsr_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then compares a fixed memory address with 0, then branches if the last result was zero, then calls another routine (2 times in a row), then returns.
- `adjust_display_scroll_offsets`: Reads a global offset value and a field at offset 16 of a structure pointed to by another global, sums them, and if the result exceeds 196 subtracts 196, multiplies by 192, and either deducts that amount from a global accumulator or resets it to 64 while reloading a scroll pointer from a global plus 24000.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `copy_bitplane_data_for_scroll`: Increments a global counter and when it reaches eight resets it to zero and decrements another global pointer by 80.
- `copy_tile_block_to_bitplane`: Increments a global frame counter modulo 8, advancing a global row offset by negative eighty when it wraps.
- `clear_and_initialize_structures`: Clears eight longwords at fixed offsets within each of nine consecutive forty-byte structures starting at a global address, then calls another routine after each structure.
- `frag_move_dbra_rts`: Short code fragment that copies 24576 to d1, then loops back while counting down d1, then returns.
- `propagate_word_values_through_table`: Advances two global word pointers by two bytes each, resetting them to fixed addresses if the pointed-to value equals negative one.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bclr.b, bclr.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (bchg.b, bchg.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (btst.l, btst.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `mask_bytes_and_add_constants`: Clears the byte at offset negative one from a2, masks the bytes at offsets negative two through negative four with constants thirty-four, sixty-eight, and sixty-eight respectively.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_20`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_registers`: Initializes hardware registers based on bit test conditions, writes constant values to memory locations, and jumps to another routine after setting up system state.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_21`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Bones Brigade (1989)(Genesis Software)[t +2 ATZ].adf bytes 73728-74752 (code never loaded by a reference run)

- `frag_movea_lea_move_dbra_rts`: Short code fragment that copies a4 to a3, then loads the address of a fixed memory address into a2, then copies 1023 to d0, then copies the memory at a2 (advancing a2) to the memory at a3 (advancing a3), then loops back while counting down d0, then returns.
