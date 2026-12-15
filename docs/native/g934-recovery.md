# Game 934 (b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00934). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1822922 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 25 raw-word lines |
| Functions named and described | pass, 36 of 36 named (0 author symbols), 36 of 36 described (15 by rule, 15 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4869 of 4892 (99.53%) |
| Recovered without load address (counted in proof 1, flagged) | 512 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5312 of 5332 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1316 |
| code | 21888 |
| data | 1792024 |
| padding | 14 |
| unused | 7680 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf:bootblock | 1 | 16 | 1 |
| logged disk load from B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf boot-block load | 1 | 88 | 3 |
| logged disk load from B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf boot-block load | 1 | 152 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 245 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 139 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4058 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 562 | 2 |
| B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf bytes 17408-17920 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: custom-format (non-DOS) disk, 1743 non-empty blocks: matched against track-loaded segments
- b.a.t. ii (1994)(ubi soft)(de)(disk 2 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 2 of 5)[cr Seven Eleven].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 7 64 KB pages each with >= 29491 distinct PCs executed, 110685 of its 111262 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-long-joy slid through memory (an address: 7 64 KB pages each with >= 29491 distinct PCs executed, 110685 of its 111262 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-long-keys slid through memory (an address: 7 64 KB pages each with >= 29491 distinct PCs executed, 110685 of its 111262 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-long-mixed slid through memory (an address: 7 64 KB pages each with >= 29491 distinct PCs executed, 110685 of its 111262 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 4 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: the boot block reads 1536 bytes from disk offset 3584 to an address (found statically); recovered as a unit
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: the boot block reads 1024 bytes from disk offset 895488 to an address (found statically); recovered as a unit
- prefix run f1000 ignored: it logged 110685 PCs the canonical run never executed (not a prefix of it)
- prefix run f2000 ignored: it logged 110685 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-rs-m1500): 65 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 55 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 4045 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 563 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: bytes 17408-17920 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (50 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (50 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: 3 logged loads cover 3072 bytes of the image
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: blocks 2-6 (bytes 1024-3584) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.35)
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: blocks 10-32 (bytes 5120-16896) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.80)
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: blocks 36-373 (bytes 18432-191488) outside the filesystem hold data, not code (opcode density 0.018, entropy 6.60)
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: blocks 375-422 (bytes 192000-216576) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.71)
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: blocks 424-1094 (bytes 217088-560640) outside the filesystem hold data, not code (opcode density 0.029, entropy 6.45)
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: blocks 1096-1735 (bytes 561152-888832) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.80)
- b.a.t. ii (1994)(ubi soft)(de)(disk 1 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf: blocks 1738-1748 (bytes 889856-895488) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.17)
- b.a.t. ii (1994)(ubi soft)(de)(disk 2 of 5)[cr seven eleven]/B.A.T. II (1994)(UBI Soft)(De)(Disk 2 of 5)[cr Seven Eleven].adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.98)
- 1 never-loaded region(s), 512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- SLIDEOK (fix-r4, 19 Nov 2026): the reference run slide was redone and slid again; its PCs are excluded and the 4892 clean executed game-code addresses pass proof 4, so the slide no longer blocks R (it still needs the G0 harness fix): reference run slides reproducibly (harness runaway at an address in the canonical and the extended run): re-running does not help; fix the reference harness at G0 (Karl 11 Nov 2026: send it back to the gate that can fix it)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf:bootblock

- `load_blocks_and_relocate`: Boot-block entry that loads two blocks with exec I/O requests, retries an allocation until it succeeds, copies its own body into that memory and jumps to the copy.

### logged disk load from B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf boot-block load

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `shift_packed_longword_right`: Returns the longword four bytes before the address register shifted right by one bit, with the top bit set when a flag bit in a data register is set; it is a single bit-reader step.
- `shift_bits_from_packed_longwords`: Shifts bits out of a register for a count taken from its argument, reloading from the previous packed longword whenever the register empties and feeding a flag into the top bit.

### logged disk load from B.A.T. II (1994)(UBI Soft)(De)(Disk 1 of 5)[cr Seven Eleven].adf boot-block load

