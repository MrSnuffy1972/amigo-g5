# Game 3855 (great courts 2 (1990)(ubi soft)[cr angels - defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03855). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (904176 top-level bytes in 102 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 23 of 23 units identical (bytes and relocations), 74 raw-word lines |
| Functions named and described | pass, 609 of 609 named (0 author symbols), 609 of 609 described (193 by rule, 386 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 987 of 987 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 121142 bytes, 336 functions |
| Independent decoder cross-check (Ghidra against capstone) | 14658 of 14870 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 36370 |
| code | 50156 |
| data | 736328 |
| padding | 15786 |
| unused | 65536 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:Install | 3 | 752 | 28 |
| DosStart | 1 | 1135 | 60 |
| Info | 1 | 12 | 1 |
| BBCopy | 3 | 368 | 22 |
| Disk-Validator | 1 | 386 | 1 |
| ram-handler | 2 | 1805 | 129 |
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:chipkiller | 2 | 208 | 7 |
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:Great_Courts_II | 2 | 132 | 4 |
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:intro | 1 | 155 | 3 |
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 541 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 63 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:intro#unpacked | 1 | 542 | 8 |
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:code.tos (raw code file, load address unknown) | 1 | 8676 | 328 |
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:COMPUTER.DEF#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:FEMALE.ANI#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:MALE.ANI#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:YEAR.DEF: TPWM Cruncher (xfd)-packed, unpacked with ancient (3210 -> 7696 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:CLAYNET.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (572 -> 3904 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:CHAR6.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (1455 -> 3060 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:BB.IFF: TPWM Cruncher (xfd)-packed, unpacked with ancient (5935 -> 14752 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:HARDLIB.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (3224 -> 5774 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:GRAS.IFF: TPWM Cruncher (xfd)-packed, unpacked with ancient (6917 -> 13412 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:CLAYLIB.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (3519 -> 6098 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:16X16.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (2585 -> 6166 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:MUSIC2.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (36406 -> 49752 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:ICON.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (17489 -> 63046 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:MUSIC0.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (67667 -> 101440 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:MENU.DEF: TPWM Cruncher (xfd)-packed, unpacked with ancient (16920 -> 42142 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:FEMALE.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (113024 -> 235812 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:COMPUTER.DEF: TPWM Cruncher (xfd)-packed, unpacked with ancient (1083 -> 2190 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:CLAY.IFF: TPWM Cruncher (xfd)-packed, unpacked with ancient (7785 -> 14992 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:MALE.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (106923 -> 228076 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:GRASLIB.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (3127 -> 5774 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:GAMEFX1.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (19406 -> 24984 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:FEMALE.ANI: TPWM Cruncher (xfd)-packed, unpacked with ancient (2001 -> 4918 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:DIVERS.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (2586 -> 5172 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:ENDE.IFF: TPWM Cruncher (xfd)-packed, unpacked with ancient (28702 -> 36076 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:TITLE.IFF: TPWM Cruncher (xfd)-packed, unpacked with ancient (29156 -> 35278 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:HARDNET.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (566 -> 3904 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:HARD.IFF: TPWM Cruncher (xfd)-packed, unpacked with ancient (6960 -> 13626 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:MUSIC1.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (46067 -> 58732 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:GRASNET.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (569 -> 3904 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:INTRO.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (1732 -> 4992 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:GAMEFX.DAT: TPWM Cruncher (xfd)-packed, unpacked with ancient (88771 -> 113668 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:MALE.ANI: TPWM Cruncher (xfd)-packed, unpacked with ancient (1995 -> 4910 bytes)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:PLAYERS.DEF: TPWM Cruncher (xfd)-packed, unpacked with ancient (1238 -> 1588 bytes)
- runtime segment an address: 470 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 49 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:intro: crunched executable unpacked with ancient scan (DefJam Cruncher 3.2 (xfd), 5284 -> 65536 bytes), 4 of 4 windows confirmed in reference RAM, loaded at an address: recovered as u18
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:code.tos: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:COMPUTER.DEF#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:FEMALE.ANI#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- great courts 2 (1990)(ubi soft)[cr angels - defjam]/Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:MALE.ANI#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address (play-rs-m1500-unpk02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address (play-rs-m1500-unpk02) and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-rs-m1500-unpk02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (24 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 4 jump target
- 4 never-loaded region(s), 77554 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:intro
- Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:intro#unpacked

## Copy protection found

- `frag_ori_bra` (DosStart): Short code fragment that merges 120 into a fixed memory address, then jumps to another point in the code. Kind: disk hardware check. Pass path: bra.w an address.
- `frag_bsr_addq_bclr_bra` (DosStart): Short code fragment that calls another routine, then adds 3 to d0, then clears bit d0 of a fixed memory address, then jumps to another point in the code. Kind: disk hardware check. Pass path: bra.w an address.
- `frag_bclr_bra` (DosStart): Short code fragment that clears bit 2 of a fixed memory address, then jumps to another point in the code. Kind: disk hardware check. Pass path: bsr.w an address followed by cmp.l #an address, d0 and beq.b an address - check passes if d0 is zero, continuing to branch at an address.
- `frag_bset_bra` (DosStart): Short code fragment that sets bit 2 of a fixed memory address, then jumps to another point in the code. Kind: disk hardware check. Pass path: bsr.b an address followed by cmp.w #an address, d0 and beq.b an address (check passes when d0 is zero, branching to an address).
- `frag_bset_bra_2` (DosStart): Short code fragment that sets bit 1 of a fixed memory address, then jumps to another point in the code. Kind: disk hardware check. Pass path: The routine manipulates CIAB_PRB to set/clear bits and calls u1__sub_0B1A() and u1__sub_0EF6(), suggesting a hardware-based check (likely involving disk drive or media state) that must pass for the loader to proceed. The specific bit manipu.
- `frag_bclr_bsr_bset_bra` (DosStart): Short code fragment that clears bit 1 of a fixed memory address, then calls another routine, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code. Kind: disk hardware check. Pass path: The routine modifies CIAB_PRB in sequence (clear bit 1, clear bit 0, set bit 0) and calls u1__sub_0B1A() and u1__sub_0EF6(), suggesting a hardware-based verification check that likely involves reading or writing to specific bits of the CIAB.
- `setup_disk_dma` (DosStart): Configures disk DMA settings, initializes hardware registers, waits for interrupt signals, then adjusts settings based on status. Kind: disk track sync check. Pass path: The routine sets up DMA for disk access and waits for an interrupt, indicating a check on the disk's sync pattern or track structure. If successful, it continues execution without altering control flow..
- `initialize_dma_registers` (DosStart): Sets up multiple hardware registers related to DMA, disk operations, and interrupt control. Kind: disk track check. Pass path: The routine initializes DMA registers and waits for an interrupt (CUSTOM_INTREQR), suggesting a check on disk data integrity or track synchronization. The specific register values (ADKCON, DSKLEN, DSKPTH) and the loop waiting for interrupt .

## Functions


### Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:Install

- `system_initialization`: Initializes system libraries by opening DOS, graphics, and intuition libraries, setting up global variables with library handles, and performing cleanup operations on exit.
- `initialize_installation`: Sets up system task pointers and message port handling, then waits for a message if no pending operation exists.
- `initialize_graphics_system`: Initializes graphics components by opening fonts, setting up coordinate data, creating windows, and calling system functions to configure display parameters.
- `initialize_graphics_data_2`: Initializes graphics parameters by calling system functions to get font information, sets up coordinate data in memory, and processes multiple text rendering operations with specific parameters.
- `process_graphics_data`: Processes graphics parameters based on input values and stores computed coordinates in memory locations.
- `process_message_queue_2`: Waits for messages in a queue, processes each message by replying to it, and handles different message types through conditional branches based on data values.
- `validate_file_paths`: Locks a file using a specified path, searches for a colon character in the path string, validates the lock handle, and restores the original character after processing.
- `process_directory_paths`: Processes directory paths by normalizing separators, validating drive specifications, and handling file operations for installation.
- `frag_lea_movea_suba_jmp`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a1, then subtracts a2 from a2, then jumps to another point in the code.
- `handle_text_output`: Configures text output parameters and calls a rendering routine with specific data from the code segment.
- `frag_move_beq_bra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d7, then branches if the last result was zero, then copies d7 to the memory at a1 (advancing a1), then jumps to another point in the code, then returns.
- `frag_move_moveq_tst_beq_addq_bra_movea`: Short code fragment that copies a0 to the stack, then loads 0 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code, then copies the top of the stack to a0, then returns.
- `frag_movem_movea_bsr_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a6, then copies a location in the code to a1, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `find_character_position`: Searches for a character in a string and returns its position, or -1 if not found.
- `process_directory_creation`: Processes directory paths by parsing drive and directory components, creates directories using system calls, and handles file operations including opening, writing, and closing files.
- `copy_file_operation`: Coordinates file copying operations by validating input parameters, opening source and destination files, reading data in chunks, and handling error conditions during the copy process.
- `format_string_buffer`: Fills a buffer with spaces, calculates string length, adjusts pointer positions based on calculated values, and processes text output using a rendering routine.
- `frag_movea_move_jsr_beq_moveq_rts`: Short code fragment that copies a fixed memory address to a6, then copies 8192 to d0, then copies 65537 to d1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then loads 0 into d0, then returns, then copies 220 to d0, then returns.
- `frag_movea_move_beq_jsr_clr_moveq_rts`: Short code fragment that copies a fixed memory address to a6, then copies 8192 to d0, then copies a fixed memory address to d1, then branches if the last result was zero, then copies d1 to a1, then calls another routine, then clears a fixed memory address, then loads 0 into d0, then returns.
- `frag_movea_move_beq_jsr_clr_moveq_rts_2`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to d1, then branches if the last result was zero, then calls another routine, then clears a fixed memory address, then loads 0 into d0, then returns.
- `frag_movea_move_beq_jsr_clr_moveq_rts_3`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to d1, then branches if the last result was zero, then calls another routine, then clears a fixed memory address, then loads 0 into d0, then returns.
- `frag_movea_move_beq_jsr_clr_moveq_rts_5`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to d1, then branches if the last result was zero, then calls another routine, then clears a fixed memory address, then loads 0 into d0, then returns.
- `update_buffer_offset_and_write`: Adjusts a global buffer offset or resets it if it exceeds a certain threshold, then calls a DOS write routine and returns a pointer to a global or zero if the written byte count matches the expected offset/limit.
- `read_8k_chunk_from_file`: Reads up to 8192 bytes from the input handle through DOS Read, reduces the remaining byte count and returns an error when a short read leaves nothing to copy.
- `open_destination_file`: Opens a destination file for writing and stores the file handle in a global variable.
- `open_copy_source_file`: Looks up the source file index, then opens the source file through DOS Open, returning an error flag when the file is missing or cannot be opened.
- `read_file_list`: Opens a file for reading, reads one byte at a time from the file, accumulates characters into a buffer until a newline character is encountered, and returns the completed string.
- `examine_file_lock`: Locks a file, examines its information, unlocks it, and returns the file size and lock handle.

### DosStart

- `initialize_display`: Initializes display hardware by setting color registers, disabling interrupts, and configuring DMA channels.
- `update_color_register`: Updates a color register value based on a lookup table indexed by a short integer returned from another routine, and then executes a function pointer from a global table.
- `frag_lea_clr_cmpa_bgt_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then clears the memory at a0 (advancing a0), then compares a1 with a0, then branches if the comparison was greater, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges 120 into a fixed memory address, then jumps to another point in the code.
- `frag_bsr_addq_bclr_bra`: Short code fragment that calls another routine, then adds 3 to d0, then clears bit d0 of a fixed memory address, then jumps to another point in the code.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bclr_bra`: Short code fragment that clears bit 2 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 2 of a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_move_bsr_bclr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a5, then copies the memory at an offset from a5 to d0, then calls another routine, then clears bit 7 of the memory at an offset from a5, then calls another routine, then copies d0 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_bsr_bset_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a5, then copies the memory at an offset from a5 to d0, then calls another routine, then sets bit 7 of the memory at an offset from a5, then calls another routine, then copies d0 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `frag_bset_bra_2`: Short code fragment that sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bclr_bsr_bset_bra`: Short code fragment that clears bit 1 of a fixed memory address, then calls another routine, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_subq_bmi_bsr_dbra_rts`: Short code fragment that subtracts 1 from d0, then branches if the last result was negative, then calls another routine, then loops back while counting down d0, then returns.
- `frag_subq_bmi_bsr_dbra_rts_2`: Short code fragment that subtracts 1 from d0, then branches if the last result was negative, then calls another routine, then loops back while counting down d0, then returns.
- `frag_move_moveq_btst_beq_bsr_bra`: Short code fragment that copies d1 to the stack, then loads 20 into d1, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d0, then copies the top of the stack to d1, then returns, then copies 0 to a fixed memory address, then loads 1 into d0, then copies the top of the stack to d1, then returns.
- `frag_bsr_cmp_beq_move_moveq_rts`: Short code fragment that calls another routine, then compares d0 with 0, then branches if the last result was zero, then calls another routine, then copies 0 to a fixed memory address, then loads 1 into d0, then returns.
- `process_data_sequence`: Processes data sequences based on input values and stores results in memory locations.
- `validate_input_data`: Validates input parameters by checking conditions and calling other routines to process data sequences, updating memory locations based on validation results and returning appropriate status codes.
- `setup_disk_dma_parameters`: Configures disk DMA settings by initializing registers, calling setup routines, performing bit operations on memory locations, and managing interrupt signals for disk operations.
- `frag_moveq_move_bsr_movem_rts`: Short code fragment that loads 255 into d0, then copies d0 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `execute_dma_setup_loop`: Executes a loop that repeatedly configures DMA parameters, calls setup routines, and handles error conditions while incrementing a counter until reaching a maximum value.
- `frag_moveq_move_bsr_movem_rts_2`: Short code fragment that loads 255 into d0, then copies d0 to a fixed memory address, then loads 0 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_moveq_move_bsr_movem_rts_3`: Short code fragment that loads 255 into d0, then copies d0 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `validate_and_transform_data`: Validates data against specific patterns and transforms it by applying bitwise operations before storing.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `generate_pattern_data`: Generates pattern data by applying bitwise operations to input values and stores the results in memory locations.
- `validate_data_checksum_3`: Processes data from a structure using bitwise operations including AND, OR, and rotation, compares computed values with expected results, and updates memory locations with processed data when validation passes.
- `setup_disk_dma`: Configures disk DMA settings, initializes hardware registers, waits for interrupt signals, then adjusts settings based on status.
- `initialize_dma_registers`: Sets up multiple hardware registers related to DMA, disk operations, and interrupt control.
- `frag_movem_movea_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies 3375 to d0, then copies an address to the memory at a0 (advancing a0), then loops back while counting down d0, then copies 65535 to a fixed memory address, then restores saved registers from the stack, then returns.
- `validate_input_parameters`: Validates input parameters through division operations and comparisons, retrying up to eight times if conditions are not met.
- `validate_input_and_retry`: Checks input parameters against values in a table, updates a global variable, and retries up to eight times if certain conditions are met, otherwise returns immediately.
- `frag_movem_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads 2 into d7, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies 200 to d7, then calls another routine, then restores saved registers from the stack, then returns.
- `validate_data_checksum`: Processes data from a structure using bitwise operations and compares the result with a computed value.
- `validate_data_checksum_2`: Processes data from a different offset in a structure using bitwise operations and compares the result with a computed value.
- `frag_movem_lsr_subq_moveq_move_eor_dbra`: Short code fragment that saves registers on the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with an address, then restores saved registers from the stack, then returns.
- `data_validation_loop`: Executes a series of validation routines in sequence, checking results after each call, and continues processing until all validations pass or an error condition is met.
- `frag_move_clr_rts`: Short code fragment that copies 880 to a fixed memory address, then clears a fixed memory address, then returns.
- `validate_game_state`: Checks a global value against a threshold, then validates input parameters through division operations and comparisons, updating a counter if conditions are met.
- `frag_move_bra`: Short code fragment that copies 880 to a fixed memory address, then jumps to another point in the code.
- `memory_copy_with_check`: Performs a memory copy operation with bounds checking, validates the copied data against a threshold value, and updates a global counter before returning.
- `frag_moveq_bsr_movem_rts`: Short code fragment that loads 255 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bsr_moveq_bra`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 232 to d0, then jumps to another point in the code.
- `copy_configuration_data`: Copies specific data fields from one memory location to another, clearing certain areas before the copy operation and performing two separate copy operations with different source and destination offsets.
- `compare_string_sequences`: Compares character sequences from two buffers, converting lowercase letters to uppercase during comparison.
- `validate_and_copy_data`: Loads data from a global structure, validates it through multiple subroutines, and returns zero if validation passes or an error code if it fails.
- `copy_memory_block_2`: Copies a block of memory from one location to another using a loop that decrements a counter.
- `copy_memory_block_3`: Copies 124 bytes of data from one memory location to another using a loop that decrements a counter, and sets a global flag after completion.
- `process_and_validate_counter`: Loads a value from a global structure, clears it, processes it through another routine, then compares the result with the original value.
- `hash_string_with_conversion`: Processes a string by converting characters to uppercase and computing a hash value using multiplication, addition, and masking operations.
- `frag_movem_moveq_sub_dbra_rts`: Short code fragment that saves registers on the stack, then loads 127 into d7, then loads 0 into d0, then subtracts the memory at a0 (advancing a0) from d0, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `configure_cia_interrupts`: Modifies CIA register values to configure interrupt settings for joystick input.
- `copy_string_with_null_termination`: Copies bytes from a source buffer to a destination buffer if the source byte is non-zero, and terminates the destination with a zero.
- `parse_and_execute_operations`: Parses a data structure and executes conditional operations based on the parsed values.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.

### Info

- `open_library`: Opens the exec library using OldOpenLibrary and calls its version and type functions, returning zero upon completion.

### BBCopy

- `open_and_close_library`: Opens a system library, performs several operations using the library handle, and closes it before returning with either success or error code.
- `write_null_terminated_string`: Measures a null-terminated string and writes it to the stored output handle through DOS Write.
- `check_system_resources`: Checks various system resource conditions by calling multiple routines and testing return values, returning early if any condition fails.
- `check_free_memory_threshold`: compares the remaining free memory, calculated by subtracting a stored initial amount from the value returned by AvailMem, against a stored threshold.
- `frag_movea_move_jsr_beq_moveq_rts_2`: Short code fragment that copies a fixed memory address to a6, then copies 8192 to d0, then copies 65537 to d1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then loads 0 into d0, then returns, then copies 220 to d0, then returns.
- `frag_movea_move_beq_jsr_clr_moveq_rts_4`: Short code fragment that copies a fixed memory address to a6, then copies 8192 to d0, then copies a fixed memory address to d1, then branches if the last result was zero, then copies d1 to a1, then calls another routine, then clears a fixed memory address, then loads 0 into d0, then returns.
- `frag_movea_move_beq_jsr_clr_moveq_rts_6`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to d1, then branches if the last result was zero, then calls another routine, then clears a fixed memory address, then loads 0 into d0, then returns.
- `frag_movea_move_beq_jsr_clr_moveq_rts_7`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to d1, then branches if the last result was zero, then calls another routine, then clears a fixed memory address, then loads 0 into d0, then returns.
- `frag_movea_move_beq_jsr_clr_moveq_rts_8`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to d1, then branches if the last result was zero, then calls another routine, then clears a fixed memory address, then loads 0 into d0, then returns.
- `update_buffer_offset_and_write_2`: Adjusts a global buffer offset or resets it if it exceeds a certain threshold, then calls a DOS write routine and returns a pointer to a global or zero if the written byte count matches the expected offset/limit.
- `read_8k_chunk_from_file_2`: Reads up to 8192 bytes from the input handle through DOS Read, reduces the remaining byte count and returns an error when a short read leaves nothing to copy.
- `open_destination_file_2`: Opens a destination file for writing using dos.Open with specific parameters, storing the result in a global variable and returning zero on success or an error code on failure.
- `open_copy_source_file_2`: Looks up the source file index, then opens the source file through DOS Open, returning an error flag when the file is missing or cannot be opened.
- `read_file_list_entry`: Reads characters from a file one at a time, accumulating them into a buffer until a newline character is encountered, then null-terminates the string and returns control.
- `examine_file_lock_2`: Locks a file, examines its information, unlocks it, and returns the file size when successful, otherwise returning an error code.
- `parse_copy_command_arguments`: Checks the argument count and certain characters, then parses or stores argument fields and returns a flag pointer or an error address.
- `parse_decimal_number_arg`: Parses decimal digits from the start of an argument string up to a newline, accumulating the value and returning it, or the input value unchanged when no digits arepresent.
- `parse_copy_argument`: Processes a command-line argument for a copy operation, handling quoted strings and whitespace termination.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `compare_strings_case_insensitive`: Compares a string against a global string byte by byte, normalizing or converting lowercase or uppercase ASCII characters to a common case before comparison.
- `frag_move_beq_bra_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d7, then branches if the last result was zero, then copies d7 to the memory at a1 (advancing a1), then jumps to another point in the code, then returns.
- `frag_movea_jsr_move_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then calls another routine, then copies d0 to a fixed memory address, then returns.

### Disk-Validator

- `initialize_game_state`: Sets up initial game parameters including screen offsets, counter values, and memory mappings.

### ram-handler

- `frag_ori_movem_movea_move_jsr_suba_jmp`: Short code fragment that merges 12 into d0, then saves registers on the stack, then copies d1 to a0, then copies d2 to a1, then copies d3 to d0, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then subtracts a0 from a0, then jumps to the address in a6.
- `allocate_dos_device_nodes_2`: Allocates two DOS device nodes by calling a dispatch function three times with operation code 28, storing the resulting node pointers into global variables at offsets 600 and 604 of the base structure in a2.
- `allocate_dos_device_nodes`: Allocates two DOS device nodes by calling a dispatch function three times with operation code 28, storing the resulting node pointers into global slots at offsets 628 and 632 of the structure in a2.
- `register_dos_device`: Allocates two DOS device nodes, registers them in global slots at offsets 628 and 632 of the structure in a2, initializes entry fields with type value 2 and the four-byte tag 'DOS', then calls dispatch_event_type_index to look up a command code from an event type index stored at offset 16 of the input structure.
- `read_two_command_words`: Reads two 32-bit words from offsets 16 and 38 of the structure in a1, then calls through a5 twice with command values 48 and 32 respectively, using the table at offset 1776 of a4 for the first call and the pointer at offset 196 of a2 as the table for the second call, before branching back into the main dispatch loop.
- `fetch_two_command_words`: Reads two 32-bit words from offset 16 of the structure in a1, calling through a5 with command code 48 and table base at offset 1152 for the first word, then with command code 32 and table base at offset 196 for the second word, storing the result into offset 38 of the structure in a2.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d3, then copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `draw_two_text_labels`: Reads an index from offset 16 of the structure in a1, uses it to look up two values from tables at offsets 20 and 24 of the structure in a0, then calls through a5 twice with different font sizes (48 and 32) and source pointers (offset 3164 and offset 196 of the structures in a4), passing a value from offset 620 of the structure in a2 as a third argument for the second call, then branches to another routine.
- `draw_pair_of_sprites`: Reads an index from offset 16 of the structure in a1, uses it to look up two entries from tables pointed to by a0 (at offsets 24 and 20 respectively), then calls the routine at a5 twice: first with command 48 and a base address of a4 plus 2240, then with command 32 and a base address loaded from offset 196 of a2.
- `copy_four_table_entries`: Reads a count from offset 16 of the structure in a1, multiplies it by four, then copies four consecutive longwords from the table at a0 into registers d1 through d4 using that value as an index.
- `allocate_and_link_sprite_entry`: Looks up a sprite entry by index (offset 16 of the structure in a1, scaled by 4) into a table at offset 20 of the structure in a0 via a dispatch call with function code 32, stores the returned pointer back to offset 20, and if non-zero performs two more dispatch calls (codes 52 and 36) passing the game object from offset 620 of a2 as an additional argument.
- `frag_move_moveq_movea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then loads 36 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `fetch_two_resource_values`: Reads two 32-bit values from offsets 16 and 38 of the structure pointed to by a1, loads them into d1 and d3 respectively, then calls through a5 twice with different type constants (48 and 32) and resource pointers from offsets 140 and 196 of the base in a2.
- `emit_three_sprite_draw_calls`: Computes an index from a value at offset 604 of a global structure, then makes three dispatch calls via a function pointer in a5 with command codes 32, 48, and 32.
- `dispatch_command_table_entry`: Reads an index from offset 16 of the structure in a1, uses it to fetch three four-byte values from a table pointed to by a0 at offsets computed as index times four, then calls through a5 with command code 48 and a base pointer set to offset 3344 of the structure in a4.
- `draw_two_sprite_sets`: Reads an index from offset 16 of the structure in a1, multiplies it by four, and fetches three longwords from offsets 20, 24, and 28 of the table in a0 using that scaled index.
- `draw_two_sprite_layers`: Reads an index from offset 16 of the structure in a1, multiplies it by four, and uses that as an offset into three parallel tables pointed to by a0 (at offsets 20, 24, and 28) to load sprite parameters.
- `dispatch_sprite_animation_frames`: Reads an animation index from offset 16 of the structure in a1, shifts it left by two for a word-aligned lookup, and loads three consecutive long values from a table at a0 with offsets plus 20, 24, and 28.
- `draw_sprite_and_text_pair`: Reads an index from offset 16 of the structure in a1, looks up a pointer from a table at offset 20 of the structure in a0 (scaled by 4), and calls the function at a5 to draw a sprite at offset 6188 of the structure in a4 with color 32.
- `lookup_event_and_store_result`: Loads the value at offset 16 of the structure in a1 into d1, shifts it left by 2, then reads the longword from offset 20 of the table in a0 at that index.
- `dispatch_event_handler_table`: Reads an event code from a table indexed by a value at offset 16 of a structure, then dispatches through a jump table via two indirect calls through a function pointer in a5.
- `dispatch_event_type_handler`: Reads an event type index from offset 16 of the structure in a1, uses it to look up a handler address from a table at offset 20 of the structure in a0, then calls two dispatch routines via a function pointer in a5 with different parameters (type 48 and type 32) before branching onward.
- `frag_move_moveq_movea_jsr_bra_2`: Short code fragment that copies 202 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_event_type_table`: Reads an event type index from offset 8 of a table pointed to by a2, indexed by a value at offset 16 of the structure in a1, then branches through a jump table to handle the event.
- `check_sprite_and_load_fallback`: Reads a 32-bit value from offset 16 of the structure in a1, shifts it left by 2 to form an index, and loads a longword from that indexed table at offset 20 of the structure in a0.
- `frag_move_moveq_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_movea_jsr_bra_2`: Short code fragment that loads 0 into d3, then loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_event_handler_table_2`: Reads an event code from a table indexed by a value at offset 16 of a structure in a1, then dispatches through a large switch to handle various event types by calling routines via a function pointer in a5.
- `frag_move_moveq_movea_jsr_bra_3`: Short code fragment that copies 209 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_event_type_index`: Reads an event type index from offset 16 of the structure in a1, uses it to look up a command code from a table at offset 8 of the structure in a0 (indexed by four times the type), then dispatches through a chain of comparisons against values 2, 5, 7, 8, 9, 15, and range boundaries at 16 and 24 to branch to the appropriate handler subroutine.
- `dispatch_command_type_branches`: Compares the command type in d1 against values 0, 17 through 23 and branches to the corresponding handler for each; if no match is found it falls through to a default branch.
- `dispatch_command_code_2`: Compares the command code in d1 against values 25 through 34 using a chain of conditional branches, dispatching to different handler subroutines for each matched value.
- `dispatch_command_code`: Compares the command code in d1 against eight specific values (82, 87, 1004 through 1008) using a chain of conditional branches and jumps to one of seven handler routines or a default fallback.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `check_command_123_and_dispatch`: Compares the command value in d1 against 123; if it does not match, branches away.
- `call_handler_and_check_result`: Loads a long from offset 0 of the structure in a1 into d1, sets d0 to 20, loads a pointer from offset 116 of the global base in a2 into a4, then calls through a5.
- `initialize_entity_and_load_resources`: Computes two scaled pointer values stored at offsets 20 and 56 of the structure in a1, sets offset 144 to -1, then calls a handler with command 160 after adjusting a4 by 3700.
- `call_handler_with_offset_476`: Loads three longs from offsets 20, 4, and 8 of the structure in a1 into d3, d2, and d1 respectively, sets d0 to 160, adds 476 (decimal) to a4, then calls through a5.
- `frag_move_lea_jsr_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 160 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `invoke_handler_twice_conditionally`: Loads the long at offset 20 of a1 into d2 and the long at offset 8 into d1, sets d0 to 160, adjusts a4 by 648, and calls through a5.
- `clear_field_and_call_with_offset_2812`: Clears the long at offset 144 of the structure in a1, loads longs from offsets 20 and 8 into d2 and d1, sets d0 to 160, adds 2812 (decimal) to a4, then calls through a5.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_2`: Short code fragment that loads 45 into d1, then copies 160 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `increment_counter_and_initialize_entry`: Increments the long at offset 616 of a2, computes an index from offset 8 of a1 shifted left by 2, stores 2 at offset 176 of a1 and clears offsets 180 through 188.
- `issue_multiple_handler_calls_with_offsets`: Makes six sequential calls through a5, each time setting d0 to 160 and loading different base pointers from the global structure in a2 (offsets -80, 344, 460) or computing an offset from a4.
- `allocate_two_entries_and_dispatch`: Calls through a5 twice to allocate entries from a table: the first call uses command 24 with type 58 and stores the result at offset 12 of a1, defaulting to 1 if zero; the second call uses command 32 with type 47 and stores the result at offset 16 of a1.
- `validate_index_and_jump_via_pointer`: Adds 1 to the long at offset 12 of a1 and compares it with the long at offset 16; if they differ it branches away.
- `frag_move_lsl_moveq_cmp_bne_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_field_and_call_with_offset_172`: Copies the long at offset 16 of the structure in a1 to offset 12, loads the long at offset 8 into d2 and the long at offset 0 into d1, sets d0 to 32, adds 172 (decimal) to a4, then calls through a5.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then jumps to another point in the code.
- `check_type_field_and_set_status`: Tests d1 for zero and branches if so.
- `frag_move_moveq_jmp`: Short code fragment that copies 212 to d1, then copies d1 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_add_move_lsl_bra`: Short code fragment that loads 3 into d1, then adds the memory at a1 to d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies an indexed entry from a0 to the memory at an offset from a2, then jumps to another point in the code.
- `fetch_entry_with_global_offset`: Adds the global long at offset 608 of a2 to 9 and passes the sum as an index with command 20 to a handler called through a5, using the address at offset 134 of a2 in a4.
- `advance_global_index_with_wraparound`: Copies the long at offset 608 of a2 to offset 612, then loads offset 608 into d1, shifts it left by 2, and replaces offset 608 with the long from that indexed position in a table at a0.
- `read_byte_and_validate_range`: Shifts d1 left by 2, reads a byte from the table at a0 at that index into d3, stores it at offset 4 of a1, and writes 210 (decimal) to offset 620 of a2.
- `loop_reading_bytes_and_masking_result`: Copies the long at offset 4 to offset 8, sets a counter at offset 12 to 1, then loops while the counter does not exceed the value at offset 8.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `fetch_entry_and_store_result`: Calls through a5 with command 20 and a4 adjusted by offset 1720, then stores the returned long at offset 8 of a1.
- `fetch_entry_and_check_terminator`: Calls through a5 with d0 set to 68 and a4 adjusted by 428.
- `test_byte_and_call_with_offset_68`: Reads a byte from a table at a0 indexed by the long at offset 20 of the structure in a1 shifted left by 2.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_move_moveq_lea_jsr_tst_bne_jmp_2`: Short code fragment that copies d3 to d2, then copies the memory at an offset from a1 to d1, then loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `initialize_linked_entry_fields`: Reads the long at offset 4 of a table indexed by the field at offset 12 (shifted left by 2) and stores it at offset 16.
- `frag_move_moveq_lea_jsr_tst_bne_jmp_3`: Short code fragment that copies d3 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `resolve_parent_link_and_signal_error`: Loads the long at offset 12 of a1, shifts it left by 2, and copies the long from that indexed position in a table at a0 into offset 16 of a1.
- `copy_parent_link_and_set_fields`: Copies the long at offset 12 of the sub-entry (indexed by the field at offset 16 shifted left by 2) to offset 20 of the parent entry (indexed by the field at offset 12 shifted left by 2).
- `frag_move_lsl_tst_bne_moveq_bra`: Short code fragment that copies d1 to d5, then shifts d5 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1 (4 times in a row), then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `frag_tst_beq_move_lsl_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 495 to d1, then copies d1 to the memory at an offset from a1, then clears the memory at an offset from a1, then clears the memory at an offset from a2, then jumps to another point in the code.
- `compute_fragment_span_and_advance`: Computes the width as the value at offset 32 minus offset 24 plus one and stores it at offset 40, and the height as the value at offset 8 minus offset 36 stored at offset 44 of the structure in a1.
- `allocate_fragment_slot`: Reads the cursor index at offset 20 of the structure in a1, shifts it left by two, and loads a longword from the table in a0 at that computed offset, storing the result into offset 52 of the structure.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares the memory at an offset from a1 with 488, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d1, then jumps to another point in the code.
- `initialize_court_segment_entry`: Stores 488 at offset 56 of the structure in a1, clears the word at index from offset 52 in the table in a0 and sets the adjacent word to 7.
- `advance_cursor_and_check_termination`: Reads a cursor index at offset 20 of the structure in a1, shifts it left by two, stores that same index back into offset 34 of the structure and writes it as a longword into a table pointed to by a0 at the shifted position, then increments a global counter at offset 664 of the structure in a2.
- `clamp_minimum_offset_value`: Stores 493 at offset 32 and 8 at offset 24 of the structure in a1, then computes 493 minus 8 plus 1 (equal to 486) and stores it at offset 40.
- `copy_fragment_and_update_bounds`: Copies the current fragment count from offset 44 to offset 48 of the structure in a1, then if the flag at offset 12 is nonzero computes a destination pointer from offset 20 shifted left by 2 plus offset 24 and a source pointer from offset 4 plus offset 36, stores the source pointer at offset 68, and calls a blitter or copy routine via a5 with a transfer size of 64.
- `advance_fragment_and_update_bounds`: Computes a source pointer by adding offset 36 to offset 4 of the structure in a1, computes a destination pointer from offset 20 shifted left by two plus offset 24, and calls a function via a5 with d0 set to 64 and a4 loaded from a2+624.
- `copy_table_entry`: Copies data from a table to another location using calculated offsets, then clears two longword fields in the destination structure.
- `memory_update_loop`: Updates memory values by copying data from one location to another with offset calculations, then performs conditional updates based on comparisons.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_lsl_moveq_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `restructure_data_values`: Restructures data by copying values between memory locations using calculated offsets and shifting operations to modify addresses.
- `data_restructure`: Reorganizes data by copying values between memory locations using calculated offsets and shifting operations to modify addresses.
- `memory_setup`: Calculates and stores address offsets in a structure, then calls another routine with specific parameters before returning.
- `frag_move_moveq_lea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 124 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `update_memory_values`: Loads several long values from offsets of a structure in a1, performs a memory update operation with specific parameters, and stores one of the loaded values back to the structure before checking a condition and branching.
- `conditional_memory_update`: Performs conditional updates on memory values based on comparisons and logical operations, calling other routines with different parameters.
- `conditional_update`: Performs conditional updates on memory values based on comparisons and logical operations, calling other routines with different parameters depending on conditions.
- `frag_move_lsl_moveq_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 253 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 124 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `conditional_execute`: Loads a long value from an offset of a structure in a1, performs a memory update operation with specific parameters, checks if the loaded value is non-zero and branches to another routine if so, otherwise loads another value from the structure, performs a second memory update operation, and returns with a zero value.
- `compare_and_process`: Compares two long values from offsets of a structure in a1, branches to another routine if they are not equal, otherwise loads a value from an offset, performs a memory update operation with specific parameters, and stores a constant value to a global variable before returning.
- `process_data_structure`: Processes data structure elements through multiple steps including memory lookups, calculations, and conditional branches, performing data transfers between memory locations.
- `complex_data_processing`: Processes data through multiple steps including memory lookups, calculations, and conditional branches, calling several subroutines with varying parameters.
- `allocate_two_buffers_store_pointers`: Computes an index by adding 20 to the structure pointer in a1 and shifting right by 2, stores it at offset 16 of the structure, then calls two allocator routines via function pointer in a5 storing both returned pointers into the structure.
- `check_type_and_set_timer`: Loads the value at offset 8 of the structure in a1 into d1, shifts it left by 2, then compares constant 2 against the longword at offset 8 of the table in a0 indexed by that value; if they differ or the longword at offset 12 is zero, it branches away.
- `frag_move_lsl_moveq_and_tst_beq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 1 into d2, then masks d2 with an indexed entry from a0, then tests d2, then branches if the last result was zero, then copies 222 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_3`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 64 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `decrement_counter_and_copy_entries`: Computes an index from offset 8 of the structure in a1 shifted left by 2, reads a count from offset 16 of the table in a0, decrements it, and stores start/end values into offsets 52 and 56 of the structure.
- `value_validation`: Validates a value against specific thresholds and updates memory locations based on the comparison results before returning.
- `frag_moveq_movea_jsr_move_tst_bne_jmp`: Short code fragment that loads 12 into d1, then loads 36 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies 221 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `data_structure_modification`: Modifies data structures by copying values between memory locations, performing calculations, and calling subroutines with different parameters based on conditions.
- `populate_entry_from_type_table`: Reads a type value from a table indexed by an index in d1 (scaled by 4) via a0, stores it at offset 4 of the output structure in a1, and sets offset 8 to all-ones if the type equals 28 or zero otherwise.
- `check_byte_threshold_and_dispatch`: Tests the longword at offset 8 of the structure in a1, returning if zero.
- `copy_entries_and_check_result`: Loads the value at offset 0 of the structure in a1 into d1, shifts it left by 2, reads a longword from offset 28 of the table in a0 indexed by that value, then calls through a5 with size 72 to copy data to an area at offset -2792 from a4.
- `frag_move_cmp_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `copy_data_when_type_nonzero`: Tests the longword at offset 8 of the structure in a1 and branches away if zero.
- `frag_move_lsl_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 21 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies the memory at an offset from a1 to an indexed entry from a0, then jumps to another point in the code.
- `loop_copy_entries_for_type_34`: Loads the value at offset 0 of the structure in a1, shifts it left by 2, and compares constant 34 against the longword at offset 8 of the table in a0; if they differ it branches away.
- `frag_moveq_add_movea_jsr_jmp`: Short code fragment that loads 6 into d1, then adds the memory at an offset from a2 to d1, then loads 72 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then loads 255 into d1, then jumps to the address in a6.
- `memory_initialization`: Initializes memory values by copying data from one location to another using offset calculations, then calls a subroutine with specific parameters before returning.
- `frag_move_lsl_clr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then clears the memory at an offset from a2, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `process_memory_entries`: Processes memory entries using shift operations and conditional jumps to handle different data paths based on comparison results.
- `frag_tst_bne_move_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then copies the memory at an offset from a2 to d1, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_chain_until_zero_or_match`: Loads the value at offset 4 of the structure in a1 into d1, shifts it left by 2, then reads the longword from the table in a0 at that index and stores it back into offset 4.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to the address in a6.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_chain_check_sentinel_values`: Loads the value at offset 8 of the structure in a1, shifts it left by 2, reads the longword from the table in a0 at that index, and stores it back into offset 8.
- `frag_moveq_lea_jsr_move_tst_bne_jmp`: Short code fragment that loads 7 into d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `allocate_and_store_linked_entry`: Calls through a5 with size 60 using the pointer at offset 56 of a2 as source, stores the result into offset 48 of the structure in a1.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_add_lsr_bra`: Short code fragment that copies 600 to d1, then adds a2 to d1, then shifts d1 right by 2, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_linked_list_to_terminal`: Loops by reading the longword at offset 4 of the structure in a1 as an index into the table in a0, storing it back into offset 4, then comparing the value at offset 0 against the indexed entry; repeats until they match or the entry is zero.
- `copy_table_entry_to_secondary_index`: Loads the value at offset 0 of the structure in a1 into d1 and shifts it left by 2, then loads the value at offset 4 into d2 and also shifts it left by 2.
- `update_pointer_values`: Updates pointer values by shifting and adding register contents, then performs a memory copy operation using a library routine.

### Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:chipkiller

- `initialize_memory_blocks`: Allocates memory blocks based on size values from a table, stores pointers to these blocks in a global structure, and handles relocation operations for executable code sections.
- `frag_tst_beq_addq_moveq_rts`: Short code fragment that tests d5, then branches if the last result was zero, then adds 1 to d6, then loads 1 into d5, then returns.
- `decrement_loop`: Performs a loop decrementing a counter in a register until it reaches zero, using a branch instruction that jumps back to an earlier point in the routine.
- `decompress_back_reference_stream`: Decodes a packed byte stream by reading control values that either copy literal bytes or repeat earlier output with a length and offset from the stream.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_subq_lsr_roxl_bne_move_dbra`: Short code fragment that loads 0 into d1, then subtracts 1 from d0, then shifts d5 right by 1, then rotates d1 left through the extend flag by 1, then subtracts 1 from d7, then branches if the last result was not zero, then copies 32 to d7, then copies the memory just below a0 (moving a0 down) to d5, then loops back while counting down d0, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (movep.w, ext.w, or.b) and then falls through into the code that follows, with no return of its own.

### Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:Great_Courts_II

- `initialize_system_components`: Initializes system libraries, allocates memory, opens files, and sets up graphics data structures during program startup.
- `process_message_queue`: Initializes a task structure and processes messages from a message port, updating the task's successor node and handling message retrieval when the queue is not empty.
- `examine_file_lock_3`: Locks a file using a specified path and file mode, examines the file information block, unlocks the file, and returns the file size along with the lock handle.
- `parse_data_structure`: Parses a data structure starting at a specific address, performs arithmetic operations on values, and updates memory locations based on byte values read from the structure.

### Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:intro

- `initialize_graphics`: Sets up graphics data by copying a block of memory from a source table to a destination buffer, then performs bit manipulation and conditional operations on a counter variable while storing results into another memory area.
- `shift_and_store_value`: Shifts a value right by one bit, stores the result in memory, and performs bit manipulation operations while managing a counter variable.
- `shift_and_count`: Shifts a value right by one bit and decrements a counter until it reaches zero, calling another routine when the shifted value becomes zero, then returns.

### Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_dma_interrupts_and_install_handlers`: Saves DMACON and INTENA values, disables all DMA and interrupts, installs level-3 and trap-0 vectors, calls trap 0, restores the vector, restores DMA and interrupt registers, sets CIAA bit 1 and returns zero in d0.
- `frag_movem_bsr_jmp`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `initialize_sprite_tables`: Clears a memory region from a global variable to another, initializes sprite position values in a table, and sets up multiple sprite-related data structures with specific patterns and offsets.
- `wait_for_vertical_blank_and_chain_copper`: Polls the vertical position register until a specific bit pattern appears, then installs copper list pointers and starts the copper, followed by decrementing several byte counters before returning.
- `process_keyboard_input`: Reads a byte from the keyboard serial register and compares it with a global variable, updating a table of values based on the comparison results.
- `render_menu_entry_value_as_text`: Computes a screen address from an entry index multiplied by eight hundred sixty-four, then writes the entry's value as decimal digits or the words on or off via a character output routine.
- `build_copper_list_and_clear_play_area`: Writes a copper list of bitplane pointers and wait instructions, sets the copper list and sprite pointers, then fills a twenty by forty character area with a specified character and advances the screen pointer.
- `copy_character_glyph_column_to_screen`: Scans a byte table for a specific value, then copies seven bytes from the found entry into offsets of a buffer, advancing the buffer pointer by one byte.
- `scroll_tilemap_rows_by_two`: Advances two row indices in memory with wrapping at 180, then copies 56 words from two source rows into two destination row buffers.
- `toggle_palette_and_blit_water_ripple`: Flips color bytes in memory, programs the blitter to draw 23 ripple bands into the copper list, and advances a scrolling text pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_function_via_pointer`: Calls a function through a pointer stored at offset -222 from the base register and tests the returned byte for zero, branching if it is nonzero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_jsr_move_moveq_jmp`: Short code fragment that copies 5120 to a6, then calls another routine, then copies an address to d1, then loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_hardware_state_and_invoke_trap`: Calls a function through a pointer at offset -222 from the base register, then saves the DMA control and interrupt enable registers with bit 15 set into global storage.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_hardware_state_and_invoke_trap_2`: Saves the DMA control and interrupt enable registers with bit 15 set into global storage, disables all DMA and interrupts, then sets interrupts to mask 49192.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `test_condition_flags_and_branch`: Tests whether the zero flag is set while both the overflow and carry flags are clear, branching on that combined condition.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_only_nop_padding`: The entire range consists of sixty-three repeated ori.b #0,d0 instructions, each a no-op that leaves d0 unchanged; this is padding or filler data rather than executable logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:intro#unpacked

- `initialize_hardware_and_interrupts`: Sets up DMA and interrupt controllers by enabling specific bits in their control registers, saves current register values to global variables, and installs copper list pointers before returning.
- `wait_for_vertical_blank`: Polls the vertical position register until specific bit patterns appear, then returns without installing copper lists or starting the copper.
- `update_menu_entries`: Processes menu entry values based on keyboard input, updating counters and handling conditional logic for each entry in a table until reaching a termination marker.
- `render_menu_entry_value_as_text_2`: Converts a numeric value into decimal digits and writes them to a display buffer using a character output routine, handling special cases for values -1 and -2 by calling different sequences.
- `build_copper_list_and_clear_play_area_2`: Writes a copper list with bitplane pointers and wait instructions, sets copper list addresses, fills a character area with a specified character, and advances the screen pointer.
- `copy_character_glyph_column_to_screen_2`: Scans a byte table for a specific value and copies seven bytes from a matching entry into offsets of a buffer, advancing the buffer pointer by one position after each copy.
- `scroll_tilemap_rows_by_two_2`: Advances two row indices in memory with wrapping at 180, then copies 56 words from two source rows into corresponding destination row buffers.
- `toggle_palette_and_blit_water_ripple_2`: Flips color bytes in memory, then programs the blitter to draw 23 ripple bands into the copper list and advances a scrolling text pointer.

### Great Courts 2 (1990)(UBI Soft)[cr Angels - Defjam].adf:code.tos (raw code file, load address unknown)

- `initialize_game_hardware`: Reads the vertical position register, stores a word from register D1 into a global variable, then calls multiple initialization routines.
- `frag_bsr_sf_bra`: Short code fragment that calls another routine (5 times in a row), then clears a fixed memory address, then jumps to another point in the code.
- `process_game_state_2`: Calls multiple routines in sequence, checks conditions involving global variables, and manages a counter with specific operations before calling additional routines.
- `handle_video_setup`: Calls several routines sequentially, loads an address into a4 register, checks a global flag, and performs conditional branching based on that flag before calling more routines.
- `update_movement_counter_3`: Updates a movement counter based on conditional checks of a word value and flag bits, increments or decrements related counters, and manages state flags.
- `initialize_graphics_data`: Sets up multiple graphics structure pointers and their associated values based on a condition check against a global variable, then returns.
- `clear_and_update_positions`: Clears three longword values in memory starting at a0, reads a word from a4, negates it, and updates two graphics structures with the negated value.
- `copy_saved_positions`: Copies saved position values from memory locations pointed to by a5 into global variables, then returns.
- `initialize_character_data`: Initializes character-specific data structures based on a global variable's value, copying data from tables and setting up pointers, then performs several memory operations and loop iterations to configure game state variables.
- `initialize_structures`: Initializes a series of data structures by copying values from a source table to destination addresses, then returns.
- `frag_movea_jmp`: Short code fragment that copies the memory at an offset from a5 to a0, then jumps to the address in a0.
- `initialize_display_3`: Sets a global variable to 1, loads a pointer from a table into a register, calls multiple routines sequentially, and updates a global variable with a fixed value before branching back to itself.
- `frag_movea_lea_tst_beq_moveq_bsr_move_r`: Short code fragment that copies a location in the code to a0, then loads the address of a location in the code into a1, then tests the memory at an offset from a1, then branches if the last result was zero, then loads 1 into d7, then calls another routine, then copies d0 to a1, then copies a location in the code to the memory at an offset from a1 (2 times in a row), then returns.
- `initialize_sprite_data`: Loads object pointers from memory, initializes a global variable with a fixed value, and processes sprite-related data based on conditional checks before returning.
- `frag_movea_moveq_bsr_sub_move_rts`: Short code fragment that copies a location in the code to a0, then loads 1 into d7, then calls another routine, then subtracts a0 from d0, then copies a location in the code to a3, then copies d0 to the memory at an offset from a3, then returns.
- `process_game_state_3`: Checks game state conditions and manages a counter with specific operations before calling other routines, then returns.
- `frag_bsr_tst_bmi_movea_moveq_move_lea_b`: Short code fragment that calls another routine, then tests d0, then branches if the last result was negative, then copies a location in the code to a0, then loads 1 into d7, then calls another routine (2 times in a row), then copies 5908 to a fixed memory address, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_movea_moveq_bsr_move_lea_bra`: Short code fragment that copies a location in the code to a0, then loads 1 into d7, then calls another routine (2 times in a row), then copies 5908 to a fixed memory address, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_movea_moveq_bsr_move_lea_bra_2`: Short code fragment that copies a location in the code to a0, then loads 1 into d7, then calls another routine, then copies 5908 to a fixed memory address, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `initialize_text_rendering`: Sets up text rendering parameters by loading object pointers, calling geometry calculation routines, and configuring global variables with fixed values before branching to a text drawing routine.
- `calculate_text_bounds`: Processes text geometry data by calculating horizontal and vertical bounds based on input bytes, storing results in a structure at offset 34 of a data structure.
- `render_text_lines`: Iterates through a sequence of text lines, calling rendering routines for each line while updating counters and advancing through memory until encountering a termination mark.
- `update_object_state`: Updates object state based on conditional checks and increments/decrements a global counter, then branches back to itself for continued processing.
- `clear_and_build_navigation_table`: Initializes entries in a navigation table by clearing them, then builds entries based on object properties through multiple iterations, storing results in the table.
- `build_navigation_table`: Initializes a navigation table by clearing its entries, then builds entries based on object properties and conditional checks, storing results in memory.
- `frag_movea_moveq_bsr_move_lea_bra_3`: Short code fragment that copies a location in the code to a0, then loads 1 into d7, then calls another routine (2 times in a row), then copies 2600 to a fixed memory address, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `set_sprite_flags`: Sets sprite visibility flags in a data structure based on boolean conditions from specific offsets of another data structure, writing either 65535 or 1 to a word offset 42 of the target structure.
- `process_object_animation`: Processes object animation states by updating counters, checking conditions, and calling coordinate processing routines based on animation type.
- `setup_coordinate_data`: Loads coordinate data from memory locations, processes it through a subroutine, and stores the result in a global variable while setting up pointer values for further processing.
- `process_animation_frame`: Processes animation frame data by incrementing a counter, checking conditions, and calling various coordinate processing routines based on the current state and object properties.
- `copy_and_process_object_coordinates`: Copies object coordinate data between memory locations using multiple subroutines, sets termination markers, and processes coordinate values with arithmetic operations.
- `update_animation_state`: Checks animation state conditions and updates animation data pointers when specific conditions are met, otherwise returns immediately.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies 198 to d7, then copies the memory at a1 to d6, then copies the memory at a0 to the memory at a1 (advancing a1), then copies d6 to the memory at a0 (advancing a0), then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `calculate_position_offset`: Calculates a position offset by doubling a counter until it reaches or exceeds a target value, then computes and stores the difference in memory.
- `update_object_flags`: Processes object data in a linked list, setting specific flags based on conditions and writing coordinate values to a buffer.
- `update_player_animation_state`: Updates animation state for three players based on game mode, comparing current frame counters against target values and calling an external routine when thresholds are reached.
- `frag_lea_moveq_move_cmp_beq_subq_lsl_mo`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a location in the code into a0, then loads 0 into d0, then copies the memory at an offset from a5 to d0, then compares d0 with 0, then branches if the last result was zero, then subtracts 1 from d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `find_object_by_id`: Searches through a linked list of objects for one matching a specific ID, returning a pointer to the found object or -1 if not found.
- `find_object_by_type`: Searches through a linked list of objects for one matching a specific type ID, returning a pointer to the found object or -1 if not found.
- `process_sprite_geometries`: Processes multiple sprite geometry data structures by calculating bounds and calling a routine to manage sprite-related calculations, handling different data sets with varying parameters.
- `process_sprite_geometry_data`: Processes sprite geometry data by calculating bounds, handling multiple data structures, and calling routines to manage sprite-related calculations with loop control.
- `frag_cmp_addq_bne_rts`: Short code fragment that compares d0 with the memory at a0, then adds 2 to a0, then branches if the last result was not zero, then adds 2 to a0, then returns.
- `frag_movea_moveq_bsr_move_lea_bra_4`: Short code fragment that copies a location in the code to a0, then loads 1 into d7, then calls another routine (2 times in a row), then copies 2600 to a fixed memory address, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_movea_moveq_bsr_move_lea_bra_5`: Short code fragment that copies a location in the code to a0, then loads 1 into d7, then calls another routine (2 times in a row), then copies 2600 to a fixed memory address, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_movea_moveq_bsr_move_lea_bra_6`: Short code fragment that copies a location in the code to a0, then loads 1 into d7, then calls another routine (2 times in a row), then copies 2600 to a fixed memory address, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `update_object_pointers`: Loads object pointers from memory and stores them in global variables, performing conditional operations based on object data.
- `initialize_display_hardware`: Sets up display hardware by configuring color registers, disabling interrupts, and setting up DMA channels while managing a counter variable.
- `format_coordinate_values`: Calculates coordinate values using division operations and stores the results as ASCII characters in a buffer.
- `validate_string_data`: Performs bitwise operations on data from two memory locations, then compares the results with values from another location.
- `frag_movea_moveq_bsr_move_lea_bra_7`: Short code fragment that copies a location in the code to a0, then loads 1 into d7, then calls another routine, then copies 5908 to a fixed memory address, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_movea_moveq_bsr_move_lea_bra_8`: Short code fragment that copies a location in the code to a0, then loads 1 into d7, then calls another routine (2 times in a row), then copies 5908 to a fixed memory address, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `initialize_and_process`: Initializes a counter and processes data through a loop, updating a global variable and calling another routine multiple times before returning.
- `process_sprite_coordinates_3`: Processes sprite coordinate data by reading values from multiple tables, performing division operations on them, and storing results back to memory locations.
- `process_coordinate_division`: Performs division operations on coordinate values, handles string formatting for display, and manages sprite boundary calculations based on input data.
- `copy_animation_pointers`: Copies animation data pointers from four different memory locations into global variables, then returns.
- `configure_sprite_parameters`: Configures sprite-related parameters by setting up pointers, calling initialization routines, and managing hardware register values for display operations.
- `process_coordinate_sequence`: Processes a sequence of coordinate pairs from a table by updating counters and advancing through memory until encountering a termination marker, then returns.
- `count_and_store_entries`: Counts entries in data structures using subroutines, stores results in global variables, and updates table values based on object properties and conditions.
- `update_sprite_data`: Processes sprite-related data by loading pointers, performing arithmetic operations on coordinates, and updating table entries based on conditions.
- `process_coordinate_data`: Iterates through coordinate data entries, performs arithmetic operations on values, and updates multiple global variables based on conditions.
- `calculate_sprite_coordinates`: Calculates sprite coordinates by processing a sequence of values from a table, updating counters and memory locations, performing arithmetic operations, and storing results in specific memory offsets.
- `validate_and_normalize_coordinates`: Validates coordinate data against conditions, normalizes values through arithmetic operations, and updates multiple data fields including position and weight values.
- `process_condition_based_operations`: Checks specific conditions in a data structure, performs arithmetic operations on coordinate values, and updates table entries based on comparison results.
- `frag_lea_moveq_movea_cmpi_bne_movem_bsr`: Short code fragment that loads the address of a location in the code into a0, then loads 3 into d7, then copies the memory at a0 (advancing a0) to a5, then compares the memory at an offset from a5 with 3, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then loops back while counting down d7, then returns.
- `calculate_and_store_weighted_values`: Processes data through arithmetic operations including shifts and multiplications, storing results in tables with conditional logic based on input values.
- `calculate_weighted_values`: Processes data through multiple arithmetic operations including shifts, multiplications, and divisions, storing results in a table.
- `initialize_character_entries`: Initializes character-related data by calling a routine for each entry in a table, storing results from function calls into global variables, and performs conditional operations based on entry values.
- `frag_lea_move_bsr_movea_bra`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to d7, then calls another routine, then copies d0 to a6, then jumps to another point in the code.
- `initialize_game_state_5`: Initializes game state variables by setting up structure data, copying object fields, loading object pointers, and updating sprite bounds.
- `initialize_structure_data`: Initializes a structure with default values, then copies specific fields from objects in a linked list to the structure.
- `load_object_pointers`: Loads object pointers from memory and stores them in global variables, performing conditional operations based on object data.
- `update_sprite_bounds`: Calculates and stores sprite boundary coordinates based on input data, updating values in a structure while processing multiple sprite-related operations.
- `find_entry_by_condition`: Searches through a data structure starting at address in a0, comparing a value at offset 10 with input d7.
- `count_entries`: Counts entries in a data structure while skipping those with negative values at offset 42, returning the difference between initial and final counters.
- `process_coordinates`: Processes a sequence of coordinate pairs from a table, updating a counter and advancing through memory until encountering a termination marker.
- `calculate_sprite_bounds`: Processes sprite geometry data by calculating horizontal and vertical bounds based on input bytes, storing results in a structure at offset 32 and 34.
- `process_sprite_geometry_2`: Processes sprite geometry data by performing multiplication operations on coordinates, storing results in memory locations, and continuing until a termination condition is met.
- `geometry_calculation_loop`: Processes sprite geometry data by performing multiplication operations on coordinates, storing results in memory locations, and continuing execution in a loop until a zero condition is met.
- `validate_and_advance`: Performs arithmetic on coordinate values, validates results against bounds, and advances a pointer through a data structure until a zero value is found.
- `frag_lea_moveq_move_lsr_addx_dbra_rts`: Short code fragment that loads the address of a location in the code into a3, then loads 0 into d0, then loads 8 into d1, then copies the memory at an offset from a1 to d2, then loads 3 into d7, then shifts d2 right by d1, then adds d0 and the extend flag to d0, then loops back while counting down d7, then copies an indexed entry from a3 to d0, then returns.
- `frag_movem_movea_bsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `execute_function_table_entry`: Uses a function pointer table to execute a function based on an index from a data structure, then advances the data pointer by a value stored in the structure and continues processing until end marker is encountered.
- `update_sprite_coordinates`: Processes sprite position coordinates by adjusting them based on screen boundaries and table lookups, then stores the resulting values into memory locations.
- `process_sprite_position`: Adjusts sprite coordinates based on screen boundaries and table lookups, then stores the resulting values into a structure.
- `process_sprite_position_data`: Processes sprite position data by reading coordinate pairs, applying transformations based on screen boundaries, and storing the resulting values into a global coordinate structure.
- `process_sprite_geometry`: Processes sprite geometry data by calculating transformed coordinates, applying boundary checks, and storing intermediate results in a global structure.
- `calculate_collision_bounds_2`: Loads data from global variables, performs arithmetic operations on coordinates, and jumps to a calculated address based on the results.
- `process_string_data_2`: Copies character data from a source buffer to a destination while skipping certain values based on sign tests, and continues processing until end marker.
- `frag_tst_bpl_move_bra_bsr`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not negative, then copies 3 to d7, then jumps to another point in the code, then copies 1 to d7, then calls another routine, then jumps to another point in the code.
- `calculate_collision_bounds`: Calculates bounding coordinates for collision geometry by adding offsets from multiple data sources and stores the result in a global variable.
- `frag_lea_movea_move_moveq_movem_bra`: Short code fragment that loads the address of a location in the code into a6, then copies a location in the code to a5, then copies 3 to the memory at an offset from a6, then loads 0 into d0, then loads 0 into d1, then copies 351 to d2, then copies 239 to d3, then copies several registers to or from memory, then jumps to another point in the code (2 times in a row).
- `calculate_text_rendering_coordinates`: Calculates text rendering coordinates by processing character data from a buffer, performing arithmetic operations on input values, and storing the results in a global coordinate structure.
- `process_object_data`: Processes object data by loading pointers from memory, testing conditions based on object state, and updating object properties through conditional operations.
- `frag_tst_beq_move_movea_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a location in the code to d1, then branches if the last result was zero, then copies a location in the code to a6, then jumps to another point in the code.
- `collision_data_processing`: Processes collision detection data by comparing values with thresholds, handling conditional branches based on comparison results, and calling various routines to set up collision geometry parameters.
- `process_input_buffer`: Processes input bytes from a table, writing them to a buffer with specific formatting and handling special control characters like newline, backspace, and escape.
- `frag_movem_moveq_cmpi_beq_addq_bra_rts`: Short code fragment that saves registers on the stack, then loads 0 into d5, then compares the memory at a0 (advancing a0) with 124, then branches if the last result was zero, then adds 1 to d5, then jumps to another point in the code, then restores saved registers from the stack, then returns.
- `calculate_collision_geometry`: Calculates collision geometry by processing vertex positions, applying transformations, and configuring graphics hardware registers with calculated coordinates from input parameters.
- `frag_move_rts`: Short code fragment that copies 124 to the memory at a0, then copies 0 to the memory at an offset from a0, then returns.
- `frag_movem_lea_moveq_bsr_exg_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads 8 into d7, then calls another routine, then exchanges a1 and a0, then copies 46 to the memory at a1 (advancing a1), then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then copies d6 to d7, then calls another routine, then copies several registers to or from memory, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then calls another routine, then copies several registers to or from memory, then calls another routine, then restores saved registers from the stack, then returns.
- `convert_coordinate`: Performs arithmetic operations on input d7 to convert it into two 16-bit values representing coordinates, with specific multiplication and addition constants applied to different parts of the input.
- `frag_lea_bsr_move_sub_asr_moveq_movem_b`: Short code fragment that loads the address of a location in the code into a6, then calls another routine, then copies 352 to d0, then subtracts d5 from d0, then shifts d0 right by 1, then loads 4 into d1, then copies several registers to or from memory, then jumps to another point in the code.
- `process_string_coordinate_conversion`: Processes string coordinate conversion by copying character data from a source buffer to a destination, performing arithmetic operations on input values, and storing results in a global coordinate structure.
- `calculate_rendering_coordinates`: Calculates rendering coordinates by processing input values through arithmetic operations, storing intermediate results in a global coordinate structure, and calling subsequent rendering routines.
- `initialize_and_clear`: Sets up a memory area by calling another routine, then writes a zero byte to a calculated address before returning.
- `validate_file_path`: Checks a global variable for zero value, calls another routine if not zero, then performs file path validation using OS library calls and returns appropriate status codes.
- `process_coordinates_2`: Loads a long value from a global variable, stores it at offset 0 of memory, adds a constant to it, and stores the result at offset 4.
- `handle_resource_operation`: Checks a global flag and performs resource allocation or deallocation operations using OS library calls, returning different values based on success or failure of these operations.
- `frag_lea_move_moveq_movem_bra`: Short code fragment that loads the address of a location in the code into a6, then copies 3 to the memory at an offset from a6, then loads 0 into d0, then loads 0 into d1, then copies 351 to d2, then copies 239 to d3, then copies several registers to or from memory, then jumps to another point in the code (2 times in a row).
- `copy_word_table`: Copies 32 words from source pointer in a0 to two destinations: a global variable plus an offset and a fixed table, advancing both destination pointers and the source pointer each iteration for 32 times.
- `copy_word_table_32_entries`: Copies 32 16-bit words from source pointer in a0 to consecutive 32-bit slots in memory starting at a global variable plus an offset, writing each source word into the even bytes of each slot for 32 times.
- `frag_bsr_bra_3`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr_lea_movea_move_bra`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then copies the memory at an offset from a0 to a0, then calls another routine, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to a fixed memory address, then jumps to another point in the code.
- `normalize_word_table`: Processes 32 words from two memory locations, applying bit masking and subtraction operations to each word, then stores the results back.
- `compare_and_modify_words`: Compares corresponding words from two memory regions, applies bit operations and arithmetic adjustments based on differences, then stores modified values back to the first region.
- `setup_and_execute`: Saves register contents to the stack, sets a global variable to the value in a0, calls several routines, then performs a lookup operation using a computed index before calling another routine and restoring registers.
- `process_game_state`: Checks multiple conditions involving global variables and memory offsets, updates specific bytes in a data structure, and performs arithmetic operations on coordinate values before returning.
- `update_ball_position`: Updates ball position and related properties based on game state and calculations involving table lookups and conditional logic, then stores the results in a structure.
- `update_game_object`: Processes input coordinate values by performing arithmetic operations, handles negative values, and stores computed results in memory locations with conditional branching.
- `update_movement_counter`: Updates a movement counter based on conditional checks of a word value and flag bits, increments or decrements related counters, and manages state transitions using global variables.
- `clear_and_set_flags`: Clears multiple global variables and sets specific flags in memory, then calls another routine to clear a table of bytes.
- `sum_and_check_bits`: Calculates a sum of words from two memory regions, tests the least significant bit of the result, and calls another routine if the bit is set.
- `handle_counter_state`: Increments a counter value, performs bit manipulation on a flag byte, and divides another value by three when conditions are met.
- `negate_and_check_pointers`: Iterates through a table of pointers, negates the value at offset 4 of each non-null pointer, and sets a global byte to 255.
- `increment_and_divide`: Increments a value at a memory location, compares it with a constant, and if less than or equal, divides another value by three and stores the result back.
- `update_counter_and_position`: Updates a counter variable and handles position calculations based on comparison results, with conditional logic for different states.
- `update_render_data`: Updates render data by copying register values to memory locations at calculated offsets, incrementing a counter, and handling conditional rendering based on the counter value.
- `sort_and_swap_data`: Sorts data in memory by comparing pairs of values and swapping them when necessary, repeating this process until no more swaps occur.
- `initialize_render_data_2`: Copies data from memory locations to various global variables, calls another routine for processing, and handles conditional rendering based on flags.
- `initialize_render_data`: Calculates rendering coordinates and initializes multiple data fields in a structure, including position values and flags.
- `frag_lea_suba_move_bra`: Short code fragment that loads the address of a location in the code into a6, then subtracts a4 from a4, then copies 2826 to a fixed memory address, then jumps to another point in the code.
- `loop_coordinate_processing`: Iterates through a coordinate data structure, performing arithmetic operations on values and calling multiple routines to process loop coordinates with different parameters.
- `frag_cmpi_bne_move_bsr_lea_clr_st_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then copies a location in the code to a fixed memory address, then copies 3 to a fixed memory address, then calls another routine, then loads the address of a location in the code into a6, then clears the memory at an offset from a6, then sets a fixed memory address to all ones, then returns.
- `configure_audio_dma_2`: Checks global variable values against constants, tests a flag byte, and configures audio DMA settings by copying data to registers and enabling channels.
- `setup_audio_parameters`: Compares values with global variables, performs arithmetic operations on coordinates, and sets up audio parameters for DMA channel configuration.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then copies 14 to a fixed memory address, then copies 12 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_movea_adda_movem_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a0 to a2, then adds the memory at an offset from a0 to a2, then copies several registers to or from memory, then jumps to another point in the code.
- `format_string_data`: Copies word values from source buffers to a destination buffer, adds null terminators, and calls another routine to process the formatted data.
- `process_loop_coordinates`: Processes loop coordinates by calling various coordinate processing routines with different parameters, storing results in a global coordinate structure, and performing arithmetic operations on input values.
- `process_loop`: Processes a counted loop of word values from a buffer, updating global variables with results from another routine, and increments a counter in a global variable.
- `frag_lea_move_add_moveq_bra`: Short code fragment that loads the address of a location in the code into a6, then copies a location in the code to d7, then adds d7 to d7, then copies an indexed entry from a0 to d4, then loads 0 into d7, then jumps to another point in the code.
- `frag_lea_move_moveq_bra`: Short code fragment that loads the address of a location in the code into a6, then copies the memory at an offset from a0 to d4, then loads 0 into d7, then jumps to another point in the code.
- `process_sprite_coordinates_2`: Adjusts sprite position coordinates based on screen boundaries and table lookups, then stores the resulting values into memory locations.
- `calculate_and_store_values`: Performs arithmetic operations on input values, compares them with thresholds, and stores computed results in memory locations.
- `frag_bsr_bra_4`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr`: Short code fragment that calls another routine.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `wait_for_vposr_match`: Spins in a loop waiting for the VPOSR hardware register to match a calculated value derived from two bytes in RAM.
- `frag_movem_lea_moveq_move_lsl_bra`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then loads 0 into d1, then copies the memory at an offset from a6 to d1, then shifts d1 left by 8, then jumps to another point in the code.
- `frag_lea_sub_bmi_bra_bsr_tst_beq_dbra_r`: Short code fragment that loads the address of a location in the code into a6, then subtracts the memory at an offset from a6 from d7, then branches if the last result was negative, then jumps to another point in the code, then calls another routine, then tests the memory at an offset from a1, then branches if the last result was zero, then calls another routine, then loops back while counting down d7, then returns.
- `frag_subq_bsr_dbra_rts`: Short code fragment that subtracts 1 from d7, then calls another routine (2 times in a row), then loops back while counting down d7, then returns.
- `setup_interrupts_and_timers`: Configures interrupt settings, timer registers, and enables interrupts while waiting for a specific bit condition.
- `frag_tst_beq_sf_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `swap_and_copy_data`: Swaps data between two memory regions and copies specific register values to global variables.
- `free_memory_blocks`: Reads a counter from global memory, clears it, then iterates through a table calling FreeMem for each entry.
- `open_system_libraries`: Checks a global variable for zero, and if non-zero, opens three system libraries using the exec library functions and stores their handles in global variables.
- `frag_tst_beq_movea_jsr_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a6, then copies a location in the code to a1, then calls another routine, then copies a location in the code to a1, then calls another routine, then copies a location in the code to a1, then jumps to another point in the code.
- `frag_rts_tst_beq_movea_jmp`: Short code fragment that returns, then tests a fixed memory address, then branches if the last result was zero, then copies a location in the code to a6, then jumps to another point in the code.
- `frag_rts_tst_beq_movea_jmp_2`: Short code fragment that returns, then tests a fixed memory address, then branches if the last result was zero, then copies a location in the code to a6, then jumps to another point in the code.
- `initialize_and_setup`: Checks a global variable for zero, and if non-zero, calls routines to set up resources, performs memory operations, and sets a global byte based on the result of a library call.
- `frag_tst_beq_movea_lea_move_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a location in the code to a3, then loads the address of a fixed memory address into a4, then copies the memory at an offset from a3 to the memory at an offset from a4, then clears the memory at an offset from a4, then copies 32864 to a fixed memory address, then returns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a0 to d7, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then copies d0 to the memory at an offset from a0, then returns.
- `load_resource_files`: Loads multiple resource files by calling routines with different parameters, stores file handles in global variables, and updates memory locations with calculated values from data tables.
- `setup_game_resources`: Initializes game resource pointers, calls another routine to process data, and updates global variables with values from a table.
- `setup_display_resources`: Configures display resources by initializing multiple data structures with specific values, setting up hardware registers including COLOR00, and managing sprite data through a series of subroutine calls.
- `copy_coordinate_chunks`: Copies coordinate data in chunks of varying sizes from multiple source locations to corresponding destination locations using a common copy routine, handling alignment and size adjustments for each chunk.
- `initialize_game_state_3`: Copies coordinate data between multiple memory locations using a helper routine, then configures display interrupt settings and initializes game hardware registers including video timing and CIA serial data.
- `copy_coordinates_2`: Copies coordinate data from one memory location to another, processing data in chunks of different sizes based on input length and alignment.
- `copy_coordinate_data`: Copies coordinate information from predefined source locations to offsets within a game object structure, processing data in chunks of specific sizes using a copy helper routine.
- `copy_coordinate_data_2`: Copies coordinate data from one memory location to another, processing data in chunks of different sizes based on input length and alignment, and handles remainder bytes when the data is not aligned to 32-bit boundaries.
- `calculate_memory_requirements`: Determines memory availability using system calls, calculates various memory offsets based on available space, and stores calculated values in global variables for different game components.
- `reset_player_state`: Iterates through a table of pointers, clearing specific bytes in each structure and zeroing referenced pointers.
- `update_ball_position_2`: Updates ball position and related properties based on game state and calculations involving table lookups and conditional logic, then stores.
- `frag_move_bsr_bra`: Short code fragment that copies 2826 to a fixed memory address, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_lea_move_sf_rts`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a1, then copies 0 to the memory at an offset from a1 (3 times in a row), then clears the memory at an offset from a1, then returns.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 360 to d7, then jumps to another point in the code.
- `frag_lea_move_moveq_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a0 to d6, then loads 8 into d7, then calls another routine, then copies d6 to the memory at an offset from a0, then returns.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a location in the code into a0, then copies 110 to d7, then jumps to another point in the code.
- `update_animation_pointers`: Copies animation data pointers from multiple source locations into a game object's memory structure, then branches to another routine to process coordinate division operations.
- `copy_animation_data`: Copies animation-related data pointers from four different memory locations into global variables, then returns.
- `update_coordinates`: Processes coordinate data by iterating through a loop, updating position values and handling conditional branches based on comparison results.
- `initialize_collision_data_2`: Loads coordinate and bit flag data from multiple tables based on index values, performs arithmetic operations on coordinates, and stores the results to a global structure.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 27396 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies a location in the code to a fixed memory address, then returns.
- `setup_interrupt_handler`: Configures interrupt handling by setting up register values for the custom hardware, storing global variables, and updating interrupt enable flags.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a4, then copies 8 to the memory at an offset from a4, then copies a location in the code to a fixed memory address, then copies 32776 to the memory at an offset from a4, then returns.
- `configure_interrupts_and_input`: Sets up hardware interrupt registers by writing specific values to control registers, reads joystick input from hardware, and stores the input data to a global memory location while updating interrupt enable flags.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a4, then copies 32 to the memory at an offset from a4, then copies a location in the code to a fixed memory address, then copies 49184 to the memory at an offset from a4, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a4, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies 18304 to the memory at an offset from a4, then copies a fixed memory address to the memory at a1, then copies a0 to a fixed memory address, then copies 49152 to the memory at an offset from a4, then returns.
- `frag_lea_move_rts_4`: Short code fragment that loads the address of a fixed memory address into a4, then copies 1920 to the memory at an offset from a4, then copies a location in the code to a fixed memory address, then copies 15 to the memory at an offset from a4, then copies 49152 to the memory at an offset from a4, then returns.
- `frag_lea_move_bclr_rts`: Short code fragment that loads the address of a fixed memory address into a4, then copies 0 to the memory at an offset from a4, then loads the address of a fixed memory address into a4, then clears bit 0 of the memory at an offset from a4, then clears bit 2 of the memory at an offset from a4, then returns.
- `initialize_game_state_2`: Initializes game state variables including keyboard input handling, interrupt settings, and hardware register configurations for display timing.
- `setup_display_interrupts`: Configures display interrupt parameters for video synchronization by setting up hardware registers related to vertical position matching and interrupt control.
- `frag_tst_beq_bne_st_movem_movea_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then saves registers on the stack, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_tst_beq_sf_movem_movea_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then saves registers on the stack, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `process_joystick_input_2`: Reads joystick and mouse input from hardware registers, processes coordinate data with bit flag operations, and stores results to memory.
- `execute_render_setup`: Loads multiple memory addresses into a register and passes them to another routine, then calls several routines with specific parameters and a global variable check before returning.
- `calculate_collision_response`: Calculates collision responses between game objects by comparing positions, performing arithmetic operations, and setting velocity values based on conditional logic.
- `normalize_coordinates_2`: Processes coordinate values and bit flags, clamps input values within specific ranges, performs arithmetic operations on coordinates, and stores the results.
- `validate_collision`: Checks if two game objects are colliding by comparing their coordinates and velocity values, then calculates and stores collision response data including direction and magnitude.
- `process_and_store_data`: Processes coordinate values, performs calculations, and stores byte data to a memory location based on conditional checks.
- `update_game_logic`: Updates game state variables including counters, flags, and coordinate values based on conditional checks and arithmetic operations, then returns.
- `update_score_counter`: Updates a score counter in a table by decrementing a specific element when certain conditions are met, otherwise returning immediately.
- `frag_move_lea_bsr_tst_bpl_rts`: Short code fragment that copies 0 to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of the memory at an offset from a0 into a0, then calls another routine, then copies 1 to a fixed memory address, then tests the memory at an offset from a3, then branches if the last result was not negative, then copies 2 to a fixed memory address, then returns.
- `setup_audio_parameters_2`: Initializes audio parameter values in global memory locations and calculates a specific value based on data from a structure, storing the result at an offset in another structure.
- `set_audio_parameters`: Calculates and sets audio parameters for sound generation by computing values based on input coordinates and storing them at specific memory locations.
- `configure_audio_dma`: Configures audio DMA settings by copying data from a table to audio registers, setting up interrupt flags, and enabling DMA channels with specific control values.
- `frag_moveq_bra_bsr_bset_st_rts`: Short code fragment that loads 8 into d7, then jumps to another point in the code, then calls another routine, then sets bit 1 of a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_sf_bclr_bra`: Short code fragment that clears a fixed memory address, then clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `initialize_video_data`: Processes a table of video data entries, calculates offsets based on a counter, and stores values from a structure into memory locations.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then returns.
- `update_game_state`: Updates game state flags and performs coordinate calculations to determine if certain conditions are met, modifying values in a structure and potentially calling another routine based on those calculations.
- `update_movement_counter_2`: Updates a movement counter based on conditional checks of a word value and flag bits, increments or decrements related counters, and manages related state data.
- `update_vertex_data`: Updates vertex data structures by performing arithmetic operations on coordinates, clearing specific fields, and storing computed values in memory locations.
- `render_data_setup`: Sets up rendering data by loading different offsets from a base address, copying coordinate values and memory addresses to calculated locations, and incrementing a counter variable.
- `coordinate_render_setup`: Configures render data based on a condition check, calculates memory offsets using an offset table, copies coordinate values to specific memory locations, and increments a counter variable.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of the memory at an offset from a5 into a0, then loads the address of the memory at an offset from a5 into a2, then loads the address of a location in the code into a3, then loads 0 into d7, then jumps to another point in the code.
- `calculate_multiplication_result`: Performs multiplication operations on 16-bit values, handles carry propagation, and stores the final result in a memory location after processing.
- `divide_with_remainder`: Performs division with remainder using bit shifting and subtraction, storing the quotient in a register and the remainder in another.
- `multiply_32bit_parts`: Multiplies two 32-bit values by breaking them into 16-bit parts and combining the results with proper carry handling.
- `calculate_shifted_sum`: Calculates a shifted sum using bit operations and conditional adjustments, storing intermediate results in registers.
- `rotate_pair_of_flags`: Rotates two 16-bit flag values between each other with carry propagation, updates a third flag word using the processor's carry flag, and stores previous values.
- `frag_movem_bsr_move_divu_ext_bpl_neg_di`: Short code fragment that saves registers on the stack, then calls another routine, then copies 32767 to d3, then divides d3 by d2 (unsigned), then sign-extends d0, then branches if the last result was not negative, then negates d0, then divides d0 by d3 (signed), then restores saved registers from the stack, then returns.
- `frag_move_sub_ext_asl_divs_rts`: Short code fragment that copies d4 to d3, then subtracts the memory at an offset from a5 from d3, then sign-extends d3, then shifts d3 left by 8, then divides d3 by the memory at an offset from a5 (signed), then copies d3 to the memory at an offset from a5, then returns.
- `frag_move_bsr_muls_asr_sub_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the memory at an offset from a5, then calls another routine, then multiplies d0 by the memory at an offset from a5 (signed), then shifts d0 right by 8, then subtracts d0 from d2, then copies d2 to the memory at an offset from a5, then returns.
- `process_input_coordinates`: Processes input coordinate values by performing arithmetic operations, handling negative values, and storing computed results in memory locations for further use.
- `frag_lea_move_add_movem_rts`: Short code fragment that loads the address of a location in the code into a5, then copies the memory at an offset from a5 to d4, then adds the memory at an offset from a5 to d4, then copies d4 to the memory at an offset from a5, then copies several registers to or from memory, then returns.
- `position_calculation`: Calculates position coordinates by loading values from a structure, performing conditional arithmetic operations based on a sign flag, and copying the results to render data locations.
- `frag_move_rts_5`: Short code fragment that copies 18876 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `process_joystick_input`: Reads joystick and mouse input values from hardware registers, processes coordinate data with bit flag operations, and stores results to memory locations pointed by a5.
- `frag_cmpi_bgt_movem_exg_rts`: Short code fragment that compares the memory at an offset from a5 with 1, then branches if the comparison was greater, then copies several registers to or from memory, then exchanges d0 and d3, then exchanges d1 and d4, then exchanges d2 and d5, then copies several registers to or from memory, then returns.
- `process_input_delta`: Calculates coordinate differences between two structures, applies normalization based on thresholds, and updates movement data in a global structure.
- `process_ball_collision`: Processes ball collision detection and response by checking coordinate boundaries and updating collision flags, then stores result bytes to memory locations based on comparison outcomes.
- `update_game_state_2`: Updates a game state counter and performs boundary checks on coordinates, returning early if conditions are not met.
- `execute_function_array`: Iterates through an array of function pointers, calling each function if its corresponding condition is met.
- `update_position_bounds`: Updates position values based on input conditions and boundary checks, storing results back to memory locations.
- `write_audio_registers`: Masks a global variable and writes its bits to audio registers in a loop, enabling or disabling interrupts as needed.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `handle_keyboard_interrupt`: Handles keyboard input from the serial register, processes incoming byte values with bit manipulation, updates global variables based on specific key codes, and manages interrupt enable/disable states for the custom hardware registers.
- `lookup_and_store_byte`: Looks up a byte value from a table using an input index and stores it to a global variable with error handling.
- `frag_ori_moveq_bsr_andi`: Short code fragment that merges 64 into a fixed memory address, then loads 100 into d7, then calls another routine, then masks a fixed memory address with 191.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `setup_video_registers`: Writes constant values to video register offsets, then calls five different routines sequentially.
- `initialize_video_registers`: Writes specific word values to fixed offsets of a structure pointed to by a6, then calls multiple routines in sequence and returns.
- `setup_display_parameters_2`: Sets up display-related parameters by writing constant values to specific offsets of a structure, calls several routines, and performs a loop that swaps values between two memory regions.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a location in the code into a0, then copies 280 to d7, then calls another routine, then copies d0 to the memory at an offset from a6, then returns.
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one word at a time, using a dbra loop counter, and returns.
- `frag_movem_bra_move_dbra_rts`: Short code fragment that saves registers on the stack, then jumps to another point in the code, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_movem_bra_clr_dbra_rts`: Short code fragment that saves registers on the stack, then jumps to another point in the code, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `copy_coordinates`: Copies coordinate data from one memory location to another, processing data in chunks of different sizes based on input length and alignment, with special handling for odd-aligned source and destination pointers.
- `frag_cmpa_bge_move_rts_bsr_movea_lsr_su`: Short code fragment that compares a0 with an address, then branches if the comparison was greater or equal, then copies a0 to d0, then returns, then copies d7 to d0, then calls another routine, then copies d0 to a1, then shifts d7 right by 1, then subtracts 1 from d7, then jumps to another point in the code.
- `frag_lea_move_rts_5`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a fixed memory address into a4, then copies the memory at an offset from a6 to the memory at an offset from a4, then copies 33728 to the memory at an offset from a4, then copies a0 to the memory at an offset from a4, then returns.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `fill_short_table_with_cumulative_sum`: Fills a table of shorts with cumulative sums by reading values from another global variable and advancing a pointer.
- `initialize_data_tables`: Initializes data tables by processing entries from a structure, performing arithmetic operations on values, and storing results in memory locations with pointer advancement.
- `copy_word_table_to_word_buffer`: Copies words from a global table to a buffer, storing low bits in one location and high bits in another with pointer advancement.
- `copy_player_state_fields`: Copies word-sized values from global variables to fixed offsets of a structure pointed to by another global variable.
- `compute_and_store_constants`: Performs arithmetic operations on word-sized values from a global structure and stores the results to other locations within the same structure.
- `setup_display_parameters`: Calls a routine multiple times to initialize display-related parameters, then stores results of several function calls into global variables and returns.
- `initialize_display_2`: Initializes display-related variables and configures hardware registers including COLOR00, then performs a loop setting sequential values into the color register.
- `validate_interrupt_data`: Saves all general-purpose and address registers to the stack, loads interrupt-related data from global variables, calls an interrupt handler routine, compares returned values with expected results, and restores registers before returning.
- `load_and_compare`: Loads multiple values from global memory locations into registers, calls a routine through a function pointer in the system library, then compares the result with another value from global memory and branches if they are not equal.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `frag_movem_movea_move_jsr_tst_beq_lea_r`: Short code fragment that saves registers on the stack, then copies a location in the code to a6, then copies a0 to d1, then calls another routine, then tests d0, then branches if the last result was zero, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.
- `initialize_graphics_resources`: Saves register contents to the stack, calls a library function to allocate memory, and if successful, stores the result to a global variable.
- `setup_game_interrupts`: Initializes game state variables including interrupt settings, configures display interrupts, and manages hardware register states for video synchronization.
- `frag_movem_move_cmp_beq_movea_bsr_bra_r`: Short code fragment that saves registers on the stack, then copies the memory at a1 (advancing a1) to d0, then compares d0 with an address, then branches if the last result was zero, then copies a3 to a0, then calls another routine, then copies a0 to the memory at a2 (advancing a2), then jumps to another point in the code, then restores saved registers from the stack, then returns.
- `initialize_game_state_4`: Sets up game interrupt handlers and configures display settings, then performs a series of memory operations based on data fetched from a structured buffer, updating values at calculated offsets before returning.
- `allocate_memory_block`: Allocates memory using a system call, updates a global variable with the allocated pointer, and stores data at calculated offsets in a memory block.
- `frag_movem_move_bra_addq_rts`: Short code fragment that saves registers on the stack, then copies d0 to the stack, then copies 65537 to d1, then jumps to another point in the code, then adds 4 to a7, then returns.
- `process_sprite_coordinates`: Processes sprite position coordinates by adjusting them based on screen boundaries and table lookups, then stores the resulting values into a structure pointed to by a4.
- `normalize_coordinates`: Processes coordinate values and bit flags, clamps input values within specific ranges, performs arithmetic operations on coordinates, and stores the results into a structure pointed to by a4.
- `frag_move_rts_6`: Short code fragment that copies a location in the code to a fixed memory address (2 times in a row), then returns.
- `initialize_collision_data`: Sets up collision detection parameters including a counter, status flags, and memory addresses while iterating through a linked list structure.
- `setup_render_parameters`: Initializes rendering parameters such as texture coordinates, buffer offsets, and drawing modes based on precomputed values from memory tables.
- `frag_movem_lea_movea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to a0, then copies a location in the code to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_movea_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then copies a location in the code to a0, then copies the memory at an offset from a6 to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `configure_sprite_attributes`: Calculates sprite positioning and size parameters while setting up various attribute fields in a data structure for rendering.
- `frag_movem_lea_movea_bsr_rts_3`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a6 to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `process_collision_geometry`: Processes geometric collision data by calculating vertex positions, applying transformations, and configuring graphics hardware registers for drawing operations.
- `frag_lea_btst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a4, then tests bit 6 of the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `calculate_render_bounds`: Computes rendering boundaries and coordinate transformations while setting up graphics parameters for display operations based on input dimensions.
- `frag_movem_exg_bsr_rts`: Short code fragment that saves registers on the stack, then copies several registers to or from memory, then exchanges d1 and d2, then calls another routine, then restores saved registers from the stack, then returns.
- `update_graphics_sequence`: Updates graphics data by modifying counter values in a table, calling another routine with different parameters, and storing intermediate results back to the table.
- `alternate_graphics_update`: Performs similar graphics updates to R1 but with different parameter sequences, including decrementing a counter, calling routines with varying values, and updating table entries.
- `frag_movem_moveq_tst_beq_addq_bra_rts`: Short code fragment that saves registers on the stack, then loads 0 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code, then restores saved registers from the stack, then returns.
- `compare_string_case_insensitive`: Compares two strings character by character after converting uppercase letters to lowercase, returning zero if they match or negative one if they differ.
- `frag_move_beq_bra_rts_3`: Short code fragment that copies the memory at a0 (advancing a0) to d7, then branches if the last result was zero, then copies d7 to the memory at a1 (advancing a1), then jumps to another point in the code, then returns.
- `frag_bra_move_dbra_rts`: Short code fragment that jumps to another point in the code, then copies 32 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `parse_numeric_input`: Parses numeric input characters from a buffer, converts them to numbers, and accumulates values while handling special cases for digit processing.
- `process_sprite_data`: Processes sprite data by reading bytes from a buffer and advancing a pointer until a null terminator is found.
- `process_string_data`: Processes character data from a source buffer, copying bytes to a destination while skipping certain values based on sign tests, and continues until reaching a null terminator.
- `configure_blitter_operations`: Sets up blitter hardware registers with drawing parameters including source addresses, dimensions, and control settings before initiating graphics operations.
- `update_bitmapped_graphics`: Modifies bitmapped graphics data by setting or clearing specific bits in memory locations based on calculated coordinates and input parameters.
- `transform_vertex_coordinates`: Applies matrix transformations to vertex coordinates while performing division operations and adjusting values for screen positioning before outputting results.
- `frag_lea_sub_add_move_rts`: Short code fragment that loads the address of a location in the code into a0, then subtracts 30 from d0, then adds d0 to d0, then copies an indexed entry from a0 to d0, then returns.
- `convert_number_to_string`: Converts a signed long integer into a null-terminated decimal string representation, handling negative numbers by prepending a minus sign.
- `sum_array_elements`: Calculates the sum of elements in an array pointed to by a0, iterating d0 times and returning the negated total.
- `frag_bsr_movea_bra`: Short code fragment that calls another routine, then copies a location in the code to a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `initialize_resource_handles`: Processes three resource identifiers through a subroutine, stores the results at specific memory locations, and sets a global variable to zero before returning.
- `compare_memory_values`: Compares memory values in a loop, incrementing a pointer and decrementing a counter until a match is found or the counter reaches zero.
- `handle_coordinate_transformation`: Transforms coordinate data by reading input values, performing conditional operations based on sign tests, copying bytes between buffers, and decrementing counters in a loop.
- `decode_nibble_table`: Decodes a packed nibble stream into a table of 16-bit values by reading two bytes per iteration, extracting high and low nibbles, combining them into words, and storing the results.
- `frag_addq_cmpi_bne_clr_bra`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `copy_memory_blocks`: Copies memory blocks from a source location to a destination table, using a loop that processes 14 entries with calculated offsets and addresses.
- `find_maximum_byte`: Iterates through a table of bytes, keeping track of the maximum byte value found, and returns a calculated value based on that maximum.
- `frag_lea_moveq_movea_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 14 into d7, then copies the memory at a0 (advancing a0) to a1, then clears the memory at a1, then loops back while counting down d7, then returns.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65535 to a fixed memory address, then copies 0 to the memory at an offset from a0 (4 times in a row), then clears a fixed memory address (3 times in a row), then returns.
- `initialize_audio_dma`: Initializes audio DMA channels by clearing volume registers, setting up DMA control registers, and configuring audio hardware.
- `configure_dma_operations`: Sets up DMA channel configurations by clearing memory locations, reading from specific addresses, calculating values using multiplication and table lookups, and writing results to hardware registers.
- `transfer_word_pairs`: Transfers word pairs between two memory locations by copying data in a nested loop structure, processing multiple blocks based on counters stored in registers.
- `copy_video_data_pairs`: Copies video data pairs using a helper routine while managing loop counters and performing vertical synchronization waits.
- `copy_video_data_segments`: Copies video data segments using a helper routine while managing loop counters and performing vertical synchronization waits.
- `copy_word_pairs`: Copies words from two source addresses to two destination addresses while incrementing both pointers, repeating a specified number of times.
- `bit_test_sequence`: Executes a sequence of bit tests and modifications using a helper routine while managing loop counters.
- `bit_test_offset_sequence`: Executes a sequence of bit tests and modifications with offset calculations using a helper routine while managing loop counters.
- `bit_test_modify`: Tests a bit in memory and modifies another memory location based on the result, using shift and mask operations to determine which bit to test.
- `frag_movea_adda_btst_bne_bclr_dbra_bra`: Short code fragment that copies the memory at a2 (advancing a2) to a0, then copies the memory at a3 (advancing a3) to a1, then adds d1 to a0, then adds d1 to a1, then tests bit d0 of the memory at a0, then branches if the last result was not zero, then clears bit d0 of the memory at a1, then loops back while counting down d4, then jumps to another point in the code.
- `frag_bset_dbra_add_movea_lea_move_rts`: Short code fragment that sets bit d0 of the memory at a1, then loops back while counting down d4, then adds the memory at an offset from a6 to d1, then copies a5 to a2, then loads the address of the memory at an offset from a6 into a3, then copies d3 to d4, then loops back while counting down d7, then returns.
- `search_and_store_byte`: Searches a global buffer for a specific byte value and stores a modified version of that byte into another global memory location.
- `normalize_word_values`: Processes 32 words from two memory regions by applying bit masking operations and arithmetic adjustments to each word, storing results back, and repeats this process until no changes occur.
- `handle_sprite_rendering`: Processes sprite rendering by checking coordinate values against thresholds, managing a global flag, and calling multiple subroutines for graphics operations.
- `validate_file_header`: Validates a file header by comparing it with a specific magic number, then processes data through a series of memory operations.
- `process_bitstream_data`: Processes bitstream data by reading bytes, performing bit operations, and copying data to a destination with conditional logic based on carry flags and loop counters.
