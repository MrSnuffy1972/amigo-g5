# Game 2217 (tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02217). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802384 top-level bytes in 38 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 18 of 18 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 230 of 230 named (0 author symbols), 230 of 230 described (46 by rule, 104 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 26 of 26 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 26537 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7030 of 7030 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 357278 |
| code | 22640 |
| data | 1070353 |
| padding | 9585 |
| unused | 342528 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| More | 19 | 2321 | 79 |
| Assign | 2 | 435 | 7 |
| Dir | 2 | 716 | 14 |
| Lab | 1 | 2 | 1 |
| Execute | 2 | 117 | 2 |
| Copy | 2 | 1451 | 51 |
| Makedir | 2 | 211 | 4 |
| CD | 2 | 494 | 12 |
| EndIf | 1 | 2 | 1 |
| If | 2 | 413 | 15 |
| IconX | 12 | 806 | 37 |
| Disk-Validator | 1 | 10 | 2 |
| Disk-Validator | 1 | 10 | 2 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf:bootblock | 1 | 11 | 1 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf:pgame.BOLT (raw code file, load address unknown) | 1 | 0 | 0 |
| TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf:pgame.BOLT (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: file C/Type (header 2284 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: file C/EndCLI (header 696 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: file C/Echo (header 992 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: file TipOff.BOLT (header 154282 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: file S/paranoimia (header 6920 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: file S/startup-sequence (header 190 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: file S/text2 (header 518 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: file bb (header 169756 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: file sound.BOLT (header 70058 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: file tdat (header 12544 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: file Fluff.BOLT (header 373824 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: file seas (header 21948 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- runtime segment an address: 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf:pgame.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf:pgame.BOLT: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 5-8 (bytes 2560-4608) outside the filesystem hold data, not code (opcode density 0.047, entropy 6.27)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 220-224 (bytes 112640-115200) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.92)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 231-351 (bytes 118272-180224) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.88)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 360-362 (bytes 184320-185856) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.88)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 462-467 (bytes 236544-239616) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.57)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 473-780 (bytes 242176-399872) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.27)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 810-811 (bytes 414720-415744) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.94)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 814-814 (bytes 416768-417280) outside the filesystem hold data, not code (opcode density 0.016, entropy 3.47)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 826-827 (bytes 422912-423936) outside the filesystem hold data, not code (opcode density 0.039, entropy 5.74)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 834-835 (bytes 427008-428032) outside the filesystem hold data, not code (opcode density 0.057, entropy 5.73)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 863-865 (bytes 441856-443392) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.82)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 888-888 (bytes 454656-455168) outside the filesystem hold data, not code (opcode density 0.016, entropy 6.45)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 892-892 (bytes 456704-457216) outside the filesystem hold data, not code (opcode density 0.016, entropy 6.48)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 896-896 (bytes 458752-459264) outside the filesystem hold data, not code (opcode density 0.031, entropy 6.10)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 924-924 (bytes 473088-473600) outside the filesystem hold data, not code (opcode density 0.012, entropy 4.54)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 946-946 (bytes 484352-484864) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.76)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 968-978 (bytes 495616-501248) outside the filesystem hold data, not code (opcode density 0.001, entropy 7.07)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 996-996 (bytes 509952-510464) outside the filesystem hold data, not code (opcode density 0.027, entropy 5.32)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 1006-1006 (bytes 515072-515584) outside the filesystem hold data, not code (opcode density 0.031, entropy 6.84)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 1008-1008 (bytes 516096-516608) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.75)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 1397-1402 (bytes 715264-718336) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.30)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 1 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf: blocks 1408-1759 (bytes 720896-901120) outside the filesystem hold data, not code (opcode density 0.037, entropy 6.43)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 2-472 (bytes 1024-242176) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.91)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 893-893 (bytes 457216-457728) outside the filesystem hold data, not code (opcode density 0.039, entropy 6.62)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 927-934 (bytes 474624-478720) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.01)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 936-936 (bytes 479232-479744) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.16)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 940-940 (bytes 481280-481792) outside the filesystem hold data, not code (opcode density 0.020, entropy 7.17)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 1309-1318 (bytes 670208-675328) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.84)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 1320-1363 (bytes 675840-698368) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.27)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 1367-1374 (bytes 699904-704000) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.47)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 1463-1471 (bytes 749056-753664) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.41)
- tv sports basketball (1990)(cinemaware)[cr pna][v saddam-saddam ii](disk 2 of 2)/TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf: blocks 1474-1759 (bytes 754688-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.26)
- 2 never-loaded region(s), 26537 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 3072 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### More