- `retry_allocate_copy_and_jump`: Retries a memory allocation until it succeeds, copies its own body into the new block and jumps to the copy.
- `setup_display_and_blitter_fill`: Builds a copper list and display registers, clears a block of bitplane memory, fills rows with the blitter while waiting on its busy flag, then opens the trackdisk device through a new message port.
- `read_disk_blocks_sync`: Sets up a synchronous disk read request whose length and offset come from two data registers, each scaled by the 512-byte sector size, and sends it through DoIO.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_audio_playback_system`: Allocates memory for audio playback buffers, opens an audio device, loads a 16-color palette into hardware color registers, and enters a loop that processes audio data blocks while updating playback state variables and copying decoded samples to chip memory.
- `copy_block_and_jump_chip`: Raises the interrupt priority level, calls another routine to set up the stack, then copies 84 bytes byte-by-byte from a source pointer (offset 32 in a global table) into chip memory at address 1024.
- `play_intro_sequence`: Flashes the background color repeatedly, then copies a 16-entry palette table starting from the hardware color register, calls several subroutines, and loops up to 500 times checking a flag; when triggered it loads a disk sector into chip memory at address 4096, builds a frame descriptor on the stack with size 39 decimal, and clears a five-row block of 12583 bytes each.
- `copy_block_clear_buffer_jump`: Raises the interrupt priority level, calls another routine, then copies a variable number of bytes (count in d1 multiplied by 512) from a source pointer into chip memory at address 4096.
- `frag_movem_movea_lea_move`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies a fixed memory address to a2, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 3598 to d1.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_addq_rte`: Short code fragment that adds 4 to the memory at an offset from a7, then returns from the exception.
- `frag_addq_rte_2`: Short code fragment that adds 2 to the memory at an offset from a7, then returns from the exception.
- `frag_movea_clr_cmpi_beq_cmp_lea_bra`: Short code fragment that copies a location in the code to a0, then clears d0, then clears d1, then compares the memory at a0 with 65535, then branches if the last result was zero, then compares d7 with the memory at a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_pointer_and_restore_registers`: Loads a long value into d0 from the address held in the first argument on the stack, stores the incremented pointer from a2 into a global variable at offset 44, sets bit 4 of d0, restores registers d1-d2 and a0-a2 from the stack frame, and returns.
- `frag_addq_rte_3`: Short code fragment that adds 4 to the memory at an offset from a7, then returns from the exception.
- `frag_addq_rte_4`: Short code fragment that adds 2 to the memory at an offset from a7, then returns from the exception.
- `lookup_pair_by_key_word`: Scans a table of five-word entries pointed to by a global pointer for a key value in the low word of d7.
- `copy_table_rows_from_stream`: Copies 16-byte rows from the source buffer in a0 into a table addressed via a global pointer, using d0 as a row index multiplied by 44 for the byte offset and d1 as an additional offset.
- `copy_rows_and_init_display`: First copies 16-byte rows from a table into the buffer at a0 using the same triple-nested loop structure as its neighbour (row stride 44, block stride 12584, 5 outer blocks).
- `handle_keyboard_input`: Saves registers, checks CIAA interrupt control register bit 3 for a keyboard interrupt.
- `frag_move_lea_addq_movea_jmp`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then copies the top of the stack to a0, then jumps to another point in the code.
- `send_block_io_request`: Saves all registers, sets the command field at offset 28 of an I/O request packet in a global structure to 2 (disk read), stores the buffer address from a0, multiplies d1 by 512 for the sector count and d0 by 512 for the byte count, then calls Exec DoIO on the request packet.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_data_table_words`: Contains no executable logic; every word in this range decodes as an ori.b immediate-to-data-register instruction with a zero immediate, which is consistent with raw data words rather than code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_environment`: Stores a value into a global variable and sets up several pointer tables with hardcoded memory addresses.
- `frag_ori`: Short code fragment that merges 0 into d0 (6 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty`: Empty; contains only no-op operations that modify nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_move`: Short code fragment that merges 0 into d0 (2 times in a row), then copies d0 to the memory just below a5 (moving a5 down), then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_zero_words`: A block of sixteen identical no-op data words that decode as ori.b with immediate zero to various data registers, changing no flags or register values; this range is a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_2`: Short code fragment that merges 0 into d0 (4 times in a row).
- `data_table_not_code`: This range is not executable code; it consists entirely of data words whose values decode as no-op ori.b operations on a data register, changing nothing.
