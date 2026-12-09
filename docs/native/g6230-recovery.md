# Game 6230 (full metal planete (1989)(infogrames)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06230). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (923376 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 248 of 248 named (0 author symbols), 248 of 248 described (122 by rule, 101 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1540 of 1540 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 102912 bytes, 30 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4292 of 4292 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 15824 |
| data | 630686 |
| padding | 386 |
| unused | 276480 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Full Metal Planete (1989)(Infogrames).adf:bootblock | 1 | 138 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 256 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 127 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 39 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1276 | 49 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2024 | 130 |
| Full Metal Planete (1989)(Infogrames).adf bytes 22528-113664 (code never loaded by a reference run) | 1 | 0 | 0 |
| Full Metal Planete (1989)(Infogrames).adf bytes 114176-125952 (code never loaded by a reference run) | 1 | 355 | 30 |

## Cases handled

- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: custom-format (non-DOS) disk, 1218 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 166 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 20 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 63 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 26 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 707 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 554 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: bytes 22528-113664 look like code no run loaded: recovered position-independently (load address unknown)
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: bytes 114176-125952 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: 2 logged loads cover 102912 bytes of the image
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: blocks 2-3 (bytes 1024-2048) outside the filesystem hold data, not code (opcode density 0.006, entropy 3.92)
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: blocks 1240-1242 (bytes 634880-636416) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.52)
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: blocks 1244-1248 (bytes 636928-639488) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.14)
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: blocks 1251-1253 (bytes 640512-642048) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.95)
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: blocks 1255-1263 (bytes 642560-647168) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.95)
- full metal planete (1989)(infogrames)/Full Metal Planete (1989)(Infogrames).adf: blocks 1627-1627 (bytes 833024-833536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.44)
- 1 never-loaded region(s), 91136 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 507392 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Full Metal Planete (1989)(Infogrames).adf:bootblock

