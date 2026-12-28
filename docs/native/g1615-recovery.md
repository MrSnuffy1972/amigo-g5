# Game 1615 (rick dangerous (1989)(micro style)[cr qtx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01615). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 59 of 59 named (0 author symbols), 59 of 59 described (15 by rule, 26 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 20 of 20 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1494 of 1494 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2364 |
| code | 4532 |
| data | 202315 |
| padding | 1733 |
| unused | 690176 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Rick Dangerous (1989)(Micro Style)[cr QTX].adf:rickdangrous | 2 | 165 | 8 |
| Run | 2 | 687 | 23 |
| Type | 2 | 401 | 15 |
| Rick Dangerous (1989)(Micro Style)[cr QTX].adf:VIRUS | 2 | 24 | 4 |
| Rick Dangerous (1989)(Micro Style)[cr QTX].adf:rick | 2 | 207 | 8 |
| Rick Dangerous (1989)(Micro Style)[cr QTX].adf:bootblock | 1 | 10 | 1 |

## Cases handled

- extended reference run ignored: it does not re-execute 5 of the 24 PCs the canonical run logged (644 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run play-long-joy slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 164807 of its 164872 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-long-keys slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 164807 of its 164872 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-long-mixed slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 164807 of its 164872 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-x25k slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 164781 of its 164846 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-x35k slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 164781 of its 164846 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- rick dangerous (1989)(micro style)[cr qtx]/Rick Dangerous (1989)(Micro Style)[cr QTX].adf:VIRUS: ShellScript Exe (xfd) stream found by ancient scan (2408 -> 103 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- rick dangerous (1989)(micro style)[cr qtx]/Rick Dangerous (1989)(Micro Style)[cr QTX].adf:rick: PowerPacker 2.3 (xfd) stream found by ancient scan (18912 -> 69672 bytes) but only 0 of 15 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 operand, 1 jump target
- rick dangerous (1989)(micro style)[cr qtx]/Rick Dangerous (1989)(Micro Style)[cr QTX].adf:rickdangrous: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Rick Dangerous (1989)(Micro Style)[cr QTX].adf:rickdangrous

- `enter_supervisor_and_set_hardware`: Switches to supervisor state through the system library, then writes to the CIA port, DMA control and interrupt enable registers.
- `merge_constant_via_routine`: Calls a one-instruction other routine that merges a constant into the data register.
- `clear_bit_then_expand`: Clears a bit in a byte using a register offset and ORs a constant into a global long word, then stores a computed value and handler address before calling the backward packed data expander and a hardware trap routine.
- `expand_backward_packed_data`: Reads a stream length from a header, then loops over flag bits.
- `expand_packed_runs_backwards`: Decodes packed runs copied backwards from the end of the source, alternating literal copies with back-references whose lengths come from bit reads and tables.
- `decode_state_driven_packed_copies`: Keeps a state value that selects between a length decode and a distance decode, copying bytes backwards from the source for each back-reference.
- `copy_packed_runs_until_done`: Repeatedly reads length and distance codes from the packed bit stream and copies runs of bytes backwards from the source.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### Run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longs_then_call`: If the argument pointer is non-null, copies sixteen longwords from a fixed offset in a table into that buffer.
- `update_sprite_state`: Updates sprite-related state variables using data from a table indexed by a register, performs memory operations including bit manipulation and structure field assignments, and handles conditional logic based on internal state values.
- `load_sprite_data`: Loads sprite-related data from a table using an index, updates internal state variables, and performs a series of memory operations including copying values and setting flags based on calculated offsets.
- `update_sprite_data_2`: Updates sprite-related data structures by copying values between memory locations based on calculated offsets, then performs a series of conditional operations on sprite properties before returning.
- `update_sprite_data`: Updates sprite-related data structures by copying values between memory locations based on calculated offsets, then performs a series of conditional checks and assignments before returning.
- `load_and_add`: Loads an immediate value into a register and adds a long word from memory to that register, then branches unconditionally to another location.
- `check_condition_and_branch`: Tests a long value at offset 28 of a1, and branches to address 22a if the value is not zero.
- `update_status_flag`: Loads a long value from memory location at offset 34 of a1, performs a bitwise AND with the value 128, tests the result, and branches to address 242 if zero.
- `initialize_object_data_2`: Writes data values to memory locations based on calculated offsets, clears several fields in a structure, and sets up initial state values for an object.
- `initialize_object_data`: Writes data values to memory locations based on calculated offsets, clears several fields in a structure, and sets up initial state values for an object.
- `process_data_and_jump`: Processes multiple data values from memory locations, performs conditional jumps based on test results, and executes several function calls through a jump table before ending with an unconditional jump.
- `update_entity_data_2`: Updates entity structure fields based on calculated offsets and performs bit operations on a global data table, then calls a jump table routine.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `check_and_modify_flag`: Tests a bit in a global variable using a register value, toggles another byte in memory, loads a constant into a register, and performs conditional branching based on the result of that constant comparison.
- `update_entity_data`: Processes entity data by loading values from tables based on an index, storing results in local structure fields, and performing conditional updates to memory locations.
- `frag_move_lsl_tst_bne_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 1000 to d1, then jumps to another point in the code.
- `frag_move_lsl_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `update_object_properties`: Calls a routine with parameters, updates several entries in a global table with values from registers, performs a loop that copies bytes between memory locations based on indices from the global table, and then jumps to an indirect address.
- `copy_byte_sequence`: Reads a byte from a buffer using an index from a global table, stores it in another global table location, then performs a loop that copies bytes between memory locations based on indices from the global table.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `frag_clr_moveq_add_lsr_move_bra`: Short code fragment that clears the memory at an offset from a1, then loads 4 into d2, then adds a1 to d2, then shifts d2 right by 2, then copies d2 to the memory at an offset from a1, then jumps to another point in the code.
- `update_linked_list_entries`: Updates linked list pointers by reassigning entries in a data structure and clearing memory locations based on values from registers and pointers.

### Type

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_table_block`: Copies a fixed 16-word block from a source table into a destination buffer pointed to by an argument, then invokes another routine.
- `initialize_level_entity_state`: Clears several fields (offsets 52, 53, 632, 604, 608, 612) in the structure pointed to by a1 and a global state area, then calls helper routines via a function pointer to load entity data indexed by a type value.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `read_tile_and_dispatch_event`: Computes an index from the value at offset 216 of the structure in a1 shifted left by 2 plus the value at offset 220, reads a byte from the table pointed to by a0 at that index into d2, then calls through a5 with command 236 in d0 and a pointer loaded from offset 300 of a2 into a4.
- `read_tile_and_compare_result`: Computes an index from the value at offset 216 of the structure in a1 shifted left by 2 plus the value at offset 220, reads a byte from the table pointed to by a0 at that index into d2, then calls through a5 with command 236 in d0 and a pointer loaded from offset 300 of a2 into a4.
- `advance_step_and_check_limit`: Increments a counter at offset 220 of the structure in a1, then reads a byte from a table indexed by the value at offset 216 of that structure (multiplied by 4) and compares it to the counter; if the counter is greater or equal it branches away.
- `initialize_object_via_dispatch`: Stores 1 at offset 616 of the structure in a2, then repeatedly calls the routine pointed to by a5 with command code 228 in d0 and pointers loaded from offsets in a2 into a4.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 228 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `process_input_and_update`: Checks if a global variable is non-zero, calls routines with parameters, stores a value in a global table, and then performs a loop that validates input values before jumping to an indirect address.
- `validate_and_increment_counter`: Calls a routine with parameters, compares a value from a global table with specific constants, and if it matches any of them, increments a counter in another global variable before jumping to an indirect address.
- `execute_rendering_calls`: Checks if certain global variables are non-zero, and if so, calls routines with specific parameters multiple times, then jumps to an indirect address.

### Rick Dangerous (1989)(Micro Style)[cr QTX].adf:VIRUS

- `subtract_constant_from_byte_table`: Subtracts a fixed value from every byte of a table, then stores the result of a system call and calls another routine.
- `subtract_table_then_open_dos`: Subtracts a fixed value from every byte of a table, then calls the system library routine that opens an old-style library for the dos library name referenced here.
- `execute_dos_command_via_pointer`: Calls a dos library routine through a pointer loaded from a global cell, using the Execute entry named in its facts, and then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### Rick Dangerous (1989)(Micro Style)[cr QTX].adf:rick

- `load_amiga_hunk_executable`: Walks the hunk records of an AmigaDOS executable, allocating memory for each code and data hunk and copying its contents in.
- `return_empty_stub`: Contains only a return and performs no work.
- `spin_register_until_zero`: Decrements a 32-bit register in a loop until it reaches zero, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (chk.w) and then falls through into the code that follows, with no return of its own.
- `decode_run_length_backwards`: Reads two little-endian words from the stack, combines their bytes into a bit offset and a bit count, and sets d7 to a space character minus the offset.
- `tiny_moveq`: Small routine of 1 instruction that loads 1 into d0.
- `decrement_byte_with_wrap`: Decrements a byte counter for a given number of iterations and resets it to a space character whenever it reaches zero.
- `record_undecoded_routine`: The decompiler timed out on this three-instruction routine, so its behaviour cannot be recovered from the listed facts.

### Rick Dangerous (1989)(Micro Style)[cr QTX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
