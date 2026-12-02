# Game 91 (Flashback v3.2 1163): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00091). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2925081 top-level bytes in 208 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 29 of 29 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 1200 of 1200 named (0 author symbols), 1200 of 1200 described (217 by rule, 749 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 14410 of 14410 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 47040 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 32680 of 32680 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2058557 |
| code | 117758 |
| data | 748670 |
| padding | 96 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Flashback.Slave | 1 | 1292 | 92 |
| endrun | 1 | 117 | 4 |
| flashback | 5 | 29560 | 623 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 426 | 349 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 556 | 33 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 41 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 62 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 388 | 37 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 52 | 29 |
| level3_2.obc#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Flashback_v3.2_1163/Flashback/data/cine/alimpont.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (2148 -> 2094 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/asc.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (2472 -> 2166 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/carte.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (2296 -> 2539 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/chute.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (18452 -> 19431 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/debut.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (12120 -> 13644 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/desinteg.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (1692 -> 1523 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/espions.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (7148 -> 6917 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/fin.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (18072 -> 11829 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/gen.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (8704 -> 7853 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/genexp.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (1936 -> 2000 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/holoseq.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (7064 -> 7280 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/intro.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (42116 -> 48961 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/lift.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (2736 -> 2698 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/log.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (2012 -> 1813 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/logos.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (2976 -> 4035 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/map.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (4264 -> 5428 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/memo.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (21052 -> 17712 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/metro.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (2940 -> 3464 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/missions.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (5000 -> 4030 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/objet.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (16668 -> 18141 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/over.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (736 -> 697 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/pont.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (4212 -> 4200 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/serrure.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (3512 -> 3873 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/taxi.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (3916 -> 2659 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/teleport.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (4528 -> 5088 bytes)
- Flashback_v3.2_1163/Flashback/data/cine/voyage.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (14556 -> 14703 bytes)
- Flashback_v3.2_1163/Flashback/data/data/dt.CT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (728 -> 7424 bytes)
- Flashback_v3.2_1163/Flashback/data/data/dt.obc: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (12848 -> 33374 bytes)
- Flashback_v3.2_1163/Flashback/data/data/garde.spm: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (29004 -> 61045 bytes)
- Flashback_v3.2_1163/Flashback/data/data/glue.spm: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (24224 -> 36958 bytes)
- Flashback_v3.2_1163/Flashback/data/data/junky.spm: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (25140 -> 37142 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level1.ct: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (564 -> 7424 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level1.obc: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (13352 -> 34050 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level1.sgd: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (45024 -> 74679 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level2.CT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (876 -> 7424 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level2.obc: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (27212 -> 66644 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level3_1.ct: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (812 -> 7424 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level3_1.obc: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (17152 -> 42748 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level3_2.obc: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (18856 -> 47040 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level4_1.CT: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (812 -> 7424 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level4_1.obc: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (14892 -> 36868 bytes)
- Flashback_v3.2_1163/Flashback/data/data/level4_2.obc: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (16264 -> 39106 bytes)
- Flashback_v3.2_1163/Flashback/data/data/perso.spm: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (103888 -> 178647 bytes)
- Flashback_v3.2_1163/Flashback/data/data/present.cmp: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (26652 -> 44806 bytes)
- Flashback_v3.2_1163/Flashback/data/data/replicant.spm: GuidePacker Phaze 2 Data (xfd)-packed, unpacked with ancient (36320 -> 55636 bytes)
- 30 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 200 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-1): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Flashback_v3.2_1163/Flashback/data/data/level3_2.obc#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-ln-opt-1) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address and runtime segment an address (play-ln-opt-1)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 jump target, 1 immediate, 1 operand
- 1 never-loaded region(s), 47040 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `reset_data_structures_and_copy_string` (flashback): Resets several global variables and data structures to known or null values, then copies a string from a memory location and executes a function pointer fetched from a table. Kind: disk hardware/track check. Pass path: the loop continues or exits via the break/return if iVar2 != 0, specifically handling the logic where it resets or re-initializes data structures if certain conditions (like track/disk errors) are met, but specifically looking at the check .
- `copy_string_and_execute_function` (flashback): Copies a string from one memory location to another and calls a function pointer fetched from a table. Kind: track/disk hardware check. Pass path: the branch where d3_DCAE != 0, leading to the execution of the secondary function (u2__sub_0_11F96) and the return of the success-state (in_D1).
- `copy_string_and_call_function` (flashback): Copies a string from a source pointer to a destination buffer and calls a routine via a pointer-based table or a function pointer. Kind: string-based lookup/check (likely manual or code-wheel). Pass path: the loop continues or exits via the break/return logic (specifically the branch where iVar1 != 0 or the subsequent conditional checks).
- `unknown_function_behavior` (flashback): The routine is not identifiable from the visible pseudo code. Kind: loader/jump-to-payload. Pass path: the branch where _u2__sub_2_405C != 1 or the branch where the function pointer-based call succeeds.

## Functions


### Flashback.Slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `execute_indirect_calls_2`: Loads a value from a global variable into a register and performs a sequence of indirect calls or jumps using offsets from that register.
- `update_indirect_jump_target`: Stores the value of a global variable into two different offsets within a jump table and then executes an indirect call to that table.
- `execute_indirect_jump`: Performs an indirect jump or call using a value loaded from a jump table.
- `get_masked_global`: Returns a masked version of a global variable.
- `return_stack_value`: The routine is empty and returns a value from the stack.
- `store_stack_to_global`: Stores a value from the stack into a global variable.
- `return_zero_constant_6`: The routine returns zero without performing any operations or modifying data.
- `set_flag_in_struct`: The routine receives a pointer in a register and sets bit 1 in the byte at offset 14 of the pointed-to structure.
- `execute_empty_routine_7`: This routine is empty and performs no operations or any modification to registers or memory.
- `store_register_to_global`: The routine copies the value from D0 into a global variable.
- `load_global_and_jump`: Loads a value from a global variable and then performs an indirect jump or call.
- `copy_byte_with_offset`: Copies a byte from a pointer-based source to a destination address with a fixed offset.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `check_global_constant`: The routine compares a global variable to a specific constant value.
- `initialize_pointer_chain`: The routine writes a sentinel value into a pointer and stores the address of the next entry into three fields in two different structures.
- `copy_nested_pointers`: Copies 32-bit values from pointers referenced at offsets four and eight of a source structure into fields of a destination structure.
- `negate_nonzero_flag`: Returns a negative one if the input register is zero, and returns zero if the input register is non-zero.
- `manipulate_stack_values`: Performs bitwise rotations on a byte and modifies values on the stack.
- `spin_infinite_loop`: Reads a hardware register and a global variable, then loops forever on a condition that is always true, so it never returns.
- `calculate_table_offset`: Reads values from a global table and performs arithmetic including multiplication and division, then stores the result into a global variable.
- `update_struct_and_branch`: Checks a flag in a structure, updates a byte in another structure, and performs conditional indirect calls or assignments based on bitmask checks and pointer-based string/character manipulation.
- `negate_short_toggle_bit`: Negates a short value at a specific offset in a structure and toggles the high bit of a byte at a different offset in another structure, returning a non-zero value if the high bit was previously clear.
- `set_flag_from_bit`: Checks a bit in a global variable using an index from another memory location and stores the negated zero-test result into a location pointed to by a pointer.
- `do_nothing`: the routine is empty and performs no operations before returning.
- `return_from_call`: The routine executes a return instruction to exit the current function.
- `modify_bit_and_increment`: Checks a bit in a global variable using a mask derived from a pointer offset, then conditionally sets a bit in a structure member and increments a global counter.
- `call_function_via_pointer`: Calls a function through a pointer stored in a global variable and stores the result in a global variable.
- `call_set_s_r`: Library stub: loads its arguments and the exec library base, calls SetSR and returns its result to the caller.
- `perform_no_operation_2`: The routine is empty and performs no operations or any modification to registers or memory.
- `do_nothing_stub`: The routine executes five instructions but performs no observable work, ending without modifying memory or registers.
- `perform_no_operation_3`: this routine is empty and performs no operations or any modification to registers or memory.
- `clear_offset_and_save_register`: The routine stores zero to a word-sized location at an offset from a pointer in a register, then saves the value of another register into a global variable before returning.
- `execute_indirect_call`: Performs a conditional check and then calls a routine through a pointer stored in a memory offset.
- `update_function_pointer`: Sets a global function pointer to the address of the current routine.
- `initialize_expansion_structures`: Obtains a pointer from a global variable, calls another routine through a table, sets a flag byte in the returned structure, stores a pointer to a certain global variable in the structure, and then builds a small descriptor by writing constants and pointers into memory obtained from further table calls.
- `call_indirect_function`: Calls a function pointer retrieved from a pointer, and then calls a second function pointer located at a fixed offset from the result of the first call.
- `synchronize_and_dispatch_via_message`: Sends a message containing a specific identifier to a task, waits for a response, and then uses a value from the received message to index into a table and call a routine.
- `traverse_and_set_fields`: The routine traverses a linked list, sets certain fields in a structure using a pointer and an integer, and executes an indirect call or a routine found via a pointer-offset or a loop.
- `traverse_list_and_call`: Iterates through a linked list until a matching value is found, then executes an indirect call using an offset from a global variable.
- `dispatch_structure_message`: Calls three routines, checks a bit in a value at offset 28 of a structure in a0, and if a condition is met, calls another routine via a pointer in a2 before calling a final routine.
- `transfer_and_negate`: Moves a value from a register to another register, calls another routine, clears a register, sets a register to 39, negates that register, and branches to another routine.
- `copy_and_dispatch_message`: Calls two routines, copies data from a source pointed to by a structure in d7 to a destination, and performs a loop to copy multiple words before calling a final routine via a pointer.
- `call_via_pointer`: Moves a pointer from a register to a0, loads a value from that pointer into d0, calls another routine using an offset from a register, clears d0, sets d1 to 103, and branches to another routine.
- `send_conditional_message`: Calls four routines, checks if a value in d0 is zero, and then either branches or calls another routine before performing a bitwise negation and branching to another routine.
- `negate_and_branch`: Sets a register to 34, negates that register, and branches to another routine.
- `copy_and_rotate_data`: Calls four routines, copies 56 bytes from a structure in a0 to a destination in a1 using a loop, and then calls another routine twice with different offsets.
- `copy_data_loop`: Clears the stack pointer, moves the stack pointer to a0, moves a register to a1, calls another routine, increments the stack pointer, loads a pointer from a relative address, moves a register to a1 and adds 8 to it, then copies bytes from a0 to a1 in a loop until a byte is zero, finally branching to another routine.
- `execute_multiple_calls`: Calls another routine, moves a register to a0, calls another routine, moves a register to a1, loads a pointer at an offset from a1 into a0, calls another routine, loads a pointer at an offset from a1 into a0, calls another routine, and branches to another routine.
- `initialise_structure_and_dispatch`: Writes a series of fixed values into consecutive 32-bit fields of a structure pointed to by d7, then stores a value at offset 12 of the structure pointed to by a4 and copies another value to offset 4.
- `extract_last_path_segment`: Finds the last slash in the string at offset 4 of the structure in d7, copies the text after it into a temporary buffer, stores its length and a pointer to a constant string, then writes the pointer and length into a global structure and calls two other routines.
- `clear_registers_and_branch`: Clears registers d0 and d1 to zero and then branches to the routine at offset 1064.
- `update_string_buffer_length`: Calculates a new string or buffer length and copies a corresponding number of bytes to a destination pointer.
- `update_task_buffer_and_copy_string`: Updates a task's internal timer or position, then checks if a certain threshold or boundary has been reached to trigger a string copy or memory block transfer from a source buffer to a destination or target area.
- `traverse_and_call`: Uses library calls to locate a task, updates certain memory, and then iterates through a linked list until a value matches a member of a structure before calling a routine via a pointer.
- `set_structure_field_conditionally`: Conditionally sets a field in a structure based on the upper bits of a returned value, then iterates through a linked list to execute an indirect call.
- `traverse_and_set_fields_conditional`: The routine traverses a linked list, conditionally sets fields in a structure based on a pointer or value, and executes an indirect call or a routine found via a loop.
- `set_field_and_traverse_list`: Checks a value and conditionally updates a structure field before traversing a linked list to perform an indirect call via a global offset.
- `execute_conditional_call_and_list_search`: Checks a value at an offset from a pointer to decide whether to call a function, then performs a linked list search and an indirect call.
- `update_task_parameters_2`: Increments a value in a structure and stores it back if a certain condition is met, then executes a sequence of indirect function calls and a loop that compares a global variable against a table.
- `return_void`: The routine is empty and performs no operations before returning.
- `return_immediately`: this routine is empty and performs no operations before returning.
- `return_empty_routine`: the routine performs no operations and immediately returns to its caller.
- `shift_string_left_and_store_length`: Copies bytes from a0 forward one position until a zero byte, then writes the byte count into the slot before the shifted string and returns.
- `set_structure_fields`: Sets several fields in a structure, including a pointer and an integer, based on the result of a string-related routine and a library call.
- `execute_conditional_library_calls`: Checks if a register contains a non-zero value and then executes a series of indirect function calls, passing a value from a structure and a pointer, or calling a routine without arguments.
- `construct_file_path_string`: Calculates and builds a new string representing a file path by manipulating a source string and a pointer to a directory or filename.
- `compare_strings_sequentially`: Calls a routine that compares two strings and returns a value based on the result of these comparisons.
- `compare_two_strings`: The routine compares the bytes pointed to by two pointers until a zero byte is found, returning early if the bytes differ, otherwise it falls through after the terminating zero.
- `do_nothing_2`: the routine is empty and performs no operations or any modification to registers or memory.
- `execute_library_function_chain`: Uses library calls to fetch pointers and executes a chain of indirect calls if a certain condition or register value is met.
- `loop_decrement_register`: The routine decrements a register in a loop until it reaches a specific value.
- `patch_memory_instructions`: This routine overwrites a series of memory locations or table entries with specific instruction patterns and branch targets.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `store_with_table_lookup`: The routine calculates an offset using a table lookup and stores a byte to a memory location, then decrements a register in a loop.
- `store_byte_and_loop`: The routine stores a byte to a memory location calculated from an offset and then decrements a register in a loop.
- `decrement_register_to_zero`: The routine decrements a register in a loop until it reaches a specific value.
- `return_empty_routine_8`: this routine performs no operations and returns immediately.
- `return_without_action`: This routine is empty and performs no operations before returning.
- `do_nothing_3`: the routine is empty and performs no operations.
- `store_byte_if_within_bounds`: The routine checks if a calculated offset is below a certain value and, if so, stores a byte to a memory location.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_global_variable_2`: Sets a global variable to zero.
- `return_without_action_2`: The routine consists of a single return instruction and performs no work, so it does nothing when reached.
- `call_subroutine`: Calls another routine and then returns.
- `calculate_loop_limit`: Calculates a value from a register and executes a loop that decrements a global variable to zero before decrementing that value until a certain condition is met.
- `update_table_entry`: Calculates an index based on a register and a constant, then stores a constant value and a decremented value into a table.
- `replace_value_in_range`: Iterates through a range of memory, checking if a value matches a certain value, and if so, replaces that memory location with a new value.
- `compare_strings_until_mismatch`: The routine compares two byte strings byte by byte, advancing a counter for each matching byte and stopping early if the counter reaches the length in D0.
- `wait_for_flag_clear`: Polls a bit in a global variable and waits for it to be cleared.
- `halt_infinite_loop`: The routine executes an unconditional infinite loop.
- `update_video_register`: Updates the video or host port register using a value that is subsequently processed by a decrementing loop.

### endrun

- `initialize_library_and_dma_structures`: Checks for the presence of required libraries and, if available, clears a memory location and initializes a DMA-related structure with a specific constant and a calculated string length.
- `return_empty`: The routine is empty and returns.
- `execute_infinite_loop`: The routine executes an infinite loop.
- `initialize_dma_parameters`: If a register contains a non-zero value, the routine calculates an offset to clear a value and set two other memory locations to a maximum value, then calls another routine and enables DMA channels via the DMACON register.

### flashback

- `initialize_global_state_3`: Clears a range of memory, resets several global or static variables to zero, and initializes a table or array with a constant value.
- `build_error_report`: Clears a memory range, rotates the color table, and builds a multi-line error message by copying ASCII strings into a buffer and calls display_error_report.
- `report_system_error_status`: Clears a memory range, rotates the color table, and builds a multi-line error message by copying ASCII characters into a buffer and calling a display routine.
- `report_system_error_status_2`: Clears a memory range, rotates the color table, and builds a multi-line error message by copying ASCII strings into a buffer and calls display_error_report.
- `report_system_error_details`: Clears a memory range, rotates the color table, and builds a multi-line error message by writing ASCII characters into a buffer and calling display_error_report for each line.
- `build_error_report_string`: Clears a memory range via a loop, rotates the color table, and then sequentially writes ASCII characters into a buffer to form a multi-line error message before calling the display error report routine.
- `display_error_report_2`: Clears a memory range, rotates the color table, and builds a multi-line error message by copying ASCII strings into a buffer and calls draw_text.
- `report_system_errors`: Clears a memory range using a loop, rotates the color table, and builds a multi-line error message by writing ASCII characters into a buffer before calling display_error_report.
- `display_error_report_3`: Clears a memory range using a loop, rotates the color table, and builds a multi-line error message by writing ASCII characters into a buffer before calling itself recursively for each line.
- `build_error_report_string_2`: Clears a memory range using a loop, rotates the color table, and then builds a multi-line error message by copying ASCII characters into a buffer and calling display_error_report for each line.
- `report_system_error_status_3`: Clears a memory range, rotates the color table, and builds a multi-line error message by copying ASCII characters into a buffer and calls display_error_report.
- `build_error_report_string_3`: Clears a memory range, rotates the color table, and builds a multi-line error message by copying ASCII characters into a buffer and calls display_error_report.
- `display_error_report`: Clears a memory range, rotates the color table, and then builds a multi-line error message by copying ASCII strings into a buffer and calling a text drawing routine.
- `restore_processor_state`: Decrements the stack pointer by 6, restores registers from a table in memory, and executes a return from interrupt.
- `decode_hex_digit_string`: This routine decodes a length-prefixed nibble stream in D0, turning each nibble into an ASCII character via a simple offset table and storing the result through A0.
- `reset_global_state_3`: Clears a range of memory, resets several global or static variables to zero, and initializes a table or array with a constant value.
- `reset_system_state_and_tables_2`: Resets a global variable to zero and clears a block of memory using a decrementing loop.
- `return_no_op_handler`: The routine consists of a single return instruction and performs no work.
- `reset_system_state_and_tables`: Resets a global variable to zero and clears a block of memory using a decrementing loop.
- `initialize_system_state_and_pointers`: Initializes several global variables and memory tables with constant or zeroed values and resets certain hardware display or DMA settings.
- `traverse_and_modify_list`: Iterates through a list of pointers, performing bitwise transformations and storing new values into a global table, while calling itself recursively.
- `process_linked_list_nodes`: Traverses a linked list of structures, calling another routine for each node and updating a table or cache with a pointer to the current node based on certain bit-flags.
- `reset_global_state`: The routine clears a global variable and a second global variable to zero and then returns.
- `update_animation_flags_2`: The routine updates a byte flag and a word field within a structure pointed to by a parameter.
- `update_animation_flags`: The routine updates a byte flag field and a word field in a structure pointed to by its parameter.
- `apply_movement_delta`: The routine updates a short pair in the parameter structure using a delta taken from a table indexed by the first short of the parameter.
- `apply_object_transform`: The routine updates the two short fields at offsets 1 and 2 in the parameter structure by adding signed delta values taken from a table indexed by a byte at offset 3, with the sign optionally inverted by a flag.
- `play_cutscene`: Plays the cutscene whose number is in the pending-cutscene word (if any and not already played): loads its .cmp file, depacks it and runs its command and polygon streams.
- `validate_string_pattern_3`: Iterates through a buffer checking if characters or certain values match a pattern or specific condition.
- `validate_string_pattern_2`: Iterates through a buffer to check if certain characters or specific values match a certain pattern or condition.
- `validate_string_pattern`: Checks if a string-like buffer contains specific characters or matches certain values.
- `return_constant_value`: The routine returns a constant integer value of one.
- `return_zero`: The routine is not empty.
- `find_matching_dialogue_entry`: The routine looks up a table of dialogue entries using an index derived from a parameter block and compares a short value from the block against an entry in the table.
- `traverse_data_table`: The routine traverses a table of a fixed size, updating a pointer or checking a termination condition involving a global variable and a provided pointer.
- `swap_byte_with_offset`: The routine copies a byte from one location to another and conditionally swaps a byte in a structure if a certain pointer match occurs.
- `set_byte_to_max`: The routine sets a byte at an offset in a structure to a maximum value and conditionally copies or updates another byte field.
- `traverse_and_compare_data`: Traverses a data table while comparing a byte from a structure against a value.
- `traverse_recursive_data`: Recursively traverses a structure while checking a byte and updating a pointer.
- `traverse_data_table_2`: Calculates a pointer into a table and recursively calls another routine if certain byte-level comparisons or conditions involving a structure member and a pointer match.
- `recurse_and_set_byte`: Recursively calls itself with a pointer-calculated address and sets a byte in a structure to a constant value.
- `check_collision_and_propagate_flags`: Looks up an index for a linked item using a parameter.
- `search_linked_list_2`: Traverses a linked list of pointers until a value at a fixed offset matches a provided parameter, then calls another routine with a pointer or offset-calculated address.
- `traverse_list_until_match`: Iterates through a linked list of pointers until a matching short value is found, then calls another routine with a calculated address.
- `search_linked_list`: Traverses a linked list of pointers until a comparison with a value at a fixed offset in a structure succeeds, then calls another routine with a calculated address.
- `update_struct_from_table_2`: Calculates an offset into a global table and copies or updates several bytes in a structure.
- `search_list_and_update_struct`: Traverses a pointer chain checking for a matching short value, then calls another routine with a pointer-derived address and returns a constant.
- `follow_pointer_chain`: Follows a chain of pointers and checks if a short value in a structure matches a register.
- `return_zero_2`: The routine is empty and simply returns a constant zero value.
- `follow_pointer_chain_3`: Iteratively follows a chain of pointers, comparing a value in a structure against a value at an offset in the current pointer.
- `follow_pointer_chain_2`: Iteratively follows pointers in a linked list or chain, checking a short value at an offset, and returns a boolean result.
- `return_zero_3`: The routine is empty and simply returns a constant zero value.
- `compare_indexed_value`: compares a value from a table using an index or offset against another value and returns a boolean.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 0 into d0, then returns.
- `initialize_table_values`: initializes a list of pointers or values with an incrementing integer and then sets certain memory locations to a constant value.
- `find_index_in_list`: searches a list of pointers for a matching value and returns the zero-based index if found, or negative one otherwise.
- `update_color_index_cache`: Calculates a new color or pattern index and updates a linked list or table used for fast-searching or caching visual properties.
- `update_linked_list_node_2`: Calculates a pointer into a table, checks certain flags, and potentially updates a global pointer or a linked list head while storing or clearing certain global or table-based values.
- `execute_infinite_loop_4`: Executes an infinite loop that prevents further code execution.
- `verify_string_checksum_and_update`: Performs a checksum-style verification of a memory block by XORing bytes with a constant and comparing against a target, while optionally updating a global string buffer and a secondary verification counter.
- `update_string_buffer_and_verify_2`: Updates a global string buffer by copying or modifying characters and then performs a checksum-style verification against a hardcoded string.
- `update_string_buffer_and_verify`: Updates a global string buffer by copying or modifying characters and then performs a checksum-style verification against a hardcoded string or data source.
- `verify_memory_block_integrity`: Compares a range of memory bytes against a calculated or hardcoded pattern, resetting a global variable and recursively calling itself if a mismatch is detected.
- `initialize_global_state_2`: Resets a global variable to zero and performs a series of recursive routine calls that, if a certain condition is met, write specific constant values to a memory location and enter an infinite loop.
- `remove_entry_from_linked_list`: The routine removes an entry from a singly linked list stored in a global table.
- `clear_and_link_table`: The routine clears a block of memory that holds a global variable and then builds a singly linked list of entries in that block, linking each entry to the next and terminating the list with a null pointer.
- `update_pseudo_random_state`: updates a global variable using a bitwise or arithmetic operation and returns a masked version of the new value.
- `decode_byte_runlength`: A routine that decodes a byte stream using run-length encoding where a marker byte indicates a repeat count.
- `reset_game_state`: The routine repeatedly calls another routine until a comparison of two returned values is satisfied, then calls that routine twice more, clears a global variable and stores a computed difference into the next word of that variable, and returns a concatenated value built from a global pointer and a RAM address.
- `search_pattern_and_update_table`: Searches a memory range for a repeating byte pattern and, if found, updates a global variable with a length-related value and increments a counter in a table-based structure.
- `search_and_update_global_2`: Compares a range of memory and updates a global variable or a table-based counter if a certain condition is met.
- `search_and_update_global`: Iteratively searches a memory range or bitstream, potentially updating a global or a table-based counter or pointer.
- `call_other_routine_and_return_one`: The routine calls another routine and then returns the constant value one.
- `extract_bitstream_to_memory`: Iteratively extracts bits from a register and stores the resulting bitstream into a destination memory location via a pointer.
- `return_empty_routine_3`: the routine performs no operations and returns immediately.
- `perform_bit_shifting_store`: performs bit-level manipulation and shifts certain bits into a destination pointer, repeating for a fixed number of iterations.
- `perform_bit_shifting_store_2`: iteratively shifts bits from one register and stores the resulting bitstream into a destination memory location.
- `shift_merge_words`: The routine merges two 32-bit values by repeatedly taking the least significant bit of one word and the most significant bit of another, shifting both words, and writing the intermediate result through a pointer that is advanced each iteration.
- `swap_linked_list_entry`: The routine checks a byte from a pointer against a short input and, if they differ, walks a singly linked list rooted in a global table entry to find the node pointed to by the pointer.
- `get_tiled_pixel_value`: calculates a pointer or index into a table-based or tiled data structure, using an offset or or coordinate-based calculation that checks for certain boundary or clamp-like conditions.
- `fetch_palette_indexed_byte`: The routine computes two signed offsets from its inputs and a global variable, then uses a byte from memory pointed to by its pointer argument as an index into a global table to obtain a base offset.
- `insert_node_with_value_one`: Inserts a pointer into a linked list and fills a memory range with the value one.
- `insert_node_with_value_two`: Inserts a pointer into a linked list and fills a memory range with the value two.
- `clear_sprite_cells`: The routine computes a pointer into a global table from fields of a structure and a byte value, then searches a linked list of entries for a matching pointer.
- `search_and_copy_list_data`: Traverses a linked list of pointers until a condition is met, then copies a certain number of bytes from a source to a destination.
- `copy_bytes_from_stack`: The routine copies bytes from a source address on the stack to a destination pointer taken from the stack, using a byte count taken from the stack.
- `update_linked_list_entry`: Updates a table entry with data from another location, modifies flags, and recursively calls itself while potentially updating a global pointer and a list count.
- `store_word_and_maybe_trigger`: The routine stores a word from a register into a table entry via a pointer and then calls another routine unconditionally.
- `search_linked_list_for_value_3`: Traverses a linked list or a global table to find a matching or specific condition, checking a byte against a value in a structure.
- `traverse_node_list_match`: Iterates through a list of nodes, checking a byte against a value in a structure, and returns a value from a table if a match is found.
- `decrement_global_index`: The routine receives two parameters and stores the second parameter minus one into a global variable.
- `perform_infinite_recursion`: the routine calls itself recursively without a base case, creating an infinite loop or eventual stack overflow.
- `check_linked_list_entry`: The routine uses a byte from the first argument as an index into a global table to obtain a pointer to a linked list.
- `lookup_table_entry_by_index`: The routine uses a byte from the input structure as an index into a global table and walks a linked list of entries until it finds one whose short field matches a value from the second parameter.
- `check_linked_list_for_flag`: The routine indexes a global table with a byte from the argument structure and follows a linked list of entries.
- `validate_linked_list_node`: Iterates through a linked list and checks if a certain 16-bit value at a fixed offset matches a value in a provided structure.
- `traverse_linked_list_for_match_2`: Iterates through a linked list of pointers, checking if a 16-bit value at a fixed offset within each node matches a value stored in a pair of registers.
- `return_null_constant`: The routine returns a constant zero value.
- `call_other_routine_with_one`: The routine calls another routine passing the incoming argument and the constant 1.
- `check_table_entry_match`: Passes the first argument and the constant value 2 to a table matching routine.
- `call_other_routine_with_constant`: The routine calls another routine with the original argument and the constant 3.
- `check_table_entry_match_2`: Passes the first argument and the constant value 4 to a table matching routine.
- `invoke_callback_and_return`: The routine calls another routine with an argument derived from a pointer stored in a global variable and then returns a constant value.
- `flashback`: The routine receives a pointer, reads a 16-bit value from an offset within the pointed-to structure, adds a constant offset to obtain a second pointer, and calls another routine with that pointer.
- `call_other_routine_and_return_minus_one`: The routine calls another routine with an argument derived from a pointer stored in a global variable, then returns a constant value of minus one.
- `invoke_callback_and_return_minus_one`: The routine reads a pointer from a global variable via an offset from its parameter, then calls another routine with a value derived from that pointer and returns a constant negative one.
- `dereference_and_call`: Checks a byte in a structure, and if it is not a certain value, calls another routine using a pointer calculated from that byte and a global base address.
- `traverse_pointer_chain_2`: Traverses a chain of pointers, calling another routine with a pointer or value extracted from a structure, until a termination byte is encountered.
- `traverse_pointer_chain`: Traverses a chain of pointers, calling another routine with a byte from an offset in the current pointer, until a termination byte is found.
- `propagate_collision_flag`: The routine calls another routine with its parameter and, if the call returns non-zero, it reads a byte from an offset in the parameter and a byte from an offset in the returned value, combines them into a 16-bit value, and passes that value to the same other routine.
- `store_word_to_struct_field`: Writes a 16-bit value from the second argument into a structure field located at offset 10 from the pointer in the first argument.
- `decrement_and_check_limit`: Decrements a short value at an offset in a structure and checks if it matches a provided parameter.
- `return_zero_7`: the routine is empty and returns a zero value.
- `copy_word_from_table`: The routine reads a 16-bit word from a table pointed to by a global variable and stores it into a structure field.
- `set_table_entry_flag`: Sets a bit in a byte within a table and updates a global pointer or table entry with a new address.
- `update_global_array_and_mask_memory`: Checks a condition based on a pointer offset and updates a global array or masks a bit in a memory location calculated from a value.
- `clear_global_variable_on_mismatch`: Compares a byte from a structure to a global variable, and if they do not match, masks a bit in a structure member and resets a global array entry before clearing the global variable.
- `copy_byte_from_table_and_flag`: The routine reads a byte from a table pointed to by a pointer stored in the argument structure and writes it into a byte field of the structure.
- `check_divisibility_flag`: The routine checks whether a second parameter field is non-zero and, if so, calls another routine to obtain a value.
- `update_data_structure`: Modifies bytes in a structure, clears a value in a global table, and calls another routine using a pointer or a calculated address while checking certain byte values.
- `update_cache_index`: Checks if a byte in a pointer-referenced memory location matches another, then calls another routine with a pointer or value.
- `compare_byte_to_global`: Compares a byte at a specific offset in a pointer-based structure to a global variable.
- `return_zero_9`: The routine is empty and always returns a zero value.
- `check_byte_inequality`: Checks if a byte at a specific offset in a pointer-based structure does not equal a global variable.
- `set_global_if_unset`: The routine checks a global variable and, if it is zero, stores a field from the second parameter into that global variable.
- `initialize_global_state`: The routine checks a global variable and, if it is zero, reads a short from a structure pointed to by the first argument, increments it and stores the result in the global variable.
- `set_global_if_flag_clear`: The routine checks a global variable and, if it is zero, copies a field from the second parameter into another global variable.
- `compare_global_to_parameter`: Compares a global variable to a value provided in a parameter.
- `return_zero_11`: the routine is empty and simply returns a zero or null value.
- `update_structure_from_table_2`: Iterates through a table, checking if certain bytes fall within a range, and updates a structure or a pointer or a value based on certain checks.
- `accumulate_values_to_list`: Increments a short value in a structure and then iterates through a table-driven linked list to increment further short values.
- `accumulate_values_in_memory_loop`: Iterates through a linked list of memory locations, adding a value to a pointer-based destination and updating a control byte until a terminator byte is reached.
- `modify_node_and_clear_table`: Modifies a byte and a bitmask in a structure and clears a pointer in a global table-based array.
- `retry_until_success_or_fail`: The routine repeatedly calls another routine with the same argument until it returns a non-zero value or four consecutive zero results are obtained.
- `load_value_from_indexed_table`: Checks a byte in a structure and, if not a terminator, loads a word from an indexed table into a structure member.
- `increment_structure_value_with_limit`: Calculates a value from an indexed table and increments a structure member if the table value's lower byte exceeds the current member value.
- `check_zero_and_return_zero`: Checks if a routine returns zero, then calls another routine and returns zero if that also returns zero, otherwise returns a full mask.
- `return_zero_12`: the routine is empty and always returns a zero or null value.
- `check_non_zero_and_return_zero`: Checks if a routine returns a non-zero value, then returns a full mask if it does, otherwise returns zero.
- `return_zero_13`: The routine is empty and simply returns a zero value to the caller.
- `check_zero_and_return_full_mask`: Checks if a routine returns zero, then returns a full mask if so, otherwise returns zero.
- `return_zero_14`: This routine implements a return of zero.
- `clear_flag_on_mismatch`: The routine checks whether two integer parameters are equal.
- `reset_and_forward_flag`: The routine clears a global variable to zero, calls another routine with the incoming argument, and returns the cleared global variable.
- `compare_second_byte`: The routine calls another routine with one argument and compares the returned short to the second byte of the second parameter.
- `search_linked_list_property`: Iterates through a linked list and checks if a byte in a structure matches one of two provided byte values, returning a value from a structure if a match is found.
- `search_linked_list_for_pointer`: Traverses a linked list of pointers to find a node where a specific offset contains a matching pointer or a matching byte value.
- `validate_table_range_and_value`: Checks if a byte at a specific offset matches a certain constant, or if a byte-to-table lookup returns a specific constant, while also validating a range.
- `validate_table_mapping`: Checks if a byte at a specific offset in a structure, if within a certain range, maps a table entry to a value that matches a byte in another structure.
- `verify_table_index_bounds`: Verifies if a byte at a certain offset or a table lookup indexed by a validated byte matches a specific constant.
- `compare_table_entry`: checks if a byte from a structure offset matches a value in a table indexed by a character-range-validated byte.
- `validate_offset_bounds_and_type`: Checks if a pointer-based offset or byte value falls within a permitted range or matches a global table entry.
- `compare_offset_values`: Compares a short value from one pointer-based structure against a short value from another pointer-based structure.
- `calculate_offset_difference`: Calculates the difference between two short values from certain structures and checks if that difference is within a certain range.
- `compare_with_threshold`: Checks if a certain offset difference between two pointers is less than a given value, while also checking if one pointer-based value is less than another.
- `compare_byte_with_table`: Compares a byte from a pointer-offset-based memory location with a value in a global table and returns a status code.
- `compare_offset_bytes`: Compares a byte at a certain offset in one pointer to a byte at a different offset in another pointer.
- `validate_pointer_offset_bounds`: Checks if a pointer-based offset or a byte-based table lookup or a pointer-based byte comparison or a range-limited pointer offset falls within a valid or allowed limit.
- `compare_pointer_offsets`: Compares a short value at an offset in one pointer against a short value at an offset in another pointer.
- `check_pointer_offset_limit`: calculates the absolute difference between two pointer-based offsets and returns a certain value if that difference is non-zero and less than a scaled limit.
- `compare_with_limit`: Checks if the difference between two pointer-based offsets is less than a provided value, provided that one offset is certain enough greater than the other.
- `compare_byte_with_table_duplicate`: Performs an identical check to comparing a byte from a pointer-offset-based memory location with a value in a global table.
- `compare_pointer_offset_bytes`: compares a byte from a pointer-offset-based memory location with a byte from another pointer-offset-based memory location, returning a non-zero value if they are equal.
- `set_global_value`: Sets a global word variable to the value provided in a parameter and returns a certain value.
- `call_other_and_return_minus_one`: The routine calls another routine and then returns the value -1.
- `invoke_other_routine_and_return_minus_one`: The routine calls another routine and then returns a constant value of -1.
- `return_max_value`: Returns a maximum possible value.
- `check_global_flag`: The routine loads a global variable and returns all bits set if the variable is non-zero, otherwise it returns zero.
- `compare_flag_to_global`: The routine tests a byte from a register against a global variable.
- `check_global_flag_2`: Compares a global variable to a specific byte and returns a certain value if they match.
- `check_conditional_flag`: Tests a global variable against a value that depends on whether another global variable is non-zero, returning a certain value if they match.
- `set_flag_if_match`: checks if a global variable equals a specific byte and returns a full-register mask of all ones if it matches, otherwise returns zero.
- `check_flag_status`: Tests if a certain value or an alternative value, based on a global flag, matches a global variable.
- `compare_table_value`: Compares a byte from a table at an offset to a global variable.
- `check_masked_table_value`: Checks if a masked version of a table byte and a masked global variable match a global variable.
- `check_bit_set_in_table`: Checks if a certain bit or a modified value in a table matches a global variable.
- `check_variable_bit_state`: Checks if a table byte or a bit-modified value, depending on a global flag, matches a global variable.
- `check_bit_in_table`: Checks if a table byte with a specific bit set matches a global variable.
- `evaluate_flag_condition`: checks if a global variable matches a value determined by a conditional flag check.
- `test_nested_boolean_conditions`: Checks if a value returned from another routine is non-zero, then checks if a second value returned from another routine is non-zero, returning a failure or success flag.
- `return_zero_16`: The routine is empty and simply returns a zero value or a null pointer.
- `get_tiled_sprite_attribute`: calculates a memory offset into a table-based structure using a base index and a secondary coordinate, then returns the byte at that location.
- `get_tiled_sprite_attribute_offset`: Calculates a memory offset into a sprite-related table or structure by applying a vertical or horizontal or offset or or-logic-based shift to a base index, then uses a secondary coordinate or index or or-logic-based shift to locate a specific byte or or-logic-based or value.
- `fetch_tiled_sprite_attribute`: Calculates a memory offset into a table or sprite-related structure using a base index and a secondary coordinate, then returns the byte at that location.
- `fetch_tiled_attribute`: calculates a memory offset into a tiled-sprite attribute table using a secondary coordinate and a table index, then returns the byte at that location.
- `get_tiled_attribute_offset`: calculates a memory offset into a table or sprite-related structure using a base index and a secondary coordinate, then returns the byte at that location.
- `fetch_tiled_sprite_attribute_2`: Calculates a memory offset into a table or sprite-related structure using a base index and a secondary coordinate, then returns the byte at that location.
- `fetch_tiled_attribute_2`: Calculates a memory offset into a large table using a tile index and a calculated row/column offset, then returns the byte located at that address.
- `fetch_tiled_sprite_attribute_3`: calculates a memory offset into a table using a base index, a secondary offset, and a secondary coordinate, then returns the byte at that location.
- `fetch_tiled_attribute_offset`: calculates a memory offset into a table or sprite-related structure using a base index and a secondary coordinate, then returns the byte at that location.
- `check_attribute_and_return_error`: Checks a byte from a table lookup and returns a constant or zero.
- `return_zero_17`: This routine is empty and always returns a zero or null value.
- `check_sprite_attribute_presence`: checks if a byte retrieved from a sprite attribute table is zero, returning a signed or unsigned full-width bitmask if true and zero otherwise.
- `return_zero_18`: the routine is empty and simply returns a zero value.
- `check_attribute_validity`: checks if a value retrieved from a table-based lookup is non-zero and returns a constant or zero based on that result.
- `return_null_constant_2`: the routine returns a zero value or a null pointer.
- `validate_tiled_sprite_attribute`: checks if a byte retrieved from a sprite or tile attribute table is non-zero, returning a null-equivalent or a constant value based on that check.
- `check_attribute_validity_2`: checks if a table lookup returns a non-zero value and returns a certain constant if the result is zero, otherwise returns zero.
- `return_null_value_2`: The routine is empty and returns a zero value.
- `check_return_value_and_invert`: tests if another routine returns a null or zero value, then returns a full bitmask if zero or a zero if non-zero.
- `return_zero_19`: the routine is empty and returns a zero or null value.
- `check_tiled_sprite_presence`: checks if a sprite attribute exists at a specific location and returns a maximum unsigned value if the attribute is zero, otherwise returns zero.
- `check_attribute_presence`: checks if a value returned by a lookup routine is non-zero, returning a specific bitmask if the value is null or zero and returning zero otherwise.
- `check_sprite_attribute_validity`: checks if a value retrieved from a tiled sprite attribute table is non-zero, returning a maximum unsigned integer if the value is zero and zero otherwise.
- `test_nested_pointer_validity`: Recursively checks if a sequence of pointers or return values from a routine or a table lookup are non-zero, eventually returning a constant or zero based on the chain of null checks.
- `return_zero_constant_3`: the routine returns a zero constant or a null pointer.
- `test_nested_calls`: Performs a series of nested checks on return values from another routine and returns either zero or a maximum signed integer value.
- `return_zero_23`: The routine is empty and simply returns a zero value.
- `check_recursive_null_chain`: Checks a chain of pointers by repeatedly calling a routine and verifying if the returned value is non-zero.
- `return_zero_24`: This routine is empty and always returns a zero value or a null pointer.
- `test_nested_calls_2`: Performs a series of nested checks on return ors from another routine and returns either zero or a maximum signed integer value.
- `return_zero_constant_4`: This routine is empty and simply returns a zero-valued integer.
- `check_palette_byte_sequence`: Reads three bytes from a palette-indexed source.
- `test_nested_calls_3`: Performs a series of nested checks on return values from another routine and returns either zero or a maximum signed integer or null pointer.
- `test_nested_calls_4`: Performs a series of nested checks on return values from another routine and returns a zero constant or a maximum signed integer value.
- `check_two_conditions`: The routine calls another routine twice and checks the returned short.
- `check_bit_and_return`: Checks if a specific bit is set in a returned value and returns a maximum signed integer or zero.
- `return_zero_28`: Returns a zero or invalid value.
- `check_message_flag`: The routine reads a short value from an offset in the parameter structure and, if it is less than one, it checks a byte obtained by dereferencing a pointer stored in the structure and compares it to a newline character.
- `store_word_to_offset`: Stores a word from a parameter into a location at an offset within a structure.
- `add_short_to_struct_field`: The routine adds a 16-bit value taken from the second argument to the 16-bit field at offset 8 of the structure pointed to by the first argument, then returns a constant.
- `update_table_from_pointer`: Loads a word from a location relative to a pointer in a structure and stores it into a calculated entry in a global table.
- `decrement_table_entry`: Reads a word from a calculated entry in a global table and stores its decremented value into a location at an offset within a structure.
- `add_to_table_entry`: Reads a word from a source pointer and adds it to an existing value in a calculated entry within a global table.
- `update_target_value`: calculates a memory address from a pointer and an offset, then subtracts a value from a location at that address.
- `traverse_list_and_execute_callback`: Iterates through a linked list, calling a passed function pointer for each node and checking if the return or a pointer update matches a condition.
- `check_bit_mismatch_on_collision`: Compares the least significant bit of a byte from one pointer with a byte from another pointer and returns a concatenated result or a value from a third pointer.
- `return_null_constant_3`: an empty routine that returns a zero value.
- `check_collision_chain`: Passes the first argument to a routine that checks a collision chain.
- `check_bit_match_on_collision`: Compares the least significant bit of a byte from one pointer with a byte from another pointer and returns a concatenated result if they match.
- `return_zero_29`: the routine is empty and always returns zero.
- `check_collision_chain_2`: Passes the first argument to a routine that checks a collision chain.
- `subtract_parameters`: calculates the difference between two passed parameters and returns the result.
- `execute_with_callback`: Calls another routine using a provided parameter and then returns.
- `recursively_update_on_mismatched_flags`: If two pointers do not match and have different flag bits, it sets a global variable, recursively calls another routine using a pointer from a structure, and returns a signed negative or zero value.
- `return_zero_30`: The routine is empty and returns a constant zero value.
- `reset_global_and_call`: The routine clears a global variable to zero, calls another routine with the incoming argument, and returns the cleared global variable.
- `recursively_update_on_matching_flags`: If two pointers do not match and have matching flag bits, it sets a global variable, recursively calls another routine using a pointer from a structure, and returns a signed negative or zero value.
- `return_null_value_3`: the routine returns a zero or null value or or zero-length integer.
- `reset_global_and_call_2`: The routine clears a global variable to zero, calls another routine with the incoming argument, and returns the cleared global variable.
- `validate_high_bits_and_byte_match`: Checks if the high bits of a parameter match a byte from a table-offset-based address and compares a byte-offset value.
- `return_null_constant_4`: The routine returns a constant zero value and performs no other operations.
- `call_other_routine`: The routine receives a 32-bit value and immediately passes it unchanged to another routine, then returns.
- `compare_byte_from_table`: The routine checks whether two short pointers are different and whether the low byte of a parameter matches a byte taken from a table indexed by the first pointer.
- `evaluate_list_node_condition`: Iterates through a linked list to check if a value in a table, indexed by an offset, matches a provided parameter.
- `compare_input_to_expected`: The routine checks a byte from a table pointed to by a field in the first argument against a value derived from the third argument.
- `recurse_on_input_parameter`: The routine calls itself with the provided parameter.
- `toggle_return_value`: The routine calls another routine with its argument and returns the result with the least significant bit inverted.
- `return_constant_one_3`: The routine returns a constant value of one.
- `update_if_less_than_or_equal`: Searches a linked list and, if a certain condition involving a comparison of short values is met, calls another routine using a concatenated pointer and returns one or zero.
- `return_zero_31`: The routine returns a constant zero.
- `update_if_equal_value`: Searches a linked_list and, if a certain condition involving an equality check of short values is met, calls another routine using a concatenated pointer and returns one or zero.
- `return_zero_value_2`: the routine always returns a zero or null value.
- `check_other_routine_result`: The routine calls another routine with a pointer to a global variable and returns true if the call returns non-zero, otherwise false.
- `recurse_on_char_match`: If a character parameter matches a byte from a structure, it calls another routine using a byte from that structure and returns one or zero.
- `return_zero_32`: the routine returns a zero value without performing any operations or accessing any memory.
- `call_other_routine_with_global`: The routine calls another routine, passing the address of a global variable as its argument, and then returns.
- `traverse_conditional_linked_list`: Checks a value against a range and iterates a loop that updates an index via a table-based lookup.
- `process_list_with_dynamic_indices`: Iterates through a loop that updates an index, checks a table-based value, and if a match is found, traverses a linked list to execute a function pointer stored in a structure.
- `process_list_with_dynamic_updates`: Executes a loop that calls an external routine, updates counters, and traverses a linked list, calling a secondary routine for each node.
- `return_zero_4`: The routine contains no instructions and immediately returns zero.
- `validate_object_property_link`: Validates a property-based link or pointer by traversing a multi-dimensional table or linked list structure and checking if a specific byte property of a target object matches a provided value.
- `find_object_property_match`: Iterates through a linked list of object pointers to check if a specific byte property of an object matches a target value.
- `search_object_property_match`: Iterates through a linked list of object pointers to find an entry where a specific byte property matches a target value, provided certain bitmask and ID conditions are met.
- `search_linked_list_for_match`: This routine iterates through a linked list of pointers to check if any entry matches a specific condition involving a byte comparison and a flag check in a data structure.
- `return_constant_one`: The routine unconditionally returns the constant value one.
- `search_property_linked_list_nodes`: Traverses a nested or multi-dimensional linked list structure to check if any node contains a specific byte or newline character within a certain property.
- `traverse_recursive_list_and_accumulate`: Recursively traverses a linked list of pointers while checking a range of values, accumulating the results of function calls into a local sum.
- `accumulate_list_values`: Traverses a linked list of pointers and adds a returned value from a function call to a value stored at an offset from a pointer.
- `accumulate_pointer_list_values`: Traverses a linked list of pointers and calls another routine, adding a returned value to a value stored at an offset from a pointer in a register.
- `read_word_from_a5_offset`: The routine reads a 16-bit word from an address computed as the contents of A5 minus two and returns it.
- `check_recursive_mismatch`: Recursively checks if certain flags and pointer-based values mismatch or otherwise meet a condition, returning a zero value if a recursive call fails.
- `return_null_value_4`: This routine is empty and always returns a zero value or null pointer.
- `call_other_routine_and_return_zero`: The routine calls another routine with its argument and then returns zero.
- `self_recursive_call`: The routine calls another routine, passing its own address twice along with the parameters it received.
- `check_recursive_match`: Recursively validates if certain flags and pointer-based values match or otherwise meet a condition, returning a zero value if a recursive call fails.
- `return_zero_33`: The routine is empty and simply returns a zero or null value.
- `self_recursive_call_2`: The routine calls another routine, passing its own address twice along with the parameters it received.
- `evaluate_conditional_list_accumulation`: Checks a character value and certain conditions before iterating through a range, optionally traversing a linked list and accumulating values via a function call if certain criteria are met.
- `accumulate_list_values_with_check`: Traverses a linked list and accumulates a returned value into a memory location, returning the accumulated value if it is non-zero.
- `accumulate_pointer_list_values_with_check`: Traverses a linked list and calls another routine, adding a returned value to a value stored at an offset from a pointer in a register, if a certain value is not zero.
- `return_zero_5`: The routine contains no instructions and immediately returns zero.
- `recursively_validate_node_attributes`: Checks if a specific bit is set in a structure member and compares a character against a value in a linked list.
- `return_zero_constant_7`: The routine is empty and immediately returns a zero value.
- `call_other_routine_with_self`: The routine calls another routine, passing the first argument, the second argument, and two copies of its own address as the third and fourth arguments.
- `traverse_and_validate_nodes_alt`: Recursively traverses a structure while checking flags and pointer-based values, and calls another routine with a constructed pointer if a condition is met.
- `return_zero_34`: the routine returns a zero value and contains no executable instructions.
- `call_other_routine_with_self_2`: The routine calls another routine, passing the first argument, the second argument, and two copies of its own address as the third and fourth arguments.
- `return_zero_35`: the routine returns a zero value or null pointer.
- `call_other_routine_with_self_3`: The routine calls another routine, passing the first argument, the second argument, and two copies of its own address as the third and fourth arguments.
- `traverse_and_validate_nodes_2`: Traverses a structure while checking flags and validating certain values against a linked list.
- `search_recursive_list_for_value`: Recursively traverses a linked list of pointers while checking a condition or value against a parameter.
- `validate_node_attributes_recursively`: Checks bit flags and character values in a linked list before recursively calling another routine and potentially traversing a pointer-based structure.
- `propagate_recursive_result`: Executes a recursive call and returns a non-zero value if the call returns non-zero, otherwise calling another routine with a byte from a pointer offset.
- `return_null_value_5`: the routine is empty and always returns a zero value or a null pointer.
- `check_and_clear_flag`: The routine calls another routine with one argument and tests the returned value.
- `self_calling_stub`: The routine receives two parameters and immediately calls another routine, passing the first two parameters together with two copies of its own address as the third and fourth arguments.
- `validate_and_traverse_list`: Checks if a character value falls within a specific range, then iterates through a loop that modifies a counter and checks a global table.
- `traverse_list_and_return`: Iterates through a linked list and calls a function for each node, returning a value if a certain condition is met.
- `traverse_linked_list_nodes`: Iterates through a linked list of pointers, checking a condition via a function call for each node, and returns a value if a certain condition or a non-zero return from a secondary routine is met.
- `return_null_value_6`: the routine returns a zero or null value.
- `check_pointer_and_recurse`: Validates specific character values and bit flags in a structure before performing a recursive call and potentially following a pointer.
- `check_and_recurse_pointer`: checks if a routine returns a non-zero value and, if so, calls another routine using a pointer retrieved from an offset in the provided buffer and returns one, otherwise returns zero.
- `return_zero_36`: The routine is empty and always returns zero.
- `self_calling_stub_2`: The routine receives two parameters and immediately calls another routine, passing the first two parameters together with two copies of its own address as the third and fourth arguments.
- `initialize_and_update_table`: Initializes a block of memory with a certain value and then conditionally updates a table with a counter based on certain pointer or value checks.
- `set_global_from_other_routine`: The routine calls another routine, masks the returned 16-bit value with 7, subtracts 3, and stores the result in a global variable.
- `normalize_object_flags`: The routine clears the low nibble of a word at an offset from a pointer and, unless the word at another offset matches one of three specific values, it replaces that word with a value derived from an input register and a constant divisor, then returns a constant.
- `store_param_and_return`: The routine copies the second argument into a global variable and returns a constant value.
- `compare_and_return_max`: Compares a parameter against a constant and returns either zero or all bits set.
- `initialize_audio_and_link_table`: Resets audio volume registers and clears or initializes a series of global function pointers and data offsets.
- `traverse_recursive_data_structure`: This routine recursively traverses a linked or tree-like data structure by following pointers or calculating offsets from a base address.
- `update_state_and_dma_config`: Updates a global state variable and modifies a table or memory block with a series of hardcoded values.
- `clear_status_flags`: The routine clears a global variable four times and then tests four individual bits of that variable.
- `execute_and_loop_2`: Calls a routine and then enters an infinite loop.
- `render_string_with_delimiters`: Formats and draws a string containing delimiters or secondary text sequences to the screen buffer.
- `format_string_with_delimiters`: Copies a string-like sequence, appends delimiter characters, and then appends a trailing space or a secondary string-like sequence.
- `manipulate_global_string_and_loop`: Sets a global variable to a specific value and enters an infinite loop.
- `set_and_loop`: Sets a global variable to a certain value and then enters an infinite loop.
- `execute_infinite_loop_3`: The routine executes an infinite loop that prevents further code execution.
- `initialize_engine_state`: Resets audio volume registers, clears a block of memory, and initializes a series of global function pointers and data offsets or linked-list pointers.
- `copy_word_block_and_initialize`: copies a block of words from a source pointer to a destination pointer using an unrolled loop and then performs a secondary loop to copy a fixed number of words or clear a small block of memory.
- `copy_bitplane_data_block`: Copies a block of words from a source pointer to a destination pointer and then performs a secondary loop to clear or copy a small block of data.
- `copy_blocks_and_zero_loop`: Copies a block of 16-bit words from a source pointer to a destination pointer, copies a small amount of data from a global variable to itself, and enters an infinite loop.
- `perform_no_operation`: the routine is empty and performs no action or data modification.
- `mask_and_combine_global_variable`: The routine checks a global variable for two bit conditions.
- `update_event_buffer`: Checks a flag and uses an index to traverse a linked list, updating a buffer or pointer with a new value and a length or pointer.
- `choose_handler_by_index`: The routine selects an entry from a table using an index, checks a signed flag at an offset, and if the flag is negative it loads a pointer from the table into a global variable; otherwise it calls another routine and updates a global pointer with an offset derived from an input word.
- `infinite_loop_stub`: The routine contains no reachable instructions and consists of an infinite loop with no operations.
- `execute_sequence_of_routines`: Executes a sequence of unnamed routines using a value returned from a previous call.
- `update_score_display`: Updates a score string or graphic element and configures DMA-driven bitplane or sprite transfers.
- `clear_global_variable`: The routine clears a global variable and then runs a loop that rotates a value left by one bit, calling another routine whenever the value is negative, until a counter reaches zero.
- `add_bcd_digits`: The routine adds four packed BCD digits from one byte array to another byte array using an accumulator pointer and an input pointer, adjusting each digit with a BCD correction after each addition.
- `copy_entity_state`: The routine copies a fixed set of words from a source table to two destination slots in a RAM table, once for each of two indices passed in registers.
- `set_pointer_and_clear`: Updates a global pointer and iterates through a list, enabling DMA or clearing a buffer, and then enters an infinite loop.
- `iterate_and_set_pointer`: Updates a global pointer and iterates through a list, setting a pointer to a certain address and checking if a value is non-zero.
- `clear_global_flags`: The routine clears a global variable to zero and then tests a series of individual bits in that variable.
- `find_string_end`: Scans a string for a null terminator and calls another routine with a pointer or a shifted value before resetting a global variable.
- `null_terminated_string_length`: The routine walks a pointer through a null-terminated byte string until the terminator is found, then sets a global variable to a non-zero value, calls another routine with the address just past the first byte and a word argument shifted left by three, and finally clears the global variable.
- `decode_nibble_loop`: The routine repeatedly extracts a nibble from a 32-bit value in D3 by rotating it left four bits, then indexes a global byte table with that nibble and writes a byte to a global variable.
- `reset_global_flags`: The routine checks a global variable for two specific bits.
- `reset_game_state_2`: The routine checks a global variable for two specific bits.
- `set_state_flags_and_call`: The routine checks a global variable for two bit flags.
- `execute_empty_routine`: The routine contains no executable instructions and performs no operations before returning.
- `initialize_global_values`: Clears a 32-bit value in a global variable, sets a 32-bit pointer in another global variable, sets a 16-bit value in a third global variable, and stores the byte 0 and then the byte 255 into two different global variables.
- `check_bit_and_branch`: Tests bit 6 of a global variable; if the bit is not set, it sets a 16-bit value in a global variable, calls another routine, adds 8 to the stack pointer, restores registers from the stack, and jumps to a location from a table.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `reset_global_state_and_swap_buffer`: The routine clears a global variable, calls another routine, sets a flag, then performs ten iterations of swapping two global word values via a temporary and calling another routine between and after the swap, finally clearing the flag.
- `verify_table_entries`: Iterates through a table of entries, checking if a decoded byte from each entry matches a specific constant and updating a global variable with a value from a pointer if a match is found.
- `verify_table_entry`: The routine walks a table of entries six bytes apart, decrementing a counter and comparing three decoded bytes of each entry against three global bytes.
- `do_nothing_stub_2`: The routine is empty and returns immediately without performing any operations.
- `update_string_buffer_2`: Appends a character from a source string to a global buffer, handling tab or newline characters, and then appends a terminator or a space/underscore before entering a routine or returning.
- `update_string_buffer`: Appends a character to a global buffer, handles a tab character by null-terminating a string, and appends a space or underscore or a null terminator at the end, before calling another routine.
- `format_and_draw_text`: The routine updates a global counter, copies a string from a global variable into a buffer, and appends a space or underscore character based on the counter value.
- `set_global_state_flags`: The routine calls another routine three times and then sets a global variable to a constant.
- `decrement_increment_counter`: The routine checks a global variable's bits and a global counter.
- `decrement_and_increment_flag`: The routine checks a global variable for two flag bits.
- `modify_global_variable_conditionally`: Conditionally increments or decrements a global variable based on its current bitmask and value, then enters an infinite loop if certain bits are set.
- `set_audio_dma_channel`: The routine maps an input value through a lookup table to an index, then writes a value to a global table and programs the Amiga audio DMA channel registers AUD0LCH and DMACON to start DMA for that channel.
- `setup_dma_transfer`: Configures hardware registers or a pointer-based structure, specifically setting a DMA-related or audio-related register or pointer with a value, and potentially setting a bit in a control register.
- `store_four_words_via_pointer`: The routine stores four values from registers into consecutive memory locations pointed to by a pointer in a1.
- `initialize_protection_display`: Clears the screen buffers and draws a specific shape using the protection-related color palette.
- `verify_protection_pattern`: Iterates through a memory buffer comparing a pattern or a modified byte against another memory location.
- `protection_draw_shape`: Copy protection: clears both screen buffers and draws the selected code-wheel shape in the protection screen's colours.
- `decode_message_table`: The routine walks a table of messages indexed by an input value and recursively decodes entries, using flags in each entry to select a character and to set two global variables, then stores the resulting character into a global variable and updates a pointer.
- `clear_and_iterate_table_entries`: The routine clears several global variables and then walks a table pointed to by A6.
- `modify_pointer_bits`: Modifies the least significant bits of a pointer and performs unrelated writes to a global variable.
- `write_digit_count`: The routine writes a sequence of ASCII digit characters to a buffer pointed to by a pointer, using a table of values as divisors.
- `format_digit_string`: Iterates through a list of values, subtracting them from a register and storing corresponding ASCII characters into a buffer.
- `store_byte_to_table_with_mask`: Stores a byte from a register into a global variable table at an offset determined by the lower nibble of a register.
- `store_byte_indexed`: Stores a byte from a register into a global variable table at an offset determined by the low nibble of a register.
- `store_nibble_indexed_byte`: The routine stores a byte from a register into a global variable table indexed by the low nibble of another register value.
- `reset_state_and_sync`: Performs a sequence of writes to global or memory-based variables and calls a routine that waits for a flag to clear.
- `configure_blitter_copy`: The routine programs the Amiga blitter registers to set up a block copy operation and then invokes another routine to perform the copy.
- `initialize_blitter_parameters`: The routine writes a fixed set of values to a global variable and then calls another routine three times, each time storing the returned pointers offset by constants into the same global variable.
- `decode_input_byte`: The routine reads a byte from a pointer argument, masks it, and stores a derived value into a global byte table.
- `recursively_traverse_list`: Recursively calls itself if a global variable is non-negative and then enters an infinite loop.
- `copy_animation_frames`: The routine copies a fixed set of bytes from a source block selected by an index table entry into a destination block, with conditional calls to another routine that may update the source and destination pointers and a loop counter.
- `copy_bytes_to_global`: The routine copies a block of bytes from a source pointer passed in A2 into a sequence of global variables, storing the bytes in reverse order within the destination area.
- `load_table_into_globals`: The routine copies a sequence of 32 word indices taken from a byte table pointed to by A2 into a consecutive block of global variables, starting with a global variable and continuing through the next 31 globals.
- `rebuild_lookup_table`: Calculates an index or offset based on several global variables and populates a destination memory block by copying values from a table or or another routine.
- `expand_palette_indices_2_2`: This routine reads a sequence of 32-bit values and uses the individual bytes as even-indexed lookups into a source table to populate a destination buffer.
- `fill_bit_reversal_table`: The routine writes 256 bytes to a global variable, treating it as a table.
- `expand_palette_table`: The routine fills a 256-entry table in memory with 16-bit values derived from an 8-bit index by mapping each bit to a 2-bit nibble in the high and low bytes.
- `generate_palette_from_index_table`: The routine builds a 256-entry table in a global variable by iterating over all 256 byte indices and expanding each index into a 32-bit value whose four bytes are derived from the four high and low nibbles of the index.
- `decode_sprite_data`: Iterates over a short array using a global counter and builds a composite value from consecutive elements, then for each non-terminator entry looks up a signed offset in a table, copies or loads bytes into a buffer and calls another routine with the gathered parameters.
- `copy_word_block`: The routine copies a block of 16-bit words from a source pointer to a destination pointer.
- `update_handler_table_pointers`: If a routine returns a non-zero value, this routine updates a global variable with that value and calculates a series of new pointer or offset values relative to that return value, storing them into a sequence of global variables or a table.
- `clear_variable_on_zero`: Checks if a returned value is zero and, if so, clears a global variable.
- `clear_global_variable_on_zero`: The routine calls another routine and tests the returned value.
- `reset_global_flag_and_call_hook`: The routine checks a global variable and, if it is non-zero, calls another routine and then clears the global variable to zero.
- `clear_pending_flags`: The routine calls another routine unconditionally and then checks ten global variables in order.
- `clear_flags_and_return_value`: The routine checks two global variables and, if both are non-zero, calls another routine and clears the first flag.
- `initialize_function_pointer_table_2`: Clears a block of memory and initializes a series of global function pointers and data offsets using values loaded from a table.
- `parse_and_copy_string_to_buffer`: Parses a string-based command or instruction set by iterating through a source pointer, calculating jump offsets or string lengths, and copying the resulting data into a destination buffer.
- `unpack_data_stream_and_set_pointers`: Checks a global variable and a specific byte value, then calculates a new pointer or offset based on a value in a table and updates a global variable.
- `unpack_data_stream`: Unpacks a data stream using a custom decompressor, updating a global pointer and copying bytes to a destination buffer if certain conditions or checksums are met.
- `self_recursive_handler`: The routine calls another routine repeatedly, including a conditional second call when a global variable is non-zero.
- `set_global_handler_and_offset`: The routine clears a global variable, calls another routine, then calls another routine and stores its return value.
- `reset_global_state_and_pointers`: Checks a global variable and, if non-zero, resets several global variables and pointers to specific null or known values.
- `search_and_copy_string_buffer`: Searches through a memory buffer for a specific delimiter or a newline character, then copies a block of memory if a condition is met.
- `copy_memory_block_with_check`: Checks if a value in a register matches a global variable, and if so, copies a block of memory from an unspecified source to a destination using a decrementing counter.
- `self_modifying_dispatch`: The routine checks a global byte flag and, if set, reads a byte from a table indexed by the flag value.
- `increment_two_globals_and_call_handler`: The routine adds the value in D0 to two global variables and then calls a handler routine through a pointer stored in a table.
- `decrement_counter_and_call_handler`: The routine subtracts the value in D0 from a global variable and then calls a handler routine obtained from a table in RAM. It then returns.
- `write_debug_strings_to_log`: The routine writes a sequence of ASCII strings into memory via an indirect call, using a global variable and several RAM locations as a buffer, and then repeatedly calls another routine until a zero terminator is cleared.
- `remove_unreachable_blocks`: A generated decompiler stub for a non-existent routine.
- `initialize_boot_environment`: Clears a range of memory, initializes a global state, and checks filesystem or hardware-related flags or strings.
- `store_extra_output`: The routine calls another routine twice, reads a value from a pointer derived from a register and stores it into a global variable, copies an uninitialized register value into a global variable, then computes a masked sum of those two values plus one and stores the result into a global variable, and finally copies one global variable to another.
- `set_interrupt_table`: Writes several values and pointers into a global RAM area before entering an infinite loop.
- `set_interrupt_handler`: Writes a constant to a global variable and then calls a routine via a pointer stored in RAM.
- `initialize_handler_table`: Writes constants and pointers into a global variable area to configure a table of handler addresses and a RAM reference.
- `initialize_global_constant_and_recurse`: Sets a global variable to a constant value and then calls itself indefinitely.
- `setup_and_jump_offset_10`: Stores a byte in a global variable, calls a routine, loads a pointer from a global variable, adds 16 to it, loads a new pointer from the resulting address, stores that pointer in a global variable at offset 24, and jumps to it.
- `setup_and_jump_offset_20`: Stores a byte in a global variable, calls a routine, loads a pointer from a global variable, adds 20 to it, loads a new pointer from the resulting address, stores that pointer in a global variable at offset 28, and jumps to it.
- `setup_and_jump_offset_24`: Stores a byte in a global variable, calls a routine, loads a pointer from a global variable, adds 24 to it, loads a new pointer from the resulting address, stores that pointer in a global variable at offset 32, and jumps to it.
- `setup_and_jump_offset_28`: Calls a routine, loads a pointer from a global variable, adds 28 to it, loads a new pointer from the resulting address, stores that pointer in a global variable at offset 36, and jumps to it.
- `setup_and_jump_offset_32`: Calls a routine, loads a pointer from a global variable, adds 32 to it, loads a new pointer from the resulting address, stores that pointer in a global variable at offset 40, and jumps to it.
- `setup_and_jump_offset_36`: Calls a routine, loads a pointer from a global variable, adds 36 to it, loads a new pointer from the resulting address, stores that pointer in a global variable at offset 44, and jumps to it.
- `call_handlers_and_return_zero`: Calls a routine, calls another routine, and returns with zero in register d0.
- `call_three_subroutines`: The routine calls another routine three times in succession and then returns.
- `dispatch_event_handler`: Checks a flag and uses an index to traverse a linked list of entries, calling another routine to log a message and update a buffer when a negative flag is encountered.
- `validate_and_initialize_level_state`: Checks a level or object header for valid type identifiers and, if valid, calculates or updates global state or repositioning parameters.
- `reset_global_state_2`: Clears a global variable and a secondary global variable, then calls another routine before resetting the secondary global variable to a fixed value.
- `update_object_transform`: Checks a value at an offset, then copies long-word or word data from a source pointer to a global table, updating counters or pointers accordingly.
- `do_nothing_stub_3`: The routine is empty and returns immediately without performing any operations or modifying any data.
- `execute_two_calls`: Executes another routine twice in succession.
- `flashback_interrupt_setup`: The routine clears two global variables, calls another routine, then writes several values into a global variable, including a pointer to another routine and a pointer to RAM. It touches CIA and interrupt registers, indicating it configures hardware interrupts.
- `call_other_routine_2`: The routine calls another routine twice.
- `recursive_self_call`: The routine calls another routine twice in succession and then returns.
- `clear_screen_buffer`: Clears one 320x224 four-plane screen buffer (a0) with the blitter.
- `setup_blt_transfer`: Clears the DMA and interrupt registers, sets the BLT control registers with a specific value and size, stores a pointer from a parameter into the DMA address register, and calls a routine to wait for a CPU flag.
- `setup_blt_transfer_offset`: Clears the DMA and interrupt registers, sets the BLT control registers with a specific value and size, stores a pointer offset by 65536 from a parameter into the DMA address register, and calls a routine to wait for a CPU flag.
- `update_global_counter_and_table`: Increments a global counter and updates a table of values using a bit-masking and bit-manipulation routine that modifies nibbles.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `set_up_sprite_table`: The routine writes a set of 32-bit values split into 16-bit halves into a structure pointed to by a global variable, using a base offset and an index derived from a global flag.
- `keyboard_interrupt_level2`: Level 2 interrupt: reads the CIA-A serial byte when the SP flag is set, marks it in the key table, keeps the last key code for the menus and the Ctrl state, handshakes the keyboard and clears PORTS.
- `take_over_hardware`: Saves the system interrupt vectors and INTENA, sets up the double screen buffers, installs the game's level 1 and level 2 handlers and enables its interrupts.
- `copy_word_table_until_marker`: The routine copies 16-bit words from a source pointer to a destination pointer until a sentinel word is encountered, then clears a global variable, stores the destination pointer into a global variable and another global variable, calls another routine, and sets a global variable to a constant value.
- `swap_buffers_and_wait_frames`: Ends a frame: swaps the front and back screen buffers and waits until the vertical-blank counter reaches the frame length (the game's frame pacing), then updates the copper list.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `poll_global_flag`: Calls another routine and then checks if bit 7 of a global variable is set, repeating the process if it is not.
- `clear_byte_table`: The routine clears a 256-byte block starting at a global variable by writing zero to each byte.
- `update_state_and_sync_flags_3`: Increments or resets a global state variable based on certain bit patterns and then checks several pairs of global variables, clearing a bit in the second variable if it differs from the first and updating a return value or a global variable with the resulting bitset.
- `read_input_device_state`: Reads a value from a table or pointer, checks certain bit patterns, and modifies a return value or a global variable based on specific bit conditions.
- `wait_for_interrupt_flag`: The routine spins until a specific bit in a global variable is set, then returns the value of that bit.
- `configure_bitplane_dma`: The routine writes a series of values to a set of global variables and then calls another routine multiple times, passing adjusted pointers derived from the outputs of those calls.
- `initialize_interrupt_handlers`: The routine writes constants and pointers into a global variable area, setting up a table of handler addresses and a RAM reference.
- `transform_and_store_palette`: Iterates through a source table, performs a bit-swapping transformation on each word, and stores the result in a destination table and a global variable.
- `swap_palette_entries`: The routine copies sixteen 16-bit palette entries from a source table into a destination table and writes them to the Amiga custom chip color register.
- `rotate_color_table`: The routine copies sixteen 16-bit color entries from a global table to a hardware color register and to another memory location, rotating the byte order of each entry.
- `swap_nibble_bytes`: The routine copies sixteen 16-bit words from a source pointer to a destination pointer, reordering the bytes within each word.
- `swap_nibble_bytes_2`: The routine copies sixteen 16-bit words from a source pointer to a global table, reordering each word’s bytes and nibbles by masking and shifting the bits.
- `copy_palette_to_hardware`: The routine copies sixteen 16-bit palette entries from a table pointed to by a register to the Amiga custom chip color registers, doubling each entry.
- `read_joystick_buttons`: The routine reads the joystick/mouse fire buttons from CIAA_PRA, the mouse movement from JOY0DAT and the right/middle buttons from POTGOR, combines the values with a global variable and stores the results into a few global variables.
- `check_byte_range_condition`: The routine compares two byte values and a signed byte value, returning early if they are equal or if certain arithmetic relations between them hold.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `call_other_routine_with_global_2`: The routine calls another routine, passing the address of a global variable twice, and then returns.
- `draw_text`: Draws a zero-terminated string with the 8x8 game font at x, y in a colour into a screen buffer; '/' starts a new line.
- `compute_max_line_width`: The routine scans a zero-terminated byte string, using a table indexed by the low seven bits of each byte to add a per-character width, accumulating a running width for the current line.
- `compute_text_width`: The routine walks a byte string containing control codes and printable characters, using a global table to map each character to a width and calling another routine for certain characters.
- `calculate_string_render_width_2`: calculates the maximum pixel width or a target offset for a string containing control codes by parsing a custom-encoded stream.
- `calculate_string_control_offset`: Calculates an updated pointer or length offset by parsing a custom-encoded control stream.
- `parse_string_control_data`: Parses a custom-encoded string or control stream to calculate or update an offset or length, using a lookup table to resolve certain byte-encoded identifiers.
- `calculate_string_render_width`: Calculates the horizontal pixel width of a string by summing the widths of individual characters and control codes.
- `calculate_text_width`: Iterates through a string of bytes and calculates a total width or offset by looking up character widths in a global table.
- `parse_script_stream`: A routine called during script parsing that executes a small number of instructions.
- `configure_interrupts_and_delay`: Sets the interrupt enable and request registers, writes three values from a table to specific memory locations, updates the interrupt enable register with a value from a table, and performs a loop that decrements a counter from an address.
- `reset_interrupt_state`: The routine clears a global variable and then writes a series of values into a global variable and a small table of four words, followed by copying a value from another global variable into two locations and finally zeroing the global variable.
- `set_display_dma_control`: The routine writes to Amiga custom chip registers that control display DMA and copper list pointers, and it sets a global variable to a constant value before copying a value from another global variable into a third global variable and then clearing the first global variable three times.
- `load_and_parse_file_table`: This routine loads a file and iterates through a table of structures, calculating offsets based on size fields stored in the data.
- `populate_pointer_table`: The routine walks a byte table pointed to by a global variable and fills an array of pointers with successive entries, advancing the source pointer by a size derived from the entry bytes.
- `calculate_text_buffer_bounds`: Calculates the required memory or buffer boundaries and offsets for text rendering based on string length and alignment.
- `calculate_buffer_layout`: Calculates memory offsets and buffer sizes for a data structure, potentially adjusting for alignment or padding.
- `configure_hunk_relocation_parameters`: Sets global variables or configuration parameters based on a specific code value, then uses a lookup table to copy or reorder bytes into a destination buffer.
- `expand_hunk_relocation_table`: Reads a sequence of source indices from a table and writes the corresponding or reordered bytes to a destination buffer.
- `process_hunk_type_data`: Parses a data buffer by checking for specific hunk type codes and uses a loop to copy or rearrange bytes into a destination buffer.
- `setup_blitter_parameters`: Programs the blitter registers with a source and destination pointer, a control word, and a mask before waiting for a clear flag.
- `set_blitter_copy_parameters_3`: Programs the blitter registers with source and destination pointers, or masks, and control words before waiting for a clear flag or triggering a block copy.
- `clear_blitter_state`: The routine writes a series of constant and register values to a set of global variables and then calls another routine.
- `clear_sprite_table_entries`: The routine iterates over a table of sprite descriptors and clears their entries.
- `set_blitter_copy_parameters`: The routine computes source and destination offsets and dimensions for a blitter operation, loads a mask and modulo values into blitter registers, and invokes another routine to perform the copy.
- `initialize_blitter_parameters_2`: The routine writes a series of values to a set of global variables and then calls another routine twice.
- `wait_for_cpu_clear_flag`: A routine that spins until a global variable’s bit is cleared and then writes a constant to the same global variable.
- `reset_data_structures_and_copy_string`: Resets several global variables and data structures to known or null values, then copies a string from a memory location and executes a function pointer fetched from a table.
- `copy_string_and_execute_function`: Copies a string from one memory location to another and calls a function pointer fetched from a table.
- `copy_string_and_call_function`: Copies a string from a source pointer to a destination buffer and calls a routine via a pointer-based table or a function pointer.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `disable_interrupts_and_close_file`: The routine disables interrupts by writing to INTENA, triggers a CIAB_PRB access and INTREQ, then closes an open file via DOS Close, and finally returns the concatenated values from D0 and D1.
- `reset_interrupt_state_2`: The routine clears a set of global variables, calls another routine through a table, and conditionally invokes further routines via function pointers.
- `decrement_register_to_zero_2`: Decrements a register value until it reaches zero.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `initialize_collision_tables`: The routine clears and seeds a set of collision-related tables referenced through a global variable.
- `draw_framed_panel`: Draws a framed rectangular panel straight into the five 40-byte-wide bitplanes (8,960 bytes each): rows of 0/an address/0/an address..an address/0 per plane give the border and fill, used for message and inventory boxes.
- `initialize_memory_table`: The routine writes a series of constant 32-bit values into a large block of memory accessed through an uninitialized pointer, initializing several spaced-out fields with sentinel and zero values.
- `copy_sprite_blocks`: The routine copies a fixed number of 40-byte blocks from a source area computed from two input values and a base pointer in RAM to a destination starting at a global variable.
- `copy_tilemap_blocks`: The routine copies a fixed 19-byte block from a global variable to a destination computed from two inputs and a pointer, repeating the copy 36 times per row and 4 times total, advancing the destination by a large stride each outer iteration.
- `decompress_memory_block`: Checks if a byte is negative to determine if it should perform a pointer-based copy or a bit-length-based decompression/copying routine.
- `copy_memory_block`: copies a block of memory from one location to another using a pointer-based copy loop.
- `bytekiller_unpack`: Depacks a data file packed with the ByteKiller-style coder: reads 32-bit words backwards from the end (unpacked size, checksum, bit stream), copies literal runs and back references to the output backwards and keeps an XOR checksum.
- `decode_and_write_table`: The routine decodes a byte stream from a pointer, accumulating offsets from a base value and writing the resulting short pairs into a global variable table.
- `update_sprite_position_table`: The routine updates a global position table for a sprite by accumulating delta values scaled with a speed factor and writing the resulting fixed-point results back into the table.
- `update_sine_table_entries`: The routine updates a global sine table using fixed-point arithmetic and a short table pointed to by a global variable.
- `multiply_32bit_fixed_point`: The routine takes two 32-bit fixed-point values from registers and returns a 32-bit fixed-point product.
- `multiply_fixed_point`: The routine multiplies a 16.16 fixed-point value in a register with a 16.16 fixed-point value from a global variable and returns a 32-bit result in the high part of the return value while preserving a separate input value in the low part.
- `draw_line_masked`: The routine computes a Bresenham line between two 16-bit coordinates and writes a mask bit into a planar bitmap and a secondary buffer, using a global flag to decide clearing or setting.
- `draw_scanline_segment`: The routine computes a set of integer values from its parameters and then repeatedly calls another routine while updating counters and two accumulators.
- `call_callback_with_threshold_check`: The routine calls another routine via a function pointer and then compares a short value with a short stored at an offset from a pointer.
- `empty_stub_routine`: The routine is 13 instructions long but performs no observable work; it does not read or write memory, does not access hardware registers, and does not call another routine.
- `store_indexed_pair`: The routine checks a signed index against a global limit and a base value, computes a pointer into a table using the index and a base pointer, clamps two input values to non-negative and an upper bound from a global variable, then stores the two clamped values as a short pair at the computed table entry.
- `calculate_transformed_coordinates`: Calculates new coordinate values using a 2D affine transformation or matrix-like multiplication involving a table of coefficients.
- `line_draw_noop`: Empty draw routine (rts) chosen by the 3D line setup when a segment needs no drawing; its address is loaded into the draw-routine pointer.
- `update_bounds_and_verify_range`: Iterates through a buffer to compute the minimum and maximum values while updating a secondary buffer with the scanned values.
- `check_range_and_return_flag`: The routine calls another routine, then reads a 32-bit value from a global variable table using an index derived from two globals, extracts its high 16 bits as a signed short, and compares that value with another global.
- `update_buffer_bounds_and_range`: Iterates through a source buffer to calculate the minimum and maximum values, while simultaneously writing these values into a secondary destination buffer.
- `scan_and_update_table_bounds`: Iterates through a buffer to find the minimum and maximum values, while simultaneously updating a secondary buffer with the scanned values.
- `find_descending_value`: Iterates backwards through a buffer searching for a value that is less than the current value, returning if found.
- `check_sign_bit_consistency`: checks if a signed or unsigned value's sign bit remains unchanged when shifted left by eight bits, returning if the condition is not met.
- `search_buffer_limit`: Iterates through a buffer to find if a value exceeds a certain threshold, returning if a limit is reached.
- `verify_sign_extension`: The routine loads a 16-bit value from a register and tests whether the sign bit is preserved when the value is shifted left by eight bits.
- `initialize_structure_table_and_bounds`: Populates a table or structure with calculated offsets and pointers using a loop that iterates through a secondary table, while also calculating and storing certain bounds or offsets.
- `initialize_structure_table_2`: Populates a table or structure with calculated offsets, constants, and pointers, using a loop that iterates through a secondary table.
- `calculate_and_set_bounds`: Determines or calculates certain bounds or offsets and stores them into a structure or table, then populates said structure with pointers from a secondary table.
- `initialize_structure_table`: Populates a structure or table with fixed or calculated values, including setting certain offsets and constants.
- `copy_table_to_struct`: The routine copies a sequence of entries from a table pointed to by a pointer into fixed offsets of a structure pointed to by a pointer.
- `set_table_pointer_by_index`: The routine receives a value in D0 and uses the low 16 bits as an index.
- `set_blitter_copy_parameters_2`: The routine prepares a blitter copy by waiting for the blitter to be idle, then writes a mask and size to the blitter registers and loads source, mask and destination pointers and modulo values from tables indexed by a global variable.
- `initialize_render_data`: Sets up rendering parameters including position, color, and size values in a data structure referenced through a6, then performs a series of memory writes to configure graphical attributes.
- `frag_move_moveq_bpl_rts`: Short code fragment that copies an address to the memory at an offset from a6, then copies 65535 to the memory at an offset from a6, then loads 0 into d0, then copies the memory at a3 (advancing a3) to d2, then branches if the last result was not negative, then returns.
- `process_position_data`: Processes position data from a buffer, calculates offsets and values based on bitwise operations, and stores multiple values into a structure at a fixed offset from a6 register.
- `frag_movea_adda_move_bpl_rts`: Short code fragment that copies a fixed memory address to a4, then adds d1 to a4, then copies the memory at a3 (advancing a3) to d2, then branches if the last result was not negative, then returns.
- `update_position_and_store`: Calculates position offsets using bitwise operations on input values, updates multiple fields in a structure at a6 register offset, and manages memory pointers for subsequent processing.
- `clear_tile_bitmask`: The routine clears a bit in a tile bitmask and optionally sets it, using two input coordinates and a control flag.
- `store_data_and_call_routine`: Loads four words from a stack-based structure, stores two words and one longword into global variables, and calls another routine.
- `set_display_state`: It then updates a few globals and returns.
- `process_handler_list`: Iterates through a list of pointers, executing each as a function, and updates a global handler pointer or a global variable.
- `parse_script_byte_stream`: The routine processes a byte stream stored in a global buffer, interpreting control bytes to update a global variable and a pointer into the buffer.
- `execute_conditional_sequence`: Sets a global variable, calls another routine, and then calls a third routine with either one or two arguments based on a global state.
- `execute_conditional_routine_sequence`: Stores a register value into a global variable, then executes a routine twice with conditional logic that modifies a global variable and calls a routine either with or without a second argument based on a global state.
- `perform_no_operation_5`: The routine is empty and performs no actions before returning.
- `branch_on_global_state`: Checks a global variable and calls either a routine with one or two arguments based on its value.
- `branch_on_global_state_2`: Loads a value from a pointer into a global variable and then branches to another routine with either one or two arguments depending on that value.
- `process_message_table`: The routine reads a message table pointed to by a global variable and walks its entries, extracting flags and text offsets.
- `decode_message_table_entry`: Routine initializes several global variables and decodes a message entry pointed to by A0 using a table.
- `decode_sprite_command_block`: The routine decodes a command block pointed to by a0 and uses a global table to resolve sub-commands, then iterates over a list of sprite descriptors, calling another routine for each entry and updating several global variables with fields from the descriptors.
- `check_string_terminator_and_reset_flag`: The routine clears a global variable, then calls another routine twice depending on whether the byte at offset one from the input pointer is zero, and if the global variable is non-zero it writes a constant to a global word.
- `process_script_loop`: Iterates a certain number of times while updating a pointer and a global variable, calling other routines and updating a global state.
- `increment_counter_and_recurse`: The routine checks whether a global variable matches a specific address and, if so, increments another global counter.
- `enter_infinite_loop_unreachable`: An unreachable routine that enters an infinite loop.
- `set_blitter_parameters`: Sets several blitter control and size registers and waits for the blitter to finish.
- `do_nothing_stub_4`: The routine is empty and returns immediately without performing any operations or accessing data.
- `calculate_string_width_with_offset`: Checks if a pointer does not point to a certain value and, if a global variable is zero, calls a routine to calculate a width or offset and stores a temporary value in a global variable.
- `parse_script_stream_2`: Parses a byte stream to check for specific bit flags and updates a pointer or a global pointer if a certain condition or value is met.
- `decode_input_byte_mask`: The routine reads a byte stream from a pointer and checks each entry against a mask obtained from another routine via a global function pointer.
- `configure_blitter_params`: Sets several hardware registers to specific or calculated values and waits for the blitter to finish.
- `configure_blitter_with_offset`: Sets hardware registers with values derived from parameters and a constant offset, then waits for the blitter to finish.
- `configure_blitter_copymode`: The routine sets up Amiga blitter registers for a copy operation and stores source and destination pointers derived from two calls to another routine, with offsets added to the returned pointers.
- `configure_blitter_with_two_params`: Sets hardware registers with values derived from two parameters and a constant offset, then waits for the blitter to finish.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `configure_blitter_copy_2`: The routine writes a series of values to a global variable and then calls another routine four times, each time adding a constant offset to a pointer returned by the previous call.
- `execute_blitter_chain`: Performs a sequence of blitter operations with a fixed offset, setting control registers and waiting for the blitter to finish.
- `set_blitter_registers`: Sets several blitter control and size registers to specific values and waits for the blitter to finish its operation.
- `tiny_addq_rts_2`: Small routine of 2 instructions that adds 3 to a0, then returns.
- `configure_interrupt_controller`: The routine writes to CIAB registers CRA, CRB, ICR and PRA, modifies INTENA and INTREQ, and sets a global variable used as a handler pointer.
- `check_global_flag_and_call`: The routine writes a constant to a global variable, tests a bit in that variable and conditionally calls another routine, then sets another bit in the variable and returns the concatenation of the two input registers.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `clear_bit_and_return`: Loads a value from a table into d0, and if it is not zero, clears bit 0 of a byte at offset 2048 of a structure in a5 before returning.
- `clamp_and_store_scaled_value`: The routine clamps a word input to a minimum, divides a global variable by that clamped value, stores the low and high bytes of the result into two byte locations derived from another global variable, writes the clamped value to a global variable, and returns a third global variable.
- `split_word_to_offsets`: Stores the byte from d2 at offset 1024 of a structure in a4, shifts d2 right by 8 bits, and stores the resulting byte at offset 1280 of the same structure.
- `initialize_list_and_clear_memory`: Similar to the previous routine, it clears a range of memory and updates several global flags and counters.
- `clear_audio_dma_channels`: The routine writes zero to four audio volume registers and to a global variable, then writes a non-zero value to the same global variable and writes to DMACON and a custom hardware register.
- `initialize_audio_parameters_and_tables`: Increments a global variable and, if it reaches a certain value, resets several pointers in a table and performs a loop to update a global value.
- `update_audio_parameter_state`: Updates a global state or pointer-based table or audio-related registers using conditional arithmetic or table-based lookups.
- `parse_command_parameter_struct`: Decodes a nibble-encoded command or parameter from a pointer, then updates a structure with new pointer values, limits, or offsets by looking up values in a global table or calculating new bounds or offsets.
- `process_nibble_command_2`: Reads a nibble from a pointer offset to determine an operation type, then performs conditional arithmetic or table-based updates on a target value, applying clamping or masking as required.
- `copy_word_from_offset`: Copies a word from an offset of a pointer to another offset of a pointer.
- `search_table_for_value_2`: Iterates through a table or offset-based memory area to find a value that satisfies a comparison or a specific bit condition.
- `update_and_lookup_index`: Updates a value based on a flag, checks if a value exceeds a limit, and performs a table lookup to find or store a new index.
- `apply_scaled_offset_to_structure_2`: Calculates a scaled or sign-extended offset based on bytes in a structure and stores the result into another structure, while also updating a byte in the source structure.
- `execute_nibble_command`: Interprets a command or value from a byte's nibble and performs a variety of side-effects, including updating global flags, modifying pointer-based structures, and performing clamped or scaled arithmetic.
- `mask_low_nibble_to_offset`: The routine stores the low nibble of a byte from an address derived from an uninitialized pointer into a byte at a fixed offset from that pointer.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `reformat_source_buffer`: Calculates a new buffer size and stride based on a source pointer and a target length, then copies or bitwise-merges a pattern of bytes from a source buffer into a destination buffer using a calculated stride.
- `blit_pattern_to_buffer`: Calculates a source and destination memory range or bitmask and copies or transforms a block of data using a specialized bit-patterning or masking logic.
- `reformat_source_buffer_implementation`: Calculates a new buffer stride and size, then copies or bitwise-merges a pattern of bytes from a source pointer to a target destination.
- `update_sprite_attributes`: Calculates new sprite or object attribute bounds and copies or bitwise-updates a block of source data into a destination buffer.
- `expand_and_blit_pattern`: Calculates a target buffer stride and copies or bitwise-merges a pattern of bytes from a source buffer into a destination buffer.
- `update_render_buffer_pattern`: Calculates a new buffer stride and size, then copies or bitwise-merges a repeating pattern of bytes from a source buffer into a target buffer.
- `return_concatenated_registers`: The routine calls another routine and then returns a 64-bit value formed by concatenating the contents of two registers.
- `return_concatenated_registers_2`: The routine calls another routine and then returns a 64-bit value formed by concatenating the contents of two registers.
- `empty_routine_v1`: This routine is empty and performs no operations.
- `return_concatenated_registers_3`: extracts two 32-bit values from registers and returns them as a single 64-bit value.
- `validate_and_update_offset`: checks a global variable against a constant and, if a certain condition is met, updates a global variable with a masked and decremented value derived from the return value of a recursive call or a secondary routine or otherwise sets a global to a constant value.
- `update_masked_global_offset`: calls another routine and stores the result masked with a bitmask and decremented by a constant into a global variable.
- `update_bitmask_buffers`: Calculates a bitmask by looking up and combining bytes from a table and applies this mask to multiple remote memory locations using bitwise AND and OR operations.
- `apply_bitmask_to_buffer_subsets_2`: Iterates through a source table to calculate bitwise masks and apply them to multiple remote memory locations via bitwise AND/OR operations.
- `apply_bitmask_to_buffer_subsets`: Iterates through a source table to calculate bitwise masks and apply them to multiple remote memory locations via bitwise AND/OR operations.
- `update_bitmask_from_table`: Iterates through a table to read multiple values and updates a target buffer by masking and ORing bits or bytes.
- `apply_rotated_bitmask_to_buffer_2`: Applies bit-rotated bitmask values to multiple remote memory locations using bitwise AND and OR operations.
- `update_bitmask_from_rotated_data`: This routine reads a sequence of words from a source pointer, applies a bitwise rotation, and uses the resulting bit pattern to selectively set or clear bits in several non-contiguous memory buffers.
- `apply_rotated_bitmask_to_buffer`: Reads bit-rotated values from a table and applies them to multiple remote memory locations using bitwise masking and setting.
- `update_bitmask_from_table_2`: Reads a value from a table, applies a bitwise rotation, and then updates several remote memory locations by masking and setting specific bits.
- `update_bitmask_buffers_2`: Updates bitmask buffers by calculating a mask from a table-based lookup and applying it to multiple remote memory locations using bitwise operations.
- `update_bitmask_buffers_3`: Calculates a bitmask by looking up and combining bytes from a table and applies this mask to multiple remote memory locations using bitwise operations.
- `apply_masked_bitmask_updates`: Calculates a bitmask by looking up and combining bytes from a table and applies this mask to multiple remote memory locations using bitwise operations.
- `call_other_routine_3`: Executes another routine and returns a concatenated 64-bit value from registers.
- `call_other_routine_4`: Invokes a routine and returns a value composed of two 32-bit registers.
- `pass_registers_to_subroutine`: This routine calls another routine and returns the concatenated contents of two registers.
- `call_other_routine_5`: Calls a routine and returns a result formed by joining two registers.
- `copy_sprite_tables`: The routine copies 32-byte blocks from a source table to a destination table using two nested loops, then copies a second set of 32-byte blocks from another source to the same destination area.
- `copy_palette_block`: The routine copies a block of palette words from a table indexed by the inputs into a destination palette area pointed to by a pointer stored in a global variable, using two nested loops to copy four sub-blocks of 32 entries each, then copies a fixed six-byte offset block of 32 entries.
- `apply_sprite_mask`: The routine builds a 64-word mask by OR-ing four 64-word blocks from a source table into a destination buffer, then computes an index from two input values and uses the first 64 words of the built mask to AND-NOT selected words of a target table entry, clearing bits in the target.
- `copy_block_with_offset`: Calculates a source address using a bit-shifted register and an offset, then performs a multi-stage block memory copy or overwrite involving a nested loop structure and a secondary block copy or clear-to-target operation.
- `update_bitmask_buffer`: Iterates through a source buffer to combine specific bits into a destination buffer using a bitwise OR, then performs a large-scale bitwise AND-NOT or masking operation on a secondary buffer or a calculated offset in memory.
- `copy_palette_blocks`: The routine copies 32 long-word pairs from a source pointer in the argument structure to four destination blocks in a global table, each block offset by a fixed stride, then copies another 32 pairs to a second global table.
- `copy_tilemap_to_buffer`: The routine copies a 64-word block from a global table indexed by the inputs to a destination buffer pointed to by a global pointer, repeating the copy four times with a large stride between source blocks.
- `clear_sprite_mask`: The routine builds a 32-word mask by OR-ing four words from a source table for each of 32 entries into a temporary buffer, then computes a destination pointer from two input values using a base table and an offset, and clears bits in 512 words of a destination mask by AND-ing each word with the bitwise NOT of the corresponding word from the temporary buffer.
- `copy_sprite_pattern_rows`: The routine copies a block of sprite pattern words from a source pointer in the argument structure to a destination area in a global table indexed by the argument fields, using a fixed row count and stride.
- `copy_memory_blocks`: Calculates a destination address based on a pointer and offset, then performs a nested loop to copy blocks of memory from a source pointer to a destination table.
- `copy_palette_blocks_to_video_ram`: The routine copies 16-byte source blocks, with 7 blocks per set, repeated for 4 sets, from a global palette/table area to four distinct destination areas in video RAM, then copies a further set of 7 blocks to another destination area.
- `unknown_function_behavior`: The routine is not identifiable from the visible pseudo code.
- `initialize_display_and_iterate_handlers`: Clears several global variables and initializes blitter registers or screen buffers, then iterates through a table to execute handler routines and update global pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_empty_routine_3`: the routine performs no operations and contains no valid instructions.
- `null_operation`: the routine contains no executable instructions.
- `return_empty_routine_4`: the routine contains no executable instructions and performs no operations.
- `void_routine`: The routine contains no executable instructions or valid instruction data.
- `halt_execution`: the routine contains an invalid or incomplete instruction that terminates the instruction stream.
- `null_routine`: The routine is empty and contains no executable instructions.
- `return_empty_subroutine`: this routine is empty and performs no operations before returning to the caller.
- `execute_empty_routine_4`: The routine is empty and performs no operations or data modifications.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `halt_on_bad_data`: The routine contains no valid instructions and terminates immediately due to invalid data at the entry point.
- `nop_placeholder`: the routine contains no executable instructions and acts as a gap in the instruction stream.
- `halt_execution_2`: immediately terminates program execution due to an invalid or unexpected instruction.
- `do_nothing_4`: the routine is empty and contains no executable instructions.
- `abort_on_bad_data`: The routine contains no valid instructions and terminates immediately due to invalid data at the entry point.
- `empty_routine`: The routine contains no executable instructions.
- `void_routine_2`: The routine is empty and performs no operations.
- `null_routine_2`: The routine contains no valid executable instructions or functional logic.
- `return_empty_routine_10`: An empty routine that performs no operations and immediately returns to the caller.
- `perform_no_operation_4`: the routine is empty and returns immediately without any side effects or data manipulation.
- `return_empty_routine_9`: The routine is empty and simply returns to the caller.
- `halt_on_bad_data_2`: The routine is empty and contains no valid instructions.
- `empty_routine_2`: the routine contains no executable instructions or any instructions that do not form a valid or complete instruction.
- `execute_invalid_instruction`: the routine executes a single instruction that does not form a valid or complete instruction, causing a break in the control flow.
- `do_nothing_5`: the routine is empty and performs no operations other than returning to the caller.
- `empty_routine_12`: This routine contains no valid instructions and performs no operations.
- `return_empty_gap_2`: This routine is an empty instruction block that immediately returns to the caller.
- `execute_empty_routine_5`: the routine contains no valid instructions and performs no operations.
- `null_routine_6`: The routine is empty and contains no valid instructions.
- `halt_execution_3`: terminates execution or triggers an exception due to invalid or missing instruction data.
- `empty_routine_3`: The routine contains no valid instructions and performs no operations.
- `halt_execution_4`: stops the execution of the processor due to an invalid or missing instruction.
- `empty_routine_13`: This routine contains no executable instructions.
- `nop_padding_instruction`: the routine contains a single non-functional instruction that acts as a gap in the executable, preventing further instruction decoding or control flow execution.
- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `handle_bad_instruction`: Contains an invalid unable-to-decode instruction.
- `halt_execution_5`: the routine executes a single instruction that stops the processor, acting as a trap or illegal instruction handler.
- `undefined_halt_instruction`: the routine contains an invalid or unrecognized instruction that terminates execution or breaks the control flow.
- `execute_invalid_instruction_2`: the routine attempts to execute an invalid or undefined instruction.
- `execute_empty_instruction`: the routine contains no valid executable instructions and acts as a single-byte instruction or a gap in the instruction stream.
- `return_empty_routine_5`: the routine is empty and performs no operations before returning or terminating control flow.
- `empty_routine_4`: This routine contains no executable instructions and performs no operations.
- `null_routine_7`: This routine is empty and contains no valid instructions.
- `execute_invalid_instruction_7`: The routine consists of a single instruction that triggers a processor exception or invalid opcode error.
- `abort_invalid_code`: The routine contains no valid executable instructions and terminates immediately due to malformed data.
- `halt_execution_6`: The routine contains an invalid unable to decode instruction.
- `empty_routine_5`: the routine contains no executable instructions or operations.
- `empty_routine_6`: this routine contains no executable instructions and performs no operations.
- `trap_invalid_instruction_stub`: The routine consists of a single decoded instruction that Ghidra could not translate; the disassembler marked it as bad instruction data and truncated control flow there.
- `halt_execution_7`: The routine contains bad instruction data.
- `halt_execution_8`: immediately terminates the current routine without performing any operations or modifying any state.
- `halt_execution_9`: The routine terminates due to bad instruction data.
- `halt_execution_10`: the routine terminates any further instruction processing or enters an undefined state.
- `halt_execution_11`: The routine contains an instruction that cannot be decoded.
- `terminate_execution_9`: The routine contains no valid instructions and causes the processor to stop.
- `halt_execution_12`: This routine contains a single bad instruction.
- `null_operation_2`: The routine is empty and performs no executable instructions.
- `nop_padding_instruction_6`: This routine consists of a single non-functional instruction used as padding within the executable segment.
- `return_empty_routine_11`: An empty routine that performs no operations and immediately returns to its caller.
- `no_op_padding`: The routine contains no executable instructions and acts as a single-byte padding or gap in the instruction stream.
- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `halt_execution_13`: The routine contains no valid instructions and causes the execution flow to terminate or stall.
- `trap_on_invalid_decode`: The routine consists of a single decoded-as-data instruction, which the disassembler could not translate into valid 68000 code, so the decompiler truncates control flow at this point.
- `empty_routine_7`: the routine contains no instructions and performs no operations.
- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `empty_routine_8`: the routine contains no executable instructions or instructions that do not form a valid instruction or sequence.
- `execute_invalid_instruction_3`: The routine contains an invalid or unrecognized instruction, causing a break in the instruction stream.
- `halt_execution_14`: terminates the program execution immediately via an invalid or unsupported instruction.
- `trap_bad_instruction_entry`: The routine consists of a single instruction that the decompiler could not decode as valid 68000 code, so control flow is truncated at that point.
- `nop_padding`: the routine contains no executable instructions and acts as a single-byte or multi-byte gap in the instruction stream.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `null_instruction_trap`: This routine contains no valid instructions and serves as a trap for invalid execution flow.
- `halt_execution_15`: The routine contains no valid instructions and causes the processor to stop or trigger an error state.
- `trap_undecodable_data_gap_2`: The routine is a single instruction that decodes as invalid data rather than a meaningful operation, and the decompiler truncates control flow at that point.
- `null_routine_3`: the routine is empty and performs no instructions.
- `halt_execution_16`: the routine executes a single instruction that stops all processing.
- `nop_padding_2`: the routine contains a single non-functional instruction that acts as a gap in the instruction stream.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_execution_17`: This routine stops any further instruction execution due to an invalid or missing opcode or an invalid control flow transition.
- `empty_routine_9`: this routine contains no executable instructions.
- `halt_execution_18`: terminates program execution via an invalid or undefined instruction.
- `abort_invalid_code_2`: The routine is empty and contains no executable instructions.
- `return_from_subroutine_4`: The routine performs a single instruction to return control to the calling function.
- `halt_execution_19`: the routine executes a single instruction that stops the processor, acting as a trap or an invalid or unreachable code path.
- `nop_padding_sequence`: The routine consists of a single instruction that serves as a gap in the executable code.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undefined_instruction_trap_2`: The routine contains no valid executable instructions and terminates immediately upon entry.
- `halt_execution_20`: The routine contains an invalid or unrecognized instruction that causes execution to stop or fail.
- `halt_execution_21`: The routine contains invalid or missing instruction data, causing an immediate termination of the control flow.
- `halt_execution_22`: the routine contains an invalid or incomplete instruction that stops execution or prevents further instruction decoding.
- `halt_execution_23`: The routine executes a single bad instruction.
- `halt_on_bad_data_3`: The routine is empty and contains no valid instructions, likely due to corrupted or unmapped data at this address.
- `none_bad_data_stub`: The decompiler decoded this location as a single instruction that it could not interpret, so control flow was truncated here.
- `return_immediately_2`: the routine executes a single instruction that exits the current execution flow.
- `halt_execution_24`: This routine contains bad instruction data that terminates control flow.
- `nop_padding_3`: the routine contains a single non-executable instruction that acts as a gap between valid instructions.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `nop_instruction`: the routine contains a single non-functional instruction that does not modify any registers or memory.
- `halt_execution_25`: An unreached routine consisting of bad instruction data.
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
- `terminate_execution`: immediately stops the processor or exits the routine due to an invalid or unrecognized instruction.
- `halt_execution_26`: This routine contains a single bad instruction that stops execution.
- `trap_on_bad_data`: The decompiler could not decode the instruction stream at this entry and stopped at a bad-instruction marker, so the routine body is not recoverable from the evidence provided.
- `nop_padding_4`: the routine contains a single non-executable instruction acting as a gap in the instruction stream.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_execution_27`: This routine contains bad instruction data that truncates control flow.
- `return_empty_routine_6`: The routine contains no valid executable instructions and performs no operations before returning.
- `execute_no_op`: the routine executes a single instruction that does not result in a valid or reachable control flow branch.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `nop_stub`: the routine contains a single invalid or non-executable instruction that terminates the instruction stream.
- `halt_execution_28`: The routine contains an invalid or undefined instruction that prevents further execution of the instruction stream.
- `halt_execution_29`: executes a single instruction that stops any further instruction decoding.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_execution_49`: The routine contains no valid instructions and terminates execution immediately.
- `execute_no_op_2`: The routine contains a single instruction that does not perform a valid or reachable operation, acting as a padding or gap in the instruction stream.
- `halt_execution_30`: immediately stops the processor or triggers an exception due to invalid or missing instruction data.
- `nop_padding_instruction_2`: The routine contains a single instruction that does not perform any side effects or change any register or memory state.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_42`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `trap_undecodable_instruction`: The routine consists of a single instruction that the decompiler could not decode as valid 68000 code, so its body is only a bad-instruction marker.
- `execute_null_op`: the routine executes a single instruction that does not change any register or memory state.
- `jump_vector_entry_43`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `terminate_execution_2`: stops all further instruction processing.
- `terminate_execution_3`: terminates the program execution due to an invalid or unrecognized instruction.
- `no_op_padding_2`: This routine contains no executable instructions and acts as a padding gap between code or data segments.
- `jump_vector_entry_44`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `abort_invalid_code_3`: The routine contains no valid instructions and immediately terminates execution due to malformed data.
- `halt_execution_31`: The routine contains invalid or undefined instruction data, causing the instruction pointer to stall or enter an undefined state.
- `halt_on_bad_data_4`: The routine is empty and contains no valid instructions.
- `empty_routine_14`: This routine contains no valid instructions.
- `mark_undecoded_data_gap`: The routine consists of a single instruction that the decompiler could not decode, so it was truncated as bad instruction data.
- `terminate_execution_4`: immediately stops all processor activity or enters an undefined state.
- `empty_routine_10`: the routine contains no executable instructions or valid instructions.
- `jump_vector_entry_45`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `trap_on_undecodable_bytes`: The routine consists of a single instruction that the disassembler could not decode, so the decompiler truncated control flow at that point.
- `no_op_padding_3`: the routine contains no executable instructions and exists only as a padding or gap in the instruction stream.
- `jump_vector_entry_46`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_47`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_48`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `trap_invalid_instruction_data_2`: The decompiler could not decode the bytes at this entry point and emitted a bad-instruction marker with no executable body, so the routine's real behaviour cannot be recovered from this pseudo-code.
- `abort_on_bad_data_2`: The routine contains no valid instructions and terminates immediately due to invalid data in the code stream.
- `halt_execution_32`: the routine contains invalid or incomplete instruction data that prevents further instruction decoding or control flow.
- `undefined_instruction_trap`: The routine executes an invalid or unrecognized instruction, causing a break in the instruction stream or a processor exception.
- `null_padding_byte`: A single byte of data located within an unreachable gap in the executable segment.
- `jump_vector_entry_49`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_50`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_51`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `no_op_routine`: the routine contains no valid instructions and performs no operations or data transfers.
- `null_operation_3`: The routine contains no executable instructions and performs no action.
- `halt_execution_33`: The routine contains no valid executable instructions and terminates control flow immediately.
- `null_routine_4`: This routine is empty and contains no executable instructions.
- `undefined_no_op`: the routine contains no valid executable instructions.
- `nop_padding_byte_2`: This routine consists of a single byte of data that does not form a valid instruction, serving as padding within the executable segment.
- `jump_vector_entry_52`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `null_routine_8`: This routine is empty and contains no valid executable instructions.
- `nop_padding_12`: This routine is empty and consists of a single instruction that serves as padding within the executable segment.
- `jump_vector_entry_53`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_54`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_execution_34`: terminates execution or triggers a fault by attempting to execute invalid or undefined instruction data.
- `halt_execution_35`: terminates execution or triggers a trap or error condition.
- `halt_execution_36`: the routine executes a single instruction that causes the processor to stop or enter an undefined state, effectively terminating or stalling any further instruction processing.
- `undefined_instruction_trap_3`: This routine contains no valid instructions and triggers a processor exception upon execution.
- `nop_padding_byte_3`: The routine consists of a single non-executable byte that serves as padding or data within the instruction stream.
- `halt_execution_37`: the routine executes a single instruction that stops the processor, representing an invalid or unreachable code path.
- `trap_on_bad_instruction`: The routine consists of a single instruction that the decompiler could not decode as valid 68000 code, so control flow is truncated at this point.
- `trap_undecodable_instruction_2`: The routine consists of a single instruction that the decompiler could not decode, so its body is bad instruction data rather than meaningful code.
- `halt_execution_38`: terminates any further instruction processing because it encounters invalid or undefined instruction data.
- `nop_padding_5`: the routine contains a single instruction that does not perform any state change or data modification.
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
- `execute_halt_instruction`: executes a single instruction that stops all processing.
- `nop_instruction_2`: the routine executes a single instruction that does not modify any registers or memory state.
- `nop_padding_byte_4`: An isolated single-byte instruction that serves as alignment padding within the executable segment.
- `halt_on_bad_data_5`: The routine contains no valid instructions and terminates execution immediately due to invalid data at the entry point.
- `return_empty_routine_7`: The routine contains no executable instructions and terminates immediately without performing any operations or modifying any state.
- `execute_invalid_instruction_4`: This routine consists of a single bad instruction that terminates execution.
- `return_from_routine`: performs a return from the current subroutine.
- `nop_placeholder_2`: The routine contains a single non-instruction or invalid byte that acts as a padding or gap in the executable.
- `jump_vector_entry_66`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `no_op_instruction`: the routine executes a single instruction that does not perform a functional state change or control flow redirect.
- `execute_invalid_instruction_5`: This routine executes a bad instruction or invalid data.
- `nop_padding_6`: The routine contains a single instruction that acts as a non-executing padding or gap in the instruction stream.
- `jump_vector_entry_67`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_68`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `null_routine_5`: The routine contains no executable instructions or valid instructions before the control flow terminates.
- `halt_on_bad_data_6`: The routine contains no valid 68000 instructions and terminates immediately due to invalid data at the entry point.
- `halt_execution_39`: an empty routine that contains no valid instructions or executable logic.
- `jump_vector_entry_69`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_70`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `trap_invalid_instruction_stream`: The routine contains a single instruction that Ghidra could not decode, so the decompiler truncated control flow with a bad-data marker.
- `halt_execution_40`: The routine contains invalid or undefined instruction data, causing any execution flow to stop or fail.
- `halt_on_bad_data_7`: The routine contains no valid instructions and terminates immediately due to invalid data.
- `jump_vector_entry_71`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_72`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `trap_invalid_instruction_data`: The routine consists of a single instruction that decoding failed to resolve, so the decompiler truncated control flow at it rather than recovering any operation.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `halt_execution_41`: The routine contains a bad instruction and stops control flow.
- `nop_padding_7`: This routine contains no executable instructions and serves as a gap in the instruction stream.
- `jump_vector_entry_73`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `terminate_execution_5`: stops all processing via a bad instruction error.
- `halt_execution_42`: The routine contains a single bad instruction.
- `modify_byte_and_jump`: Sets bits 6 and 7 of a byte at offset 118 of a structure indexed by a2 and d0, clears bit 0 of d0, and jumps to another routine.
- `undefined_halt_instruction_2`: The routine contains an invalid or unrecognized instruction that terminates execution flow immediately.
- `nop_padding_8`: The routine contains a single non-executable instruction that acts as a gap or padding in the instruction stream.
- `jump_vector_entry_74`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_75`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_execution_43`: the routine contains an invalid or undefined instruction that terminates the instruction stream.
- `halt_execution_44`: terminates any further instruction processing due to an invalid or missing opcode.
- `nop_padding_9`: The routine contains no executable instructions and acts as a single-byte or multi-byte padding gap in the instruction stream.
- `jump_vector_entry_76`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `terminate_execution_6`: terminates the program execution immediately.
- `nop_padding_stub`: This routine consists of a single non-functional instruction acting as a gap between valid instructions.
- `jump_vector_entry_77`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `nop_placeholder_3`: The routine consists of a single instruction that does not perform any operation.
- `nop_padding_10`: This routine consists of a single instruction that does not perform any action, serving as a gap or padding between executable instructions.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_execution_45`: terminates execution due to an invalid or unrecognized instruction or an improperly terminated control flow path.
- `trap_undecodable_data_gap`: The routine consists of a single instruction that the decompiler could not decode, so it is best treated as data mistakenly disassembled as code rather than as a function.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_78`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_79`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_80`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_81`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_82`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_83`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_84`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_85`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_86`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_87`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `invalid_instruction_trap`: The routine contains no valid instructions and triggers a processor exception or error state upon execution.
- `null_routine_placeholder`: This routine contains no valid instructions and serves as an empty execution point.
- `nop_padding_11`: the routine contains a single instruction that does not perform any recoverable operation, serving as a gap in the executable code.
- `jump_vector_entry_88`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_89`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_on_bad_data_8`: The routine contains no valid instructions and immediately terminates execution due to corrupted or invalid data at the entry point.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_execution_46`: The routine contains an invalid or unrecognized instruction, causing the instruction pointer to stop or trigger an error state.
- `nop_padding_instruction_3`: the routine contains a single non-functional instruction acting as a gap between valid instructions.
- `trap_on_invalid_instruction`: The routine consists of a single instruction that Ghidra could not decode as valid 68000 code, so decompilation stops there.
- `execute_empty_routine_6`: The routine is empty and performs no operations or any modification to the processor state.
- `jump_vector_entry_90`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_91`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_execution_47`: The routine contains no valid instructions and terminates execution flow immediately.
- `empty_routine_15`: The routine contains no valid instructions.
- `nop_padding_instruction_4`: An empty routine consisting of a single non-executing instruction or a gap in the instruction stream.
- `jump_vector_entry_92`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_93`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `halt_execution_48`: the routine executes a single instruction that stops all processor activity.
- `trap_on_invalid_instruction_2`: The routine contains a single decoded instruction that the disassembler could not interpret as valid 68000 code, so control flow is truncated at that point.
- `nop_padding_instruction_5`: This routine contains a single non-functional instruction acting as a gap in the executable code.
- `jump_vector_entry_94`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_95`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_96`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_97`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_98`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_99`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_100`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_101`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_102`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_103`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_104`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `terminate_execution_7`: stops all further instruction execution.
- `terminate_execution_8`: immediately stops all processing or invalidly jumps to an undefined instruction.
- `nop_padding_byte`: this routine consists of a single non-functional instruction acting as a gap in the executable code.
- `jump_vector_entry_105`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_106`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `empty_routine_11`: the routine contains no executable instructions or valid instruction data.
- `decrement_word_at_pointer`: The routine calls another routine and then decrements a 16-bit value at a fixed offset from a pointer register.
- `decrement_word_at_pointer_gap`: The routine is an unreachable gap that calls another routine and then decrements a 16-bit value at a fixed offset from a pointer register.
- `branch_with_constant`: Loads the constant -18 into d0 and branches to another routine.
- `branch_with_constant_alt`: Loads the constant -17 into d0 and branches to another routine.
- `load_240_and_set_d0`: Loads the decimal value 240 into register d0 and then branches to another routine without returning.
- `load_241_and_branch`: Loads the immediate value 241 into a register and then branches into the middle of another routine without returning.
- `load_242_and_branch`: Loads the immediate value 242 into a register and then branches into the middle of another routine without returning.
- `load_243_and_branch`: Loads the decimal value 243 into register d0 and then branches to another routine without returning.
- `load_d0_and_branch`: Loads the value 244 into register d0 and branches to another routine.
- `load_d0_and_branch_2`: Loads the value 113 into register d0 and branches to another routine.
- `load_d0_and_branch_3`: Loads the value 109 into register d0 and branches to another routine.
- `load_d0_and_branch_4`: Loads the value 245 into register d0 and branches to another routine.
- `load_d0_and_branch_5`: Loads the value 246 into register d0 and branches to another routine.
- `load_d0_and_branch_6`: Loads the value 247 into register d0 and branches to another routine.
- `load_signed_byte_value`: Loads the signed byte value 200 into a data register, then branches into the middle of another routine.
- `load_constant_66`: Loads the decimal constant 66 into register d0, then branches into the middle of another routine.
- `load_d0_and_branch_7`: Loads the value 65 into register d0 and branches to another routine.
- `load_d0_and_branch_8`: Loads the value 250 into register d0 and branches to another routine.
- `load_signed_byte_253`: Loads the signed byte value 253 into a data register, then branches into the middle of another routine.
- `load_constant_and_branch`: Loads the decimal constant 93 into register d0 and then branches to another routine.
- `load_byte_value_255`: Loads the byte value 255 into a data register, then branches into the middle of another routine.
- `execute_no_operation`: Executes a no operation, then branches into the middle of another routine.
- `branch_after_nop`: Performs a no-operation and then branches to another routine.
- `branch_after_nop_2`: Performs a no-operation and then branches to another routine.
- `increment_word_at_offset`: The routine increments a 16-bit value located at a fixed positive offset from a base pointer register in place and then returns.
- `decrement_word_at_offset`: The routine decrements a 16-bit value located at a fixed positive offset from a base or pointer register and then returns a zero value.
- `halt_on_bad_data_9`: The routine is empty and contains no executable instructions, likely due to corrupted or invalid data at the entry point.
- `execute_invalid_instruction_6`: The routine contains a single instruction that decodes to an invalid or bad instruction.
- `trap_invalid_instruction_fallthrough`: The routine consists of a single instruction that decodes as invalid data, so the decompiler truncates control flow at that point; the reference run reached it from outside the static flow.
- `halt_on_bad_data_10`: The routine contains no valid instructions and immediately terminates execution due to invalid data.
- `return_to_caller`: The routine is empty and performs no operations other than returning to the caller.
- `return_empty_gap`: The routine is an unreachable gap that simply returns to the caller.
- `empty_return_routine`: The routine performs no operations other than returning to the caller and contains a no-op sequence.
- `tiny_movea_rts`: Small routine of 2 instructions that copies (a7)+ to a5, then returns.
- `set_bit_and_increment`: Sets bit 7 of a byte at a memory location determined by adding a register to a pointer, clears a register, sets bit 5 of a value at an offset in a stack frame, increments a value at an offset in a pointer-based structure, and then branches to itself.
- `execute_indirect_calls`: The routine executes a sequence of indirect calls using pointers retrieved from a global variable and other memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_mulu_adda_move_subq_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then multiplies d0 by 34 (unsigned), then adds d0 to a1, then copies the memory at an offset from a1 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a0, then loads 1 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_107`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_subq_moveq_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a0, then loads 1 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `enable_dma_channels`: Writes to the DMA control register with bit 15 set to enable the DMA channels, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sequence_data`: Performs a sequence of twenty instructions whose data movement and register effects are not described by the available information.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_clr_move_jsr_adda`: Short code fragment that merges 20 into d0, then clears a fixed memory address (2 times in a row), then copies 256 to a fixed memory address, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then copies d0 to a fixed memory address, then calls another routine, then adds 35840 to a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_clr_move_adda`: Short code fragment that calls another routine, then clears a fixed memory address, then copies 256 to a fixed memory address, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then copies d0 to a fixed memory address, then calls another routine, then adds 35840 to a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jsr_andi_bra_movem_rte`: Short code fragment that copies d1 to a fixed memory address, then copies 128 to d0, then calls another routine, then masks the memory at an offset from a1 with 191, then copies 8 to the memory at an offset from a0, then jumps to another point in the code, then restores saved registers from the stack, then returns from the exception.
- `take_over_hardware_2`: Saves the system interrupt vectors and INTENA, sets up the double screen buffers, installs the game's level 1 and level 2 handlers and enables its interrupts.
- `copy_word_table_until_marker_2`: The routine copies 16-bit words from a source pointer to a destination pointer until a sentinel word is encountered, then clears a global variable, stores the destination pointer into a global variable and another global variable, calls another routine, and sets a global variable to a constant value.
- `call_open_library_2`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `frag_bsr_move_btst_beq_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was zero, then returns.
- `frag_movem_lea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 255 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `set_and_clear_flags`: Saves registers to stack, calls another routine with a constant parameter, checks global variables for specific conditions, sets or clears bits in d0 based on those checks, and branches to different locations.
- `frag_tst_bne_btst_beq_addq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bge_addq_beq_btst_bne_move_br`: Short code fragment that compares a fixed memory address with 8, then branches if the comparison was greater or equal, then adds 1 to a fixed memory address, then compares a fixed memory address with 8, then branches if the last result was zero, then tests bit 6 of d0, then branches if the last result was not zero, then copies 8 to a fixed memory address, then jumps to another point in the code.
- `manage_input_state`: Updates a global counter, checks input conditions, clears bits in hardware registers, and manages input status flags.
- `frag_cmpi_beq_addq_move_bra`: Short code fragment that compares a fixed memory address with 19, then branches if the last result was zero, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `update_input_status`: Clears a byte in a global variable, then checks several pairs of bytes in a table pointed to by a0 against bits in d0; if a pair differs, it clears a bit in the table and sets a corresponding bit in d0, finally updating two global variables with the value in d0.
- `read_joystick_input`: Reads joystick and mouse input data from hardware registers, processes button states, and sets corresponding flags based on input values.
- `frag_cmpi_bne_bset_bra`: Short code fragment that compares a fixed memory address with 3, then branches if the last result was not zero, then sets bit 7 of a fixed memory address, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 52225 to a fixed memory address, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 7 of a fixed memory address, then jumps to another point in the code.
- `frag_btst_rts`: Short code fragment that tests bit 14 of d2, then returns.
- `toggle_hardware_registers`: Reads input data from hardware registers, checks specific bits, and toggles or clears bits in CIA registers based on conditions.
- `toggle_hardware_bits`: If a byte in a global variable is 4, it sets and clears bit 7 of the CIAA_PRA register and toggles bit 7 of the CIAA_DDRA register; it also checks bits in the custom POTGOR register to set or clear bits 4, 5, 6, or 7 in d0.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then returns.
- `configure_bitplane_dma_2`: The routine writes a series of values to a set of global variables and then calls another routine multiple times, passing adjusted pointers derived from the outputs of those calls.
- `initialize_interrupt_handlers_2`: The routine writes constants and pointers into a global variable area, setting up a table of handler addresses and a RAM reference.
- `frag_link_movea_unlk_bra`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a1, then removes the stack frame held in a5, then jumps to another point in the code.
- `swap_palette_entries_2`: The routine copies sixteen 16-bit palette entries from a source table into a destination table and writes them to the Amiga custom chip color register.
- `rotate_color_table_2`: The routine copies sixteen 16-bit color entries from a global table to a hardware color register and to another memory location, rotating the byte order of each entry.
- `swap_nibble_bytes_3`: The routine copies sixteen 16-bit words from a source pointer to a destination pointer, reordering the bytes within each word.
- `swap_nibble_bytes_4`: The routine copies sixteen 16-bit words from a source pointer to a global table, reordering each word’s bytes and nibbles by masking and shifting the bits.
- `copy_palette_to_hardware_2`: The routine copies sixteen 16-bit palette entries from a table pointed to by a register to the Amiga custom chip color registers, doubling each entry.
- `read_joystick_buttons_2`: The routine reads the joystick/mouse fire buttons from CIAA_PRA, the mouse movement from JOY0DAT and the right/middle buttons from POTGOR, combines the values with a global variable and stores the results into a few global variables.
- `validate_input_range`: Performs boundary checking on byte values in registers d5, d6, and d7; if the values don't meet specific conditions involving comparison and addition/subtraction, it returns early; otherwise it updates register d7 with the result of an addition operation.
- `frag_sub_cmp_bne_bra`: Short code fragment that subtracts d3 from d7, then compares d6 with d7, then branches if the last result was not zero, then jumps to another point in the code.
- `tiny_neg_moveq_rts`: Small routine of 3 instructions that negates d5, then loads 1 into d1, then returns.
- `frag_moveq_rts`: Short code fragment that loads 2 into d1, then returns, then loads 0 into d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_beq_clr_move_btst`: Short code fragment that branches if the last result was zero, then clears a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies 3580 to a fixed memory address, then tests bit 7 of d1, then branches if the last result was zero, then copies 256 to a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_clr_move_btst_beq`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then copies an address to a fixed memory address, then copies 3580 to a fixed memory address, then tests bit 7 of d1, then branches if the last result was zero, then copies 256 to a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_clr`: Short code fragment that copies d7 to the stack, then clears a fixed memory address (4 times in a row), then copies an address to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address, then copies a6 to a fixed memory address, then copies a3 to a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_clr_move`: Short code fragment that calls another routine, then clears a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address, then copies a6 to a fixed memory address, then copies a3 to a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_clr_2`: Short code fragment that copies d7 to the stack, then clears a fixed memory address (4 times in a row), then copies an address to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_clr_move_2`: Short code fragment that calls another routine, then clears a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_beq_clr_move_btst_2`: Short code fragment that branches if the last result was zero, then clears a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies 3580 to a fixed memory address, then tests bit 7 of d1, then branches if the last result was zero, then copies 256 to a fixed memory address, then clears a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_clr_move_btst_beq_2`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then copies an address to a fixed memory address, then copies 3580 to a fixed memory address, then tests bit 7 of d1, then branches if the last result was zero, then copies 256 to a fixed memory address, then clears a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_clr_3`: Short code fragment that copies d7 to the stack, then clears a fixed memory address (4 times in a row), then copies an address to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_jsr_clr_move_3`: Short code fragment that calls another routine, then clears a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_blitter_parameters_3`: The routine writes a series of values to a set of global variables and then calls another routine twice.
- `frag_move_btst_bne_rts`: Short code fragment that copies 33792 to a fixed memory address, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then copies 1024 to a fixed memory address, then returns.
- `frag_jsr_bra_movem_moveq_rts`: Short code fragment that calls another routine, then jumps to another point in the code, then restores saved registers from the stack, then loads 1 into d0, then returns.
- `frag_jsr_bra_movem_move_rts`: Short code fragment that calls another routine, then jumps to another point in the code, then restores saved registers from the stack, then copies a fixed memory address to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bne_rts`: Short code fragment that branches if the last result was not zero, then returns.
- `call_old_open_library_2`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte_2`: Small routine of 1 instruction that returns from the exception.
- `initialize_audio_system`: Initializes audio system registers by clearing volume levels, setting DMA control bits, and configuring sound channel parameters for playback.
- `setup_audio_dma`: Configures audio DMA settings by loading a global parameter, multiplying it with a constant, and setting up registers for sound channel playback.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_audio_parameters`: Sets up audio parameters by calling a function, configuring channel registers, and preparing audio data structures for sound output.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_audio_channels`: Configures multiple audio channels by setting up channel pointers, copying audio data to hardware registers, and managing playback parameters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `manage_audio_playback`: Manages audio playback by updating timing counters, handling state transitions, and configuring volume levels based on game conditions.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `load_and_divide`: Loads a byte from a fixed offset in a6 into d0, divides the value by 3 using signed division, swaps the bytes in d0, then compares the result with 0 and 2 to determine branch targets.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `validate_and_copy_data`: Validates input data against a threshold, performs bitwise operations to calculate an offset, and copies a value from a table to memory at a5 register offset.
- `frag_move_rts_2`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `adjust_value_down`: Adjusts a value downward by subtracting a calculated amount, clamps the result to a maximum threshold, and updates memory with the adjusted value.
- `update_and_clamp`: Reads a byte value, combines it with another value, updates a memory location with the result, clamps the value to a minimum threshold, and stores the clamped value in a different memory location.
- `update_animation_state`: Processes animation frame data based on input values and stores the result in a global variable while updating status flags.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `update_counter`: Updates a counter by adding a byte value from memory, clamps it to a maximum, and clears the source when reached.
- `decrement_channel_period_and_lookup`: Subtracts the input value from the channel period and clamps it to the target when reached.
- `merge_and_store_bits`: Processes two bytes from offsets in a6 by masking and combining their lower and upper nibbles, then stores the combined result back to another offset in a6.
- `calculate_movement_offset`: Computes a movement offset using bit manipulation and arithmetic operations based on input parameters and stores the result.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_andi_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `scale_and_clamp_value`: Combines bit manipulation operations on values from multiple offsets in a6 with table lookups and arithmetic shifts to calculate a scaled value, clamps it between 0 and 64, and stores the result.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `scale_and_accumulate_value`: Reads a byte from memory, scales it by another value, shifts the result right, adds it to an accumulator, and returns the sum.
- `clamp_and_store_value`: Clamps the signed difference between d2 and d0 to a range between zero and sixty-four, stores the result as a word at offset 8 of a structure in a5, and updates a byte at offset 29 of a structure in a6 by adding the high nibble of the byte at offset 28 shifted right by two.
- `update_and_compare`: Reads a byte from a global variable, shifts it left by seven bits, compares it with another global variable, and updates the second variable if the comparison result is negative.
- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `store_processed_value`: Processes an input byte through bit shifts and arithmetic operations, stores the result in memory, and updates a global variable.
- `decrement_and_clamp_byte`: Subtracts the low nibble of the byte at offset 3 of the structure in a6 from the byte at offset 19, clears that byte to zero when the result is negative, and stores the resulting byte as a word at offset 8 of the structure in a5.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_moveq_move_cmp_bls_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then compares d0 with 64, then branches if the comparison was lower or same (unsigned), then loads 64 into d0, then copies d0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a5, then returns.
- `update_input_flags`: Calculates an index from input values, stores it in memory, and sets specific flags based on comparison results.
- `frag_jsr_move_bset_rts`: Short code fragment that calls another routine, then copies the memory at an offset from a6 to d0, then sets bit 15 of d0, then copies d0 to a fixed memory address, then copies 300 to d0, then calls another routine, then copies the memory at an offset from a6 to the memory at a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then copies the top of the stack to d1, then returns.
- `frag_tst_bne_moveq_move_andi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_immediately_3`: The routine is empty and performs no actions.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_from_subroutine_2`: This routine is empty and performs no operations before returning to its caller.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_from_subroutine_3`: This routine is empty and performs no operations before returning to the caller.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `stub_return_only`: The routine consists of a single return instruction and performs no work.
- `return_no_op`: The routine consists of a single return instruction and performs no work.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_28`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_29`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_no_operation`: The routine contains a single instruction that immediately returns to its caller, performing no computation, no memory or hardware access, and no library calls.
- `nop_padding_30`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_31`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_32`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_33`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_34`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `mask_interrupt_requests`: Writes the value 32767 to the interrupt request register and executes an interrupt return.