- `start_program_open_libraries`: Program entry that opens the DOS and Exec library calls, finds the current task, allocates memory and waits for a port message.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `load_and_initialize_file_data`: Parses a file header to populate a structure with metadata and then loads associated data into memory.
- `iterate_table_with_function`: Iterates through a table of four values, passing a pointer from a structure and each value from the table to another routine.
- `validate_input_buffer`: Calls another routine twice with arguments derived from an input pointer and then scans a range of bytes to check if they fall within certain allowed ranges.
- `allocate_absolute_memory_block`: Calls the Exec absolute-address allocation stub and a library vector at offset minus 306, plus five unnamed routines.
- `dispatch_conditional_callback_chain`: Checks if a longword at offset 96 of a structure pointed to by a2 is greater than zero; if so, it calls a routine via a data pointer and then calls a rescheduling routine.
- `show_pager_help_prompt`: Handles pager messages, including a find-previous-page status, a press-h-for-help prompt, a can't-reopen-file error and an editor lookup through the ENV:EDITOR variable.
- `initialize_entity_state`: Sets a 32-bit field at offset 60 and a 16-bit field at offset 94 of a structure to specific values, calls another routine with a pointer from offset 52, calls itself recursively if offset 116 is not 4096 and offset 120 is non-zero, and enters a loop that calls another routine while certain conditions regarding offset 60, offset 8 of a pointed-to structure, and offset 94 are met.
- `update_entity_and_increment_counter`: Calls another routine twice with arguments derived from the input pointer, stores the second result into a field of the pointed-to structure, and if a flag field at offset 4 is zero it increments a short located at an offset from a pointer stored in the structure.
- `parse_buffer_content`: Uses another routine to check a buffer, updates a size field, and scans for a newline or form-feed character while potentially modifying a flag or string content.
- `process_entity_list`: Determines a loop limit based on fields in a passed structure and iterates to call another routine using a pointer to a table and a global variable; it also recursively calls itself, calls another routine with a pointer to a stack buffer, and calls a library routine to reschedule.
- `handle_search_loop`: Uses a flag in an argument block to select a global variable and repeatedly calls another routine, updating a counter and looping while a search result is zero.
- `initialize_handler`: Calls another routine with zero, then with a parameter, then with a pointer from offset 16 of a structure, a global variable, and a parameter, conditionally calls another routine with the same arguments but without the parameter, calls another routine with two arguments, calls another routine with a constant, calls another routine with a parameter, and returns the result of the call involving two arguments.
- `check_flag_and_call`: Calls another routine with two arguments, then checks a short value at an offset from a pointer and conditionally calls another routine with one argument.
- `draw_scroll_window_bounds`: The routine calls a drawing routine using a pointer and a certain value, then calls another routine using a value or offset from a pointer-based structure.
- `draw_text_window_range`: The routine calls a drawing routine with a fixed or zeroed argument, then calls another routine with a decremented value derived from a pointer-based structure.
- `draw_text_line`: Uses a handler pointer to call drawing primitives while iterating over a text buffer, tracking line count and stopping if a certain character or flag is encountered.
- `wrap_two_unnamed_calls`: A 12-instruction routine whose address is taken by a PC-relative load, called by four unnamed routines, that makes two unnamed calls.
- `wrap_single_unnamed_call`: A 12-instruction routine called by four unnamed routines that makes one unnamed call.
- `dispatch_by_flag`: Selects two pointers based on a flag in a parameter block and calls another routine using either a global variable or a table entry.
- `dispatch_handler_by_flag`: Reads a flag from a parameter block and calls another routine with either three references to a global variable or a value from a table entry.
- `clamp_negative_result`: The routine calls another routine twice with the same first argument and different third arguments, then clamps a negative return value to zero before returning it.
- `consume_from_buffer`: Checks a size field in a structure and, if a certain condition or partial way is met, updates several offset or remaining size fields and calls another routine with a pointer derived from the structure.
- `recursively_process_buffer_segments`: If a field at offset 120 is non-zero and a field at offset 116 is not 4096, it calls itself recursively with a pointer into the structure and a size from offset 120.
- `update_scroll_window`: Calculates a target position based on provided offsets and compares it against the current window bounds.
- `read_line_from_buffer`: Repeatedly calls another routine to read bytes from a source buffer into a destination buffer, stopping at a newline or a fixed limit, and appends a null terminator.
- `stub_short_routine_no_calls`: A six-instruction routine called by one unnamed routine with no listed calls.
- `convert_string_to_uppercase`: Iterates through a null-terminated string and converts any lowercase ASCII letters to uppercase by subtracting a constant.
- `parse_signed_decimal`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
- `invoke_library_function_276`: A 15-instruction routine called by three unnamed routines that calls a library function at offset 276.
- `enable_and_call_library_vectors`: An 81-instruction routine called by four unnamed routines that calls the Exec exit-interrupt and enable stubs, library functions at offsets 132, 138, 210 and 414, and six unnamed routines.
- `invoke_library_vector_294`: A 19-instruction routine called by three unnamed routines that calls a library function at offset 294 and one unnamed routine.
- `call_three_library_vectors`: A 37-instruction routine called by one unnamed routine that calls library functions at offsets 198, 210 and 294 and one unnamed routine.
- `call_five_library_vectors`: A 62-instruction routine called by two unnamed routines that calls library functions at offsets 198, 210, 366, 372 and 384, and two unnamed routines.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_switch`: Library stub: loads its arguments and the exec library base, calls Switch and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_alloc_abs`: Library stub: loads its arguments and the exec library base, calls AllocAbs and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_306`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_624`: Library stub: loads a library base from a global variable and calls the library function at offset minus 624 of that base, returning its result to the caller.
- `forward_common_call_stub`: A 10-instruction routine called by nine unnamed routines that makes one unnamed call and nothing else.
- `schedule_task_and_return`: A 19-instruction routine called by five unnamed routines that calls the Exec schedule stub and one unnamed routine.
- `format_text_and_reschedule`: A 22-instruction routine called by one unnamed routine that calls the Exec RawDoFmt text formatting function, the reschedule stub and a tiny routine.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `modular_inverse_32bit`: The routine performs a 32-bit modular reduction or a 16-bit modulo operation depending on the size of an input value, using repeated doubling and subtraction, and returns a combined 32-bit result.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `forward_single_unnamed_call`: A six-instruction routine that makes one unnamed call and has no other listed behaviour.
- `call_helper_return_register`: Pushes a data register onto the stack, shifts two data registers for a helper, calls that helper, moves the helper's result into a data register, restores the saved register, and returns.
- `negate_result_on_flag`: Handles the signs of two values, calls a helper, and negates the result when the flag the helper leaves in an address register is nonzero before returning.
- `relay_call_two_callers`: A 19-instruction routine called by two unnamed routines that makes one unnamed call.
- `format_message_with_rawdofmt`: A nine-instruction routine that calls the Exec RawDoFmt text formatting function and one unnamed routine.
- `stub_two_instruction_return`: A two-instruction routine called by one unnamed routine with no listed calls, so it has no behaviour to recover.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `allocate_message_entry`: Attempts to allocate a message buffer, and if successful, populates several fields of that buffer with parameters and a value from another routine before dispatching it.
- `delete_port`: Removes the port from a global list if a specific field is non-zero, sets status fields to indicate deletion, frees the associated signal bit, and releases the memory block.
- `compare_strings_with_wrap`: Compares two null-terminated strings byte by byte, skipping the check if the first string contains a newline character.
- `stub_brief_routine_single_caller`: A six-instruction routine called by one unnamed routine with no listed calls.

