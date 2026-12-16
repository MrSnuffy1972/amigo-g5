# Game 2329 (king's quest ii - romancing the throne (1987)(sierra)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02329). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902304 top-level bytes in 182 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 126 of 126 units identical (bytes and relocations), 25 raw-word lines |
| Functions named and described | pass, 4380 of 4380 named (0 author symbols), 4380 of 4380 described (1222 by rule, 3039 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 352 of 352 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 100926 of 100926 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 17946 |
| code | 326520 |
| data | 488185 |
| padding | 45589 |
| unused | 24064 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Run | 2 | 458 | 12 |
| Fault | 2 | 484 | 43 |
| Install | 3 | 543 | 13 |
| Stack | 2 | 117 | 2 |
| Prompt | 2 | 171 | 5 |
| Else | 2 | 192 | 2 |
| Status | 2 | 415 | 8 |
| Ed | 9 | 2317 | 160 |
| Binddrivers | 11 | 653 | 35 |
| Search | 2 | 839 | 38 |
| Mount | 2 | 246 | 5 |
| Delete | 2 | 889 | 42 |
| Ask | 2 | 183 | 5 |
| Edit | 7 | 1240 | 41 |
| Avail | 11 | 376 | 12 |
| Type | 2 | 363 | 12 |
| AddBuffers | 2 | 117 | 2 |
| SetPatch | 35 | 960 | 52 |
| Path | 2 | 117 | 2 |
| Break | 2 | 213 | 4 |
| Relabel | 2 | 213 | 2 |
| FF | 3 | 774 | 39 |
| Join | 2 | 280 | 6 |
| EndSkip | 1 | 2 | 1 |
| SetDate | 2 | 117 | 2 |
| Lock | 2 | 274 | 5 |
| Resident | 2 | 171 | 4 |
| Info | 2 | 407 | 20 |
| FileNote | 2 | 192 | 3 |
| Assign | 2 | 435 | 7 |
| ChangeTaskPri | 2 | 220 | 4 |
| EndCLI | 2 | 182 | 3 |
| Rename | 2 | 177 | 3 |
| Dir | 2 | 772 | 11 |
| NewCLI | 2 | 388 | 9 |
| NewShell | 2 | 379 | 9 |
| Quit | 2 | 312 | 10 |
| Why | 2 | 148 | 4 |
| Echo | 2 | 286 | 10 |
| Lab | 1 | 2 | 1 |
| DiskChange | 2 | 117 | 2 |
| GetEnv | 2 | 207 | 2 |
| Skip | 2 | 220 | 2 |
| DiskDoctor | 2 | 240 | 5 |
| Failat | 2 | 297 | 11 |
| SetEnv | 2 | 207 | 4 |
| Sort | 2 | 274 | 16 |
| RemRAD | 2 | 33 | 1 |
| Execute | 2 | 117 | 2 |
| Copy | 2 | 985 | 42 |
| Makedir | 2 | 211 | 4 |
| List | 2 | 1916 | 96 |
| CD | 2 | 282 | 5 |
| Which | 2 | 364 | 8 |
| Date | 2 | 275 | 9 |
| EndIf | 1 | 2 | 1 |
| If | 2 | 413 | 15 |
| IconX | 12 | 806 | 37 |
| LoadWB | 12 | 536 | 30 |
| Protect | 2 | 386 | 21 |
| SetClock | 17 | 1152 | 51 |
| Wait | 2 | 395 | 13 |
| Eval | 2 | 271 | 5 |
| Version | 11 | 574 | 18 |
| Preferences | 52 | 8894 | 248 |
| SetMap | 13 | 674 | 30 |
| Format | 30 | 2069 | 79 |
| MergeMem | 13 | 447 | 15 |
| CLI | 11 | 638 | 28 |
| InitPrinter | 7 | 177 | 5 |
| Diskcopy | 2 | 4187 | 78 |
| FastMemFirst | 7 | 208 | 6 |
| FixFonts | 9 | 396 | 22 |
| NoFastMem | 9 | 308 | 14 |
| Port-Handler | 1 | 306 | 1 |
| Pipe-Handler | 10 | 838 | 37 |
| Disk-Validator | 1 | 386 | 1 |
| Newcon-Handler | 1 | 2022 | 2 |
| FastFileSystem | 1 | 3573 | 250 |
| Shell-Seg | 1 | 883 | 1 |
| Ram-Handler | 2 | 10 | 1 |
| Aux-Handler | 1 | 632 | 1 |
| Speak-Handler | 22 | 905 | 42 |
| serial.device | 1 | 996 | 86 |
| usa1 | 1 | 3 | 1 |
| gb | 1 | 3 | 1 |
| parallel.device | 2 | 863 | 75 |
| clipboard.device | 10 | 1392 | 130 |
| printer.device | 47 | 6510 | 352 |
| narrator.device | 3 | 3782 | 268 |
| generic | 7 | 11 | 4 |
| ramdrive.device | 3 | 436 | 37 |
| 12 | 1 | 2 | 1 |
| 15 | 1 | 2 | 1 |
| 8 | 1 | 2 | 1 |
| 12 | 1 | 2 | 1 |
| 9 | 1 | 2 | 1 |
| 14 | 1 | 2 | 1 |
| 19 | 1 | 2 | 1 |
| 12 | 1 | 2 | 1 |
| 20 | 1 | 2 | 1 |
| 16 | 1 | 2 | 1 |
| 9 | 1 | 2 | 1 |
| 17 | 1 | 2 | 1 |
| 20 | 1 | 2 | 1 |
| 11 | 1 | 2 | 1 |
| mathtrans.library | 17 | 848 | 106 |
| icon.library | 10 | 1421 | 110 |
| translator.library | 2 | 488 | 50 |
| info.library | 25 | 3001 | 181 |
| mathieeedoubbas.library | 3 | 1476 | 132 |
| version.library | 2 | 41 | 7 |
| diskfont.library | 15 | 1040 | 76 |
| mathieeedoubtrans.library | 2 | 3825 | 137 |
| More | 19 | 2321 | 79 |
| Clock | 31 | 3388 | 111 |
| GraphicDump | 17 | 677 | 31 |
| ClockPtr | 12 | 854 | 37 |
| Calculator | 3 | 1571 | 86 |
| CMD | 17 | 1317 | 60 |
| Notepad | 55 | 8422 | 223 |
| PrintFiles | 12 | 500 | 24 |
| Say | 20 | 1231 | 48 |
| King's Quest II - Romancing the Throne (1987)(Sierra).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 2 |

## Cases handled

- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (18 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 branch displacement

## Cracktros (kept, not protection)

- none

## Copy protection found

- `parse_command_line_arguments_4` (FF): Parses a command line string to check for switches, updates a global pointer, and calls routines via a table or pointer offset if certain conditions or string delimiters like spaces, tabs, or semicolons are met; otherwise, it calls routines using pointers retrieved from a global structure and returns. Kind: sabotage path. Pass path: The routine executes a sequence of function calls (via `u21__sub_0_0184` and others) that modify a global pointer/value, eventually leading to a branch or a specific return value. The presence of a specific error string 'Bad command line sw.
- `compare_font_dimensions` (FF): Calls a routine, and if a certain pointer is not null, copies a pointer, calls another routine, and if it returns zero, calls another routine twice and then calls another routine, otherwise it checks certain properties of a structure and, if they match, updates a character map and calls another routine. Kind: not judged: Unterminated string starting at: line 1 column 60 (char 59). Pass path: not determined.
- `validate_and_scan_table_with_range_check` (Notepad): Checks if a parameter is negative and calls a routine with a range, otherwise calculates an offset, enters a loop to compare values from a table and a global variable, and calls another routine if a mismatch is found before updating a global variable. Kind: sabotage path. Pass path: the else branch (executing the loop and range-checking logic).

## Functions


### Run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_and_branch`: Copies a 32-bit value from d1 to d0 and then branches to a different location.
- `initialize_object_fields`: Initializes multiple fields in a data structure based on values fetched from tables, and performs conditional assignments depending on a field's value.
- `update_object_data_3`: Reads a byte from a table using an index from a structure, stores it in another field of the structure, then updates multiple fields in the structure based on conditional checks and table lookups.
- `update_object_data_2`: Updates object data structures by copying values between array elements and modifying counters based on conditional checks, then performs a memory copy operation.
- `update_object_data`: Updates object data structures by copying values between array elements and modifying counters based on conditional checks, then performs a final data assignment and returns.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `copy_and_initialize_fields`: Copies a value from one structure field to another, initializes multiple array elements with default values, and sets specific position and status indicators based on conditional checks.
- `initialize_structure_fields_3`: Initializes multiple fields in a data structure, clears specific array elements, and sets default values for position and status indicators based on input parameters.
- `initialize_and_process`: Initializes multiple data fields in a structure and performs conditional operations based on flags.

### Fault

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_and_branch_alt`: Moves a 32-bit value from d1 into d0 and then jumps to a relative address.
- `allocate_room_object_entry`: Allocates three fields of sizes 12, 16, and 20 bytes into the structure pointed to by a1 using pointers from offsets 40, 260, and 264 of the structure in a2.
- `process_room_object_entry_2`: Processes an object entry by clearing fields at offsets 120 and 124 of the structure in a1, storing the object type from offset 0 into a table indexed by the counter at offset 12, then conditionally calling display routines via a function pointer.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `store_zero_at_computed_index`: Tests the longword at offset 128 of the structure in a1 and branches if nonzero.
- `process_room_object_entry`: Computes an index by adding a counter at offset 12 of a structure to a value at offset 124, shifts it left by two, and loads a word from a table in a0.
- `frag_move_subq_moveq_cmp_ble_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then subtracts 1 from d1, then copies d1 to the memory at an offset from a1, then loads 0 into d1, then copies d1 to the memory at an offset from a1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_lea_move_lsr_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_2`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_3`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_4`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_5`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_6`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_7`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_8`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_9`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_10`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_11`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_12`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_13`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_14`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_15`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_16`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_17`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_18`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_19`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_20`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_21`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_22`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_23`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_24`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_25`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_26`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_27`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_28`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_29`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `dispatch_object_type_offsets_2`: Computes an index from two fields of a structure in a1, reads a type value from a table indexed by that value through a0, then compares it against constants 103, 105, 120, 121, 122, and 202 as well as ranges starting at 203 and 212, branching to one of several code fragments that each compute an offset into a global data area in a4.
- `dispatch_object_type_offsets`: Compares a type value in d1 against constants 204 through 211, branching to one of eight code fragments that each load an address at a different offset from a4 into a3 and compute its word index.
- `dispatch_high_command_codes_2`: Compares a command code in d1 against values 208 through 223, branching to distinct handlers for each match; if no match is found it falls through to a default handler.
- `dispatch_high_command_codes`: Compares a command code in d1 against values 221 through 232, branching to distinct handlers for each match; if no match is found it falls through to a default handler.
- `draw_dialogue_portrait_and_text`: Stores a value at offset 132 of the structure in a1, then if the word at offset 0 is zero, looks up two adjacent entries from a table indexed by field 12 plus field 128 and calls a dispatch routine (function code 148) to draw them.
- `frag_tst_bne_move_movea_jsr_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies 136 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### Install

- `find_max_and_prepare_buffer_10`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `transfer_register_and_branch_2`: Copies the contents of register d1 into register d0 and then branches to another routine.
- `get_library_result_status`: Calls a function pointer from a global structure and sets a register to a specific value based on whether the return value is zero or not.
- `initialize_dialog_resource_tables_2`: Initializes dialog resource tables by copying source indices into destination slots based on values at offsets 264 and 496 of the structure.
- `initialize_dialog_resource_tables`: Initializes dialog resource tables by copying source indices into destination slots based on values at offsets 264 and 496 of the structure in a1, then allocates memory for a table of size 1024 (1024) entries if offset 532 is zero.
- `copy_entry_and_load_dialog_resource_2`: Reads a longword from a table at offset 540 of the structure in a1, subtracts two, and stores the result at offset 544 as an upper bound.
- `copy_entry_and_load_dialog_resource`: Copies a longword from a source table indexed by the value at offset 264 of the structure in a1 into a destination table indexed by the value at offset 520, then if the field at offset 532 is zero clears offset 572 and calls through a function pointer with resource ID 564 (hex 556), size 1024, and three other parameters from the structure.
- `initialize_install_dialog_state_2`: Clears the field at offset 572 of the dialog structure in a1, then makes two resource-loading calls via a function pointer (resource IDs 564 and 560) using values from offsets 520 and 208 of the structure.
- `initialize_install_dialog_state`: Checks a flag at offset 528 of the dialog structure in a1, stores its complement into a table entry if zero, then makes several resource-loading calls through a5 using type 560 and various parameters.
- `validate_and_set_install_dialog_state`: Reads the long at offset 544 of a1, inverts it, and if the result is zero branches away.
- `validate_install_disk_entries`: Reads the entry at offset 520 of a1, masks it with a fixed address, and compares against the constant for 'DOS\0'; if not equal it sets offset 524 to 1.
- `frag_tst_bne_lea_move_lsr_movea_jsr_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies 560 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `set_install_dialog_dimensions`: Calls through a5 with d0 of 560 using an address from offset 1816 of a4 shifted right by 2, then stores 10 into offset 508 of a1.

### Stack

- `find_max_and_prepare_buffer_45`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_value`: Copies a longword from register d1 to register d0 and jumps to another routine.

### Prompt

- `find_max_and_prepare_buffer_25`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_long_word_and_branch_5`: Copies the value in d1 to d0 and then jumps to a relative address.
- `copy_prompt_string_to_buffer_2`: Sets bit 2 in a byte indexed by a scaled value, stores d1 shifted right by 2 into the structure in a1, then checks whether the long at offset 0 of a table entry is zero and if so stores a computed pointer there.
- `copy_prompt_string_to_buffer`: Checks whether the long word at offset 0 of the table entry indexed by the object pointer in a1 shifted left by 2 is zero; if so, stores a default pointer derived from a4 plus 192 shifted right by 2 into that slot.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Else

- `find_max_and_prepare_buffer_32`: Walks a linked list to find the maximum value in a field, then writes a header and a sequence of incrementing words into a buffer, sets up a stack frame, and copies a fixed number of words between a temporary area and a global buffer before installing a function pointer and returning.
- `copy_d1_to_d0_4`: Copies a 32_bit value from d1 to d0 and then branches to a fixed offset.

### Status

- `find_max_and_prepare_buffer_40`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame, and copies or copies back a block of sixteen words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `transfer_register_and_branch_6`: Copies the contents of data register d1 into data register d0 and then branches to another routine.
- `initialize_object_status_fields`: Initializes status fields for an object by setting up pointers and flags at specific offsets, then conditionally allocates additional memory blocks based on command codes and table lookups.
- `allocate_object_status_fields_2_2`: Reads two byte values from a table indexed through pointer arrays in a0 using indices at offsets 304 and 4 of the structure in a1, storing them at offsets 316 and 320.
- `allocate_object_status_fields_2`: Tests a long at offset 312 of the structure in a1; if nonzero, allocates two status field blocks via the function pointer in a5 (one of size 344 with count from offset 288 of a1, and one of size 328 with count derived by shifting the value at offset 1092 of the structure at offset 440 of a2 right by two), then clears the long at offset 276 of the structure in a1.
- `allocate_object_status_fields_3`: Calls allocate_object_status_fields up to four times with size 144 bytes each, passing destination pointers derived from offsets 1100, 1116, and 1144 of a structure in a4, along with source data from fields at offsets 288, 292, 296, and 300 of the structure in a1.
- `allocate_object_status_fields`: Calls initialize_object_fields three times with size 144 bytes each, passing a pointer derived from offset 1164 of one structure (shifted right by 2), a value fetched from a table indexed by the field at offset 304 of another structure (shifted left by 2), and a third allocation using a different base pointer at offset 272.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 292 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### Ed

- `find_max_and_prepare_buffer_43`: Walks a linked list to find the maximum value in a field, then writes a header and a sequence of incrementing words into a buffer, sets up a stack frame, and copies a fixed number of words from a source to a destination before installing a function pointer and returning success or failure.
- `move_and_branch_5`: Copies the contents of d1 to d0 and then branches to a nearby instruction.
- `frag_bclr_add_lsl_move_tst_bge_neg_jmp`: Short code fragment that clears bit d0 of the memory just below a3 (moving a3 down), then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then tests d2, then branches if the comparison was greater or equal, then negates d2, then copies d2 to d1, then jumps to the address in a6.
- `frag_moveq_add_lsl_move_jsr_addq_jmp`: Short code fragment that loads 1 into d2, then adds d1 to d2, then shifts d2 left by 2, then loads 0 into d3, then copies an indexed entry from a0 to d3, then loads 4 into d2, then copies d3 to d1, then calls another routine, then adds 2 to d1, then jumps to the address in a6.
- `shift_array_elements_forward`: Reads a count from offset 624 of a2, subtracts one, and stores it at offset 4 of the structure in a1.
- `frag_move_moveq_movea_jsr_jmp`: Short code fragment that copies the memory at a1 to d1, then loads 16 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_moveq_movea_jsr_add_neg_move_lsl_j`: Short code fragment that loads 16 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then adds the memory at a1 to d1, then negates d1, then copies the memory at an offset from a2 to d2, then adds the memory at an offset from a2 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `allocate_and_link_new_entry`: Calls through a5 with d1 set to zero and a parameter of 16, stores the returned value at offset 0 of the structure in a1, then writes the current head pointer from offset 26c of a2 into the table in a0 at that index.
- `insert_element_shifting_backward`: Increments the count at offset 624 of a2 if it differs from the value at offset 672, then stores the incremented count plus one at offset 4 of the structure in a1.
- `frag_move_moveq_movea_jsr_jmp_2`: Short code fragment that copies the memory at a1 to d1, then loads 16 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_move_moveq_lea_jsr_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 12 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at a1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `clear_fields_and_return_minus_one`: Makes three calls through a5 with d0 set to 16 and different a4 offsets (minus 112, minus 204, and minus 140), passing d1 as zero for the second call and the value at offset 0 of a1 for the third.
- `frag_nop_moveq_lea_jsr_cmp_bne_bra`: Short code fragment that pauses for one no-operation step, then loads 0 into d1, then loads 12 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `swap_pointers_and_negate_value`: Loads a pointer from offset 620 of the structure in a2, uses it to index into the table at a0, and stores the result back into offset 620.
- `resolve_room_exit_transition`: Queries room properties via command 16, 20, and 24, then compares the retrieved exit identifier against the current room counter at offset 604 of the structure in a2; if they match, it updates the room state by loading a new room index from a backup table, clearing flags, adjusting a movement budget at offset 684, and writing sentinel values into two lookup tables before dispatching via a tail call.
- `decrement_counter_and_copy_fields`: Decrements a longword at offset 604 of the structure in a2 by reading from (a1) minus one, then calls a routine via a5 with command 32.
- `copy_fields_and_decrement_counter`: Copies three longwords from the structure at a1 into d3, d2, and d1, then calls a routine via a5 with d0=32 using offset 348 of a4 as the target.
- `copy_fields_and_compare_counter`: Copies three longwords from the structure at a1 into d3, d2, and d1, then calls a routine via a5 with d0=32 using offset 348 of a4 as the target.
- `frag_move_sub_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then copies the memory at an offset from a1 to d2, then subtracts d1 from d2, then copies d2 to d1, then loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `fill_table_entries_in_loop`: Calls a routine via a5 twice with d0=24 using pointers from offsets 628 and 644 of a2 as targets.
- `frag_move_add_lsl_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at an offset from a2 to d2, then adds the memory at an offset from a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `branch_on_difference_comparison`: Stores the values of d2 and d1 into offsets 12 and 16 of the structure in a1, then compares offset 12 with d1 and branches if greater.
- `store_difference_at_table_index`: Computes the difference between longwords at offsets 20 and 8 of the structure in a1, then adds the value at offset 16 to the longword at offset 608 of a2.
- `indirect_jump_stub_3`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `initialize_structure_and_shift_entries`: Calls a function pointer multiple times with different type codes and source pointers to populate offsets 4, 8, and 12 of the structure in a1, clears two global fields at offsets 844 and 848 of a2, then compares globals at offsets 624 and 672.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `increment_counters_and_copy_entry`: Increments the longword pointed to by a1 and the value at offset 712 of a2.
- `copy_bytes_and_store_table_entry`: Calls a routine via a5 with d0=28 using a pointer from offset 640 of a2 as target.
- `frag_bclr_move_bra`: Short code fragment that clears bit d0 of the memory at a0 (advancing a0), then copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `shift_block_downward_in_loop`: Loops copying longwords from the table at a0 upward: each iteration reads from index d1 (offset 8 of a1) and writes to index d1 plus offset 4 of a1, both scaled by 4.
- `frag_nop_move_sub_cmp_bge_bra`: Short code fragment that pauses for one no-operation step, then copies the memory at an offset from a2 to d3, then subtracts d2 from d3, then copies d3 to the memory at an offset from a1, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater or equal, then subtracts d2 from the memory at an offset from a2, then jumps to another point in the code.
- `shift_block_upward_in_loop`: Loops copying longwords from the table at a0 downward: each iteration reads from index (offset 4 plus offset 0 of a1) scaled by 4 and writes to index offset 0 of a1 scaled by 4.
- `frag_add_moveq_cmp_bge_not_move_jmp`: Short code fragment that adds the memory at an offset from a2 to d1, then loads 0 into d2, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater or equal, then inverts d2, then copies d2 to d1, then jumps to the address in a6.
- `save_and_compare_coordinate_pair`: Saves the values at offsets 700 and 704 of the structure in a2 into offsets 8 and 12 of the structure at a1, then overwrites those two global offsets with d1 and d2.
- `frag_nop_tst_bne_move_moveq_movea_jsr_b`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then copies the memory at an offset from a2 to d2, then loads 6 into d1, then loads 16 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `clear_two_display_regions`: Calls a routine via a5 with d0=16, d1=0, and d2 set to the first longword of a1, using a pointer from offset 636 of a2 as a4.
- `frag_tst_bne_move_moveq_movea_jsr_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then copies the memory at an offset from a2 to d2, then loads 7 into d1, then loads 16 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `clear_two_regions_variant_nine`: Calls a routine via a5 with d0=16, d1=0, and d2 set to the first longword of a1, using a pointer from offset 636 of a2 as a4.
- `load_queue_bounds_and_dispatch`: Copies the longword at offset 624 of a2 to offset 8 of the record in a1, then copies the value at offset 712 of a2 to offset 12 of the record.
- `frag_moveq_add_bra_3`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `decrement_queue_counter_and_dispatch`: Loads a global counter at offset 712 of the structure in a2, decrements it by one, and stores the result at offset 8 of the record in a1.
- `frag_moveq_add_bra_4`: Short code fragment that loads 255 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_movea_jsr_jmp`: Short code fragment that tests the memory at a1, then branches if the last result was not zero, then loads 0 into d3, then copies the memory at an offset from a2 to d2, then loads 5 into d1, then loads 20 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `process_queue_entries_conditionally`: Tests a global flag at offset 856 of the structure in a2; if nonzero it calls a routine via a5 with command 20 on data at offset 476 of a4, then issues two more calls using values from offsets 712 and 708 and offset 960 respectively.
- `compute_movement_delta_and_issue_commands`: Stores -1 at offset 4 of the record in a1, reads a signed value from a table indexed by a global base at offset 608 plus d1 scaled by 4, and stores it at offset 8.
- `store_value_and_issue_setup_calls`: Stores d1 into a global flag at offset 856 of the structure in a2, then calls a routine via a5 with command 16 using a pointer from offset 260.
- `initialize_record_fields_and_branch`: Sets d3 to 3, loads a value from offset 960 of the global structure into d2, then calls a routine via a5 with command 12 using a pointer from offset 388.
- `frag_lea_move_lsr_bra_30`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_31`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_lea_move_lsr_bra_32`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_move_subq_blt_moveq_cmp_bgt_lsl_mo`: Short code fragment that copies the memory at an offset from a2 to d1, then subtracts 1 from d1, then branches if the comparison was less, then loads 17 into d2, then compares d1 with d2, then branches if the comparison was greater, then shifts d1 left by 1, then copies a location in the code to a3, then jumps to another point in the code.
- `issue_two_draw_commands_for_record`: Copies d1 into d3, loads offset 16 of the record in a1 into d2 and offset 12 into d1, then calls a routine via a5 with command 12 using a pointer from offset 868.
- `mask_flags_and_store_offsets`: Masks d4 with the value 28684, then calls a routine via a5 using a pointer from offset 680.
- `frag_tst_bne_moveq_jmp`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_sub_movea_jsr_bra`: Short code fragment that loads 9 into d1, then copies d1 to the memory at an offset from a2, then loads 10 into d2, then copies the memory at an offset from a2 to d3, then subtracts d2 from d3, then copies d3 to d1, then loads 12 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_subq_moveq_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `increment_or_wrap_counter_with_call`: Loads a global value from offset 676 and compares it to the value at offset 708.
- `frag_addq_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then jumps to the address in a6.
- `decrement_counter_or_query_state`: Begins with a nop, then tests the global at offset 712; if nonzero it branches to an alternate path.
- `frag_subq_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a2, then jumps to the address in a6.
- `compare_counter_and_query_or_increment`: Begins with a nop, loads the global at offset 712 into d1, and compares it to the value at offset 624.
- `frag_addq_jmp_2`: Short code fragment that adds 1 to the memory at an offset from a2, then jumps to the address in a6.
- `poll_and_loop_on_flag`: Calls a routine through the dispatch pointer with command 12 and a pointer from offset 740 of the global structure, then computes a sum from offsets 708 and 776 into d1.
- `reset_counters_on_overflow`: Calls a routine with command 12 using a pointer from offset 740, then compares the sum of offsets 708 and 776 against the value at offset 616.
- `frag_nop_move_add_bra`: Short code fragment that pauses for one no-operation step, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then copies d1 to the memory at a1, then jumps to another point in the code.
- `read_characters_skipping_spaces`: Calls a routine via a5 with command 16 after adjusting a4 by negative 80, then stores the returned value into the pointer in a1.
- `read_char_skip_spaces`: Calls a routine with command 16 after adjusting a4 by negative 80, stores the returned d1 into the pointer in a1.
- `conditionally_update_two_fields`: Calls a routine with command 12 using a pointer from offset 736 of the global structure.
- `frag_moveq_lea_jsr_move_bra`: Short code fragment that loads 12 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at a1, then jumps to another point in the code.
- `frag_moveq_lea_jsr_move_add_cmp_bge_bra`: Short code fragment that loads 16 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at a1, then loads 1 into d1, then adds the memory at an offset from a2 to d1, then compares d1 with the memory at a1, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `read_characters_with_boundary_check`: Calls a routine via a5 with command 16 after adjusting a4 by negative 48, then stores the returned value into the pointer in a1.
- `process_entry_and_shift_buffer`: Calls a routine with command 16 after adjusting a4 by negative 48, stores the result into the pointer in a1, and branches back while that value is zero or the byte at index (value minus 1) times 4 plus offset 612 times 4 in the buffer is a space.
- `process_text_entry_dialog`: Runs an interactive text-entry loop that reads cursor position values from offsets 708 and 712 of the state structure, renders them via a drawing routine called through a5, then waits for keyboard input.
- `handle_text_entry_key`: Handles keyboard input for text entry: on backspace (key 8) it erases a character from the buffer and decrements the cursor position at offset 700; on carriage return or escape it stores event data, updates a flag at offset 888, and calls a screen-draw routine; on other printable keys it appends the character to the text buffer and increments the cursor if space remains.
- `process_text_input_key`: Processes keyboard input for text entry: if the key is carriage return (13) or escape (27), stores two words from the event record into global offsets 708 and 712, decrements a counter at offset 700 and writes it as a byte.
- `store_byte_into_indexed_buffer`: Calls a routine via a5 with command 24 using a pointer loaded from offset 396 of a2 as target.
- `process_input_event_dispatch`: Stores two words from the event record into global state at offsets 708 and 712, decrements a counter at offset 700 and writes it as a byte into a table indexed by a value at offset 820, then sets a flag at offset 824 to one.
- `process_editor_command_dispatch`: Reads a command character via a function pointer, validates it as digit or uppercase letter range, then dispatches to sub-handlers based on the ASCII value using comparisons against constants 66 through 81.
- `process_command_byte`: Reads a command byte from offset 4 of the structure in a1, compares it against ASCII letter constants (65, 90, 64), and dispatches to different handlers via a function pointer in a5.
- `frag_moveq_cmp_beq_subq_bra`: Short code fragment that loads 255 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_movea_jsr_bra`: Short code fragment that loads 8 into d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_add_movea_jsr_bra`: Short code fragment that loads 1 into d1, then adds the memory at a1 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_tst_bgt_moveq_movea_jsr_jmp`: Short code fragment that tests the memory at a1, then branches if the comparison was greater, then loads 9 into d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `copy_room_data_set_flag`: Copies 32 bytes of data from two offsets within the structure pointed to by a2 into destination buffers, then sets the long at offset 3bc in that structure to -1 and branches back into the caller's code.
- `copy_buffer_and_negate_value`: Clears d2, copies 32 bytes from the buffer at offset 828 of the structure in a2 using the source length at offset 808 via a function pointer in a5, stores the value at offset 624 into offset 712, negates the value at offset 776 and stores it at offset 708, then copies another 32 bytes from the buffer at offset 832 using the source length at offset 908 via the same function pointer, and branches to a later routine.
- `frag_moveq_lea_jsr_movea_move_bra`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `copy_32_bytes_and_store_zero`: Copies 32 bytes from an offset in the structure pointed to by a4 into a4, then copies 32 bytes from an offset in the structure pointed to by a2 into a4, calling through a5 each time.
- `frag_moveq_movea_jsr_bra_2`: Short code fragment that loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_movea_jsr_bra_3`: Short code fragment that loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra_2`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra_3`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `copy_screen_and_check_input`: Copies two 32-byte blocks from offsets 896 and 900 of the structure in a2 into a buffer at offset 2408, decrementing a counter at offset 824.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_cmp_bne_bra`: Short code fragment that loads 70 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was not zero, then loads 1 into d1, then jumps to another point in the code.
- `query_three_resources_and_branch`: Stores -1 into offset 20 of the structure in a1, then makes three calls through the function pointer in a5 with command code 36, querying resources at offsets 2576 and 2408 from a4 and at offset 828 from a2.
- `copy_text_and_set_flag`: Copies 32 bytes of data from two source offsets (900 and 920) within the structure pointed to by a2 into destination buffers, calling a copy routine via pointer in a5 each time, then sets the long at offset 956 in the same structure to -1 and branches back into the caller.
- `frag_move_moveq_movea_jsr_bra_4`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `copy_two_blocks_set_flag`: Copies 32 bytes from offset 968 of the structure pointed to by a4 into a destination buffer, then copies another 32 bytes from offset 828 of the structure in a2 into a second buffer, using a shared copy routine called via a5 with size 32 in d0.
- `frag_move_moveq_movea_jsr_bra_5`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a2, then jumps to another point in the code.
- `initialize_room_state`: Queries three values via a dispatch table using function codes 32, 36, and 40, stores the first result at offset 20 of the structure in a1, subtracts the third from it, clears a global variable at offset 712 of a2, copies the remainder to offsets 24 and 28 of the structure, then loops calling function code 44 with an incrementing counter while the counter is less than or equal to the value at offset 24.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra_6`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_clr_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then clears the memory at an offset from a2, then loads 0 into d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `query_dialog_and_store_result_2`: Checks whether a flag at offset 956 of the structure in a2 is nonzero, then clears a field at offset 24 of the dialog state in a1 and makes three type-40 calls through a5: one to query a dialog option (storing the result into offset 20 of a1), one to read from a buffer at offset 868 of a2 using an index derived from offset 672, and one more query.
- `query_dialog_and_store_result`: Calls through a5 with type 40 on the object at offset 392 of a2, stores the result into offset 20 of a1 and clears offset 24.
- `query_dialog_and_compare_result`: Computes an index by adding 1 to the value at offset 672 of a2, then makes two function-pointer calls through a5 with type 40 and different base pointers from offsets 868 and 300 of a2.
- `reset_dialog_state_and_branch`: Clears two fields at offsets 12 and 16 of the structure pointed to by a1, setting offset 12 to -1 and loading offset 16 from offset 824 of the global data in a2, then branches unconditionally to another routine.
- `frag_move_moveq_movea_jsr_bra_7`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `compare_object_with_scene_entries`: Compares a 32-byte object identifier loaded from offset 724 of the game state against entries at offsets 2576, 2408, and 2700 in the scene buffer using a comparison routine called via function pointer, then compares additional fields from offsets 600, 604, 888, and 892 against entries at offsets 784 and 72.
- `frag_move_moveq_movea_jsr_bra_8`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra_9`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_lea_jsr_subq_move_bra`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then subtracts 1 from d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_lea_jsr_subq_move_bra_2`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then subtracts 1 from d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_lea_jsr_move_bra_2`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_clr_bra_2`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_clr_move_moveq_movea_jsr_bra`: Short code fragment that clears the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `clear_buffers_read_dialog_input`: Clears five 32-byte buffers at offsets within the game state structure via repeated copy calls, then enters a loop that reads characters from an input source, classifying them as digits (0-9), uppercase letters (A-Z), or special characters to build dialog text into a buffer, with branching based on accumulated character type and length.
- `copy_blocks_set_destination`: Computes a word offset by dividing a pointer at offset 2264 of a4 by 4, stores it at offset 20 of a1, then makes six calls to copy 40-byte blocks via the dispatch function in a5 using source and destination pointers loaded from various offsets of a2.
- `copy_three_blocks_via_dispatch`: Copies three 40-byte blocks by loading source addresses from offsets 724, 20 of a1, 892, and 888 of a2 into d1/d2, setting destination pointers from offsets 360, 364, and 72 of a2 into a4, and calling through the function pointer in a5 for each copy, then branches to another routine.
- `dispatch_command_code_handler`: Reads a command code from offset 4 of the structure in a1 and dispatches through a series of comparisons: codes below 66 are checked individually against -1, 40, 41, and 65 with exact-match branches; codes 66 through 73 use range-based branching to separate handler groups; codes at or above 16971 branch to a high-range handler.
- `dispatches_input_key_codes`: Compares the value in d1 against constants 68, 69, 70, and 73, branching to distinct handlers for each match or falling through to a default handler.
- `dispatch_command_range_handler`: Compares the command code in d1 against values 77, 78, 80, and 81, branching to distinct handler routines for each match; if the code is below 77 it falls through to a prior branch, and if it is 83 or above it branches to an upper-range dispatcher.
- `dispatch_command_by_opcode`: Compares the opcode in d1 against values 84, 85, 88, 16965, and 16966, branching to distinct handler routines for each match.
- `dispatch_tag_code_handlers`: Compares the tag code in d1 against four-character ASCII constants (CE, CL, CR, CS, DB, IF) using a sequence of compare-and-branch pairs and branches to the corresponding handler for each recognized tag, falling through to a default handler for unrecognized tags.
- `frag_beq_cmpi_bra`: Short code fragment that branches if the last result was zero, then compares d1 with 17475, then branches if the last result was zero, then compares d1 with 17745, then branches if the last result was zero, then compares d1 with 17752, then branches if the last result was zero, then compares d1 with 18754, then branches if the last result was zero, then jumps to another point in the code.
- `dispatch_five_tag_codes`: Compares the value in d1 against five four-character ASCII constants (SH, LC, RP, SA, SB) using a sequence of compare-and-branch pairs, branching to different code paths for each match.
- `dispatch_four_character_tag`: Compares the value in d1 against five four-character ASCII constants (SL, SR, ST, UC, WB) using a sequence of compare-and-branch pairs, jumping to different handlers for each match or falling through to a default branch if none match.
- `frag_moveq_movea_jsr_move_bra`: Short code fragment that loads 0 into d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 1 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `query_input_with_fallback`: Sets a result flag to -1, then queries two input sources via an indirect call through a5: first with command 44 on the object at offset 392 of a2, then with command 32 on the object at offset 980.
- `frag_moveq_movea_jsr_bra_4`: Short code fragment that loads 10 into d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_cmp_beq_cmpi_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 255 into d2, then compares d1 with d2, then branches if the last result was zero, then loads 7 into d3, then compares d1 with d3, then branches if the last result was zero, then compares d1 with 155, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_ble_subq_beq_move_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the comparison was less or equal, then subtracts 1 from the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a2, then jumps to another point in the code.
- `dispatch_on_value_via_table`: Loads 32 into d0, adjusts a4 to point at a structure offset, and calls through a5.
- `frag_moveq_cmp_beq_movea_jsr_bra`: Short code fragment that loads 59 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then loads 11 into d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_tst_beq_movea_jsr_jmp`: Short code fragment that loads 1 into d1, then copies d1 to the memory at an offset from a2, then tests the memory at a1, then branches if the last result was zero, then loads 9 into d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_move_moveq_movea_jsr_clr_jmp`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 12 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then clears the memory at an offset from a2, then jumps to the address in a6.
- `initialize_pathfinding_state_fields`: Reads two signed values from a table indexed by global offsets 608 and 624 of the structure in a2, negates each if negative, stores them at offsets 4 and 8 of the record in a1, sets offset 12 to 1, then branches to a loop that advances pointers through the table while checking bounds.
- `advance_pointers_with_bounds_check`: Loops by storing a global index at offset 620 into a table in a0 indexed by the value at offset 4 of a1, calling through a5 twice to advance offsets 4 and 8 of a1, incrementing offset 12, and repeating until offset 8 matches a global at offset 604 or offset 12 reaches the count at offset 0.
- `frag_nop_move_clr_bra`: Short code fragment that pauses for one no-operation step, then copies the memory at an offset from a2 to the memory at an offset from a1, then clears the memory at an offset from a2, then jumps to another point in the code.
- `advance_single_pointer_to_limit`: Loops by storing the value at offset 4 of a1 into a table in a0 indexed by that same value, updating the global at offset 620, calling through a5 with d0 set to 20 to advance offset 4 of a1, and repeating until offset 4 equals the count stored at offset 0.
- `reset_state_variables_via_calls`: Calls through a5 four times with d0 set to 12 using different base pointers from offsets 852, 844 (minus 60), 968, and 772 of a2.
- `select_action_by_range_compare`: Tests the globals at offsets 844 and 848 of a2 for zero.
- `frag_nop_move_add_lsl_tst_bge_neg_jmp`: Short code fragment that pauses for one no-operation step, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then tests d2, then branches if the comparison was greater or equal, then negates d2, then copies d2 to d1, then jumps to the address in a6.
- `frag_cmp_ble_add_sub_move_bra`: Short code fragment that compares d2 with the memory at an offset from a2, then branches if the comparison was less or equal, then adds d2 to d4, then subtracts d1 from d4, then copies d4 to the memory at an offset from a2, then adds d3 to the memory at an offset from a2, then jumps to another point in the code.
- `shift_elements_and_fill_buffer`: Calls through a5 with d0 set to 28 using the pointer at offset 640 of a2.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a2, then jumps to another point in the code.
- `fill_buffer_with_negated_values`: Loops by incrementing the global at offset 624 of a2, storing the negation of offset 4 of a1 into the table in a0 indexed by that counter plus a base from offset 608, calling through a5 with d0 set to 28 to advance offset 4 of a1, and repeating until the counter equals the limit at offset 672 or offset 4 exceeds the value at offset 684.
- `compute_range_and_adjust_bounds`: Calls through a5 with d0 set to 12 using pointers from offsets 944, 876, 852, 780, 692, and 876 of a2 to compute values stored at offsets 0 and 4 of a1.
- `render_dialog_text_lines`: Copies two fields from offsets 844 and 848 of the structure in a2 into the structure pointed to by a1, then repeatedly calls through a5 with various size parameters (20, 24, 28, 40) and source pointers from different offsets of the structure in a2 to draw text lines.
- `draw_dialog_text_lines`: Checks whether the value at offset 12 of the structure in a1 equals negative one; if not, it calls through a5 twice with d0 set to 28 using pointers from global offsets 692 and 656 of a2.
- `indirect_jump_stub_4`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `shift_row_entries_leftward`: Reads a byte from a table indexed by d1 times four in a0, decrements it by one, stores the result at global offset 616 of a2 and at offset 4 of a1, then loops copying bytes from consecutive positions in the source row into a destination row starting at global offset 612, incrementing an index until the count is exhausted.
- `set_sentinel_and_query_twice`: Stores negative one into the global at offset 732 of a2, then calls through a5 twice with d0 set to 16 using pointers from offsets 668 and 864 of a2, passing the value at offset 712 as d1 each time.
- `query_two_related_values`: Calls through a5 with d0 set to 16 using the pointer at offset 660 of a2 and passing the value at offset 712 as d1, then calls through a5 again with d0 set to 16 using a pointer derived by subtracting 104 from the previous a4 result, passing the value stored at offset 0 of a1 as d1.
- `clear_fields_and_call_handler_five_times`: Clears the long at offset 708 of the structure in a2, then calls the routine pointed to by a5 five times with varying parameters loaded from offsets 636, 744, 760, 772, and 900 of that structure, passing constant 12 in d0 each time.

### Binddrivers

- `parse_command_line_arguments_3`: Retrieves the command line string from the operating system and parses it into a linked list of null-terminated argument strings, handling quoted strings and converting certain characters like 'n' or 'e' to newline or escape characters, then calls bind_expansion_drivers.
- `bind_expansion_drivers`: Opens expansion.library and icon.library to obtain a list of expansion devices, then iterates through the driver table to find, initialize, and temporarily disable each driver before restoring the device state and cleaning up the library handles.
- `find_driver_entry`: Scans a table of short values starting from an offset derived from a parameter, decrementing a counter and advancing a pointer until it finds an entry whose first short equals a constant and whose second short points back to the entry itself, then returns the pointer to that entry; otherwise it returns null.
- `iterate_driver_data`: Iterates through a buffer or list, performing arithmetic on a counter and updating a value via another routine.
- `calculate_string_index`: Uses a series of calls to determine an index and a value, then performs conditional logic to return a result or zero.
- `traverse_handler_chain`: Iterates through a linked list of handlers and updates a pointer in a structure if a certain bit is set in a memory location, then calls a library function.
- `follow_parent_chain`: Follows a linked list by repeatedly following a field located at a fixed offset from the current node, returning a value containing a flag and the current pointer if the pointer matches a target or becomes zero.
- `skip_non_slash_colon`: Checks a character string for a leading slash or colon, decrementing a length counter while a character is between those two characters, and returns zero if the length becomes negative or one otherwise.
- `parse_decimal_integer`: Reads a null-terminated string through a pointer and accumulates a decimal integer from consecutive ASCII digit characters, stopping at the first non-digit or null byte, and returns the accumulated value.
- `clamp_value_by_offset`: Calls another routine with two arguments and, if the sum of the first argument and a third argument is less than the returned value, returns zero; otherwise it returns the result unchanged.
- `call_library_vector_102`: Library stub: loads a library base from a global variable and calls the library function at offset minus 102 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_120`: Library stub: loads a library base from a global variable and calls the library function at offset minus 120 of that base, returning its result to the caller.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_make_library`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_alert`: Library stub: loads its arguments and the exec library base, calls Alert and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_super_state`: Library stub: loads its arguments and the exec library base, calls SuperState and returns its result to the caller.
- `call_user_state`: Library stub: loads its arguments and the exec library base, calls UserState and returns its result to the caller.
- `compare_two_strings`: Compares two byte strings byte by byte until a zero byte is found, returning a value indicating if a byte in the first string is greater than the byte in the second or if the strings are identical.
- `load_pointer_to_a0`: Loads a value from an offset of 4 bytes from the stack pointer into a0.
- `compute_checksum`: Initializes a 32-bit accumulator to all ones and decrements it by one for each byte in a null-terminated string, then returns the bitwise NOT of the accumulator.
- `find_char_in_string`: Scans a string for a specific byte, returning a pointer to the location of that byte or returning null if a null terminator is encountered first.
- `copy_c_string`: The library code copies bytes from a source pointer to a destination pointer until a zero byte is encountered, advancing both pointers each iteration.
- `verify_string_checksum`: Calls two routines to obtain values, and if the high word of the second return value is less than or equal to the lower word, it calls a third routine and returns a calculated offset if the third routine returns zero; otherwise it returns zero.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.

### Search

- `find_max_and_prepare_buffer_44`: Walks a linked list of entries to find the maximum value stored in a field, then if a certain condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame, and copies or copies back certain data blocks before installing a function pointer and returning a success or failure code.
- `move_register_to_d0`: Moves the contents of d1 to d0 and then branches to another instruction.
- `initialize_script_execution_state_4`: Computes a value by adding a register to the structure pointer in a1 and shifting right by two, stores it at offset 12 of that structure and at offset 648 of the table in a2, then clears several associated counters.
- `resolve_script_command_operands`: Computes a script segment pointer by adding offset 536 of the structure in a1 to the value at offset 648 of the table in a2, shifts by two, and stores the result at offset 540; then reads two operand bytes from that segment using indices from offsets 0 and 4 of the structure, storing them at offsets 544 and 548, before branching to the command dispatch routine.
- `parse_script_byte_loop`: Loops through script data indexed by a pointer table, reading bytes at offsets determined by computed indices and dispatching on values 35, 37, 39, 40, 63, and 124 as opcodes.
- `check_dialogue_line_completion`: Checks whether the value at offset 548 of the structure in a1 is zero; if so, sets d1 to one plus the value at offset 540 and calls through a5 with function code 564 on the table at offset 536 of a4.
- `dispatch_script_command_codes_2`: Reads a command code from offset 548 of the structure in a1 and compares it against constants 35, 37, 40, and 124, branching to one of four handler paths based on which value matches.
- `increment_counter_and_dispatch`: Increments a 32-bit counter at offset 536 of the structure in a1, then compares it against a limit at offset 652 of the table in a2 and branches forward if the counter is greater or equal.
- `frag_tst_bne_moveq_jmp_2`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_dialogue_line_and_dispatch_3`: Increments a line counter at offset 532 of the structure in a1, reads a command byte from the data table in a0 using that counter and an index from offset 8 of the structure, stores it at offset 668 of the global state in a2, then saves and clears the pending-command fields at offsets 652 and 656.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `check_dialogue_trigger_byte`: Computes an index by adding one to the value at offset 548 of the structure in a1, multiplies the word at offset 0 of that structure by four and adds the result, then reads a byte from the table in a0 at that computed index and stores it into offset 552 of the structure.
- `dispatch_dialogue_command_byte_2`: Reads a command byte at offset 552 of the structure in a1 and compares it against six constants (35, 37, 39, 40, 63, 124), branching to different handlers for each match.
- `frag_moveq_add_bra_5`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_nop_tst_bne_moveq_move_bra`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `search_table_for_matching_entry_2`: Loops from index one up to a count loaded from offset 652 of a global structure, computing an indexed address in the table at a0 using a base offset from offset 648 of that structure.
- `frag_addq_move_add_lsl_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_addq_move_lsl_add_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then shifts d1 left by 2, then adds the memory at an offset from a2 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a2, then jumps to the address in a6.
- `frag_moveq_cmp_bne_lea_jsr_jmp`: Short code fragment that loads 39 into d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then loads 12 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then does the same 3 steps again, then jumps to the address in a6.
- `frag_move_moveq_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then copies the memory at an offset from a2 to the memory at an offset from a1, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_jmp`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_moveq_lea_jsr_move_jmp`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d2, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d1, then jumps to the address in a6.
- `invoke_two_subroutines_conditionally`: Calls a routine through a5 with command 20 and an adjusted stack pointer, stores the result back into the record in a1, then checks whether a global value at offset 668 equals 41.
- `dispatch_command_code_value_2`: Reads the 32-bit value at offset 4 of the record in a1 and compares it against constants -1, 35, 40, 41, and 124, branching to different handler paths for each match.
- `initialize_record_and_query_state_2`: Clears the longword at offset 4 of the record in a1, calls through a5 with command 20 and stores the result at offset 8, then checks the value at offset 668 of the structure in a2 against constants 124, 41, and -1.
- `store_byte_at_indexed_position`: Computes an index by shifting a value from offset 640 of a global structure left by two bits and adding the base pointer in a1, then stores a byte from offset 675 of that structure into the table at a0 at the computed offset.
- `frag_move_moveq_lea_jsr_bra_2`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `swap_bytes_along_linked_chain_3`: Loops by reading a byte from the table at a0 at an index formed from offset 664 of a global structure shifted left by two plus a base in a1, saving it to offset 8 of the record.
- `frag_nop_move_tst_bne_jmp`: Short code fragment that pauses for one no-operation step, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to the address in a6.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `follow_chain_until_null_terminator_3`: Loops by reading a byte from the table at a0 using an index built from offset 664 of a global structure shifted left by two plus the current value in a1, storing it back into a1.
- `clear_search_state_and_fill_buffer`: Clears multiple fields in the global structure at a2 (offsets 648, 652, 668, 656, 672, 680), stores parameters from d1 and d2 into offsets 660 and 664, reads a byte from the buffer in a0 at index d1 shifted left by 2 and stores it at offset 676 and offset 8 of the record in a1.
- `call_three_subroutines_with_parameters`: Calls a routine through a5 three times in sequence: first with command 20 and an adjusted stack pointer, then with command 32 and d1 zero, then with command 20 and d2 zero.
- `query_and_allocate_search_node`: Calls through a5 with command 12 and d1 set to 1 using the pointer at offset 148 of the structure in a2 as a4.
- `dispatch_search_operation_variants`: A large multi-branch routine that performs several distinct operations depending on the entry point reached.

### Mount

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `copy_and_branch_mount`: Copies the contents of d1 into d0 and then performs a relative branch.
- `initialize_map_resource_pointers`: Initializes pointer fields in a map structure by computing word-encoded addresses from offsets within a resource descriptor, then loads map data via repeated calls to copy_resource_and_conditionally_load_2 with type 532.
- `copy_resource_and_conditionally_load_2`: Calls a function via a5 three times with type constant 532 and destination pointers at offsets 2532, 752, and 3544 of the structure in a4, passing a long from offset 632 of the structure in a2 as the resource identifier.
- `copy_resource_and_conditionally_load_more`: Reads a long from offset 632 of the structure in a2, passes it with a type constant to a function via a5, and stores the result into offset 520 of the structure in a1.

### Delete

- `find_max_and_prepare_buffer_4`: Walks a linked list to find the maximum value in a field, then if a condition is met, writes a header and a sequence of increasing words into a buffer, sets up a stack frame, and copies a block of sixteen words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `transfer_register_and_branch`: Copies the contents of register d1 to register d0 and then branches to another routine.
- `initialize_script_execution_state`: Computes a value as one quarter of the sum of 16 and the structure pointer, stores it at offset 12 of the structure in a1 and at offset 636 of the table in a2, then clears several associated fields.
- `resolve_script_command_pointers`: Computes a script segment base address by adding offset 536 of the structure in a1 to the value at offset 636 of the structure in a2, scaling by four, and stores it at offset 540.
- `dispatch_script_command_codes_2_2`: Dispatches script command codes by reading bytes from a table indexed through pointer offsets, comparing each byte against constants 35, 37, 39, 40, 63 and 124 to select action branches.
- `increment_counter_and_dispatch_2`: Increments a 32-bit counter at offset 536 of the structure in a1, then compares it against a limit stored at offset 652 of the table in a2 and branches accordingly.
- `dispatch_script_command_byte`: Reads the command byte at offset 548 of the structure in a1 and dispatches on it: value 35 branches to one handler, 37 to another, and values 40 or 124 share a third handler that conditionally calls check_dialogue_line_completion before falling through.
- `compare_counter_and_dispatch`: Increments a 32-bit counter at offset 336 of the structure in a1, then compares it against a limit loaded from offset 640 of the table in a2.
- `frag_tst_bne_moveq_jmp_3`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_dialogue_line_and_dispatch`: Increments a line counter at offset 532 of the structure in a1, reads a command byte from a table indexed by that counter via a0 and stores it at offset 656 of the structure in a2, then saves and clears two fields at offsets 640 and 644.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `check_next_byte_match`: Computes an index from two fields at offsets 548 and 0 of the structure in a1, reads a byte from the table in a0 at that index, and stores it at offset 552.
- `dispatch_dialogue_command_byte`: Reads a command byte at offset 552 of the structure in a1 and compares it against six specific values (35, 37, 39, 40, 63, 124), branching to different handler routines based on which value matches.
- `frag_moveq_add_bra_6`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_nop_tst_bne_moveq_move_bra_2`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `search_table_for_matching_value`: Loads a count from offset 640 of a2 into the structure at a1, then loops comparing the long at (a1) against entries in a table indexed by a counter scaled by 4 and offset by the stride at offset 636 of a2.
- `frag_addq_move_add_lsl_jmp_2`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra_2`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `increment_index_and_read_byte`: Increments the long at offset 294 of a2 by 1, then computes an address using that value plus the stride from offset 288 of a2 scaled by 4 into a0, reads a single byte from that address, zero-extends it into d2, stores it as a long at offset 290 of a2, and jumps to another routine via a6.
- `compare_value_and_call_handler_twice`: Compares the long at offset 290 of a2 against 39 (decimal); if equal it calls a subroutine through a5 with d0 set to 12 and a4 adjusted by minus 48, then unconditionally calls the same subroutine again before jumping to another routine via a6.
- `store_indices_and_call_handler`: Stores the long at offset 294 of a2 into (a1) and the long at offset 290 of a2 into 4(a1), then sets d0 to 20, adjusts a4 by minus 28, calls a subroutine through a5, and branches forward to continue execution.
- `frag_moveq_move_jmp_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d1, then jumps to the address in a6.
- `call_handler_with_two_offsets`: Calls a subroutine through a5 with d0 set to 32 and a4 unchanged, saves the long at (a1) into d2, then calls the same subroutine again with d0 set to 20 and a4 offset by 104, loads the result from (a1) into d1, and jumps to another routine via a6.
- `call_handler_and_conditionally_reset_flag`: Calls a subroutine through a5 with d0 set to 20 and a4 offset by 132, stores the result back into (a1), then compares the long at offset 656 of a2 against 41; if not equal it stores minus 1 into offset 668 of a2, calls the subroutine again with d0 set to 20 and a4 adjusted by minus 28, loads the result from (a1) into d1, and jumps via a6.
- `dispatch_command_code_value`: Reads a command code from offset 4 of the record in a1 and compares it against values -1, 35, 40, 41, and 124, branching to different handler paths for each match or falling through to a default path.
- `initialize_record_and_query_fields`: Clears offset 4 of the record in a1, calls a routine through a5 with command 20 and stores the result at offset 8, then compares the value at offset 656 of the structure in a2 against 124, 41, and -1 to select further processing paths, calling additional routines through a5 with commands 24 and other values.
- `write_byte_to_indexed_table_entry`: Computes an address in a0 using the long at offset 28c of a2 scaled by 4 plus the value at (a1), writes the byte from offset 297 of a2 into that address, stores the long at offset 294 of a2 into (a1), then calls a subroutine through a5 with d0 set to 24 and a4 adjusted by minus 160 before branching forward.
- `frag_move_moveq_lea_jsr_bra_3`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_nop_bra_2`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `swap_bytes_along_linked_chain`: Loops by reading a byte from a table indexed by the value at (a1) scaled by 4 plus the stride at offset 652 of a2 into offset 8(a1), then writes the byte from 7(a1) back into that same table position, updates (a1) from offset 8(a1), and repeats until (a1) becomes zero.
- `frag_nop_move_tst_bne_jmp_2`: Short code fragment that pauses for one no-operation step, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to the address in a6.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `follow_chain_until_null_terminator`: Loops reading a byte from a table indexed by the value at (a1) scaled by 4 plus the stride at offset 652 of a2, storing it into (a1), and continues while that byte is nonzero; once zero is reached it writes the byte from 7(a1) into the final table position, loads offset 8(a1) into d1, and jumps via a6.
- `clear_structure_fields_and_fill_buffer`: Clears multiple longword fields at offsets 636, 640, 656, 644, 660, and 668 of the structure in a2, stores d1 and d2 into offsets 648 and 652, reads a byte from the buffer in a0 at index d1 shifted left by 2 into offset 664, then loops from counter 0 up to the value at offset 8 of the record in a1, zeroing bytes in the buffer in a0 at positions computed from the base in a2 offset 652.
- `call_handler_three_times_with_flags`: Calls a subroutine through a5 three times in sequence: first with d0 set to 20 and a4 adjusted by minus 456, then with d0 set to 32, d1 cleared, and a4 adjusted by minus 248, then with d0 set to 20, d2 cleared, and a4 adjusted by minus 120; finally it loads the long at offset 668 of a2 into d1, complements it with not, and jumps via a6.
- `copy_bytes_between_indexed_buffers`: Reads a byte from the buffer in a0 at an index derived from d1, stores it at offset 8 of the structure in a1, reads another byte at an index from d2 and stores it at offsets 12 and 16, then loops copying bytes from one indexed position to another within the a0 buffer while the counter at offset 20 is less than or equal to the value at offset 16.
- `frag_move_add_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `copy_byte_and_query_loop`: Copies a byte from a table indexed by d1 into a position indexed by d2, then reads another byte and stores it at offset 8 of the structure in a1.
- `dispatch_commands_via_jump_table`: Library code that uses an indirect jump through a6 as a dispatcher; one path calls a routine through a5 with command 16 and object from offset 116 of a2, another path reads a byte from the buffer in a0 at an index from the structure in a1 and compares it against constants 35, 37, 39, 40, 41, 63, and 124 in a loop that increments an offset stored at offset 8 of the structure.
- `copy_command_entry_fields`: Copies fields from an entry selected by d3 into a structure in a1, reads a byte and compares it to 58, then calls the handler via a5 multiple times with different parameters.
- `process_multi_state_command_handler`: Library code that tests several flags at offsets 252, 256, 248, and 244 of the structure in a1 to select a processing path; each path makes multiple calls through a5 with various command codes such as 40, 280, 284, and 288, reads or writes bytes into the buffer in a0 at indices derived from fields of the structure, and stores results back into offsets like 16, 244, 252, 268, and 272 of the structure.

### Ask

- `find_max_and_prepare_buffer_5`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `move_and_branch`: Moves the contents of register d1 into register d0 and then branches to a nearby instruction.
- `initialize_table_pointers_and_query`: Sets bit fields in d6 to 29188, adds a value in d1 to the address in a1 and stores the result as a word-divided-by-4 at offset 0 of that structure, then does the same with constant 332 into offset 328.
- `check_table_entry_and_call_callbacks_2`: Loads a longword from offset 328 of the structure in a1, shifts it left by 2 to form an index, and tests the longword at that scaled index in the table pointed to by a0.
- `check_table_entry_and_call_callbacks`: Loads a longword from offset 328 of the structure in a1, shifts it left by 2 to form an index, and tests the longword at that index in the table pointed to by a0.

### Edit

- `find_max_and_prepare_buffer_6`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame, and copies a block of sixteen words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `move_and_branch_2`: Moves a longword from d1 to d0 and branches to a relative offset.
- `classify_character_and_call_handler`: Tests a bit then compares the longword at offset 1036 of the structure in a2 against constants 32, 10, 59, 42, and 46.
- `frag_move_moveq_movea_jsr_jmp_3`: Short code fragment that copies the memory at an offset from a2 to d3, then copies the memory at an offset from a2 to d2, then loads 1 into d1, then loads 12 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `classify_whitespace_and_call_handler`: Compares the longword at offset 1036 of the structure in a2 against constants 32, 10, and 59.
- `frag_move_moveq_movea_jsr_jmp_4`: Short code fragment that copies the memory at an offset from a2 to d3, then copies the memory at an offset from a2 to d2, then loads 1 into d1, then loads 12 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `read_input_characters_into_buffer`: Clears a longword counter at offset 1032 of the structure in a2, reads a value from offset 936 via two calls through a5 with command 12, stores the result at the address in a1, then compares it against constants 10, 13, 12, and -1.
- `increment_counter_and_store_byte`: Increments a longword counter at offset 408 of the structure in a2 and compares it against the limit at offset 3b8.
- `dispatch_editor_subcommands`: A large dispatch routine that uses an indirect jump table to handle multiple editor sub-operations.
- `frag_btst_move_bra`: Short code fragment that tests bit d1 of the memory just below a2 (moving a2 down), then copies the memory at an offset from a2 to the memory at an offset from a1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `follow_linked_list_to_end_2`: Traverses a linked list by reading the next-pointer at offset 4 of each node in a1, writing the current node's value into a table slot at offset 8 plus the scaled index in a0.
- `follow_linked_list_to_end`: Loops by reading the next-pointer at offset 4 of the structure in a1, writing -1 (sentinel) into the table slot at offset 8 plus the scaled index from that pointer in a0's table, then loading the new next-pointer from offset 4 of the same table slot.
- `initialize_edit_context_state_2`: Stores 10 into global offset 1044, copies the value at (a1) into offset 1020, clears offset 988, and calls a handler via a5 with command 20 using the table at offset 764 of a2.
- `initialize_edit_context_state`: Stores 10 into global offset 1044, copies the value at (a1) into offset 1020, clears offset 988, calls a handler via a5 with command 20 using tables from offsets 760 and 756 in a2, stores the second argument into offset 968.
- `insert_node_into_linked_list_2`: Clears offset 0 of the structure in a1, stores the global at offset 1020 into offset 4 and the global at offset 976 into offset 8, then sets offset 1008 to -1.
- `insert_node_into_linked_list`: Stores the second argument of a1 into global offset 1020, calls a handler via a5 with command 24 using the table at offset 808 in a2, then stores the third argument into offset 976.
- `allocate_node_and_query_field`: Computes an index by adding 4 to the node pointer in a1, shifting right by 2, and stores it back at offset 0 of that node.
- `query_editor_field_by_command`: Sets d0 to 160, loads a handler pointer from offset 656 of the structure in a2 into a4, and calls through a5.
- `remove_node_from_doubly_linked_list`: Removes a node (pointed to by a1) from a doubly linked list of four-byte entries indexed in a table at offset 960 of the structure in a2, updating the head pointer at offset 960, the tail pointer at offset 968, and the current-pointer at offset 964 as needed.
- `load_fields_from_source_structure`: Tests the long at offset 132 of a1; if nonzero it calls a handler via a5 with command 160 using the table at offset 252 in a2.
- `read_input_words_into_buffer`: Adds 4 to a value at offset 968 of the structure in a2 and stores the sum at offset 1016, then clears a counter at offset 1020.
- `load_edit_state_and_dispatch`: Loads a long from offset 1020 of the global structure into d1, loads a handler pointer from offset 788 into a4 with command 12 in d0, and calls through a5.
- `scan_backward_for_non_space`: Decrements the counter at global offset 1020 by 1, then checks if it is still greater than or equal to the value at offset 976.
- `insert_node_into_linked_list_3`: Reads the current index from global offset 964, stores it and index-plus-4 into a node pointed to by a1, then calls two handlers via a5 with command 20.
- `remove_node_from_linked_list`: Reads the value at offset 12 of the table slot indexed by (a1) in a0; if it is not -1, calls a handler via a5 with command 20 using the table at offset 224 in a2, then calls another handler with command 20 using offset 248.
- `set_up_word_edit_parameters`: Computes offset 1016 as the value at global offset 968 plus 4, loads from the table slot indexed by offset 968 in a0: offset 16 into global 1020, offset 12 into global 1044, and offset 8 into global 972.
- `clear_counter_and_initialize_edit`: Clears the long at global offset 976 to zero, then tests offsets 992 and 1008; if both are zero it calls two handlers via a5 with command 12 using pointers from offsets 776 and 796.
- `scan_backward_skip_spaces`: Decrements the counter at global offset 1020 by 1; if it is still positive, it indexes into a0's table at position (offset 1016 + offset 1020) scaled by 4 and compares against 32 (space); if equal it loops back.
- `remove_node_from_tree`: Removes a node from a doubly-linked tree structure by conditionally displaying messages, performing pointer swaps between sibling and parent fields at offsets 960, 964, 968, and 972 of the state table, updating child counts via offset 916, and iterating over a list starting at offset 1076 to reassign indices.
- `set_node_parent_and_sibling_fields`: Compares the value at global offset 1044 against -1; if equal it sets d1 to -1, otherwise d1 stays 0, and stores the result into offset 988.
- `delete_node_from_doubly_linked_list`: Reads the parent pointer at offset 0 of the table slot indexed by global offset 968 and updates 968 to it, then calls a handler via a5 with command 12 using the table at offset 756.
- `check_and_advance_edit_index`: Tests the word at offset 4 in a table entry indexed by a global variable at offset 968 of the structure in a2; if nonzero, branches away.
- `compare_global_and_branch`: Compares a long at offset 988 of the structure in a2 against d1 and branches if equal, then tests a long at offset 996 of the same structure and branches if nonzero.
- `traverse_list_and_update_global_index`: Reads a value from offset 8 of the node at a1 using the index at offset 4 scaled by 4, then compares it against -1.
- `unlink_node_from_doubly_linked_list`: Reads the previous pointer at offset 0 of the node in a1 and compares it with the sentinel value at offset 8; if the previous pointer is greater than the sentinel, it branches away.
- `validate_and_process_edit_entry`: Checks that a global counter at offset 972 is positive and that the value pointed to by a1 does not exceed it; if valid, copies d1 to d2, sets d1 to 6 and d0 to 16, loads an address from offset 784 of a2 into a4, and calls through a5.
- `frag_moveq_movea_jsr_move_cmp_bne_jmp`: Short code fragment that loads 16 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies the memory at a1 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then jumps to the address in a6.
- `copy_screen_data_via_index`: Sets d3 to -1, compares it against the value at offset 972 of a2, and branches if not equal.
- `frag_move_moveq_movea_jsr_tst_beq_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 20 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a2, then branches if the last result was zero, then loads 42 into d1, then jumps to another point in the code.
- `initialize_node_and_fill_loop`: Calls two handlers via a5 with command 20 using pointers from offsets 224 and 272.
- `initialize_edit_fields_to_sentinel`: Calls the routine at a5 twice with d0 set to 20 and d1 set to 62 then to the value at offset 4 of a1, both times using the address at offset 224 of a2 as a4.

### Avail

- `parse_command_string_6`: Parses a command string or argument, handling quoted strings and replacing certain characters like 'n' or 'e' with newline or escape characters, then stores the parsed tokens into a structure.
- `process_message_reply_3`: Updates a pointer in a structure, checks a flag, and calls a function pointer from a global variable or a structure, potentially calling two other functions if certain flags or values are present.
- `sum_memory_region_sizes`: Iterates through a linked list of memory regions and sums the size of any region whose attribute flags match a provided mask.
- `print_memory_availability_table`: Checks a command string or argument to determine if the output should be filtered by chip, fast, or total memory types, then calculates and prints the available, in-use, and maximum block sizes for the selected memory type or a combination of types.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `invoke_with_stack_pointer`: Calls another routine passing two parameters and a pointer to a location on the stack, then returns.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer_4`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### Type

- `find_max_and_prepare_buffer_7`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame for a call, and copies a block of words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `copy_register_to_destination`: Copies the contents of register d1 to register d0 and branches to another routine.
- `initialize_type_display_fields_2_2`: Initializes display fields for a type entry by calling a dispatch routine through a5 with operation code 232, storing results into offsets 600, 604, and 608 of the structure in a2.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra_4`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_5`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_type_table_byte_offset`: Computes an index by adding the long at offset 224 of the structure in a1 (shifted left by two) to the long at offset 224, then reads a byte from a table in a0 at that computed offset into d2.
- `read_type_byte_and_dispatch`: Computes an index by reading a long from offset 220 of the structure in a1, shifting it left by two, and adding the long at offset 224, then reads a byte from the table in a0 at that index into d2.
- `initialize_type_display_fields_2`: Increments the byte counter at offset 224 of a1, then compares it against a byte read from a table in a0 indexed by offset 220.
- `initialize_type_display_fields`: Stores 1 into offset 616 of a2, calls through a5 with d0 of 232 using offsets from a2 (216, 220), stores the result at offset 208 of a1, and conditionally calls a5 two more times.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp_2`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### AddBuffers

- `find_max_and_prepare_buffer_46`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_register_to_destination_2`: Copies a 32-bit value from register d1 to register d0 and then branches to another routine.

### SetPatch

- `patch_library_string_resources`: Parses a linked list of resource nodes to find string-based library entries, modifies string content by replacing certain characters, and updates a task-related pointer or structure with the new string or a pointer to the next node.
- `invoke_indirect_pointers`: Invokes two function pointers stored at offsets -436 and -438 (relative to a6) within a structure, then returns.
- `call_indirect_pointers`: Invokes two function pointers stored at offsets within a structure pointed to by a register.
- `update_task_status`: Retrieves a task pointer, modifies a value at an offset within that task's structure using a specific constant, and calls an indirect routine.
- `self_calling_guard`: Calls itself, and if a certain global variable is non-zero, calls another routine with an input parameter, passes that result to another routine, and then calls another routine unconditionally.
- `manage_resource_nodes`: Iterates through a linked list of nodes to find specific entries based on string matching and bitwise conditions, performing conditional memory operations and updating global pointers based on the properties of the retrieved nodes.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_390`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_132_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_138_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_420`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `allocate_and_patch_memory`: Checks fields of a global structure and, if conditions are met, obtains a memory block and a code pointer via library calls, copies a small code stub from another routine into the target, updates a pointer in theglobal structure, computes a checksum over a short array in the structure and stores its complement, then returns.
- `calculate_checksum_and_jump`: Iterates through a list of shorts, sums them, stores the bitwise NOT of the sum in a stack-relative location, and then jumps to a function pointer if a certain value is found in a global variable.
- `disable_interrupts_and_patch`: Checks a global variable and calls another routine through a table, and if the return value is non-zero and a size field is small, it updates a global variable, increments a byte at an offset in a global, calls another routine twice via a table, and finally disables interrupts by writing to a hardware register.
- `check_flag_and_copy_word`: Calls another routine and tests its return value.
- `compare_and_jump_to_address`: Loads a value into d1, loads a pointer into a0, compares a value at an offset of that pointer to d1, and if not equal, loads a new pointer into a0 and jumps to it; otherwise it returns or branches.
- `compare_and_exit`: Sets d0 to negative one, compares it to d1, and returns if they are equal; otherwise it returns.
- `set_interrupt_enable_and_jump`: Sets a global variable to a specific constant, modifies the INTENA register to enable interrupts, and calls an indirect routine via a loaded address.
- `load_and_jump_to_address`: Loads an address from a global variable, adds a constant offset to it, and jumps to that address.
- `initialize_patch_function_table`: Writes a computed offset to a global variable and fills a 16-entry table with successive addresses of a routine, incrementing the pointer each iteration.
- `branch_to_address`: Performs a branch to a fixed address.
- `execute_repeated_calls`: Calls another routine or a sequence of routines repeatedly and returns a value.
- `return_input_value`: Pushes d0 onto the stack, pushes a constant onto the stack, restores d0 from the stack, modifies a value at an offset from a pointer, and returns a value from the stack.
- `check_resource_limit`: Compares a word at an offset of 20 from a pointer in a6 against a constant, and if it is less than or equal to that constant, it calls another routine via a pointer, otherwise it returns.
- `copy_and_verify_list`: Calls a routine to fetch a value, and if it is non-zero, copies a word from a source structure to a destination structure, then loops through a list of pointers, copying words and calling another routine, and finally calls another routine if a counter reaches zero.
- `modify_register_and_call_indirect`: Decrements d2, and if not negative, decrements a3, loads a pointer from a3, loads a longword from a pointer, calls an indirect routine, and branches back to the start.
- `calculate_and_set_bit`: Loads a word from an offset of a register, shifts it left by 3, adds 16, moves a register, calls an indirect routine, and sets bit 31 of a register.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `copy_register_to_stack_and_return`: Copies the contents of a register to a location on the stack, masks the lower bits of the stack pointer, and returns from a sub-routine.
- `find_node_by_string`: Iterates through a linked list and returns a pointer to a node if a string stored within the node matches a provided input string.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `reset_global_variable`: Sets a global variable to zero and returns its previous value.
- `call_patch_hook_with_stack_scratch`: Saves registers, builds a scratch stack pointer below the current stack, loads a function pointer from the patch base plus offset and calls it with d0 set to twelve, then returns d1.
- `execute_conditional_handler`: Checks a value at an offset in a structure, and if it is non-zero, calls a routine and then calls another routine passing that value as an argument.
- `tiny_clr_movea_rts`: Small routine of 3 instructions that clears d0, then copies (a7)+ to a2, then returns.
- `scan_for_marker`: Iterates through an array of words starting from an input pointer.
- `compute_word_offset_2`: Reads a 16-bit value from two bytes after an input pointer, sign-extends it, multiplies it by two, adds two, and returns the sum added to the pointer.
- `compute_word_offset`: Reads a 16-bit value from two bytes after an input pointer, sign-extends it, multiplies it by two, adds two, and returns the sum added to the input pointer.
- `patch_global_pointers`: Sequentially calls a helper routine to compute offsets and stores the returned pointers into a series of global variables.
- `traverse_and_call_list`: Xors a value from a structure with a value from a pointer, and if a bit is set, traverses a linked list, calling an indirect routine if certain bits are set in a list member's data.
- `restores_registers_and_returns`: Copies the contents of a register to another, restores any registers modified during the routine from the stack, loads a new return address from a nearby memory location, and returns.
- `return_from_subroutine`: If certain registers contain certain values, it pushes a value onto the stack and returns; otherwise it returns immediately.
- `compute_and_store_byte_logic`: Calls a function pointer from a global structure and combines its result with register values using bitwise logic.
- `call_dispatch_2`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_reschedule_2`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_other_routine_with_stack_2`: The routine calls another routine, passing the two incoming parameters and a pointer to a local stack slot, then returns.
- `call_global_and_checksum_buffer_5`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_and_increment_pointer_3`: Stores a byte from register d0 into the memory location pointed to by a3, then increments the pointer in a3 by one and returns.

### Path

- `find_max_and_prepare_buffer_8`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame, and copies or copies-from a source buffer to a destination buffer before installing a function pointer and returning success or failure.
- `copy_and_branch_2`: Copies a long-word from one register to another and then branches to a fixed offset.

### Break

- `find_max_and_prepare_buffer_9`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `copy_register_to_register`: Copies the contents of one 32-bit register to another and branches to another routine.
- `initialize_break_object_properties`: Stores a shifted index into the structure in a1, clears offset 92, calls through a5 with d0 of 112 using offset 156 of a2, then stores a value from a table indexed by that entry into offset 100 of a1.
- `frag_move_add_lsl_moveq_movea_jsr_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a1 to d2, then copies an indexed entry from a0 to d1, then loads 116 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### Relabel

- `find_max_and_prepare_buffer_11`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `copy_and_branch_3`: Copies a longward from one register to another and then branches to a fixed offset.

### FF

- `parse_command_line_arguments_4`: Parses a command line string to check for switches, updates a global pointer, and calls routines via a table or pointer offset if certain conditions or string delimiters like spaces, tabs, or semicolons are met; otherwise, it calls routines using pointers retrieved from a global structure and returns.
- `call_indirect_handler`: Calls a routine using a pointer retrieved from a global variable plus an offset, and then returns.
- `execute_branch_sequence`: Executes a sequence of routines while writing certain values to a structure located via a pointer.
- `branch_and_copy_pointer`: If a zero flag is set, it copies a long-word from d0 to a1 and jumps to a location relative to a6.
- `load_pointer_from_stack`: Loads a long-word from a location relative to the stack pointer into a register.
- `process_string_and_call_handlers`: Iterates through a string until a null terminator is found, then checks a global variable to decide whether to call a routine using a pointer from a structure, or to perform a series of calls to a handler routine with a specific constant being written to a structure, and finally returns a value from a structure.
- `prepare_table_swapping`: Loads two pointers from the stack, calls a routine to swap table elements, and then increments both pointers by two and sets d1 to nine.
- `swap_table_elements`: Swaps word-sized values between two memory-resident tables or arrays using a counter-controlled loop.
- `update_structure_contents`: Calls a routine, and if it returns zero, calls two other routines, then writes a constant to a structure, sets a byte at offset 8 to 4, sets a byte at offset 14 to 2, and loops to copy 6 bytes from a source location to a destination structure, then calls another routine.
- `cleanup_font_resources`: Performs conditional calls to other routines based on bitmasks in a structure and checks if certain pointers or values are null or non-zero before executing further routines or cleaning up resources.
- `update_char_map`: Writes a value to a memory location, calls another routine, and if it returns zero, updates a byte at an offset in a structure with a constant, and then calls another routine to check if a certain value is certain, potentially updating another byte, and then calls another routine and returns.
- `process_recursive_pointer`: If the value at offset 2 of the passed pointer is non-zero, it calls itself recursively with the pointer and that value, then calls itself again with the value, and finally clears the value at offset 2 of the pointer to zero.
- `compare_font_dimensions`: Calls a routine, and if a certain pointer is not null, copies a pointer, calls another routine, and if it returns zero, calls another routine twice and then calls another routine, otherwise it checks certain properties of a structure and, if they match, updates a character map and calls another routine.
- `execute_multiple_function_pointers`: Calls a routine and then executes a series of function pointers or library functions using offsets from the returned pointer.
- `update_structure_member_and_loop`: Copies a value from a structure member to a remote memory location, clears that member if it is non-zero, and then enters a loop that executes further routines until a returned value or a checked value becomes zero.
- `traverse_linked_list_recursively`: Recursively traverses a linked list while copying a value from a structure member to a global variable and clearing that member if it is non-zero.
- `update_function_table_state`: Updates a structure member with a value from a remote memory location and executes certain function pointers based on a bitmask check.
- `execute_two_routines`: Pushes a parameter from the stack, calls a routine, clears the stack, calls that same routine with a zero parameter, and returns.
- `initialize_jump_table_and_buffer`: Initializes a jump table or function pointer array with a specific pattern and copies a sequence of instructions from a routine into a target buffer.
- `call_library_vector_420_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `update_memory_buffer`: Copies a block of data from a source pointer, whose length is determined by a value in a global variable, to a destination buffer.
- `execute_recursive_function_calls`: Checks if a global variable is non-zero, clears it, and then recursively calls itself or a function pointer from a structure, finally calling a function pointer from a global variable.
- `tiny_movea_rts`: Small routine of 2 instructions that copies (a7)+ to a2, then returns.
- `jump_to_absolute_address`: Performs an indirect jump to an absolute address.
- `populate_dispatch_table_from_library`: Calls an Amiga OS library function via a negative offset from the base in a6 to obtain a dispatch table, then loops over a count derived from a word at offset 38 of the structure pointed to by a1 (minus 599 decimal), copying sixteen function pointers per entry into consecutive 120-byte slots.
- `tiny_moveq_move`: Small routine of 2 instructions that loads 0 into d1, then copies (a0)+ to d1.
- `copy_scaled_index_to_stack`: Shifts the lower word of d1 left by 3, calculates an address, and copies a byte from that address to the stack pointer offset.
- `populate_table_from_indexed_source`: Loops through a buffer, using a value from the buffer to calculate an offset into a table, and copies a function pointer from that table to a destination buffer, then updates a global variable and calls a function pointer.
- `call_library_vector_354_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `jump_to_indirect_function`: Saves registers, loads a pointer from a global variable, and jumps to a function pointer at an offset from that pointer.
- `call_library_vector_390_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `jump_to_indirect_function_2`: Loads a pointer from a global variable and jumps to a function pointer at an offset from that pointer.
- `execute_with_arguments`: Loads a pointer from a stack-based argument, loads another argument from the stack, loads a pointer from a global variable, and jumps to a function pointer at an offset from that pointer.
- `call_library_vector_138_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_78_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_72_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_96_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_30_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.

### Join

- `find_max_and_prepare_buffer_12`: Walks a linked list to find the maximum value in a field, then writes a header and a sequence of incrementing words into a buffer, sets up a stack frame, and copies or writes data blocks between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `move_and_branch_3`: Copies d1 to d0 and branches forward.
- `initialize_join_object_fields_2`: Stores the object index passed in d1 into the structure pointed to by a1, then clears fields at offsets 332, 336, and 340.
- `frag_tst_ble_move_movea_jsr_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the comparison was less or equal, then copies the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d1, then copies 772 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_movea_jsr_moveq_add_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 364 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `initialize_join_object_fields`: Calls through a5 seven times with d0 set to 356 each time, using various offsets from a2 (256, 8, 372, 256, 248, 292, 8) as the source address in a4.

### EndSkip

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### SetDate

- `find_max_and_prepare_buffer_13`: Walks a linked list to find the maximum value in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `transfer_register_to_register`: Copies the longword from register d1 to register d0 and then jumps to another routine.

### Lock

- `find_max_and_prepare_buffer_47`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_to_d0`: Copies the longword value from register d1 to register d0 and then jumps to another routine.
- `load_and_parse_dialogue_entry`: Loads dialogue data via a type-116 resource fetch, parses the entry by looking up a character index into a table of four-byte records, and stores parsed values (including a clamped byte count) into fields at offsets 104 through 120 of the structure in a1.
- `initialize_object_fields_4`: Initializes fields at offsets 104, 108, and 112 of the structure in a1 to constants 4, 4, and 1 respectively, then loops while the counter at offset 112 is less than or equal to the value at offset 108.
- `initialize_object_fields_2`: Reads a type index from the object in a1, looks up linked table entries via a0, and checks for a terminator byte value of 58.

### Resident

- `find_max_and_prepare_buffer_14`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame, copies a block of words from a temporary area to a global buffer, installs a function pointer, and copies another block of words from the global buffer back to the temporary area before returning success or failure.
- `copy_d1_to_d0_2`: Copies a 32-bit value from d1 to d0 and then branches to another routine.
- `allocate_and_validate_resident_entry`: Masks d5 with 29704, computes a word-aligned pointer from a1 plus an offset in d2 and stores it at offset 4 of the object.
- `frag_moveq_jmp`: Short code fragment that loads 0 into d1, then jumps to the address in a6.

### Info

- `find_max_and_prepare_buffer_15`: Walks a linked list of entries to find the maximum value stored in a field and, if a condition is met, writes a header and fills a buffer with sequential words.
- `transfer_register_and_branch_3`: Copies the contents of a data register to another data register and then branches to another routine.
- `clear_flag_and_lookup_room_object`: Clears bit 0 of a global byte at offset 29704, computes an index from a pointer difference shifted right by 2 and stores it at offset 4 of the structure in a1, then calls two resource-lookup routines (functions 52 and 56) storing results at offsets 40 and 44.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `dispatch_on_type_code`: Reads the longword at offset 48 of the structure in a1, shifts it left by 2 to form an index, and stores the corresponding entry from a table in a0 into offset 52 of that structure.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to the address in a6.
- `load_hunk_segment_from_resource`: Loads a hunk segment from a resource file by calling a dispatch function with operation code 88 multiple times to read header fields, data pointers, and checksums.
- `compute_info_object_dimensions_2`: Compares the value at offset 64 of the object in a1 against 1000; if greater, computes a scaled pointer from a table at offset 812 of a4 and stores it at offset 88, then calls two routines via a5 to compute derived dimensions stored at offsets 92 and 96.
- `compute_info_object_dimensions`: Compares the value at offset 64 of the object in a1 against 1000.
- `load_geometry_and_dispatch_type`: Calls another routine via a5 with parameters derived from offset 832 of the structure in a4, then loads two longwords from a table in a0 (indexed by the value at offset 4 of the structure in a1 shifted left by 2) into offsets 48 and 52 of that structure.
- `compute_object_geometry_fields`: Computes a difference between values at offsets 52 and 44 of the structure in a1 and stores it at offset 96, then stores a shifted address from offset 864 of the global base in a4 into offset 88.
- `frag_moveq_cmp_bne_lea_move_lsr_bra`: Short code fragment that loads 80 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was not zero, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `store_shifted_pointer_pair`: Loads a pointer from offset 948 of the global base in a4, shifts it right by 2 bits, and stores the result at offset 92 of the object in a1.
- `query_info_table_entry`: Reads a type index from offset 60 of the object in a1, looks up two linked entries in the table at a0, copies one into d3 and another into d2, then calls through a5 with operation code 88 using offsets 88 and 92 of the object as arguments before branching onward.
- `frag_lea_move_lsr_moveq_movea_jsr_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then loads 88 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_lea_move_lsr_moveq_movea_jsr_bra_2`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then loads 88 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_lea_move_lsr_moveq_movea_jsr_bra_3`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then loads 88 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_lea_move_lsr_moveq_movea_jsr_bra_4`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then loads 88 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `branch_on_fourcc_type_code`: Reads the longword at offset 56 of the structure in a1 and compares it against four distinct values: -1 (all bits set), the ASCII string 'BAD\0', the ASCII string 'DOS\0', and the ASCII string 'KICK'. Depending on which value matches, it branches to one of four different code paths; if none match it falls through to a default branch.
- `frag_moveq_movea_jsr_jmp`: Short code fragment that loads 88 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### FileNote

- `find_max_and_prepare_buffer_16`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame, and copies a fixed number of words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `copy_register_to_d0_2`: Copies the longword value from register d1 to register d0 and branches to another routine.
- `initialize_file_note_entry`: Sets bits in the word at (a1) to 29188, computes a word-aligned self-pointer stored at offset 0, and initializes offset 132 to 20.

### Assign

- `find_max_and_prepare_buffer_17`: Walks a linked list to find the maximum value in a field, then writes a header and a sequence of increasing words into a buffer, sets up a stack frame, and copies a block of 16 words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `copy_register_to_d0_3`: Copies the longword value from d1 to d0 and branches to another routine.
- `initialize_object_fields_5_2`: Initializes fields of an object structure pointed to by a1 by reading type data from a table indexed via a0, calling a dispatch routine through a5 multiple times.
- `initialize_object_fields_5`: Initializes fields of an object structure in a1 by reading type data from a table indexed via a0, calling a dispatch routine through a5 with commands 504 and 508 to resolve linked references.
- `process_node_entry_and_dispatch`: Looks up an entry in a table indexed by a field at offset 492 of the structure in a1, stores the result at offset 496, then calls a dispatch routine via a5 with command 512.
- `reassign_device_links_and_allocate_2`: Swaps linked-list pointers between two objects indexed by values at offsets 472 and 492 of the structure in a1 within the table at a0, setting a link field.
- `reassign_device_links_and_allocate`: Swaps linked-list pointers between two objects indexed by values at offsets 472 and 492 of a1 within the table at a0, setting a link field to 1 and clearing offset 472.

### ChangeTaskPri

- `find_max_and_prepare_buffer_48`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_register_to_destination_3`: Copies the longword from register d1 to register d0 and branches to another routine.
- `initialize_task_priority_entry`: Initializes a task priority entry structure pointed to by a1, setting fields at offsets 88, 92, 96, 100, 104, 108, 140, and 144 from values retrieved via repeated calls through a5 using operation codes 92, 112, 120, and 124.
- `set_task_priority_string`: Loads the address at offset 364 of a4 into d1, shifts right by 2, then calls through a5 with operation code 124 using the structure at offset 292 of a2.

### EndCLI

- `find_max_and_prepare_buffer_18`: Walks a linked list of entries to find the maximum value in a field, then if a condition is met, writes a header and a sequence of incrementing words into a buffer, sets up a stack frame, and copies or writes data between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `transfer_register_to_destination`: Copies the longword from register d1 to register d0 and then branches to another routine.
- `end_cli_and_release_resources`: Sets bits in the word at (a2) to 29188, computes a self-pointer stored at offset 0 of the object in a1.

### Rename

- `find_max_and_prepare_buffer_19`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header, fills a buffer with a sequence of increasing words, sets up a stack frame, and copies or copies back a block of sixteen words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `transfer_register_and_branch_4`: Copies the contents of a 32-bit register into another 32-bit register and then branches to another routine.
- `rename_file_entry`: Computes a word-aligned self-pointer stored at offset 0 of the object in a1.

### Dir

- `find_max_and_prepare_buffer_20`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `transfer_register_to_data_register`: Copies the contents of a data register to another data register and branches to another routine.
- `initialize_npc_room_entry_2`: Initializes an NPC room entry structure by zeroing fields at offsets 320 through 340, storing a directory reference from a table indexed by a counter into offset 340, and copying a value from offset 612 of the parent structure into offset 348.
- `check_and_allocate_room_buffer`: Tests a long word at offset 332 of the structure in a1; if it is zero, branches away.
- `frag_tst_beq_clr_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then jumps to another point in the code.
- `load_room_directory_entry`: Loads a room directory entry by calling a file-read routine with size 368 into offset 320 of the structure in a1, then reads sub-records at offsets -4004, -3508 (with a secondary index from offset 88), and -3904 relative to a base pointer loaded from offset 432 of the structure in a2.
- `process_npc_dialogue_state`: Processes NPC dialogue state by checking whether offset 324 of the structure in a1 is zero; if nonzero, loads a room entry from a table indexed by the structure's first field into offset 356, calls a function via a vector at offset 40 of a2 with function code 372 to query and decrement a byte counter, then calls initialize_npc_room_entry when that function returns zero.
- `initialize_npc_room_entry`: Checks if a value at offset 120 of a table indexed by a field at offset 88 equals 2, and if so initializes multiple fields in the structure pointed to by a1 (including offsets 356, 360, 340, 328, 363) by calling a dispatch routine with various command codes (368, 376, 392, 384) and data values derived from the table and structure fields.
- `validate_and_query_directory_entry`: Checks three guard fields at offsets 620 and 600 of the structure in a2 and offset 344 of the structure in a1, returning early if any condition fails.
- `frag_moveq_add_move_lea_lsr_movea_jsr_b`: Short code fragment that loads 2 into d1, then adds the memory at an offset from a1 to d1, then copies d1 to d2, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies 368 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `query_directory_entry_count`: Calls through a5 with operation code 368 using the structure at offset 272 of a2.

### NewCLI

- `find_max_and_prepare_buffer_21`: Walks a linked list of entries to find the maximum value stored in a field and, if a condition is met, writes a header and fills a buffer with sequential words, then copies a block of data from a source to a destination and installs a function pointer before returning success or failure.
- `transfer_register_to_destination_2`: Copies a 32-bit value from one data register to another and branches to another routine.
- `initialize_object_fields_7`: Initializes multiple fields of an object structure pointed to by a1 by calling a dispatch routine with various command codes and table pointers from the global data in a2, storing results at offsets 260 through 300.
- `initialize_object_fields_6`: Copies an exit identifier from one indexed table into another using a scaled index from the object structure, increments a counter at offset 4 of the source table entry if it is non-negative, then makes two command-305 calls to query room properties via offsets in a2 and dispatches through a function pointer in a5.
- `initialize_join_object_fields_3`: Checks whether the pointer at the start of the resource table indexed by the object index in a1 is null, storing a page count derived from a4 plus 1000 if so, then calls through a5 with size 308 and offset -132.
- `frag_moveq_add_bra_7`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `allocate_resource_blocks`: Tests a flag at offset 276 of the structure in a1; if nonzero it branches away, otherwise it makes three resource allocation calls with type 308, passing a size from offset 268 and a computed value derived from an address plus 1024 shifted right by 2, then branches to a later code block.
- `allocate_resource_and_check_result`: Clamps a global counter at offset 264 of the structure in a1 to a minimum of 800, copies a value from offset 284 to offset 324, then calls a dispatch routine through a5 with type 307 to allocate a resource using addresses derived from offsets 1044 and 1052 of a structure pointed to by a2.
- `store_resource_handle_and_update_table`: Stores a resource handle from offset 260 of the structure in a1 into a table at a0 indexed by the sum of values at offsets 280 and 276 shifted left by two, then makes multiple dispatch calls through a5 to register the resource with various type codes and store results at offsets 328, 336, and 344.

### NewShell

- `find_max_and_prepare_buffer_22`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_long_word_and_branch`: Copies a long-word from d1 to d0 and then branches to a relative offset.
- `initialize_fragment_entry`: Initializes fields at offsets 208 through 304 of the structure pointed to by a1 using values retrieved via repeated indirect calls, then loops copying entries from one indexed table region into another based on a count stored in the structure.
- `link_shell_object_to_table`: If the field at offset 288 of the structure in a1 is nonzero, copies a long from a table indexed by that value into another table indexed by the field at offset 268, then increments a reference count at the source index if it is not already greater than one.
- `allocate_shell_object_resources_3`: If the table entry indexed by the value at offset 0 of the structure in a1 is zero, stores an encoded pointer derived from a4 into that slot.
- `frag_moveq_add_bra_8`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `allocate_shell_object_resources`: If the field at offset 276 of the structure in a1 is zero, allocates three resources via a dispatch call using type 312: a block of -138 bytes from one table pointer, a block whose size is read from offset 268 of the structure from another table pointer, and a block sized by the address at offset 1004 of a third table pointer shifted right by 2.
- `allocate_shell_object_resources_2`: Clamps the long at offset 264 of the structure in a1 to a minimum of 800, copies the value at offset 284 into offset 328, then makes several calls through a dispatch pointer in a5 with command 312 to allocate resources.
- `initialize_shell_object_fields`: Computes an indexed offset from two fields at offsets 280 and 276 of the structure in a1, stores the value at offset 260 into the table entry in a0 at that offset, then makes multiple calls through a5 to query or set various system resources.

### Quit

- `find_max_and_prepare_buffer_49`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_long_word_and_branch_2`: Moves a 32-bit value from d1 into d0 and performs a relative branch.
- `initialize_number_input_state`: Reads a byte from the buffer in a0 at index d2 into d3, stores it at offset 12 of the structure in a1, clears offsets 4 and 16, sets offset 8 to 1, then calls through a5 with command 32.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `parse_signed_integer_from_buffer`: Skips leading space characters in a byte buffer indexed through a base pointer in a1, detects an optional plus or minus sign (storing zero or negative-one at offset 16 of the structure), then validates that subsequent bytes are ASCII digits between 48 and 57 before entering a digit-accumulation loop.
- `parse_digit_string_to_number`: Calls a multiply-by-10 helper on the accumulator at offset 4 of the structure in a1, then reads successive bytes from the buffer in a0 using an index computed from offsets 0 and 8 of the structure.
- `frag_moveq_movea_jsr_tst_beq_move_neg_b`: Short code fragment that loads 20 into d2, then loads 255 into d1, then loads 32 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then negates d1, then jumps to another point in the code.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `initialize_dialog_window_fields`: Stores a pointer derived from a1 plus 8 shifted right by 2 into offset 4 of the structure in a1, then calls through a5 with command 228 to query or set window properties.
- `read_selected_item_from_list`: Reads a long word from the table in a0 at an index computed by shifting offset 4 of the structure in a1 left by 2, then calls through a5 with command 228 to process it and stores the result at offset 216.

### Why

- `find_max_and_prepare_buffer_23`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `copy_long_word_and_branch_3`: Performs a long-word move from d1 to d0 followed by a relative branch.
- `set_bit_and_allocate_display_resource`: Sets bit 2 in a byte computed from an index scaled by two, stores the right-shifted value of d1 into the structure pointed to by a1, then calls through a5 with command 24 using a pointer derived from offset 180.
- `copy_default_string_to_buffer`: Loads the address at offset 156 of a4 into a3, shifts it right by 2, and calls through a5 with command 24 using the pointer from offset 180 of a2 as an argument.

### Echo

- `find_max_and_prepare_buffer_24`: Walks a linked list to find the maximum value in a field, then writes a header and a sequence of increasing words into a buffer, sets up a stack frame, and copies a fixed number of words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `copy_long_word_and_branch_4`: Writes the contents of d1 into d0 and then executes a relative branch.
- `initialize_object_echo_fields_2`: Looks up an object entry in a table indexed by a value from the structure in a1, then initializes echo-related fields at offsets 328, 332, and 340 of the matched entry using values returned through indirect calls via a5 with command 340.
- `initialize_object_echo_fields`: Looks up an object entry in a table indexed by a value from the structure in a1, then initializes echo-related fields at offsets 328, 332, 336, and 340 of that structure by calling dispatch routines with commands 340 and 344 to retrieve values.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `advance_echo_text_cursor`: Sets a character index at offset 328 of the structure in a1 to one, then checks validity flags and computes a clamped cursor position by comparing the sum of offsets 328 and 332 against the limit at offset 336.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `display_echo_text_characters`: Copies the value at offset 336 into offsets 332 and 340, then stores the value at offset 328 into offset 344 as a loop counter.
- `frag_move_lsl_tst_bne_moveq_movea_jsr_b`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 10 into d1, then copies 352 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `parse_echo_input_number`: Checks a global flag at offset 584 of a2; if nonzero, makes calls through a5 with commands 364 and 352.

### Lab

- `clear_d0_and_return`: Clears d0 to zero and then returns.

### DiskChange

- `find_max_and_prepare_buffer_26`: Walks a linked list of entries to find the maximum value stored in a field, then writes a header and fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_long_word_and_branch_6`: Updates d0 with the value from d1 and then branches to a relative offset.

### GetEnv

- `find_max_and_prepare_buffer_27`: Walks a linked list of entries to find the maximum value stored in a field, then writes a header and a sequence of incrementing words into a buffer.
- `copy_long_word_and_branch_7`: Transfers a long-word from d1 to d0 and then executes a relative branch.

### Skip

- `find_max_and_prepare_buffer_28`: Walks a linked list of entries to find the maximum value stored in a field, and if a condition is met, writes a header and fills a buffer with sequential words.
- `copy_long_word_and_branch_8`: Sets d0 to the value held in d1 and then performs a relative branch.

### DiskDoctor

- `find_max_and_prepare_buffer_29`: Walks a linked list of entries to find the maximum value stored in a field, then writes a header and fills a buffer with sequential words.
- `copy_long_word_and_branch_9`: Moves a long-word from d1 to d0 and then branches to a relative offset.
- `load_room_geometry_data`: Reads room descriptor entries from a table indexed by two levels of lookup, then allocates memory buffers via function pointers for geometry data including vertex coordinates, polygon counts, and sector information.
- `frag_move_lsl_moveq_cmp_bgt_bra`: Short code fragment that copies an address to d1, then copies d1 to the memory at an offset from a2, then copies the memory at an offset from a1 to d2, then shifts d2 left by 2, then loads 12 into d3, then compares d3 with an indexed entry from a0, then branches if the comparison was greater, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_moveq_move_jmp_3`: Short code fragment that loads 2 into d1, then copies d1 to the memory at an offset from a2, then jumps to the address in a6.

### Failat

- `find_max_and_prepare_buffer_50`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_3`: Copies a 32-bit value from d1 to d0 and then branches to a fixed offset.
- `initialize_parser_state_and_skip_spaces`: Stores a byte from the buffer in a0 at offset 12 of the structure in a1, clears offsets 4 and 16, sets offset 8 to 1, then calls through a5 with command 32 using the pointer at offset 40 of a2.
- `parse_signed_integer_from_buffer_2`: Advances a byte index stored at offset 8 of the structure in a1 past any space characters (value 32) in the buffer pointed to by a0, then checks for an optional plus or minus sign and stores zero or negative-one as a sign flag at offset 16.
- `accumulate_digit_characters_into_value`: Loops over a byte buffer in a0 using a scaled index from the structure in a1, subtracting 48 from each byte and adding it to an accumulator at offset 4 of that structure, then increments the element counter at offset 8.
- `validate_and_negate_offset`: Sets up registers d0, d1, and d2 with constants 32, -1, and 20, loads a pointer from offset 40 of a2 into a4, and calls through a5.
- `frag_move_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `compute_index_and_query_state`: Computes an index by adding 8 to the address in a1, shifting right by 2, and storing the result at offset 4 of a1.
- `check_table_entry_and_call`: Loads the long at offset 4 of a1, shifts it left by 2, and tests the byte in the table at a0 indexed by that value.
- `store_result_and_compare_values`: Loads the long at offset 4 of a1, shifts left by 2, reads the byte from the table at a0 at that index, and calls through a5 with command code 224.
- `frag_move_moveq_movea_jsr_jmp_5`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a2, then loads 0 into d2, then loads 255 into d1, then copies 228 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### SetEnv

- `find_max_and_prepare_buffer_51`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_and_branch_5`: Copies the contents of data register d1 to data register d0 and then branches to another routine.
- `initialize_object_environment_fields_2`: Stores d1 shifted right by 2 into the structure in a1, computes a pointer at offset 108 from a1 also shifted right by 2 and stores it at offsets 260 and 520 while clearing offset 524.
- `initialize_object_environment_fields`: Tests the byte in the table at a0 indexed by the long at offset 0 of a1; if zero it skips to the end.

### Sort

- `find_max_and_prepare_buffer_30`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `transfer_register_and_branch_7`: Moves the contents of register d1 into register d0 and then branches to another location within the caller routine.
- `compare_two_byte_table_entries`: Reads two bytes from a table in a0 at indices d3 and d2 (each scaled by 4), stores them into offsets 8 and 12 of the structure in a1, then compares them; if the first is greater than or equal to the second it branches forward, otherwise it falls through to a subsequent branch.
- `load_resource_segment_by_index`: Copies an index from offset 4 of the structure in a1 into offsets 16 and 20, reads a limit from offset 600 of the table in a2 into offset 24, then compares them.
- `frag_moveq_add_bra_9`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `compare_and_sort_adjacent_entries`: Compares the longs at offsets 8 and 12 of a1; if unequal it branches away.
- `frag_moveq_add_bra_10`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp_2`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `frag_move_cmp_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `frag_move_cmp_bne_moveq_bra_2`: Short code fragment that copies the memory at an offset from a1 to d1, then compares d1 with the memory at a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_moveq_jmp_3`: Short code fragment that loads 1 into d1, then jumps to the address in a6.
- `frag_nop_move_lsl_tst_bne_bra`: Short code fragment that pauses for one no-operation step, then copies d1 to d3, then shifts d3 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then copies d2 to an indexed entry from a0, then jumps to another point in the code.
- `frag_move_lsl_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a1 to d2, then copies an indexed entry from a0 to d1, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `compare_and_swap_sort_pair`: Adds constant 2 to d2 and d1 respectively, swaps them into d1 and d2, and calls through a5 with command code 20.
- `frag_moveq_add_move_lea_jsr_jmp`: Short code fragment that loads 0 into d1, then adds the memory at a1 to d1, then copies the memory at an offset from a1 to d2, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `query_and_copy_sort_data`: Tests d1; if zero it branches to the end.

### RemRAD

- `find_task_and_message`: Uses a global pointer to call a function, and if it returns non-zero, calls another function using a pointer from the returned value.

### Execute

- `prepare_buffer_from_linked_list_2`: Walks a linked list to find the maximum value in a field, then if a condition is met, writes a header and a sequence of incrementing words into a buffer, sets up a stack frame, and copies a block of sixteen words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `copy_register_to_register_2`: Copies the contents of d1 to d0 and branches to another routine.

### Copy

- `find_max_and_prepare_buffer_31`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame, copies sixteen words between a temporary area and a global buffer, and installs a function pointer before returning success or failure.
- `transfer_register_to_d0_2`: Copies the longword content of register d1 into register d0 and branches to another routine.
- `initialize_script_execution_state_2`: Computes a value from the structure in a1 by adding 16, shifting right by 2, and stores it at offset 12 of that structure and offset 680 of the table in a2, then clears several associated fields.
- `load_script_command_bytes`: Computes a script data pointer by adding a base offset from the structure in a2 to a field at offset 536 of the structure in a1, scaling by four, and stores it at offset 540.
- `dispatch_script_command_codes_2_3`: Dispatches script command codes by reading bytes from a table indexed through pointers, comparing against constants 35, 37, 40, 63 and 124 to select actions, and calls an indirect routine via a5 with argument 564 for certain commands.
- `increment_counter_and_dispatch_3`: Increments a 32-bit counter at offset 536 of the structure in a1, then compares it against a limit at offset 652 of the table in a2 and branches accordingly.
- `dispatch_script_command_byte_2`: Reads the command byte at offset 548 of the structure in a1 and compares it against values 35, 37, 40, and 124, branching to one of four handler subroutines based on which value matches.
- `increment_counter_and_tail_jump`: Increments a 32-bit counter at offset 536 of the structure in a1, then compares it against a bound loaded from offset 672 of the table in a2.
- `frag_tst_bne_moveq_jmp_4`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_dialogue_line_and_fetch_command`: Increments a line counter at offset 532 of the structure in a1, reads a command byte from a table indexed by that counter and stores it at offset 700 of the global state in a2, then saves and clears the pending-line fields at offsets 684 and 688.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `check_next_byte_match_2`: Computes an index by adding one to the value at offset 548 of the structure in a1, then adds the word at offset 0 of that structure shifted left by two, reads a byte from the table in a0 at that computed index and stores it at offset 552 of the structure.
- `dispatch_dialogue_opcode`: Reads a dialogue opcode byte from offset 552 of the structure in a1 and compares it against constants 35, 37, 39, 40, 63, and 124, branching to different handler routines based on which value matches.
- `frag_moveq_add_bra_11`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_nop_tst_bne_moveq_move_bra_3`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `search_table_for_matching_entry`: Loads a count from offset 684 of the structure in a2 into offset 4 of the record in a1, then loops from index 1 comparing the value at offset 0 of that record against entries in a table at a0 indexed by an offset from a2 plus the counter times four.
- `frag_addq_move_add_lsl_jmp_3`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra_3`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `increment_index_and_read_byte_2`: Increments a 32-bit value at offset 704 of the structure in a2, then computes an address by adding that value (shifted left by two) to a base offset from a2, reads a single byte from the buffer in a0 at that address, zero-extends it into d2, and stores the result at offset 700 of the structure in a2 before jumping through a6.
- `conditionally_call_twice_then_exit`: Compares the value at offset 700 of the structure in a2 against decimal 39; if equal, it sets d0 to 12, adjusts a4 by minus 48, and calls through a5.
- `store_indices_and_dispatch_handler`: Stores the value at offset 704 of the structure in a2 into the first word of the record in a1 and the value at offset 700 into the second word, then sets d0 to 20, adjusts a4 by minus 28, and calls through a5.
- `frag_moveq_move_jmp_4`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d1, then jumps to the address in a6.
- `call_handler_twice_with_offsets`: Sets d0 to 32 and a4 to its current value, then calls through a5.
- `call_handler_and_reset_sentinel`: Saves the first word at a1 into d1, sets d0 to 20, adjusts a4 by plus 132, calls through a5, then restores d1 back into the first word of a1.
- `dispatch_command_from_record`: Reads a command word from offset 4 of the record in a1 and compares it against constants -1, 35, 40, 41, and 124 to select one of several branches.
- `initialize_record_and_query_fields_2`: Clears offset 4 of the record in a1, calls through a5 with command 20 and stores the result at offset 8, then checks the value at offset 700 of the global structure in a2 against 124, 41, and -1.
- `write_byte_to_indexed_table_slot`: Computes an address by taking the value at offset 696 of the structure in a2, shifting it left by two, and adding the pointer stored at a1; writes the byte from offset 707 of the structure in a2 into that computed address in the buffer at a0.
- `frag_move_moveq_lea_jsr_bra_4`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_nop_bra_3`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `swap_bytes_along_linked_chain_2`: Loops by reading a byte from the buffer at a0 at an address computed from offset 696 of a2 (shifted left by two) plus the pointer in a1, storing it into offset 8 of the record.
- `frag_nop_move_tst_bne_jmp_3`: Short code fragment that pauses for one no-operation step, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to the address in a6.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `follow_chain_until_null_terminator_2`: Loops by reading a byte from the buffer at a0 at an address computed from offset 696 of a2 (shifted left by two) plus the pointer in a1, storing it into the pointer itself.
- `clear_structure_and_fill_buffer_loop`: Clears several fields in the global structure at offsets 680, 684, 700, 688, and 704 relative to a2, stores d1 and d2 into offsets 692 and 696, reads a byte from the buffer in a0 indexed by d1 times four into offset 708 and also into offset 8 of the record in a1.
- `invoke_three_handlers_sequentially`: Sets d0 to 20, adjusts a4 by minus 456, and calls through a5.
- `copy_bytes_forward_in_table`: Reads a byte from the indexed table in a0 at offset d1 times four and stores it at offset 8 of the structure in a1, reads another byte at offset d2 times four and stores it at offsets 12 and 16.
- `frag_move_add_lsl_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `copy_byte_and_transform_buffer_loop`: Copies a byte from the buffer in a0 at index d1 times four to the position indexed by d2 times four, then reads a byte from offset 0 of the record in a1 times four into offset 8 of that record.
- `indirect_jump_stub_5`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `allocate_and_initialize_structure_entry`: Calls through a5 with command 16 using the pointer at offset 116 of a2, stores the returned value at offset 4 of the record in a1.
- `dispatch_operation_on_structure`: A large multi-case routine that first stores a word from offset 4 of the structure in a1 into the table in a0 at index times four, copies the offset-0 entry back into a global variable at offset 636 of a2, then jumps through a6.

### Makedir

- `find_max_and_prepare_buffer_33`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_value_2`: Copies a longword from register d1 to register d0 and then branches to another routine.
- `initialize_object_fields_with_calls`: Sets bits in a word on the stack pointed to by a4, adds d1 to a1 and stores the shifted result back into offset 0 of a1, then clears offsets 208 and 212 of that structure.
- `initialize_object_fields_via_calls`: Reads a word from the table in a0 indexed by the value at offset 0 of the structure in a1, then makes a series of calls through a5 with command code 232 using various library vectors from a2 (offsets 432, 436, 296, 8, and 500).

### List

- `find_max_and_prepare_buffer_34`: Walks a linked list to find the maximum value in a field, then writes a header and a sequence of incrementing words into a buffer, sets up a stack frame, and copies a block of 16 words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `copy_register_to_destination_4`: Copies a 32-bit value from register d1 to register d0 and branches to another routine.
- `initialize_script_execution_state_3`: Toggles a bit at offset 12 of the structure in a1, clears counters at offsets 532 and 608 through 616, then calls a dispatch routine with function code 544 twice to look up entries from a byte table indexed by values derived from the structure.
- `fetch_script_command_bytes`: Computes a script data pointer by adding an index at offset 536 of the structure in a1 to a base value from offset 608 of the structure in a2, scaling by four and indexing through the table in a0, then stores that pointer at offset 540.
- `read_script_byte_pair`: Reads two bytes from a script data table using indices derived from offsets 536 and 540 of the structure in a1, passing each as a command code with value 564 to a routine via a5, then branches back into the dispatch loop.
- `check_counter_and_dispatch`: Increments a 32-bit counter at offset 536 of the structure in a1, then compares it against a limit at offset 652 of the table in a2 and branches accordingly.
- `dispatch_script_command_codes`: Reads a command code from offset 548 of the structure in a1 and compares it against values 35, 37, 40, and 124, branching to one of several handler routines based on which value matches.
- `increment_counter_and_jump_dispatch`: Increments a 32-bit counter at offset 536 of the structure in a1, then compares it against a bound loaded from offset 612 of the table in a2.
- `frag_tst_bne_moveq_jmp_5`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_dialogue_line_and_dispatch_2`: Increments a line counter at offset 532 of the structure in a1, reads a command byte from a table indexed by that counter plus an index stored at offset 8, and stores it into a global variable at offset 628.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `check_next_byte_matches_value`: Computes an index into a byte table pointed to by a0 using the word at offset 548 of the structure in a1 plus one, shifted left by two and added to the word at offset zero of that structure also shifted left by two, then stores the fetched byte into offset 552.
- `dispatch_dialogue_line_action`: Reads a dialogue opcode byte at offset 138 of the structure in a1 and compares it against values 35, 37, 39, 40, 63, and 124, branching to different handlers for each match.
- `frag_moveq_add_bra_12`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_nop_tst_bne_moveq_move_bra_4`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `search_table_for_matching_value_2`: Loads a count from offset 612 of the structure in a2 and stores it at offset 4 of the record in a1, then loops incrementing an index in d1.
- `frag_addq_move_add_lsl_jmp_4`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra_4`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `increment_index_and_read_byte_3`: Increments a longword at offset 278 of the structure in a2 by one, then computes an address using that value plus a base from offset 26c scaled by 4 added to a0.
- `conditionally_call_handler_twice`: Compares the value at offset 274 of the structure in a2 against decimal 39; if equal it calls the routine pointed to by a5 with d0 set to 12 and a4 adjusted by minus 48, then unconditionally calls that same routine again with identical arguments before tail-calling through a6.
- `store_indices_and_call_handler_2`: Copies the longwords from offsets 278 and 274 of the structure in a2 into offsets 0 and 4 of the record in a1, then calls the routine at a5 with d0 set to 20 and a4 adjusted by minus 28.
- `frag_moveq_move_jmp_5`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d1, then jumps to the address in a6.
- `call_handler_and_store_result`: Calls the routine pointed to by a5 with d0 set to 32 and a4 unchanged, then stores the longword at offset 0 of the record in a1 into d2.
- `call_handler_and_clear_flag`: Calls the routine at a5 with d0 set to 20 and a4 offset by 132, then stores the returned value from offset 0 of the record into the record.
- `dispatch_command_from_record_2`: Reads a command value from offset 4 of the record in a1 and compares it against constants -1, 35, 40, 41, and 124 to branch to different handler paths.
- `initialize_record_and_query_state`: Clears the long at offset 4 of the record in a1, calls through a5 with command 20 using an a4-relative pointer, and stores the result at offset 8.
- `write_byte_into_indexed_table`: Computes an address by shifting the longword at offset 270 of the structure in a2 left by 2 and adding the value at offset 0 of the record in a1, then stores the byte from offset 27b of that structure into the computed position in the table at a0.
- `frag_move_moveq_lea_jsr_bra_5`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_nop_bra_4`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `swap_bytes_along_linked_list`: Loops through a chain indexed by values in the record pointed to by a1: it reads a byte from the table at a0 using an index derived from offset 624 of a2 scaled by 4, stores it at offset 8 of the record, then writes the byte from offset 7 of the record back into that same table position.
- `frag_nop_move_tst_bne_jmp_4`: Short code fragment that pauses for one no-operation step, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to the address in a6.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `traverse_linked_list_to_end`: Loops following a chain: each iteration reads a byte from the table at a0 using an index derived from offset 624 of a2 scaled by 4, stores it into offset 0 of the record in a1, and repeats until the fetched byte is zero.
- `clear_global_state_and_fill_buffer`: Clears multiple long fields in the global structure at a2 (offsets 608, 612, 628, 616, 632, 640), stores d1 and d2 into offsets 620 and 624 respectively, reads a byte from the buffer in a0 indexed by d1 shifted left by 2, and writes that byte to offset 636 of the global structure and offset 8 of the record in a1.
- `call_handler_three_times`: Calls the routine at a5 three times in sequence: first with d0 set to 20 and a4 adjusted by minus 456, then with d0 set to 32 and a4 adjusted by minus 248 after clearing d1, then with d0 set to 20 and a4 adjusted by minus 120 after clearing d2.
- `frag_nop_bra_5`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_moveq_jmp_4`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `frag_moveq_jmp_5`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `dispatch_on_command_byte`: Reads a long value from the address in a1 and compares it against six constants (35, 37, 40, 41, 63, and 124).
- `frag_tst_bne_moveq_jmp_6`: Short code fragment that tests the memory at a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `iterate_table_entries_via_callback`: Reads an index from the long at offset 0 of the structure in a1, shifts it left by 2 to form a byte offset into the table in a0, and stores that byte at offset 4 of the structure.
- `frag_moveq_add_bra_13`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp_6`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `initialize_list_entry_fields`: Initializes a list entry structure by computing self-relative word indices for multiple sub-tables at fixed offsets (268, 332, 348, 364, 388, 656, 920, 1184, 1448, 1712), clearing several fields, and calling a dispatch function via a5 with parameters from a2 to allocate or resolve sub-lists.
- `reset_list_entry_bounds_and_resolve`: Clears three consecutive longword fields at offsets 0, 4, and 8 of the table indexed by the value at offset 348 of the structure in a1 to -1, then sets the same three fields for the entry indexed by offset 364 to the maximum positive value.
- `copy_list_entry_flags`: Sets a global field at offset 380 of the structure in a1 to -1, then looks up the current list entry via a pointer table indexed by the value at offset 0 of a1.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `initialize_list_entry_flags`: Clears a byte at an index from a1 offset 1448 in the table in a0, then reads boolean flags from entries of that table indexed by the list index stored at offset 0 of the structure in a1 and writes them as -1 or 0 into various fields of the structure (offsets 228, 232, 236, 244, 248, 256, 600, 636, 1976, 1980, 1984) and a secondary structure in a2.
- `scan_list_for_delimiters`: Checks a flag at offset 1976 of the structure in a1, then reads a pointer from a table indexed by the list index at offset 0 and calls a routine through a5 with that value.
- `rebuild_list_scroll_state_2`: Reads a byte through a pointer table indexed by the list index at offset 0 of the structure in a1, stores it as the total count at offset 1992, copies the scroll offset from offset 1988 to offset 1996, and if the scroll offset does not exceed the total count, copies one byte from the source data into a display buffer indexed by offset 1712 and increments the loop counter at offset 1996.
- `rebuild_list_scroll_state`: Computes a scroll offset by subtracting the value at offset 1988 of the structure in a1 from a byte read through a pointer table indexed by the word at offset 0, stores the result as a byte at the position given by offset 1712, and copies that same offset value into offset 1976.
- `frag_move_subq_lsl_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then subtracts 1 from d1, then copies the memory at an offset from a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to another point in the code.
- `initialize_list_view_state`: Clears a byte at an index derived from offset 1448 of the structure in a1, then computes a combined flag from offset 1976 and a field at offset 24 of the table in a0, storing the result at offset 240.
- `frag_lea_move_lsr_bra_33`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `initialize_list_view_resources`: Initializes list view resources by loading a pointer into offset 224, calculating a value for offset 220 if zero, and clearing a byte in a table indexed by offset 920.
- `check_flag_set_command_state`: Loads a value from offset 1988 of the structure in a1, then calls a library routine with command code 2004 and a pointer from offset 248 of the structure in a2.
- `allocate_entry_and_dispatch_state_2`: Calls allocate_entry_and_set_timer with command 2000, passing the value at offset 604 of the structure in a2 as a lookup key and the pointer from offset 308 of that structure as the data argument.
- `allocate_entry_and_dispatch_state`: Calls allocate_entry_and_set_timer with command 2000 to look up an entry using values at offsets 388 and 216 of the structure in a1, then calls dispatch_state_via_switch_table through a5 passing parameters from the structure including offsets 2000, 2004, 632, 640, and 216.
- `allocate_entry_and_set_timer`: Calls a dispatch routine with command 2000 to look up an entry using values at offsets 388 and 216 of the structure in a1; if the result is nonzero it branches away, otherwise it calls again with command 2000 and index 0 to obtain a new handle stored at offset 212.
- `check_flag_and_copy_entries`: Checks whether a longword at offset 120 of the table indexed by the value at offset 388 of the structure in a1 is negative, storing -1 or 0 into offset 648 of that structure.
- `store_negative_flag_and_call`: Stores -3 into a table indexed by a value at offset 388 of the structure in a1, copies a value from offset 604 of a2 to offset 1976 of that structure, then calls through a5 with d0 set to 2000 and d1 cleared.
- `frag_lea_move_lsr_bra_34`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `allocate_dialogue_resources`: Calls a resource allocation function with type constant 2000 for three different data blocks (at offsets 5308, 4808, and 5480 relative to a4), storing the first result at offset 644 of the structure in a1.
- `update_dialogue_state_and_path`: Computes a pointer offset stored at offset 1988 of the structure in a1, then validates a string table entry indexed by offset 1448 for forbidden characters (colon and slash), incrementing an index byte and writing a slash if valid.
- `frag_clr_moveq_move_movea_jsr_tst_beq_b`: Short code fragment that clears the memory at an offset from a1, then loads 1 into d1, then copies 2008 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was zero, then loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `check_scroll_guard_and_dispatch`: Tests whether the longword at offset 240 of the structure in a1 is zero, branching to an alternate path if so; otherwise loads constant 2008 into d0 with parameters from offsets 388, 1184, 656, and 920 of the structure in a1, makes two calls through a5 (the second passing three arguments), and branches to an alternate path if the second call returns nonzero, otherwise falls through to a shared continuation.
- `update_scroll_and_dispatch_state_3`: Updates scroll position fields at offsets 1996 and 2000/2004 of the structure in a1 from values at offset 268, calls a handler via a5 with d0 set to 2008 and a4 adjusted by 5664, then conditionally calls another handler with d0 set to 2008 and a4 adjusted by 5144 based on the value at offset 380, branching to different paths depending on whether the result in d1 is non-negative.
- `frag_moveq_add_move_lea_jsr_tst_ble_bra`: Short code fragment that loads 33 into d1, then adds the memory at an offset from a1 to d1, then copies the memory at an offset from a1 to d2, then copies 2008 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the comparison was less or equal, then jumps to another point in the code.
- `update_scroll_and_dispatch_state_2`: Sets the field at offset 1992 of the structure in a1 to 1, then tests movement-related fields at offsets 1980, 1984, and 1988 to decide whether to branch to an alternate handler or continue.
- `load_room_view_frame`: Checks whether the field at offset 252 of the structure in a1 equals 3; if so it loads a view frame from one source pointer, otherwise it computes a frame index by adding 2 to the value at offset 388 and stores it at offset 2024 before loading from a second pointer.
- `compute_view_frame_load_room`: Computes a view frame index by adding 2 to the value at offset 388 of the structure in a1, stores it at offset 2024 of that structure, then calls set_view_frame_and_load_room with the computed index and related parameters.
- `compute_view_frame_and_load_room_2`: Computes a view frame index by adding 2 to the value at offset 388 of the structure in a1, stores it at offset 2024 of the same structure, then calls a function pointer via a5 with the computed frame data and a room identifier loaded from offset 56 of a table indexed by the first longword of the structure.
- `compute_view_frame_and_load_room`: Computes a view frame index by adding 2 to the value at offset 388 of the structure in a1, stores it at offset 2024, then calls set_view_frame_and_load_room with that frame index and room data loaded from tables indexed by the computed value.
- `set_view_frame_and_load_room`: Computes a view frame index by adding 2 to the value at offset 388 of the structure in a1, then loads room data pointers from tables indexed by that value into offsets 1996, 1992, and 2000 of the structure.
- `load_room_data_and_select_view_2_2`: Stores 24 at offset 1996 of the structure in a1, reads a byte from a table indexed by the value at offset 388 plus 2 (scaled by 4) and stores it at offset 2000; if that value exceeds 24, calls a routine via a5 with d1=32 and d0=1952 using the pointer at offset 224 of a2 as a4, otherwise increments the stored value by 1 and branches to a continuation block.
- `load_room_data_and_select_view_2`: Loads room data pointers from tables indexed by a room number, storing them at offsets 1996, 1992, and 2000 of the structure in a1, increments a counter at offset 628, and calls copy_room_data_and_advance_index to load additional view or animation data based on conditional checks of flags at offsets 1988 and 600.
- `load_room_data_and_select_view`: Loads room data pointers from tables indexed by a room number, storing them at offsets 1996, 1992, and 2000 of the structure in a1, increments a counter at offset 624, then conditionally selects between two pointer values based on a flag at offset 244 before calling copy_room_data_and_advance_index_2.
- `copy_room_data_and_advance_index_2`: Computes a quarter-word offset from a pointer at offset 4984 of a4, stores it into a global variable at offset 1996 of a1 via a subroutine call.
- `copy_room_data_and_advance_index`: Computes a quarter-word offset from a pointer at offset 4984 of a4, stores it into a global variable at offset 1996 of a1 via a subroutine call through a5, then if a flag at offset 600 of a2 is zero, loads the next room entry by indexing a table at offset 116 of a0 with the value at offset 388 of a1 shifted left by two and stores it into offset 1996 of a1 before branching onward.
- `frag_lsr_moveq_and_tst_bne_move_bra`: Short code fragment that shifts d1 right by d2, then loads 1 into d4, then masks d1 with d4, then tests d1, then branches if the last result was not zero, then copies d3 to d1, then jumps to another point in the code.
- `frag_moveq_movea_jsr_jmp_2`: Short code fragment that loads 45 into d1, then loads 24 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_nop_lsr_moveq_and_cmp_bne_move_bra`: Short code fragment that pauses for one no-operation step, then shifts d1 right by d2, then loads 1 into d4, then masks d1 with d4, then compares d1 with d4, then branches if the last result was not zero, then copies d3 to d1, then jumps to another point in the code.
- `frag_moveq_movea_jsr_jmp_3`: Short code fragment that loads 45 into d1, then loads 24 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `render_directional_label_and_check_exit`: Calls a text-drawing routine eight times with character codes for 'h', 's', 'p', 'a', 'r', 'w', 'e', 'd' at descending indices, then loads a value from a table indexed by the word at offset 388 of the structure in a1 into offset 616.
- `frag_move_cmp_bne_lea_lsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the last result was not zero, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_moveq_add_cmp_bne_lea_move_lsr_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the last result was not zero, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_move_subq_cmp_bne_lea_lsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then subtracts 1 from d1, then compares d1 with the memory at an offset from a1, then branches if the last result was not zero, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_move_subq_cmp_ble_lea_lsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then subtracts 1 from d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less or equal, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `frag_moveq_add_cmp_blt_bra`: Short code fragment that loads 7 into d1, then adds the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then loads 10 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `update_scroll_and_dispatch_state`: Updates scroll position fields at offsets 1996 and 2000/2004 of the structure in a1 from values at offset 268, calls a handler via a5 with screen coordinates derived from offsets 388 and 216, increments a counter at offset 260, adds a delta from offset 1992 to offset 620, then dispatches further state transitions through a switch table based on flags at offsets 648, 248, and 624.
- `update_scroll_offset_and_state_2`: Computes a scroll offset by loading a word from a table at offset 5100 of a base pointer, shifts it right by 2, and dispatches through a handler function pointer.
- `update_scroll_offset_and_state`: Computes a scroll offset by loading a word from a table at offset 5100 of a base pointer, shifts it right by 2, and dispatches through a handler in a5 with parameters including values at offsets 2000, 2004, and 632 of the structure in a1.
- `dispatch_state_via_switch_table`: Calls a handler through a5 with various parameters from the structure in a1, including values at offsets 2000, 2004, 632, 640, and 216, then performs an indirect jump through a6 to a switch-table target.

### CD

- `find_max_and_prepare_buffer_35`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame, and copies a block of 16 words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `copy_register_to_destination_5`: Copies the contents of a 32-bit register to another 32-bit register and branches to another routine.
- `initialize_object_field_entry_2`: Toggles a bit at the address in a3, computes word-encoded self-referential pointers into the object structure in a1 (storing them at offsets 204, 212, and 444), then calls a handler through a5 multiple times with type code 736 to allocate or look up field entries, storing results into fields of the context structure in a2 at offsets 600, 604, 608, and 612.
- `initialize_object_field_entry`: Calls a handler through a5 to load a value from offset 580 of a local table shifted right by 2, then calls another handler with zero.
- `process_object_field_continuation`: Reads the value at offset 608 of the global structure in a2 and calls a handler; if that value is zero it queries a handler for a new value stored at offset 440 of the structure in a1, then passes it through two more handlers.

### Which

- `find_max_and_prepare_buffer_36`: Walks a linked list of entries to find the maximum value in a field, then if a condition is met, writes a header and fills a buffer with sequential words, sets up a stack frame, and copies a block of sixteen words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `move_long_and_branch`: Copies a long-word from d1 to d0 and then branches to a fixed offset.
- `initialize_object_with_handler_calls`: Clears a bit flag, computes word-encoded self-referential pointers at offsets 128, 132 and 364 of the object structure in a1, then makes multiple handler calls via a5 with message codes 644, 656 and 648 to look up and configure sub-objects.
- `invoke_handler_with_shifted_address`: Loads a long from offset 628 of the structure in a1 into d2, computes a quarter of an address at offset 912 of a4 into d1, and calls the handler via a5 with d0 set to 648.
- `initialize_object_fields_3`: Reads a value from offset 628 of the object structure in a1, computes an index by taking the address at offset 912 of a4 and shifting it right by 2, then calls a fragment routine with that index and constant 640.
- `query_table_entries_via_handler`: Uses the value at offset 632 of a1 shifted left by 2 to index into a table in a0, calling the handler via a5 with d0 set to 648 and a pointer from offset 1052 of a4.
- `load_pointer_and_call_handler`: Loads a long from offset 396 of the structure in a1 into d3 and another long from offset 364 into d2, then computes a quarter of an address at offset 924 of a4 into d1.
- `resolve_object_table_entry_chain`: Reads a long from offset 632 of the structure in a1, uses it shifted left by 2 to index into a table in a0, and writes back the resolved pointer; if that value is zero or a flag at offset 128 is nonzero it branches away.

### Date

- `find_max_and_prepare_buffer_37`: Walks a linked list of entries to find the maximum value in a field, then writes a header and a sequence of increasing words into a buffer, sets up a stack frame, copies a block of sixteen words from a source to a global buffer, installs a function pointer, and returns success or failure.
- `copy_register_to_register_3`: copies the contents of one 32-bit register to another and branches to another routine.
- `read_byte_and_check_for_colon`: Reads a byte from the table in a0 at an index formed by shifting d1 left by 2, stores it at offset 4 of the structure in a1, then sets offset 8 to 1.
- `frag_moveq_add_bra_14`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp_7`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `initialize_npc_dialogue_state`: Clears a field at offset 0 of the structure in a1, computes an encoded pointer stored at offset 4 from the structure base plus 8, stores that value into a global variable at offset 600, and draws text using a screen buffer.
- `dispatch_two_table_entries_by_index`: Reads a long from offset 4 of the structure in a1, shifts it left by 2 to index into a table in a0, and if that entry is nonzero calls the handler via a5 with command 224 on data at offset -64 relative to a4; if the call returns nonzero it re-reads the same table entry and calls the handler again with command 224 on data at offset 648 of a4, then branches to exit.
- `dispatch_handler_on_table_value`: Reads a long from offset 4 of the structure in a1, shifts it left by 2, and uses it as an index into the table in a0 to load a value at offset 0.
- `call_handler_twice_then_jump`: Loads a long from offset 4 of the structure in a1, shifts it left by 2 to form an index, and reads a long from offset 4 plus that index in the table addressed by a0 into d1.

### EndIf

- `clear_d0_and_return_2`: Clears d0 and returns immediately.

### If

- `find_max_and_prepare_buffer_38`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header and fills a buffer with sequential words.
- `copy_register_to_data_register`: Copies the contents of a data register to another data register and branches to a relative offset.
- `initialize_object_visual_fields`: Clears several fields at offsets 328 through 360 of the object structure pointed to by a1, then repeatedly calls a lookup routine using an index from the object to query a table for associated values.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 10 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra_2`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 20 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `resolve_room_adjacent_exits`: Selects an exit destination by checking three priority-indexed tables (offsets 20, 24, 28) in a room data table indexed by the current room number from the structure in a1, storing the result at offset 340.
- `check_room_exit_blocked`: Checks whether the room's exits are blocked by examining type bytes at offsets 336, 340, and 348 of the room structure in a1, calling a lookup routine with function code 231 against different object tables (at offset 308 or 120 of a2) to test for type 36.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 1 into d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_moveq_cmp_beq_tst_bne_bra`: Short code fragment that loads 1 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `resolve_room_adjacent_exits_2`: Reads the room index from the structure in a1, looks up an entry at offset 36 in the table pointed to by a0, and if nonzero calls two subroutines (IDs 372 and 378) via a function pointer in a5 with pointers loaded from offsets 432 and 436 of a2.
- `initialize_object_interaction_fields`: Clears the long at offset 328 of a1, then tests the long at index (a1) in the table pointed to by a0; if nonzero it sets that field to all-ones and exits.
- `poll_input_and_update_object_state`: Repeatedly calls the routine at a5 with d0 set to 380, storing the returned value into offset 600 of a2 and looping back while it equals 32.
- `poll_value_and_dispatch`: Calls the routine at a5 with d0 set to 380 and a4 loaded from offset 216 of a2, stores the returned d1 into offset 600 of a2, then compares that value against 10 and -1 in a loop.

### IconX

- `initialize_program_environment`: Initializes the program environment by opening libraries, allocating memory, and parsing a string or command-line argument to extract parameters, including handling quoted strings and replacing certain character sequences like newline or escape codes, then stores the resulting pointers in a structure.
- `update_patch_state_and_invoke_callbacks_3`: Retrieves a pointer from a global variable and saves a parameter into a slot within a structure pointed to by that pointer.
- `dispatch_cli_or_workbench_start`: Performs a series of conditional checks and nested library calls to allocate memory, parse strings, and manage library-specific structures or pointers.
- `build_wait_and_endcli_command`: Builds a command string from a template and the given name, including a wait command with a long timeout and an endcli redirected to NIL, after checking whether the name starts with a dot, then runs the command through the DOS library.
- `install_library_functions`: Recursively traverses a linked list of entries, calls a routine to create and install a library, and calls a routine to set up library functions.
- `scan_ram_entries_for_names`: This routine allocates a 260-byte buffer and walks a linked list of entries, copying the entries whose name bytes are above 31 into it and passing them to helper routines.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `count_string_length_2`: Loads a pointer from a local stack offset into a register, then iterates through the null-terminated string, incrementing a counter until a zero byte is encountered, and returns the total count.
- `copy_null_terminated_string`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `append_string_end_and_call`: Advances a pointer to the terminating zero of a string, then passes that position and a second argument to another routine.
- `parse_signed_decimal_2`: Checks a string for a leading plus or minus sign, then iterates through any subsequent ASCII digits to calculate their signed integer value, returning the result.
- `call_supervisor_2`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule_3`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch_3`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_make_library_2`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions_2`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident_2`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_enable_2`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `recurse_with_stack_slot_2`: Calls another routine passing two parameters and a pointer to a specific location on the stack.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_414_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `invoke_and_checksum_stack_buffer_2`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_and_return_4`: Stores a byte from d0 into the memory location pointed to by a6, then returns immediately.
- `invoke_table_entry`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `store_byte_and_post_increment_3`: stores a byte from register d0 into the memory location pointed to by a3, then increments the pointer in a3 by one and returns.

### LoadWB

- `initialize_loader_environment`: Initializes the loader environment by retrieving a pointer from a global variable, opening a file, and parsing a command-line-style string or file content to extract arguments, while handling escape sequences like newline or escape characters and updating a structure with pointers to strings or other data.
- `restore_patch_state_4`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `start_tool_from_resident_tag`: XOR-decodes a global string with one key applied twice, allocates a 160-byte block, and uses icon, intuition, and workbench library calls to start a tool.
- `compare_null_terminated_strings`: Compares two zero-terminated strings byte by byte and returns minus one when the first is lower, one when it is higher, and zero when they match.
- `build_linked_list_from_table`: Walks a table of pointer and value pairs, allocating a fixed-size node for each entry through a memory allocation call and storing the looked-up value in it.
- `call_library_vector_96_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_132_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_294_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_414_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_420_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `call_library_vector_552_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_624`: Library stub: loads a library base from a global variable and calls the library function at offset minus 624 of that base, returning its result to the caller.
- `call_reschedule_4`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch_4`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `invoke_with_stack_pointer_4`: Loads two parameters from the stack, pushes a pointer to a local stack slot and the two parameters onto the stack, calls another routine, and then restores the stack pointer before returning.
- `format_string_via_library_vector`: Stores a formatted string through a library vector call (exec.RawDoFmt) into the caller-supplied buffer, via a library stub that loads a global library base and calls the function at a fixed offset.
- `store_byte_and_post_increment_4`: Stores a byte from a register into the memory location pointed to by a register and increments that pointer register by one, then returns.
- `compare_string_against_constant`: Checks that the pointer in a2 is neither zero nor -1, saves registers a0 and a1 on the stack, copies a2 into a0, and tests whether byte 20 of the pointed-to structure equals decimal 50.
- `write_constants_to_buffer`: Writes several constant bytes to a buffer at an offset relative to a pointer and then branches to a fixed address.
- `compare_and_loop_string`: Loads a pointer into a register and loops, comparing bytes from a source and a destination, and branches back to the start if the bytes are equal.
- `stub_return_only`: Contains only a return instruction, with no calls, memory access or hardware use, so it does no work.

### Protect

- `find_max_and_prepare_buffer_39`: Walks a linked list of entries to find the maximum value stored in a field, then if a condition is met, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_and_branch_4`: Copies the contents of d1 to d0 and then branches to another instruction.
- `initialize_object_sprite_fields_2`: Initializes sprite-related fields of an object structure pointed to by a1: stores a self-referential pointer at offset 0, sets offset 132 to 20 and offset 140 to a self-referential value, then clears five longwords at offsets 376 through 392.
- `initialize_object_sprite_fields`: Loads an object type index from the structure in a1, uses it to look up a sprite pointer from the table in a0 and stores it at offset 136 of the structure, then reads a byte property for that sprite into offset 404.
- `frag_move_lsl_moveq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 255 into d2, then copies d2 to an indexed entry from a0, then jumps to another point in the code.
- `frag_move_lsl_moveq_bra_2`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 255 into d2, then copies d2 to an indexed entry from a0, then jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges 128 into the memory at an offset from a1, then jumps to another point in the code.
- `frag_moveq_or_bra`: Short code fragment that loads 64 into d1, then merges d1 into the memory at an offset from a1, then jumps to another point in the code.
- `frag_moveq_or_bra_2`: Short code fragment that loads 32 into d1, then merges d1 into the memory at an offset from a1, then jumps to another point in the code.
- `frag_moveq_or_bra_3`: Short code fragment that loads 16 into d1, then merges d1 into the memory at an offset from a1, then jumps to another point in the code.
- `frag_moveq_or_bra_4`: Short code fragment that loads 8 into d1, then merges d1 into the memory at an offset from a1, then jumps to another point in the code.
- `frag_moveq_or_bra_5`: Short code fragment that loads 4 into d1, then merges d1 into the memory at an offset from a1, then jumps to another point in the code.
- `frag_moveq_or_bra_6`: Short code fragment that loads 2 into d1, then merges d1 into the memory at an offset from a1, then jumps to another point in the code.
- `frag_moveq_or_bra_7`: Short code fragment that loads 1 into d1, then merges d1 into the memory at an offset from a1, then jumps to another point in the code.
- `compute_two_word_values`: Computes two 32-bit values by loading a long from offset 952 of the structure in a4, shifting it right by 2 bits, and storing the result via a dispatch call with function code 424.
- `dispatch_object_type_flags`: Reads an object type byte from a table indexed by a value at offset 136 of the structure in a1, loads resource number 424 via a call through a5, then branches on the type to set specific flag bits in fields at offsets 240 and 244 of the object structure.
- `dispatch_key_code_to_bitmask`: Compares the key code in d1 against six constants (72, 80, 82, 83, 87) and on a match ORs a specific bit mask into either offset 96 or offset 97 of the structure pointed to by a1, then falls through to a shared loop that increments a counter at offset 102 and performs further field lookups via handler calls.
- `frag_moveq_add_bra_15`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 15 into d2, then copies d2 to the memory at an offset from a1, then copies 240 to the memory at an offset from a1, then jumps to another point in the code.
- `initialize_object_rendering_properties`: Checks a validity flag for an object, sets default rendering masks if needed, retrieves graphical resources via multiple subroutine calls, computes final color or attribute properties using bitwise operations on those masks and resource data, and stores the resulting configuration back into the object structure.
- `compute_display_mode_and_call`: Computes a display mode word at offset 396 of the structure in a1 by combining masked, inverted, and OR-ed fields from offsets 376-400, stores it along with related values into offsets 448-456, then makes three calls through a function pointer in a5 (with operation codes 424, 416, and 416) before jumping to the address in a6.

### SetClock

- `parse_directory_string`: Parses a directory path string by searching for a delimiter, then iterates through the string to extract or expand directory or file names, handling quoted strings and replacing certain characters with newline or escape codes, and calls another routine to finish the process.
- `process_message_reply_4`: Handles message processing by updating message fields, calling various functions based on flags, and returning a value from the message structure.
- `setclock_command_dispatch`: Parses the load, save or reset argument, reads and writes the battery-backed clock registers, prints usage and error text, and calls the clock load, save and reset helpers.
- `compare_global_bits`: Compares the lower bits of a global variable with a certain value and returns the result.
- `write_global_and_check`: Writes several constant values to a global array and returns a comparison of a global variable's bits.
- `modify_structure_field`: Recursively deletes an I/O request, writes a constant value to a field at offset 28 of a structure, and then calls a routine twice using a pointer or a nested pointer.
- `update_structure_and_sum`: Writes a value to a structure field, calculates a weighted sum, and clears a longword field in a structure before recursively deleting an I/0 request.
- `delete_io_request_recursively`: Calls a routine to obtain a pointer, then if a pointer is returned, calls another routine with a pointer and a constant, and if a third call returns a non-zero value, deletes the pointer via another routine.
- `delete_io_request`: If a pointer is non-zero, it recursively calls a routine on a nested pointer before clearing a field and deleting a port or I/O request.
- `calculate_weighted_sum`: Calculates a complex weighted sum or checksum using values or pointers from a table and returns the result.
- `populate_timing_table`: Calculates a remaining value by decrementing a counter based on conditional checks and then writes a series of retrieved values into a table in memory, terminating with a zero-initialization.
- `save_and_branch`: Saves registers a2 and a3 to the stack, loads two pointers from the stack, and branches to another routine.
- `compare_string_bytes`: Compares a sequence of bytes from a source pointer to a destination pointer and returns a value indicating if a byte was null or if a mismatch or certain range condition occurred.
- `set_d0_and_restore_registers_3`: If a register value is less than a certain value, it sets that register to a constant value and otherwise returns immediately.
- `set_d0_and_restore_registers_2`: Sets d0 to one and restores a3 and a2 from the stack before returning.
- `transform_character_range`: Loads a byte from the stack, checks if it is within a certain range, and if so, sign-extends it and adds a constant before branching to another instruction; otherwise, it sign-extends it and branches to another instruction.
- `tiny_ext_ext_rts`: Small routine of 3 instructions that sign-extends d0, then sign-extends d0, then returns.
- `decrement_and_check_flag`: Updates a memory location with a constant and then executes a loop that decrements a register while checking a bit in a memory location.
- `update_global_constants`: Writes two constant values through a pointer-based address, then loops to decrement a counter if a bit in a certain memory location is set, and finally writes two more constant values through a pointer-based address if a certain bit was cleared.
- `write_constant_to_pointer`: Writes two constant values through a pointer-based address.
- `write_constant_to_global_offsets`: Loads a pointer from a global variable and writes a constant 32-bit value to offsets 58 and 52 relative to that pointer, then returns.
- `update_global_constant_conditional`: Writes a constant value through a pointer-based address, then loops to decrement a counter if a bit in a certain memory location is set, and finally writes a constant value through a pointer-based address if a certain bit was cleared.
- `write_constant_to_offset`: Stores the constant value four into a memory location at a fixed offset from a pointer held in a register.
- `call_other_routine_with_stack`: The routine calls another routine, passing the two incoming parameters and a pointer to a local stack slot.
- `call_alloc_mem_3`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_alloc_entry_2`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_dispatch_5`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_reschedule_5`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_library_vector_354_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_198_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_450`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_294_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_210_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_360_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `format_clock_string_via_rawdofmt`: Formats a clock time string into a 140-byte stack buffer by writing bytes sequentially through a store routine, which advances the pointer on each byte, and then calls the Reschedule library stub.
- `store_byte_and_increment_3`: Stores a byte from a register into a memory location and increments the pointer.
- `modular_inverse_32bit_5`: The routine performs a 32-bit modular reduction or a 16-bit modulo operation depending on the size of an input value, using repeated doubling and subtraction, and returns a combined 32-bit result.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `passes_arguments_to_helper`: Moves a 32-bit value from d0 and d1 into d2 and d1, then calls a helper routine and returns.
- `pass_argument_to_helper_and_return_2`: Moves a 32-bit value from d0 to d1, calls a routine to perform a modular reduction or modulo operation, and returns the resulting value stored in d1.
- `negate_result_on_flag_7`: Calls a routine to calculate a value and negates that value if the resulting value in an address register is non-zero, then returns.
- `negate_result_on_flag_8`: Calls a routine that performs a 32-bit modular reduction or 16-bit modulo, then returns its first result or the negation of that result if the second result left in an address register is nonzero.
- `allocate_indexed_record_block`: Obtains a slot index from an unnamed routine and, when valid, allocates a 34-byte block through a library call with flags 65537.
- `release_record_chain`: Recursively releases a linked chain of records, processing the linked record first when its link field is set.
- `store_word_and_pointer_in_node`: Calls a library-backed allocation routine with a second argument, and if it returns a non-null block, stores a byte value, a word from the second argument, and the first argument pointer into fixed offsets of that block.
- `delete_ext_io_2`: If the given pointer is non-null, it sets a byte field to 255 and clears two longword fields of the structure, then passes the pointer and a word field to another routine and returns its result.
- `setup_pointer_chain`: Stores the address of its pointer argument into the memory location pointed to by the argument, adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.

### Wait

- `find_max_and_prepare_buffer_41`: Walks a linked list to find the maximum value in a field, then if a condition is met, writes a header and a sequence of increasing words into a buffer, sets up a stack frame, and copies a fixed number of words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `move_and_branch_4`: Copies a longword from d1 to d0 and then branches to a fixed address.
- `parse_object_field_data`: Computes an encoded pointer from a base address stored at offset 29188 of the table in a0, clears fields at offsets 208, 212 and 216 of the structure in a1, then calls through a5 to load data.
- `parse_digit_string_into_fields`: Reads a byte from the table in a0 at an index derived from the value at offset 220 of the structure in a1, stores it at offset 224, then loops while a counter at offset 228 is less than or equal to that limit.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_centered_span_bounds`: Reads a value from offset 216 of the structure in a1, halves it, and stores the result at offset 212; then calls two routines (at offsets 18 and 16 in the dispatch table) with constants 30 and 60 to compute a centered span, storing the half-width at offset 212 and the remaining width at offset 208.
- `parse_object_fields_validate_digits`: Reads a four-byte entry from a table indexed by a field of the structure in a1, stores it at offset 220, then reads successive bytes from that table to validate they are ASCII digits (values 48 through 57), calling a validation routine via a function pointer if any byte is not a digit.
- `validate_digit_pair_advance`: Reads two bytes from a table indexed by a structure field at offset 220, checks whether both are ASCII digits (values 48 through 57), and if so calls another routine via a function pointer with mode 3 before advancing the index at offset 244 by one; otherwise it also advances the index by one and branches back into the caller's loop.
- `compute_row_column_positions_2`: Reads two ASCII digit bytes from the buffer in a0 at offsets indexed by fields of the structure in a1, subtracting 48 to convert them.
- `compute_row_column_positions`: Reads two ASCII digit bytes from the buffer in a0 at offsets indexed by fields of the structure in a1, subtracting 48 to convert them.
- `iterate_rows_with_column_loop`: Stores 60 at offset 228 of the structure in a1 and 1 at offset 232, then loops while the counter at offset 232 is less than or equal to the limit.
- `frag_moveq_add_bra_16`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub_6`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Eval

- `find_max_and_prepare_buffer_42`: Walks a linked list to find the maximum value in a field, then writes a header and a sequence of incrementing words into a buffer, sets up a stack frame, and copies a fixed number of words between a temporary area and a global buffer before installing a function pointer and returning success or failure.
- `copy_register_to_destination_6`: Copies the contents of a longword from one register to another and branches to another routine.
- `copy_bytes_between_buffers`: Clears bit 0 of the byte at offset 0 of the structure in a1, then reads two bytes from the buffer in a0 at indices given by fields at offsets 4 and 8 of the structure, storing them into offsets 8, 12, and 16.
- `frag_move_add_lsl_jmp_3`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `initialize_object_fields_via_calls_2`: Computes two encoded pointer values into offsets 0 and 260 of the structure in a1, clears offsets 520 and 524, then makes a series of calls through a5 with various parameters from a2 and a4.

### Version

- `parse_directory_string_2`: Parses a string from a directory or path, handling quoted strings and converting certain characters like 'n' or 'e' to newline or escape characters, and stores the resulting tokens into a structure.
- `process_message_reply_5`: Updates a pointer in a structure, and if a certain flag is set, writes a constant to a field and calls another routine; otherwise, it checks another flag to potentially call two different routines and write different constants before finally writing a constant and calling a third routine and returning a pointer.
- `check_library_version`: Parses command-line arguments to open a specified library or device and validates its version and revision numbers against provided thresholds.
- `process_message_reply_6`: Calls a routine to handle message processing by updating message fields and calling various functions based on flags, then calls a library vector to finalize the operation.
- `parse_integer_string_2`: Checks a string for a leading plus or minus sign, then iterates through any subsequent digit characters to calculate their equivalent integer value, applying a negative sign if a minus sign was detected.
- `compare_strings_2`: Compares two null-terminated strings byte by byte and returns a value indicating their lexicographical order or equality.
- `calculate_string_length_4`: Calculates the length of a null-terminated string by iterating until the null byte isfound.
- `call_reschedule_6`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch_6`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `invoke_with_stack_pointer_2`: Calls a function pointer using two parameters and a pointer to a location on the stack, then restores the stack pointer and registers before returning.
- `call_library_vector_198_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_414_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_444_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_450_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_552_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer_2`: Invokes a function pointer stored in a global variable and computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_and_return_5`: Stores a byte from d0 into a memory location pointed to by a3 and then returns.

### Preferences

- `parse_preference_string`: Parses a string or quoted string, replacing certain characters like certain newline or escape sequences, and stores the result in a global buffer.
- `update_structure_and_call`: Sets a pointer in a structure, and if a certain flag is non-zero, writes a constant to a field and calls another routine; otherwise, it checks another flag to potentially call two different routines and write different constants before returning a pointer.
- `invoke_two_function_pointers_2`: Loads an address from a pointer at an offset of 92 from a6 into a0, then calls a library function at a negative offset from a6, loads the same address into a0 again, and calls a library function at a different negative offset from a6 before returning.
- `copy_pointer_on_zero`: Loads an address into a register, clears a register, calls a library function, stores the return value in a global variable, and if the zero flag is set, branches to another routine; otherwise it returns.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_delete_file`: Library stub: loads its arguments and the dos library base, calls DeleteFile and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_date_stamp`: Library stub: loads its arguments and the dos library base, calls DateStamp and returns its result to the caller.
- `call_delay`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `parse_prefs_args_and_init_settings`: Reads the argument count and pointer, opens the preferences file, parses POINTER, PRINTER and SERIAL keywords into the settings block, clamps buffer sizes, then initialises and saves the preferences.
- `initialize_preference_system`: Allocates memory and initializes a large table of preference entries by populating them with values from a global array, while also setting up configuration flags, buffers, and timer tasks required for the preference interface.
- `handle_preferences_menu`: Loads a preferences block from a global table and, if present, updates the relevant configuration values and display settings, then runs a message loop that dispatches menu selections to their handlers and replies to messages until the dialog is closed.
- `cleanup_resources_and_reset_interrupts`: Frees a fixed-size memory block based on global counters, traverses and frees a linked list of memory blocks, closes libraries, and resets interrupt vectors.
- `iterate_preference_table_entries`: Calls another routine twice with different first arguments, passing a calculated address derived from a global variable and a constant offset as the second argument and the input parameter as the third.
- `iterate_and_validate_params`: Iterates through a sequence of word-sized values from a memory block, passing each to another routine along with a constant and an index.
- `validate_and_pass_params`: Zeroes a parameter if it exceeds a limit, then decomposes another parameter into its nibbles and passes the parts to a library routine.
- `initialize_preference_entries`: Iterates through a table of pointers, copying a value from a global array into a pointer field and clearing several subsequent fields with a value from a global array.
- `process_preference_selection_2`: Handles a specific preference menu selection by branching on an input parameter to configure display modes, manage memory allocations, or update configuration tables.
- `process_preference_selection`: Reads a selection index from a data structure and dispatches to specific handlers to update global configuration variables, performing arithmetic adjustments, memory copies, and indirect calls based on the selected option type.
- `process_preference_buffers`: Checks if a parameter is non-zero and calls another routine, then calls a routine with a value derived from a global word, calls a routine using a global variable, and calls another routine using a value from a global pointer, before returning zero.
- `apply_preference_clamps`: Clamps input parameters to specific signed ranges and adjusts them based on offset values within a data structure if a condition is met.
- `clamp_and_apply_preferences`: Clamps two byte parameters to a signed range and adjusts them based on offset values within a structure if a condition is met, storing the results back.
- `return_constant_based_on_input`: Returns the value three when the input parameter equals nine, and returns four for any other input.
- `return_constant_based_on_parity`: Returns one constant when the least significant bit of the input is zero, and returns a nearby constant otherwise.
- `compare_strings_case_insensitive_3`: Compares two null-terminated strings character by character, uppercasing each byte before comparing, and reports whether they match.
- `call_forbid_2`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit_2`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_4`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem_2`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_add_task`: Library stub: loads its arguments and the exec library base, calls AddTask and returns its result to the caller.
- `call_rem_task`: Library stub: loads its arguments and the exec library base, calls RemTask and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_wait`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_alloc_signal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `call_free_signal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `call_add_port`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `call_rem_port`: Library stub: loads its arguments and the exec library base, calls RemPort and returns its result to the caller.
- `call_get_msg`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_reply_msg`: Library stub: loads its arguments and the exec library base, calls ReplyMsg and returns its result to the caller.
- `call_find_port`: Library stub: loads its arguments and the exec library base, calls FindPort and returns its result to the caller.
- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_device`: Library stub: loads its arguments and the exec library base, calls OpenDevice and returns its result to the caller.
- `call_close_device`: Library stub: loads its arguments and the exec library base, calls CloseDevice and returns its result to the caller.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `call_send_i_o`: Library stub: loads its arguments and the exec library base, calls SendIO and returns its result to the caller.
- `call_abort_i_o`: Library stub: loads its arguments and the exec library base, calls AbortIO and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_init_semaphore`: Library stub: loads its arguments and the exec library base, calls InitSemaphore and returns its result to the caller.
- `call_obtain_semaphore`: Library stub: loads its arguments and the exec library base, calls ObtainSemaphore and returns its result to the caller.
- `call_release_semaphore`: Library stub: loads its arguments and the exec library base, calls ReleaseSemaphore and returns its result to the caller.
- `call_attempt_semaphore`: Library stub: loads its arguments and the exec library base, calls AttemptSemaphore and returns its result to the caller.
- `call_library_vector_78_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_102_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 102 of that base, returning its result to the caller.
- `create_port_2`: Obtains a slot index from another routine and, if valid, allocates a 34-byte block, fills it with a parameter, a flag, a constant, and the slot index, calls several library functions, and returns the block or zero if a step fails.
- `delete_port_4`: Recursively releases a linked chain of records, marking a record's type byte as 255, setting its long field to minus one, and calling another routine to release the indexed block and remove a port.
- `format_date_string`: Calls a routine to perform a modular reduction, then calculates the ASCII digits for the result and a related value, storing them into a global buffer.
- `parse_date_string`: Iterates through a global buffer to validate and extract characters, then calls a routine to split integer parameters into ASCII digits and stores them in a global buffer.
- `convert_numbers_to_ascii`: Splits each of three integer parameters into tens and units digits and stores the corresponding ASCII characters into consecutive global memory locations.
- `apply_ascii_configurations`: Calls a library function with several constant arguments, copies ASCII values from global memory into other global variables, and computes a table index from digit values before making a final call.
- `calculate_timer_intervals`: Computes timer intervals by parsing ASCII date/time components, performing arithmetic adjustments, and configuring timer device requests.
- `validate_and_clamp_values`: Checks several global character values against certain bounds, reconstructs integers from ASCII digits in a global buffer, and calls a routine to clamp and convert these values.
- `set_bit_flags_in_buffer`: Writes four bytes through post-indexed a0 by OR-ing constants 40, 32, 32, and 24 into successive bytes, then OR-s 24 into two bytes addressed by negative offsets from a0.
- `frag_moveq_cmp_bge_bra`: Short code fragment that loads 30 into d0, then compares d0 with d3, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `wrap_counters_and_format`: Increments the value in d2 and resets it to 1 once it exceeds 12, resets d4 to 0 when it exceeds 99, then calls the three-number formatter with d4, the adjusted d2 and the constant 1.
- `validate_and_clamp_ascii_input`: Validates that certain RAM-resident ASCII digits are within valid ranges, reconstructs or clamps several integer values derived from ASCII-encoded bytes, and calls clamp_and_convert_values_alt_2 with the resulting integers.
- `clamp_and_convert_values_alt_2`: Reads ASCII digits from a buffer, reconstructs integers, and calls a routine to clamp those integers to specific ranges before returning.
- `clamp_and_convert_values_alt`: Clamps two integer parameters to specific ranges, ensuring they are within bounds, and then calls a conversion routine to transform them into ASCII characters.
- `initialize_timer_device`: Opens the timer device and allocates an extended I/O request block, then configures the block's fields and waits for a timeout condition before returning a success status.
- `initialize_device_and_loop`: Calls a routine to check a return value, and if valid, calls another routine to check a second return value, then enters a loop that calls a routine to check a bit in a global structure, updates a global variable, and calls other routines or branches.
- `setup_device_request`: Clears the stack, pushes a pointer from a4, pushes two pointers, calls a routine, and then checks the return value, otherwise it branches to another location.
- `setup_io_and_task_request`: Stores two pointer values and a constant into a memory structure, then enters a loop that checks bitmasks and calls library functions for semaphore and message handling.
- `restore_registers_and_return_7`: Restores d2, d3, d4, a2, a3, and a4 from the stack and returns immediately.
- `initialize_timer_task`: Calls a routine with a pointer to a global variable, and if the return value is non-zero, sets a bit in a global variable, stores the return value in a global variable, stores a pointer to a global variable at an offset of 10 from the returned pointer, and calls another routine with three arguments.
- `stop_time_task_and_release_resources`: Checks a signal bit, stops the time task, frees its memory and port, clears the task pointer, clears flag bit 2 and returns.
- `setup_io_request`: It stores two pointer values and a constant into fixed offsets of a memory structure passed as an argument.
- `check_global_flag_change`: It reads a global variable, calls a delay function, and returns a boolean indicating whether the lower four bits of that global variable have changed.
- `wait_for_condition_timeout`: It conditionally writes constant values to a global structure, sets a bit in a word within that structure, and loops decrementing a counter until a specific bit in the structure is cleared or the counter expires.
- `clear_global_bit`: Clears a specific bit in a global variable located at an offset of a global pointer.
- `save_system_configuration`: Opens a system configuration file for writing and closes it if opening fails.
- `process_system_configuration`: Calls a routine to read a value from a global variable, then if the result is non-zero, calls another routine with a specific offset and checks if the return value equals a constant before calling a routine to close a handle.
- `move_and_restore_registers`: Moves the contents of d2 to d0 and restores d2 through d4 from the stack before returning.
- `call_schedule_2`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_exception_2`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_init_code`: Library stub: loads its arguments and the exec library base, calls InitCode and returns its result to the caller.
- `call_make_functions_3`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_find_resident_2`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_enable_3`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_forbid_3`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_user_state_2`: Library stub: loads its arguments and the exec library base, calls UserState and returns its result to the caller.
- `call_set_int_vector`: Library stub: loads its arguments and the exec library base, calls SetIntVector and returns its result to the caller.
- `call_rem_int_server`: Library stub: loads its arguments and the exec library base, calls RemIntServer and returns its result to the caller.
- `call_allocate`: Library stub: loads its arguments and the exec library base, calls Allocate and returns its result to the caller.
- `call_alloc_mem_5`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_alloc_abs`: Library stub: loads its arguments and the exec library base, calls AllocAbs and returns its result to the caller.
- `call_alloc_entry_3`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_free_entry`: Library stub: loads its arguments and the exec library base, calls FreeEntry and returns its result to the caller.
- `call_find_task_2`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_signal_2`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_wait_port`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `call_add_library`: Library stub: loads its arguments and the exec library base, calls AddLibrary and returns its result to the caller.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `pass_library_stub_argument`: Loads a library base pointer from a stack offset and the address of a stack-allocated argument, then calls a library stub routine.
- `initialize_preferences_and_drivers`: Iterates through a global table to call a routine for certain entries, configures an object pointer, and manages library semaphore access or driver initialization while calling library stubs.
- `check_pointer_offset`: Clears d2, loads a pointer from a structure in a2, and if a certain value is found at an offset in that structure, loads a new pointer from a3 and traverses a linked list via offsets.
- `process_preference_switch_2`: Uses a loop to check a value in a structure, calls a routine to update a pointer, and if a certain value is found, calls another routine or branches to a routine that checks a bitmask or a constant.
- `dispatch_preference_setting_2`: Loads a pointer from a global variable and uses a switch-like structure to call another routine or handle a pointer-based list.
- `copy_fields_and_restore`: Pushes a pointer to the stack, calls another routine, clears d0, and restores registers and a pointer before branching back.
- `prepare_copy_fields`: Pushes a pointer from a register and a constant onto the stack, then branches to another routine.
- `update_preference_value`: Copies a pointer from a structure in a3 to a0, pushes a pointer from a structure in a0 onto the stack, calls a routine, stores the return value in a global variable, adjusts the stack pointer, and otherwise branches to another routine.
- `restore_registers_and_return_3`: Restores d2 and a2 through a4 from the stack and returns immediately.
- `copy_struct_fields_tail`: Copies five word-sized fields from specific offsets in a source structure to the corresponding offsets in a destination structure.
- `dispatch_preference_setting`: Loads a pointer from a global variable, reads a value from an offset in that pointer, and uses a switch-like structure to call another routine with various arguments, modify a global variable, or clear a bit in a global variable.
- `call_routine_with_argument`: Passes the address of a global variable as an argument to another routine, sets a return value of one in a data register, and jumps to a fixed location.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `configure_intuition_object`: It loads an object pointer from a global variable and sets one of its fields to one.
- `initialize_loop_counter`: Stores a register onto the stack, loads a word from a table using an offset from the stack pointer, clears a register, and branches to another routine.
- `increment_and_compare_loop`: Increments d2, copies it to d0, doubles d0, and compares a value at an offset in a table against d1 in a loop that continues if the comparison or a check on d2 fails.
- `decrement_register_value`: The routine returns the value of a specific register minus one.
- `initialize_preference_buffers`: Clears a global flag and loops over a table of six entries, calling a routine to allocate or retrieve buffers, then copies data from a source table into these buffers and initializes a series of global memory locations with values from another data structure.
- `call_library_routine`: The routine calls another routine with a pointer to a global variable and an integer argument.
- `invoke_library_vector_2`: Clears a register, loads a word from a global variable, masks a bit, and if the result is not zero, pushes three pointers onto the stack before branching to another routine.
- `invoke_library_vector`: Acquires a library semaphore and invokes a library vector using an offset derived from a global variable.
- `setup_pointer_chain_2`: Stores the address of its pointer argument into the memory location pointed to by the argument, adds four to that stored value, clears the next word in the pointed-to block, and stores the original pointer value into the following word.
- `parse_dos_directory_to_table`: Iterates through a directory using DOS library functions to count and extract entries, then allocates a memory block to build a sorted table of pointers to these entries.
- `compare_string_prefixes`: Compares two null-terminated strings character by character.
- `allocate_and_copy_entry`: Allocates a memory block via the exec library and stores the returned pointer in a global variable.
- `free_linked_list_nodes`: Iterates through a linked list, releasing each memory block back to the system using a wrapper, and resets a global pointer and counter.
- `scan_pref_entries_until_match`: Walks the preference entry pointer table from index zero, calling the comparison routine on each entry; on a match it clears thirty bytes of the global buffer and returns 1, otherwise resets the index and returns 0.
- `check_string_match`: Initializes a local buffer with spaces and copies characters from a global variable into it.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then jumps to another point in the code.
- `compare_strings_byte_by_byte`: Increments both pointers a0 and a1, then loops while the byte at a0 is nonzero and the bytes at a0 and a1 are equal.
- `call_library_vector_60`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_78_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_192`: Library stub: loads a library base from a global variable and calls the library function at offset minus 192 of that base, returning its result to the caller.
- `call_library_vector_240`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_288`: Library stub: loads a library base from a global variable and calls the library function at offset minus 288 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_318_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_324`: Library stub: loads a library base from a global variable and calls the library function at offset minus 324 of that base, returning its result to the caller.
- `call_library_vector_342`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `call_library_vector_348`: Library stub: loads a library base from a global variable and calls the library function at offset minus 348 of that base, returning its result to the caller.
- `call_library_vector_354_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `iterate_table_entries`: Iterates through a range of indices, retrieving a pointer from a global table for each and passing it to another routine along with a global variable.
- `schedule_table_entries`: Loops over a range of indices and calls another routine for each entry in a global table, passing the table entry address and a constant value to it.
- `process_preference_switch`: Uses a global switch index to either extract bit-shifted values from memory structures or calculate new input ranges and pass them to another routine, or otherwise updates a global variable or checks a range of values in a table and calls another routine multiple times.
- `configure_display_modes_2`: Iterates through a 16x16 grid of bits derived from a global configuration table and calls several library functions or other routines.
- `calculate_string_length_5`: Calculates the length of a null-terminated string by iterating through memory until a zero byte is found, then returns the difference between the end pointer and the start pointer in d0.
- `configure_display_regions`: Acquires a semaphore, then calls a library routine multiple times with coordinates and parameters derived from the input arguments, and releases the semaphore upon completion.
- `draw_rectangle_sequence`: Acquires a semaphore, then calls a library routine repeatedly with coordinates derived from the input parameters to draw shapes, and releases the semaphore after the drawing operations.
- `select_and_pass_constant`: Selects one of two constant values based on an input parameter and passes it to another routine along with fixed coordinates.
- `initialize_library_instance`: Opens two libraries and, if either fails, closes one and returns zero; otherwise it initializes several fields of the first library structure with calculated addresses and flags.
- `wait_for_signal_completion`: Sets a flag and signals a task when a global variable is nonzero, then loops calling a delay routine until that variable becomes zero, and finally signals another task if given a nonzero argument.
- `store_string_chars_to_buffer`: Stores a sequence of bytes into a memory buffer from a register, advancing the destination pointer for each byte, and writes a terminating zero byte to the buffer when finished.
- `store_byte_and_increment_pointer_4`: Stores a byte from a register into the memory location pointed to by a register and increments that pointer.
- `modular_inverse_32bit_6`: Performs a 32-bit modular reduction or a 16-bit modulo operation using repeated doubling and subtraction, or returns a combined 32-bit result using division and modulo if the input exceeds a certain value.
- `multiply_32_bit_integers_2`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `transfer_arguments_to_helper`: Moves a 32-bit value from d0 to d1 and a 32-bit value from d1 to d2, then calls a helper routine and returns.
- `pass_argument_to_helper_and_return_result`: Moves a value from d0 to d1, calls a helper routine, and returns the value left in d0.
- `negate_result_on_flag_9`: Calls a helper routine and negates the returned value if the helper leaves a non-zero value in an address register, then returns the result.
- `call_and_negate_on_flag_5`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `invoke_table_entry_2`: The library code invokes a function pointer retrieved from an offset within a global variable.
- `store_byte_and_post_increment_pointer`: Stores a byte from a register into the memory location pointed to by a register and then increments that pointer register.
- `handle_preference_input`: Sends a message to a library, stores several derived values into a structure, and then loops reading messages and dispatching on their status to update preference settings.
- `copy_structured_data_fields`: Copies a word from offset two and certain bytes from offsets 183, 182, and 184 of a source address into the matching offsets of a destination address.
- `update_state_and_dispatch_subroutine`: Checks a value in a structure, then either increments or decrements a global counter or modifies a bitmask in a global variable before calling itself recursively with a new parameter.
- `prefs_apply_selected_option`: Pushes a2, calls five preference routines to set flags, draw a box and print the option text indexed by the selection counter, stores that counter to the prefs state and returns zero.
- `apply_preferences_screen_settings`: Pushes arguments to five graphics routines using the display structure pointer, then masks and sets the low nibble of a preference byte and returns zero.
- `handle_input_events_loop`: Initializes display configuration and preference data, then enters a loop to wait for and retrieve input messages.
- `copy_and_schedule_tasks`: Copies several fixed fields and a looped block of word-sized entries from one memory location to another.
- `initialize_display_configuration`: Frees previously allocated memory and cleans up resources, then copies configuration values into global variables and configures display colors and modes using Exec library functions.
- `process_input_event`: Reads an event code from a structure and branches on it to update a global state or a selector, or otherwise calls another routine to handle specific pointer-related or coordinate-based event data.
- `decode_and_calculate_values`: If a global flag is certain, it decodes a 16-bit value from a table into nibbles and passes them to another routine, repeating this for three different table entries and calling another routine with the result.
- `store_word_recursive`: Writes a word built from three parameters into a global table at an index derived from a second parameter, then calls itself recursively with an incremented index.
- `configure_display_colors`: Reads byte values from global memory and passes them, with small offsets, to a library routine four times, likely configuring display color registers.
- `schedule_preference_tasks`: Invokes another routine three times with a global pointer, a pointer to a global variable, and a constant argument, acting as a wrapper to schedule preference operations.
- `query_and_adjust_state`: Queries display state and calls another routine repeatedly with coordinates derived from the input parameters and conditional flags based on a global variable.
- `configure_display_modes`: Calls a library routine to query a display state, then iterates through a 16x16 grid of bits derived from a global configuration table.
- `modify_word_bits`: Clears specific bits in two global word variables using a mask derived from a shift amount, then sets bits based on another parameter.
- `query_display_state`: Calls library routines to query display state, checks a return value, and conditionally calls another routine with calculated offsets before a final call.
- `apply_preference_configuration`: Iterates through a configuration table to update local settings by copying specific fields and dispatching commands.
- `copy_struct_fields_partial`: Copies specific word-sized and byte-sized fields from a source structure to a destination structure at matching offsets.
- `dispatch_pref_menu_command`: Saves d2/a2-a3, loads the current menu object pointer, reads its command word at offset 38 and jumps through a table for commands 38 to 63, returning a value in d0.
- `frag_move_jsr_pea_bra`: Short code fragment that copies 2 to a fixed memory address, then copies a fixed memory address to the stack, then calls call_reply_msg, then calls initialize_preferences_and_drivers, then pushes the address of a fixed memory address onto the stack (2 times in a row), then jumps to another point in the code.
- `frag_jsr_move_lea_moveq_movem_rts`: Short code fragment that calls iterate_table_entries, then copies 38 to a fixed memory address, then copies 1 to a fixed memory address, then calls process_configuration_table, then loads the address of the memory at an offset from a7 into a7, then loads 0 into d1, then copies d1 to d0, then restores saved registers from the stack, then returns.
- `dispatch_configuration_updates`: Calls another routine multiple times with various constant parameters and values retrieved from a list and a data structure.
- `update_preference_bounds`: Updates two global variables based on comparison logic between a third global variable and a constant.
- `allocate_preference_entry`: Allocates a memory entry via the exec library and schedules a task to initialize it, then invokes a function pointer from a global table to process the new entry.
- `init_preference_list`: Sets a global initialization flag on first entry, then adjusts a stored value against a global variable before invoking another routine.
- `init_preference_entries`: Allocates and initializes a linked list of preference entries using exec library calls, scheduling the initialization task and managing memory for the entry nodes.
- `initialize_preference_entry`: Compares a longword in a global variable to one and, if it is less than one, sets a word at offset 194 of a global variable and calls another routine.
- `init_preference_entry`: Allocates a new entry in the exec list and initializes its fields using values from a global variable and a table offset before linking it into the preference list.
- `process_configuration_table`: Iterates over a range of indices and calls another routine for each entry in a global table, then derives several bit fields from a configuration word and passes computed offsets to another routine.
- `process_preference_table_entries`: Iterates through a table of pointers, calling a routine for each entry and checking a value or bitmask, then calls another routine with a pointer to a global variable if certain conditions or bit-tests are met.
- `handle_state_transition_and_flags_2`: Reads a value from a structure and uses a switch statement to check that value and potentially call other routines to update or clear flags.
- `copy_struct_and_restore`: Pushes a pointer and a constant onto the stack, calls a routine that copies structure fields, clears d0, and restores the stack pointer before branching back.
- `prepare_copy_structure`: Pushes a constant and a pointer from a register onto the stack, then branches to another routine.
- `update_pointer_and_get_message`: Loads a pointer from a structure, pushes a pointer from that address onto the stack, calls a routine to retrieve a message, stores the result in a structure, and then branches or otherwise returns.
- `restore_registers_and_return_5`: Restores any modified registers from the stack and returns immediately.
- `copy_struct_fields`: It copies five specific fields, two words, two words and two bytes, from a source structure pointed to by the first argument to a destination structure pointed to by the second argument.
- `handle_state_transition_and_flags`: Reads a value from a structure, then uses a switch statement to check that value and potentially call other routines to update or clear specific bits in a global flag variable.
- `call_routine_with_argument_2`: Passes the address of a global variable to another routine, sets the return register to one, and jumps to a subsequent instruction.
- `test_preference_bit_and_branch`: Checks if bit 11 is set in a value loaded from a table, then if not set, pushes three arguments onto the stack and branches to another routine; otherwise it returns.
- `configure_gadget_preferences`: Checks various bit-flags in a preference structure and calls a function with a gadget ID and parameters if certain bits or bit-patterns are present, or calls another routine with a specific value if certain bits are set, and otherwise calls a routine to update a pointer or a value.
- `configure_intuition_gadgets`: Checks various bit-flags in a preference structure and calls a function with a gadget ID and parameters if certain bits or bit-patterns are detected.
- `check_preference_bit`: Loads a 16-bit value from a structure offset, checks if bit 10 is set, and if not, pushes three arguments onto the stack and branches to another routine.
- `update_preference_value_2`: Calls a routine with a constant, then checks a bit in a 16-bit value at an offset in a structure to decide whether to assign a new value, and calls the routine again with a different constant before calling another routine with a value and then returns.
- `dispatch_preference_setting_5`: Pushes three pointers onto the stack, calls a routine, adjusts the stack pointer, clears a register, tests bit 5 of a byte at an offset in a register, and if that bit is cleared, pushes three arguments onto the stack and calls another routine.
- `test_bit_and_branch_9`: Tests bit 5 of a byte at an offset in a register, and if the bit is cleared, pushes three pointers onto the stack and branches to a different instruction.
- `test_preference_bit`: Tests bit 6 of a byte at an offset in a structure in a3, and if it is cleared, pushes three pointers onto the stack and calls another routine, then moves a constant into d2 and branches to another routine.
- `dispatch_preference_setting_4`: Tests bit 7 of a byte at an offset in a structure in a3, and if it is not set, pushes three pointers onto the stack and calls a routine, then sets d2 to 3 and branches to another routine.
- `dispatch_preference_setting_3`: Pushes three arguments onto the stack and calls a routine, adjusts the stack pointer, and if the lower nibble of a word from a structure in a3 is non-zero, calls another routine before branching to another routine.
- `handle_preference_dispatch`: Calls a routine using a value from d2, extends d1, pushes d1 to the stack, calls another routine, and restores registers from the stack before returning.
- `setup_intuition_gadgets`: Loads an object pointer from a global variable and calls multiple library functions on it, passing certain constant parameters and a value retrieved from a global array indexed by a mask.
- `save_register_state`: Saves d2, d3, and d4 to the stack, loads a pointer from a stack-relative offset, clears d4, and branches to another routine.
- `skip_whitespace_and_check_char`: Increments a pointer, checks if the byte at that pointer is zero, and if not, checks if it is a space, otherwise it branches to another location.
- `validate_numeric_string_2`: Iterates through a string in a pointer in a0 and returns or breaks if a character is not a digit or if a null terminator is reached.
- `calculate_scaled_offset`: Doubles d0, copies the original d0 to d1, calculates a new value by adding d1 to a bit-shifted d0, and branches to another location.
- `parse_numeric_string`: Parses a string to reconstruct an integer, handling a decimal point and checking if certain characters are digits.
- `copy_preference_data`: Compares a value in a register against another and clears a register if a certain condition is met, then branches.
- `copy_data_loop`: Copies bytes from a global array to a destination buffer using a loop that terminates when a counter or length-related value is reached, then calls another routine with a pointer from a global variable.
- `format_preference_string`: Populates a buffer with a string or a decimal string containing a decimal point based on a bitmask in a structure, then calls a routine to build the string and another routine to move arguments before returning.
- `format_number_string`: Iterates through a data structure to build a decimal string representation in a buffer, inserting a decimal point based on flags and converting each digit, then null-terminates the resulting string.
- `initialize_preferences_display`: Extracts a nibble from a global word, then issues a series of library calls with derived coordinates and constant values to configure text formatting and layout parameters.
- `check_flag_and_allocate`: Checks if a specific bit is set in a value read from a structure, and if so, performs several library calls including memory allocation and returns the result.
- `call_remote_int_server`: Invokes the remote interrupt server twice, once for each of two consecutive global variables, passing a fixed zero argument each time, then returns.
- `manage_library_semaphore_access`: Acquires a semaphore, then calls a library function several times using a parameter and values read from a global variable array, releasing the semaphore before returning.
- `store_calculated_short_value`: Computes a value from three short parameters and stores it into a global variable array at an index derived from the second parameter, then calls another routine with adjusted arguments.
- `process_three_buffers`: Extracts nibbles from a word in a global structure, then iterates over three buffer pointers, calling routines to process each buffer's data and state.
- `create_ext_io_2_2`: Passes its one argument to another routine together with the constant 48.
- `delete_ext_io_3_2`: Passes its one argument on to another routine and returns nothing.
- `create_ext_io_2`: Calls a library-backed allocation routine and, if a non-null block is returned, stores a byte, a word, and a pointer into fixed offsets of that block, otherwise returns zero.
- `delete_ext_io_3`: If a pointer is non-null, sets a byte field to 255, clears two longword fields, and calls another routine with the pointer and a word field from the structure, otherwise returns zero.

### SetMap

- `initialize_filesystem_and_parse_string`: Initializes a structure by retrieving a pointer from a global variable, checks for a valid directory, and if a valid directory exists, parses a string (handling quoted strings and certain escape-like character conversions) while populating a destination buffer.
- `restore_patch_state_3`: Retrieves a pointer from a global structure, saves a parameter into a slot within a structure, and conditionally invokes several cleanup callbacks from a table, setting specific values in the structure before each call, then returns the saved parameter.
- `call_switch`: Library stub: loads its arguments and the exec library base, calls Switch and returns its result to the caller.
- `call_super_state_2`: Library stub: loads its arguments and the exec library base, calls SuperState and returns its result to the caller.
- `call_dispatch_7`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_user_state_3`: Library stub: loads its arguments and the exec library base, calls UserState and returns its result to the caller.
- `call_reschedule_7`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `flush_pending_map_entries_then_close`: It walks a pending entry counter backwards, calls an entry processor for each non-empty slot, then closes the map file, frees buffers and passes the argument to the resource cleanup routine.
- `save_arguments_and_run`: Stores two arguments in global variables, then calls a routine with a fixed size and count, and finally calls another routine with a fixed code.
- `load_keymap_for_console`: Attempts to load a keyboard keymap from a resource or directory, converts the keymap name to lowercase, and populates a buffer with the keymap data while handling errors related to missing files or invalid specifications.
- `call_library_vector_240_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_198_7`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_450_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_414_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_456_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_294_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_210_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_444_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_552_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_498`: Library stub: loads a library base from a global variable and calls the library function at offset minus 498 of that base, returning its result to the caller.
- `call_library_vector_366_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_384_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_96_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_90_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `forward_argument_to_library_stub_2`: Passes an incoming argument, a library base pointer read from a global variable, and the address of its own stack argument to a library call stub.
- `call_library_vector_348_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 348 of that base, returning its result to the caller.
- `invoke_and_checksum_stack_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found; if the inverted checksum is non-zero, it passes the buffer and checksum to another routine.
- `writes_byte_to_pointer`: Writes a byte from a register to the memory location pointed to by a register and increments that pointer.

### Format

- `initialize_system_environment_2`: Initializes the game environment by opening libraries, allocating memory, and parsing a string or command-line argument.
- `update_and_cleanup_patch_state_2`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `call_disable`: Library stub: loads its arguments and the exec library base, calls Disable and returns its result to the caller.
- `call_deallocate`: Library stub: loads its arguments and the exec library base, calls Deallocate and returns its result to the caller.
- `call_alloc_mem_6`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_rem_int_server_2`: Library stub: loads its arguments and the exec library base, calls RemIntServer and returns its result to the caller.
- `call_init_resident_3`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_debug`: Library stub: loads its arguments and the exec library base, calls Debug and returns its result to the caller.
- `call_switch_2`: Library stub: loads its arguments and the exec library base, calls Switch and returns its result to the caller.
- `call_forbid_4`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_dispatch_8`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_free_mem_3`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_schedule_3`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_make_functions_4`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_alloc_abs_2`: Library stub: loads its arguments and the exec library base, calls AllocAbs and returns its result to the caller.
- `call_reschedule_8`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `format_disk_from_arguments`: Parses command line arguments to identify the drive, volume name, and formatting options, validating the drive status and handling user input for disk insertion or displaying a usage message if arguments are invalid.
- `release_format_buffers_and_handles`: Releases the buffers and handles that the format routine allocated, calling a release routine for each field that is set.
- `handle_disk_error_messages`: Checks a status or error code and, depending on its value, calls a routine to report specific error strings such as bad sector, device unable to open, or disk change, or calls another routine to initialize or check expansion drivers.
- `store_matched_table_byte`: Searches an eight-entry global byte table for the given value and records the matching entry in a field of a structure obtained from another routine.
- `find_drive_list_entry`: Walks a linked list of drive entries until one matches the given number or pointer, marks that entry, and returns 1.
- `calculate_string_length_6`: Iterates through a null-terminated string using a pointer, then returns the number of bytes between the start of the string and the null terminator in d0.
- `copy_cstring_to_buffer_4`: Library code that copies a null-terminated byte string from a source pointer to a null-terminated destination pointer, advancing both pointers and writing each byte until a zero byte is encountered.
- `convert_char_to_uppercase`: Checks if a byte is a lowercase ASCII letter and, if so, returns that byte minus thirty-two; otherwise, it returns the original byte unchanged.
- `compare_strings_case_insensitive_4`: Compares two null-terminated strings by calling a routine to convert each character to uppercase and checking for equality; it returns 1 if the strings match and 0 otherwise.
- `truncate_string_at_colon`: Replaces the first colon in a string with a null terminator.
- `call_with_single_value_status`: Stores a value from a register into a one-slot stack buffer and calls another routine with a length or size or certain constant, then returns zero if the call succeeds or seventy-eight if it fails.
- `create_block_from_source_words`: Library code that allocates a 68-byte object, copies up to seven words from a source array into it, and links it to a handle from another routine.
- `call_library_vector_354_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_198_8`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_330_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_468`: Library stub: loads a library base from a global variable and calls the library function at offset minus 468 of that base, returning its result to the caller.
- `call_library_vector_450_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_414_7`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_456_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_294_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_210_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_336_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_372_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_444_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_552_7`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_366_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_360_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_306_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_474`: Library stub: loads a library base from a global variable and calls the library function at offset minus 474 of that base, returning its result to the caller.
- `call_library_vector_384_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `passes_library_argument_to_stub`: Loads a library base pointer from a stack argument, pushes the address of a stack-allocated pointer and a global library base pointer onto the stack, and calls a library routine.
- `call_library_vector_348_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 348 of that base, returning its result to the caller.
- `call_library_vector_72_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `format_disk_tracks_and_verify`: Formats a disk track by track, building the track data in a buffer and writing it through the disk device, then verifies the tracks.
- `write_value_to_output_handle`: Calls an output routine using a handle taken from a structure, passing fixed arguments of 20 and 30, then calls it again with a fixed argument of 1, then calls a routine with the provided parameter and returns its result, and finally calls the output routine again using the handle, the provided parameter, and the previously returned result.
- `dispatch_then_checksum_string`: Calls a function pointer loaded from a global variable, then scans a 140-byte stack buffer for its null terminator while computing a rolling 32-bit checksum of its length; if the inverted checksum is non-zero, it passes the buffer and that length onward to another routine.
- `store_byte_at_pointer`: Stores the byte from d0 into the memory location pointed to by a3 and increments a3.
- `rotate_32bit_value_3`: Performs a complex calculation involving bit shifts and modulo operations on 32-bit values, calling another routine to rotate a 32-bit value left by one bit per iteration for sixteen iterations.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers_11`: Computes the 32-bit product of two 32-bit integers using 16-bit partial products and returns the result.
- `frag_move_bsr_rts`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies the top of the stack to d2, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies d1 to d0, then copies the top of the stack to d2, then returns.
- `negate_result_on_flag_11`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag_7`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `invoke_library_function_pointer`: Loads a function pointer from an offset within a global data structure and calls it using an address retrieved from the Exec library.
- `store_byte_and_increment_pointer_6`: Stores a byte from register d0 into the memory location pointed to by register a3 and then increments the pointer in a3 by one before returning.
- `create_port_4`: Obtains a slot index from another routine and, if valid, allocates a 34-byte block with flags 65537, populates the block with a provided parameter, a flag byte, a constant 4, and the slot index, then calls a library function to set a pointer at offset 16 of the block before returning the block or zero.
- `release_record_chain_2`: Recursively releases a linked chain of records, processing the linked record first when its link field is set.
- `pass_argument_to_allocation`: Passes a 32-bit value from the stack to another routine along with the constant 48.
- `pass_argument_to_reset_io`: Loads a longword from a pointer on the stack into a register, pushes that value onto the stack, and calls reset_node_and_release_it.
- `initialize_system_structures`: Initializes several global pointers and variables by retrieving values from a memory block, potentially setting them to default values if the block isnull, and performs a series of function calls to manage these structures.
- `execute_with_status_check`: Calls a routine via a global pointer and returns either a byte from a stack-allocated buffer or a negative error code if the call fails or returns a non-success status.
- `call_library_vector_240_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_342_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `call_library_vector_60_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 60 of that base, returning its result to the caller.
- `update_pointer_chain_node_6`: Stores the address of a pointer argument into the memory location pointed to by that argument, increments that stored value by four, clears the following word in the structure, and stores the original pointer address into the word after that, then returns.
- `store_word_and_pointer_in_node_2`: Calls a library-backed allocation routine with a second argument, and if it returns a non-null block, stores a byte value, a word from the second argument, and the first argument pointer into fixed offsets of that block.
- `reset_node_and_release_it`: If the given pointer is non-null, it sets a byte field to 255 and clears two longword fields of the structure, then passes the pointer and a word field to another routine and returns its result.
- `call_library_vector_90_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_78_7`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_84`: Library stub: loads a library base from a global variable and calls the library function at offset minus 84 of that base, returning its result to the caller.

### MergeMem


The function list continues in: g2329-recovery-functions-2.md, g2329-recovery-functions-3.md, g2329-recovery-functions-4.md.
