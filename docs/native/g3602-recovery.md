# Game 3602 (FantasyFlyer v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03602). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4927890 top-level bytes in 158 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 22 of 22 units identical (bytes and relocations), 33 raw-word lines |
| Functions named and described | pass, 527 of 527 named (0 author symbols), 527 of 527 described (258 by rule, 251 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 10539 of 10539 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 423124 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 16087 of 16088 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 786446 |
| code | 67660 |
| data | 4073708 |
| padding | 76 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 1372 | 87 |
| LOADER | 1 | 401 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 86 | 74 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 105 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 82 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7956 | 157 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1277 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2195 | 39 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2431 | 47 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 65 | 36 |
| @PART-II_1200 (raw code file, load address unknown) | 1 | 13 | 2 |
| @PART-II_500 (raw code file, load address unknown) | 1 | 21 | 4 |
| @PART-I_1200 (raw code file, load address unknown) | 1 | 40 | 5 |
| @PART-I_500 (raw code file, load address unknown) | 1 | 21 | 3 |
| @BLUE3.1 (raw code file, load address unknown) | 1 | 0 | 0 |
| @BLUE3.2 (raw code file, load address unknown) | 1 | 0 | 0 |
| @BLUE3.4 (raw code file, load address unknown) | 1 | 0 | 0 |
| @BLUE3.5 (raw code file, load address unknown) | 1 | 0 | 0 |
| @M39-THR (raw code file, load address unknown) | 1 | 0 | 0 |
| @M4Z-EX4 (raw code file, load address unknown) | 1 | 0 | 0 |
| @Menu (raw code file, load address unknown) | 1 | 22 | 4 |

## Cases handled

- FantasyFlyer_v1.0/FantasyFlyer_v1.0.hdf: hard-disk image (AmigaDOS OFS, 5504 blocks): its filesystem parses and all 147 files in it are byte-identical to the extracted tree FantasyFlyer_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/General/@M04-kah: high-entropy data file (7.63 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M10-ENT: high-entropy data file (7.71 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M11-GRI: high-entropy data file (7.69 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M13-TRA: high-entropy data file (7.83 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M15-GUA: high-entropy data file (7.67 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M18-GHO: high-entropy data file (7.62 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M1A-ROU: high-entropy data file (7.70 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M1F-TH1: high-entropy data file (7.70 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M1W-SP1: high-entropy data file (7.72 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M1Y-FP1: high-entropy data file (7.66 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL1/@M1Z-EX1: high-entropy data file (7.74 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL2/@BLUE2.1: high-entropy data file (7.66 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL2/@BLUE2.5: high-entropy data file (7.61 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL2/@M20-UND: high-entropy data file (7.82 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL2/@M22-BEA: high-entropy data file (7.67 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL2/@M27-MED: high-entropy data file (7.64 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL2/@M2F-TH2: high-entropy data file (7.77 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL2/@M2W-SP2: high-entropy data file (7.84 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL2/@M2Y-FP2: high-entropy data file (7.65 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL2/@M2Z-EX2: high-entropy data file (7.80 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@M30-PAL: high-entropy data file (7.62 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@M32-TUR: high-entropy data file (7.67 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@M37-WAT: high-entropy data file (7.62 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@M39-THR: high-entropy data file (7.66 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@M3A-BIG: high-entropy data file (7.61 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@M3B-HBE: high-entropy data file (7.73 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@M3F-TH3: high-entropy data file (7.70 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL4/@M42-CRU: high-entropy data file (7.61 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL4/@M47-SIL: high-entropy data file (7.62 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL4/@M4F-TH4: high-entropy data file (7.72 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL4/@M4W-SP4: high-entropy data file (7.75 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL4/@M4Z-EX4: high-entropy data file (7.60 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL5/@M5B-MUL: high-entropy data file (7.61 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL5/@M5F-TH5: high-entropy data file (7.65 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL5/@M5G-TH6: high-entropy data file (7.71 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL5/@M5Z-EX5: high-entropy data file (7.61 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/SEQS/@E2-TH: high-entropy data file (7.64 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/SEQS/@I1-FL: high-entropy data file (7.61 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/SEQS/@I3-sc: high-entropy data file (7.82 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/SEQS/@I5-TH: high-entropy data file (7.72 bits/byte), classified as packed data
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/SEQS/@S2-TH: high-entropy data file (7.64 bits/byte), classified as packed data
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 22 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 63 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 5306 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 540 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1312 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2058 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/Codes/@PART-II_1200: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/Codes/@PART-II_500: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/Codes/@PART-I_1200: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/Codes/@PART-I_500: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@BLUE3.1: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@BLUE3.2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@BLUE3.4: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@BLUE3.5: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL3/@M39-THR: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/LEVEL4/@M4Z-EX4: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- FantasyFlyer_v1.0/FantasyFlyer_v1.0_hdf/FantasyFlyer/data/Menu/@Menu: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate
- 11 never-loaded region(s), 423124 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `update_disk_status` (game.slave): Reads a byte from a hardware register at a fixed offset and writes it to a memory location pointed to by a register. Kind: disk hardware check. Pass path: DSKLEN and DSKPTH registers are validated to ensure proper disk hardware configuration.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `setup_code_fragment`: Copies a code address to a global variable, then stores another address in a table at offset 38, and finally calls a routine through a function pointer at offset 52.
- `frag_suba_jmp`: Short code fragment that subtracts a4 from a4, then jumps to the address in a5.
- `frag_movea_jmp`: Short code fragment that copies an address to a3, then jumps to the address in a5.
- `return_a4_or_a3_minus`: Copies a4 into d0; if a4 is zero it copies a3 instead, then subtracts 8 from d0 and returns that value in d0.
- `frag_move_andi_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 65423, then returns.
- `frag_tst_movem_rte`: Short code fragment that tests a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_move_addq_rts`: Short code fragment that copies the top of the stack to a fixed memory address, then adds 2 to a7, then returns.
- `push_return_address_and_set_a3`: Makes room on the stack, moves the saved return address and a3 into the new slots, loads a3 with the address of the code at 3196, sets d0 to zero and d1 to a2, then returns.
- `set_bit1_in_a1_offset_e`: Pops the return address into d1, pushes the address of the code at 3196, pushes d1 back, sets bit 1 of the byte at offset 14 from a1, and returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a6, then copies d0 to the memory at a6, then loads the address of a fixed memory address into a6, then returns.
- `frag_move_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_cmpi_beq_rts`: Short code fragment that loads 4 into d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then loads 1 into d0, then returns.
- `init_two_minus2_words_and_pointer_fields`: Writes minus two as a longword at a3, advances a3, stores the new a3 into fields of a4 and a2, writes minus two again, clears a word at a4 offset 386, skips the return address and returns.
- `copy_node_offsets_to_a3_fields`: Reads two pointers from offsets four and eight of the structure at a1; if non-null, copies the longword at offset four of each pointed node into offsets 50 and 54 of a3, then pops the return address.
- `update_disk_status`: Reads a byte from a hardware register at a fixed offset and writes it to a memory location pointed to by a register.
- `frag_moveq_not_ror_cmp_beq_lea_move_rts`: Short code fragment that loads 0 into d4, then inverts d0, then rotates d0 right by 1, then compares d0 with a location in the code, then branches if the last result was zero, then compares d0 with a location in the code, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies a fixed memory address to the memory at a1, then returns.
- `wait_for_vposr_change`: Compares a byte from a global variable with a byte from the custom chip vertical position register in a loop, then clears bit 5 of the CIAA control register A and returns.
- `compute_scaled_time_into_a2_offset`: Loads a pointer from pc-relative memory, multiplies its first longword by 1440, adds the second, scales by 60, adds the third divided by 50, stores the result at offset 198 of a2 and restores registers.
- `process_game_state`: Loads a byte from memory, clears a flag byte, checks a bit in another memory location, and based on the result either calls another routine or sets different flag values.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `manage_interrupt_flag`: Clears a bit in a memory location, increments a counter at another memory location, and then calls itself recursively.
- `manage_bit_flags`: Clears a bit in a memory location, checks if it was set, and if so, sets another bit and increments a counter before calling a handler routine.
- `frag_move_bra`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_rts`: Short code fragment that tests d2, then branches if the last result was negative, then copies an indexed entry from a0 to d3, then copies d3 to d1, then returns.
- `frag_move_bra_2`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a3, then copies a3 to the memory at an offset from a3, then loads the address of a location in the code into a3, then copies a3 to d1, then returns.
- `allocate_memory_block`: Allocates memory for a string, copies data to it, then allocates another block for library operations, opens a library, and sets up pointers in the allocated structure.
- `initialize_expansion_structures`: Uses memory allocation and queueing functions to build descriptor structures, sets flags, and stores global pointers into RAM.
- `frag_lea_jsr_movea_jmp`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `handle_library_message`: Finds a task, sets up a message structure with library information, opens a library, waits for a message, processes it, and calls a handler routine.
- `update_flags`: Modifies several bytes in memory by applying bitwise OR operations with specific constants, updates global variables using bit manipulation, and calls another routine to process these changes.
- `frag_bsr_move_lsr_bne_bra`: Short code fragment that calls another routine, then copies d7 to d0, then calls another routine, then copies d7 to d1, then copies the memory at an offset from a4 to d2, then calls another routine, then shifts d0 right by 2, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_move_moveq_bra`: Short code fragment that calls another routine, then copies d7 to d0, then calls another routine, then loads 255 into d0, then jumps to another point in the code.
- `process_library_message`: Processes a library message by finding a task, setting up a message structure with library information, opening a library, waiting for a message, processing it, and calling a handler routine while managing pointer validity checks.
- `frag_move_bsr_moveq_not_bra`: Short code fragment that copies d7 to d0, then calls another routine, then loads 0 into d0, then loads 39 into d1, then inverts d1, then jumps to another point in the code.
- `copy_structure`: Calls a routine to allocate memory, copies data between structures if allocation succeeds, updates pointers in a structure, and handles error conditions by calling cleanup routines.
- `frag_movea_move_jsr_moveq_bra`: Short code fragment that copies d2 to a1, then copies the memory at a1 to d0, then calls another routine, then loads 0 into d0, then loads 103 into d1, then jumps to another point in the code.
- `validate_and_execute_2`: Validates a condition based on a library operation result and executes a series of operations including memory allocation, library calls, and global variable updates when the condition is met.
- `frag_moveq_not_bra`: Short code fragment that loads 34 into d1, then inverts d1, then jumps to another point in the code.
- `copy_string_data`: Copies data between memory locations using a loop that transfers 56 longwords, or handles string copying when a condition is met.
- `string_copy_loop`: Clears a memory location, copies data from one area to another using a loop that continues until a zero byte is encountered, and then branches back to an earlier point in the routine.
- `frag_bsr_movea_jsr_lea_bra`: Short code fragment that calls another routine, then copies d7 to a0, then calls another routine, then copies d7 to a1, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `fill_structure`: Initializes a structure with several longword values including specific constants and pointers, sets a final value to negative one, and then branches to another location.
- `process_text_fragment_3`: Processes text by calculating string length, allocating memory, copying characters, and calling a routine to handle the processed fragment.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then loads 0 into d1, then jumps to another point in the code.
- `copy_fragment_data`: Copies a specified number of bytes from a source buffer to a destination buffer, updating pointers and counters during the process.
- `update_scroll_position`: Updates the scroll position and handles data movement between buffers based on calculated offsets and limits, then clears buffer pointers and returns.
- `frag_move_movea_jsr_bra`: Short code fragment that copies d6 to d0, then copies d7 to d1, then copies the memory at an offset from a0 to a0, then copies d5 to a1, then calls another routine, then copies the memory at an offset from a4 to d0, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 254 into d2, then jumps to another point in the code.
- `update_global_structure`: Updates a global structure with computed values from memory operations and calls routines to handle library messages or update color palettes.
- `handle_library_operations`: Executes library operations for memory allocation and deallocation, handling conditional execution based on pointer validity, and updating a global structure with computed values from memory operations.
- `validate_and_update`: Compares addresses from a global structure with a register value, performs conditional operations including library calls when the addresses match, and updates global variables with specific values.
- `frag_movea_move_beq_bmi_add_bra`: Short code fragment that copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to d2, then copies the memory at an offset from a4 to d1, then branches if the last result was zero, then branches if the last result was negative, then adds the memory at an offset from a0 to d2, then jumps to another point in the code.
- `frag_add_cmp_bhi_move_moveq_bra`: Short code fragment that adds the memory at an offset from a0 to d2, then compares d2 with the memory at an offset from a0, then branches if the comparison was higher (unsigned), then copies the memory at an offset from a0 to d0, then copies d2 to the memory at an offset from a0, then loads 0 into d1, then jumps to another point in the code.
- `frag_moveq_not_bra_2`: Short code fragment that loads 255 into d0, then loads 36 into d1, then inverts d1, then jumps to another point in the code.
- `frag_move_lsl_rts`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_2`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_3`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `shift_string_left_and_store_length`: Copies bytes from a0 forward one position until a zero byte, then writes the byte count into the slot before the shifted string and returns.
- `process_text_fragment_2`: Processes a text fragment by parsing its components, constructing a new string with specific formatting rules, and storing the result in memory.
- `execute_library_operations`: Executes Amiga OS library calls for memory allocation and deallocation, handling conditional execution based on pointer validity.
- `process_text_fragment`: Processes a text fragment by parsing its components, constructing a new string with specific formatting rules, and storing the result in memory allocated through a library call.
- `compare_and_return`: Compares two memory regions using a routine and returns zero if both comparisons succeed, otherwise it returns without setting a value.
- `frag_move_cmpm_bne_tst_movea_rts`: Short code fragment that copies a0 to the stack, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `allocate_memory_block_2`: Allocates memory for a string, copies data to it, then allocates another block for library operations, opens a library, and sets up pointers.
- `string_parse_until_delimiter`: Shifts a value left by two bits, uses it as an address offset, reads characters from memory, and continues parsing until a delimiter or end condition is met.
- `modify_memory_addresses`: Modifies memory addresses in a structure by writing jump instructions and updating global variables with specific values based on comparisons.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `validate_and_execute`: Checks a specific condition in a data structure and executes a routine pointed to by a global variable, then returns.
- `frag_move_cmpi_bne_rts`: Short code fragment that copies a fixed memory address to d2, then compares d2 with 1, then branches if the last result was not zero, then copies a location in the code to d2, then copies d2 to a fixed memory address, then returns.
- `setup_copper_list`: Writes a series of long values to memory starting at address in a0, clears a specific hardware register, and then returns.
- `update_and_jump`: Calls another routine twice, updates a global variable to 31 if it equals 1, then performs a conditional jump through a table entry.
- `patch_jump_table_entries`: Performs conditional checks on data structures, and if conditions are met, patches jump table entries with specific values and function pointers.
- `frag_move_bra_3`: Short code fragment that copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_btst_bne_rts`: Short code fragment that copies d5 to a fixed memory address, then tests bit 14 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_clr_pea_move_movea_jsr_lea_rts`: Short code fragment that clears the stack, then pushes the address of a location in the code onto the stack, then copies an address to the stack, then copies a7 to a0, then copies a location in the code to a2, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_move_jmp_2`: Short code fragment that copies 16896 to a fixed memory address, then copies 10385 to a fixed memory address, then copies 63409 to a fixed memory address, then copies 64 to a fixed memory address, then copies 200 to a fixed memory address, then jumps to the address in a0.

### LOADER

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `copy_and_process_data_2`: Copies data from a source buffer to a destination, processes bits based on a counter, and writes the results to another location.
- `copy_and_process_data`: Copies data from a source buffer to a destination, processes bits based on a counter, and writes the results to another location.
- `increment_and_check`: Increments a word value and performs a bitwise AND operation with 7, returning immediately if the result is not zero.
- `file_operation`: Opens a file for reading or writing based on a condition, reads or writes data to a buffer, and then closes the file handle.
- `initialize_game`: Initializes game resources by opening libraries, setting up hardware registers, and configuring audio and display parameters.
- `process_hunk_relocation`: Processes hunk relocation entries by calculating addresses, performing memory operations, and updating pointers within a data structure.
- `memory_availability_check`: Checks available memory and hardware capabilities, then sets flags in a global variable based on comparison results with predefined thresholds.
- `frag_clr_move_lsl_rts`: Short code fragment that clears d7, then copies a fixed memory address to d7, then shifts d7 left by 8, then copies a fixed memory address to d7, then shifts d7 left by 8, then copies a fixed memory address to d7, then returns.
- `memory_allocation`: Allocates memory blocks for a data structure, updates pointers, and handles cleanup by freeing previously allocated memory if allocation fails.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `process_audio_parameters`: Validates a word value against a register, modifies bytes in memory using bit operations, and then calls another routine before returning.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_42`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_43`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_44`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_45`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_46`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_47`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_48`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_49`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_50`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_51`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_52`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_53`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_54`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_55`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_56`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_57`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_58`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_59`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_60`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_61`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_62`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_63`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_64`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_65`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_66`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_67`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_ori_jmp`: Short code fragment that merges 0 into d1, then jumps to another point in the code.
- `jump_vector_entry_68`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_69`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_70`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_71`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_72`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_bra_3`: Short code fragment that loads 237 into d0, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 238 into d0, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 239 into d0, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 240 into d0, then jumps to another point in the code.
- `frag_moveq_bra_8`: Short code fragment that loads 241 into d0, then jumps to another point in the code.
- `frag_moveq_bra_9`: Short code fragment that loads 242 into d0, then jumps to another point in the code.
- `frag_moveq_bra_10`: Short code fragment that loads 243 into d0, then jumps to another point in the code.
- `frag_moveq_bra_11`: Short code fragment that loads 244 into d0, then jumps to another point in the code.
- `frag_moveq_bra_12`: Short code fragment that loads 113 into d0, then jumps to another point in the code.
- `frag_moveq_bra_13`: Short code fragment that loads 109 into d0, then jumps to another point in the code.
- `frag_moveq_bra_14`: Short code fragment that loads 245 into d0, then jumps to another point in the code.
- `frag_moveq_bra_15`: Short code fragment that loads 246 into d0, then jumps to another point in the code.
- `frag_moveq_bra_16`: Short code fragment that loads 247 into d0, then jumps to another point in the code.
- `frag_moveq_bra_17`: Short code fragment that loads 248 into d0, then jumps to another point in the code.
- `frag_moveq_bra_18`: Short code fragment that loads 66 into d0, then jumps to another point in the code.
- `frag_moveq_bra_19`: Short code fragment that loads 65 into d0, then jumps to another point in the code.
- `frag_moveq_bra_20`: Short code fragment that loads 250 into d0, then jumps to another point in the code.
- `frag_moveq_bra_21`: Short code fragment that loads 253 into d0, then jumps to another point in the code.
- `frag_moveq_bra_22`: Short code fragment that loads 93 into d0, then jumps to another point in the code.
- `frag_moveq_bra_23`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_nop_bra_2`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_nop_bra_3`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `increment_word_at_offset`: Adds one to the 16-bit value at offset 32 from the base pointer in A6, then returns.
- `jump_vector_entry_73`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_74`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_75`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_76`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_77`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_subq_pea_bra`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_2`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_3`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_4`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_5`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_6`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_move_lea_rts`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code, then copies a5 to the memory at an offset from a7, then loads the address of a location in the code into a5, then copies a5 to the memory at an offset from a7, then loads the address of a location in the code into a5, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_78`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_system`: Initializes audio volume registers to specific values, performs a delay loop, and closes multiple library handles while copying data between memory locations.
- `frag_clr_movea_cmpi_beq_adda_bra_move`: Short code fragment that clears d7, then copies a fixed memory address to a0, then compares the memory at a0 with 1001, then branches if the last result was zero, then adds 4 to a0, then jumps to another point in the code, then adds 8 to a0, then copies a0 to a fixed memory address, then copies a fixed memory address to a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `decode_rle_byte_stream`: Clears a destination buffer by copying source words, appends two zero longs, then calls another routine to decompress into it.
- `decompress_rle_run_buffer`: Reads a 10-byte header from the source buffer at a global pointer to extract total size, run length, offset, and skip value, then copies the first run-length minus one bytes verbatim into a temporary table.
- `copy_longs_between_buffers`: Increments a counter in d2 and masks it with 7, returning immediately if the result is nonzero.
- `open_device_and_send_io_requests`: Finds the current task, adds a message port, and opens a device identified by a global name pointer.
- `frag_move_lsl_jsr_dbra_rts`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 8, then copies a fixed memory address to d0, then copies d0 to a fixed memory address, then calls another routine, then loops back while counting down d0, then returns.
- `compute_pseudo_random_nibble`: Accumulates a global variable into d0 over a loop controlled by another global counter, then multiplies the result by a third global value and subtracts a fourth global.
- `read_joystick_and_disk_buttons`: Reads CIAA_PRA and the joystick data register at address a fixed address, testing individual bits for fire buttons and directional states.
- `blit_rows_with_bitmask_skip`: Loops over rows controlled by a counter from a parameter structure, waiting for the blitter to be idle before each transfer.
- `blit_rows_with_conditional_fill`: Similar to another blit routine but uses different BLTCON0 values (256 for fill versus 2544 for copy) and computes modulo values by subtracting a width field from the descriptor.
- `blit_2d_tile_grid`: Performs a doubly nested loop to blit a grid of tiles, with an outer loop over tile rows and an inner loop over tile columns.
- `generate_sine_wave_table_entries`: Computes a sine-like value for each of 90 iterations using fixed-point multiplication and division by constants (180, 6, 120, 5040) to approximate a trigonometric function.
- `blit_single_then_repeat_fill`: Performs one initial blit transfer with BLTCON0 set to 2544 (copy mode) from a source in a0 to a destination in d0, then loops the remaining count-1 iterations using BLTCON0 set to 3580.
- `frag_clr_move_cmp_bne_divu_dbra_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then compares d0 with a0, then branches if the last result was not zero, then copies 10 to d0, then divides d0 by 1 (unsigned), then loops back while counting down d0, then loops back while counting down d1, then returns.
- `scale_12bit_color_components`: Loops over a count in d1, reading each 16-bit word from the source in a0 and extracting three 4-bit color components (low nibble, middle nibble, high nibble).
- `blit_sprite_row_via_copper`: Computes the source address and BltCon/BltCmod parameters for a single hardware blit of one sprite row, using a lookup table at offset a fixed address to select the correct bitplane mask and control byte based on the sign of the width differences.
- `update_audio_channel_positions`: Increments a global counter and compares it against a threshold; if below, processes three entity command structures by calling subroutines to update audio channel data at hardware addresses for channels 0 through 2, then selects one of the three entries based on the counter divided by 3 and reads a word from offset 16 of the selected structure.
- `process_entity_command_and_update`: Processes an entity command by extracting a type index from the high nibbles of bytes at offsets 0 and 1 of the structure in a6, looks up position data from a table indexed through a3 using that index times 30, and updates the entity's position fields.
- `frag_move_andi_clr_cmp_beq_bge_rts`: Short code fragment that copies the memory at a6 to d2, then masks d2 with 4095, then copies d2 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then compares d2 with d0, then branches if the last result was zero, then branches if the comparison was greater or equal, then copies 1 to the memory at an offset from a6, then returns.
- `dispatch_entity_command`: Dispatches on the low nibble of a command word at offset 2 of the structure in a6, handling movement with position clamping (lower bound 113, upper bound 856), CIAA_PRA fire-button toggling, and counter updates stored through offsets 6 and 8 of a5.
- `initialize_audio_channels_and_pointers`: Scans 128 bytes starting at offset 952 of the structure in a0 to find the maximum value, then uses that value to compute an offset into the structure for a table of 30 entries.
- `frag_move_clr_movea_rts`: Short code fragment that copies a0 to the stack, then clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then copies the top of the stack to a0, then returns.
- `allocate_and_initialize_object`: Allocates 630 bytes of memory, then calls a second function passing the allocated pointer and a size from a structure pointed to by a4, storing the returned value into a global variable at offset a fixed address.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `install_handler_table_by_mode`: Reads a word at offset 48 of a structure accessed through a global base pointer in a6 and compares it against values 1, 2, and 3.
- `update_sprite_positions_and_scroll`: Advances a global frame counter, reads a type byte from a circular table of 32 entries, and if the type equals 3 computes a base pixel position by multiplying a value by 2848 and adds it to a global base address; stores this as two 16-bit words at offsets 2 and 6 in four consecutive 8-byte output records.
- `build_copper_display_list`: Copies color values from a global data block into the custom color registers, replicates eight word entries within a table at a global pointer, then builds two sets of display list segments writing move and skip instructions with chip memory addresses into a buffer pointed to by a0.
- `emit_blitter_sprite_commands`: Loops 176 times building an Agnus blitter command stream in the buffer at a0, emitting move commands for four sprite rows per iteration with vertical offsets stepping by 32 pixels.
- `write_four_blitter_move_commands`: Writes four pairs of 16-bit words into the buffer at a0, each pair consisting of a command word (offsets 352, 360, 368, 376) and an address word formed by combining d6 minus 8 shifted left by 8 bits with d7 plus successive offsets of 0, 8, 16, and 24.
- `write_two_blitter_move_commands`: Writes two pairs of 16-bit words into the buffer at a0, each pair consisting of a command word (offsets 368 or 376) and an address word formed by combining d6 minus 8 shifted left by 8 bits with d7 plus offsets of 16 or 24.
- `blit_four_sprite_rows_to_screen`: Computes a chip-memory destination address from pixel coordinates in d0 and d1 using sub-pixel offsets from a structure at a2, then waits for the blitter to be idle and issues four consecutive blit operations via a coprocessor call, advancing the source pointer by a stride each time and checking DMA state between transfers.
- `blit_three_sprite_slices_vertically`: Computes a chip-memory destination address from pixel coordinates in d0 and d1 using sub-pixel offsets from a structure at a2, waits for the blitter to be idle, then loops four times issuing blit operations with BLTCON0 set to either 3066 or 2826 depending on a bit test against d2, advancing the destination by a stride each iteration.
- `blit_sprite_batch_with_dma_control`: Reads a count from a global variable and loops that many times over a table of 24-byte entries pointed to by another global, enabling DMA in the DMACON register before the loop.
- `swap_copper_lists_vbi`: Waits for vertical blank by polling VPOSR, then swaps two Copper display list pointers stored in global variables and writes one to COP1LCH. Decrements a countdown counter; when it reaches zero, calls another routine and a sprite-update helper with entity 250, and sets BPLCON0 to either 33728 or 33760 depending on a global flag.
- `render_map_tiles_via_blitter`: Reads tile indices from a global map buffer, optionally cycling an animation counter stored at offset 16000 of the current row pointer, looks up tile graphics in a global table, and issues four blit operations per tile to copy 32-pixel-wide strips into chip memory using a destination buffer derived from a global pointer, looping over 18 rows and 11 columns before restoring DMA control.
- `build_copper_display_lists`: Checks a global flag; if set, it builds two Copper display lists by calling a helper routine to obtain each buffer pointer.
- `update_copper_sprite_positions`: Checks a global flag; if nonzero, loads a sprite data pointer, computes pixel positions from hardware registers masked to 4 bits, and writes three copper-move entries per sprite (8 bytes each) into a display list buffer using an SMC operand for the previous value.
- `frag_clr_cmpa_bcs_rts`: Short code fragment that clears the memory at a0 (advancing a0), then compares a0 with a1, then branches if the carry flag is set, then returns.
- `frag_subq_move_dbra_rts`: Short code fragment that subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `compute_blit_parameters_from_descriptor`: Reads multiple width, height, and dimension fields from a structure in a6, performs chained multiplications and shifts to compute chip-memory byte counts and bitplane word widths, storing results into a global work area at a fixed address.
- `render_sprite_layers_blitter`: Checks a global flag and if set, reads sprite dimensions from a parameter structure, then loops over up to four sprites calling a blit helper with incrementing screen offsets.
- `queue_sprite_blit_commands`: Checks two bits in a global status byte and returns if either is clear, otherwise clears bit 1.
- `process_input_and_scroll_display`: Checks two global counters; if one is nonzero and the other is zero it calls a color-scaling routine using values from offsets 20 and 21 of the state structure, decrements that counter, then shifts 8 words forward in a table starting at offset 20.
- `build_copper_display_list_2`: Waits for the DMAEN bit in DMACONR to clear, then initializes blitter control registers BLTDMOD, BLTDPTH, BLTCON0, BLTCON1 and BLTSIZE. It reads a parameter structure from a0 to determine row count and sprite dimensions, computes a vertical offset, and stores scaled values into a global state area.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (andi.w) and then falls through into the code that follows, with no return of its own.
- `build_display_list_commands`: Writes a sequence of coprocessor command words into a display list buffer pointed to by a global pointer, including move commands with coordinates from global variables, loops that emit four sprite-pair entries with stride 640 and three with stride 9000, and a conditional block copying fourteen words from a table at an optional second source.
- `update_sprite_direction_and_bounds`: Extracts a 3-bit direction index from a global byte by shifting right 3 bits, OR-ing with its complement, and masking to 3 bits, then stores it back.
- `frag_move_movea_clr_dbra_rts`: Short code fragment that copies 12288 to a fixed memory address, then copies an address to a0, then copies 7 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then copies 4096 to a fixed memory address, then returns.
- `initialize_display_hardware_state`: Calls a setup routine then copies two global pointer values into other globals.
- `initialize_audio_and_render_status`: Calls a setup routine then clears all four audio volume registers (AUD0VOL through AUD3VOL) to zero.
- `render_character_grid_via_blitter`: Loops over rows controlled by a counter derived from d6 minus one, and within each row iterates 51 columns reading byte codes from a buffer pointed to by a3.
- `update_max_priority_index`: Computes a table entry address by shifting the index in d0 left by four and adding it to a base table, then reads the 16-bit value at offset 8 of that entry.
- `start_audio3_dma_playback`: Checks whether audio channel 3 DMA is already active via a global flag, then reads a sound entry from a table indexed by a global variable shifted left by four.
- `process_keyboard_scancode`: Reads a byte from the CIAA keyboard serial data register and dispatches on its value: arrow keys (odd codes in the range 87-95) select an entry in a local control structure at a fixed address, fire/attack keys (51, 55) cycle a sub-index, key 65 sets fields on the object pointed to by a global pointer, and keys 97/99/101 swap saved state from a 16-byte-per-entry table with the current object data.
- `frag_clr_movea_tst_bne_rts_move_addq`: Short code fragment that clears d1, then copies an address to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then returns, then copies the memory at an offset from a0 to d1, then adds 1 to d1, then returns.
- `append_unique_to_list`: Reads a count from offset 42 of a structure pointed to by a6 and computes an entry size as twice the count plus 20.
- `store_record_in_buffer`: Checks whether a global counter has reached 19 and exits if so.
- `test_objects_against_rectangles`: Iterates over an array of object pointers and a table of rectangular regions, testing each object's bounding box (offsets 68-74) against each rectangle for overlap.
- `check_entity_pair_collisions`: Iterates over pairs of active entities from a global table, testing bounding-box overlap using screen coordinates at offsets 68 through 74.
- `process_object_zone_collisions`: Iterates over a list of active objects (checked via bit 3 clear and bit 1 set at offset 64) and tests each against a table of 15 twelve-byte zone entries for bounding-box overlap using coordinates at offsets 68-74.
- `filter_active_objects_by_screen_bounds`: Iterates over an array of 80-byte object structures starting from a global pointer, testing each object's coordinates at offsets 4 and 6 against screen boundaries computed from two global scroll values.
- `dispatch_active_object_handlers`: Loops over the active object list using a global count, reading each object's type byte at offset 1 and calling the corresponding handler from a jump table indexed by that type.
- `convert_pixel_to_screen_offset`: Takes two pixel coordinates in d0 and d1, shifts each right by 2 to convert to tile units, subtracts scroll offsets from a global structure at offsets 54 and 56 (with a vertical bias of 68), then checks whether the result falls within a 384-by-244 tile region.
- `convert_pixel_to_inner_screen_offset`: Similar to another coordinate conversion routine but uses tighter bounds: after shifting inputs right by 2 and subtracting scroll offsets from a global structure at offsets 54 and 56 (with a vertical bias of 68), it checks whether the horizontal result is between 50 and 365 and the vertical result is between 18 and 241.
- `invoke_slot_handler_table_entries`: Loops 16 times over a table of 32-byte entries starting from a global pointer.
- `frag_movea_adda_moveq_tst_beq_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then adds 256 to a0, then loads 8 into d0, then tests the memory at a0, then branches if the last result was zero, then adds 32 to a0, then loops back while counting down d0, then returns.
- `populate_sprite_entity_slots`: Loops up to 20 times over a 16-byte-per-entry table pointed to by a global pointer, finding the first entry whose first word is zero.
- `update_spawner_slot_positions`: Loops over 20 entries of a 16-byte table, advancing each active entry's position by its velocity and calling convert_pixel_to_screen_offset to check visibility.
- `initialize_secondary_object_slots`: Scans a table of 8 twelve-byte entries pointed to by a global pointer for the first inactive slot (word at offset 0 equal to zero), then stores decremented values of d5 and d6 as x and y positions, computes two random-derived signed offsets scaled by 2 and 4 respectively (stored at offsets 4 and 6 with constants subtracted), clears the word at offset 10, and repeats for a count in d4.
- `update_projectile_positions`: Loops over eight projectile slots, advancing each position by its velocity and calling a visibility check routine.
- `spawn_object_in_free_slot`: Stores a parameter from d0 into a global variable, then loops up to 8 times searching a table of 12-byte entries (accessed via a global pointer) for a free slot.
- `update_enemy_spawns_and_collisions`: Loops over eight 12-byte enemy entries, advancing each active entry's position by its velocity and decrementing a countdown timer.
- `spawn_and_check_sprite_collisions`: Loops over up to 16 eight-byte entries from a global table, calling another routine with each entry's pixel coordinates at offsets 4 and 6.
- `frag_jsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_jsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `update_object_velocity_and_clamp_position`: Updates velocity fields at offsets 8 and 10 of the structure in a6 by adding acceleration values from offsets 76, 14, and 12.
- `test_sprite_collisions_with_bounce`: Tests two groups of collision entries from a table pointed to by a5+58, selecting offsets based on signed values at offsets 8 and 10 of the structure in a6.
- `frag_move_add_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then adds d0 to the memory at an offset from a6, then clears the memory at an offset from a6, then returns.
- `test_sprite_collisions_without_events`: Similar to another collision routine but without looping over multiple entries or setting event flags.
- `test_bitmap_cell_at_coordinates`: Computes a byte address in a bitmap buffer by combining two coordinate values (shifted right by 6) with a row stride from a global variable and a base pointer.
- `update_flyer_state_machine`: Processes the entity state machine for the object pointed to by a6, branching on the state word at offset 30 to adjust speed and altitude fields, set or clear status flags in the byte at offset 20, and compute a descent rate from offsets 34 and 36.
- `process_entity_state_machine`: Processes an entity state machine stored in a structure pointed to by a6, dispatching on bit flags at offset 20.
- `initialize_object_entry_fields`: Looks up an object pointer from a global table indexed by d2, then writes type value 42 at offset 0, subtype 4 at offset 1, adds 48 to d0 and stores it at offset 4, adds 96 to d1 and stores it at offset 6, clears the byte at offset 20 and the word at offset 10, and sets the word at offset 48 to 5.
- `write_pixel_to_bitplane_memory`: Computes a bitplane address by multiplying a global stride value at offset 50 of a structure by d3, adding d2, and combining with a global base pointer.
- `read_byte_from_global_data_table`: Checks two global flags; if both conditions pass, reads a 16-bit value from offset 2 of the structure at a fixed address, doubles it to index into a subtable, loads a word from that subtable entry, then uses that word minus 1 as an index into a byte table loaded from a global pointer and returns the byte in d1.
- `frag_move_rts_2`: Short code fragment that copies 57005 to d0, then copies d0 to d1, then returns.
- `frag_movea_adda_move_lsl_clr_bset_rts`: Short code fragment that copies an address to a0, then copies a0 to a1, then adds 4 to a1, then copies the memory at an offset from a0 to d0, then shifts d0 left by 1, then adds d0 to a1, then clears the memory at a1, then sets bit 0 of a fixed memory address, then returns.
- `frag_tst_beq_cmpi_bge_move_rts`: Short code fragment that tests d0, then branches if the last result was zero, then compares d0 with 5, then branches if the comparison was greater or equal, then copies 4 to d0, then returns.
- `pack_sprite_data_to_chip`: Reads four 16-bit values from a source structure, scales each by dividing by 4 via a helper call, and stores them into an output buffer along with additional bytes from global variables.
- `initialize_display_hardware`: Waits for the DMA bit in DMACONR to clear, opens two libraries via OpenLibrary and stores the handles into global variables, then clears COLOR00 and COLOR16.
- `configure_bitplane_control_registers`: Selects a BPLCON0 value by testing two global flags: starts with 25088, switches to 16896 if either flag is nonzero.
- `initialize_sprite_display_lists`: Checks a global flag; when zero, reads bytes from a data table at offsets 38 through 45 to populate sprite control words in a structure at a fixed address and fills a local table with three entries of shifted byte values, each followed by 1023 and 0.
- `init_level_geometry_tables`: Reads a base pointer from a global variable and populates a large table of coordinate offsets by repeatedly adding fixed increments, with branching on two global mode flags that select alternative offset sets.
- `frag_move_addi_movea_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then adds 80000 to d0, then copies d0 to a fixed memory address, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then returns.
- `initialize_memory_layout_pointers`: Reads a base address from a global variable and stores it into multiple global variables, each offset by a fixed constant (such as 32000, 2400, 9600, etc.) to set up distinct pointer regions.
- `initialize_scene_bitmaps_and_blits`: Parses a tagged data block by scanning for sentinel words, loads chip-memory pointers from globals, then queues multiple blit commands via a descriptor structure at a fixed address (setting destination offset, planemask, dimensions, source and mask pointers) before performing a copper-wait-synchronized full-screen clear using BLTCON0 with a 511-pixel planemask.
- `copy_data_by_mode_selector`: Selects one of three source pointers (from globals at offsets corresponding to the value 1, 2, or default in a global variable) based on a mode word stored in another global.
- `load_level_palette_and_sprite`: Reads a level entry from a table indexed by a global counter (stride 48 bytes), storing two words into globals, copying another word to a third global, and reading a type word.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (andi.b, btst.l) and then falls through into the code that follows, with no return of its own.
- `load_level_graphics_and_sprites`: Mutes all four audio channels, then loads graphics data for the current level by indexing into a table with the level number multiplied by 25.
- `draw_sprite_grid_from_map`: Computes a base address from two indexed tables using a row index and a column index, then iterates over a grid of map bytes; for each non-zero byte it fills a blit control structure with source pointer, destination offset (incrementing by 6 horizontally and 48 vertically), and a command value of 7, then calls a sprite-drawing routine.
- `load_first_scene_data`: Reads a word at offset 66 of a structure in a6, decrements it by one, and multiplies by 25 to compute an index.
- `run_disk_drive_selection_loop`: Computes a row offset by multiplying the input in d0 minus one by 52, then loops up to two times reading a byte from offset 435 of a structure pointed to by a global pointer and comparing it (minus 48) against the row index.
- `load_second_scene_data`: Carves three sub-pointers out of a global chip-memory pointer by advancing it by 7680, 1920, and 30720 bytes respectively, storing each into separate globals.
- `load_large_scene_data`: Carves four sub-pointers from a global chip-memory pointer by advancing it through offsets of 23168, 4096, and 1024 bytes, storing them into globals.
- `load_mid_scene_data`: Carves two sub-pointers from a global chip-memory pointer by advancing it 3840 bytes, storing the base into a global and the advanced pointer into another.
- `load_small_scene_data`: Carves two sub-pointers from a global chip-memory pointer by advancing it 4608 then 1152 bytes, storing them into globals.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `load_wide_scene_data`: Carves two sub-pointers from a global chip-memory pointer by advancing it 9216 then 2304 bytes, storing them into globals.
- `load_tall_scene_data`: Carves one sub-pointer from a global chip-memory pointer by advancing it 44800 bytes.
- `load_narrow_scene_data`: Carves two sub-pointers from a global chip-memory pointer by advancing it 3072 then 768 bytes, storing them into globals.
- `load_compact_scene_data`: Carves one sub-pointer from a global chip-memory pointer by advancing it 5120 bytes.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `load_final_scene_data`: Carves three sub-pointers from a global chip-memory pointer by advancing it through offsets of 23040, 4608, and 1152 bytes, storing them into globals.
- `load_sprite_with_bitmap_descriptor`: Advances the global allocation pointer by 12289 bytes, stores the base into a global variable, then calls the decompression routine with resource index 275 from a compressed data source.
- `load_sprite_with_alternate_descriptor`: Advances the global allocation pointer by 12096 bytes to store a base in one global variable, advances it further by 4032 bytes for a second global, then calls the decompression routine with resource index 0 from a different compressed data source.
- `load_sprite_with_wide_dimensions`: Advances the global allocation pointer by 14400 bytes and stores the base into a global variable, then calls the decompression routine with resource index 25 from a compressed data source.
- `load_multi_sprite_group_with_copy`: Advances the global allocation pointer by 1600 bytes for a base and by 4432 bytes total, stores two globals, then calls the decompression routine with resource index 50.
- `load_large_sprite_group_batch`: Advances the global allocation pointer by 7184 bytes for a base and by 9968 bytes total, stores two globals, then calls the decompression routine with resource index 75.
- `load_large_sprite_with_memory_clear`: Advances the global allocation pointer by 47360 bytes and stores the base into a global variable, then calls the decompression routine with resource index 100 using a different global as the source pointer.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `load_single_tall_sprite_descriptor`: Advances the global allocation pointer by 19200 bytes and stores the base into a global variable, then calls the decompression routine with resource index 150 from a compressed data source.
- `load_two_sprites_from_one_block`: Advances the global allocation pointer by 20224 bytes and stores the base into a global variable, then calls the decompression routine with resource index 175.
- `load_two_sprites_with_split_pointers`: Advances the global allocation pointer by 3840 bytes and stores the base into a global variable, then calls the decompression routine with resource index 200.
- `load_sprite_group_with_trailing_copy`: Advances the global allocation pointer by 5120 bytes for one base and by 5376 bytes total for a second base, stores both globals, then calls the decompression routine with resource index 225.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `load_first_graphics_chunk`: Advances the global decompression pointer by 38400 bytes, stores it as a base in another global, and calls a routine to decode an RLE stream from a compressed source into that buffer.
- `load_second_graphics_chunk`: Advances the global decompression pointer by 4480 bytes to set a secondary base pointer, then advances it further by 12289 bytes.
- `load_small_graphics_chunk`: Advances the global decompression pointer by 5120 bytes and stores it in a dedicated global.
- `load_fourth_graphics_chunk`: Advances the global decompression pointer by 6400 bytes and stores it in a dedicated global.
- `load_fifth_graphics_chunk`: Advances the global decompression pointer by 3840 bytes and stores it in a dedicated global.
- `load_sixth_graphics_chunk`: Advances the global decompression pointer by 11520 bytes and stores it in a dedicated global.
- `load_seventh_graphics_chunk`: Advances the global decompression pointer by 47360 bytes to set a base, then further by 2000 bytes to set a secondary base.
- `initialize_game_state_and_hardware`: Clears several global variables, calls multiple initialization routines including one that loads data from pointers in global addresses, checks bit 4 of a result to conditionally clear COLOR00 and COLOR16 registers and write DMACON values.
- `initialize_level_entity_tables`: Populates three dispatch tables at fixed memory locations with function pointers and data addresses, then clears several global counters.
- `copy_template_data_to_structure`: Loads a destination structure pointer from a global variable and selects one of three source templates (at fixed addresses) based on a mode value in a global variable.
- `populate_loader_dispatch_table`: Fills a 40-entry global function-pointer table at a fixed address with addresses of scene-data and sprite-loading routines.
- `frag_move_clr_bchg_addq_andi_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then clears a fixed memory address, then flips bit 7 of a fixed memory address, then adds 1 to a fixed memory address, then masks a fixed memory address with 15, then returns.
- `main_game_loop`: Initializes copper display parameters, waits for vertical blank by polling DMACONR bit 6, then repeatedly calls subroutines to update sprites, scroll the display, process input, and dispatch object handlers in a continuous loop.
- `tick_countdown_and_process_frame`: Saves all registers, then tests a global word counter at offset 970 of a data block; if it is positive, decrements it by one and increments a separate global tick counter.
- `initialize_game_and_enter_main`: Performs a delay loop of 30000 iterations, checks bit 14 of the CIAA interrupt request register, clears eight sprite position registers to -1, and calls the system's CloseLibrary.
- `return_constant_2`: Returns the constant -21555 in d0 to the caller without any other effect.
- `update_entity_with_two_state_animation`: Tests bit 0 of the byte at offset 6 of the structure in a4 and clears the active flag if set, then adds the velocity word at offset 14 to the x-position at offset 2.
- `frag_addq_move_jsr_tst_bne_clr_bra`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then calls another routine, then tests d0, then branches if the last result was not zero, then clears the memory at a4, then jumps to another point in the code.
- `spawn_entity_with_two_state_cycle`: Reads a sub-index from offset 18 of the structure in a4, increments it, masks to one bit (cycling between 0 and 1), and writes it back.
- `update_entity_with_boundary_steering`: Tests bit 0 of the byte at offset 6 of the structure in a4 and clears the active flag if set, then adds velocities from offsets 14 and 16 to positions at offsets 2 and 4.
- `spawn_entity_with_four_state_cycle`: Increments a sub-index at offset 18 of the structure in a4, masks it to two bits (cycling 0 through 3), and uses that value scaled by 64 to compute two pointers into chip memory regions from globals.
- `spawn_projectile_from_entity_3`: Checks bit 0 at offset 6 of the entity structure pointed to by a4; if set, clears the entity state word at offset 0 and applies velocity offsets from fields 14 and 16 to position fields 2 and 4.
- `advance_entity_and_test_collision`: Advances an entity's position by its velocity fields at offsets 14 and 16 of the structure in a4, increments a frame counter at offset 16 by 3, then tests collision at the entity center (position plus 16) via a subroutine call.
- `frag_move_jsr_tst_bne_clr_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then calls another routine, then tests d0, then branches if the last result was not zero, then clears the memory at a4, then jumps to another point in the code.
- `spawn_entity_from_second_table`: Increments a sub-index at offset 18 of the structure in a4, masks to two bits (cycling 0 through 3), and uses that value scaled by 32 to compute two pointers into chip memory regions loaded from different globals than the four-state variant.
- `update_bouncing_entity_with_spawn`: Tests bit 0 of the byte at offset 6 of the structure in a4 and clears the active flag if set, then adds velocities from offsets 14 and 16 to positions at offsets 2 and 4 and increments the vertical velocity by 2.
- `update_entity_position_check`: Adds two 16-bit velocity values stored at offsets 14 and 16 of the structure in a4 to accumulators d5 and d6, writes the updated positions back to offsets 2 and 4 of the same structure, then calls a routine that converts pixel coordinates to a screen offset.
- `spawn_entity_with_eight_state_cycle`: Reads a sub-index from offset 12 of the structure in a4, uses it scaled by 64 to compute two pointers into chip memory regions from two different globals (one offset by 1920, the other by 640).
- `advance_projectile_step`: Updates a projectile entity by adding its velocity components (from offsets 14 and 20) to its position, checks for collision via a boundary test routine, then increments a step counter at offset 18; when the step count reaches 8 it resets the entity state and sets target coordinates at offsets 28 and 30 by adding fixed offsets of 144 horizontally and 48 vertically to the current position.
- `spawn_projectile_from_object`: Updates an object's screen position by adding scroll offsets from a global table, then calls a coordinate conversion routine; if valid, it allocates a 24-byte projectile entry in a linked list (advancing the count and tail pointer), stores the converted coordinates and two function pointers, increments a spawn counter, and resets the object state after 16 spawns.
- `spawn_projectile_pair_from_table`: Reads a direction flag from bit 0 of offset 6 in the structure pointed to by a4, resets the state word at offset 0 if set, then loops twice over entries from a table indexed by offsets 16 and 18 of that structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_bclr_rts`: Short code fragment that copies d1 to the memory at an offset from a6, then clears bit 1 of the memory at an offset from a6, then returns.
- `check_boundary_collision_and_adjust`: Loads a data table pointer, checks a word at offset 64 for zero, then reads an index from offset 2 of that structure to select a word entry.
- `update_position_and_spawn_on_collision`: Clears a word at offset 10 of the structure in a6, toggles bit 0 of the byte at offset 33, then reads a frame counter from offset 48 (incrementing and masking to 8 bits).
- `handle_object_interaction_and_spawn`: Checks a flag at offset 20 of the structure in a6 and an item type between 5 and 7 from a table, then decrements a counter at offset 48 and sums bytes from a data block to verify a checksum.
- `update_camera_from_position`: Clears bit 1 of the byte at a6, then conditionally sets it if a global variable equals 11.
- `update_entity_scroll_and_queue_blit_3`: Updates an entity's scroll direction by comparing its X position against a global reference, resets animation timers on direction change, advances a frame counter masked to 15 using a speed value at offset 56, and queues a blit operation via two helper routines.
- `update_entity_scroll_and_queue_blit_2`: Manages entity scroll direction by comparing its X position against a global reference, resets animation timers on direction change, and queues blit operations with computed screen coordinates for directional scrolling states 1, 2, or 3.
- `update_entity_scroll_and_queue_blit`: Computes a scroll direction (1, 2, or 3) from the entity Y position relative to a global reference, resets animation timers on change, and queues a type-9 blit message with sprite-table offsets when conditions allow.
- `build_blit_messages_and_update_camera`: Populates one or more 18-byte blit message structures at a global ring-buffer pointer (advanced by 18 each time, with a count incremented), encoding tile-map source addresses computed from a base table pointer and an index derived from fields in the object structure in a6, along with screen coordinates and text-string pointers selected based on flag bits at offsets 20 and 3 of that structure.
- `build_blit_message_and_update_camera`: Populates a message structure in a0 with type 1, two coordinate words from d0 and d1, a long constant, a pointer from a2, and the value 8 at offset 14.
- `spawn_projectiles_update_entity`: Reads position words at offsets 4 and 6 of the structure in a6, calls a routine to check validity, then allocates up to four 24-byte entries from a global pool writing type, position, and pointer fields.
- `advance_flyer_position_and_spawn`: Advances the flyer's vertical position by adding a frame counter at offset 46, increments a step counter at offset 48 each frame (with an extra jump of 125 when a sub-step threshold at offset 22 exceeds 7), and calls two external routines to check for collisions or boundaries.
- `plot_tile_color_at_grid`: Computes a grid cell offset by dividing two 16-bit coordinates from the caller's frame at offsets 4 and 6 by 64 (adding one to each quotient), then multiplies the row index by a stride value read from a global table at offset 50.
- `update_projectile_and_spawn_effects`: Updates a projectile or moving entity by applying its velocity offset to position, bouncing direction when a countdown timer expires, and cycling through a 64-entry lookup table for an animation frame.
- `spawn_enemy_formation`: Clears a field at offset 8 of the structure in a6, then if bit 1 or 2 of the flags byte at offset 20 is set, runs a countdown from 50 ticks (offset 48) with a phase counter at offset 46; during the first six ticks it calls a blitter routine three times to draw shapes and checks for collision via another routine.
- `update_flyer_animation_and_effects`: Advances an animation frame counter modulo 8 at offset 50 of the structure in a6, loading sprite data from a lookup table into offsets 32 and 46.
- `update_flyer_state_and_spawn`: Clears a 16-bit flag at offset 54 of the structure in a6, conditionally sets it based on bit 7 of a global variable and whether the value at offset 56 is between 20 and 80 exclusive, then adjusts velocity components at offsets 12 and 14 by comparing position values at offsets 4, 6, 8, and 10 against global coordinates.
- `update_flyer_state_spawn_projectile`: Updates the flyer entity state machine stored at offsets 46, 48, 50, 52, 54, and 56 of the structure in a6, cycling through an animation frame table when a countdown timer expires or adjusting vertical velocity based on a random call.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_projectile_and_spawn_effects_2`: Updates a projectile entity pointed to by a6: registers itself in a global pointer table indexed by half its ID, decrements a countdown timer at offset 48, and when that timer expires attempts to allocate one of four spawn slots from a table at a fixed address (calling a sound routine with the slot index plus an offset) or sets a bit in a bitmask byte.
- `frag_tst_bne_move_movea_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then copies 1 to the memory at an offset from a6, then copies a fixed memory address to a0, then copies the memory at an offset from a6 to d0, then copies an indexed entry from a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_clr_btst_beq_movea_move_bra`: Short code fragment that clears the memory at an offset from a6, then tests bit 0 of the memory at an offset from a6, then branches if the last result was zero, then copies a fixed memory address to a0, then copies the memory at an offset from a6 to d0, then copies an indexed entry from a0 to the memory at an offset from a6, then jumps to another point in the code.
- `toggle_animation_frame_and_spawn`: When bit 1 of the flags at offset 20 is clear, decrements a countdown word at offset 48; otherwise when that countdown reaches zero, toggles an animation frame byte at offset 47, resets the countdown to 16, calls spawn_projectile_from_entity with type 10, stores the frame byte into a global table indexed by the value at offset 66, and if bit 0 of the flags at offset 5 is set extends the countdown to 30000.
- `spawn_projectile_from_entity`: Decrements a countdown at offset 48 of the entity structure, reads two coordinates from offsets 4 and 6, calls another routine to test or create something, and if the result is nonzero allocates a 24-byte entry from a global pool by incrementing a count and advancing a pointer.
- `update_entity_state_and_spawn_3`: Updates an entity's animation timer at offset 50, toggling bit 0 of the flags byte at offset 53 and reloading the timer from offset 66 when it expires.
- `update_entity_state_and_spawn_2`: Decrements a timer at offset 50 of the entity structure, then adjusts velocity components at offsets 12 and 14 based on comparisons of position fields at offsets 4 and 6 against global boundary variables and a threshold at offset 10.
- `update_entity_state_and_spawn_projectile`: Updates an entity's velocity components at offsets 12 and 14 based on its state flags, increments an animation counter at offset 46 (wrapping modulo 8), selects a sprite type from a lookup table indexed by animation frame and direction, then conditionally spawns a projectile into a global entity list when the value at offset 52 is nonzero.
- `spawn_projectile_from_entity_2`: Sets bit 4 of the entity flags, wraps an animation index modulo 8, and looks up a sprite type from a table indexed by animation and direction.
- `update_flyer_combat_state_machine`: Initializes seven data registers with small constants, calls a routine, then checks whether the 16-bit field at offset 0 of the structure in a6 is zero; if so it loads coordinates from offsets 4 and 6, calls another routine, stores a long constant at offset 58 of the structure in a5, and calls a third routine.
- `update_flyer_state_machine_1`: Manages a flyer object's state via a 16-bit state field at offset 48 of the structure in a6, checking a threshold at offset 4 and a counter at offset 24 to set sub-state values at offsets 54 and 56.
- `decrement_flyer_countdown_timer`: Compares the 16-bit word at offset 54 of the structure in a6 with 1; if equal it returns.
- `check_flyer_timer_and_advance_state`: Tests the 16-bit word at offset 54 of the structure in a6; if zero it returns.
- `handle_flyer_state_one_entry`: When the 16-bit state field at offset 48 of the structure in a6 equals 1, tests bit 1 of the flags byte at offset 64; if set, transitions the state to 2 with sub-state 6, draws two sprites via a blitter routine at offsets derived from the position fields at offsets 4 and 6, halves the animation counter at offset 8, and plays sound effect 13.
- `update_flyer_state_machine_2`: Manages a flyer object's state via a 16-bit state field at offset 48 of the structure in a6, resetting it to zero and setting offset 52 to three when it equals two.
- `update_flyer_state_spawn_projectiles_2`: Updates the flyer object state by decrementing timers at offsets 54 and 56, cycling an animation frame counter masked to 3 bits at offset 50, and conditionally spawning projectiles in a loop of up to five iterations when a flag at offset 64 has bit 1 set.
- `update_flyer_state_spawn_projectiles`: Updates the flyer object state by decrementing timers at offsets 50 and 56, cycling an animation frame counter masked to 3 bits at offset 50, setting a direction index at offset 46, and adjusting velocity fields at offsets 12 and 14 based on position and a global timer.
- `spawn_projectiles_from_object_table`: Loops over a table of 10-byte entries indexed by a counter, calling a collision-check routine for each entry against the object in a6; when a hit occurs it appends a 24-byte event record to a global queue at a buffer pointer, setting type 1 or type 2 depending on bit 2 of the flags byte at offset 20 of the object structure.
- `process_player_state_machine`: Processes player state transitions using input bits, updating animation frame counters, velocity fields at offsets 10-14, and sprite direction at offset 52 of the structure in a6, then calls collision checks and camera scrolling.
- `process_player_input_and_physics`: Reads joystick bits from a global input word and applies horizontal and vertical velocity changes to the player structure in a6, clamping velocities against bounds at offsets 8 through 15.
- `clamp_camera_scroll_bounds`: Clamps camera position fields at offsets 4 and 6 of the structure in a6 against minimum bounds derived from tile coordinates in the structure pointed to by a5, zeroing velocity fields when clamped.
- `frag_btst_beq_move_bset_moveq_jsr_rts`: Short code fragment that tests bit 2 of the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to the memory at an offset from a5, then sets bit 1 of a fixed memory address, then loads 2 into d0, then calls another routine, then returns.
- `toggle_pause_and_advance_timer`: Tests bit 3 of a global flags word; if clear and bit 2 of the byte at offset 20 in a6 is set, it sets bit 3 of that global word, otherwise it clears both bit 2 of the byte at offset 20 and bit 3 of the global word; then if word at offset 22 equals 254 it clears that word and, if word at offset 36 is less than 1019, increments it by 4.
- `query_and_cache_collision_result`: Averages the values at offsets 68 and 72 into d0 and offsets 70 and 74 into d1, calls another routine with those averages, and if the result is zero clears a global flag byte; otherwise if that flag was already set it loads a cached long from a global address into offset 4 of the structure in a6, or if the flag was clear it sets the flag to 1 and stores the current value at offset 4 into the global cache.
- `process_player_state_machine_2`: Processes player state transitions using input bits, updating animation frame counters, velocity fields at offsets 10-14, and sprite direction flags in the structure pointed to by a6.
- `frag_move_bra_4`: Short code fragment that copies 30 to d5, then copies 65535 to d6, then copies 184 to d4, then jumps to another point in the code.
- `spawn_projectile_fleet`: Reads a bitmask from a routine, derives a direction value, then loops over eight entries in a global table to initialize inactive slots with type 3, computed coordinates from registers d4-d6 and the structure at a6, and an active flag.
- `frag_move_bra_5`: Short code fragment that copies 17 to d5, then copies 160 to d4, then jumps to another point in the code.
- `frag_move_moveq_movea_tst_beq_adda_dbra`: Short code fragment that copies 3 to a fixed memory address, then loads 4 into d0, then copies a fixed memory address to a0, then tests the memory at a0, then branches if the last result was zero, then adds 32 to a0, then loops back while counting down d0, then jumps to another point in the code.
- `spawn_entity_type_one`: Checks that a counter at offset 40 of the structure in a6 exceeds 30, subtracts 30 from it, sets bit 1 of a global flag byte, and initializes an entity structure pointed to by a0 with type 1, animation speed 3, a frame value shifted left by a global shift amount, position derived from the parent structure offsets plus register values, and velocity -8.
- `frag_clr_bra`: Short code fragment that clears d5, then jumps to another point in the code.
- `spawn_entity_type_two`: Sets a global mode value to 7, loads an entity pointer from a global address, exits if that entity is already active, then checks the counter at offset 40 of the structure in a6 exceeds 30 and subtracts 30.
- `frag_move_bra_6`: Short code fragment that copies 146 to d5, then copies 70 to d6, then jumps to another point in the code.
- `spawn_entity_type_five`: Sets a global mode value to 15, loads an entity pointer from a global address, exits if already active, then checks the counter at offset 40 of the structure in a6 exceeds 95 and subtracts 95.
- `frag_move_moveq_bra`: Short code fragment that copies 60 to d5, then copies 120 to d4, then loads 1 into d6, then jumps to another point in the code.
- `frag_move_moveq_movea_tst_beq_adda_dbra_2`: Short code fragment that copies 3 to a fixed memory address, then loads 2 into d0, then copies a fixed memory address to a0, then tests the memory at a0, then branches if the last result was zero, then adds 32 to a0, then loops back while counting down d0, then returns.
- `spawn_entity_type_four_with_collision`: Checks the counter at offset 40 of the structure in a6 exceeds 50, subtracts 50, and initializes an entity with type 4, animation speed 2, frame value 30 shifted left by a global shift amount, velocity from d5 and d6, position from parent offsets plus register values.
- `toggle_fire_button_state`: If the word at offset 22 in a6 is zero it clears bit 2 of the byte at offset 20; then if bit 2 of that byte is set it toggles bit 0 of the byte at offset 64, and if the result is zero it clears bit 2 of the byte at offset 20, otherwise it clears bit 0 of the byte at offset 64.
- `update_flyer_velocity`: Sets state field at offset 76 to 4, queries a table entry using offsets 4 and 6 plus computed row/column, then reads joystick bits.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `expand_run_length_encoded_data`: Copies a block of longwords from a source buffer to a destination buffer in a loop, appends two zero longwords as a terminator, calls another routine, then decodes run-length-encoded byte pairs from the source: each pair consists of a count and a value byte that is written repeatedly to the destination until the end of the encoded region is reached, finally storing the total decoded byte count in d7.
- `decode_run_length_sprite_row`: Reads a 10-byte sprite descriptor from a global pointer, storing total length, row count, and source offset into globals.
- `copy_block_on_phase_boundary`: Increments d2 and masks it to three bits; if the result is nonzero it returns immediately, otherwise it copies longwords from a source pointer loaded from a global address plus offset 10 into a destination pointer loaded from another global address, using a count from a third global variable shifted right by 2, with a dbra loop back to the copy.
- `open_device_and_execute_io`: Multiplies d0 and d1 by 512 into d5 and d6, saves a0 in d7, calls FindTask, AddPort with a port structure, and OpenDevice; if the device opens successfully it fills the IO request with command 2, stores the scaled values and the saved pointer, issues DoIO, changes the command to 9, zeroes one field, issues a second DoIO, then removes the port and closes the device before restoring registers.
- `allocate_and_initialize_resource`: Opens a resource by ID (1005 or 1006 depending on a flag at offset 4 of the structure in a4) via the graphics library, then calls an initialization function with the handle and a parameter from the structure.
- `frag_move_lsl_jsr_dbra_rts_2`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 8, then copies a fixed memory address to d0, then copies d0 to a fixed memory address, then calls another routine, then loops back while counting down d0, then returns.
- `compute_bitwise_hash_value`: Accumulates a value into d0 by adding a global variable repeatedly over a loop count from another global, then multiplies the sum by a third global and subtracts a fourth.
- `blit_tiles_with_source_masking`: Loops over rows specified by a count at offset 0 of the structure in a1, waiting for the blitter to be idle each iteration.
- `blit_tiles_with_conditional_copy`: Similar to the other tile blitter but only performs a blit when a bit from a mask word at offset 8 of the structure in a2 is set for the current row index.
- `blit_tiles_with_fixed_control`: Loops over rows from a count at offset 0 of the structure in a1, computing source and destination addresses by multiplying row indices with stride values from two descriptor structures.
- `build_copper_list_and_wait`: Writes a sequence of copper move instructions into a buffer pointed to by a0, starting at address 224 decimal.
- `read_joystick_direction_fire`: Reads a 16-bit value from the custom joystick data register at address a fixed address indexed by the port number in d1, extracts directional bits (up, down, left, right) and fire-button transitions via XOR-shift edge detection, then checks CIAA_PRA for the disk-side fire button state, accumulating a bitmask of pressed directions and fire buttons into d0 before returning.
- `read_mouse_delta_and_buttons`: Reads the mouse movement register JOY0DAT, subtracts the previously stored value from a global variable to compute horizontal delta.
- `blit_tile_grid_with_scaling`: Performs a nested loop blitting a grid of tiles using the blitter with BLTCON0 set to 2544.
- `decode_keyboard_scancode_input`: Reads a byte from the CIAA serial data register and compares it against several scancode values (118, 61, 63, 60, 62).
- `blit_memory_via_blitter`: Waits for the blitter to be idle by polling bit 6 of DMACONR, then programs the Blitter with source pointer in a0, destination and pattern from d0, BLTCON0 set to 2544 or 3580, and size from offset 4 of the table in a1.
- `frag_clr_move_cmp_bne_divu_dbra_rts_2`: Short code fragment that clears d0, then copies a fixed memory address to d0, then compares d0 with a0, then branches if the last result was not zero, then copies 10 to d0, then divides d0 by 1 (unsigned), then loops back while counting down d0, then loops back while counting down d1, then returns.
- `transform_palette_entries`: Waits for vertical blank by polling bit 2 of VHPOSR until it changes, then loops over a range of word entries in a buffer pointed to by a0.
- `compute_grid_layout_and_blit_tiles`: Computes a blitter data size and control word from dimensions at offsets 6, 8, 10, and 12 of the structure in a6, stores them into a global descriptor, then calls a tile-grid blit routine with the source pointer.
- `update_scroll_and_player_position`: Reads horizontal and vertical scroll positions from global variables, divides the horizontal value by 8, builds a blitter control block, and calls a tile-grid blit routine.
- `draw_recursive_sprite_grid`: Loads a sprite descriptor table into a4, reads starting coordinates from offsets 0 and 2, and a base index from offset 8.
- `blit_single_sprite_at_index`: Scales the index in d0 by 64 to offset into a global sprite data pointer in a5 and by 4 to offset into a global mask pointer in a4, then fills a blitter control block at a fixed address with those pointers, position values from d6 and d7, and control word 15, and calls a masked tile blit routine.
- `print_null_terminated_string_glyphs`: Checks a global flag word; if nonzero, copies the string pointer from a1 to a0, advances drawing coordinates d6 and d7 by 10 each, then loops reading bytes from the string until a null terminator is found, calling a glyph translation and blit routine for each character with the return address saved on the stack.
- `translate_keycode_and_blit_glyph`: Translates an ASCII keycode in d0 into a glyph index: uppercase letters A-Z map to 0-25 with a line offset of -3, digits 0-9 map to 30-39 with a line offset of +1, period maps to 26, comma to 27, pipe to 28, colon to 29 each with offset -2, space advances the line position by 6, and code 1 sets the line height from d5 and advances it by 16.
- `fill_buffer_with_spaces_dots`: Sets a global flag to 1, clears two other global words, then fills 19 bytes starting at a global buffer with space characters (32).
- `process_text_input_and_render`: Reads the CIAA serial data register for keyboard scancodes, handles special keys (backspace at 125, delete at 127) and applies character substitutions including lowercase-to-uppercase conversion and a shift-key mapping table, then appends accepted characters to a text buffer at a global offset while checking against a maximum length.
- `frag_lea_lsl_adda_move_rts`: Short code fragment that loads the address of a location in the code into a0, then shifts d0 left by 5, then adds d0 to a0, then copies a2 to the memory at an offset from a0, then copies a1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `initialize_sprite_slot_and_blit`: Stores position words from d6 and d7, clears two fields, sets a flag to 1 at offset 24, copies four dimension or attribute words from d1 through d4, and saves pointers from a1 and a2 into a 32-byte slot in a global table indexed by d0 shifted left by 5.
- `update_enemy_spawn_state_machine`: Loops over eight 32-byte entries in a global table, checking each entry's active flag at offset 0 and testing whether its position (offsets 0 and 2) falls within a bounding box of the camera viewport stored in globals.
- `read_validated_entry_values`: Walks through seven consecutive 32-byte entries starting at a fixed address.
- `initialize_display_and_palette_data`: Saves a2, builds a control structure in a local buffer with five words (four zeros and one value of 31), loads two global pointers into d0 and d1, calls a blit routine with the control structure and two local data tables, then calls another routine.
- `reset_sprites_and_transform_palette`: Builds a blitter control block with zero source coordinates, destination offset 32, and control word 31, then calls a tile-grid blit routine.
- `initialize_game_state_machine`: Initializes the Amiga chipset registers (DMACON, BPLCON, COP1LCH, DDFSTRT/DSTRT, DIWSTRT/STOP, BLT registers) and clears sprite positions.
- `frag_bra_2`: Short code fragment that jumps to another point in the code (2 times in a row).
- `dispatch_screen_panel_state_machine`: Dispatches on a global state variable (values 0 through 8) using a jump table, selecting one of nine screen-panel layout states.
- `refresh_screen_panels_and_palette`: Selects three sprite or tile panels by reading global index variables, computing table addresses with stride multipliers of 54 and 56 bytes, and calling a blit routine for each panel.
- `frag_move_jsr_movea_rts`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then copies 20 to d6, then copies 40 to d7, then copies an address to a0, then copies an address to a1, then calls another routine (2 times in a row), then returns.
- `decode_and_pack_bitfield_data`: Converts up to 10 ASCII characters from a global buffer into 5-bit nibbles, applying a checksum subtraction of index times 27 masked to 5 bits.
- `close_libraries_and_reset_coprocessor`: Calls CloseLibrary twice via the Exec base, passing two different global library pointers.
- `return_constant_3`: Returns the constant -21555 in d0 to the caller without any other effect.
- `relocate_loaded_hunk_data`: Scans forward through a linked structure looking for entries with type codes 1001 (1001) and 1004 (1004), storing their addresses in global variables.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (btst.l, cmpi.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_move_subi`: Short code fragment that merges 192 into d0, then copies the memory at a2 to d6, then merges 0 into the memory just below a4 (moving a4 down), then subtracts an address from d0.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs two instructions (ori.b, btst.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs two instructions (ori.b, subi.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs three instructions (ori.b, bset.b, ori.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte_bra`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception, then jumps to another point in the code.

### @PART-II_1200 (raw code file, load address unknown)

- `frag_subi_eori_bset_rts`: Short code fragment that subtracts 7 from d3, then exclusive-ors 21580 into d6, then sets bit d1 of the memory at an offset from a1, then returns.
- `frag_cmpi_moveq_movea_move_lsl_add_rts`: Short code fragment that compares the memory at an offset from a6 with 1584, then loads 4 into d1, then copies an address to a0, then copies the memory at an offset from a0 to d4, then copies the memory at a5 to d0, then shifts d0 left by 3, then adds d1 to d0, then copies an indexed entry from a0 to a0, then returns.

### @PART-II_500 (raw code file, load address unknown)

- `frag_subi_eori_bset_rts_2`: Short code fragment that subtracts 7 from d3, then exclusive-ors 21279 into d6, then sets bit d1 of the memory at an offset from a1, then returns.
- `frag_suba_move_rts`: Short code fragment that subtracts 8313 from a1, then copies the memory just below a4 (moving a4 down) to the memory just below a4 (moving a4 down), then subtracts a0 from a1, then copies a1 to d7, then returns.
- `frag_move_andi_addi_lsr_rts`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a5, then masks the memory at a0 with an address, then adds 26 to the memory at a0, then shifts d0 right by 2, then masks d0 with 15569, then copies the memory at a3 (advancing a3) to d7, then returns.
- `frag_eori_adda_move_movea_rts`: Short code fragment that exclusive-ors an address into the memory at a4 (advancing a4), then adds d1 to a6, then copies d0 to the memory at a6, then copies the top of the stack to a6, then returns.

### @PART-I_1200 (raw code file, load address unknown)

- `frag_subi_eori_bset_rts_3`: Short code fragment that subtracts 7 from d3, then exclusive-ors 25237 into d6, then sets bit d1 of the memory at an offset from a1, then returns.
- `frag_move_subq_lsl_or_rts`: Short code fragment that copies an indexed entry from a0 to d0, then copies d6 to d0, then subtracts 8 from d0, then shifts d0 left by 8, then copies d7 to d1, then merges d1 into d0, then copies d0 to the memory at a0 (advancing a0), then returns.
- `frag_lea_move_mulu_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a2 to d6, then copies an address to d1, then multiplies d0 by the memory at a3 (unsigned), then copies d2 to d0, then copies the top of the stack to d4, then loops back while counting down d0, then returns.
- `frag_moveq_subi_add_adda_move_rts`: Short code fragment that loads 68 into d6, then subtracts 50 from an indexed entry from a6, then adds d0 to d1, then adds d1 to a1, then copies d5 to the memory at an offset from a1 (5 times in a row), then returns.
- `frag_moveq_subi_add_adda_move_rts_2`: Short code fragment that loads 68 into d6, then subtracts 50 from an indexed entry from a6, then adds d0 to d1, then adds d1 to a1, then copies d5 to the memory at an offset from a1 (5 times in a row), then returns.

### @PART-I_500 (raw code file, load address unknown)

- `frag_move_andi_addi_lsr_rts_2`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a5, then masks the memory at a0 with an address, then adds 26 to the memory at a0, then shifts d0 right by 2, then masks d0 with 15569, then copies the memory at a3 (advancing a3) to d7, then returns.
- `frag_eori_move_cmpi_clr_rts`: Short code fragment that exclusive-ors 14 into the memory just below a1 (moving a1 down), then copies an address to the memory at an offset from a0, then compares the memory at an offset from a4 with 1548, then clears the memory at a4, then returns.
- `frag_cmpi_moveq_movea_lea_move_lsl_add`: Short code fragment that compares the memory at an offset from a6 with 1584, then loads 4 into d1, then copies an address to a0, then loads the address of a location in the code into a0, then copies the memory at a5 to d0, then shifts d0 left by 3, then adds d1 to d0, then copies an indexed entry from a0 to a0, then returns.

### @Menu (raw code file, load address unknown)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_cmp_sub_movem_rts`: Short code fragment that compares d1 with a4, then subtracts d7 from the memory at a4, then restores saved registers from the stack, then returns.
- `frag_btst_move_adda_rts`: Short code fragment that tests bit d4 of the memory at a0, then copies an indexed entry from a3 to the memory just below a4 (moving a4 down), then adds d1 to a0, then copies the memory at a0 to d0, then returns.
- `frag_eor_asr_subq_not_add_rts`: Short code fragment that exclusive-ors d4 into d2, then shifts d4 right by d2, then subtracts 7 from d6, then inverts d7, then adds d3 to d6, then returns.