### Assign

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `stub_forward_call_only`: A two-instruction routine that makes one unnamed call and nothing else.
- `update_entity_spatial_data`: Calculates and stores new coordinate offsets in a structure, clears two status fields, and calls update_entity_state_and_linked_list.
- `update_entity_state_and_linked_list`: Updates an entity's state by calling another routine with various parameters, manages a linked list by traversing and modifying pointers, and performs conditional updates to structure offsets based on comparison results.
- `update_entity_state_and_index`: Retrieves an index from a table, calls another routine, and if the index is zero, updates a structure's pointer and checks specific flags to potentially update a value at offset 476 in a structure with the constant 20.
- `update_entity_linked_list_and_state`: Swaps two indices in a table, performs a series of conditional calls to another routine, and manages a linked list by updating pointers and shifting elements.
- `update_and_execute_state`: Updates several values in a structure pointed to by a1 using offsets derived from a1 and a0, performs multiple conditional calls to a routine in a5 with varying parameters, and finally jumps to a routine in a6.

### Dir

- `initialize_library_access`: This routine calls a routine that opens libraries, finds a task, and allocates memory, and is also called by a forward call stub.
- `execute_relative_jump`: This routine consists of two instructions and is called by a routine that opens libraries and manages tasks.
- `select_direction_entry_slot`: Clears offset 12 of the structure in a1, computes a value from d2 shifted left by two minus one and stores it at offset 16.
- `frag_addq_move_cmp_bge_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then loads 255 into d1, then jumps to the address in a6.
- `process_direction_entry`: Stores bytes from offsets 11 and 15 of the structure in a1 into a buffer indexed by offset 0 times four, calls a routine via pointer at offset 216 of a global base with command 32, then branches on whether the result equals 10 or -1.
- `initialize_entity_state_and_loop_entities`: Initializes several fields in a structure pointed to by a1, including setting a value at offset 224 to 0 and offset 244 to a fixed address, then enters a loop that checks flags in a structure pointed to by piVar4 and performs conditional updates and calls to other routines.
- `update_entity_data`: Tests a longword at offset 332 of a structure in a1; if it is zero, it branches to another location, otherwise it loads three longwords from offsets 86, 48, and 8 of the structure into d1, d2, and d3, loads the constant 368 into d0, calculates a new address in a4, calls a routine through a pointer in a5, stores the value from d1 into offset 320 of the structure in a1, and branches to another routine.
- `clear_entity_flag_if_set`: Tests a longword at offset 320 of a structure in a1; if non-zero, it clears that longword and branches to another routine, otherwise it branches to another routine.
- `update_entity_state_and_attributes`: Fetches a value from offset 8 of a structure, stores it at offset 320 of the same structure, and if the value is non-zero, performs three consecutive calls to a subroutine using specific offsets from a pointer in a second structure.
- `update_player_attribute_and_state`: Checks a value in a table at offset 120 of a structure; if it equals 2, it calls several subroutines to update various fields in a structure, including decrementing a byte in a table and updating a global variable with a value from a structure.
- `update_game_state_and_call_subroutines`: Checks a value in a table at offset 120 of a structure; if it equals 2, it calls several subroutines to update various fields in a structure, including storing a byte from a table into offset 360 and updating offsets 356, 340, 328, and 363 using values derived from the structure and table lookups.
- `process_entity_list_and_update_counters`: Checks if specific flags in a structure are zero and if a pointer in another structure is non-zero, then performs a series of calls to a routine via a pointer.
- `calculate_scaled_offset_and_call`: Adds a longword from an offset of 88 in a structure to a register, shifts the result right by two bits, and calls a routine using a pointer from an offset of 296 in another structure with a constant value in d0.
- `assign_and_jump`: Calls a routine in a5 twice with different parameters, and if the second call returns zero, sets a longword at offset 620 of the structure in a2 to 20 and sets a longword at offset 612 of the structure in a2 to a value from a1, then jumps to a routine in a6.

### Lab

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### Execute

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `modify_instruction_operand`: updates an instruction or a piece of code by modifying its immediate value or target address.

### Copy

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `modify_instruction_operand_2`: updates an instruction or operand via a relative or direct memory reference.
- `update_structure_and_fetch_table_byte`: Calculates a value based on a pointer in a1, stores it in a structure at offset 12, and clears several fields in a structure at offset 532 and 680.
- `extract_event_data_pair`: Calculates an index into a table using a value from a structure, retrieves a pointer from that table, and then fetches two consecutive bytes from the memory location pointed to by that retrieved pointer to store them in a structure.
- `execute_dual_parameter_calls`: Calculates a value by adding one to a longword at offset 508 of a structure in a1, then calls another routine with this value in d1 and a pointer from offset 536 of a4 in a4.
- `update_structure_pointer_and_call_handler`: Adds a value from a structure offset to a register, then calls a routine using a pointer from a second structure.
- `dispatch_event_type_handler`: Compares a value loaded from offset 544 of a structure in a1 against several constants and branches to specific handlers if the value matches 35, 37, 40, or 124; otherwise, it branches to a default location.
- `increment_counter_and_validate_table`: Increments a longword in a global variable, compares it to a value in a structure, and if the value is smaller, fetches a byte from a table using a scaled offset from another structure member.
- `branch_on_offset_test`: Tests a longword at offset 684 of a2 and branches to another routine if it is not zero; otherwise, it sets d1 to 0 and jumps to the address stored in a6.
- `process_input_sequence_table`: Increments a counter in a structure and reads a byte from a table using an index derived from multiple offsets, storing the result in another structure.
- `branch_to_offset_20c`: Performs a short branch to a relative offset.
- `fetch_and_compare_byte`: Fetches a byte from a table using an index calculated from a structure in a1 and compares it to a value in a structure in a2; if they match, it fetches another byte from a different table and calls another routine.
- `validate_input_byte_constant`: Loads a longword from offset 552 of a structure in a1 and compares it against a series of specific constant values, branching to different locations depending on whether the value matches 35, 37, 39, 40, 63, or 124.
- `branch_with_addition`: Adds a longword from offset 352 of a structure in a1 to d1 and branches to another routine.
- `branch_to_offset`: Performs a short branch to a different location.
- `store_constant_to_structure`: Tests a longword in d1 and, if it is non-zero, stores the value negative one into a longword at offset 720 of the structure in a2, then branches to another routine.
- `compare_and_copy_loop`: Copies a longword from offset 684 of a2 to offset 4 of a1, then enters a loop that compares a value from a table in a0 with a value from a1, and if they are not equal, copies a longword to a table location.
- `increment_and_copy_longword`: Increments a longword at offset 2ac of the structure in a2, calculates an offset using a value from offset 2a8 of a2, and copies a longword from a1 to the calculated destination in a0 before jumping to a routine in a6.
- `compare_and_set_byte`: Compares a longword from offset 708 of a2 with a longword from offset 704 of a2, and if the first is not greater, sets offset 700 of a2 to negative one and branches.
- `increment_and_copy_byte`: Increments a longword at offset 2c0 of the structure in a2, calculates an offset using a value from offset 2b4 of a2, and copies a byte from a0 to offset 2bc of the structure in a2 before jumping to a routine in a6.
- `call_helper_if_match`: Compares a longword at offset 2bc of the structure in a2 with 39, and if they are equal, calls a routine in a5 twice with d0 set to 12, then jumps to a routine in a6.
- `copy_and_dispatch_routine`: Copies a longword from offset 704 of the structure in a2 to offset 4 of a1, copies a longword from offset 700 of the structure in a2 to offset 0 of a1, and calls a routine using a pointer in a5.
- `set_mask_and_jump`: Sets a longword at offset 2c8 of the structure in a2 to negative one and then jumps to a routine in a6 after moving a value from a1 into d1.
- `call_helper_twice_and_jump`: Calls a routine in a5 twice with different d0 values and a4 offsets, then jumps to a routine in a6.
- `execute_conditional_logic`: Calls another routine with a pointer offset by 132 from a4, updates a long value from a pointer into a1, and if a value at offset 700 of a2 is not 41, writes -1 to offset 712 of a2 before calling another routine and jumping to a location in a6.
- `dispatch_by_id`: Compares a longword from offset 4 of a1 against several constants and branches to different routines or sets offset 712 of a2 to negative one based on the match.
- `execute_conditional_subroutine`: Clears a longword at offset 4 of a structure in a1, calls a subroutine using a pointer from a4 minus 132, stores the result in offset 8 of a1, and then performs a second call using a pointer from a4 plus 176 if a longword at offset 700 of a2 matches specific values.
- `update_table_and_call`: Calculates an offset by adding a longword from a1 to a bit-shifted longword from offset 728 of the structure in a2, stores a byte from offset 707 of the structure in a2 into a table at the calculated offset, copies a longword from offset 704 of the structure in a2 to the address in a1, and calls a routine using a pointer in a5.
- `call_with_parameters`: Loads a longword from offset 704 of a2 and a longword from offset 8 of a1 into d2 and d1, then calls a routine using a pointer from a4 plus an offset of 128.
- `branch_immediately`: Performs a no-operation and branches to another routine.
- `swap_bytes_in_loop`: Enters a loop that reads a byte from a table at an offset calculated from a1 and a2, stores it in offset 8 of a1, then writes a byte from offset 7 of a1 back to the table at the same offset, updating a1 with the value from offset 8 until a1 is zero.
- `store_d1_and_jump`: Stores a longword from d1 into offset 8 of a1 and, if d1 is non-zero, branches to another routine; otherwise, it moves d2 into d1 and jumps to the address in a6.
- `branch_to_another_routine`: Performs a short branch to another routine.
- `copy_bytes_until_zero`: Enters a loop that reads a byte from a table at an offset calculated from a1 and a2, stores it in a1, and continues if the byte is not zero, then finally writes a byte from offset 7 of a1 back to the table at the calculated offset.
- `clear_and_fill_table`: Clears several longwords in a structure in a2, copies a byte from a table in a0 to offset 716 of a2 and offset 8 of a1, then enters a loop that writes zero to a table in a0.
- `perform_multiple_calls`: Calls another routine three times with different offsets of a4 and different d0 values, then performs a bitwise NOT on a value from offset 712 of a2 and jumps to a location in a6.
- `copy_and_add_to_table`: Reads two bytes from a table in a0, stores them in a1, and enters a loop that copies bytes from the table to another location before adding two bytes and storing the result in the table.
- `add_and_store_byte`: Adds a byte from offset 8 of a1 to a byte from offset 12 of a1, then stores the result in a table at an offset in a0 calculated by shifting the value at offset 4 of a1 left by two.
- `process_table_elements`: Copies a byte from a table to a location in a0, then enters a loop that calls another routine and writes a byte from d1 into a table at an offset calculated from a1 and a2, incrementing a value in a1 until a comparison with offset 8 of a1 fails.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `update_structure_pointers_2`: Calls a routine using a pointer from offset 284 of a2, and if the result is not zero, writes a longword from offset 604 of a2 into a table in a0 and updates offset 604 of a2.
- `update_structure_pointers`: Writes a long value from offset 27c of a2 into a table at an offset in a0 calculated from offset 4 of a1, then writes the value from offset 4 of a1 into the table at the calculated offset, and finally stores the value from offset 4 of a1 into offset 27c of a2.
- `allocate_copy_structure_slot`: Calls a routine via pointer at offset 432 of a global base with command 20, stores the result at offset 8 of the structure in a1, and branches to an alternate path if zero.
- `frag_moveq_jmp`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_tst_beq_lsl_bra`: Short code fragment that loads 255 into d4, then copies d4 to the memory at an offset from a1, then tests d3, then branches if the last result was zero, then copies d3 to d5, then shifts d5 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then copies d3 to the memory at an offset from a1, then jumps to another point in the code.
- `initialize_copy_object_fully`: Calls multiple routines via pointers from a global base table using commands 36, 24, 28, 32, and 130 to allocate and initialize numerous fields of the structure in a1 at offsets 12 through 60.
- `allocate_copy_from_global_index_3`: Calls another routine via the pointer at offset 296 of a2 with an address derived from offset 316 of a4 and the value at offset 4 of a1, then calls one unnamed routine.
- `check_type_byte_and_branch`: Tests the long at offset 632 of a2 and branches away if zero.
- `allocate_copy_from_global_index_2`: Computes a long-word count by right-shifting the value at offset 296 of a4 by two, stores it at offset 20 of a1, and clears the long at offset 52 of a1.
- `allocate_copy_from_global_index`: Calls a routine via pointer at offset 296 of a2 with an address derived from offset 316 of a4 and the value at offset 4 of a1.
- `allocate_single_copy_entry`: Calls a routine via pointer at offset 28 of a4 with the value from offset 4 of a1 as input and stores the result at offset 12.

