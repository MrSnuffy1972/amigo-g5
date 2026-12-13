# Game 6227 (freak out (1993)(zeret)[cr dlt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06227). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906992 top-level bytes in 62 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 15 of 15 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 606 of 606 named (0 author symbols), 606 of 606 described (273 by rule, 216 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3927 of 3927 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11228 of 11228 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 75212 |
| code | 34034 |
| data | 350214 |
| padding | 9260 |
| unused | 438272 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| RUN | 2 | 458 | 12 |
| EndCLI | 2 | 182 | 3 |
| Execute | 2 | 117 | 2 |
| CD | 2 | 282 | 5 |
| iconx | 12 | 806 | 37 |
| LoadWB | 12 | 537 | 30 |
| Disk-Validator | 1 | 386 | 1 |
| Freak Out (1993)(Zeret)[cr DLT].adf:Freakouttro.exe | 2 | 233 | 8 |
| Freak Out (1993)(Zeret)[cr DLT].adf:ZERET | 1 | 251 | 20 |
| icon.library | 10 | 1421 | 110 |
| Freak Out (1993)(Zeret)[cr DLT].adf:Freak_Out | 1 | 3996 | 255 |
| Freak Out (1993)(Zeret)[cr DLT].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 275 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1017 | 39 |
| Freak Out (1993)(Zeret)[cr DLT].adf:Freakouttro.exe#unpacked | 1 | 1257 | 72 |

## Cases handled

- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/FINAL: PowerPacker Data (xfd)-packed, unpacked with ancient (22404 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/HIGH: PowerPacker Data (xfd)-packed, unpacked with ancient (18124 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/E_PIC: PowerPacker Data (xfd)-packed, unpacked with ancient (8772 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/D_BACK: PowerPacker Data (xfd)-packed, unpacked with ancient (11104 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/C_PIC: PowerPacker Data (xfd)-packed, unpacked with ancient (7576 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/D_MODS: PowerPacker Data (xfd)-packed, unpacked with ancient (12936 -> 40000 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/A_PIC: PowerPacker Data (xfd)-packed, unpacked with ancient (7872 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/TITLE: PowerPacker Data (xfd)-packed, unpacked with ancient (29760 -> 48128 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/B_BACK: PowerPacker Data (xfd)-packed, unpacked with ancient (25504 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/A_BACK: PowerPacker Data (xfd)-packed, unpacked with ancient (16656 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/A_MODS: PowerPacker Data (xfd)-packed, unpacked with ancient (12924 -> 40000 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/SPRITES: PowerPacker Data (xfd)-packed, unpacked with ancient (9064 -> 25000 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/D_PIC: PowerPacker Data (xfd)-packed, unpacked with ancient (8716 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/NAME: PowerPacker Data (xfd)-packed, unpacked with ancient (11244 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/B_PIC: PowerPacker Data (xfd)-packed, unpacked with ancient (7584 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/MASK: PowerPacker Data (xfd)-packed, unpacked with ancient (1400 -> 8000 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/C_BACK: PowerPacker Data (xfd)-packed, unpacked with ancient (17176 -> 40064 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/C_MODS: PowerPacker Data (xfd)-packed, unpacked with ancient (12840 -> 40000 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/B_MODS: PowerPacker Data (xfd)-packed, unpacked with ancient (13696 -> 40000 bytes)
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:DAT/MUFF: PowerPacker Data (xfd)-packed, unpacked with ancient (7440 -> 29376 bytes)
- 4 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 274 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 658 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- freak out (1993)(zeret)[cr dlt]/Freak Out (1993)(Zeret)[cr DLT].adf:Freakouttro.exe: crunched executable decrunched by XFDMaster (PowerPacker 3.0 (xfd), 12352 -> 40600 bytes), 5 of 6 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 jump target

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### RUN

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_object_from_template`: Calls a helper repeatedly to populate fields of an object structure at offsets 0 through 68, reading type bytes from lookup tables indexed by an object index.
- `spawn_object_with_pattern`: Reads a type byte from a lookup table indexed by the object index, computes a pattern offset as index times four plus one, allocates memory of 92 bytes via a function pointer, and stores the resulting pointer at offset 12 of the structure in a1.
- `copy_pattern_and_spawn_child`: Computes a value as field at offset 12 plus 11, stores it at offset 16 of the structure in a1, then loops from zero to one less than the field at offset 20, copying bytes from the source buffer at a0 offset 24 into a destination area scaled by four.
- `initialize_object_and_spawn_child`: Initializes an object entry at offset 52 by setting its type to 4, copying fields from a source object at offset 56, clearing its counter, and storing a value from offset 68.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `spawn_object_and_register_in_grid`: Copies a field from offset 64 to offset 108 of the object, then calls a routine with type 92, a width of 320, and coordinate values read from offsets 52 and 48.
- `initialize_object_and_clear_children`: Stores a parent pointer into a grid cell calculated from two coordinate offsets, invokes two system routines with specific parameters, and clears a block of eight child slots in an array indexed by an offset.
- `free_object_and_release_resources`: Frees an object by zeroing its type field at offset 0 and storing the pointer as a free-list link at offset 132, then releases associated graphics resources via dispatch calls with command code 92.

### EndCLI

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries to find the maximum value stored in a field, then allocates a buffer via a system call and fills it with sequential words starting from a fixed address incremented by 2 each step.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `allocate_and_initialize_resources`: Sets bits in a word at the address in a2, then repeatedly calls through a5 with different parameters to allocate resources, storing returned pointers into fields of a structure pointed to by a1.

### Execute

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries starting from a pointer at offset 356 of the structure in a2, comparing field values to find the maximum.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### CD

- `find_max_and_prepare_buffer_4`: Walks a linked list of entries starting from a table at offset 356 of the base structure, tracking the maximum value found in each entry's indexed field.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `configure_rendering_via_dispatch_calls_2`: Sets up rendering parameters by computing word addresses (base plus offsets 4, 216, and 448 divided by 4) into a structure at a1, then repeatedly calls a dispatch routine through a5 with command code 728 to allocate or configure rendering resources, storing results at offsets 600, 604, 608, and 612 of the structure in a2.
- `configure_rendering_via_dispatch_calls`: Calls a dispatch routine through a5 multiple times with command code decimal 728 to configure rendering parameters.
- `initialize_object_rendering_state`: Calls a dispatch routine repeatedly with command code 728 to configure rendering parameters for multiple object slots, conditionally processes entries based on a sign test at offset 120 of a table indexed by a global counter, stores the counter value into an adjacent field at offset 600, and issues further configuration calls before jumping through a pointer in a6.

### iconx

- `parse_cli_and_launch_game`: Allocates 412 bytes of clearable memory for a CLI task structure, opens dos.library (alerting with code an address on failure), then parses command-line arguments by stripping trailing spaces and splitting tokens on spaces and tabs while handling double-quoted strings with escape sequences for newline and escape characters.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start.
- `build_command_and_execute_dos`: Builds a command string from a template and a given name into a buffer, opens a file by calling a routine with decimal 1005 as a flag, checks whether the first character of the name is a dot (decimal 46), and if so constructs an extended command including additional arguments.
- `install_library_functions`: Creates and installs a library from a descriptor: it makes the library structure, sets up its function table, enables it, and returns the result.
- `scan_ram_entries_for_names`: Allocates a 260-byte buffer and walks a linked list of entries, copying the entries whose name bytes are above the control range into it and passing them to helper routines.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `scan_string_then_forward_call`: Scans forward to the zero terminator of the first string argument, then passes that terminator pointer and the second argument to another routine.
- `parse_signed_decimal`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_make_library`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_with_stack_argument_pointer`: Passes its two parameters on to another routine together with a pointer to a fixed offset in the caller's stack frame, then returns.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `frag_movem_movea_lea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a7 into a1, then loads the address of a location in the code into a2, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### LoadWB

- `parse_cli_args_and_launch`: Allocates a 412-byte structure, opens dos.library (alerting on failure), then parses command-line arguments by stripping trailing spaces and splitting tokens on spaces, tabs, and double quotes while handling escape sequences for newline and escape characters.
- `restore_patch_state_2`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `initialize_workbench_data`: Performs complex data initialization involving string comparisons, linked list construction, and multiple library function calls to manage system resources and memory.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `build_linked_list_from_table`: Walks a table of pairs, allocating a 16-byte node for each entry, storing a looked-up value in the node and linking consecutive nodes through their first longword, and returns the head of the list or a partial list if an allocation or lookup fails.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_414_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_624`: Library stub: loads a library base from a global variable and calls the library function at offset minus 624 of that base, returning its result to the caller.
- `call_library_vector_96_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_552_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_420`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_dispatch_2`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_reschedule_2`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `frag_move_pea_jsr_lea_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to d1, then pushes the address of the memory at an offset from a7 onto the stack, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `format_and_checksum_buffer`: Calls RawDoFmt to format a string into a 140-byte stack buffer using a callback and parameter list, then computes a rolling checksum over the buffer until a null terminator is found; if the inverted checksum is non-zero it passes the buffer and checksum value to another routine.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `compare_string_at_offset`: Checks whether a2 is -1, then compares bytes from the address in a2 against a constant string loaded via PC-relative addressing, branching on mismatch or null terminator without calling any routine.
- `frag_move_bra_5`: Short code fragment that copies 46 to the memory at an offset from a2, then copies 32 to the memory at an offset from a2 (4 times in a row), then jumps to another point in the code.
- `frag_movea_lea_tst_beq_cmpm_bne_bra`: Short code fragment that copies a2 to a0, then loads the address of a location in the code into a1, then tests the memory at a1, then branches if the last result was zero, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was not zero, then jumps to another point in the code.
- `frag_lea_movem_move_rts`: Short code fragment that loads the address of a location in the code into a2, then restores saved registers from the stack, then copies a location in the code to the stack, then returns.

### Disk-Validator

- `initialize_display_and_bitmaps`: Writes digit characters into a display buffer, initializes bitmap structures with sentinel values of -1 and shift counts, and loops to set up bitfield parameters including width, height, and row-shift values for each bitmap layer.

### Freak Out (1993)(Zeret)[cr DLT].adf:Freakouttro.exe

- `load_hunk_relocation_table`: Walks a hunk table comparing entries against AmigaDOS hunk type codes (996, 1002, 995), allocating memory via AllocMem for each data hunk and copying longword data from the executable into it, then frees leftover tail memory with FreeMem.
- `decrement_counter_and_free_memory`: Decrements a word counter in d1 and loops back while it is nonzero.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decode_rle_run_to_buffer`: Reads a length byte from the stack via a0, shifts a bit accumulator in d5 right by that amount, then enters a loop reading variable-length codes through helper calls to either store literal bytes or copy repeated bytes backward into the output buffer pointed to by a3.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `decompress_bitstream_to_display_pointer`: Performs multi-precision bit-shifting using roxl and roxr instructions across a 64-bit window formed by d5 and a stack long, extracting variable-width fields controlled by the shift count in d4.
- `read_register_and_trap`: Reads a 16-bit value from hardware register at address b0b relative to a2 into d4, executes a trap instruction number 6, then ORs the contents of d2 into d0.

### Freak Out (1993)(Zeret)[cr DLT].adf:ZERET

- `initialize_system_resources`: Allocates a memory block of 16004 bytes with the Exec allocator, stores the base pointer and a second pointer offset by 15840 bytes into global variables, then opens a library from a name table.
- `copy_block_and_store_pointers`: Copies 48 longwords from a code table at a PC-relative address to a buffer pointed to by a global variable.
- `frag_swap_move_addq_rts`: Short code fragment that swaps the halves of d1, then copies d1 to the memory at an offset from a0, then adds 4 to a0, then returns.
- `frag_move_moveq_bsr_addi_dbra_rts`: Short code fragment that copies a location in the code to d1, then loads 4 into d2, then calls another routine (2 times in a row), then adds 3168 to d1, then loops back while counting down d2, then returns.
- `frag_bsr_movea_move_clr_rts`: Short code fragment that calls another routine, then copies a location in the code to a4, then copies the memory at an offset from a4 to a0, then copies 33760 to d0, then copies 416 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies a0 to the memory at an offset from a5, then copies d0 to the memory at an offset from a5, then returns.
- `frag_move_bra_6`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 742 to a fixed memory address, then jumps to another point in the code.
- `frag_move_lea_moveq_rts`: Short code fragment that copies a location in the code to a fixed memory address, then loads the address of a fixed memory address into a5, then loads 48 into d0, then copies d0 to the memory at an offset from a5 (2 times in a row), then copies 49200 to the memory at an offset from a5, then returns.
- `initialize_and_process_loop`: Initializes pointers to three tables and a counter byte to fifteen, then loops six times calling another routine with data from the pointer tables.
- `clamp_value_and_call_repeatedly`: Adds 3 to d5, copies it to d7, then clamps d7 to zero if the result is negative or to 15 if it exceeds 15.
- `frag_bsr_move_rts_moveq_addq_cmp_bne`: Short code fragment that calls another routine, then copies d3 to the memory at a1 (advancing a1), then copies d3 to the memory at a0 (advancing a0), then returns, then loads 0 into d7, then calls another routine, then adds 1 to d7, then compares d7 with 16, then branches if the last result was not zero, then returns.
- `frag_moveq_lea_movea_bsr_move_dbra_rts`: Short code fragment that loads 31 into d0, then loads the address of a fixed memory address into a1, then copies a0 to a2, then calls another routine (3 times in a row), then copies d3 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_moveq_move_bsr`: Short code fragment that loads 15 into d6, then copies d7 to d4, then loads 0 into d3, then copies the memory at a2 to d2, then calls another routine, then copies the memory at a2 to d2, then calls another routine, then copies the memory at a2 (advancing a2) to d2.
- `frag_and_sub_bcc_moveq_lsl_or_rts`: Short code fragment that masks d2 with d6, then subtracts d4 from d2, then branches if the carry flag is clear, then loads 0 into d2, then shifts d6 left by 4, then shifts d4 left by 4, then merges d2 into d3, then returns.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `compute_color_and_store_byte`: Extracts the low nibble of d7, duplicates it into both nibbles of a byte in d2, then shifts bits 4 through 9 right by 3 to compute an offset.
- `clear_colors_and_wait_fire`: Clears sixteen longwords of chip memory starting at a chipset address, then calls a color-palette setup routine with a table and parameters, clears additional color registers in a loop counting down from one-eleven by two, and clears thirteen more longwords at another chipset address.
- `frag_moveq_bra`: Short code fragment that loads 67 into d5, then loads 3 into d6, then loads 28 into d7, then jumps to another point in the code.
- `set_up_copy_parameters`: Loads two source addresses into a1 and a0, sets four register parameters (d4 through d7) to constants four, thirty-three, eleven, and twelve respectively, then calls another routine.
- `fill_and_copy_memory_regions`: Calls another routine, adds a global base pointer to a0, then uses three nested dbra loops controlled by d5, d6, and d4.
- `frag_move_btst_beq_addq_jmp`: Short code fragment that copies the status register to the stack, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then copies 16 to a fixed memory address, then copies the top of the stack to the status register, then jumps to another point in the code.

### icon.library

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `increment_counter_clear_bit`: Library code that increments a 16-bit value at a specific offset from a base pointer and clears a single bit in a byte at another offset from the same pointer.
- `decrement_library_refcount`: The library code decrements a reference counter in a global structure.
- `unlink_node_and_free_memory`: Tests a word at offset 32 of the structure in a6; if nonzero it branches away.
- `frag_bset_moveq_rts`: Short code fragment that sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_icon_instance`: Library code that stores the input pointers from d0 and a0 into offsets 34 and 42 of an instance structure, then calls another routine via a function pointer at offset -408 from the base in a6 and stores the result at offset 38.
- `copy_two_pointers_from_table`: Library code that copies two 32-bit values from an address derived from a register into two global variables.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_2`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_3`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_3`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_4`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movem_move_jsr_lea_rts_4`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `push_args_and_call_init`: Pushes a0 and a6 onto the stack, calls a library initialization routine, removes the two pushed longwords, and returns.
- `icon_library_call_vector_at_7fc`: Pushes a0 and a6 on the stack, calls the library vector at offset 2044, then discards both saved registers and returns to the caller.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `update_data_field`: Library code that calls another routine via a function pointer table using a passed parameter, then stores a second parameter into a memory location at an offset from the returned pointer.
- `allocate_and_initialize_icon_node_2`: Allocates a new icon node by calling an allocation routine with the first argument, and if successful calls a second routine passing the node pointer at offset 140, a local buffer from the stack frame, and both original arguments.
- `copy_fields_to_structure`: Copies 10 longwords from the stack frame at a6-76 to offsets starting at 96 of the structure in a2 using a dbra loop.
- `frag_moveq_movem_unlk_rts`: Short code fragment that loads 0 into d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `copy_icon_data_to_stack`: This library routine copies ten longwords from an offset within a structure pointed to by the third argument into a local array on the stack, then copies several additional fields from the same structure into other stack slots and finally calls another routine with the first two arguments and a pointer to a stack-resident header.
- `handle_icon_notify_refresh_2`: Handles an icon notification message of class 57616 with method 1 by propagating the change, then allocating or refreshing a new icon image.
- `handle_icon_notify_refresh`: Handles an icon notification message of class 57616 with method 1 by propagating the change, then allocating or refreshing a new icon image node of size 56 bytes and storing it at offset 66 of the notification structure, initializing 428 bytes at the new node.
- `create_and_populate_icon_structure`: Library code that calls two sub-routines to allocate memory for fields at offsets eighteen and twenty-two of a structure in a4, storing results and checking for negative-one failure.
- `allocate_and_copy_icon_entries`: Loops over a count stored at offset -4 of the frame in a6, allocating memory via a function pointer in a3 and copying data through an allocation helper, storing each result into successive slots pointed to by a4.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d4, then jumps to another point in the code.
- `frag_move_movem_unlk_rts`: Short code fragment that copies d4 to d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `save_icon_structure_fields`: Saves the pointer at offset 26 of the icon structure, then allocates an icon info object using tag 104 as a size parameter.
- `free_icon_resources`: Saves the pointer at offset 26 of the icon structure in a2, then opens an icon info file using a tag list containing the .info string.
- `free_and_clear_icon_resources`: Library code that calls two sub-routines to release resources referenced at offsets twenty-two and twenty-six of a structure in a2, checking for failure.
- `advance_past_null_table_entry`: Advances pointer a3 by four bytes and increments the counter at offset -4 of the frame in a6 in a tight loop until it finds a null entry at the address in a3.
- `iterate_icon_table_entries`: Library code that walks a null-terminated table of pointers, calling a routine for each entry, updating a counter, and invoking a callback while potentially processing a secondary entry.
- `frag_move_movea_lea_bra`: Short code fragment that copies a2 to the stack, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a0 into a2, then jumps to another point in the code.
- `iterate_linked_list_nodes`: The routine traverses a linked list structure by following pointers stored at an offset from the current node.
- `increment_param_and_recurse`: Library code that calls another routine with the same first argument and the second argument increased by a constant, then returns.
- `allocate_and_register_icon_node`: Allocates 65536 bytes of memory via a library stub, and if successful initializes fields at offsets 142 and 140 of the new structure using two helper calls.
- `decrement_counter_via_helper`: Pushes the constant 168 and the value at offset 140 of the structure in a2 onto the stack, saves d2, then calls another routine to decrement a short counter through a pointer.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `decrement_counter_and_store_pair_2`: Library code that decrements a short counter through a pointer in a2, then if the result is not positive it calls an allocation routine with the original pointer and a value from the stack.
- `decrement_counter_and_store_pair`: The routine decrements a short counter through a pointer, then uses the counter value as an index into a table pointed to by a global variable.
- `allocate_and_register_icon_structure`: Allocates 65536 bytes of memory with tag value 94, computes a pointer at offset 78 within the allocation, initializes it by calling a setup routine, then calls an icon notification handler and a copy-fields routine.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `call_library_routine_and_return_zero`: Library code that calls another routine and then returns zero.
- `perform_incremental_recursion`: Library code that performs a recursive call with an incremented parameter until the callee stops the recursion.
- `frag_movem_movea_move_jsr_addq_beq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then copies d0 to d3, then copies a2 to d4, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `compare_and_advance_string_pointer`: Library code that pushes three registers onto the stack, calls another routine, then checks the result.
- `frag_movea_move_bne_moveq_movem_rts`: Short code fragment that copies the memory at a2 (advancing a2) to a3, then copies a3 to d0, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_addq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies d3 to the stack, then calls another routine, then copies d0 to d5, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_move_jsr_addq_beq_sub_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then copies d0 to d4, then adds 8 to a7, then branches if the last result was zero, then copies d4 to d0, then subtracts d2 from d0, then jumps to another point in the code.
- `compare_strings_and_return_match`: Library code that calls another routine with a value from d2, compares the returned result against d5, and if they differ branches away.
- `frag_tst_beq_move_addq_bra`: Short code fragment that tests d4, then branches if the last result was zero, then copies d4 to d2, then adds 1 to d2, then jumps to another point in the code.
- `frag_moveq_tst_bne_movem_rts`: Short code fragment that loads 0 into d2, then tests d2, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `parse_and_copy_icon_name_string`: Clears a byte at offset 30 of the structure in a2, then parses digit characters from the string in a3 using a numeric parser.
- `parse_digits_and_compare_strings`: Advances a4 by 5, pushes three stack arguments including constants 3 and 28 along with a4, then calls another routine to parse digit characters into an accumulated total.
- `frag_moveq_bra_3`: Short code fragment that loads 0 into d3, then jumps to another point in the code.
- `parse_digits_and_format_string`: Library code that computes a running total by multiplying an accumulator in d3 by ten and adding the digit value returned from another routine after converting each byte read through pointer a4.
- `convert_ascii_digit_to_value`: Reads a byte argument from the stack at offset 4 into d1, checks whether it falls between decimal 48 and decimal 57 (ASCII digits zero through nine), and if so subtracts 48 to produce the numeric value in d0.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `propagate_icon_change`: The library routine forwards a set of four parameters to another routine, checks the returned value, and if non-zero calls the same routine again with a modified argument list.
- `allocate_and_initialize_structure`: Calls a library stub to allocate 65536 bytes of size-96 memory; if allocation fails it branches away.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `call_exec_and_compare_result`: Retrieves three longwords from the caller's stack frame, pushes them as arguments, and calls an absolute address at memory location 30.
- `tiny_move_rts_4`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `call_exec_dispatch_and_check`: Library code that pushes three longwords from stack offsets 8, c, and 10 onto the supervisor stack, calls through a function pointer at offset 4c of the library base, then compares the returned value against the longword at offset 1c on the stack; if equal it branches to one path, otherwise it returns zero in d0.
- `tiny_move_rts_5`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `divide_packed_32bit_by_16bit`: If the divisor in d2 exceeds decimal 65535 it branches to another routine.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `frag_move_bsr_rts`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies the top of the stack to d2, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies d1 to d0, then copies the top of the stack to d2, then returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `icon_library_format_string_via_rawdofmt`: Saves a2-a4/a6, loads format string and argument pointer from the stack, loads a format template from pc-relative memory, calls exec RawDoFmt through a6, then restores registers and returns.
- `tiny_move_rts_6`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `compute_string_checksum`: The library code iterates through a null-terminated byte string, updating a 32-bit accumulator with a decrementing 1s-complement-style pattern for each character.
- `frag_movea_move_beq_cmp_bne_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then subtracts 1 from a0, then copies a0 to d0, then returns.
- `frag_moveq_bra_4`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_movem_move_bne_rts`: Short code fragment that copies several registers to or from memory, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movem_tst_bne_subq_bra`: Short code fragment that copies several registers to or from memory, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then jumps to another point in the code.
- `compare_byte_strings_length`: Loads two pointers from the stack into a0 and a1, then decrements a length counter at offset 12 of the stack frame; if the count is negative it falls through to a shared fragment that returns 1 or 255.
- `frag_moveq_bgt_rts`: Short code fragment that loads 1 into d0, then branches if the comparison was greater, then loads 255 into d0, then returns.
- `frag_movem_move_tst_beq_subq_bgt_bra`: Short code fragment that copies several registers to or from memory, then copies the memory at an offset from a7 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then subtracts 1 from d0, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_subq_bsr_rts`: Short code fragment that subtracts 1 from a0, then calls another routine, then returns.
- `frag_subq_blt_move_bne_ble_clr_bra`: Short code fragment that subtracts 1 from d0, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from d0, then branches if the comparison was less or equal, then clears the memory at a0 (advancing a0), then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `process_icon_request`: Library code that validates a parameter, calls another routine to check a return value, and if successful, performs further calls using a value from a pointer.
- `frag_movem_move_movea_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies the memory at an offset from a7 to a2, then jumps to another point in the code.
- `walk_linked_list_validate_entries`: Library code that loops over a linked list starting from a2, calling another routine twice per node: first with d2 and d3 as arguments, then with the value at offset 8 of the node and a size derived from the byte at offset 7 shifted left by two.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_and_initialize_icon_node`: Library code that allocates memory for an icon node by calling a memory allocation routine with size sixty-five thousand five hundred thirty-six bytes, then calls another routine to validate or register the result.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_move_moveq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies the memory at an offset from a7 to d4, then loads 0 into d6, then jumps to another point in the code.
- `allocate_icon_entry_via_dispatch`: Library code that pushes a size constant of decimal 65536 and a type value of decimal 16 along with two parameters from d2 and d3 onto the stack, calls through a function pointer at offset 0 of the library base, stores the returned pointer into offset 38 on the stack, then checks whether d6 is zero; if so it loads a replacement value from offset 28 on the stack.
- `allocate_and_link_icon_entry`: Library code that stores a pointer from the stack into offset twelve of a structure in a2, then allocates memory via a function-pointer call with parameters from d2, d3, and d4.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.

### Freak Out (1993)(Zeret)[cr DLT].adf:Freak_Out

- `initialize_game_and_run_main_loop`: Finds the current task and waits on its message port if needed, then loads graphics resources and initializes six pointer-table entries from a stride table.
- `initialize_display_and_wait_for_input`: Calls two setup routines, then loops 10 times loading data from a table via a6 into a5 and calling another routine to process each entry.
- `frag_move_movea_dbra_rts`: Short code fragment that copies 10031 to d0, then copies a location in the code to a0, then copies a location in the code to a1, then copies the memory at a1 to d1, then copies the memory at a0 to the memory at a1 (advancing a1), then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `update_accumulator_and_process_stream`: Reads a byte from a global variable, increments it by 1, multiplies it by a 32-bit value in another global variable, adds the product to a third global accumulator, stores the result back, and clears the multiplier global to zero.
- `initialize_display_and_bitmaps_2`: Copies forty longwords from a source table to a global bitmap pointer array, then calls a setup routine with parameters including the value 8000.
- `write_word_pairs_to_buffer`: Loads a pointer from a PC-relative address, advances it by 8 bytes, then loops 5 times writing two 16-bit values (starting at 226 and decrementing by 2) to memory via a subroutine call.
- `frag_move_swap_rts`: Short code fragment that copies d2 to the memory at a0 (advancing a0), then copies d1 to the memory at a0 (advancing a0), then swaps the halves of d1, then returns.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears a fixed memory address, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `frag_adda_lea_moveq_move_dbra_rts`: Short code fragment that adds a location in the code to a0, then loads the address of a location in the code into a1, then loads 15 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_movea_moveq_bsr_bra`: Short code fragment that copies 20752 to d1, then copies a location in the code to a1, then loads 0 into d0, then calls another routine, then copies 17350 to d0, then copies a location in the code to d1, then jumps to another point in the code.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies a location in the code to a0, then copies 9999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `initialize_gameplay_state_and_start`: Calls several initialization subroutines in sequence: one to set up display parameters with a text pointer and global data references, another to load a command stream from a table at offset 171 into a4 and process it via a sprite handler, then calls additional setup routines.
- `initialize_level_and_load_sprites`: Advances a global phase counter, adjusts a scroll offset by multiplying the new value by 25, loads sprite command streams from chip memory into bitplane buffers, and loops over sprite table entries calling blit and DMA setup routines.
- `load_data_files_and_open_device`: Calls a setup routine, then loads data from two file references using a table of 49 entries spaced 200 bytes apart.
- `frag_clr_tst_beq_rts_2`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `update_sprite_animation_frame`: Manages sprite animation state by decrementing frame delay counters and selecting the next animation frame index from a table of four entries, then sets up blitter registers for a four-way copy loop that transfers 35 rows of sprite data to screen memory.
- `validate_extended_character_input`: Calls a setup routine, then checks whether the byte in d6 is below 47 and its halved value is not 12.
- `check_character_sign_bit`: Calls a setup routine, then checks whether the byte in d6 is below 47 and its halved value is not 12.
- `decrement_timer_and_update_table_entries`: Checks if a global variable equals 3; if so, decrements a word counter at another global address and returns if still non-negative.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `configure_blt_copper_wait`: Checks a global variable for value 3 and branches to an alternate path otherwise; on the main path, computes a source address by multiplying a register index by 160 and adding it to a chip memory base, adjusts a vertical offset from a lookup table, sets up blt size and mode registers, then tail-calls a shared blt routine.
- `check_mode_and_reload_counter`: Checks if a global variable equals 2 and branches away if not, then tests another global byte for negative sign and exits if positive.
- `advance_sprite_frame_counter`: Checks a mode byte equals 4 and a status byte is negative, then decrements a frame counter; if it wraps to negative, resets it and selects the next sprite frame from a table using two random indices, stores the frame index in the status byte, loops twice blitting each selected frame via subroutines, and restores the counter from another global.
- `process_input_and_update_state`: Checks several global state variables for specific values; if conditions pass, decrements a counter and reloads it from a table when it reaches zero, then calls another routine to validate input.
- `decrement_counter_and_advance_state`: Checks that a global variable equals 1 and another does not equal 4, then tests a signed global byte for negative; if all pass, decrements a byte counter and exits if still non-negative.
- `update_sprite_animation_frame_2`: Decrements a frame-delay counter and when it expires selects the next animation frame index for the current sprite slot, storing it back into the slot structure at offset 12.
- `transition_state_and_blit_screen`: Tests a global byte for negative sign and another counter for non-zero; if the counter equals 1 and a flag is clear, it copies two bytes from a table into globals, decrements the counter, clears several state variables, stores fixed values into four word-sized globals, then configures BltConMod registers to 36 and performs DMA-synchronized blits with size 962 advancing pointers by 8000 bytes per iteration.
- `advance_level_and_update_blts`: Checks a global phase counter and timer, decrements them, and on expiry reloads the timer from a table entry.
- `process_object_groups_and_update_states`: Checks two global flags and branches accordingly: if the first flag is negative, it iterates over groups of three object indices from a table, comparing each group's type byte at offset 14 in an object array and checking that a secondary field at offset 15 is zero for all three; matching groups are stored into output buffers and a sub-routine is called once per valid group.
- `update_timed_table_entries`: Checks a global flag for the value -8, then iterates over three consecutive entries in a table starting at a fixed address.
- `advance_active_table_entry`: Reads a global byte index, shifts it left by 4 to address an entry in a table, and checks whether the state flag at offset 12 equals 11.
- `advance_frame_table_entry`: Checks two global state bytes for sign; if the first is negative it scans a table of 16-byte entries starting at index from one global variable, skipping entries whose type byte at offset 14 is negative or equal to 10 (or matching the current index when it is not 12), advancing through up to 34 entries.
- `advance_frame_table_and_update_state`: Checks two global state bytes for sign conditions, then scans a table of 16-byte entries starting from an index in a global variable, comparing a byte at offset 12 of each entry against a target value.
- `advance_frame_and_blit_sprites`: Computes a frame index by dividing a global counter by 24, compares it with a stored value, and if different advances a pointer by 250 bytes, sets several state variables, and calls helper routines.
- `manage_sprite_display_state`: Manages sprite display state by updating a global counter, iterating over a table of 16-byte entries at offset a fixed address to check sign bits and type fields, then configures the blitter with specific modulo values (26 for A/B, 34 for C/D) and a size of 1091 to copy sprite frames from source bitmaps offset by 24480 into screen memory advancing by 8000 bytes per iteration.
- `update_coordinates_and_compute_distance`: Loads word values from offsets eight and ten in a structure indexed by d6, stores them to global variables, and decrements each by two.
- `manage_scroll_timer_and_direction`: Decrements a 16-bit global timer by two each frame; when it reaches negative eight, resets it and reads a direction byte from a per-entry table to select one of eight scroll directions, adjusting horizontal and vertical scroll offsets accordingly.
- `compute_sprite_offset_and_call_handler`: Tests a shifted value from d0 against two; if equal it stores two to a global variable and calls another routine.
- `frag_bsr`: Short code fragment that calls another routine.
- `store_pixel_coords_and_advance`: Stores the low and high 16-bit halves of a 32-bit value from d7 into two word-sized fields at offsets 0 and 4 of the structure in a1, then calls another routine to calculate a pixel position.
- `calculate_pixel_position`: Shifts d1 left by eight, adds twelve thousand two hundred eighty-eight, then shifts d0 right by one, adds sixty-four, and combines them into d4.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `configure_blitter_dma_transfer`: Loops over entries indexed by d6 in a table at a fixed address, reading width and height words from offsets 8 and 10 of each entry and selecting a source pointer from a base table using a byte at offset 14 scaled by 544.
- `setup_blitter_parameters`: Multiplies d1 by forty and adds it to a2, then shifts d0 right by three and adds it to a2.
- `blit_sprite_frames_to_screen`: Reads width, height and type from a table entry indexed by d6, then sets up blitter registers for a four-way copy: source at a computed offset plus 40000 decimal, destination at a global base address, with both advancing by 32768 bytes each iteration.
- `update_animation_phase_counters`: Decrements a countdown byte at offset 136 of a global structure, resetting it to 3 when it reaches zero.
- `update_sprite_index_and_flag`: Reads a signed byte from the pointer in a2 and skips processing if negative, otherwise stores a word from a1 into a global variable and calls another routine to process it.
- `frag_moveq_move_lea_adda_add_bsr_addq`: Short code fragment that loads 0 into d0, then copies a location in the code to d0, then loads the address of a location in the code into a2, then adds d0 to a2, then adds d0 to d0, then loads the address of a location in the code into a1, then adds d0 to a1, then calls another routine, then adds 6 to a1, then adds 3 to a2.
- `compute_sprite_table_offset`: Reads a signed byte from the pointer in a2 and skips processing if negative, otherwise stores a word from a1 into a global variable and calls another routine.
- `frag_move_moveq_lea_bra`: Short code fragment that copies 208 to d0, then copies 156 to d1, then loads 26 into d3, then copies 1671 to d7, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `blit_four_screen_blocks`: Checks a global variable against two and exits otherwise.
- `process_input_data_loop`: Calls another routine, loads a table address into a0, saves registers to the stack, and reads a byte from the table.
- `process_four_element_slot_batch`: Checks two global flag bytes for exit conditions, calls a sub-routine, then iterates over four elements reading word values from one table and a byte from another; for each element it either increments a counter when the byte is negative or skips when equal to eight, otherwise calls a processing routine.
- `update_position_and_cycle_counter`: Tests a global byte counter and returns if zero, otherwise calls another routine to process input, loads two word values and two byte values from globals into registers d0 through d3, calls a transformation routine, stores the resulting words back to the global positions, increments a frame counter at offset 80, and when it reaches 8 clears it and decrements the main counter.
- `update_position_and_render`: Saves all registers, stores d0 and d1 to globals and d2 and d3 to byte globals.
- `initialize_game_state`: Sets multiple global bytes to negative one and others to zero or one, stores specific word values to globals.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (andi.l, lsl.w) and then falls through into the code that follows, with no return of its own.
- `frag_lea_move_addq_adda_bsr`: Short code fragment that loads the address of a location in the code into a6, then copies an indexed entry from a6 to d0, then copies an indexed entry from a6 to d1, then adds 2 to d0, then adds 2 to d1, then adds a location in the code to a1, then calls another routine, then copies 962 to d7.
- `frag_moveq_bsr_move_bra`: Short code fragment that loads 36 into d3, then calls another routine, then copies an address to a fixed memory address, then copies d3 to a fixed memory address (4 times in a row), then jumps to another point in the code.
- `frag_move_moveq_movea_lea_bra`: Short code fragment that copies 32 to d0, then copies 78 to d1, then loads 20 into d3, then copies 2634 to d7, then copies a location in the code to a1, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `process_text_buffer_with_joystick`: Manages a text buffer pointed to by a6 with a cursor position in d4, decrementing a timer that wraps at 20 and toggles a blink character between 37 and 32 via XOR with 5.
- `handle_password_entry_screen`: Increments a global counter, calls several subroutines to set up display parameters and process a text buffer with joystick input, then compares the entered result against an expected value.
- `frag_moveq_move_lsr_add_dbra_rts`: Short code fragment that loads 0 into d3, then loads 2 into d2, then copies a location in the code to d1, then shifts d1 right by 8, then adds d1 to d3, then loops back while counting down d2, then adds a location in the code to d3 (2 times in a row), then returns.
- `decrypt_and_store_random_values`: Calls a decryption routine twice with different parameters: first with d3 set to 4 using two PC-relative string pointers as arguments, storing the resulting long word into a global variable; then with d3 set to 0, masking the low 2 bits of the result into one global byte and shifting right by 2 to store another global byte.
- `decrypt_data_block`: Copies d3 to d4, then loops from d3 down to zero.
- `frag_move_andi_eor_addi_lsr_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d7, then copies d0 to d1, then masks d1 with 15, then exclusive-ors d7 into d1, then adds 65 to d1, then copies d1 to the memory at a0 (advancing a0), then shifts d0 right by 4, then loops back while counting down d2, then returns.
- `decrypt_multiple_data_tables`: Loads two table addresses into a0 and a1, sets d2 to four, loads a value from a global pointer, and calls another routine.
- `frag_moveq_move_bsr_lea_rts`: Short code fragment that loads 0 into d5, then copies 2402 to d5, then loads 20 into d4, then calls another routine, then loads the address of a location in the code into a4, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `insert_score_into_high_table`: Searches a sorted table of ten long-word entries for the position where a global score value belongs, shifting subsequent entries down by four bytes each.
- `advance_level_scroll_sequence`: Decrements a global timer byte; when it reaches zero it resets the timer to 1 and calls a blitter transfer routine.
- `configure_blitter_and_jump_to_handler`: Loads a base address from a PC-relative pointer, adds an offset from d0 and subtracts 3 from two word values read from hardware registers at offsets 7022 and 7032, calls a blitter-wait routine, writes the value 65535 shifted left by 16 to the BLTAFWM register, sets d7 to 1603, then branches into another routine's code.
- `process_sprite_command_stream`: Reads command bytes from a stream pointed to by a4, dispatching on opcodes: 36 sets a scroll offset (masked with 7 and multiplied by 8000) into a global word; 105 toggles bit 7 of a global byte; 101 adds 2 to that byte; 114 clears it; 118 calls another routine; 119 waits for joystick port transitions; 110 and 109 adjust the destination pointer by 400 or 320.
- `frag_moveq_bsr_addq_cmp_bne_rts`: Short code fragment that loads 0 into d7, then calls another routine, then adds 1 to d7, then compares d7 with 16, then branches if the last result was not zero, then returns.
- `frag_moveq_bsr_dbra_rts`: Short code fragment that loads 15 into d7, then calls another routine, then loops back while counting down d7, then returns.
- `frag_bsr_lea_moveq_move_dbra`: Short code fragment that calls another routine (2 times in a row), then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads 31 into d0, then calls another routine, then copies d3 to the memory at a1 (advancing a1), then loops back while counting down d0.
- `frag_move_moveq_bsr`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then loads 15 into d6, then copies d7 to d4, then loads 0 into d3, then calls another routine (2 times in a row).
- `frag_move_and_sub_bcc_moveq_lsl_or_rts`: Short code fragment that copies d1 to d2, then masks d2 with d6, then subtracts d4 from d2, then branches if the carry flag is clear, then loads 0 into d2, then shifts d6 left by 4, then shifts d4 left by 4, then merges d2 into d3, then returns.
- `run_vertical_blank_interrupt_handler`: Saves the status register, checks bit 4 of the custom interrupt request register at offset 31; if set it stores 1 to a global flag byte.
- `read_joystick_direction_and_validate`: Calls a collision-checking routine, then tests bit 6 of CIAA_PRA; if the fire button is pressed it stores -1 to a global byte, otherwise stores d1.
- `validate_collision`: Loops up to 34 times over a table of 16-byte entries, reading two coordinate words at offsets 8 and 10 from each entry.
- `check_bounds`: Loops up to 4 times reading pairs of coordinate words from a table via pointer a0.
- `select_scroll_speed_and_advance_table`: Initializes d5 to 200, checks a global byte flag and if nonzero changes d5 to 199 and calls another routine with d7 set to 3840.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs three instructions (cmp.l, mulu.w, cmp.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `initialize_system_and_open_libraries`: Copies 9 bytes from hardware register custom offset 7 into a table, calls the exec supervisor to get the system base, then opens three libraries by name (dos.library, graphics.library, intuition.library) via OldOpenLibrary, storing each returned handle into separate global pointers.
- `open_trackdisk_device_and_enable_dma`: Calls exec.AddPort on a message port structure, then exec.OpenDevice for the trackdisk device.
- `open_and_load_resource`: Stores a parameter from a1 into a global variable and opens a resource of type 1005 through the library dispatch table at offset -30.
- `allocate_memory`: Calls exec.AllocMem through the system library base to allocate memory using the size in d0 and any required flags in d1.
- `update_keyboard_state`: Reads the CIAA keyboard serial data register, complements the byte, rotates it right by 1 bit, and compares the result with a stored global value.
- `scan_input_table_set_flags`: Calls another routine, then iterates through a table of bytes starting at a global address, counting non-zero entries in d1.
- `read_mouse_delta_update_position`: Reads mouse movement data from the joystick hardware register, computes deltas by subtracting previously stored values from a global table, and saves the new raw and delta coordinates back into the table.
- `calculate_screen_bitplane_offset`: Adjusts two coordinate values in d4 and d5 by signed byte offsets from d6 and d7 respectively, clamping each result against constants of 320 and a global limit.
- `decompress_bitstream_to_buffer`: Disables DMA by writing 1024 to DMACON, then checks for a four-byte magic tag at a0 (either 'PP20' or 'XX50') and decrements each of the following four bytes by one.
- `convert_binary_to_decimal_string`: Contains a bit-extraction loop that reads long words from a stack-based source pointed to by a1, shifting bits one at a time into d0 across d1 iterations of 32 bits each.
- `frag_move_addq_sub_bcc_add_moveq_rts`: Short code fragment that copies 47 to d0, then adds 1 to d0, then subtracts d1 from d3, then branches if the carry flag is clear, then adds d1 to d3, then loads 9 into d4, then copies d0 to the memory at a5 (advancing a5), then returns.
- `convert_number_to_ascii`: Converts a 16-bit integer in d3 into its ASCII digit representation by repeatedly subtracting 1000, 100, and 10 to extract each decimal digit, incrementing a counter for each place value.
- `frag_movea_move_jsr_bsr_moveq_rts`: Short code fragment that copies a location in the code to a6, then copies a location in the code to d1, then calls another routine (2 times in a row), then loads 1 into d0, then returns, then calls another routine, then loads 0 into d0, then returns.
- `frag_move_moveq_bsr_bra`: Short code fragment that copies d0 to a fixed memory address, then loads 0 into d0, then calls another routine, then loads 0 into d0, then copies a location in the code to d0, then calls another routine, then copies 65600 to d0, then jumps to another point in the code.
- `frag_moveq_bsr_move_bra_2`: Short code fragment that loads 64 into d0, then calls another routine, then copies 65536 to d0, then jumps to another point in the code.
- `frag_move_moveq_bsr_bra_2`: Short code fragment that copies d0 to a fixed memory address, then loads 0 into d0, then calls another routine, then loads 0 into d0, then copies a location in the code to d0, then calls another routine, then copies an address to d0, then jumps to another point in the code.
- `frag_movem_moveq_bsr_move_rts`: Short code fragment that saves registers on the stack, then loads 64 into d0, then calls another routine, then loads 0 into d0, then copies a location in the code to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `configure_audio_hardware`: Writes a word from a structure to the first audio period register, then conditionally writes the value 9 to the second, third, and fourth audio period registers based on bit tests, calls two different routines, and writes four words from a table into the second, third, fourth, and fifth audio period registers.
- `reload_audio_period_table`: Decrements a word counter at offset 22 of the structure in a6; if negative, reloads it from offset 6 of a table and copies eight words from offsets 448 through 462 of the hardware base into the table.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.
- `execute_entity_script_commands`: Reads a command byte from offset 18 of the structure in a6 and dispatches through a jump table indexed by the low nibble, executing entity scripting operations such as setting timers at offset 106, changing animation frame pointers via a lookup table at offset 40, modifying state bytes, copying values between offsets, and managing sprite indices.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `frag_bra_46`: Short code fragment that jumps to another point in the code.
- `frag_bra_47`: Short code fragment that jumps to another point in the code.
- `frag_bra_48`: Short code fragment that jumps to another point in the code.
- `frag_bra_49`: Short code fragment that jumps to another point in the code.
- `frag_bra_50`: Short code fragment that jumps to another point in the code.
- `frag_bra_51`: Short code fragment that jumps to another point in the code.
- `frag_bra_52`: Short code fragment that jumps to another point in the code.
- `frag_bra_53`: Short code fragment that jumps to another point in the code.
- `frag_bra_54`: Short code fragment that jumps to another point in the code.
- `frag_bra_55`: Short code fragment that jumps to another point in the code.
- `frag_bra_56`: Short code fragment that jumps to another point in the code.
- `frag_bra_57`: Short code fragment that jumps to another point in the code.
- `manage_entity_timers_and_indices`: Manages countdown timers and index values across entity structures: decrements a byte at offset 74 when nonzero and not equal to -1, resets it from a value at offset 19 of the structure in a6, increments a word counter at offset 104, and manipulates a table pointer indexed through a5 with wraparound comparison.
- `set_sprite_frame_pointer`: Reads a byte at offset 19 of the structure in a6, stores it as a byte at offset 72 of the object in a0, doubles it twice to form a word index into a longword pointer table at offset 42 of the structure in a6, adds base address a4 to the fetched pointer and stores the result at offset 40 of the object.
- `frag_clr_st_rts`: Short code fragment that clears the memory at an offset from a6, then sets the memory at an offset from a0 to all ones, then returns.
- `frag_move_tst_bne_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `copy_entity_position_fields`: Copies a 32-bit value from offset 40 of the structure in a0 to offset 136 of the same structure, and a 16-bit value from offset 104 to offset 168.
- `frag_move_bra_7`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `init_entity_direction_and_process`: Checks a global flag at offset 0 of a table pointed to by a PC-relative address; if zero, sets it to one, copies bytes from offsets 21 and 19 of the entity structure in a6 into offsets 31 through 33, then compares the byte at offset 30 against offset 31 to set or negate a direction byte at offset 13.
- `frag_move_clr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then clears the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `spawn_entity_from_script`: Computes an entity slot index by masking the low 3 bits of the word at offset 20 of the script structure in a6 and multiplying by four, then stores the sprite number from offset 19 into byte offset 72 and the parameter from offset 21 into byte offset 73 of that entity slot.
- `parse_fragment_sprite_definitions`: Reads eight sprite index words from a fragment definition table selected by an entity index, storing each word at offsets 72 through 94 of the entity structure in a5 and resolving positive indices to chip-memory pointers via a lookup table.
- `frag_bra_58`: Short code fragment that jumps to another point in the code.
- `frag_bra_59`: Short code fragment that jumps to another point in the code.
- `frag_bra_60`: Short code fragment that jumps to another point in the code.
- `frag_bra_61`: Short code fragment that jumps to another point in the code.
- `resolve_sprite_index_pointers`: Reads eight 16-bit sprite index words from the data table pointed to by a0, storing each at offsets 72 through 94 of the structure in a5.
- `clear_entity_state_and_reset_counter`: Clears a byte at offset 24 of the structure in a6 and returns after restoring registers.
- `frag_move_addq_bra`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then copies the memory at a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `init_object_and_resolve_sprite_pointers`: Increments a 16-bit counter at offset 4 of the structure in a5, then if a global flag is clear sets it to one and copies bytes from the data in a0 into offsets 31, 32 and 33 of the structure in a6; when the byte from a0 offset 0 is nonzero it stores direction 1 at offset 13 and compares offsets 30 and 31 to optionally negate that direction.
- `frag_move_clr_bra_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5, then calls another routine, then loads the address of a location in the code into a5.
- `process_object_command_dispatch`: Decrements a countdown timer at offset 62 of the object structure in a5, resets state bytes at offsets 60 and 61, and clears a pending flag at offset 84 (calling another routine when set).
- `frag_bra_62`: Short code fragment that jumps to another point in the code.
- `frag_bra_63`: Short code fragment that jumps to another point in the code.
- `frag_bra_64`: Short code fragment that jumps to another point in the code.
- `frag_bra_65`: Short code fragment that jumps to another point in the code.
- `frag_bra_66`: Short code fragment that jumps to another point in the code.
- `frag_bra_67`: Short code fragment that jumps to another point in the code.
- `frag_bra_68`: Short code fragment that jumps to another point in the code.
- `frag_bra_69`: Short code fragment that jumps to another point in the code.
- `frag_bra_70`: Short code fragment that jumps to another point in the code.
- `frag_bra_71`: Short code fragment that jumps to another point in the code.
- `frag_bra_72`: Short code fragment that jumps to another point in the code.
- `frag_bra_73`: Short code fragment that jumps to another point in the code.
- `frag_bra_74`: Short code fragment that jumps to another point in the code.
- `frag_bra_75`: Short code fragment that jumps to another point in the code.
- `frag_bra_76`: Short code fragment that jumps to another point in the code.
- `frag_bra_77`: Short code fragment that jumps to another point in the code.
- `frag_bra_78`: Short code fragment that jumps to another point in the code.
- `frag_bra_79`: Short code fragment that jumps to another point in the code.
- `frag_bra_80`: Short code fragment that jumps to another point in the code.
- `frag_bra_81`: Short code fragment that jumps to another point in the code.
- `frag_bra_82`: Short code fragment that jumps to another point in the code.
- `frag_bra_83`: Short code fragment that jumps to another point in the code.
- `frag_bra_84`: Short code fragment that jumps to another point in the code.
- `frag_bra_85`: Short code fragment that jumps to another point in the code.
- `frag_bra_86`: Short code fragment that jumps to another point in the code.
- `frag_bra_87`: Short code fragment that jumps to another point in the code.
- `frag_bra_88`: Short code fragment that jumps to another point in the code.
- `frag_bra_89`: Short code fragment that jumps to another point in the code.
- `frag_bra_90`: Short code fragment that jumps to another point in the code.
- `frag_bra_91`: Short code fragment that jumps to another point in the code.
- `frag_bra_92`: Short code fragment that jumps to another point in the code.
- `frag_bra_93`: Short code fragment that jumps to another point in the code.
- `frag_bra_94`: Short code fragment that jumps to another point in the code.
- `frag_bra_95`: Short code fragment that jumps to another point in the code.
- `frag_bra_96`: Short code fragment that jumps to another point in the code.
- `frag_bra_97`: Short code fragment that jumps to another point in the code.
- `frag_bra_98`: Short code fragment that jumps to another point in the code.
- `frag_bra_99`: Short code fragment that jumps to another point in the code.
- `jump_to_dispatch_object_command_handle`: Jump stub: passes control straight on to dispatch_object_command_handler.
- `jump_to_dispatch_object_command_handle_2`: Jump stub: passes control straight on to dispatch_object_command_handler.
- `jump_to_dispatch_object_command_handle_3`: Jump stub: passes control straight on to dispatch_object_command_handler.
- `jump_to_dispatch_object_command_handle_4`: Jump stub: passes control straight on to dispatch_object_command_handler.
- `dispatch_object_command_handler`: Tests a flag byte at offset 90 of the object structure in a5; if clear, sets it to 255 and falls through to a switch on a command byte from offset 18 of the parameter structure in a6.
- `frag_move_ext_add_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (2 times in a row), then copies the memory at an offset from a6 to d1, then sign-extends d1, then copies d1 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then adds d1 to d0, then jumps to another point in the code.
- `apply_object_command_values`: Reads a 16-bit value from offset 20 of the command structure in a6 and either adds it to the accumulator at offset 52 of the object in a5 (also storing the sum at offset 4 of the structure in a4) or overwrites that field directly, depending on the path taken.
- `frag_tst_beq_cmpi_subq_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_st_addq_bra`: Short code fragment that sets the memory at an offset from a5 to all ones, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `compute_object_frame_offset`: Tests a flag byte at offset 54 of the object structure in a5, branching away if nonzero; otherwise increments the frame index at offset 16 and either computes a sprite animation offset as three times the value at offset 8 plus a base from register a6 (stored at offset 24) or copies a single byte from a6 into offset 24, then branches to shared exit code.
- `frag_move_lsl_or_bsr_bra`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a6, then copies the memory at an offset from a5 to d0, then shifts d0 left by 4, then merges d0 into the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then calls another routine, then jumps to another point in the code.
- `compute_object_scroll_offset`: Computes a scroll offset for an object by indexing a 64-entry word table with the sum of a direction byte from the object (offset 4 or 5) and a global frame counter, then scales the result by a combined speed value using fixed-point multiplication and stores it at offsets 40 and optionally 88 of the object structure.
- `frag_move_tst_bne_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `copy_state_to_object_fields`: Copies a byte from offset 19 of the structure in a6 to offset 34 of the object in a5, sets the byte at offset 35 to 1, and if the word at offset 48 is nonzero branches away.
- `copy_object_command_parameters`: Copies command parameter bytes from offsets 19 through 21 of the structure in a6 into various fields of the object structure in a5, including storing offset 19 at offset 38 and its halved value at offset 39, setting offset 33 to one, and conditionally copying offset 40 to offset 88 while clearing offset 36 when offset 48 is zero.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5 (4 times in a row), then jumps to another point in the code.
- `frag_tst_beq_cmpi_subq_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_st_bra`: Short code fragment that sets the memory at an offset from a5 to all ones, then jumps to another point in the code.
- `frag_move_subq_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `save_position_and_set_active`: Saves the current position fields from offsets 12 and 16 of the object structure in a5 into backup slots at offsets 56 and 64, then computes a new position by adding a table-derived offset (indexed by a byte at offset 19 of the command structure in a6, masked to seven bits) to the base coordinate at offset 0 of that structure.
- `frag_move_bra_8`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `process_object_state_machine`: Processes an object state machine stored in a structure pointed to by a5, using a switch on a command byte from offset 18 of the parameter block in a6.
- `update_object_state`: Processes input data to update an object's state, handling various conditional branches for different object types and setting flags, counters, and coordinates in a structure.
- `frag_lea_rts`: Short code fragment that loads the address of a location in the code into a0, then returns.
- `initialize_structure_data`: Sets a byte at offset 28 of a structure in a6 to 1, stores a word from d0 at offset 100 of a structure in a5, calculates an address using a table and a shifted value from d0, and stores that address at offset 68 of a structure in a5 before returning.
- `initialize_structure_data_2`: Sets a word at offset 28 of a structure in a6 to 1, stores a word from d0 at offset 100 and a long from a1 at offset 68 of a second structure in a5, clears a long at offset 132 of that structure, and sets a byte at offset 102 to 1.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then returns.
- `reset_audio_hardware`: Clears four audio volume registers, sets the audio volume register to a constant value, and calls another routine four times to clear specific fields in four different structures.
- `frag_movem_lea_ori_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then merges 256 into d0, then copies d0 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_entity_and_audio_state`: Calls a subroutine, then clears several fields in the structure pointed to by a6 and computes addresses from byte values masked with 31 at offsets 27 and 12.
- `frag_movem_lea_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then copies a fixed memory address to the memory at an offset from a6 (2 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 32800 to a fixed memory address, then restores saved registers from the stack, then returns.
- `configure_interrupt_hardware`: Writes a value to the INTENA register, calls a subroutine, and if a value at an offset from a pointer is non-zero, copies it to a global pointer and clears it before updating the INTENA register again.
- `check_interrupt_status`: Checks the status of hardware interrupt registers and, if specific conditions are met, calls another routine.

### Freak Out (1993)(Zeret)[cr DLT].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_addq_movem_rts`: Short code fragment that copies an address to d0, then adds 4 to a7, then copies 0 to a fixed memory address, then copies several registers to or from memory, then returns.
- `initialize_hardware_and_load_resources`: Loads the custom chip base into a5, saves interrupt-enable and DMA-control register values, writes specific values to those registers to mask interrupts and configure DMA, then calls several subroutines to initialize game state counters, open a library, load character data, store address pairs, and fill a color table.
- `update_game_state_counters`: Reads CIAA port A bit 6 (fire button) and sets a global flag to -1 when pressed.
- `initialize_graphics_library`: Calls exec.OpenLibrary with a library name string at a fixed address to open a system library, then stores a field from offset 38 of the returned library structure into a global variable.
- `load_character_data_from_table`: Iterates through a string to load character data from a global table into object structures.
- `store_coordinate_pairs`: Loads two chip-memory addresses from fixed locations and splits each 32-bit address into high and low 16-bit halves using swap.
- `initialize_color_table`: Writes a fixed sequence of 50 longwords into a global memory region starting at an absolute address.
- `increment_color_nibbles`: The routine walks two tables in parallel, comparing each byte from the first table with the corresponding 12-bit value in the second table.
- `decode_color_table`: Loops d3 times over a source word array pointed to by a0 and a destination word array pointed to by a1.
- `copy_color_data`: Calls a helper routine six times, each time passing a source table address in a0, a destination table address in a1, and a count (3 or 1) in d3, to copy color data from multiple source locations to corresponding destination addresses.
- `copy_color_data_chipset`: Calls a color table decoding helper six times, each time using the same chip-set source array at a fixed chipset address as input and a different destination word array in fast memory, with loop counts of 3 or 1 entries.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `parse_module_and_init_audio`: Parses a loaded module file (checking for MKM or SNT magic), extracting 30 instrument entries with sample pointers, lengths, and pattern counts into a global table, then builds per-channel sample-offset tables and resolves packed nibble data in chip memory.
- `frag_lea_move_clr_bclr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 15 to the memory at an offset from a5, then clears the memory at an offset from a5 (4 times in a row), then copies 8192 to the memory at an offset from a5, then copies a location in the code to a fixed memory address, then clears bit 1 of a fixed memory address, then returns.
- `update_audio_parameters`: Increments a global counter by a step value and clamps it between zero and 64, then decrements a frame counter.
- `frag_tst_move_addi_rte`: Short code fragment that tests a fixed memory address, then copies 25 to a fixed memory address, then copies a location in the code to a fixed memory address, then copies 8192 to a fixed memory address, then adds 40 to a fixed memory address, then returns from the exception.
- `update_audio_registers`: Reads the CIAB interrupt control register, then copies four pairs of audio length and length-counter values from a table into the corresponding Custom chip AUD0 through AUD3 registers.
- `initialize_fragment_from_descriptor_2`: Reads a fragment type byte from offset 0 and an index from offset 1 of the descriptor in a6, then uses them to look up entries in a table via a0.
- `copy_record_fields_to_struct_2`: Reads a type byte from offset 0 and an index byte from offset 1 of the descriptor in a6, then indexes into a table via a0 using the type shifted left by 5 bits.
- `copy_record_fields_to_struct`: Stores a register value into two global offsets, computes a byte index shifted left by 7 from a structure byte at offset 3, indexes into a 32-byte record table using a decremented index from d0, copies fields including a word to offset 12 and a long to offset 6 of the destination structure in a4, conditionally stores a long to offsets 36 and 40 when a test word is nonzero, then branches to another routine.
- `copy_fields_from_source_record`: Copies a word from the source pointer in a0 into offset 12 of the structure in a4, then copies a long and a word between structures pointed to by a3 and a0.
- `copy_sprite_frame_data`: Reads a frame index from a6 offset 3, scales it by 128, and uses it to select a 32-byte entry from a table indexed via d0.
- `copy_fields_skip_two_then_store`: Advances the source pointer in a0 by two bytes, then copies a long and a word between structures pointed to by a3 and a0.
- `frag_subq_add_move_lsl_movea_bra`: Short code fragment that subtracts 1 from d1, then adds d1 to d1, then copies the memory at a4 to d0, then subtracts 1 from d0, then shifts d0 left by 5, then copies an indexed entry from a1 to a1, then copies an indexed entry from a1 to the memory at an offset from a4, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `initialize_fragment_from_descriptor`: Reads a fragment type byte from offset 0 of the descriptor in a6 and an index from offset 1, looks up a 32-byte entry in a table via a0, and copies fields (word at offset 12, long at offset 6, word at offset 10) into the structure in a4.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `clear_word_if_conditions_met`: If a byte at an offset of minus 5 from one pointer is not 1 and a byte at an offset of 1 from another pointer is not 0, it clears a word at offset 18 of a third structure.
- `frag_tst_beq_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to the memory at an offset from a4, then returns.
- `split_byte_into_nibbles`: If specific conditions are met, it clears a word at offset 18 of a structure and then splits a byte from offset 5 of another structure into two nibbles, storing them at offsets 24 and 25 if they are non-zero.
- `split_byte_and_copy_word`: If specific conditions are met, it clears a word at offset 18 of a structure, copies a word from offset 12 to offset 20 of that structure, and then splits a byte from offset 5 of another structure into two nibbles, storing them at offsets 30 and 31 if they are non-zero.
- `frag_move_cmpi_bls_moveq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with 64, then branches if the comparison was lower or same (unsigned), then loads 64 into d0, then copies d0 to the memory at an offset from a4, then returns.
- `frag_move_tst_bne_moveq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then tests d0, then branches if the last result was not zero, then loads 1 into d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_moveq_move_addi_addq_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then adds 63 to d0, then copies d0 to the memory at an offset from a2, then adds 1 to the memory at an offset from a2, then returns.
- `update_structure_pointer_from_flag`: Checks bit 7 of a byte at offset 3 of the structure in a6 after subtracting one; if set, it writes 128 to offset -1 of the structure in a2, computes a table-based long address by shifting and adding a base, stores it at offset 518 of a2, writes 63 to offset 526, and increments a word at offset 4.
- `configure_four_contexts`: Repeatedly configures four data structures by copying values, calling a subroutine, dispatching through a table, multiplying by a value from a2 and shifting right by 6 to store results at offsets 168, 184, 200 and 216 of the structure in a5.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_lsr_add_lea_jmp`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then shifts d0 right by 4, then adds d0 to d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `process_overflow_and_pointer`: Reads a word from offset 32 of the structure in a4; if nonzero, it looks up a byte from a table indexed by that value, adds it to the byte at offset 35, and stores the result back unless bit 7 is set.
- `frag_move_moveq_and_bne_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then loads 15 into d1, then masks d0 with d1, then branches if the last result was not zero, then returns.
- `advance_step_and_latch_entry`: Advances a step counter and, when it reaches the value passed in a data register, copies a table entry into the output pointer and sets a bit in a shared flag word.
- `load_table_data`: Loads a byte from offset 5 of a structure in a4, masks it with 15, loads a 16-bit value from offset 18 of the same structure, increments it, and compares it with the masked byte.
- `frag_move_moveq_and_addq_cmp_blt_clr_rt`: Short code fragment that copies the memory at an offset from a4 to d0, then loads 15 into d1, then masks d0 with d1, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then compares d1 with d0, then branches if the comparison was less, then clears the memory at an offset from a4 (2 times in a row), then returns.
- `search_table_for_value`: Returns immediately if the byte at offset 5 of the structure in a4 is zero.
- `frag_bsr_moveq_move_rts`: Short code fragment that calls another routine, then loads 0 into d2, then copies the memory at an offset from a4 to d2, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then calls another routine, then copies the memory at an offset from a4 to the memory at an offset from a4, then returns.
- `frag_moveq_move_bne`: Short code fragment that loads 0 into d2, then copies the memory at an offset from a4 to d2, then branches if the last result was not zero, then copies the memory at an offset from a4 to d2, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1.
- `update_stat_with_table_lookup`: Compares d0 against d1 (a limit), adjusting d0 by adding or subtracting d2 depending on sign, and clamps it to d1 if out of range.
- `clamp_value_within_range`: Reads the byte at offset 5 of the structure in a4 and uses its upper nibble to decide whether to add or subtract the lower nibble from the word at offset 12.
- `add_byte_step_capped_at_ceiling`: Adds the unsigned byte at offset 5 of a4 to the word at offset 2 of a4, limits that word to a maximum of 907, then stores it at offset 6 of the structure in a3 and returns.
- `subtract_clamp_and_copy_word`: Subtracts the byte at offset 5 of the structure in a4 from the word at offset 2 of that structure, raises the result to 108 if it is below that value, and copies it to offset 6 of the structure in a3.
- `frag_bsr_moveq_move_bra`: Short code fragment that calls another routine, then loads 0 into d0, then loads 0 into d1, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then jumps to another point in the code.
- `compute_signed_scaled_offset`: Reads a byte from offset 5 of the structure in a4, extracts two nibbles as scale factors (falling back to bytes at offsets 25 and 24 when a nibble is zero), and computes a scale word either from a table lookup or from offset 50 with sign-dependent bit manipulation.

### Freak Out (1993)(Zeret)[cr DLT].adf:Freakouttro.exe#unpacked

- `initialize_hardware_and_load_resources_2`: Loads the custom chip base into a5, saves interrupt-enable and DMA-control register values, writes specific values to those registers to mask interrupts and configure DMA, then calls several subroutines to run a timed loading sequence, open a graphics library, load character data, store split address pairs, initialize a fixed value table, set up audio playback, and reset audio DMA.
- `run_timed_loading_sequence`: Loads the chipset base into a5, tests bit 6 of CIAA_PRA to conditionally set a global flag to -1, then increments a frame counter and resets it every two ticks.
- `frag_move_lea_jsr_rte`: Short code fragment that copies 4660 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then copies 32 to the memory at an offset from a5, then returns from the exception.
- `initialize_graphics_library_2`: Calls exec.OpenLibrary with a library name string for graphics.library, stores a long from offset 38 of the returned library pointer into a global variable, then stores the address of that global into offset 128 of the structure in a5 and clears the word at offset 136.
- `load_character_data_from_table_2`: Iterates through a string to load character data from a global table into object structures.
- `store_split_address_pairs`: Loads two chip-memory addresses into a0 and splits each 32-bit address into high and low 16-bit halves, storing them as separate words at four consecutive global word slots starting at offset 1588.
- `initialize_fixed_value_table`: Writes a fixed sequence of fifty-two 32-bit values into a global memory region starting at the loaded base address, populating repeating groups of zeros followed by sentinel values (maximum positive and minimum negative integers) and two distinct data words per group.
- `increment_color_nibbles_2`: The routine walks two tables in parallel, comparing each byte from the first table with the corresponding 12-bit value in the second table.
- `decode_packed_nibble_table`: Loops over entries controlled by a counter in d3, reading a 16-bit source word from a0 and a 16-bit destination word from a1, comparing each of the three nibbles (bits 8-11, 4-7, 0-3) and conditionally subtracting offsets of 256, 16, or 1 when they differ, then writing the adjusted word back to the destination and advancing both pointers.
- `copy_color_data_blocks`: Calls a helper routine six times in sequence, each time setting a source pointer, destination pointer, and iteration count (either 3 or 1) to copy color data from multiple source tables at offsets 1328 through 1364 into corresponding destination tables starting at offset 1548.
- `copy_color_data_executable`: Calls a packed nibble table decoding helper six times, each time using the same chip-set source array at a fixed chipset address as input and a different destination word array in fast memory, with loop counts of 3 or 1 entries.
- `frag_moveq_bra_5`: Short code fragment that loads 0 into d7, then jumps to another point in the code.
- `initialize_audio_playback_system`: Parses audio channel descriptors from a global structure into a local table of 32 entries, builds chip-memory pointers for each sample, computes cumulative offsets, resolves interleave indices, fills a buffer with separator bytes from a length table, and configures DMA and interrupt registers for audio playback.
- `reset_audio_dma_interrupts`: Loads the custom chip base address into a5, sets DMA control to audio-only mode (value 15), clears all four audio channel volume registers, then sets interrupt enables to only the vertical blank bit.
- `frag_lea_move_add_cmpi_bls_bgt_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to d0, then adds d0 to the memory at a0, then compares the memory at a0 with 64, then branches if the comparison was lower or same (unsigned), then branches if the comparison was greater, then clears the memory at a0, then clears the memory at an offset from a0, then returns.
- `frag_move_clr_lea_subq_beq_bsr_rts`: Short code fragment that copies 64 to the memory at a0, then clears the memory at an offset from a0, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a2, then subtracts 1 from the memory at a2, then branches if the last result was zero, then calls another routine, then returns.
- `frag_cmpi_blt_bsr_bra`: Short code fragment that compares the memory at an offset from a2 with 1, then branches if the comparison was less, then calls another routine, then jumps to another point in the code.
- `update_four_sprite_animations_and_timer`: Processes four animation entries sequentially (bitmasks 1, 2, 4, 8), each time calling a function from a jump table indexed by a byte at offset 2 of successive entries in a data list pointed to by a6, then stores the returned word into offset 6 and a scaled value (multiplied by a factor from the structure in a2, shifted right by 6) into offset 8 of sprite structures at offsets 160, 176, 192, and 208 relative to a5.
- `advance_frame_counter_position`: Clears a word at offset 4 in the structure pointed to by a2, decrements a counter at offset 2 if nonzero, then adds 16 to a position value at offset 522.
- `frag_tst_move_addi_rte_2`: Short code fragment that tests a fixed memory address, then copies 25 to a fixed memory address, then copies a location in the code to a fixed memory address, then copies 8192 to a fixed memory address, then adds 40 to a fixed memory address, then returns from the exception.
- `load_audio_channel_registers`: Reads the CIA B interrupt control register twice (acknowledging interrupts), then copies four pairs of 32-bit audio sample lengths and 16-bit period values from a data table at offsets 0/4, 56/60, 112/116, and 168/172 into the corresponding custom chip audio length and period registers for channels 0 through 3.
- `initialize_entity_from_template_3`: Clears offset 14 of the entity structure in a4, then if d1 is nonzero copies fields from a template entry indexed by the entity type at offset 0 of the descriptor in a6 into the entity structure.
- `initialize_entity_from_template_2`: Stores a bitmask value into two global state words, then indexes a 32-byte-per-entry template table by a zero-based entity type index.
- `initialize_entity_from_template`: Clears offset 14 of the entity structure in a4, then if d1 is nonzero copies fields from a template entry indexed by the entity type at offset 0 of a4 (using a 32-byte stride), sets collision pointers when a flag is nonzero, and stores a linked-list pointer from a table in a1.
- `resolve_sprite_frame_source`: Reads two bytes from the sprite descriptor at offset 0 and 1 of the structure in a6, where the first byte is a frame index and the second is a sub-frame or direction value.
- `parse_sprite_entry_from_table`: Reads a 32-byte entry from a table indexed by d0, computes a pixel offset into the source bitmap using a row height from a structure in a6 shifted left by 7, and stores the resulting pointer and remaining width into the structure in a3.
- `copy_word_and_branch_on_zero`: Copies a word from the source at a0 to offset 12 of the structure in a4, stores a long from a0 into a3 and copies a word from offset 4 of that block.
- `process_sprite_frame_data`: Reads sprite frame data from a 32-byte entry indexed by a level counter, computes pixel dimensions scaled by 128, stores source pointer and width into the structure pointed to by a3, then populates fields at offsets 6, 10, 18, and 20 of the structure in a4.
- `copy_block_fields_after_skip`: Advances a0 by 2 bytes, then copies a long from a0 into a3 and a word from offset 4 of that block.
- `decrement_index_copy_word`: Decrements a 16-bit index in d1 by one, doubles it via an add of d1 to itself, then reads a 16-bit value from offset zero of the structure pointed to by a4 and decrements it by one.
- `parse_object_definition_entry`: Reads a definition entry pointed to by a6, where byte 0 is an object type index and byte 1 is a count of linked entries.
- `frag_tst_bne_clr_move_bra`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then clears the memory at an offset from a4 (2 times in a row), then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_bsr_moveq_move_add_lea_jmp`: Short code fragment that calls another routine, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `clear_word_if_conditions_met_2`: If a byte at an offset of minus 5 from one pointer is not 1 and a byte at an offset of 1 from another pointer is not 0, it clears a word at offset 18 of a third structure.
- `frag_tst_beq_move_rts_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to the memory at an offset from a4, then returns.
- `split_byte_into_nibbles_2`: If specific conditions are met, it clears a word at offset 18 of a structure and then splits a byte from offset 5 of another structure into two nibbles, storing them at offsets 24 and 25 if they are non-zero.
- `initialize_four_contexts_and_set_register`: Repeatedly configures four data structures at offsets 160, 176, 192, and 208 from a5 by copying a word from offset 12 of each descriptor into offset 54, calling a subroutine, dispatching through a jump table indexed by a byte at offset 4, multiplying the result by a hardware value and shifting right by 6, then storing the scaled result at offset 8 of each context.
- `increment_byte_with_wrap_check`: Loads a word from offset 32 of the structure in a4 and branches if it is zero.
- `toggle_byte_via_pointer`: Clears a byte through a pointer and, if a pointer through the pointer is non-null, computes a bounded pointer using a word offset and a limit pointer, stores the chosen pointer back, and toggles the byte at that pointer by adding -1.
- `frag_move_moveq_and_bne_rts_2`: Short code fragment that copies the memory at an offset from a4 to d0, then loads 15 into d1, then masks d0 with d1, then branches if the last result was not zero, then returns.
- `advance_step_and_latch_entry_2`: Advances a step counter and, when it reaches the value passed in a data register, copies a table entry into the output pointer and sets a bit in a shared flag word.
- `load_table_data_on_counter_match`: Loads a byte from offset 5 of the structure in a4, masks it with 15, increments the 16-bit value at offset 18, and compares them.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_move_lea_beq_cmpi_moveq_lsr_bra`: Short code fragment that copies the memory at a2 to d0, then loads the address of a location in the code into a1, then copies an indexed entry from a1 to d0, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then loads 0 into d0, then copies the memory at an offset from a4 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a3, then returns.
- `search_table_for_matching_entry`: Loads a byte from offset 5 of the structure in a4, masks with 15, doubles it, and uses it as an offset into a table pointer fetched via a word at offset 0 of a4.
- `frag_subq_move_rts`: Short code fragment that subtracts 2 from a0, then copies an indexed entry from a0 to the memory at an offset from a3, then returns.
- `frag_bsr_moveq_move_rts_2`: Short code fragment that calls another routine, then loads 0 into d2, then copies the memory at an offset from a4 to d2, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then calls another routine, then copies the memory at an offset from a4 to the memory at an offset from a4, then returns.
- `frag_cmp_bgt_blt_cmpi_beq_rts`: Short code fragment that compares d1 with d0, then branches if the comparison was greater, then branches if the comparison was less, then compares the memory at a2 with 1, then branches if the last result was zero, then returns.
- `clamp_value_and_store_fields`: Adds d2 to d0, then compares d0 with d1; if d0 is greater than d1 it branches away.
- `subtract_and_clamp_store_fields`: Subtracts d2 from d0, then compares d0 with d1; if d0 is less than d1 it branches away.
- `frag_move_tst_bne_cmpi_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a4 (2 times in a row), then tests the memory at an offset from a4, then branches if the last result was not zero, then copies d0 to the memory at an offset from a3, then compares the memory at a2 with 1, then branches if the last result was zero, then returns.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a4, then returns.
- `find_entry_and_store_to_offset_six`: Fetches a table pointer from a global table indexed by the word at offset 0 of a4, then loops up to 72 bytes comparing words against d0.
- `adjust_word_with_bounds_check`: Reads byte 5 of the structure in a4, shifts it right by 4 to get an upper nibble value in d1.
- `clamp_word_at_offset_twelve`: Masks d0 with 15, subtracts it from the word at offset 12 of the structure in a4, and tests bit 15 of the result.
- `frag_move_rts_3`: Short code fragment that copies d0 to the memory at an offset from a4 (2 times in a row), then returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a4 (2 times in a row), then returns.
- `add_byte_step_capped_at_ceiling_2`: Adds the unsigned byte at offset 5 of a4 to the word at offset 2 of a4, limits that word to a maximum of 907, then stores it at offset 6 of the structure in a3 and returns.
- `subtract_clamp_and_copy_word_2`: Subtracts the byte at offset 5 of the structure in a4 from the word at offset 2 of that structure, raises the result to 108 if it is below that value, and copies it to offset 6 of the structure in a3.
- `frag_bsr_moveq_move_bra_2`: Short code fragment that calls another routine, then loads 0 into d0, then loads 0 into d1, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then jumps to another point in the code.
- `frag_move_lsr_andi_beq_btst_bne_bra`: Short code fragment that copies the memory at an offset from a4 to d2, then shifts d2 right by 2, then masks d2 with 31, then copies the memory at an offset from a4 to d3, then branches if the last result was zero, then tests bit 0 of d3, then branches if the last result was not zero, then copies 255 to d3, then jumps to another point in the code.
- `frag_lsl_tst_bpl_move_sub_bra`: Short code fragment that shifts d2 left by 3, then tests the memory at an offset from a4, then branches if the last result was not negative, then copies 255 to d3, then subtracts d2 from d3, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies d2 to d3, then jumps to another point in the code.
- `frag_lea_moveq_move_mulu_lsr_tst_bmi_ad`: Short code fragment that loads the address of a location in the code into a0, then loads 0 into d3, then copies an indexed entry from a0 to d3, then multiplies d3 by d0 (unsigned), then shifts d3 right by 7, then copies the memory at an offset from a4 to d2, then tests the memory at an offset from a4, then branches if the last result was negative, then adds d3 to d2, then jumps to another point in the code.
- `subtracts_and_adds_shifted_byte`: Subtracts d3 from d2 and stores the 16-bit result at offset 6 of the structure in a3, then adds d1 shifted left by 2 to the byte at offset 19 of the structure in a4, then returns.
- `compute_scaled_displacement_from_flags`: Reads byte 5 of the structure in a4, extracting a lower nibble and upper nibble as multipliers, substituting bytes at offsets 31 and 30 when either nibble is zero.
- `frag_lsl_tst_bpl_move_sub_bra_2`: Short code fragment that shifts d2 left by 3, then tests the memory at an offset from a4, then branches if the last result was not negative, then copies 255 to d3, then subtracts d2 from d3, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies d2 to d3, then jumps to another point in the code.
- `compute_scaled_offset_and_store`: Looks up a byte from a table indexed by d2, multiplies it by d0, shifts right by 6 to produce a scaled value.
- `frag_sub_btst_beq_moveq_move_lsl_add_rt`: Short code fragment that subtracts d3 from d2, then tests bit 15 of d2, then branches if the last result was zero, then loads 0 into d2, then copies d2 to the memory at an offset from a4, then shifts d1 left by 2, then adds d1 to the memory at an offset from a4, then returns.
