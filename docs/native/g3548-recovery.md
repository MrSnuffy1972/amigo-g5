# Game 3548 (eskadra (1996)(lk avalon)(pl)[b]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03548). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802680 top-level bytes in 72 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 31 of 31 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 405 of 405 named (0 author symbols), 405 of 405 described (141 by rule, 200 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 738 of 738 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 13410 of 13410 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 64369 |
| code | 42510 |
| data | 1149602 |
| padding | 14231 |
| unused | 531968 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Eskadra (1996)(LK Avalon)(Pl)[b](Disk 1 of 2).adf:cORRUPt_dId_iT | 1 | 57 | 7 |
| MultiView | 5 | 5374 | 123 |
| Else | 2 | 192 | 2 |
| Avail | 11 | 376 | 12 |
| PLFonts | 1 | 45 | 3 |
| Path | 2 | 117 | 2 |
| KickMem | 1 | 13 | 1 |
| Assign | 1 | 938 | 7 |
| EndCLI | 2 | 208 | 6 |
| Dir | 2 | 903 | 42 |
| Cls | 3 | 19 | 1 |
| Execute | 1 | 1182 | 33 |
| CD | 2 | 494 | 15 |
| EndIf | 1 | 2 | 1 |
| If | 2 | 480 | 17 |
| IconX | 2 | 404 | 8 |
| LoadWB | 2 | 302 | 4 |
| All | 1 | 205 | 10 |
| 9e | 1 | 2 | 1 |
| 8 | 1 | 2 | 1 |
| Eskadra (1996)(LK Avalon)(Pl)[b](Disk 1 of 2).adf:Installer | 2 | 694 | 32 |
| diskfont.library | 15 | 1040 | 61 |
| Eskadra (1996)(LK Avalon)(Pl)[b](Disk 1 of 2).adf:Eskadra | 1 | 294 | 8 |
| Eskadra (1996)(LK Avalon)(Pl)[b](Disk 1 of 2).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 0 |

## Cases handled

