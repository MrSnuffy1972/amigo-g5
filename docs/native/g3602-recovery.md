# Game 3602 (FantasyFlyer v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03602). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4866306 top-level bytes in 155 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 19 of 19 units identical (bytes and relocations), 22 raw-word lines |
| Functions named and described | pass, 311 of 311 named (0 author symbols), 311 of 311 described (216 by rule, 80 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1893 of 1893 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 423124 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3663 of 3664 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 782175 |
| code | 13980 |
| data | 4070143 |
| padding | 8 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 1372 | 90 |
| LOADER | 1 | 401 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 86 | 74 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 105 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 82 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1559 | 66 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 51 | 29 |
| @PART-II_1200 (raw code file, load address unknown) | 1 | 0 | 0 |
| @PART-II_500 (raw code file, load address unknown) | 1 | 0 | 0 |
| @PART-I_1200 (raw code file, load address unknown) | 1 | 0 | 0 |
| @PART-I_500 (raw code file, load address unknown) | 1 | 0 | 0 |
| @BLUE3.1 (raw code file, load address unknown) | 1 | 0 | 0 |
| @BLUE3.2 (raw code file, load address unknown) | 1 | 0 | 0 |
| @BLUE3.4 (raw code file, load address unknown) | 1 | 0 | 0 |
| @BLUE3.5 (raw code file, load address unknown) | 1 | 0 | 0 |
| @M39-THR (raw code file, load address unknown) | 1 | 0 | 0 |
| @M4Z-EX4 (raw code file, load address unknown) | 1 | 0 | 0 |
| @Menu (raw code file, load address unknown) | 1 | 7 | 1 |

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
- runtime segment an address: 21 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 63 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 665 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `handle_interrupt`: Checks if a byte is zero and returns immediately if so, otherwise clears an interrupt enable register and returns the stack contents.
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
- `frag_lea_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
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

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `copy_and_process_data_blocks`: Copies data blocks between memory locations using a loop, clears remaining bytes, and processes byte sequences with conditional logic for data manipulation.
- `copy_and_process_data_3`: Copies data from a source buffer to a destination, processes bits using a lookup table, and writes null bytes at the end.
- `increment_and_check_2`: Increments a word value in a data register, performs a bitwise AND with seven, and returns early if the result is zero.
- `manage_device_io_operations`: Sets up device I/O operations by managing ports, opening devices, performing input/output operations, and cleaning up resources before returning.
- `load_and_execute`: Loads a value from a table using an index, performs conditional operations based on a status flag, and executes library calls to configure device settings.
- `frag_move_lsl_jsr_dbra_rts`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 8, then copies a fixed memory address to d0, then copies d0 to a fixed memory address, then calls another routine, then loops back while counting down d0, then returns.
- `compute_normalized_value`: Accumulates values in a loop, performs multiplication and subtraction operations, stores the result to a memory location, and returns a normalized value from the result.
- `setup_blitter_dma_loop`: Configures blitter DMA operations in a loop, calculating memory addresses and setting hardware registers for multiple blitter transfers based on bit testing.
- `configure_blitter_registers`: Sets multiple blitter hardware registers including BLTBPTH, BLTCON0, BLTCON1, BLTCPTH, BLTDPTH, and BLTSIZE with values from register parameters and memory locations.
- `setup_blitter_dma`: Configures blitter registers for DMA operations using parameters from multiple sources, including buffer addresses and size values, then loops through a counter to perform the setup for each iteration.
- `configure_blitter_dma`: Sets up blitter parameters for memory transfers by calculating offsets and sizes, writing values to hardware registers, and looping through a counter to process multiple DMA operations.
- `fill_dma_table`: Populates a DMA table with sequential word values starting from 224, writes swapped byte pairs to memory locations, and calls another routine before clearing a hardware register.
- `read_joystick_status`: Reads joystick input status from hardware registers, performs bit testing and manipulation on the values, and returns a combined status word indicating various button states.
- `calculate_joystick_delta`: Computes the difference between current and previous joystick positions, checks button states using hardware registers, and returns a value combining movement data with button status flags.
- `perform_blitter_operations`: Executes nested loops to configure blitter registers for multiple DMA operations, calculates memory addresses based on input parameters, and updates counters for each iteration of the process.
- `process_keyboard_input`: Reads a byte from the keyboard serial register, compares it against specific values, performs bit manipulation on the result, and sets a global variable based on conditional tests.
- `frag_lsl_move_add_adda_rts`: Short code fragment that shifts d1 left by 1, then copies a fixed memory address to d0, then adds d0 to d1, then adds d1 to a0, then copies the memory at a0 to d0, then returns.
- `frag_btst_beq_move_clr_rts`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then copies 1 to a fixed memory address, then clears d0, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then clears d0, then returns.
- `execute_dma_sequence`: Configures blitter registers for initial DMA transfer, then executes a loop to perform multiple DMA operations with varying parameters, updating memory addresses and counters for each iteration.
- `frag_clr_move_cmp_bne_divu_dbra_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then compares d0 with a0, then branches if the last result was not zero, then copies 10 to d0, then divides d0 by 1 (unsigned), then loops back while counting down d0, then loops back while counting down d1, then returns.
- `update_color_palette`: Reads vertical position register values, calculates color component values based on input parameters, and writes modified color values to hardware color registers for palette updates.
- `calculate_dma_parameters`: Performs multiplication operations on width, height, and depth values to compute memory offsets and DMA transfer parameters for blitter operations.
- `update_joystick_coordinates_2`: Reads joystick position values from hardware registers, shifts the X coordinate right by 3 bits, stores the coordinates in a table, and calls another routine to process the data.
- `update_joystick_counter`: Increments a global counter, masks it to 3 bits, tests if it's non-zero, and branches to different locations based on the result.
- `manage_frame_counter`: Manages a frame counter by testing a bit in a register, comparing with a global value, incrementing or decrementing the counter based on conditions, and performing address calculations to access specific memory locations.
- `update_joystick_coordinates`: Updates joystick coordinates by reading from hardware registers, performing arithmetic operations on position values, applying boundary checks to constrain coordinates within specified ranges, and setting up blitter DMA parameters based on the updated values.
- `configure_blitter_dma_3`: Configures blitter DMA loop parameters by calculating memory addresses using shift and add operations, preparing a data structure with coordinates.
- `setup_blitter_parameters`: Configures blitter DMA loop parameters by calculating memory addresses using shift and add operations, preparing a data structure with coordinates and flags, and calling another routine to execute the blitter operations.
- `process_input_string`: Checks a global variable for zero value, advances an address pointer if the condition is met, reads bytes from memory until encountering a null terminator, and calls another routine for each byte read.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_cmpi_bne_move_blt_bgt_subi_bra`: Short code fragment that clears d3, then compares d0 with 73, then branches if the last result was not zero, then copies 65533 to d3, then compares d0 with 65, then branches if the comparison was less, then compares d0 with 90, then branches if the comparison was greater, then subtracts 65 from d0, then jumps to another point in the code.
- `frag_cmpi_blt_bgt_subi_addi_move_bra`: Short code fragment that compares d0 with 48, then branches if the comparison was less, then compares d0 with 57, then branches if the comparison was greater, then subtracts 48 from d0, then adds 30 to d0, then copies 1 to d3, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares d0 with 46, then branches if the last result was not zero, then copies 26 to d0, then copies 65534 to d3, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares d0 with 44, then branches if the last result was not zero, then copies 27 to d0, then copies 65534 to d3, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_3`: Short code fragment that compares d0 with 124, then branches if the last result was not zero, then copies 28 to d0, then copies 65534 to d3, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_4`: Short code fragment that compares d0 with 58, then branches if the last result was not zero, then copies 29 to d0, then copies 65534 to d3, then jumps to another point in the code.
- `frag_cmpi_bne_addi_bra`: Short code fragment that compares d0 with 32, then branches if the last result was not zero, then adds 6 to d6, then jumps to another point in the code.
- `frag_cmpi_bne_addi_move_bra`: Short code fragment that compares d0 with 1, then branches if the last result was not zero, then adds 16 to d7, then copies d5 to d6, then jumps to another point in the code.
- `calculate_dma_addresses`: Calculates memory addresses for DMA operations by multiplying an input value by 60, adding it to a base address, performing shift operations on the input, and preparing data structure parameters for blitter operations.
- `initialize_buffer`: Sets a global variable to one, clears two other global variables, then fills a buffer with spaces and subsequently fills another section with periods.
- `handle_w_key_input`: Checks if the 'w' key is pressed and updates a table entry with specific values.
- `process_keyboard_input_2`: Reads a byte from the keyboard serial register, compares it against specific values, performs character conversion and validation, and stores valid characters in a buffer while managing the buffer index.
- `frag_cmpi_bne_move_bra_5`: Short code fragment that compares d1 with 127, then branches if the last result was not zero, then copies 32 to d0, then jumps to another point in the code.
- `frag_tst_bne_cmpi_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then compares d0 with 63, then branches if the last result was not zero, then copies 77 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_6`: Short code fragment that compares d0 with 44, then branches if the last result was not zero, then copies 77 to d0, then jumps to another point in the code.
- `validate_and_convert_character`: Validates if a byte value falls within lowercase 'a' to 'z' range, converts it to uppercase, checks a global flag, and conditionally sets a specific value based on the validation result.
- `frag_cmpi_bne_move_bra_7`: Short code fragment that compares d0 with 90, then branches if the last result was not zero, then copies 87 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_8`: Short code fragment that compares d0 with 81, then branches if the last result was not zero, then copies 65 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_9`: Short code fragment that compares d0 with 87, then branches if the last result was not zero, then copies 90 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_10`: Short code fragment that compares d0 with 77, then branches if the last result was not zero, then copies 59 to d0, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_cmpi_blt_bgt_bra`: Short code fragment that compares d0 with 48, then branches if the comparison was less, then compares d0 with 57, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `manage_keyboard_buffer`: Compares a joystick value with a threshold, updates a buffer pointer based on the comparison result, writes a byte to the buffer, increments a counter, and manages a decrementing timer.
- `setup_graphics_parameters`: Copies values from global memory locations to a local table, calculates a multiplication result, calls another routine with the table, and updates several global variables.
- `frag_lea_lsl_adda_move_rts`: Short code fragment that loads the address of a location in the code into a0, then shifts d0 left by 5, then adds d0 to a0, then copies a2 to the memory at an offset from a0, then copies a1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `initialize_dma_structure`: Initializes a DMA structure with coordinate values, flags, and pointers by calculating memory addresses using shift operations, storing various parameters including coordinates, flags, and memory addresses in the structure.
- `frag_lea_move_tst_beq_clr_bra`: Short code fragment that loads the address of a location in the code into a6, then copies 7 to d6, then tests the memory at a6, then branches if the last result was zero, then tests the memory at an offset from a6, then branches if the last result was zero, then clears the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_tst_beq_subq_bra`: Short code fragment that copies the memory at an offset from a6 to d7, then copies the memory at an offset from a6 to d5, then tests the memory at an offset from a6, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code.
- `validate_and_configure_blitter`: Validates coordinate boundaries against global limits and configures blitter DMA parameters including memory addresses and transfer counts.
- `check_condition`: Loads word values from memory locations, compares them against a constant, and returns zero if the comparison fails or the loaded value if it passes.
- `initialize_color_table`: Clears color table entries and sets specific color values including a final value of 31 in the table entry at offset 8.
- `clear_color_entries`: Clears memory locations in a color table by setting longword values to zero, then performs a loop to clear additional entries with specific offsets.
- `configure_blitter_dma_2`: Sets up blitter DMA operations by configuring multiple hardware registers including BLTAFWM, BLTAMOD, BLTBPTH, BLTCMOD, BLTCON0, BLTCPTH, BPL1MOD, BPL2MOD, BPLCON0, BPLCON1, BPLCON2, DDFSTOP, DDFSTRT, DIWSTOP, DIWSTRT, DMACON, SPR0POS, SPR1POS, SPR2POS, and SPR3POS with specific values based on input parameters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception.

### @Menu (raw code file, load address unknown)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