### Makedir

- `find_max_and_prepare_buffer_4`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `execute_stub_call`: A two-instruction routine that is called by the program entry routine.
- `update_structure_offsets`: Updates a value in a structure by adding a pointer to it and shifting it right by two, clears offsets 208 and 212 of a structure in a1, and performs a series of calls to update offsets 212 and 208 based on results from a5.
- `execute_sequence_of_calls`: Performs a series of calls to another routine with various d0 and a4 values, updating offsets 216, 212, 208, and 216 of a1 based on the results, and performs conditional logic based on the value at offset 216 of a1.

### CD

- `initialize_program_environment_2`: This entry-point routine performs initial system setup, including opening required libraries and allocating memory via port messages.
- `initialize_program_execution_2`: This routine contains two instructions and is called during the initial opening of system libraries.
- `initialize_and_update_object_metadata`: Updates a bit in a byte via a pointer, calculates and stores several word-aligned offsets into a structure pointed to by a1, and performs a series of calls to another routine to update various fields in a structure pointed to by a2 based on conditional checks of table values.
- `process_indexed_data`: Calls a routine using an offset from a4, then checks a value in a table using an index from a1; if that value is non-zero, it calls another routine to update offset 608 of a2 and potentially performs further calls to update offset 608 and offset 20 of a1.
- `handle_complex_data_updates`: Calls another routine with various parameters, updates offset 440 of a1, performs several calls to another routine using values from a1 and a2, and conditionally updates a value in a table and offset 600 of a2.
- `initialize_cd_from_parent_chain_2`: If the long in d4 is nonzero it branches away; otherwise it stores a zero byte into the buffer in a0 at an index computed from d2 shifted left by two, decrements the word at offset 8 of a1, and compares the long at offset 0 of a1 to zero.
- `initialize_cd_from_parent_chain`: Copies the value at offset 0 of a1 into offset 12, then if nonzero branches to another routine.
- `initialize_cd_structure_fields`: Calls routines via pointers at offsets 140 and 40 of a global base with commands 28 and 32, storing results at offsets 16 and 20.
- `frag_move_moveq_movea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 48 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `validate_cd_entry_availability`: Calls a routine via pointer at offset -84 of a4 with command 48 using the value at offset 0 of a1.
- `copy_bytes_between_buffers`: Reads a byte from a buffer at an index formed by offset 4 of a1 shifted left by two plus the value at offset 32, compares it to 58, and if not equal increments offset 32 and writes byte 47 there.
- `frag_move_lsl_moveq_add_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then adds the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies d2 to an indexed entry from a0, then loads 255 into d1, then jumps to the address in a6.