- eskadra (1996)(lk avalon)(pl)[b](disk 1 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 1 of 2).adf:Eskadra.set: CrunchMania Data (xfd)-packed, unpacked with ancient (168668 -> 197386 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.data: CrunchMania Data (xfd)-packed, unpacked with ancient (72506 -> 204596 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.end: CrunchMania Data (xfd)-packed, unpacked with ancient (100444 -> 193894 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.set: CrunchMania Data (xfd)-packed, unpacked with ancient (168668 -> 197386 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.l3ch: CrunchMania Data (xfd)-packed, unpacked with ancient (1758 -> 8344 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.l1ch: CrunchMania Data (xfd)-packed, unpacked with ancient (2372 -> 8344 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.l4ch: CrunchMania Data (xfd)-packed, unpacked with ancient (1842 -> 8344 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.lev1: CrunchMania Data (xfd)-packed, unpacked with ancient (43578 -> 165308 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.lev2: CrunchMania Data (xfd)-packed, unpacked with ancient (38988 -> 165652 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.lev3: CrunchMania Data (xfd)-packed, unpacked with ancient (23968 -> 165476 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.lev4: CrunchMania Data (xfd)-packed, unpacked with ancient (45494 -> 165476 bytes)
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf:Eskadra.menu: CrunchMania Data (xfd)-packed, unpacked with ancient (154818 -> 202064 bytes)
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- eskadra (1996)(lk avalon)(pl)[b](disk 2 of 2)/Eskadra (1996)(LK Avalon)(Pl)[b](Disk 2 of 2).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- 5 static segment(s), 264 bytes: code static descent found outside every recovered unit (RECOV_STATIC)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Eskadra (1996)(LK Avalon)(Pl)[b](Disk 1 of 2).adf:cORRUPt_dId_iT

- `copy_startup_patch_to_low_memory`: Loads the ExecBase pointer from absolute address 4 and tests bit 0 of the AttnFlags field at offset 297; if set, it calls exec.Supervisor with a function pointer loaded via PC-relative addressing.
- `frag_lea_movea_move_rte`: Short code fragment that loads the address of a location in the code into a0, then copies d0 to a1, then copies a1 to the memory at a0, then returns from the exception.
- `patch_trap_handler_with_rte`: Writes an RTE opcode (20032) at offset 2448 of the structure in a4, places a moveq-zero-then-RTE sequence at offset 63686 from that base, and stores its own address into a pointer at offset 128 of a target structure reached through a global table.
- `patch_caller_with_rte`: Copies 43 bytes from a local code table to the address in a0, then overwrites two bytes at a0 minus 2 with an RTE opcode and adjusts the stack pointer back by 2 so the patched instruction is re-executed as a trap handler return.
- `frag_move_not_cmp_bne_rts`: Short code fragment that copies d0 to the stack, then copies an address to d0, then inverts d0, then compares d0 with a location in the code, then branches if the last result was not zero, then copies the top of the stack to d0, then returns.
- `frag_lea_movea_jsr`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a6, then calls another routine.
- `reset_and_jump_to_vector`: Loads the address of a global variable into a0, issues a hardware reset, then jumps to that address to begin execution at the reset vector location.

### MultiView

- `initialize_multiview_application`: Allocates a 1572-byte application structure, opens nine system libraries including dos, graphics, intuition, gadtools, and datatypes, creates two message ports, and copies font information from the intuition base into the structure before proceeding to further initialization.
- `render_multiview_window_content`: Renders the content of a MultiView window by querying its associated view object for dimensions and color depth, then drawing bitmap entries from a pixel buffer using graphics library write-pixel and blit operations.
- `close_gadgets_and_screen`: Closes datatypes objects and gadtools gadgets associated with a window structure, clears their pointers in the structure, optionally closes an intuition screen, and clears relevant flags and fields when the command argument matches specific values.
- `initialize_multiview_class_object`: Checks a field at offset 856 of the object in a0; if nonzero, sends a class method via a lookup call with tag a fixed address and invokes a datatypes method.
- `initialize_multiview_window`: Stores a parameter at offset 116 of the window structure, sends two messages to it, then branches based on whether a datatype object already exists at offset 856 and whether bit 6 of the flags byte at offset 787 is set.
- `dispatch_multiview_gadget_action`: Dispatches an action based on a gadget ID passed in d0, using a chain of conditional branches to handle approximately twenty distinct IDs.
- `run_multiview_event_loop`: Main event loop for a MultiView window: reads bit-plane masks from two datatype objects at offset 1388 and 1392 of the structure in a0, then repeatedly calls exec.Wait on their combined signal bits plus an optional third port at offset 1550.
- `handle_viewport_scroll_input`: Processes user input events (cases 0 through 20) to adjust horizontal and vertical scroll offsets within a viewport defined by four boundary coordinates retrieved from a window object at offset 856 of the structure in a0.
- `set_pointer_via_dispatch`: Saves registers d2-d3, a2-a3 and a6 on the stack, then loads a pointer from offset 8 of the structure in a0 into a6 and calls the function at offset -270 within that pointed-to table.
- `create_object_from_attributes`: Allocates an object by querying a class method for its size, allocating memory with that size, copying attribute data including width, height, flags, and user data from a source structure into the new object, then calls the superclass NewObjectMNU method to finalize it.
- `dispose_object_with_id`: If a global field at offset 856 is nonzero, pushes three arguments (the value at offset 1530, the constant 1000, and the value at offset 856) onto the stack and calls another routine to dispose of or deallocate that object.
- `find_and_toggle_gadget_flag`: Walks a linked list of sibling structures starting from offset 4 of the parent in a1, then walks child objects at offset 18, comparing each child's field at offset 34 against d0; when found, sets or clears bit 4 at offset 13 depending on d1 and returns 1, otherwise returns 0.
- `register_multiple_gadget_ids`: Saves registers a2-a3, then repeatedly calls another routine twelve times with fixed gadget identifiers (502, 503, 520, 521, 522, 530, 531, 532, 533, 534, 535, and 540) passing d1 as zero each time, using two pointers from a0 and a1 as arguments.
- `allocate_and_populate_entry_table`: Counts entries in a source array by scanning for a zero type byte at twelve-byte intervals, then allocates a twenty-bytes-per-entry vector via exec.AllocVec.
- `copy_entry_from_source_table`: Loops over an index, copying 12-byte source entries into a 20-byte destination table at matching offsets, transferring the type byte, a word at offset 10, and a long at source offset 6 to destination offset 16.
- `frag_tst_bne_moveq_move_bra`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not zero, then loads 255 into d0, then copies d0 to the memory at an offset from a2, then jumps to another point in the code.
- `resolve_and_allocate_entry_table`: Loops over a counter, copying 12-byte source entries into a 20-byte destination table at matching offsets; for each entry whose type byte is 32 it calls another routine to resolve the key and stores the result pointer, clearing the data field if the resolved character is a space.
- `allocate_gadget_with_dispatch`: Allocates a vector of 4 longwords, calls a helper routine to populate it, then allocates an object of 204 bytes via a function pointer at offset 8 of the structure in a0 using a string reference.
- `free_vector_and_dispatch_cleanup`: Checks that the argument in a0 is nonzero, loads a memory block pointer from offset 16 and a dispatch table from offset 36 of the structure, calls FreeVec through the library open at offset 8 of the dispatch table, and if the result is nonzero calls another routine with the dereferenced first field then invokes a cleanup function via the system library at offset negative 690.
- `register_gadgets_for_child_window`: Loads two pointers from offsets 1384 and 1530 of the structure in a0, adds the word at offset 32 of the first pointer to the second to form a child window address, then calls another routine three times with gadget identifiers 500 (computed as 125 shifted left by 2), 503, and 505 using that child window address as the target.
- `dispatch_window_events`: Dispatches window-related events by comparing an event code against values 257 through 1000 and branching to corresponding handlers for window creation, cleanup, gadget handling, and menu operations.
- `create_window_with_property_group`: Calls another routine to create a window, then if the result is non-null calls a first setup routine passing the window and a global pointer; if that call returns zero it instead calls a second setup routine with the same arguments, otherwise it calls the first setup routine again.
- `frag_pea_move_jsr_lea_suba_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a3 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then subtracts a3 from a3, then copies a3 to d7, then jumps to another point in the code.
- `create_icclass_for_window`: Allocates an icclass structure by calling a class-creation helper with a type tag of 265, then calls another helper to initialize it with method IDs a fixed address and a text reference.
- `create_window_and_refresh_display`: Builds an Intuition tag list from byte dimensions read at offsets 30 and 36 of a structure, creates a window via a helper, then calls a library method through a vtable offset to refresh the display, and finally branches to shared continuation code.
- `dispose_datatype_and_clear_pointers`: Checks a pointer at offset 28 of the structure in a2; if nonzero, calls a helper with flags a fixed address and the pointer, then invokes the datatypes library method at negative offset 96 to dispose of the datatype object.
- `frag_move_movea_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack (2 times in a row), then copies a3 to a0, then copies the memory at an offset from a5 to a1, then calls another routine, then adds 8 to a7, then copies d0 to d7, then jumps to another point in the code.
- `frag_move_movea_bsr_addq_bra_2`: Short code fragment that copies the memory at an offset from a5 to the stack (2 times in a row), then copies a3 to a0, then copies the memory at an offset from a5 to a1, then calls another routine, then adds 8 to a7, then copies d0 to d7, then jumps to another point in the code.
- `invoke_handler_with_gadget_105`: Pushes the address at offset 36 of a2 onto the stack along with the constant 105 and a pointer loaded from offset 4 of the structure at negative 32 from a5, then calls another routine via jsr before branching to shared continuation code.
- `invoke_handler_with_gadget_106`: Pushes the address at offset 36 of a2 onto the stack along with the constant 106 and a pointer loaded from offset 4 of the structure at negative 32 from a5, then calls another routine via jsr before branching to shared continuation code.
- `free_menu_and_window_resources`: Conditionally frees objects at offsets 0, 4, and 16 of the table in a2 through library calls -54.
- `iterate_and_clear_window_counter`: Loops by calling a helper with constant 262 and then with a value from offset -50 of the structure in a5, passing a pointer at offset -32 of that structure as argument, repeating until the result is zero.
- `iterate_window_pointers_call_handler`: Loops over up to four entries in a table pointed to by a2, each entry occupying 4 bytes indexed by a counter at offset -34 from the frame pointer; for each entry whose pointer at offset 48 is non-null, it loads that pointer into a0 and calls the function at offset -642 of the library base loaded from offset 8 of a3.
- `open_datatypes_object_and_process_gadgets`: Clears a counter at offset 196 of the structure in a2, then calls datatypes.library to open an object using the pointer at offset 28 of that structure.
- `dispatch_event_by_gadget_id`: Reads a longword from a table indexed by d7 through the pointer at offset 192 of a2, then compares it against constants 1541, 1542, 1543, 1544, and 1616 in sequence, branching to different handler fragments for each match.
- `frag_btst_bne_moveq_lsl_movea_bsr_bra`: Short code fragment that tests bit 6 of the memory at an offset from a3, then branches if the last result was not zero, then loads 65 into d0, then shifts d0 left by 3, then loads 1 into d1, then copies a3 to a0, then copies a2 to a1, then calls another routine, then jumps to another point in the code.
- `frag_move_moveq_movea_bsr_bra`: Short code fragment that copies 523 to d0, then loads 1 into d1, then copies a3 to a0, then copies a2 to a1, then calls another routine, then jumps to another point in the code.
- `frag_move_moveq_movea_bsr_bra_2`: Short code fragment that copies 521 to d0, then loads 1 into d1, then copies a3 to a0, then copies a2 to a1, then calls another routine, then jumps to another point in the code.
- `frag_move_moveq_movea_bsr_bra_3`: Short code fragment that copies 503 to d0, then loads 1 into d1, then copies a3 to a0, then copies a2 to a1, then calls another routine, then jumps to another point in the code.
- `toggle_gadget_flag_and_advance_index`: Calls another routine with constant 502 and flag 1 on the object in a3 using the structure in a2.
- `create_property_group_class_window_4`: Creates two property group class objects using class identifiers from referenced text, then creates a window with multiple attributes including title and dimensions obtained by calling an external function seven times through a library dispatch table at offset -36 of the base structure.
- `compute_offset_and_select_index`: Zeroes d0 and d7, sign-extends 16-bit values at offsets 12 and 14 of the structure in a3 into d6 and d1 respectively, subtracts d0 from d1 to store a result in d5, then tests bit 1 of the byte at offset 203 of the structure in a2; if that bit is clear it falls through, otherwise it loads the constant 1 into a0 before continuing.
- `create_property_group_class_window_2`: Builds a property group class object by pushing multiple attribute tag pairs onto the stack and calling a helper routine to create it, then stores the result pointer into a global variable.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `create_button_class_window_2`: Loops up to four times, each iteration computing an index from a counter at offset negative twenty of the frame pointer and calling another routine with a set of class identifier tags and dimension values to create a property group object, storing the result into a table entry.
- `create_button_class_window`: Creates two property group class objects using class identifiers from a referenced text string, then creates a window with multiple attributes including position, size, and flags pushed as tag-item pairs onto the stack before calling another routine to perform the creation.
- `create_property_group_class_window_3`: Creates two property group class objects using class identifiers from referenced text, then creates a window with multiple attributes including position, size, and flags pushed onto the stack via tag-list pairs.
- `create_property_group_class_window`: Creates two property group class objects using class identifiers from referenced text, then creates a window with multiple attributes including dimensions derived from a parent object's field at offset 30 plus constants 35 and 38.
- `create_window_and_event_loop`: Allocates a window using two library dispatches (offsets -72 and -96 from the graphics base pointer), stores the resulting window pointer at offset 4 of the passed structure, then if the event class equals 257 calls a helper routine with the window dimensions and a type constant of 259.
- `process_window_close_event`: Calls a helper with the frame field at offset 24, then checks whether the event class in a3 equals 257 (close).
- `dispatch_event_by_message_code`: Copies a0 from a3, loads the longword at offset 4 into d6, then reads the message code from offset 0 of the structure and compares it against two constants (an address and 2108) in sequence, branching to different handler paths for each match or falling through to a default path.
- `frag_tst_beq_lea_movea_move_bne_bra`: Short code fragment that tests d6, then branches if the last result was zero, then loads the address of the memory at an offset from a2 into a0, then copies d6 to a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then jumps to another point in the code.
- `clear_title_and_refresh_window`: Clears a byte at offset 64 in the structure pointed to by a2, loads the window pointer from offset 0 of that structure, and tests bit 0 of the flag byte at offset 26.
- `process_utility_class_events`: Calls a helper routine with the frame's window pointer and a structure from the frame, then enters a loop calling a utility.library method (offset -48) to retrieve event structures.
- `dispatch_method_by_class_id`: Calls a superclass method via the library, then based on whether it returns zero, either dispatches to a handler by comparing a class identifier at offset 4 of a parameter structure against two known constants or recursively calls another routine with an object pointer from the computed address.
- `frag_move_subi_beq_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then subtracts an address from d0, then branches if the last result was zero, then subtracts 3114 from d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a3 to a0, then copies the memory at a2 to the memory at a0, then jumps to another point in the code.
- `frag_movea_lea_move_bra`: Short code fragment that copies the memory at an offset from a3 to a0, then loads the address of the memory at an offset from a2 into a1, then copies a1 to the memory at a0, then jumps to another point in the code.
- `frag_move_jsr_lea_movem_unlk_rts`: Short code fragment that copies a3 to the stack, then copies the memory at an offset from a5 to the stack (2 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies d0 to d7, then copies d7 to d0, then copies several registers to or from memory, then removes the stack frame held in a5, then returns.
- `call_with_parameters`: Sets up a stack frame, retrieves four parameters from the frame (a pointer at offset 12, a value at offset 16, a value at offset 20, and a pointer to offset 24), pushes them along with the constant 263 onto the stack, and calls another routine with those arguments.
- `allocate_gadget_object`: Allocates 28 bytes of memory via a function pointer at offset 8 of the object in a0, using class name "modelclass" and zero attributes.
- `invoke_dispatch_table_entry`: Loads a pointer from offset 36 of the structure in a0, dereferences it to obtain a dispatch table base, and calls the function at offset negative 714 from that base.
- `dispatch_object_type_handler`: Reads a type code from the structure pointed to by a1 and branches to one of four handlers based on whether it equals 257, 2, 1, or 4; for type 257 it creates an object, writes -1 at offsets 8 and 20, queries a vtable method, and stores the result at offset 24.
- `create_object_and_set_attributes`: Calls a helper routine to create an object from a structure pointer in the frame, then if successful writes -1 (as a longword) to offsets 8 and 20 of the returned object indexed by a word value at offset 32 of a3.
- `frag_move_movea_bsr_addq_bra_3`: Short code fragment that copies the memory at an offset from a5 to the stack (2 times in a row), then copies the memory at an offset from a7 to a0, then copies a3 to a1, then calls another routine, then adds 8 to a7, then copies d0 to d6, then jumps to another point in the code.
- `compare_and_update_object_fields_2`: Calls a helper routine with parameters from the frame; if it returns zero, saves seven fields from the object structure pointed to by a2 into local variables, then calls two library methods via function pointers from a global table entry (checked for type 259).
- `compare_and_update_object_fields`: Calls a helper routine with parameters from the frame, then if it returns zero and a flag bit is clear, calls two library methods (offsets -30) with tags a fixed address and a fixed address.
- `frag_move_jsr_lea_movem_unlk_rts_2`: Short code fragment that copies the memory at an offset from a5 to the stack (2 times in a row), then copies a3 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies d0 to d6, then copies d6 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `poll_event_scroll_view`: Loops polling for events through a function pointer retrieved from the frame's argument structure; when no event is returned, clamps horizontal scroll offset at offset 0 and vertical scroll offset at offset 12 of the view structure to be at least 1, constrains them so that offset minus viewport size does not exceed the content dimension, and returns whether any field was modified.
- `process_input_event_dispatch`: Reads an event code from the structure pointed to by a3 and dispatches it through a chain of comparisons against constants near a fixed address, adjusting horizontal scroll offset in d7, vertical scroll offset in d5, or writing new viewport boundary values into the multi-view structure at a2 (offsets 0, 4, 8, 12, 16), setting a dirty flag in d6 on any change.
- `frag_move_cmp_beq_moveq_bra`: Short code fragment that copies the memory at a2 to d0, then compares d0 with d4, then branches if the last result was zero, then copies d4 to the memory at a2, then loads 1 into d6, then jumps to another point in the code.
- `frag_move_cmp_beq_moveq_bra_2`: Short code fragment that copies the memory at an offset from a2 to d0, then compares d0 with d4, then branches if the last result was zero, then copies d4 to the memory at an offset from a2, then loads 1 into d6, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies d4 to d7, then jumps to another point in the code.
- `frag_subq_bra`: Short code fragment that subtracts 1 from d7, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `frag_move_cmp_beq_moveq_bra_3`: Short code fragment that copies the memory at an offset from a2 to d0, then compares d0 with d4, then branches if the last result was zero, then copies d4 to the memory at an offset from a2, then loads 1 into d6, then jumps to another point in the code.
- `frag_move_cmp_beq_moveq_bra_4`: Short code fragment that copies the memory at an offset from a2 to d0, then compares d0 with d4, then branches if the last result was zero, then copies d4 to the memory at an offset from a2, then loads 1 into d6, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d4 to d5, then jumps to another point in the code.
- `frag_subq_bra_2`: Short code fragment that subtracts 1 from d5, then jumps to another point in the code.
- `poll_event_adjust_view_scroll`: Calls a function through a pointer chain from the frame to retrieve an event structure; if no event is returned, it clamps scroll offsets stored at offsets 0, 4, 8, 12, 16, and 20 of the structure in a2 so that each minimum does not exceed its corresponding maximum and neither drops below zero, setting a dirty flag in d6 when any value changes.
- `dispatch_copy_from_source_table`: Reads a type code from offset 4 of a descriptor structure and uses a jump table to select one of seven longwords from a source data block addressed via the frame pointer.
- `frag_move_jsr_lea_movem_unlk_rts_3`: Short code fragment that copies a3 to the stack, then copies the memory at an offset from a5 to the stack (2 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies d0 to d7, then copies d7 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `create_multiview_object`: Creates a MultiView object by copying a source string into a local buffer, allocating memory via a library function (allocating 512 bytes if no existing object at offset 816 of the structure), then populating a tagged property list with dimensions from offsets 808-814 and other parameters before calling a creation routine.
- `handle_resize_event`: Handles an event by querying graphics for dimensions, calling a formatting routine with a path string built from offset 26 of the structure at offset 1518 of the context in a0, then reading back via dos.
- `build_multi_view_prefs_path`: Copies two 16-bit values from a source structure into a local buffer at offset 788 of the main object, then conditionally copies two 32-bit position fields and adjusts width and height by subtracting border sizes from byte fields in the view descriptor.
- `create_message_port_and_io_request`: Calls the exec library to create a message port, then creates an IO request of size 62 bytes for that port.
- `delete_io_request_and_port`: Retrieves a message port pointer from offset 14 of the structure in a1, then calls exec to delete the IO request pointed to by that structure.
- `open_printer_device_and_datatype`: Looks up three gadget IDs in a global table, then creates an IO request and message port via another routine.
- `close_printer_device_and_free_object`: Checks whether the IO request pointer at offset 1542 of the structure in a0 is nonzero; if so, it calls exec.CloseDevice on that IO request, then calls another routine to clean up associated resources, and clears the pointer.
- `open_file_and_load_icon`: Calls another routine with a tag list containing flag a fixed address, then looks up two gadget IDs in a global table and calls a routine to process them.
- `lookup_key_in_global_table`: Loops through a global table of eight-byte entries comparing each key field against the value in d0.
- `open_datatypes_library_handle`: Opens the datatypes.library and dos.library via OpenLibrary, then branches on a type parameter to load a datatype object through either a DOS file read into a buffer at offset 860 of the frame structure, a datatypes-library method call for types in the range 2000–2999, or a local lookup routine for other valid ranges.
- `call_intuition_dispatch`: Loads an object pointer from offset 8 of the stack frame, a secondary pointer from offset 12 (placed in a1), and reads a function table pointer from offset 1534 of the first object into a0.
- `call_asl_library_function`: Loads a value from offset 12 of the frame into d7, places it in d0 along with a pointer to a local buffer at offset 16, then calls an Autostack or library function at offset negative 48 through a base stored at offset 24 of the structure pointed to by the saved a3.
- `call_asl_query_function`: Loads a pointer from offset 12 of the frame into a0 and places a pointer to a local buffer at offset 16 in a1, then calls a library function at offset negative 60 through a base stored at offset 24 of the structure pointed to by the saved a3.
- `call_intuition_offset_minus_660`: Loads a pointer from offset 8 of the first argument structure, then loads two additional arguments from offsets 12 and 16 of the same structure.
- `invoke_datatypes_method_negative_sixty`: Loads a structure pointer from offset 8 of the frame, extracts an object pointer from offset 12 and a parameter pointer from offset 16, zeroes d2, loads a local buffer at offset 20 into a3, then calls datatypes library function at offset negative 60 through the dispatch table at offset 40 of the structure.
- `invoke_datatypes_method_negative_sixty_2`: Loads a structure pointer from offset 8 and an object pointer from offset 12 of the frame, passes the object in a0 with a local buffer at offset 16 as the result area in a2, then calls datatypes library function at offset negative 66 through the dispatch table at offset 40.
- `invoke_intuition_method_negative_six`: Loads a structure pointer from offset 8 and an object pointer from offset 12 of the frame, passes the object in a0 with a local buffer at offset 16 in a1, then calls intuition library function at offset negative 648 through the dispatch table at offset 8.
- `invoke_intuition_method_negative_six_2`: Loads a structure pointer from offset 8 and an object pointer from offset 12 of the frame, passes the object in a0 with a parameter from offset 16 in a1 and a local buffer at offset 20 in a2, then calls intuition library function at offset negative 636 through the dispatch table at offset 8.
- `frag_link_movem_movea_suba_lea_jsr_unlk`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a3, then subtracts a0 from a0, then loads the address of the memory at an offset from a5 into a1, then copies the memory at an offset from a3 to a6, then calls another routine, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `invoke_intuition_method_negative_six_oh`: Loads a structure pointer from offset 8 of the frame, zeroes a0, loads a parameter from offset 12 into a1, then calls intuition library function at offset negative 606 through the dispatch table at offset 8.
- `invoke_datatypes_method_negative_forty`: Loads a structure pointer from offset 8 and an object pointer from offset 12 of the frame, moves the object into d0 as a parameter, loads a local buffer at offset 16 into a0, then calls datatypes library function at offset negative 48 through the dispatch table at offset 40.
- `invoke_gadtools_method_negative_forty`: Loads a structure pointer from offset 8 and an object pointer from offset 12 of the frame, passes the object in a0 with a local buffer at offset 16 in a1, then calls gadtools library function at offset negative 48 through the dispatch table at offset 28.
- `invoke_gadtools_method_negative_sixty_six`: Loads a structure pointer from offset 8 and an object pointer from offset 12 of the frame, passes the object in a0 with a global variable at offset 1526 in a1 and a local buffer at offset 16 in a2, calls gadtools library function at offset negative 66 through the dispatch table at offset 28, then sign-extends the result from d0.
- `conditionally_invoke_intuition_method`: Loads a structure pointer from offset 8 and an object pointer from offset 12 of the frame; if the object pointer is nonzero it passes the object in a0 with a local buffer at offset 16 in a1 and calls intuition library function at offset negative 816 through the dispatch table at offset 8, otherwise it skips the call and returns.
- `frag_link_movem_movea_jsr_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies several registers to or from memory, then copies a fixed memory address to a6, then calls another routine, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a1 to a0, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `process_window_close_event_message`: Compares the message node predecessor at offset 44 of a3 against a stored window pointer at frame offset negative 12; when they match it removes the message from its port via exec, replies to it, and walks the linked list until the successor is null.
- `invoke_raw_do_format`: Calls the exec library's RawDoFmt entry through the global library base.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `copy_bytes_with_termination`: Copies bytes from one pointer to another until a zero byte is copied, then writes zero bytes to fill the rest of a count of positions.
- `copy_string_with_null_terminator`: Computes the length of a null-terminated source string in a1, then copies up to d0 bytes (or the full string length if shorter) byte-by-byte into the destination buffer in a0 using a loop.
- `divide_with_sign_handling`: Takes a signed 32-bit dividend in d0 and divisor in d1, negates either or both to make them positive depending on their signs, calls another routine to perform the unsigned division, then re-applies the correct sign to the result before returning.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `frag_movea_clr_move_addq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then adds 4 to a0, then copies a0 to the memory just below a0 (moving a0 down), then returns.
- `frag_move_movea_beq_lea_bra`: Short code fragment that copies a2 to the stack, then copies the memory at an offset from a7 to a2, then copies a2 to d0, then branches if the last result was zero, then loads the address of the memory at an offset from a7 into a1, then copies the memory at an offset from a2 to a0, then jumps to another point in the code.
- `frag_move_movem_beq_lea_movea_bra`: Short code fragment that copies a2 to the stack, then copies several registers to or from memory, then copies a2 to d0, then branches if the last result was zero, then copies a0 to d0, then branches if the last result was zero, then loads the address of the memory at an offset from a7 into a1, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `validate_arguments_and_branch`: Saves a2 on the stack, reloads registers from the stack frame, tests whether a2 is zero and branches away if so, then tests whether a0 is zero and branches away if so.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_movea_beq_bra`: Short code fragment that copies a2 to the stack, then copies the memory at an offset from a7 to a2, then copies a2 to d0, then branches if the last result was zero, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a2 to a0, then jumps to another point in the code.
- `frag_move_movem_beq_movea_bra`: Short code fragment that copies a2 to the stack, then copies several registers to or from memory, then copies a2 to d0, then branches if the last result was zero, then copies a0 to d0, then branches if the last result was zero, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `push_event_with_callback`: Validates two pointer arguments, exiting early if either is zero; otherwise dereferences offset 24 of the first pointer and pushes a five-long event structure onto the stack containing a zero, a pointer to the current stack position, the constant 261, a callback address, and the value at offset 8 of the dereferenced object, then returns via tail-jump.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### Else

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Avail

- `parse_command_line_arguments_2`: Allocates a 412-byte memory block with MEMF_PUBLIC, opens dos.library (alerting on failure), then parses the command-line tail by splitting on spaces and tabs while handling double-quoted strings with escape sequences for newline and escape characters.
- `close_library_and_free_memory`: Finds the current task, retrieves its memory entry from offset 176 of the Task structure, and closes a library pointed to by the first field of that block.
- `sum_memory_region_sizes`: Adds up the sizes of every memory region in a linked list whose attribute flags match the given mask, and returns the total.
- `print_memory_availability_table`: Prints the memory availability table for the Avail command, showing available, in-use, maximum and largest-block figures for each memory type.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_with_stack_argument_pointer`: Passes its two parameters on to another routine together with a pointer to a fixed offset in the caller's stack frame, then returns.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `format_buffer_and_compute_checksum`: Calls RawDoFmt with a format string and argument list to fill a 140-byte stack buffer via a callback, then scans the buffer computing a rolling checksum until a null terminator is found.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### PLFonts

- `open_diskfont_and_load_fonts`: Opens diskfont.library via exec.OpenLibrary, then makes two pairs of library calls through its negative-offset function pointers to load font resources, storing the resulting handles into global variables.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a0 (5 times in a row), then returns.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.

### Path

- `find_max_and_prepare_buffer_4`: Walks a linked list of entries starting from a table pointer at offset 356 of the application structure, tracking the maximum value stored in each entry's field.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### KickMem

- `check_chip_memory_availability`: Reads the exec library version at offset 20 of the ExecBase structure; if it is below 36, calls AvailMem for chip memory (type 2) and returns 5 when available memory is at or below an address bytes.

### Assign

- `parse_assign_command`: Parses a command-line assignment string of the form 'Name:' and validates the device name and options, then prepares internal state for adding, subtracting, deferring or setting paths, returning an error code when the input is invalid.
- `check_volume_mount`: Checks a volume reference stored in a global table and tests whether the volume is mounted.
- `copy_bytes_to_buffer`: Checks the length field of a buffer descriptor and, when the destination is too small, allocates a new buffer through a global routine pointer.
- `process_assignment_queue`: Walks a linked list pointed to by the first argument, invoking a handler stored at a fixed offset from the node and then a second handler in a loop controlled by a counter field.
- `assign_object_to_slot`: Attempts to assign an object identifier to a slot list, checking for duplicates and capacity using a global variable and another routine.
- `copy_name_to_buffer`: It null-terminates the destination and returns zero, or points to a global variable when the source is too long.
- `compare_strings_case_insensitive`: Compares two null-terminated strings pointed to by a0 and a1, treating uppercase and lowercase letters as equal, and returns the signed difference of the first non-matching characters or zero when they match up to the terminator.

### EndCLI

- `find_max_and_prepare_buffer_5`: Walks a linked list of entries to find the maximum value stored in a field, then allocates a buffer via a system call, writes the maximum as its first long word followed by sequential words starting from a fixed address incremented by two each step.
- `frag_move_bra_5`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `reset_gfx_display_resources`: Sets flags in a structure via an OR operation, then makes multiple indirect calls through a function pointer to reset display-related fields including clearing entries at computed offsets, updating counters at offsets 564 and 568, and decrementing a reference count at offset 4 of a table indexed by a scaled value.
- `frag_moveq_movea_jsr_lsl_move_bra`: Short code fragment that loads 16 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then shifts d2 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then jumps to another point in the code.
- `add_offset_call_and_check_result`: Adds 3 to the long at offset 4 of the structure in a1 and stores the result in d2, then loads the long at offset 0 into d1.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.

### Dir

- `find_max_and_prepare_buffer_6`: Walks a linked list of entries to find the maximum value stored in a field, then allocates a buffer, writes that maximum as the first long word followed by sequential words starting from a fixed address incremented by two, and sets up a stack frame.
- `frag_move_bra_6`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `read_byte_indexed_call_handler`: Sets a value of 1 into a counter at offset 536 via a function pointer call with argument 548, then reads a byte from a table in a0 indexed by a word from offset 4 of the structure in a1 shifted left by 2; if that byte is nonzero it calls the handler again with the byte value as argument, otherwise it stores 1 directly at offset 536 and branches away.
- `read_script_command_bytes`: Computes a base pointer into a data table indexed by a value at offset 640 of a2 plus an index at offset 536 of the structure in a1, then reads two command-type bytes from that table using indices stored at offsets 0 and 4 of the structure, storing them at offsets 544 and 548 respectively, and branches to the script command dispatcher.
- `allocate_two_568_byte_blocks`: Calls through a function pointer twice with size 568, passing the address at offset 532 of the structure in a1 as input data each time, and stores the returned pointer into offset 536 of the structure in a4.
- `allocate_script_command_slots`: Sets a counter at offset 33 of the structure in a1 to 1, adds the value at offset 536 of that structure, then calls through a5 with command code 564 and the address at offset 536 of a4 as arguments.
- `dispatch_script_command_types`: Reads a command type byte at offset 544 of the structure in a1 and branches on it: type 35, 37, 40, or 124 each jump to a separate handler that calls through a function pointer to allocate two 568-byte blocks and set up script command slots.
- `increment_counter_compare_and_jump`: Increments a 32-bit counter at offset 536 of the structure in a1, then compares it against a limit loaded from offset 644 of the structure in a2 and branches forward if the counter is not yet greater.
- `frag_tst_bne_moveq_jmp`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `advance_script_cursor_and_dispatch`: Increments a cursor counter at offset 532 of the structure in a1, reads a byte from a table indexed by that cursor and the value at offset 8 of the structure, stores it into a global variable at offset 660 of a2, then copies and clears two fields at offsets 644 and 648 of a2 into offsets 536 and 540 of the structure.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `check_next_event_type`: Computes an index by adding one to the value at offset 548 of the structure in a1, multiplies the word at offset 0 of that structure by four, and adds both to form a byte-table index; reads the resulting byte from the table in a0 and stores it at offset 552.
- `dispatch_event_type_codes`: Reads a 32-bit event type code at offset 552 of the structure in a1 and compares it against six constant values (35, 37, 39, 40, 63, 124), branching to one of several handler routines based on which value matches.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `copy_bytes_between_table_positions`: Reads a byte from the table in a0 at an index derived from d1 and another from d2, stores them into offsets 8, 12, and 16 of the structure in a1, then loops copying a byte from one position in the table to another using indices from the structure fields.
- `frag_move_add_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `initialize_directory_search_state`: Clears offset 12 of the structure in a1, computes an index from d2 shifted left by 2 minus 1 and stores it at offset 16.
- `frag_addq_move_cmp_bge_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then loads 255 into d1, then jumps to the address in a6.
- `populate_directory_entry_from_disk`: Writes two bytes from offsets 11 and 15 of the structure in a1 into a buffer indexed by offset 0 shifted left by 2.
- `copy_byte_and_call_handler_per_element`: Copies a byte from the table in a0 at an index derived from d2 to another position derived from d1, then reads a value from the structure in a1 into offset 8.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `allocate_memory_blocks_conditionally`: Calls an allocation routine via a5 with operation code 16 and size 1, storing the result in offset 4 of the structure in a1.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a2 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then copies the memory at an offset from a1 to the memory at an offset from a2, then jumps to the address in a6.
- `frag_bne_moveq_jmp`: Short code fragment that branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_moveq_cmp_ble_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a1, then loads 1 into d1, then copies d1 to the memory at an offset from a1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `scan_table_for_special_characters`: Reads a byte from the table in a0 at an index computed from the structure in a1, then compares it against seven specific values (35, 37, 39, 40, 41, 63, and 124).
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp_2`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `initialize_unit_directory_entry`: Decrements three byte counters at offsets -1 of two structures and -10 of another, then initializes a unit directory entry by storing relative pointers (computed as address differences divided by 4) at offsets 8, 48, and 88, zeroing fields from offset 320 through 336, setting offset 336 to -1, copying values from source structures into offsets 340 and 344, and calling subroutines to finalize the entry.
- `allocate_directory_entry_via_dispatch`: Tests a long at offset 320 of the structure pointed to by a1 and branches away if it is zero; otherwise loads three values from offsets 88, 48, and 8 into d3, d2, and d1, sets d0 to 376 as the allocation size, adjusts a4 back by 4088 bytes, calls through a5, stores the returned pointer at offset 320 of the structure, and branches onward.
- `frag_tst_beq_clr_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then jumps to another point in the code.
- `allocate_directory_entry_slots`: Allocates three directory entries of size 376 bytes via repeated indirect calls through a5, storing the first result at offset 320 of the structure in a1 and using offsets 88 and 320 as parameters for the remaining two allocations; if the first allocation fails it clears the long at offset 352 and branches to another routine.
- `process_unit_spawn_request`: Checks whether the field at offset 324 of the unit structure in a1 is zero; if not, reads a type index from offset 0 of the structure, looks up the corresponding entry in a table pointed to by a0 (via offsets 12 and 0), stores the result at offset 356, then calls a dispatch routine (function code 376) multiple times to validate and decrement a counter byte.
- `spawn_unit_type_two`: When the type field at offset 120 of the table indexed by the value at offset 88 equals 2, calls a dispatch routine with function codes 376 and 392 to allocate resources, stores results into offsets 356, 360, 328 and 363 of the unit structure in a1, writes a pointer into the table entry at offset 8, and copies a byte from offset 363 into the table entry.
- `process_directory_entry_fields`: Checks three long fields at offsets 620, 600 of the structure in a2 and offset 344 of the structure in a1 for early exit, then makes two indirect calls through a5 with command codes 380 and 372 to copy data blocks.
- `frag_moveq_add_move_lea_lsr_movea_jsr_b`: Short code fragment that loads 2 into d1, then adds the memory at an offset from a1 to d1, then copies d1 to d2, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies 368 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `copy_directory_entry_fields`: Makes two indirect calls through a function pointer to copy data blocks of size 368, using source and destination pointers derived from offsets in the input structures.
- `parse_directory_entry_fields_2`: Stores a value into a buffer indexed by a doubled register, calls an operation via a function pointer with code 72, then reads bytes from the buffer at positions derived from offsets 52 and 0 of the structure in a1.
- `parse_directory_entry_fields`: Reads a byte from the buffer in a0 at an index derived from offset 52 of the structure in a1, stores it at offset 60, and loops decrementing a counter at offset 56 while scanning for separator characters (slash 47 or colon 58) to split fields.
- `initialize_and_check_table_entries`: Calls a routine via a5 with operation code 72 and zero to clear a long word at offset 4 of the structure in a1 within the table.

### Cls

- `initialize_library_resources`: Compares a byte at a0 to 63, then if not equal, uses a library base pointer to call several functions with specific arguments and offsets.

### Execute

- `initialize_command_execution_environment`: Allocates and initializes a data structure for command processing by populating it with function pointers and clearing internal buffers.
- `process_command_state_machine`: Evaluates a command structure by executing various function pointers based on a status code.
- `process_input_buffer`: Iterates through input characters, comparing them against boundary values and updating a data structure.
- `prompt_user_for_input_string`: Allocates stack space, reads a pointer from offset 36 of the incoming parameter block, then uses library calls through the structure at offset 4 to check a condition at offset 120.
- `check_single_char_string_length`: Calculates the length of a null-terminated string and, if the length is exactly one, returns a byte from a table at offset 120 of a structure passed via a pointer in a3.
- `zero_counters_and_branch_to_read`: Saves registers d2, d4-d7, a2-a3, and a6 on the stack, loads argument pointers from offsets 8, 10, and 12 of the frame into a3, d0, and a0 respectively.
- `fill_buffer_and_read_keyboard`: Fills a byte count from d0 with the low byte of d1 through pointer a0, then reads two characters via the library at offset 4 of the structure in a3; if the first character is space (32) it branches away, and if it is double-quote (34) it sets a flag to 1 at offset -28 from a5 and reads another character before branching away.
- `process_keyboard_input_event`: Checks whether the current key code matches a stored value at offset 12 of the structure in a3, then opens two Amiga libraries via function offsets -54 and -306 from the library base at offset 4 of that structure.
- `frag_jsr_move_moveq_tst_bne_bra`: Short code fragment that calls another routine, then copies d0 to d1, then loads 255 into d2, then calls another routine, then tests d6, then branches if the last result was not zero, then jumps to another point in the code.
- `process_input_key_buffer`: Reads a key code via two library calls (offsets -54 and -306), stores it at offset 120 of the structure in a2, then compares against terminator values (zero, newline, backspace) to decide whether to finalize input.
- `push_args_and_call_helper`: Saves the incoming d0 value, pushes three arguments from a stack frame in a5 and a3 onto the stack, then calls another routine via bsr.
- `frag_moveq_move_cmp_bne_movea_jsr_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d0, then compares d7 with d0, then branches if the last result was not zero, then copies the memory at an offset from a3 to a6, then calls another routine, then copies d0 to d1, then calls another routine, then copies d0 to d7, then jumps to another point in the code.
- `frag_moveq_move_cmp_bne_tst_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d0, then compares d0 with d7, then branches if the last result was not zero, then tests d4, then branches if the last result was zero, then loads 0 into d4, then jumps to another point in the code.
- `frag_tst_beq_moveq_cmp_bne_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then loads 34 into d0, then compares d7 with d0, then branches if the last result was not zero, then loads 2 into d0, then jumps to another point in the code.
- `check_asterisk_key_remap`: When the key code in d7 equals 42 (asterisk), reads the current raw key via the library at offset -54, translates it through the library at offset -306, then queries the library at offset -174 for the keyboard layout character; if that character equals 'E' (69), replaces the key code in d7 with 27 (Escape).
- `frag_move_jsr_moveq_cmp_bne_bra`: Short code fragment that copies d7 to d0, then calls another routine, then loads 78 into d1, then compares d0 with d1, then branches if the last result was not zero, then loads 10 into d7, then jumps to another point in the code.
- `check_key_and_dispatch_input`: Checks whether the key code in d7 matches 59, 32, or 61; if none match, pushes a pointer to a local buffer at offset -24 of a5 along with values from offsets 12 and 16 of a5 and the key code onto the stack and calls a sub-routine, returning -1 if that call yields zero.
- `check_keyboard_input_result`: Calls two library functions through the pointer at offset 4 of the structure in a3, comparing the result against 10 and -1; if the result is neither it branches to another routine.
- `frag_tst_bne_moveq_cmp_jsr_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then loads 61 into d0, then compares d7 with d0, then branches if the last result was not zero, then calls another routine, then copies d0 to d1, then calls another routine, then loads 254 into d0, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_index_against_limit`: Saves registers d5 through d7 and a2-a3 on the stack, then loads a value from offset 24 of the frame into a2 and dereferences it into d5.
- `store_and_increment`: Stores the byte from d0 at the address in a3 plus the offset in d5, then increments a value in a2 and returns.
- `frag_link_movem_movea_move_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a3, then copies the memory at an offset from a5 to d7, then copies the memory at an offset from a5 to a2, then loads 0 into d6, then jumps to another point in the code.
- `check_string_byte_and_call`: Reads a byte from the string at address a3 offset by counter d6, saves registers d7, d0 (the byte), a2, and the value at frame offset 24 onto the stack, then calls another routine.
- `scan_string_length_loop`: Increments a counter in d6, then scans forward from the address in a3 testing bytes until a zero byte is found.
- `execute_callback_pair`: Extracts a pointer from offset 4 of a structure, calls a routine at an offset within that pointer, and then calls a second routine using the original structure and a pointer located at offset 16.
- `execute_callback_pair_2`: Extracts a pointer from a structure and calls several different routines through pointers found at various offsets within that structure.
- `frag_movem_movea_jsr_move_moveq_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies a3 to a6, then calls another routine, then copies d0 to d1, then loads 0 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_movem_move_moveq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to the memory at an offset from a0, then loads 0 into d0, then returns.
- `frag_move_bne_addq_movea_movem_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then branches if the last result was not zero, then adds 1 to d0, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a0 to the memory at an offset from a7, then returns.
- `divide_signed_fixed_point_pair`: Tests the signs of the dividend in d0 and divisor in d1, negating either as needed so both are positive before calling a normalized fixed-point division routine.
- `normalize_fixed_point_divide_2`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.

### CD

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the application structure, tracking the maximum value stored in each entry's field at its indexed position.
- `frag_move_bra_7`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_cdrom_drive_state`: Toggles a bit at the address in a3, computes word-offset pointers into the drive structure at a1 (storing them at offsets 208, 212, and 444) and copies two of those values into the state block at a2 (offsets 608 and 612).
- `send_cd_rom_disk_commands`: Sends multiple sub-commands to a CD-ROM device handler by calling through a function pointer in a5 with command code 728 decimal.
- `issue_cd_rom_disk_commands`: Sends a sequence of command 728 (decimal) to a device handler through a function pointer in a5, issuing multiple sub-commands with parameters from offsets in the structures pointed to by a1 and a2.
- `compare_and_update_state_fields`: Compares the long values at offsets 604 and 600 of the structure in a2, calling through a5 with various arguments when they differ or when offset 608 is nonzero.
- `initialize_entry_and_call_handler`: Stores an indexed long from a table in a0 into offset 4 of the structure in a1, then stores the index at offset 40 and a value from offset 612 of a2 at offset 44.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `finalize_directory_entry_allocation`: If d4 is nonzero branches ahead; otherwise writes a zero byte into the buffer in a0 indexed by d2 shifted left by 2, decrements offset 8 of the structure in a1, and if that field is not zero branches to another routine.
- `resolve_directory_entry_indices`: Copies offset 0 of the structure in a1 into offset 12, then if nonzero branches to another routine.
- `initialize_directory_entry_fields`: Calls a helper three times via function pointer to read values into offsets 16, 20, and 28 of the structure in a1.
- `frag_move_moveq_movea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 48 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `validate_directory_entry_size`: Calls a helper via function pointer with command 48.
- `copy_directory_entry_characters`: Reads a byte from the buffer in a0 at an index formed from offset 4 shifted left by 2 plus offset 32, compares it with 58 (colon), and if not equal increments offset 32 and writes character 47 (slash) into the buffer.
- `frag_move_lsl_moveq_add_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then adds the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies d2 to an indexed entry from a0, then loads 255 into d1, then jumps to the address in a6.

### EndIf

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### If

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries to find the maximum value stored in a field, then allocates a buffer, writes a small header containing that maximum followed by sequential words incremented by two, and sets up a stack frame for a call.
- `frag_move_bra_8`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `resolve_unit_stats_from_table`: Clears several fields at offsets 208 through 232 of the structure in a1, then repeatedly calls an external routine to look up entries from a table indexed by a value in a0.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 10 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bgt_bra_2`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 20 into d2, then compares d2 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d1, then jumps to another point in the code.
- `resolve_device_handles_from_table`: Reads an index from the structure in a1, scales it by four, and looks up three device entries at offsets 28, 24, and 20 of the table in a0, storing the first non-zero result into offset 340 of the structure.
- `check_device_types_and_reinit`: Compares type bytes at offset 1 of indexed entries (stride 4) in a table pointed to by a0 against decimal 36 for three device indices stored at offsets 336, 340, and 344 of the structure in a1, calling a dispatch routine via a5 with function code 372 and alternate table pointers from a2 when a mismatch is found.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_lsl_tst_beq_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then loads 1 into d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_moveq_cmp_beq_tst_bne_bra`: Short code fragment that loads 1 into d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `open_device_and_store_result`: Reads a pointer from offset 36 of the table in a0 indexed by the word at offset 0 of the structure in a1, then calls through a5 with command 372 and the device name from offset 432 of a2, storing the result at offset 360 of the structure in a1.
- `query_device_status_and_reinit_2`: Clears the flag at offset 328 of the structure in a1, then tests the word indexed by the value at offset 0 of that structure in a table pointed to by a0; if nonzero it sets all bits of the flag and branches away.
- `query_interface_device_status`: Calls through a function pointer in a5 with command code 380 decimal to query a device at offset 216 of the structure in a2, storing the result at offset 600 and retrying if the value equals 32.
- `query_device_status_and_reinit`: Calls through a function pointer with command code 380 on the device at offset 216 of the structure in a2, storing the result at offset 600.
- `read_input_code_with_validation`: Calls operation code 20 via a5 to read characters, skipping spaces (value 32) in a loop, then reads additional fields into a1 and validates them against zero using further operation-20 calls.
- `read_input_code_in_loop`: Calls a routine via a5 with operation code 20 using an address from offset 216 of a2, storing the result into a global variable at offset 600.

### IconX

- `run_command_with_template_options`: Program entry of 243 instructions that calls about eighteen Amiga library functions from the dos and icon libraries.
- `call_library_entry_point`: Calls one Amiga library function through the library base passed in as its only argument, then returns.
- `build_linked_entry_list`: Allocates a memory block through an Amiga library call, stores a count derived from register D0 in it, and walks a linked list of entries, allocating a node for each entry with a non-zero field and copying a value into it.
- `frag_movem_movea_lea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a7 into a1, then loads the address of a location in the code into a2, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `copy_bytes_with_termination_2`: Copies bytes from one pointer to another until a zero byte is copied, then writes zero bytes to fill the rest of a count of positions.
- `append_zero_terminated_string`: Moves a0 forward to the terminating zero of the string it points to, then copies the bytes from a1 over that point, including the zero terminator, and returns.
- `compute_fixed_point_product`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.

### LoadWB

- `run_loadwb_with_switches`: Program entry of 198 instructions that clears a 16-byte local buffer and uses dos.library and workbench.library.
- `open_locale_library_for_dospacket`: Checks that the DOS packet type is 37 (decimal) and subtype 132, verifies two flag bits are clear, then allocates 164 bytes via AllocVec.
- `validate_and_call`: Checks if a value equals eight, clears a bit in a structure, calls a routine to retrieve a pointer, and conditionally performs a library call based on the retrieved pointer.
- `close_library_and_clear_pointers`: If a value at offset 50 in a6 is 1 and a global pointer is non-zero, it calls a library function to close the library and then clears three consecutive global pointers by writing zero to them.

### All

- `run_main_program_entry`: Saves d0 and a0 on the stack, calls an initialization routine, and exits early if it signals failure.
- `set_audio_flag_and_play_sample`: Checks a byte at offset 5 of the structure pointed to by offset 88 of a3; if it is not already 1, it sets that byte to 1 and then calls a library routine at offset -498 (PlaySound or similar) with width and height parameters from offsets 12 and 14 of the structure in a3 and a pointer from offset 196.
- `initialize_graphics_viewports`: Sets a long at offset 24 of the structure in a4 to a fixed address, clears longs at offsets 54 and 62, then calls four graphics.library routines: FindWindow-like (-168), Offset-like (-288) with coordinates derived from two structures, SizeViewport-like (-384), and another viewport operation (-318) followed by a second call to -384.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `parse_command_line_arguments`: If the first character is question mark (63), it prints a usage string via a library output routine.
- `read_text_file_to_stdout`: If a global filename pointer is nonzero, it opens that file (1005 decimal) via a library call, seeks to end and back to get the file size, allocates that many bytes with AllocMem, reads the file into the buffer, writes the buffer to stdout via another library call, closes the file, and frees the allocated memory.
- `print_banner_and_copyright_lines`: First prints a 33-character string from a global address via a library output routine, then loads a pointer to a table of line-length bytes and loops, printing each successive null-terminated string using a second library output routine until it encounters a zero-length entry.
- `call_function_for_each_table_entry`: Loads a base address from a global variable into a6, then reads bytes backward from a table pointed to by a PC-relative address.
- `open_libraries_and_validate_resources`: Opens three libraries sequentially via OldOpenLibrary using PC-relative name strings; if any open fails it returns error code 103.
- `frag_movea_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then copies d4 to a1, then calls another routine, then copies d5 to a1, then calls another routine, then copies d6 to a1, then calls another routine, then returns.

### 9e

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.

### 8

- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.

### Eskadra (1996)(LK Avalon)(Pl)[b](Disk 1 of 2).adf:Installer

- `open_libraries_draw_installer_window`: Opens four system libraries (dos, intuition, graphics, icon), calls a sub-routine to set up the window and draw the prompt asking for an access path, opens a font and draws two text labels in the window.
- `retrieve_messages_from_port`: Loops calling GetMsg on a message port stored at offset 86 of a global structure; when no message is available it calls Wait with a signal mask derived from bit 15 of the window object.
- `copy_strings_and_read_file`: Copies characters from the buffer in a0 into a global buffer at a PC-relative address until a space is found, then copies a second string terminated by newline into another global buffer.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a6, then copies a4 to a1, then calls another routine, then restores saved registers from the stack, then copies a4 to a1, then calls another routine, then returns.
- `delete_file_show_error`: Builds a full path by copying a base directory string from a table, appending a slash character (decimal 47), then concatenating a filename from the stack argument until a newline terminator, null-terminates the result, and calls DeleteFile on it.
- `process_installer_path_buffer`: Calls a copy-and-check routine to extract segments from a newline-delimited buffer into two global path buffers, then locks the resulting path via the DOS and examines it for validity.
- `parse_installation_path`: Parses an installation path string from a newline-delimited buffer by copying segments into two global path buffers, appending a slash separator between them, and storing null terminators.
- `validate_installation_path`: Increments a pointer past a newline character, clears a global path buffer, then locks the installation directory with shared-exclusive access; on failure it branches to an error display routine.
- `examine_directory_find_matching_entry`: Examines a directory entry via dos.Examine, ensures the path contains a slash separator if no colon is present, then loops calling dos.ExNext to iterate entries, comparing each filename against a stored pattern byte-by-byte; when a match is found it attempts to lock the file with access mode -2, and if locking fails it continues searching.
- `copy_strings_and_lock_file`: Copies two null-terminated strings byte-by-byte into global buffers, then locks a file using the copied name with access mode -2 via dos.Lock; if the lock succeeds it unlocks it, checks whether a global value at offset 104 is negative and conditionally calls another routine, otherwise falls through to an error path that closes libraries and plays a beep.
- `frag_move_movea_jsr_bra`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then jumps to another point in the code.
- `frag_move_movea_jsr_bsr_movem_cmpi_beq`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then compares the memory just below a0 (moving a0 down) with 10, then branches if the last result was zero, then adds 1 to a0, then calls another routine, then jumps to another point in the code.
- `frag_clr_move_movea_jsr_tst_bne_adda_mo`: Short code fragment that clears a fixed memory address, then copies 400 to d1, then copies 1005 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then branches if the last result was not zero, then adds 4 to a7, then restores saved registers from the stack, then jumps to another point in the code.
- `open_file_and_close_handle`: Stores a file handle from d0 into a global variable, then opens another file using mode 1006 in decimal.
- `read_file_in_chunks_with_error_handling`: Stores a file handle from d0, then repeatedly calls dos.Read to fill a 32768-byte buffer.
- `frag_move_jsr_cmpi_bne_bsr_adda_movem_b`: Short code fragment that copies 32768 to d3, then calls another routine, then compares d0 with an address, then branches if the last result was not zero, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_tst_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was zero.
- `frag_move_movea_jsr_rts`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then returns.
- `rename_file_with_path_prefix`: Copies a directory path string byte-by-byte into two separate global buffers, appending a forward slash to each.
- `frag_movem_bsr_bra`: Short code fragment that restores saved registers from the stack, then calls another routine, then jumps to another point in the code.
- `close_screen_and_cleanup`: Calls a subroutine, then opens a window via a stored library pointer and stores the result in a global variable; if the window is null it branches to cleanup.
- `open_window_and_draw_prompt`: Calls a setup routine via a library function pointer stored in a global variable at offset 3382, and if it returns zero branches to an error handler.
- `create_directory_path_recursively`: Copies a source path string into a buffer, splitting on slash characters and calling CreateDir for each accumulated segment to build the full directory tree.
- `skip_newlines_and_dispatch`: Calls a cleanup routine then branches to a shared exit path.
- `display_installation_error_message`: Calls a setup routine, then opens a window via a library function pointer stored in a global variable at offset 3382.
- `match_prefix_check_partition`: First iterates a table of null-terminated strings starting at offset 3302 in a global pointer array, comparing each entry character-by-character against the input string in a0; returns zero on a full match or negative one if the table is exhausted.
- `frag_cmpi_bne_rts`: Short code fragment that compares the memory at a0 (advancing a0) with 10, then branches if the last result was not zero, then returns.
- `frag_lea_tst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `find_terminator_in_string`: Copies characters one by one from the source buffer in a0 to the destination buffer in a1, checking each character against two terminator values held in d0 and d1.
- `load_and_display_icon`: Calls an icon library function at offset -120 with value 2 to load an icon, storing the result handle in a global variable.
- `draw_text_with_pen`: Sets up graphics context for drawing text, calls a routine to draw a string with specific parameters, then returns after completing the drawing operation.
- `draw_text_with_pen_2`: Sets up graphics context for drawing text, calls a routine to draw a string with specific parameters, then returns after completing the drawing operation.

### diskfont.library

- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `initialize_diskfont_library_object`: This diskfont.library routine stores the input structure pointer and saves the caller's library base.
- `unload_font_segments_and_check_cleanup`: Iterates through a linked list of font segment entries starting at offset 42 of the object in a6, unlinking each entry with non-positive value at offset 84 from its doubly-linked list and calling dos.UnLoadSeg on the BPTR stored at offset 18.
- `cleanup_diskfont_object_and_unlink`: This diskfont.library routine checks two word fields at offsets 38 and 40 of the object in a6; if both indicate cleanup is needed it closes two libraries via CloseLibrary, frees memory allocated at offset 34 using FreeMem, then unlinks the object from its doubly-linked list by patching the forward and backward pointers.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `frag_subq_bne_btst_beq_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was not zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `compute_scaled_offset`: Library code that computes an integer from two structures using subtraction, scaling, and a loop that subtracts values from a global table based on byte comparisons, then returns the result.
- `load_and_install_disk_font`: The routine opens a disk font file, reads its header, allocates memory for the font data, loads the segment, and installs the font into the graphics system by adding it to the font list.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_parent_dir`: Library stub: loads its arguments and the dos library base, calls ParentDir and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_addq_tst_bne_move_jsr_rts`: Short code fragment that adds 1 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies d0 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests the memory at a0 (advancing a0), then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_cmp_beq_bge_moveq_bra`: Short code fragment that copies the memory at a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was zero, then copies the memory just below a1 (moving a1 down) to d0, then compares d0 with the memory at a0, then branches if the comparison was greater or equal, then loads 255 into d0, then jumps to another point in the code.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_move_bra_3`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d1 with d0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_addq_move_bne_moveq_rts`: Short code fragment that adds 1 to a0, then copies the memory at a0 to d1, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `find_last_occurrence_in_string`: The routine receives a pointer to a zero-terminated string and a byte value, determines the string length via a library call, then walks backwards from the end to find the last occurrence of the byte and returns its pointer.
- `find_delimiter_and_advance_pointer`: The routine searches a string for delimiters and advances the pointer past the first found delimiter, returning the adjusted pointer.
- `build_font_entry_list_2`: Builds a list of font entries into an output buffer.
- `frag_movea_moveq_bra_2`: Short code fragment that copies the memory at an offset from a4 to a1, then loads 1 into d4, then jumps to another point in the code.
- `build_font_entry_list_3`: Iterates through a linked list of font entries, skipping null-terminated name strings by advancing a character counter in d4 until a zero byte is found.
- `build_font_entry_list`: Copies bytes from a source buffer into an output buffer one at a time, then packs 10-byte font entries (type flag, offset, word attribute, and two attribute bytes) into a linked-list structure of 10-byte nodes, incrementing a node counter.
- `parse_diskfont_directory_entries`: Iterates over disk directory entries by repeatedly calling a directory-reading routine, attempting to open each entry as a font file (tag 46) and checking for a disk-font type (tag 1005); when found, it copies the filename into a buffer, reads the font header, and populates glyph descriptor records with character codes, data offsets, and attribute flags from the font's glyph table.
- `parse_diskfont_directory_entry`: Counts bytes from a null-terminated filename string pointed to by a1, then adjusts destination and remaining-size pointers (d5 and d2) by that count.
- `copy_bytes_and_read_disk`: Copies bytes one at a time from a source buffer pointed to by a1 into a destination buffer at a3 plus an offset in d5, incrementing the destination pointer each iteration until it reaches a count in d4.
- `read_directory_and_fill_font_entries`: Opens a file of size 260 bytes from a directory, then loops reading 10-byte entries into a buffer and copies each valid entry (type field set to 2, font pointer, word and byte fields from the local structure, flags with bit 1 forced) into a 10-byte-per-entry output table, incrementing an entry count.
- `frag_moveq_movem_unlk_rts`: Short code fragment that loads 0 into d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `load_disk_font_table_2`: Opens a font file by name, reads its header to verify a magic value of 3744, then counts glyph entries in a loop and allocates a table sized as count times 260 plus 8 bytes.
- `load_disk_font_table`: As library code, this routine builds a table for a disk font.
- `frag_movea_move_jsr_addq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory just below a0 (moving a0 down) to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then calls another routine, then adds 12 to a7, then returns.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a1 to the stack, then calls another routine, then adds 4 to a7, then returns.

### Eskadra (1996)(LK Avalon)(Pl)[b](Disk 1 of 2).adf:Eskadra

- `load_chip_resources_relocate_pointers`: Opens dos.library, allocates chip memory of 5120 bytes via AllocMem, then iterates over a resource table reading entries with a helper routine; for each entry it allocates additional chip memory, stores the size at the start of each block, and patches pointer fields within linked data structures by adding relocation offsets.
- `frag_movem_move_jsr_movea_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies a location in the code to d2, then copies 5120 to d3, then calls another routine, then copies a location in the code to a0, then restores saved registers from the stack, then returns.
- `decode_run_length_byte_stream`: Decodes a run-length encoded byte stream pointed to by the output pointer in a1 up to an end address computed from a1 plus the incoming d0 offset.
- `patch_memory_and_adjust_pointers`: Saves registers a4-a5, loads a global pointer into a4, stores a long and a word from global variables into it, then calls another routine.
- `frag_jsr_lea_move_bsr_rts`: Short code fragment that calls the routine whose address is in a4, then loads the address of a location in the code into a5, then copies 20217 to the memory at a4 (advancing a4), then copies a5 to the memory at a4, then calls another routine, then returns.
- `decode_run_length_bytes`: Saves all registers, checks a global flag, and if set calls an OS supervisor function before restoring registers and returning.
- `frag_moveq_lsl_bne_bsr_roxl_dbra_rts`: Short code fragment that loads 0 into d2, then shifts d0 left by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_move_cmpa_bne_bsr_roxl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares a0 with a location in the code, then branches if the last result was not zero, then calls another routine, then copies 16 to the condition codes, then rotates d0 left through the extend flag by 1, then returns.

### Eskadra (1996)(LK Avalon)(Pl)[b](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_3`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