- `frag_move_bsr_addq_movea_moveq_rts`: Short code fragment that copies a1 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to a0, then loads 0 into d0, then returns.
- `load_amigados_hunk_executable`: Loads an AmigaDOS executable by allocating memory through the exec library, reading each hunk's size and memory flags, and processing code, data, BSS, 32-bit relocation and symbol blocks.
- `queue_disk_read_request`: If a counter at offset 5144 of the structure in a2 is non-positive, sets up an I/O request by storing length 512, command 2, and a data pointer from offset 5140 into a sub-structure obtained via the pointer at offset 5132, then calls another routine to submit it.
- `frag_link_move_bsr_subq_movea_addq_unlk`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then calls another routine, then subtracts 1 from the memory at an offset from a2, then copies the memory at an offset from a2 to a6, then adds 4 to the memory at an offset from a2, then copies the memory at a6 to d0, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `call_helper_repeatedly`: Calls its helper once for each unit of its argument and stops when the count reaches zero.
- `call_free_mem`: Wrapper that calls the exec library function FreeMem and returns its result to the caller.
- `call_do_i_o`: Wrapper that calls the exec library function DoIO and returns its result to the caller.
- `call_alloc_mem`: Wrapper that calls the exec library function AllocMem and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_command_by_opcode`: Checks whether the parameter at offset 8 of the frame is nonzero and if so calls another routine with it, then returns zero.
- `run_initialization_and_dispatch`: Stores one into a word at offset minus sixteen thousand two hundred thirty-two from a4, calls a routine with a value from a local variable and saves the result back, then calls three more routines in sequence.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `run_maree3_sequence`: Loads two named resources, plays a 300-iteration animation loop with sprite commands, waits for an input event, then runs a second 400-iteration animation loop that resets when a counter expires or two global flags become nonzero.
- `frag_link_move_moveq_jsr_addq_cmp_blt_u`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then calls another routine, then adds 1 to d4, then compares d4 with 100, then branches if the comparison was less, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `draw_sprite_at_position`: Computes a screen address from a word parameter multiplied by 10 added to a base in a4, saves the current value at a global offset, replaces it with another global value, then pushes four arguments onto the stack (two coordinates derived from offsets 2 and 6 of a structure plus constants 30 and 31, and two raw coordinate words) and calls a graphics library function via an indirect jump through a vector.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 1 to the memory at an offset from a4, then removes the stack frame held in a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_bounds_and_return_value`: Compares input coordinates against bounds in a data structure, returning the first matching value when coordinates fall within specified ranges or -1 if no match is found.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_and_process_file_data`: Opens a file for reading, performs read operations with different parameters, and handles file seeking and data processing based on conditions.
- `get_joystick_direction_code`: Checks a global byte at offset -27488 from a4; if nonzero returns it sign-extended, otherwise compares the byte at offset -27498 against ASCII values for 'D', 'C', and 'B' to return 2, 2, 1, or 0 respectively.
- `frag_link_bsr_tst_beq_bra`: Short code fragment that creates a stack frame in a5, then calls another routine, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_bsr_tst_beq_bra_2`: Short code fragment that creates a stack frame in a5, then calls another routine, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_tst_bne_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_tst_bne_beq_bra`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a4, then branches if the last result was not zero, then tests the memory at an offset from a4, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `update_frame_and_event_counters`: Increments a global frame counter, then manages several countdown timers by decrementing them and resetting when they go negative; conditionally calls another routine through a function pointer when a specific flag is set and a byte equals 33.
- `frag_link_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine, then removes the stack frame held in a5, then returns.
- `frag_link_jsr_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then calls another routine, then removes the stack frame held in a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_flag_via_library_call`: Calls a library routine at offset -28590 from the Exec base, passing a pointer to a global variable; returns 1 if the result is nonzero or 0 otherwise.
- `frag_link_clr_pea_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then clears the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 6 to a7, then removes the stack frame held in a5, then returns.
- `poll_flag_and_dispatch_action`: Calls a library routine to check a flag via a global pointer, then compares the result against a 16-bit value at offset 12 of its stack frame.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_addq_movea_unlk_rts`: Short code fragment that calls another routine, then adds 4 to a7, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `allocate_audio_channel_entry`: Returns immediately if a global flag is nonzero.
- `frag_link_move_add_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to d0, then adds the memory at an offset from a4 to d0 (3 times in a row), then removes the stack frame held in a5, then returns.
- `open_pak_and_increment_flags`: Calls another routine to open a PAK archive entry by name, storing the result in a global variable.
- `build_music_track_table`: Calls another routine to open a PAK archive entry by name and stores the result in a global variable.
- `start_audio_channel_playback`: Disables DMA for an audio channel by writing its bit to DMACON, waits 100 iterations, then configures the channel's period, length, and volume registers from a parameter structure, sets a flag in that structure, re-enables DMA with bit 15 set, waits again, and enables the corresponding interrupt in INTENA.
- `stop_audio_channel_playback`: Disables the audio interrupt for a channel by writing to INTENA without bit 15, then disables its DMA bit in DMACON, waits 100 iterations, resets the channel's length register to 2 and its pointer to a default value, and clears a flag byte at offset 8 in the parameter structure.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `reset_disk_and_check_counter`: Allocates 14000 bytes of chip memory via exec.AllocMem, calls two external routines and a local subroutine in sequence, then frees the allocated memory via exec.FreeMem.
- `reset_and_initialize_disk_drive`: Toggles CIA-A port A bits to reset the disk drive, pulses CIAB port B step and motor lines ten times with an 8000-iteration delay each, then waits for the drive-ready bit in CIA-A port A.
- `initialize_disk_drive_hardware`: Toggles CIAB port B bits to reset the disk drive, waits 8000 iterations, configures DSKPTH from a pointer in d7, sets DSKSYNC and DSKLEN registers, polls INTREQR for bit 1 up to an address times with a timeout fallback, then pulses CIAB port B bits to select and reset the drive before scanning a buffer at d7 for bytes equal to 170.
- `frag_or_move_rts`: Short code fragment that merges 32768 into d1, then copies d1 to a fixed memory address, then returns.
- `frag_movea_move_beq_addq_jsr_bra`: Short code fragment that copies a fixed memory address to a1, then copies a1 to d0, then branches if the last result was zero, then copies the memory at an offset from a1 to d0, then adds 8 to d0, then copies a fixed memory address to a6, then copies the memory at a1 to the stack, then calls another routine, then copies the top of the stack to a1, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `allocate_linked_list_node`: Stores a routine address in a global variable, allocates 8 bytes via the Exec library function at offset -198 (CreatePool or similar), and if successful links the new node into a singly linked list by storing the previous head as its next pointer and updating the global head.
- `free_linked_list_node_by_address`: Walks a singly linked list from a global head to find a node matching an address derived from the stack parameter minus 8, unlinks it by patching the previous node's next pointer or updating the head, then frees the node via the Exec library function at offset -210.
- `initialize_system_and_open_library`: Clears a table of 3275 longwords starting at a global address, stores the Exec base from absolute address 4 into a global variable, calls OpenLibrary with a library name pointer, then calls another routine; if a global function pointer was set during that call it invokes it and clears the pointer.
- `configure_blit_registers_and_wait`: Calls two subroutines, then sets the blitter control, modulo, depth, and size registers to fixed values including a size of 51200 decimal, loading the blitter depth from a global variable.
- `configure_blit_and_copy_parameters`: Calls two subroutines, then sets the Blitter control registers (BLTCON0 to a fixed value, BLTCON1, BLTAMOD, BLTDMOD cleared, BLTAFWM and BLTALWM to all-ones) along with BLTAPTH and BLTDPTH from stack parameters and BLTSIZE to a fixed dimension.
- `populate_sprite_coordinate_table_entries`: Loops three times writing a 32-bit value from a global variable into four-byte-spaced entries starting at offset 74 of a base structure, splitting each long into two words with the high word stored first.
- `initialize_blitter_and_filler_entries`: Stores a 32-bit global value split into two words at offsets 2 and 6 of the structure pointed to by a global pointer.
- `call_table_of_function_pointers`: Saves registers on the stack, then iterates over seven long-word entries in a global table.
- `frag_movea_lea_moveq_tst_bne_move_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then loads the address of a fixed memory address into a0, then loads 7 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then copies a1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_dbra_rts`: Short code fragment that loops back while counting down d0, then returns.
- `frag_movea_lea_moveq_cmpa_bne_clr_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then loads the address of a fixed memory address into a0, then loads 7 into d0, then compares a1 with the memory at a0 (advancing a0), then branches if the last result was not zero, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_dbra_rts_2`: Short code fragment that loops back while counting down d0, then returns.
- `initialize_display_and_interrupt`: Clears three color registers, allocates memory via exec.AllocMem, opens a library via exec.OpenLibrary, sets up an interrupt node with priority 2 and handler callback via exec.AddIntServer at level 5, configures display window dimensions and DMA control in custom chip registers, calls two subroutines for blitter setup and palette initialization, then jumps to two further routines.
- `free_memory_and_remove_interrupt`: Loads the Exec base, compares two global pointers to select one, then calls FreeMem with a size of 64640 decimal bytes.
- `frag_lea_move_jsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `poll_joystick_and_update_cursor`: Reads CIAA serial data register for joystick fire-button state, processes a table of press/release events to update a bitmask of held buttons, then reads JOY0DAT and POTGOR to compute horizontal and vertical cursor positions with clamping (horizontal 0–319, vertical 0–199), and writes the resulting coordinates into a global word pair for use by another routine.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `store_or_clear_global_word`: Reads a 16-bit argument from offset 8 of the frame pointer; if it equals -1, returns without modifying globals.
- `frag_lsl_lea_move_jsr_unlk_rts`: Short code fragment that shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a fixed memory address (2 times in a row), then calls another routine, then copies the top of the stack to d0, then removes the stack frame held in a6, then returns.
- `frag_movea_lea_moveq_move_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies an address to a1, then loads the address of a fixed memory address into a6, then loads 15 into d0, then copies the memory at a0 (advancing a0) to d1, then copies d1 to the memory at a1 (advancing a1), then copies d1 to the memory at a6 (advancing a6), then loops back while counting down d0, then returns.
- `frag_movea_lea_move_add_rts`: Short code fragment that copies an address to a1, then loads the address of a fixed memory address into a6, then copies the memory at an offset from a7 to d0, then adds d0 to d0, then copies the memory at an offset from a7 to d1, then copies d1 to an indexed entry from a6, then copies d1 to an indexed entry from a1, then returns.
- `frag_tst_bne_not_move_jsr_rts`: Short code fragment that tests the memory at an offset from a7, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then inverts a fixed memory address, then copies a fixed memory address to a fixed memory address, then calls another routine, then returns.
- `frag_tst_beq_not_move_lea_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then inverts a fixed memory address, then copies a fixed memory address to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `decompress_pak_resource_file`: Opens a PAK archive entry by name using a stack-based context, reads two 4-byte header values for compressed and uncompressed sizes, allocates an output buffer via another routine, decompresses the data into it, then loops over a count stored at the start of the decompressed block to resolve relative offsets into absolute pointers in a caller-supplied array.
- `decode_huffman_symbol_stream`: Decodes a Huffman-compressed byte stream from a source buffer into an output buffer using a code tree stored in a context structure.
- `advance_bit_shift_register_pair`: Loops 16 times, each iteration shifting the 32-bit pair of global words at offsets 7080 and 7082 left by two bits while feeding in feedback derived from an XOR of the upper word with itself shifted left by one.
- `draw_rectangles_from_parameters`: Saves registers d4 through d7 and a2, then reloads four word parameters from offset 24 on the stack.
- `clip_and_blit_sprite_row`: Clips a rectangular region against four global boundary values stored at addresses 30186, 30188, 30194, and 30196, then computes a source pointer into a sprite descriptor table indexed by row and column.
- `frag_move_adda_btst_bne`: Short code fragment that copies 0 to the memory at an offset from a1, then copies a0 to the memory at an offset from a1 (2 times in a row), then copies d7 to the memory at an offset from a1, then adds 8000 to a0, then tests bit 6 of the memory at an offset from a1, then branches if the last result was not zero.
- `frag_move_adda_btst_bne_2`: Short code fragment that copies 0 to the memory at an offset from a1, then copies a0 to the memory at an offset from a1 (2 times in a row), then copies d7 to the memory at an offset from a1, then adds 8000 to a0, then tests bit 6 of the memory at an offset from a1, then branches if the last result was not zero.
- `frag_move_adda_btst_bne_3`: Short code fragment that copies 0 to the memory at an offset from a1, then copies a0 to the memory at an offset from a1 (2 times in a row), then copies d7 to the memory at an offset from a1, then adds 8000 to a0, then tests bit 6 of the memory at an offset from a1, then branches if the last result was not zero.
- `initialize_sprite_descriptor_fields`: Stores zero at offset 114 of the structure in a1, copies a0 into offsets 72 and 84, and stores d7 into offset 88.
- `blit_sprite_row_with_clipping`: Clips a horizontal span against global boundary values, looks up a 16-byte descriptor from a table indexed by a type value and copies it into a local buffer, then computes a source address in a chip-memory bitmap using the x-coordinate scaled by 8 and y-coordinate multiplied by a stride derived from the width.
- `frag_bclr_adda_dbra_movem_rts`: Short code fragment that clears bit d1 of the memory at a0, then clears bit d1 of the memory at an offset from a0 (3 times in a row), then adds d2 to a0, then loops back while counting down d3, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that copies several registers to or from memory, then copies d3 to the stack, then copies d1 to the stack, then copies d2 to the stack, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then adds 10 to a7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bset_bclr_adda_dbra_movem_rts`: Short code fragment that sets bit d1 of the memory at a0, then sets bit d1 of the memory at an offset from a0, then clears bit d1 of the memory at an offset from a0, then sets bit d1 of the memory at an offset from a0, then adds d2 to a0, then loops back while counting down d3, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_adda_rts_2`: Short code fragment that copies several registers to or from memory, then copies d3 to the stack, then copies d1 to the stack, then copies d2 to the stack, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then adds 10 to a7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bclr_adda_dbra_movem_rts_2`: Short code fragment that clears bit d1 of the memory at a0, then clears bit d1 of the memory at an offset from a0 (3 times in a row), then adds d2 to a0, then loops back while counting down d3, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_adda_rts_3`: Short code fragment that copies several registers to or from memory, then copies d3 to the stack, then copies d1 to the stack, then copies d2 to the stack, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then adds 10 to a7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bset_adda_dbra_movem_rts`: Short code fragment that sets bit d1 of the memory at an offset from a0, then adds d2 to a0, then loops back while counting down d3, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_adda_rts_4`: Short code fragment that copies several registers to or from memory, then copies d3 to the stack, then copies d1 to the stack, then copies d2 to the stack, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then adds 10 to a7, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `frag_move_rts`: Short code fragment that copies 33792 to the memory at an offset from a2, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_adda_dbra_movem_rts`: Short code fragment that adds d2 to a0, then loops back while counting down d3, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_adda_rts_5`: Short code fragment that copies several registers to or from memory, then copies d3 to the stack, then copies d1 to the stack, then copies d2 to the stack, then copies d1 to the stack, then copies d0 to the stack, then calls another routine, then adds 10 to a7, then returns.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 6 of the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `frag_move_rts_2`: Short code fragment that copies 33792 to the memory at an offset from a2, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1024 to the memory at an offset from a2, then returns.
- `render_map_tile_with_blt`: Looks up a tile descriptor from a table indexed by a parameter, reads its width and height bytes, optionally flips the tile via a helper routine, then clips both dimensions against screen boundary globals.
- `blit_map_tile_via_copper`: Reads two bytes from a tile descriptor pointed to by a parameter structure to get width and height, clips them against screen boundary globals, then programs the Amiga blitter registers (BLTCON0, BLTCON1, BLTA/B/C/DPTH, BLTAMOD, BLTBMOD, BLTAFWM, BLTALWM, BLTSIZE) and triggers a blit via a copper list at chip memory to copy tile data from the source buffer to the display bitmap.
- `swap_and_translate_byte_pairs`: Uses a block width from d6 and height from d7 to iterate over a buffer pointed to by a0, swapping bytes between symmetric positions (forward from the start and backward from the end of each row) while mapping each byte through a 256-entry translation table at global offset 70AC before storing.
- `parse_format_string_tokens`: Saves registers, loads pointers from the stack frame and a global address, then enters a loop that reads bytes from a format string pointed to by a4.
- `frag_cmp_bne_bsr_bra`: Short code fragment that compares d0 with 108, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmp_bne_movea_move_bsr_bra`: Short code fragment that compares d0 with 115, then branches if the last result was not zero, then copies a fixed memory address to a5, then copies the memory at a5 (advancing a5) to d1, then copies a5 to a fixed memory address, then copies d1 to a5, then calls another routine, then jumps to another point in the code.
- `frag_cmp_beq_bne_clr_bra`: Short code fragment that compares d0 with 37, then branches if the last result was zero, then compares d0 with 73, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d0 with 78, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_bsr_move_bra`: Short code fragment that compares d0 with 70, then branches if the last result was not zero, then calls another routine (2 times in a row), then copies d1 to a fixed memory address, then copies d2 to a fixed memory address, then copies d3 to a fixed memory address, then copies d4 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_bsr_move_bra_2`: Short code fragment that compares d0 with 67, then branches if the last result was not zero, then calls another routine (2 times in a row), then copies d1 to a fixed memory address, then copies d2 to a fixed memory address, then copies d3 to a fixed memory address, then copies d4 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_lea_bra`: Short code fragment that calls another routine, then loads the address of the memory at an offset from a2 into a2, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_move_sub_cmpi_bls_subq_rts`: Short code fragment that copies the memory at a4 (advancing a4) to d0, then subtracts 48 from d0, then compares d0 with 10, then branches if the comparison was lower or same (unsigned), then subtracts 7 from d0, then returns.
- `frag_movea_move_lea_bsr_bra`: Short code fragment that copies a fixed memory address to a5, then copies the memory at a5 (advancing a5) to d0, then copies a5 to a fixed memory address, then loads the address of a fixed memory address into a5, then copies an address to d1, then calls another routine, then jumps to another point in the code.
- `format_number_as_decimal_string_2`: Reads a two-byte value from a global pointer, advances that pointer by two, then converts the number to decimal digits into a buffer at global offset 71C2 by repeatedly calling a helper routine with divisors 10000, 1000, 100, 10, and 1.
- `frag_cmpi_bne_move_lea`: Short code fragment that compares the memory at an offset from a5 with 0, then branches if the last result was not zero, then copies 48 to the memory at an offset from a5, then loads the address of a fixed memory address into a5.
- `frag_move_bsr_movea_tst_beq_lea_bra`: Short code fragment that copies the memory at a5 (advancing a5) to d0, then copies a5 to the stack, then calls another routine, then copies the top of the stack to a5, then tests d0, then branches if the last result was zero, then loads the address of the memory at an offset from a2 into a2, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_addq_sub_bcc_add_rts`: Short code fragment that copies 47 to d3, then adds 1 to d3, then subtracts d1 from d0, then branches if the carry flag is clear, then adds d1 to d0, then copies d3 to the memory at a5 (advancing a5), then returns.
- `unpack_words_into_byte_globals`: Saves registers, reads a 16-bit word from offset 8 of the stack frame and calls a subroutine that splits it into four bytes returned in d1 through d4, storing those bytes into consecutive global addresses starting at one base.
- `blit_sprite_with_mask_table`: Sets up a stack frame, saves all data and address registers, then loads two word pointers from offsets 8 and 10 of the frame, a long pointer from offset 12, and a global table address into a1.
- `test_bits_and_negate_words`: Tests bits 0 through 3 of d0 individually; for each bit that is set, it stores the bitwise complement (NOT) into the corresponding word register d1, d2, d3, or d4 respectively.
- `blit_sprite_bitmask_to_planes`: Computes a destination pointer from a base address, column offset, and row stride of 40 bytes, then loops up to eight times reading source bytes from a sprite data table.
- `write_bitmask_sprite_pixels`: Loops over sprite data bytes read from a source table, masks each byte with four global color-mask bytes at consecutive addresses, shifts the results left by a variable amount, and writes the resulting 16-bit patterns into four interleaved bitplane word locations spaced 32768 bytes apart (offsets 0, 32768, 65536, 98304 from a base pointer), advancing the destination by 20 bytes per iteration.
- `update_bitmask_planes_3`: For each iteration controlled by d6, clears bits using a mask in d5 and sets new bit patterns from d0-d3 into four interleaved byte planes at offsets 1, 2, 32769, 32770, a fixed address, a fixed address, a fixed address, and a fixed address from a4, then shifts d0-d3 and d5 right by 8 bits to process the next byte column.
- `frag_moveq_cmpa_bcs_addq_bra`: Short code fragment that loads 7 into d6, then compares a5 with a4, then branches if the carry flag is set, then adds 1 to a1, then jumps to another point in the code.
- `blit_sprite_bitmask_planes`: Loops over sprite data bytes read sequentially from a source table pointed to by a1, replicating each byte into four copies and applying per-plane color masks from consecutive global mask bytes at addresses 29100 through 29107.
- `update_bitmask_planes_2`: Loops seven times, each iteration masking four bytes at offsets 2, 32770, 65538 and 98306 from a base pointer in a4 with a mask byte in d5, then OR-ing in the low bytes of d0 through d3 respectively.
- `copy_sequential_words`: Calculates a source address by adding an offset to a routine address, then copies a word and three words from that source and destination to another location before returning.
- `clear_bit_in_four_planes`: Computes a byte address within a global bitmap table using two 16-bit parameters (x and y) with a stride of forty bytes per row, then clears the corresponding bit in that byte across four separate planes spaced eight thousand bytes apart.
- `clear_bit_four_plane_bytes`: Clears one bit in four bitplane bytes at an address held in a pointer register, with the bit number taken from a register.
- `set_bit_in_four_plane_bitmap`: Writes bit (D1 AND 7) across four bitplane memory regions at offsets 0, 8000, 16000, and 24000 from a base pointer in A0, setting or clearing the bit according to a hardcoded pattern of 16 combinations.
- `blit_masked_bitmap_columns`: Clips a rectangular region against screen boundary globals, computes a source pointer into a bitmap plane using 40-byte line stride, then uses the Amiga blitter to copy up to four columns of 64-pixel-tall data across four bitplane memory regions (each 8000 bytes apart), applying per-column masking from a bitmask in d4 and XOR-masking with first-mipmap lookup tables.
- `xor_mask_and_blit_columns`: XORs a global variable with the value in d4, then for each set bit in the result toggles a word at offsets 0, 2, 6, or 10 of a local table by XORing with 16896.
- `and_mask_column_four_planes`: ANDs a 16-bit mask into a column of words across four bitplanes, stepping down the rows with a 40-byte pitch to clear the masked bits.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a7 to a fixed memory address (2 times in a row), then returns.
- `frag_move_asr_add_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then copies d0 to a fixed memory address, then shifts d0 right by 4, then copies d0 to a fixed memory address, then copies the memory at an offset from a7 to d0, then copies d0 to a fixed memory address, then adds 15 to d0, then shifts d0 right by 4, then copies d0 to a fixed memory address, then returns.
- `frag_move_mulu_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then multiplies d0 by 40 (unsigned), then copies d0 to a fixed memory address, then copies the memory at an offset from a7 to d0, then multiplies d0 by 40 (unsigned), then copies d0 to a fixed memory address, then returns.
- `wait_blitter_idle_keep_value`: Spins while the blitter busy flag is set, then returns its data register unchanged.
- `compare_strings_case_insensitive`: Reads bytes from two pointers passed on the stack, converting lowercase letters (a through z) to uppercase by subtracting 32.
- `read_and_verify_disk_sector`: Reads two blocks of data from a global device pointer using a read command routine, then calls another routine to process the result.
- `search_table_for_matching_string`: Loops up to fifty times over entries in a table pointed to by a global variable, advancing by twenty bytes per entry, calling a case-insensitive string comparison on each.
- `frag_link_move_muls_movea_adda_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then multiplies d0 by 20 (signed), then copies d0 to a0, then adds a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a5, then returns.
- `frag_link_move_subq_asl_lea_bsr_addq_un`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then subtracts 1 from d0, then shifts d0 left by 3, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to the stack, then calls another routine, then adds 2 to a7, then removes the stack frame held in a5, then returns.
- `validate_string_and_return_result`: Pushes the caller's parameter onto the stack and calls another routine to process it, then checks whether the returned word in d0 equals negative one; if not, it clears d0 to zero before restoring d4 and returning.
- `frag_move_bsr_addq_bra`: Short code fragment that copies d4 to the stack, then calls another routine, then adds 2 to a7, then jumps to another point in the code.
- `conditionally_read_disk_block`: Tests a global flag word and, if nonzero, calls a read command routine with a size of five hundred twelve bytes from a global pointer.
- `modify_table_entry`: Modifies an entry in a table using 8-byte strides based on an index.
- `check_and_load_aligned_block`: Masks the input parameter with a fixed address to align it to a 512-byte boundary and compares it against a global variable; if they match, it returns one immediately, otherwise it calls another routine, stores the aligned value into that global variable, and issues a read of 512 bytes from the stored address.
- `copy_bytes_between_buffers`: Copies a count of bytes (from stack parameter 16) from a source pointer (stack parameter 12) to a destination pointer (stack parameter 8), incrementing both pointers one byte at a time in a loop.
- `write_aligned_disk_blocks`: Computes an entry in a table of 20-byte descriptors from a parameter shifted left by 3 bits added to a global base, checks for a type value of 1005 at offset 4, and clamps the byte count to the available space.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_link_move_add_moveq_lsr_asl_unlk_r`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then adds 511 to d0, then loads 9 into d1, then shifts d0 right by d1, then loads 9 into d1, then shifts d0 left by d1, then removes the stack frame held in a5, then returns.
- `dispatch_disk_write_or_flush`: Computes an entry in a table by shifting a parameter left by 3 bits and adding it to a global base address.
- `flush_remaining_buffer_sector`: Computes a descriptor pointer by multiplying a word at offset 6 of the structure in a3 by 20 and adding a global base.
- `copy_remaining_buffer_chunk_2`: Compares d5 against d6; if d5 is not greater than d6, it copies d5 bytes from a source computed as the global buffer base plus 512 minus d6 to the destination at offset 12 of the frame, sets a global flag word to one, adds d5 to the value at a3, and returns d4 in d0.
- `copy_remaining_buffer_chunk`: Advances a destination pointer by the current chunk size, computes a source address offset back from a global buffer base, calls a byte-copy routine for that chunk, then sets a global flag to one.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `allocate_and_register_file_slot`: Checks whether the command code at offset 12 of the frame equals 1006 and calls another routine; if that returns nonzero it exits with zero.
- `process_pending_disk_requests`: Computes an index from the parameter multiplied by eight into a structure array, checks if the word at offset 4 equals 1006, and if so stores data into a file table entry and calls another routine with two parameters of 1024 each.
- `send_paired_io_commands_with_retry`: Loops up to three times, each iteration setting fields in a global I/O structure (command 11 at offset 28, size 5632 at offset 36, source address from parameter 8 at offset 40, destination from parameter 12 at offset 44) and calling a library routine via a function pointer.
- `frag_subq_tst_bgt_moveq_bra`: Short code fragment that subtracts 1 from d4, then tests d4, then branches if the comparison was greater, then loads 0 into d0, then jumps to another point in the code.
- `allocate_buffer_and_load_data_blocks`: Allocates 5632 bytes of memory via another routine; if allocation fails it falls back to a global pointer.
- `initialize_device_and_load_data`: Increments a block counter and address offset in a loop until the counter reaches one hundred sixty, then clears two fifty-six long entries at a structure pointed to by a local variable.
- `issue_read_command_type_two`: Populates a global I/O structure with command code 2 at offset 28, a size from parameter 3 at offset 36, a source address from parameter 1 at offset 40, a destination from parameter 2 at offset 44, and a reply pointer from a global variable at offset 48.
- `issue_read_command_type_three`: Populates a global I/O structure with command code 3 at offset 28, a size from parameter 3 at offset 36, a source address from parameter 1 at offset 40, a destination from parameter 2 at offset 44, and a reply pointer from a global variable at offset 48.
- `issue_command_code_nine`: Clears the long at offset 36 of a global I/O structure, sets command code 9 at offset 28, stores a global pointer at offset 48, then calls a library dispatch routine.
- `issue_command_code_four`: Sets command code 4 at offset 28 of a global I/O structure, stores a global pointer at offset 48, then calls a library dispatch routine.
- `frag_link_movea_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to a0, then copies 15 to the memory at an offset from a0, then copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a5, then returns.
- `release_allocated_resources`: Checks several global pointers for non-null before releasing them: it calls a release routine on a graphics base pointer, frees a buffer of size 56 bytes from that same base, frees two memory blocks of sizes 1024 and 512 bytes from separate global pointers if they are non-null, and finally calls another cleanup routine on the first global pointer.
- `allocate_disk_buffers_and_init`: Allocates three memory blocks by calling an allocation routine: first 1024 bytes with attribute 2 stored into a global pointer, then 512 bytes with attribute 2 stored into another global pointer, then a block of size zero stored into a third global.
- `frag_pea_move_jsr_addq_tst_bne_moveq_br`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `initialize_disk_from_device_handle`: Pushes three arguments onto the stack: a zero, a global device handle pointer, and another zero, then calls an initialization routine.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_movem_move_bra`: Short code fragment that copies several registers to or from memory, then copies a0 to d0, then copies the memory at an offset from a7 to d1, then jumps to another point in the code.
- `copy_bytes_with_counter`: Copies bytes one at a time from the buffer in a1 to the buffer in a0 using a post-increment loop controlled by d1, then increments d1 by 1 and branches forward.
- `clear_memory_block`: Clears a block of memory starting at the address in a0 one byte at a time, using a dbra loop counter, and returns.
- `frag_movem_moveq_move_cmpa_bne_rts`: Short code fragment that copies several registers to or from memory, then loads 0 into d0, then copies the memory at an offset from a7 to d0, then compares a1 with a0, then branches if the last result was not zero, then returns.
- `frag_bls_adda_bra`: Short code fragment that branches if the comparison was lower or same (unsigned), then adds d0 to a0, then adds d0 to a1, then jumps to another point in the code.
- `frag_move_dbra_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to the memory just below a1 (moving a1 down), then loops back while counting down d0, then returns.
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one byte at a time, using a dbra loop counter, and returns.
- `copy_string_with_limit`: Scans past a null-terminated string at the pointer on the stack to find its end, then copies up to 32767 bytes from a second stack argument into that position, stopping early if a null byte is encountered and appending a null terminator if the source was not exhausted.
- `frag_move_bra`: Short code fragment that copies 32767 to d0, then jumps to another point in the code.
- `strncmp`: Compares up to the given count of bytes from two string pointers, returning zero when equal, one when the first is greater, and minus one when smaller.
- `frag_movea_move_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d0, then copies the memory at an offset from a7 to a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `compute_absolute_value_pair`: Negates the long in d0 if it is negative, incrementing a counter in d4 by one, then negates the long in d1 if it is also negative.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `divide_32bit_by_16bit`: Performs unsigned division of a 32-bit value in d0 by a 16-bit divisor in d1; when the high word of the divisor is nonzero it falls through to a separate routine, otherwise it divides the high and low words of d0 separately by the divisor and packs the quotient into d0 and remainder into d1.
- `swap_and_rotate_words`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtractions fifteen times.
- `frag_movea_move_tst_bne_suba_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts d0 from a0, then copies a0 to d0, then subtracts 1 from d0, then returns.
- `call_library_vector_168`: Library stub: loads a library base from a global variable and calls the library function at offset minus 168 of that base, returning its result to the caller.
- `call_library_vector_450`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `allocate_sixty_five_thousand_bytes`: Pushes the constant 65535 onto the stack and calls another routine that allocates memory of that size, then compares the returned pointer in d0 against negative one; if equal it clears d0 to zero before restoring registers and returning.
- `allocate_and_initialize_structure`: Pushes two constants onto the stack and calls a memory allocation routine, storing the result in a2.
- `initialize_structure_from_source`: Copies fields from a source structure at offset 8 in a5 into a destination structure in a2, setting byte fields at offsets 8, 9, 14, and 15, then calls another routine with zero to store a result at offset 16 of the destination; if the long at offset 8 of the source is nonzero it passes the destination pointer to yet another routine.
- `frag_pea_jsr_addq_move_bra`: Short code fragment that pushes the address of the memory at an offset from a2 onto the stack, then calls another routine, then adds 4 to a7, then copies a2 to d0, then jumps to another point in the code.
- `release_and_reset_record`: If the pointer at offset 10 is set, calls an unnamed release routine on the record first.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `frag_link_move_tst_bne_moveq_movea_unlk`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then tests the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `frag_pea_move_jsr_movea_tst_addq_bne_mo`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then copies d0 to a2, then tests d0, then adds 8 to a7, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 5 to the memory at an offset from a2, then copies the memory at an offset from a5 to the memory at an offset from a2 (2 times in a row), then copies a2 to d0, then jumps to another point in the code.
- `frag_link_move_movea_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a2 to the stack, then copies the memory at an offset from a5 to a2, then copies a2 to d0, then branches if the last result was not zero, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `frag_move_moveq_jsr_addq_bra`: Short code fragment that copies 255 to the memory at an offset from a2, then copies an address to the memory at an offset from a2 (2 times in a row), then loads 0 into d0, then copies the memory at an offset from a2 to d0, then copies d0 to the stack, then copies a2 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_120`: Library stub: loads a library base from a global variable and calls the library function at offset minus 120 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_174`: Library stub: loads a library base from a global variable and calls the library function at offset minus 174 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_162`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_456_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.

### Full Metal Planete (1989)(Infogrames).adf bytes 114176-125952 (code never loaded by a reference run)

- `enable_dma_and_start_audio`: Writes 15 to DMACON to enable DMA channels and 1920 to INTENA to configure interrupts, then pushes three arguments (7, a data address from PC-relative memory, and an address at offset -12160 from a4) onto the stack and calls another routine to set up audio parameters.
- `enable_dma_clear_audio_slots`: Writes 15 to DMACON and 1920 to INTENA, calls another routine with three arguments to configure audio, then loops four times clearing a 16-bit word at successive offsets of 18 bytes each starting from offset -12254 relative to a4.
- `setup_audio_parameters`: Writes byte value 2 at offset 8 and byte value 216 (216) at offset 9 of the structure pointed to by the first stack argument, stores a long from the third stack argument into offset 18 of that structure, then calls a library function passing the structure pointer and a second stack argument.
- `frag_or_move_rts_2`: Short code fragment that merges 32768 into d1, then copies d1 to a fixed memory address, then returns.
- `parse_percent_format_specifier`: Reads bytes sequentially from the buffer pointed to by a4, checking each against the percent character (37); if a byte is not zero and not 37 it branches away, but when 37 is found it reads the next byte and compares it to 100, branching again if they differ, otherwise calling another routine before looping back.
- `frag_cmp_bne_bsr_bra_2`: Short code fragment that compares d0 with 108, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `pop_format_entry_call_handler`: Compares d0 against the value 115 (the character 's'); if not equal it exits.
- `frag_cmp_beq_bne_clr_bra_2`: Short code fragment that compares d0 with 37, then branches if the last result was zero, then compares d0 with 73, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_bra_2`: Short code fragment that compares d0 with 78, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `handle_format_character_f`: Compares d0 against the character 'F' (70); if not equal it branches away.
- `handle_command_code_sixty_seven`: Compares d0 against sixty-seven and, if equal, calls two subroutines via bsr.
- `frag_bsr_lea_bra_2`: Short code fragment that calls another routine, then loads the address of the memory at an offset from a2 into a2, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_move_sub_cmpi_bls_subq_rts_2`: Short code fragment that copies the memory at a4 (advancing a4) to d0, then subtracts 48 from d0, then compares d0 with 10, then branches if the comparison was lower or same (unsigned), then subtracts 7 from d0, then returns.
- `frag_movea_move_lea_bsr_bra_2`: Short code fragment that copies a fixed memory address to a5, then copies the memory at a5 (advancing a5) to d0, then copies a5 to a fixed memory address, then loads the address of a fixed memory address into a5, then copies an address to d1, then calls another routine, then jumps to another point in the code.
- `format_number_as_decimal_string`: Reads a 16-bit word from a buffer pointed to by a global pointer in a5, advances the pointer past it, then repeatedly calls another routine with divisors 10000, 1000, 100, 10, and 1 to convert the number into decimal digits stored at a fixed buffer.
- `frag_cmpi_bne_move_lea_2`: Short code fragment that compares the memory at an offset from a5 with 0, then branches if the last result was not zero, then copies 48 to the memory at an offset from a5, then loads the address of a fixed memory address into a5.
- `iterate_bytes_calling_handler`: Reads successive bytes from a buffer pointed to by a5, post-incrementing a5 each iteration, and calls a subroutine with each byte while preserving a5 on the stack.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_addq_sub_bcc_add_rts_2`: Short code fragment that copies 47 to d3, then adds 1 to d3, then subtracts d1 from d0, then branches if the carry flag is clear, then adds d1 to d0, then copies d3 to the memory at a5 (advancing a5), then returns.
- `bit_test_and_negate_words`: Initializes registers d1 through d4 to zero, then tests bits 0 through 3 of d0 in sequence; for each bit that is set it applies a bitwise NOT (complement) to the corresponding word register (d1 for bit 0, d2 for bit 1, d3 for bit 2, d4 for bit 3).
- `blit_masked_pixels_to_bitplanes_2`: Reads source bytes from a buffer indexed by a sprite row offset, ANDs each byte with four global mask bytes loaded from a table at offset 19B0 to produce four nibble masks and their complement, then loops seven times writing the masked and inverted values into two sets of four bitplane memory locations spaced 40 words apart, advancing the destination pointer by 20 words per iteration.
- `blit_masked_pixels_to_bitplanes`: For each iteration controlled by a counter in d6, reads one source byte from the buffer in a1, ANDs it with four separate global mask bytes at consecutive addresses, left-shifts each result by the bit count in d4, and ORs the combined inverse into a 16-bit word at the current pointer in a4 while ORing each shifted value into that word.
- `update_pixel_mask_planes`: For each iteration controlled by a counter in d6, applies a mask from d5 and four source bytes from d0–d3 into two sets of four memory locations at offsets 1, 2, 8001, 8002, 16001, 16002, 24001, and 24002 from a4 using AND-then-OR byte operations, then shifts d0–d3 and d5 right by eight bits before advancing a4 by 40 decimal bytes and looping.
- `frag_moveq_cmpa_bcs_addq_bra_2`: Short code fragment that loads 7 into d6, then compares a5 with a4, then branches if the carry flag is set, then adds 1 to a1, then jumps to another point in the code.
- `blit_masked_pixels_to_bitplanes_3`: Reads one source byte from the buffer in a1, duplicates it into four copies, then applies per-plane AND/OR masking using four pairs of global mask bytes (at offsets 6284–6287 and 6292–6295) to produce masked and unmasked word values for each plane.
- `update_bitmask_planes`: Loops over seven 40-byte structures pointed to by a4, applying AND/OR operations with mask data from d5 and source bytes from d0-d3 at offsets 1, 2, 16001, 16002, 32001, 32002, and 48001 within a larger memory region.
- `frag_link_move_muls_movea_adda_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then multiplies d0 by 20 (signed), then copies d0 to a0, then adds a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a5, then returns.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_move_bsr_addq_bra_2`: Short code fragment that copies d4 to the stack, then calls another routine, then adds 2 to a7, then jumps to another point in the code.