### EndIf

- `stub_two_instruction_entry`: A two-instruction program entry in a utility file with no listed calls or references.

### If

- `initialize_program_environment_3`: This routine serves as the initial entry point that opens required libraries, identifies the current task, and manages memory allocation and port message waiting.
- `execute_instruction_pair`: performs two instructions called via a relative or absolute pointer.
- `update_entity_state_and_attributes_2`: Updates a structure by clearing several fields and calculating a new value based on a register, then performs a series of conditional checks against a table to update various offsets in the structure based on character matches and non-zero values found in an entity data table.
- `evaluate_bitmask_threshold`: Copies a longword from a1 to d1, shifts d1 left by 2, and tests a bit in a table at offset 8 of a0 using the shifted value.
- `test_table_bit_and_compare`: Copies a longword from a1 to d1, shifts d1 left by 2, and tests a bit in a table at offset 12 of a0 using the shifted value.
- `update_entity_event_chain`: Updates a chain of pointers within a structure by fetching values from a table based on indices stored in the structure and compares specific bytes in that table to the value 36.
- `process_entity_event_chain`: Calls a routine using parameters from a structure in a1 and a2, then checks a table at offset 20 of a0 using a value from a1 to determine if a bit is set.
- `branch_to_offset_2`: Returns immediately by performing a short branch to a relative offset.
- `check_status_and_compare`: Copies a longword from a1 to d1, shifts d1 left by 2, and tests a bit in a table at offset 24 of a0 using the shifted value.
- `dispatch_entity_event_callback`: Checks a bit in a table using an index from a pointer in a1 and, if set, calls process_entity_event_callback with a constant value of 404 and updates a1.
- `evaluate_entity_status_flag`: Compares a longword at offset 390 of the structure in a1 with one, then checks if that longword is zero; if it is not zero and not equal to one, it loads negative one into d1 and branches to another routine, otherwise it branches to another routine.
- `process_entity_event_callback`: Checks a table using an index from a pointer in a1 to see if a bit is set; if so, it calls a routine with a constant value of 404, updates a longword at offset 360 of the structure in a1 with the result, and if that result is non-zero, calls another routine with a constant value of 408 and returns -1.
- `update_bitmask_status`: Sets a longword at offset 328 of a1 to zero, checks a bit in a table using a value from a1 shifted left by 2, and if that bit is zero, clears offset 364 of a1, sets offset 600 of a2 to 10, and calls a subroutine using a pointer from a4.
- `synchronize_bitmask_values`: Enters a loop that calls a routine and stores the result in offset 600 of a2, then performs several calls to update offset 360 of a1 and various offsets of a1 based on bitwise operations and comparisons of values retrieved from a2 and a1.
- `poll_and_update_bitmask`: Enters a loop that calls a routine and stores the result in offset 600 of a structure in a2, repeating until the result is neither 10 nor -1.

