# Game 3045 (CastleWarrior v1.0b): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03045). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1867334 top-level bytes in 79 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 360 of 360 named (0 author symbols), 360 of 360 described (143 by rule, 174 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4167 of 4167 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11859 of 11859 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 107282 |
| code | 50448 |
| data | 1709595 |
| padding | 9 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 1830 | 124 |
| castle | 3 | 9853 | 170 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 108 | 35 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 49 | 28 |

## Cases handled

- CastleWarrior_v1.0b/CastleWarrior_v1.0b.hdf: hard-disk image (AmigaDOS OFS, 2080 blocks): its filesystem parses and all 42 files in it are byte-identical to the extracted tree CastleWarrior_v1.0b_hdf, which is recovered file by file; no block outside the filesystem holds data
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/BAR1_1.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (26168 -> 46400 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/BAR1_2.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (26196 -> 46400 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/BAR3_1.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (19132 -> 34620 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/BAR4_1.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (23632 -> 31401 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/BAR4_2.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (23276 -> 31401 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/BARBARE2.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (15876 -> 37360 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/BRUITS: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (21504 -> 21915 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/DECO1.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (30404 -> 59857 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/DECO2.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (6580 -> 19169 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/DECO4.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10144 -> 32768 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/DELPHINE: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1572 -> 4261 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/FIN.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (27872 -> 34816 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/FOND3.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (16936 -> 22529 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/FOND4.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (16936 -> 22528 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/HIGHTSCO.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (9464 -> 15780 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/MONST1_1.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (20980 -> 34432 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/MONST1_2.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (23048 -> 34432 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/MONSTRE5.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (8652 -> 16945 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/MONSTRE6.MAT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (22800 -> 36913 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/SAMPLE1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (31256 -> 32825 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/SAMPLE2: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (28904 -> 29691 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/SAMPLEA: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (31144 -> 33565 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/SAMPLEB: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (17496 -> 20777 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/SAMPLEY: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (27664 -> 29789 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/SAMPLEZ: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (25316 -> 30346 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/SORCIER.COM: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (24716 -> 32000 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/SPECIAL1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (22652 -> 29365 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/bar3_2.mat: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (19240 -> 34620 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/monstre2.mat: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (17060 -> 26072 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/monstre3.mat: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (21988 -> 29464 bytes)
- CastleWarrior_v1.0b/CastleWarrior_v1.0b_hdf/CastleWarrior/data/toyota5tri: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4112 -> 41561 bytes)
- 4 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- `save_and_reset_hardware` (castle): copies several hardware register values into saved global variables, then writes constants to several hardware registers and resets certain globals. Kind: disk hardware check. Pass path: The routine initializes hardware registers and sets up CIAB_PRB in a specific sequence that likely triggers a disk drive response or reads back a value from a hardware register, indicating a check for the presence of a valid disk or specifi.
- `frag_bclr_moveq_dbra_bsr_rts` (castle): Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then loops back while counting down d0, then calls another routine (2 times in a row), then returns. Kind: disk hardware check. Pass path: CIAB_PRB is read and modified, then looped to verify hardware state; successful check proceeds to sub_0_AC0E and sub_0_AC18.
- `poll_and_update_port` (castle): Polls a hardware port for a specific bit pattern, then sets and clears bits in another port in a loop while calling another routine, effectively implementing a bit manipulation sequence. Kind: disk track check. Pass path: the loop exits when bit 4 of CIAA_PRA is clear, indicating a valid track sync or data presence.
- `poll_and_update_port_2` (castle): Polls a hardware port for a specific bit pattern, then sets and clears bits in another port in a loop while calling another routine, followed by a delay loop with a fixed counter. Kind: disk track check. Pass path: The routine polls CIAB_PRB and manipulates bits in a loop, likely checking for specific disk sector patterns or sync marks. If the check passes (i.e., expected bit patterns are detected), execution continues normally; if not, it may trigger.
- `configure_io_port_settings` (castle): Clears a specific bit in a hardware port register, writes configuration values to memory locations, calls another routine to update port states, and implements a polling loop with bit testing for device status. Kind: disk hardware check. Pass path: The routine reads from CIAB_PRB and sets specific bits, suggesting a check on hardware state or disk drive status. If the check passes (no error condition), it continues loading; if not, it may jump to an error handler or return early..
- `latch_status_into_four_words` (castle): Clears bit 3 of a global status byte, sets bit 7, and writes the result ORed with the top bit into four 16-bit slots of the local frame. Kind: disk hardware latch status check. Pass path: The routine writes to CIAB_PRB to latch status into four words, suggesting a hardware-based check that verifies disk drive or peripheral state. The specific sequence of setting and clearing bits in CIAB_PRB followed by writing to memory loc.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `jump_to_bitmask_update_and_call`: Jump stub: passes control straight on to bitmask_update_and_call.
- `initialize_game_and_launch_task`: Loads a library base from a global pointer, calls two of its functions with setup parameters, installs exception vectors and relocation count, then processes a memory operation whose result is stored in a global.
- `frag_tst_bmi_mulu_adda_rts`: Short code fragment that tests d2, then branches if the last result was negative, then multiplies d2 by 24 (unsigned), then adds d2 to a1, then returns.
- `frag_bset_movem_moveq_bsr_bclr_move_rts`: Short code fragment that sets bit 6 of a fixed memory address, then saves registers on the stack, then loads 2 into d0, then calls another routine, then clears bit 6 of a fixed memory address, then restores saved registers from the stack, then copies a location in the code to the stack, then returns.
- `frag_move_cmp_beq_dbra_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then loops back while counting down d0, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `create_and_start_task`: Initializes a structure via another routine, clears the longword at offset 172, allocates memory of size in d4 with flags 65536, and stores the start and end pointers at offsets 58 and 62.
- `clear_registers_and_stack`: Loads a pointer and a long value from the stack, clears registers a1 through a6 by subtracting their values from themselves, and sets registers d1 through d7 to zero.
- `frag_pea_move_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_movem_jsr_movea_moveq_tst_beq_addq`: Short code fragment that saves registers on the stack, then calls another routine, then copies d0 to a0, then loads 0 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code.
- `initialize_structure_with_data`: Copies data from a fixed memory location to a newly allocated structure, setting specific fields including a length, flags, and several long values.
- `wait_for_process_and_exit`: Calls another routine that returns two values in d0 and d1, saves them, then calls exec.Wait to block until a process event.
- `frag_movem_lea_jsr_lsr_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a3, then calls another routine, then shifts d0 right by 2, then copies d0 to the memory at an offset from a3, then restores saved registers from the stack, then returns.
- `fill_memory_with_patterns`: Allocates memory, fills a range with the word 4eb9 and a function pointer, and then fills a subsequent range with the word eeee.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `frag_move_addq_bsr_tst_beq_movea_rts`: Short code fragment that copies d2 to the stack, then adds 4 to d0, then copies d0 to d2, then calls call_alloc_mem, then tests d0, then branches if the last result was zero, then copies d0 to a0, then copies d2 to the memory at a0, then adds 4 to d0, then copies the top of the stack to d2, then returns.
- `frag_move_bra`: Short code fragment that copies the memory just below a1 (moving a1 down) to d0, then jumps to another point in the code.
- `frag_movem_lea_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then restores saved registers from the stack, then returns.
- `frag_bsr_lsl_movea_addq_rts`: Short code fragment that calls another routine, then shifts d0 left by 2, then copies d0 to a1, then adds 4 to a1, then returns.
- `process_memory_operation`: Performs a memory operation involving a function call, string copying, and updating a global counter before returning.
- `install_three_vectors_and_set_reloc_count`: Saves three old exception vector entries into globals, replaces each vector with a new routine address, then stores a shifted pointer value into a global field and returns.
- `frag_move_rts`: Short code fragment that copies a location in the code to d0, then returns.
- `frag_movem_bsr_movea_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies d0 to a6, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_move_cmp_bne_addq_bcs`: Short code fragment that saves registers on the stack, then loads 0 into d3, then copies an indexed entry from a0 to d1, then compares d1 with an indexed entry from a2, then branches if the last result was not zero, then adds 1 to d3, then compares d3 with d0, then branches if the carry flag is set, then jumps to another point in the code.
- `frag_addq_cmpa_bcc_suba_movem_rts`: Short code fragment that adds 1 to a0, then compares a1 with a0, then branches if the carry flag is clear, then subtracts a0 from a0, then restores saved registers from the stack, then returns.
- `frag_exg_sub_subq_move_pea_addq_rts`: Short code fragment that exchanges d0 and a6, then subtracts d0 from the top of the stack, then exchanges d0 and a6, then subtracts 6 from the top of the stack, then copies the memory at an offset from a6 to the stack, then pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_cmpi_bne_movem_bsr_rts`: Short code fragment that compares the memory at a1 with an address, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_cmpi_bne_movem_bsr_rts_2`: Short code fragment that compares the memory at a1 with an address, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_cmp_bne_moveq_rts`: Short code fragment that copies a location in the code to d0, then compares d0 with a1, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_move_rts_4`: Short code fragment that copies a location in the code to the stack, then returns.
- `frag_move_beq_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then returns.
- `process_string_data`: Reads bytes from a source buffer through a0 and writes them to a destination table through a1, stopping when it encounters a space character or reaches the end of the input.
- `frag_jsr_moveq_move_rts`: Short code fragment that calls the routine whose address is in a1, then loads 255 into d0, then copies d0 to d1, then returns.
- `tiny_moveq_move_rts`: Small routine of 3 instructions that loads 0 into d0, then copies d0 to d1, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies d1 to the memory at a0, then copies d0 to d1, then returns.
- `frag_move_rts_5`: Short code fragment that copies a location in the code to d0, then copies d0 to d1, then returns.
- `frag_movea_bsr_jsr_move_rts`: Short code fragment that copies d1 to a0, then calls another routine, then copies a location in the code to a1, then calls another routine (4 times in a row), then copies d0 to d1, then returns.
- `initialize_structure`: Initializes a data structure by clearing five longword fields starting at an address in a4, then conditionally stores values from d2 and d3 before returning.
- `process_and_validate_data`: Processes data values through multiple routine calls that perform calculations and comparisons, then validates results against a specific value and returns early if validation fails.
- `frag_btst_beq_move_bra`: Short code fragment that tests bit 30 of d0, then branches if the last result was zero, then copies 2 to d1, then jumps to another point in the code.
- `walk_linked_list_via_d1_index`: Saves a2, indexes a table by d1 shifted left twice, follows the pointer chain calling a subroutine until a null pointer, then returns the last value in d0 and d1.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_lea_movea_bra`: Short code fragment that loads the address of a location in the code into a1, then copies d1 to a1, then jumps to another point in the code.
- `parse_and_allocate_resource`: Parses a resource string starting with '*' and allocates memory for it, storing the string length and data.
- `frag_move_rts_6`: Short code fragment that copies an address to d0, then copies d0 to d1, then returns.
- `update_size_bounds`: Calculates a difference between a value at an offset of a structure in a3 and a value in d1, and if the difference is less than or equal to d3, updates a structure field and calls a routine through a pointer in a2.
- `modify_array_element`: Updates an array element by adding a value to it, then performs additional operations on another array element before returning.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies d3 to d0, then copies d0 to d1, then returns.
- `validate_and_process_pointer`: Validates a pointer value and processes memory locations based on its value, performing arithmetic operations and conditional jumps.
- `frag_tst_beq_add_movea_move_bsr_moveq_r`: Short code fragment that tests d1, then branches if the last result was zero, then adds d1 to d1 (2 times in a row), then copies d1 to a1, then copies the memory at a1 to d0, then calls another routine, then loads 1 into d0, then copies d0 to d1, then returns.
- `update_structure_fields`: Updates fields in a structure based on comparison results with input values, performing arithmetic operations and conditional branches.
- `init_dos_file_lock_struct`: Saves a1, writes zero to the first two longs of the struct pointed to by d2, sets fields to 82, 10000 and the ASCII bytes 'DOS', clears three more longs, then returns -1 in d0 and d1.
- `frag_tst_beq_bsr_subq_bne_rts`: Short code fragment that tests d1, then branches if the last result was zero, then calls another routine, then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `frag_movea_clr_move_rts`: Short code fragment that copies d1 to a0, then clears the memory at a0 (advancing a0) (2 times in a row), then clears the memory at a0, then copies d1 to d0, then returns.
- `initialize_entity_structure`: Allocates memory for an entity structure, initializes its fields with specific values, copies string data into the structure, and sets up pointers and counters based on the input data.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `copy_and_initialize_structure`: Allocates memory, initializes fields in a structure with specific values, copies data from one location to another using a loop, and then calls routines to process the copied data.
- `initialize_entity`: Initializes a data structure at offset 52 of the input structure, copies a string from a global table to the initialized structure, and sets specific fields in the structure including a word value at offset 20 and a long value at offset 44.
- `frag_moveq_not_bsr_move_movea_bra`: Short code fragment that loads 0 into d0, then loads 51 into d1, then inverts d1, then calls another routine, then copies d0 to d5, then copies the memory at a3 to d0, then copies a3 to a1, then calls another routine, then copies d5 to d0, then jumps to another point in the code.
- `frag_move_movem_lea_lsr_rts`: Short code fragment that copies an address to the memory at an offset from a3, then saves registers on the stack, then loads the address of a location in the code into a0, then copies a0 to d0, then shifts d0 right by 2, then copies d0 to the memory at an offset from a3, then restores saved registers from the stack, then returns.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to d0, then adds 308 to d0, then returns.
- `allocate_and_copy_memory`: Allocates memory and copies data from one location to another, handling both zero and non-zero pointer cases with different processing paths.
- `tiny_moveq_move_rts_3`: Small routine of 3 instructions that loads 0 into d0, then copies d0 to d1, then returns.
- `frag_moveq_move_bsr_tst_beq_movea_bra`: Short code fragment that loads 62 into d0, then copies 65536 to d1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a0, then copies 62 to the memory at a0, then copies an address to the memory at an offset from a1, then jumps to another point in the code.
- `update_counter_and_copy`: Loads a value into a3 register, checks if a byte at a specific offset is zero, and if not, calls another routine.
- `frag_moveq_not_bsr_bra`: Short code fragment that loads 23 into d1, then inverts d1, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `update_counter_and_copy_string`: Increments a counter in a structure and copies a string from one location to another, updating various fields in the process.
- `setup_and_copy_string`: The routine initializes several fields in a structure pointed to by a register, including setting a count and flags.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `append_name_to_path_buffer`: Copies the null-terminated string at a0 into the buffer at a2, appends a slash if the last copied character is not one, then appends the string at a1 and returns.
- `process_structure_data`: Loads a value into a3 register, compares a word at offset 20 with -2, and if equal, processes data through a loop that clears bytes until a specific count is reached.
- `set_structure_fields_and_copy`: Sets multiple fields in a structure with specific values, performs bit operations on a value, then copies a string from one memory location to another.
- `frag_pea_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `validate_and_process_string`: Loads a value from memory into a3 register, then checks if a global variable at offset 152 of the structure in a3 is non-zero.
- `frag_movem_movea_move_beq_cmpi_bne_rts`: Short code fragment that saves registers on the stack, then copies a0 to a1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then compares d0 with 58, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `build_and_register_resource_entry`: Scales d1 by four into a3, allocates a 1005-byte block at offset 52, then passes the block, d3 and the block pointer through three helper calls before restoring d3 and a3.
- `frag_moveq_cmpi_bne_rts`: Short code fragment that loads 0 into d0, then compares d1 with an address, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `set_task_userdata_or_clear`: Calls exec.FindTask, reads the task's user data field, and if the given value is zero or its flag is negative stores it back into the task structure, returning the old value in d1.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to d0, then returns.
- `modify_and_format_string`: Allocates memory and copies data, then searches for a forward slash character in a string and replaces it with a null terminator.
- `tiny_clr_move_rts`: Small routine of 3 instructions that clears (a0), then copies d0 to d1, then returns.
- `copy_indexed_string_to_buffer`: Copies a null-terminated string from a table entry selected by d1 (or a default table) into the buffer at a0, stopping at the terminator or after d3 bytes, then returns -1 in d0 and d1.
- `conditional_copy_loop`: Processes data through a conditional copy loop that handles byte-by-byte copying with specific termination conditions and updates.
- `frag_movem_moveq_bra`: Short code fragment that restores saved registers from the stack, then loads 0 into d0, then jumps to another point in the code.
- `frag_movem_movea_jsr_move_bne_exg_lea_s`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then calls another routine, then copies a location in the code to d0, then branches if the last result was not zero, then exchanges d0 and a6, then loads the address of a location in the code into a6, then sets the memory at a6 to all ones, then exchanges d0 and a6, then jumps to another point in the code.
- `frag_movem_lea_clr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then clears the memory at a6, then restores saved registers from the stack, then returns.
- `bitmask_update_and_call`: Updates a bitmask in memory at a calculated offset, then calls multiple routines through function pointers stored in the data segment.
- `frag_suba_jmp`: Short code fragment that subtracts a4 from a4, then jumps to the address in a5.
- `frag_movea_jmp`: Short code fragment that copies an address to a3, then jumps to the address in a5.
- `frag_move_andi_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 65423, then returns.
- `frag_move_addq_rts`: Short code fragment that copies the top of the stack to a fixed memory address, then adds 2 to a7, then returns.
- `push_return_address_and_set_a3`: Makes room on the stack, moves the saved return address and a3 into the new slots, loads a3 with the address of the code at 3196, sets d0 to zero and d1 to a2, then returns.
- `set_bit1_in_a1_offset_e`: Pops the return address into d1, pushes the address of the code at 3196, pushes d1 back, sets bit 1 of the byte at offset 14 from a1, and returns.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a6, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `store_routine_address`: Stores the address of the current routine into a global variable and triggers a trap exception.
- `frag_move_movem_jmp`: Short code fragment that copies a0 to a fixed memory address, then copies several registers to or from memory, then jumps to the address in a5.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a location in the code into a6, then copies d0 to the memory at a6, then loads the address of a fixed memory address into a6, then returns.
- `frag_move_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_cmpi_beq_rts`: Short code fragment that loads 4 into d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then loads 1 into d0, then returns.
- `init_two_minus2_words_and_pointer_fields`: Writes minus two as a longword at a3, advances a3, stores the new a3 into fields of a4 and a2, writes minus two again, clears a word at a4 offset 386, skips the return address and returns.
- `copy_node_offsets_to_a3_fields`: Reads two pointers from offsets four and eight of the structure at a1; if non-null, copies the longword at offset four of each pointed node into offsets 50 and 54 of a3, then pops the return address.
- `calculate_position_value`: Performs arithmetic operations on data from a structure pointed to by a0, including multiplication, addition, bit shifts, division, and accumulation to compute a final value stored at offset 198 of a2.
- `compute_scaled_time_into_a2_offset`: Loads a pointer from pc-relative memory, multiplies its first longword by 1440, adds the second, scales by 60, adds the third divided by 50, stores the result at offset 198 of a2 and restores registers.
- `frag_moveq_move_clr_btst_beq_rts`: Short code fragment that loads 0 into d1, then copies the memory at an offset from a3 to d1, then clears the memory at an offset from a1, then tests bit 1 of the memory at an offset from a3, then branches if the last result was zero, then loads 29 into d0, then copies d0 to the memory at an offset from a1, then returns.
- `handle_entity_update`: Checks if a byte at offset 29 of a1 equals two, and if so, performs a series of memory operations including loading values from structure offsets, calling a function through a1, and updating registers before returning.
- `frag_move_btst_bne_moveq_rts`: Short code fragment that copies a location in the code to d0, then tests bit d1 of d0, then branches if the last result was not zero, then loads 28 into d0, then copies d0 to the memory at an offset from a1, then returns.
- `update_entity_display`: Loads a byte from a table using d1 as an index, adds 48 to it, and stores the result at offset 5 of another table.
- `frag_neg_move_ori_btst_moveq_bchg_seq_r`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then tests bit d7 of d0, then loads 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `frag_move_addi_rts_3`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `toggle_entity_state`: Clears bit 1 of a memory location at offset 64 of a3, increments a counter at offset 294 of a3, and calls another routine.
- `manage_interrupt_flags`: Disables interrupts, writes a byte value to an array at an offset calculated from d0, sets a bit in the same array, and then re-enables interrupts using system calls.
- `frag_movem_andi_lea_movea_jsr_move_bset`: Short code fragment that saves registers on the stack, then masks d0 with 3, then loads the address of a location in the code into a0, then copies a fixed memory address to a6, then calls another routine, then copies d1 to an indexed entry from a0, then sets bit d0 of the memory at a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_bra_3`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_move_addi_rts_4`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `frag_btst_beq_bne_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.

### castle

- `initialize_castle_system`: Sets up global variables and hardware registers for castle rendering, configures display lists and interrupt handlers, then initializes entity data structures and collision masks.
- `initialize_castle_data`: Initializes castle-related global variables and hardware registers, sets up collision masks and entity states, then performs a loop to adjust a counter before finalizing data pointers and updating display registers.
- `blitter_setup_and_execute`: Configures Amiga blitter registers with specific values and executes multiple blitter operations using a loop that processes data blocks.
- `blitter_render_setup`: Sets up Amiga blitter registers for rendering operations, configures data pointers and sizes, then executes a series of blitter commands in a loop.
- `update_entity_states`: Processes entity data in a list, modifying position and state values based on conditions, then updates global variable pointers and handles collision detection logic.
- `process_tile_coordinates`: Loads data from memory into a0 register, reads a byte from a1 register, and if the byte is not -1, it processes the value through a routine and updates coordinates based on conditions.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 104 to d0, then copies 32 to d2, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 50 to d1, then calls another routine, then copies 72 to d1, then copies 129 to d0, then calls another routine, then copies 129 to d0, then copies 90 to d1, then calls another routine, then returns.
- `update_tile_flag`: Loads a byte value from a memory location, increments it if a condition is met, and stores the result back to another memory location.
- `initialize_castle_graphics`: Sets up graphics hardware registers and display lists based on a control value, manages global variables related to castle rendering state, and handles initialization of sprite data structures.
- `update_game_state`: Updates game state variables including tile data and position tracking, manages interrupt settings, and handles file operations for high score storage.
- `rotate_and_copy_pattern_data`: Rotates words of pattern data using rotate instructions and copies them to multiple memory locations with specific offsets, then copies additional pattern data from a table to corresponding memory locations.
- `update_tile_data`: Clears specific memory locations, then copies tile data from one table to another with offset calculations.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies 0 to d3, then jumps to another point in the code.
- `process_tile_data`: Copies tile data from a source table to multiple destinations with offset calculations, then applies bitwise operations based on a global flag value.
- `initialize_castle_data_2`: Initializes castle-related global variables and hardware registers, sets up collision masks and entity states, then performs a loop to adjust values in a table.
- `configure_audio_parameters`: Checks if a global variable is zero, then loads values from memory into registers and compares them with specific conditions.
- `validate_collision`: Performs collision validation by comparing coordinate values against bounds from a table, shifting values based on a calculated divisor, and sets a global flag when conditions are met.
- `update_audio_buffer`: Saves registers on the stack, loads data from memory into a1 register, and if a value at that location is zero, it copies data from another memory location to the buffer.
- `update_enemy_data`: Updates enemy position and state data, including coordinates and timers, then increments a global counter and adjusts a countdown value.
- `update_position_values`: Calculates and updates position coordinates using multiplication and bit shifting operations, then stores the results in a structure at a5 with boundary checks and clamping.
- `fill_memory_block`: Fills a memory block with repeated 32-bit values starting at an address calculated from global variables, then writes a final sequence of 32-bit values to the end of the block.
- `update_position_limits`: Updates position values with boundary checks and clamps them to specific ranges while also managing a counter variable.
- `update_sprite_pointers`: Updates sprite pointers by incrementing a table address and calling another routine until a specific value is encountered, then returns.
- `initialize_projectile_data`: Initializes projectile data structures with position, velocity, and timing information, then processes a sequence of projectile entries from a table until reaching a zero marker.
- `copy_tile_data`: Copies tile data from one memory location to another in a grid pattern, handling multiple rows and columns with specific offsets.
- `setup_blitter_dma`: Configures blitter registers for DMA transfer operations and performs multiple blitter operations with specified parameters.
- `process_sprite_rendering`: Processes sprite rendering by calculating offsets, setting up blitter parameters, and performing multiple blitter operations with dynamic sizing.
- `initialize_object_fields`: Initializes multiple fields of an object data structure including position coordinates, size values, flags, and pointer references with predefined constants, then increments a global counter.
- `frag_move_moveq_movea_bsr_rts`: Short code fragment that copies 65 to a fixed memory address, then copies 240 to d0, then copies 65 to d1, then loads 1 into d2, then copies 22204 to a0, then calls another routine, then copies 25 to a fixed memory address, then returns.
- `initialize_object_data`: Initializes object data structure fields including position, size, flags, and pointers with predefined values and increments a counter.
- `initialize_audio_channel_1`: Sets up audio channel 1 parameters including frequency, volume, and sound buffer address, then calls a routine to play the configured sound.
- `process_object_movement`: Updates object position coordinates by adding values from a data table, initializes audio parameters for sound playback, and manages linked list pointer updates for object structures.
- `update_player_coordinates`: Updates player position coordinates based on input data from a table, modifies global variables related to movement and audio state, and handles boundary condition checks for coordinate values.
- `update_position_counter`: Increments a position counter and updates related variables before checking a condition, then resets certain global values and returns.
- `adjust_movement_coordinates`: Modifies movement coordinates based on boundary checks, updates position values with increment/decrement operations, and calls audio routines to play sounds when conditions are met.
- `update_object_position`: Updates object position coordinates, handles conditional logic based on state flags, and manages linked list pointer updates for object structures.
- `process_object_list`: Iterates through a list of objects, updates their coordinates based on stored values, and advances pointers while incrementing a global counter.
- `copy_object_list`: Copies object data from one memory location to another in a loop until reaching an end marker, updating pointers as it progresses.
- `process_object_states`: Iterates through a list of objects, checking their types and updating their properties based on specific conditions.
- `check_collision_with_tile`: Performs collision detection by comparing coordinates with tile boundaries, sets a flag when collisions occur, and calls audio routines to play sounds when collision conditions are satisfied.
- `validate_coordinate_bounds`: Validates coordinate values against boundary thresholds, updates global counters when conditions are met, and calls audio routines to play sounds with delay loops before sound termination.
- `check_collision_bounds`: Tests if coordinates fall within calculated bounds using data from a table, and updates a global variable when conditions are met.
- `process_boundary_conditions`: Checks specific boundary conditions based on position values, performs coordinate comparisons, and triggers audio playback with sound buffer updates when all validation checks pass.
- `initialize_audio_channel`: Initializes audio channel 0 by writing specific parameter values from global variables to memory locations, then calls another routine to play the sound and executes a delay loop before returning.
- `initialize_game_state`: Sets initial values for multiple global variables including coordinates, flags, and audio parameters.
- `update_coordinates_and_play_sound`: Processes coordinate data from a table, updates position values in a structure, and triggers audio playback with different parameters based on calculated thresholds while managing game state counters.
- `fill_memory_pattern`: Fills memory with specific patterns by copying data from source locations and writing repeated values to destination addresses.
- `update_audio_channels`: Updates audio channel data for two channels, configuring registers with sound buffer addresses and handling channel state transitions based on specific conditions.
- `initialize_two_objects`: Initializes two object structures with identical data, setting position coordinates, flags, pointers, and incrementing a counter twice.
- `update_audio_state`: Updates audio channel configuration values and manages state variables based on conditional checks, then adjusts global counters and pointers before returning.
- `update_animation_data`: Updates animation parameters for three data streams, including position offsets and flags, then conditionally triggers audio playback and resets counters based on global state comparisons.
- `initialize_game_state_2`: Initializes multiple global variables with specific values, sets up display buffer parameters, and configures audio channel registers with fixed settings.
- `fill_memory_with_pattern`: Fills memory with repeated patterns by copying data from source locations and writing multiple values to destination addresses in nested loops.
- `render_display_elements`: Processes display buffer data by iterating through multiple memory locations and performing bit block transfers with varying parameters, updating global variables and handling specific conditions based on comparison results.
- `initialize_game_state_3`: Initializes multiple global variables with specific values, sets up sprite attribute data, and configures audio playback triggers based on game state conditions.
- `update_object_coordinates`: Updates coordinate values from a data table, performs arithmetic operations on the values, and manages game state variables including audio playback triggers and counter adjustments based on threshold comparisons.
- `copy_tile_data_2`: Copies tile data from a source buffer to multiple destination locations using bit block transfer operations with specific hardware register settings.
- `copy_tile_rows`: Copies rows of tile data from one memory location to another, processing multiple tile entries and updating pointers in a loop.
- `process_audio_sequence_0`: Loads coordinate data from a table into memory locations, handles conditional logic for audio playback triggers, and manages game state variables including sound buffer addresses and timing counters.
- `process_audio_sequence_1`: Loads coordinate data from a table into memory locations, handles conditional logic for audio playback triggers, and manages game state variables including sound buffer addresses and timing counters with different threshold values than the previous routine.
- `update_sprite_data`: Updates sprite attribute data by copying values from predefined tables and incrementing counters while setting specific flags.
- `process_sprite_attributes`: Processes sprite attribute data by checking conditions and updating pointers to different sprite data structures based on comparison results.
- `update_sprite_data_2`: Updates sprite position and state data from multiple global buffers, increments a frame counter, and conditionally triggers audio playback based on game state variables.
- `update_tile_attributes`: Processes tile attribute data by checking a condition and updating multiple memory locations with specific values, then increments a counter and calls several other routines.
- `update_audio_channels_2`: Updates audio channel configurations using data from multiple global pointers, increments a frame counter, and handles conditional logic based on channel states before returning.
- `initialize_entity_data`: Initializes multiple global variables with specific values including coordinates, timers, and state flags.
- `update_entity_state_2`: Updates entity position and state variables based on movement calculations, including boundary checks and velocity adjustments, then increments a global counter.
- `update_entity_position`: Updates entity coordinates and state variables based on movement calculations, including boundary checks and velocity adjustments, then increments a global counter.
- `update_entity_state`: Updates entity position and state variables based on coordinate calculations and threshold comparisons, modifying velocity and direction values while handling boundary checks and counter updates.
- `process_entity_movement`: Handles entity movement calculations by reading coordinates from memory, performing arithmetic operations, updating position values, and managing collision detection flags.
- `update_collision_data`: Processes collision detection parameters from a table, updates coordinate values, and checks for collisions with specific conditions before storing a result in a global variable.
- `update_collision_data_2`: Processes coordinate comparisons against threshold values from a table, updates global counters when conditions are met, and stores coordinate data into a buffer when collision checks pass.
- `render_display_elements_2`: Executes multiple rendering operations by calling different graphics routines with varying parameters, handling display buffer clearing and pattern transfers for screen updates.
- `copy_pixel_data`: Copies pixel data from a source location to multiple destination locations using bit block transfer operations with calculated offsets.
- `render_pattern_data`: Renders pattern data by calculating offsets and performing bit block transfers with specific hardware register configurations for display.
- `render_tile_pattern`: Renders tile patterns by calculating memory offsets and executing multiple bit block transfer operations with varying parameters.
- `render_sprite_pattern`: Renders sprite patterns by calculating memory addresses and performing bit block transfers with specific size and offset calculations.
- `clear_display_buffer`: Clears a display buffer by performing multiple bit block transfers with fixed parameters to fill the screen area.
- `frag_lea_move_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 31 to d7, then copies 100 to the memory at a5, then adds 16 to a5, then loops back while counting down d7, then loads the address of a fixed memory address into a5, then copies 65535 to a fixed memory address, then returns.
- `process_tile_data_3`: Iterates through tile coordinates and processes collision detection for valid tile entries, updating movement masks based on tile properties and handling boundary checks.
- `update_collision_mask`: Processes movement coordinates and updates collision detection masks based on tile data, adjusting position values and handling bit operations on mask data.
- `frag_movem_lea_adda_move_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then adds 12 to a2, then adds 12 to a3, then copies 5 to d2, then jumps to another point in the code.
- `update_animation_frames`: Manages animation frame counters by decrementing values from two memory locations, updating a global flag when values don't match, and resetting counters to zero when exceeding maximum limits.
- `update_coordinates`: Processes coordinate data from a table, adjusts values based on thresholds, and updates global counters when conditions are met.
- `increment_global_counter`: Reads a global variable from offset 18 of a structure in a6, increments it by one, and stores the result back to the same location.
- `process_input_sequence`: Reads a global variable and executes delay loops based on its value, calling another routine in each loop iteration, with conditional execution paths that may invoke additional routines or modify hardware registers.
- `update_graphics_pointer`: Updates a global pointer to graphics data by advancing it when the current byte is not an end marker, or resets it to null when the end marker is encountered.
- `update_entity_positions`: Updates position coordinates for multiple entities by adding velocity values to their current positions, then stores the results in a structured format.
- `initialize_level_data`: Initializes level-specific graphical and audio data based on a control value, updates global pointers and counters, and configures DMA and audio registers accordingly.
- `frag_movem_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies 200 to d3, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_rts_7`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_8`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_addq_rte`: Short code fragment that adds 1 to a fixed memory address, then returns from the exception.
- `clear_global_variables`: Clears multiple global variables and performs conditional operations based on tile data, updating counters and calling other routines to manage animation frames and graphics transfer.
- `copy_tile_data_3`: Copies tile graphics data from source locations to destination addresses in memory, handling multiple rows of data with specific offsets.
- `frag_movem_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then copies 7999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `copy_pixel_data_2`: Copies pixel data from a source table to a destination using indexed addressing and advances pointers based on table values.
- `transfer_graphics`: Transfers graphics data between memory locations using indexed addressing, copying pixel data in chunks and advancing pointers accordingly.
- `process_interrupt_events`: Handles interrupt processing by checking hardware interrupt flags, updating counters, managing linked list operations, and calling different routines based on condition values.
- `store_coordinates`: Stores coordinate values from a source pointer into memory locations, splitting 32-bit values into high and low word components.
- `initialize_data_block`: Initializes a data block by storing coordinate information and processing a sequence of words with bit shifting operations.
- `process_input_buffer`: Processes input buffer data by reading bytes, updating counters, and managing memory pointers for sequential data access.
- `handle_input_sequence`: Handles input sequence processing by reading configuration values, performing bit operations, and updating memory locations with processed data.
- `process_tile_data_2`: Processes tile data by extracting and combining bit fields from input values, shifting results, and storing them in a structured output format.
- `configure_graphics_data`: Configures graphics data by processing configuration values, performing bit masking operations, and storing results in memory locations.
- `setup_render_context`: Sets up render context by initializing coordinate data, processing a sequence of words with bit shifting, and managing linked list pointers.
- `read_compressed_data`: Reads compressed data from a file handle into memory, processes the decompressed bytes, and updates various global counters and pointers based on the read operation results.
- `decode_bitstream`: Reads compressed data from a buffer using bit-level operations and writes decompressed bytes to a destination, handling both literal and repeated byte sequences.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `frag_movem_movea_move_bra`: Short code fragment that saves registers on the stack, then copies a1 to a0, then copies 114 to a1, then copies 39 to d6, then jumps to another point in the code.
- `frag_movem_bra`: Short code fragment that saves registers on the stack, then jumps to another point in the code.
- `copy_and_compare_words`: Copies 8 words from one memory location to another, then performs a series of comparisons and adjustments on pairs of words from two memory regions, updating the second region with modified values based on comparison results.
- `frag_bsr_dbra`: Short code fragment that calls another routine, then loops back while counting down d7.
- `execute_infinite_loop`: Compares a value in d0 with a global word and, if they are not equal, enters an infinite loop.
- `update_global_variables`: Compares two global variables and updates them based on a condition, then copies values between global variables and calls another routine before updating a final global variable.
- `conditional_update_and_compare`: Compares two global variables and updates them based on a condition, then copies values between global variables, performs a comparison with another global variable, and updates a third global variable with the result of an addition operation.
- `read_keyboard_and_update_flag`: Reads from a hardware keyboard register, checks a bit condition, reads a keyboard serial value, sets a bit in another hardware register, waits briefly, clears the bit, and stores the keyboard value to a global variable.
- `process_joystick_input_2`: Checks joystick status bits, reads joystick movement data, determines directional input through bit manipulation, and sets corresponding flags in a global variable based on the input.
- `process_joystick_input_and_clear`: Clears a global variable, checks a bit in a hardware register, sets a flag if the bit is clear, copies a value to another global variable, clears a third global variable, reads joystick data, processes movement bits to determine direction, and updates flags based on the processed joystick input.
- `initialize_data_pointers`: Sets up multiple memory pointers in a data structure with incrementing values based on a base address loaded from a global variable, then calls another routine twice with different parameters.
- `setup_audio_addresses`: Initializes various audio-related memory addresses in a data structure with specific offset calculations from a base pointer, then invokes the same decompression routine three times with different buffer locations.
- `configure_memory_locations`: Writes a base address to multiple memory locations in a data structure, performs several increment operations on that address, and calls the decompression routine once with a specific buffer pointer.
- `populate_audio_pointers`: Loads a base address into a register, calculates multiple memory locations by adding fixed offsets, stores these addresses in a data structure, and calls the decompression routine twice with different buffer pointers.
- `set_up_dma_addresses`: Initializes a series of memory addresses in a data structure with calculated offsets from a base address, writes the base address to a global variable, and clears multiple memory locations with zero values.
- `play_audio_channel_0`: Checks if a global variable is non-zero, then configures audio channel 0 registers with specific values including a sound buffer address, length, period, and volume, waits briefly, and resets the audio length register.
- `play_audio_channel_1`: Checks if a global variable is non-zero, then configures audio channel 1 registers with specific values including a sound buffer address, length, period, and volume, waits briefly, and resets the audio length register.
- `play_sound_effect`: Plays a sound effect by configuring audio registers with specific values, then waits for a short duration before setting the audio length to one.
- `play_audio_channel_2`: Checks if a global variable is non-zero, then configures audio channel 2 registers with specific values including a sound buffer address, length, period, and volume, waits briefly, and resets the audio length register.
- `configure_audio_channel_3`: Configures audio channel 3 with specific length, period, and volume settings from global variables, then performs a delay loop before setting the length to 1.
- `configure_audio_channel_3_2`: Configures audio channel 3 with specific length, period, and volume settings, then executes a delay loop before setting the length to one.
- `play_audio_channel_2_alt`: Sets up and plays a sound on audio channel 2 using specific parameters from global variables, with a delay loop before stopping the sound.
- `play_audio_channel_2_2`: Configures and plays a sound on audio channel 2 with distinct frequency values, followed by a delay loop and sound termination sequence.
- `play_audio_channel_0_alt`: Initializes and plays a sound on audio channel 0 using specific parameter values from global variables, then executes a delay loop before stopping the sound.
- `play_audio_channel_0_2`: Configures and plays a sound on audio channel 0 with different frequency settings than other routines, followed by a delay loop and sound termination.
- `play_audio_channel_1_2`: Sets up and plays a sound on audio channel 1 using specific parameters from global variables without any delay loop or sound termination.
- `play_audio_channel_0_long`: Configures and plays a sound on audio channel 0 with extended duration settings, followed by a delay loop and sound termination sequence.
- `play_audio_channel_3_long`: Sets up and plays a sound on audio channel 3 using long duration parameters, with a delay loop before stopping the sound.
- `play_audio_channel_0_repeat`: Configures and plays a sound on audio channel 0 with repeated frequency settings, followed by a delay loop and sound termination sequence.
- `setup_audio_channel_3`: Configures the third audio channel's registers with specific values and then waits for a short period before setting the length register to one.
- `setup_audio_channel_1`: Configures the first audio channel's registers with specific values and then waits for a short period before setting the length register to one.
- `setup_audio_channel_3_alt`: Configures the third audio channel's registers with different values than the first routine and then waits for a short period before setting the length register to one.
- `setup_audio_channel_1_short`: Configures the first audio channel's registers with specific values but does not perform any delay loop or final length reset.
- `setup_audio_channel_2`: Configures the second audio channel's registers with specific values and then waits for a short period before setting the length register to one.
- `setup_audio_channel_1_alt`: Configures the first audio channel's registers with different values than the second routine and then waits for a short period before setting the length register to one.
- `setup_audio_channel_2_alt`: Configures the second audio channel's registers with different values than the fifth routine and then waits for a short period before setting the length register to one.
- `setup_audio_channel_0`: Configures the zeroth audio channel's registers with specific values and then waits for a short period before setting the length register to one.
- `decrease_volume`: Decrements a global volume counter if a condition based on another global variable is met, then copies this value to all four audio channels' volume registers.
- `increase_volume`: Increments a global volume counter if a condition based on another global variable is met and the counter is not at maximum value, then copies this value to all four audio channels' volume registers.
- `copy_and_clear_structure`: Copies data from one memory location to another using a loop that processes 15 words, then clears a series of entries in a table and finally stores a byte from a structure at offset 470 into a global variable.
- `clear_audio_registers`: Clears multiple audio volume registers and related control registers by writing zero values to specific hardware addresses, effectively silencing all audio channels.
- `frag_move_movea_clr_rts`: Short code fragment that copies a4 to the stack, then copies an address to a4, then clears a fixed memory address, then clears the memory at an offset from a4 (4 times in a row), then copies 15 to a fixed memory address, then copies the top of the stack to a4, then returns.
- `frag_movem_move_cmpi_beq_addq_cmp_bne_c`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then compares a fixed memory address with 0, then branches if the last result was zero, then adds 1 to a fixed memory address, then compares d0 with a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_move_andi_cmp_beq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with 1, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then returns.
- `load_and_process_dma_data`: Loads DMA-related data from a table using a lookup index, processes the data based on a conditional flag, and updates internal state variables accordingly.
- `frag_movea_bsr_rts`: Short code fragment that copies an address to a0, then calls another routine, then returns.
- `frag_movea_move_bsr_rts`: Short code fragment that copies an address to a5, then copies a0 to a fixed memory address, then calls another routine (6 times in a row), then copies d6 to d0, then returns.
- `save_and_reset_hardware`: copies several hardware register values into saved global variables, then writes constants to several hardware registers and resets certain globals.
- `frag_bclr_moveq_dbra_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then loops back while counting down d0, then calls another routine (2 times in a row), then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 3000 to d6, then loops back while counting down d6, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `poll_and_update_port`: Polls a hardware port for a specific bit pattern, then sets and clears bits in another port in a loop while calling another routine, effectively implementing a bit manipulation sequence.
- `poll_and_update_port_2`: Polls a hardware port for a specific bit pattern, then sets and clears bits in another port in a loop while calling another routine, followed by a delay loop with a fixed counter.
- `configure_io_port_settings`: Clears a specific bit in a hardware port register, writes configuration values to memory locations, calls another routine to update port states, and implements a polling loop with bit testing for device status.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6, then copies 16 to the memory at an offset from a6, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d6 (2 times in a row), then tests bit 4 of d6, then branches if the last result was zero, then returns.
- `latch_status_into_four_words`: Clears bit 3 of a global status byte, sets bit 7, and writes the result ORed with the top bit into four 16-bit slots of the local frame.
- `search_and_update_flags_2`: Searches through data using bit shifting operations, compares values against a specific constant, and updates flags based on whether matches are found, while also performing arithmetic operations on counters.
- `search_and_update_flags`: Searches through data using bit shifting operations, compares values against a specific constant, and updates flags based on whether matches are found or the search completes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `or_immediate_values_and_jump`: Checks a word register against itself, then ORs several immediate byte constants into d0 and clears a bit in memory through the pointer in a4.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp`: Short code fragment that calls another routine (4 times in a row), then jumps to another point in the code.
- `frag_jsr_jmp_2`: Short code fragment that calls another routine (4 times in a row), then does the same 4 steps again, then calls another routine, then jumps to another point in the code.
- `frag_jsr_jmp_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_jsr_jmp_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `call_library_function_repeatedly`: Calls the same absolute-address library routine twenty-five times in sequence with no intervening data manipulation or branching, then tail-jumps through a second absolute address.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_5`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_jsr_jmp_6`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_7`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_8`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_9`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jmp_tst_bne_jsr_bra`: Short code fragment that jumps to another point in the code, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_ori_cmp_bls_bhi_bra`: Short code fragment that merges 196 into d1, then compares d0 with 6528, then branches if the comparison was lower or same (unsigned), then compares d0 with 6624, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `frag_move_bra_movea_clr`: Short code fragment that copies 65488 to d0, then jumps to another point in the code, then copies 0 to d0, then copies d0 to a fixed memory address, then copies a4 to the stack, then copies an address to a4, then clears a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `add_values_across_element_pairs`: Conditionally calls another routine to obtain a value, then loops six times adding that value and a register pair to successive word-sized elements in two parallel arrays pointed to by a1 and a2, advancing each pointer by two words per iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_or_rts`: Short code fragment that merges d0 into a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