### IconX

- `open_libraries_and_wait_port`: A 132-instruction program entry that opens the DOS and Exec libraries, finds the current task, allocates memory and waits for a message port.
- `release_libraries_and_memory_2`: Closes a DOS file and a library, frees allocated memory and replies to a message port while the task is protected.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start by checking a parameter and a byte in a structure, then proceeds to allocate memory, parse decimal values, and perform various library calls including icon and exec functions.
- `build_wait_and_endcli_command`: Builds a command string from a template and the given name, including a wait command with a long timeout and an endcli redirected to NIL, after checking whether the name starts with a dot.
- `install_library_functions`: Creates and installs a library from a descriptor: it makes the library structure, sets up its function table, and returns the result.
- `scan_ram_entries_for_names`: Allocates a buffer, walks a linked list of entries, copies entries with name bytes above 31 into the buffer using various helper routines, performs string replacements, and returns a value.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `stub_short_routine_four_callers`: A seven-instruction routine called by four unnamed routines with no listed calls.
- `stub_short_routine_two_callers`: A six-instruction routine called by two unnamed routines with no listed calls.
- `forward_call_three_callers`: An 11-instruction routine called by three unnamed routines that makes one unnamed call.
- `parse_signed_decimal_2`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
- `call_supervisor_stub`: A six-instruction Exec library stub that loads its arguments and the library base, calls the Supervisor function and returns its result.
- `call_exit_intr_stub`: A six-instruction Exec library stub that loads its arguments and the library base, calls the interrupt-exit function and returns its result.
- `call_schedule_stub`: A six-instruction Exec library stub that loads its arguments and the library base, calls the Schedule function and returns its result.
- `call_reschedule_stub`: A six-instruction Exec library stub that loads its arguments and the library base, calls the Reschedule function and returns its result.
- `call_dispatch_stub`: A five-instruction Exec library stub that loads its arguments and the library base, calls the Dispatch function and returns its result.
- `call_exception_stub`: A six-instruction Exec library stub that loads its arguments and the library base, calls the Exception function and returns its result.
- `call_make_library`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_enable_stub`: A six-instruction Exec library stub that loads its arguments and the library base, calls the Enable function and returns its result.
- `call_alloc_mem_stub`: A six-instruction Exec library stub that loads its arguments and the library base, calls the AllocMem function and returns its result.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_alloc_entry_stub`: A six-instruction Exec library stub that loads its arguments and the library base, calls the AllocEntry function and returns its result.
- `forward_call_single_caller`: A 10-instruction routine called by one unnamed routine that makes one unnamed call.
- `invoke_library_vector_198_stub`: A six-instruction stub that calls a library function at offset minus 198 from a library base and returns its result.
- `invoke_library_vector_210_stub`: A seven-instruction stub that calls a library function at offset minus 210 from a library base and returns its result.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `invoke_library_vector_414_stub`: A six-instruction stub that calls a library function at offset minus 414 from a library base and returns its result.
- `invoke_library_vector_552_stub`: A seven-instruction stub that calls a library function at offset minus 552 from a library base and returns its result.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `return_immediately_stub`: A two-instruction routine that returns at once with no listed calls.
- `format_message_with_rawdofmt_2`: A nine-instruction routine that calls the Exec RawDoFmt text formatting function and one unnamed routine.
- `load_address_relative`: This routine performs a relative load or address calculation using a single instruction.

### Disk-Validator

- `forward_call_nine_instructions`: A nine-instruction routine that makes one unnamed call and has no other listed behaviour.
- `stub_single_instruction_return`: A single-instruction routine reached from a tiny exclusive-or return routine.

### Disk-Validator

- `call_return_stub`: This routine executes a single instruction that calls another routine which immediately returns.
- `tiny_subq`: Small routine of 1 instruction that subtracts 1 from d5.

### TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### TV Sports Basketball (1990)(Cinemaware)[cr PNA][v Saddam-Saddam II](Disk 2 of 2).adf:bootblock

- `call_dos_library_function`: A ten-instruction routine that refers to the DOS library name and calls a library function at offset minus 96 from a library base.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_pointer_then_hang`: Calls a code pointer four times in a row, then loops forever without returning.
