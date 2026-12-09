# Game 6140 (Cortex (1988)(ECP)(AU)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06140). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (921984 top-level bytes in 28 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 189 of 189 named (0 author symbols), 189 of 189 described (59 by rule, 108 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1232 of 1232 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 32704 bytes, 79 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5713 of 6865 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 240035 |
| code | 29102 |
| data | 56250 |
| padding | 8309 |
| unused | 588288 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cortex (1988)(ECP)(AU).adf:LOADER | 2 | 465 | 43 |
| Cortex (1988)(ECP)(AU).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2862 | 66 |
| Cortex (1988)(ECP)(AU).adf:SPACE (raw code file, load address unknown) | 1 | 3528 | 79 |

## Cases handled

- runtime segment an address: 939 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Cortex (1988)(ECP)(AU)/Cortex (1988)(ECP)(AU).adf:SPACE: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Cortex (1988)(ECP)(AU)/Cortex (1988)(ECP)(AU).adf:PALLET5: raw file found loaded verbatim in runtime segment an address at an address; classified through the recovered segment
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Cortex (1988)(ECP)(AU).adf:LOADER

- `initialize_and_launch_game`: Saves the stack pointer and ExecBase, checks whether the current task has a message port and retrieves a message if so, then allocates chip memory in a retry loop.
- `frag_tst_beq_jsr_movea_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then loads 0 into d0, then copies a fixed memory address to a7, then returns.
- `combines_bitplane_rows_into_buffer`: Loops over a block of 16-bit words starting at a fixed source address, ORs five source rows together and inverts the result into one destination row, and copies the source rows to five further destination rows at fixed offsets.
- `call_super_state`: Wrapper that calls the exec library function SuperState and returns its result to the caller.
- `call_user_state`: Wrapper that calls the exec library function UserState and returns its result to the caller.
- `frag_movea_lea_moveq_jsr_move_beq_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `examine_disc_directory`: Calls another routine with a device name string, then opens that device using dos.Lock with access mode -2 (shared).
- `lists_directory_entries_until_done`: Repeatedly calls the DOS directory-scan call on a directory handle, and for each entry found calls two other routines; when the scan returns zero it reads the DOS error code, then closes the handle.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_move_movea_jsr_tst_rts`: Short code fragment that copies a1 to d1, then copies d0 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `writes_null_terminated_string`: Counts the bytes of the null-terminated string at the address in d0 by scanning forward one byte at a time, then passes the string and that count to the DOS write call on the standard output handle.
- `frag_move_bsr`: Short code fragment that copies 10 to d0, then calls another routine, then copies 13 to d0.
- `frag_movem_move_lea_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies d0 to the memory at a1, then copies a1 to d2, then copies 1 to d3, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_movea_jsr_tst_rts_2`: Short code fragment that copies a fixed memory address to d1, then copies 500 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `read_characters_into_buffer`: Saves all registers, then loops reading characters via a subroutine call; backspace (8) and delete (127) decrement a pointer into a buffer at offset 1038, while carriage return (13) terminates the loop.
- `frag_clr_suba_move_movem_rts`: Short code fragment that clears the memory at a2 (advancing a2), then subtracts 1036 from a2, then copies a2 to a fixed memory address, then restores saved registers from the stack, then returns.
- `clear_byte_and_decrement_pointer`: Compares the pointer in a2 against 1036; if equal, branches away.
- `frag_move_lea_movea_jsr_clr_rts`: Short code fragment that copies 1 to d3, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies a1 to d2, then copies a fixed memory address to a6, then calls another routine, then clears d0, then copies a fixed memory address to d0, then returns.
- `frag_move_bsr_beq_rts`: Short code fragment that copies 1006 to d2, then calls another routine, then branches if the last result was zero, then copies an address to d2, then copies an address to d3, then calls another routine (2 times in a row), then returns.
- `load_all_game_resources`: Sequentially opens twenty DOS files by name, loading each file's contents into a specific memory region defined by a destination address and size pair; after successfully loading the first (largest) file it calls a setup routine before continuing with the remaining nineteen.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_3`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_4`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_5`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_6`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_7`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_8`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_9`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_10`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_11`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_12`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_13`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_14`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_15`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_16`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_17`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_18`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_19`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_20`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.

### Cortex (1988)(ECP)(AU).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_interrupts_and_clear_memory`: Sets a global word to 1, zeroes 1024 longwords starting at chip RAM address 61440, sets another global word to 1, stores a routine pointer into a global vector slot, writes two consecutive values (32820 then 16331) to the INTENA register (enabling interrupts), calls a subroutine, clears memory from a fixed address up to a fixed address in a loop, writes 32820 to INTENA again, and jumps to another routine.
- `handle_vblank_interrupt`: Increments a global frame counter, then checks INTREQR for bit 4 (vertical blank).
- `reset_game_state_and_select_level`: Sets the stack pointer, writes 2 to DMACON, clears a game-state flag, zeroes two memory regions (from 48640 to 61440 and from 61440 for 3199 longwords), then enters a loop incrementing a counter until it reaches an address or a sub-routine sets a status word.
- `initialize_level_and_run_frame`: Clears game state variables, selects a level-specific data pointer based on a level index, initializes camera position and scroll counters, then calls multiple sub-routines to process entity spawning, object state machines, sprite display updates, collision detection, and screen scrolling.
- `copies_data_with_offset`: Copies word data from two source addresses to a destination at address with fixed offsets of 0, 2560, 5120, 7680, and 10240 bytes across 8 iterations in a nested loop over 3 rows.
- `conditionally_copies_four_blocks`: Tests two global word variables in pairs and conditionally calls another routine four times, each time passing a source address loaded into a0 and a destination address loaded into a1; the callee copies data from the source to the destination.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `update_game_state`: Updates game state variables based on input conditions and manages sprite placement logic, including boundary checks and memory updates for game objects.
- `process_two_object_entries`: Loads the address of a global object table into a0, then checks if the word at that address equals -1; if not, calls a subroutine.
- `process_object_collision_detection`: Processes object collision detection by comparing coordinates with tile data entries and updating object state when overlaps occur.
- `check_entity_screen_proximity`: Checks a guard flag at a global variable and if zero, iterates up to 128 entries of 32 bytes each in a table starting at address a fixed address, skipping inactive entries whose type word is minus one.
- `frag_movea_move_cmpi_beq_lea_dbra_rts`: Short code fragment that copies an address to a0, then copies 15 to d7, then compares the memory at a0 with 65535, then branches if the last result was zero, then copies 255 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `process_entity_state_machine`: Iterates through a table of 13 entries spaced 32 bytes apart, decrementing a countdown at offset 12 for each active entry (first word not -1) and dispatching to a state handler when it reaches zero.
- `advance_entity_state_counter`: Increments a 16-bit counter at offset 10 of the structure pointed to by a0, resetting it to zero and storing 4 at offset 12 when it reaches 6 after calling another routine.
- `advance_sprite_animation_frame`: Increments a frame counter at offset 10 of the sprite structure in a0, resetting it to zero and calling a helper routine when it reaches 8; otherwise stores animation state 2 at offset 12.
- `initializes_and_processes_entries`: Stores minus one as a word at the address in a0, then loops up to 5 times through entries spaced 8 bytes apart starting at offset 16 from a0.
- `finds_empty_entry_and_initializes`: Searches a table of 13 entries spaced 32 bytes apart starting at a fixed address for one whose first word equals minus one.
- `manages_table_entry_counter`: Decrements a global counter and returns if it remains non-negative.
- `update_object_state_machine`: Iterates over an array of objects starting at a fixed memory location, dispatching each object's behavior through a switch on its type field (values 1 through 6).
- `frag_and_asl_add_movea_rts`: Short code fragment that masks d0 with 15, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then adds the memory at a2 (advancing a2) to d2, then adds the memory at a2 to d3, then returns.
- `frag_and_asl_add_movea_rts_2`: Short code fragment that masks d0 with 15, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then adds the memory at a2 (advancing a2) to d2, then adds the memory at a2 to d3, then returns.
- `spawns_entity_from_wave_data`: Checks a global flag and returns if zero, then decrements a delay counter and returns if still positive.
- `clear_buffers_and_copy_tile_data`: Clears four longwords at a fixed address in a loop until reaching a boundary, then calls another routine and restores d0.
- `increments_digit_characters_with_carry`: Loops over a count in d0, processing bytes starting at a global address.
- `frag_movea_jsr_cmpa_bne_rts`: Short code fragment that copies an address to a0, then copies 49617 to a3, then calls another routine, then compares a0 with an address, then branches if the last result was not zero, then returns.
- `copies_sprite_data_to_bitplane`: Reads a byte from a0, substitutes 58 for space (32), computes a source offset by shifting right by 2 and multiplying by 160, then adjusts by bits 1 and 0 of the byte to add 1 or 16.
- `update_cursor_grid_position`: Enables DMA via DMACON, calls a setup routine, then copies 8 bytes from a source table (replacing space characters with semicolons) into a working buffer.
- `frag_jsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `initialize_tile_data`: Clears a global 16-bit variable and tests it; if nonzero, calls another routine with d0 set to 1.
- `process_masked_sprite_elements`: Reads sequential bytes from a buffer in a0, computes a chip memory address by masking d0 with 255, multiplying d1 by 640, adding the result to d0 plus a base of an address, and calls another routine with that address.
- `copies_masked_sprite_to_bitplane`: Reads a byte from a0, masks it with 63, computes a source offset by shifting right by 2 and multiplying by 160, then adjusts by bits 1 and 0 to add 1 or 16.
- `frag_move_dbra_rts_2`: Short code fragment that copies 65535 to d0, then loops back while counting down d0, then returns.
- `frag_move_sub_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `walks_linked_list_applying_patches`: Computes a target value from two global variables and walks a linked list pointed to by a global pointer.
- `copy_sprite_data_grid`: Copies 16-bit word data from a source table at address a fixed address (indexed by values read from a pointer table) into a destination area at 48640, arranged in a grid of 2 rows and 20 columns.
- `copy_and_mask_sprite_planes`: Calls another routine, then iterates over 16 descriptor entries at a fixed chip memory address, each 32 bytes apart.
- `copy_sprite_planes_conditionally`: Iterates over 16 entries starting at a descriptor table in chip memory, checking each entry's first word for sentinel values.
- `process_sprite_block_data`: Iterates through a list of sprite entries, calculating screen coordinates and copying 32-byte blocks from a source table at a fixed address into a working buffer at a fixed address.
- `compute_quadrant_table_offset`: Computes the absolute differences between two coordinate pairs held in registers d0/d2 and d1/d3, setting direction bits based on which value is larger.
- `compute_direction_with_proximity_check`: Computes absolute differences between two coordinate pairs in registers d0/d2 and d1/d3, setting direction bits, then multiplies the direction code by 10 to index into a table.
- `initialize_entry_flags_in_table`: Iterates over a fixed table of 64 entries starting at an absolute address, advancing by 16 bytes each iteration.
- `update_sprite_display_entries`: Iterates over up to 64 sixteen-byte sprite descriptors starting at a fixed table, computing each sprite's screen column relative to a global scroll value stored in another global variable.
- `scan_and_spawn_entities`: Computes a column offset from two global values, then scans a table of 128 entries at address a fixed address for active items whose vertical position falls within a valid range.
- `process_tile_data`: Shifts the structure pointed to by a6 upward by copying words from offset 160 down to offset 0, then loops eight times performing bitwise AND and OR operations between source data at a computed address in chip memory and destination data at a6, storing combined results back into the destination structure.
- `copy_sprite_attributes`: Computes a source address from values in d0 and d1 by shifting each right by four bits, multiplying d1 by 320, doubling d0, and combining them with a base offset, then copies nine words of attribute data from that location into specific global variables at consecutive addresses.
- `initialize_memory_blocks`: Fills three separate memory regions with the value -1: first 64 blocks of four longwords starting at a fixed address, then 2048 longwords starting at another fixed address, and finally 16 pairs of longwords spaced 32 bytes apart at a third fixed address.
- `copy_object_entries_to_buffer`: Uses an index in d0 to look up a pointer from a global table, then copies word data from the pointed-to structure into a buffer at a fixed address, writing groups of six words followed by a -1 terminator and repeating for subsequent entries until a -1 sentinel is found.
- `frag_subq_bcc`: Short code fragment that subtracts 2 from a fixed memory address, then subtracts 4 from the memory at an offset from a2, then subtracts 7 from an indexed entry from a0, then branches if the carry flag is clear.
- `copy_pattern_data_to_buffers_2`: Clears a global flag, then computes source addresses from a global index by multiplying it by four and adds two for a second pair.
- `shift_and_combine_coordinates`: Adds 112 to d0 and 44 to d1, clears d2, then tests bit 8 of d1 to conditionally set bit 2 of d2.
- `copy_pattern_data_to_buffers`: Computes two source addresses from a value in d0 by adding 128, multiplying by 192, and offsetting into chip memory, then loops sixteen times copying four words per iteration from each source into separate destination buffers pointed to by a4 and a5, finishing by writing zeros to terminate both buffers.
- `update_global_counter_and_accumulate`: Increments a global word variable by two, masks it with 65534 to keep it even, and writes it back.
- `iterate_tile_entries`: Iterates through tile data entries, performs arithmetic operations on coordinates, calculates memory addresses using bit shifts, and calls another routine to process the tile information.
- `update_object_data`: Loops up to six times reading entries from a structure at offset 16 of a0, copying words from the buffer in a1 into each entry, and when an entry's field at offset 6 is not -1, uses that value as an index multiplied by 16 into a table at a fixed address to write -1 as a termination marker.
- `copy_pattern_data_to_destination`: Uses the lower four bits of d0 to index a pointer from a global table, then copies words in a triple-nested loop: 20 words per inner iteration across 12 middle iterations with a 280-byte row offset, repeated 8 times with a 40-byte block offset, writing sequentially into a destination buffer at a fixed address.
- `frag_cmp_ori`: Short code fragment that compares d0 with d0, then merges 0 into d7 (3 times in a row).
- `copy_tile_data_to_buffer`: Uses the lower four bits of d0 to index a pointer from a global table, then copies 32 consecutive words from the pointed-to source data into a destination buffer at a fixed address using post-increment addressing.
- `process_tile_mapping_data`: Iterates over a grid of 40 columns by 12 rows, computing source and destination addresses from the loop counters, reading a word from a global table to determine a pattern offset multiplied by 160, then copying five words per iteration across 16 iterations into a destination buffer with fixed offsets of 0, 32768, 49152, and 65536 bytes.
- `increment_and_reset_counters`: Increments a global counter and returns unless its value masked with 15 equals zero.
- `copy_color_data_blocks`: Reads a word index from a source table, multiplies it by 160 to compute a source address offset from a base at chip memory, then copies five words per iteration into five destination locations spaced by fixed offsets (32768, 32768, 32768, 32768 bytes apart) using indexed addressing.
- `poll_joystick_or_advance_frame`: If a global flag is zero, reads joystick hardware registers (CIAA PRA and custom chip joystick data) and stores the decoded button/direction state into a global word.
- `read_joystick_input`: Reads joystick input from hardware registers, performs bitwise operations to determine button states, and stores the result in a global variable.
- `update_color_palette`: Reads a global word value, shifts it right by 3 and masks to compute an offset added to five base addresses in chip memory starting at an address.
- `initialize_display_registers`: Waits until bit 5 of the interrupt request register is set, then performs a delay loop of 1024 iterations.
- `frag_move_rts`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address.

### Cortex (1988)(ECP)(AU).adf:SPACE (raw code file, load address unknown)

- `init_chip_memory_and_interrupts`: Clears chip memory regions, sets up interrupt masks via INTENA, initializes DMA via DMACON, and zeroes multiple global state variables before calling sub-routines to load data tables.
- `initialize_and_process_table_entries`: Stores -1 at the entry pointed to by a0, then loops 5 times over 16-byte entries starting at offset 16 from a0.
- `frag_movem_movea_move_cmpi_beq_lea_dbra`: Short code fragment that saves registers on the stack, then copies an address to a1, then copies 13 to d1, then compares the memory at a1 with 65535, then branches if the last result was zero, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `initialize_entry_and_call_twice`: Copies words from offsets 2 and 4 of the source structure in a0 into the destination in a1, then sets type at offset 0 to 3, value at offset 6 to 196, clears offset 12, sets offset 14 to 3, and writes -1 at offsets 24 and 28.
- `frag_move_sub_bmi_rts`: Short code fragment that copies a fixed memory address to d0, then subtracts 1 from d0, then branches if the last result was negative, then copies d0 to a fixed memory address, then returns.
- `scan_table_entries_for_terminator`: Stores 2 into a global variable, then computes a pointer into a table at base address by shifting a global index left by 5 bits (multiplying by 32) and adding it to the base.
- `initialize_entry_and_call_twice_alt`: Copies words from offsets 2, 4, and 6 of the source in a0 into the destination in a1, sets type at offset 0 to 2, value at offset 6 to 45, clears offset 12, writes -1 at offsets 24 and 28, and stores 8 into a global variable.
- `iterate_sprite_array_entries`: Loops over an array of 32-byte sprite entries indexed by d7, checking each entry's type word at offset 0 against a sentinel value of negative one and branching to a separate handler if it does not match, then testing a global flag and skipping certain type values (two, three, or five) before advancing the pointer by 32 bytes and decrementing the loop counter.
- `check_object_screen_bounds`: Reads two global coordinate values into d0 and d1, then compares the object's position (offsets 2 and 4 from a0) minus offsets of 16 and 8 against those coordinates to determine whether the object is within a screen window.
- `dispatch_sprite_type_handler`: Compares the 16-bit type field at offset 0 of the sprite structure in a0 against values 1 through 6 and branches to the corresponding type-specific handler routine; if no match is found it falls through to a default exit path.
- `frag_move_sub_bmi_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a0, then branches if the last result was negative, then jumps to another point in the code.
- `update_sprite_state_and_render`: Dispatches on a state word at offset 14 of the sprite structure in a0, copying a value from offset 22 to offset 8 and branching to one of three handlers.
- `tick_sprite_timer_and_render`: Increments a 16-bit timer at offset 6 of the sprite structure in a0, wrapping it to 232 when it reaches 244; decrements a countdown at offset 18 and if it goes negative branches to a separate handler.
- `frag_clr_move_asl_add_movea_addi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then copies the memory at a2 (advancing a2) to the memory at an offset from a0, then copies the memory at a2 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_sprite_frame_and_position`: Increments a 16-bit frame counter at offset 6 of the sprite structure in a0, clamping it to 286 or 278 when it reaches 280 or 288 respectively, then decrements a countdown timer at offset 18 and branches to another routine if it goes negative.
- `frag_clr_move_asl_add_movea_addi_bra_2`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then copies the memory at a2 (advancing a2) to the memory at an offset from a0, then copies the memory at a2 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `advance_sprite_animation_frame_2`: Increments a 16-bit animation frame counter at offset 12 of the sprite structure in a0, wrapping it to zero when it reaches 4, then loads a word from a table indexed by that counter into offset 6.
- `frag_clr_move_add_cmp_bne_bra`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then adds 1 to d0, then compares d0 with 8, then branches if the last result was not zero, then copies 255 to the memory at a0, then jumps to another point in the code.
- `frag_move_asl_add_movea_bra`: Short code fragment that copies d0 to the memory at an offset from a0, then shifts d0 left by 1, then adds an address to d0, then copies d0 to a2, then copies the memory at a2 to d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `update_sprite_state_and_spawn`: Increments a counter at offset 12 of the structure in a0; when it reaches 8, sets the type to 255 and searches a table at address a fixed address for a free slot (marked -1) to spawn a new sprite using coordinates from offsets 2 and 4.
- `store_sprite_params_and_call_handler`: Stores two 16-bit values from d0 and d1 into offsets 2 and 4 of the structure in a4, clears the words at offsets 18 and 20, then selects one of two parameter pairs (sprite type 10 with value 224, or sprite type 11 with value 226) based on whether offset 20 of the object in a0 equals 1.
- `frag_move_asl_add_movea_bra_2`: Short code fragment that copies d0 to the memory at an offset from a0, then shifts d0 left by 1, then adds an address to d0, then copies d0 to a2, then copies the memory at a2 to d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `process_sprite_with_timer`: Toggles bit 4 of the word at offset 6, decrements a countdown at offset 14 and branches to another routine when it reaches zero.
- `compare_sprite_frame_to_threshold`: Loads the 16-bit values at offsets 2 and 4 of the sprite structure in a0 into d2 and d3, loads two global 16-bit values into d0 and d1, then calls another routine.
- `advance_sprite_animation_frame_3`: Increments a 4-bit animation frame counter at offset 10 of the sprite structure in a0, updates the tile index at offset 6 by replacing its low nibble with the new counter value, clears offset 14, then calls another routine passing the current x-coordinate (offset 2), y-coordinate (offset 4) and frame counter as arguments.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decrement_timer_and_spawn_entry`: Decrements a global 16-bit timer and returns if still positive; when it reaches zero, it reloads the timer from a word at offset 2 of a source structure indexed by two global coordinate values.
- `populate_entry_and_decrement_counters`: Fills the structure pointed to by a0 from d0 and from the source at a1, copying words into offsets 2 through 10 and reading additional values from global variables.
- `increment_ascii_digit_buffer`: Loops over a buffer of ASCII characters starting from a global address, replacing spaces with '0' and incrementing each character.
- `frag_dbra_jsr_movem_rts`: Short code fragment that loops back while counting down d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_jsr_movea_cmp_bne_bra`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then copies an address to a0, then copies an address to a1, then copies 8 to d0, then copies the memory at a0 (advancing a0) to d1, then compares d1 with 32, then branches if the last result was not zero, then copies 59 to d1, then jumps to another point in the code.
- `compare_sort_cursor_grid_rows`: Compares seven rows of six bytes between two tables at offsets 12 and 0, using semicolons as boundary markers to determine ordering; copies twenty bytes per row between buffers when out of order, then enters a main loop that reads joystick port data from a hardware register and increments or decrements cursor characters in the grid display.
- `copy_twenty_bytes_between_buffers`: Compares the pointer in a1 against a fixed destination address; if they match it branches away, otherwise it enters a loop that copies 20 bytes one at a time from a source pointed to by a3 into a destination pointed to by a2, advancing both pointers each iteration.
- `copy_fill_and_display_characters`: Copies 8 bytes from a source at a0 into offsets 12 through 19 of the structure at a1, then fills offsets 0 through 7 with 64.
- `frag_btst_beq_move_cmp_bne_bra`: Short code fragment that tests bit 2 of d7, then branches if the last result was zero, then copies the memory at a6 to d0, then compares d0 with 64, then branches if the last result was not zero, then copies 59 to the memory at a6, then jumps to another point in the code.
- `frag_sub_move_bra`: Short code fragment that subtracts 1 from d0, then copies d0 to the memory at a6, then jumps to another point in the code.
- `frag_btst_beq_move_cmp_bne_bra_2`: Short code fragment that tests bit 3 of d7, then branches if the last result was zero, then copies the memory at a6 to d0, then compares d0 with 59, then branches if the last result was not zero, then copies 64 to the memory at a6, then jumps to another point in the code.
- `frag_add_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to the memory at a6, then jumps to another point in the code.
- `frag_movea_move_dbra_jsr_rts`: Short code fragment that copies an address to a6, then copies 7 to d0, then copies the memory at a6 (advancing a6) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine (4 times in a row), then returns.
- `clear_flag_and_loop_fill_data`: Clears a global word at an absolute address and tests it; if nonzero, it calls another routine with d0 set to 1.
- `process_data_until_terminator_byte`: Loops reading sequential bytes from a buffer in a0, computing an address by masking d0 to its low byte, multiplying d1 by 640, adding them together plus a fixed address, and placing the result in a3.
- `copy_mapped_data_to_bitplanes`: Reads a byte from a0, extracts bits 2 through 5 as an index multiplied by 160, then adjusts the offset based on bits 0 and 1 of that byte.
- `frag_move_sub_bne_rts_2`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `compare_and_update_global_pointer`: Reads a word from a global variable, shifts it right by 4 bits, adds another global value, and compares the result against a longword loaded from a pointer stored in a third global.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to a1, then copies d1 to the memory at a1, then jumps to another point in the code.
- `composite_bitplane_masks`: Calls another routine, then iterates over 16 entries of a structure table at a fixed address, copying interleaved longword data from five bitplanes spaced 4096 bytes apart into a destination buffer for each valid entry.
- `copy_bitplane_rows_to_buffer`: Reads a base pointer at offset 24 of the structure in a0, stores it at offset 28, then copies five interleaved longwords spaced 16384 apart from that base into a destination buffer starting at offset 384 of a1, repeating for 16 rows with each source row advancing by 80 bytes and each destination row by 80 bytes.
- `scan_descriptor_table_for_sentinel`: Loads a base address into a0 and a second base into a1, clears d7 as an index counter, then checks whether the word at offset 0 of the current descriptor entry equals -1.
- `apply_mask_to_bitplanes`: Loops over 16 entries of a descriptor table pointed to by a global variable, reading a mask word from offset 24 of each entry and ANDing it with longwords in five chip-memory bitplane buffers spaced 16384 bytes apart.
- `scan_descriptor_table_for_sentinel_2`: Loads the same two base addresses into a0 and a1, clears d7 as an index, then tests the word at offset 0 of each descriptor entry against -1.
- `copy_sprite_planes_conditionally_2`: Iterates over 16 descriptor entries, checking each entry's word at offset 0 for a sentinel value of -1 to skip it.
- `iterate_sprite_descriptor_table`: Loads a base address and a secondary pointer, clears a counter in d7, then loops up to 16 times checking the word at offset 0 of the structure in a0 against -1.
- `frag_move_bra`: Short code fragment that copies 65535 to the memory at a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 255 to the memory at a0, then jumps to another point in the code.
- `transform_sprite_block_data`: Computes a chip memory address from global scroll offsets and sprite position fields at offsets 2 and 4 of the structure in a0, storing it at offset 24.
- `lookup_word_from_table`: Computes a byte offset by comparing values in d0 and d1 through three shift-and-compare tests, adding 2 to an index in d4 for each condition met.
- `initialize_entries_in_table`: Iterates through a table of 64 entries starting at a fixed address, advancing by 16 bytes each iteration.
- `update_sprite_scroll_and_render`: Computes a scroll-adjusted column offset by reading a global value, shifting it left by 4, adding another global, then shifting right by 4 and storing the result.
- `blank_sprite_display_slot`: Takes a sprite descriptor pointer in a0, checks whether its column field (offset 2, shifted right by 4) has scrolled past the left edge by subtracting a global scroll value; if negative, writes -1 to deactivate the slot.
- `render_sprite_tile_row_block`: For a single sprite descriptor (type 2), computes a Chip RAM destination address from the sprite's column offset and row field, then copies five words per iteration across sixteen iterations from a source tile table indexed by a global sprite index in d7, writing to five interleaved bitplane positions at offsets 0, 65536, 81920, 98304, and 16384 bytes.
- `frag_move_jmp`: Short code fragment that copies 7 to the memory at an offset from a0, then jumps to another point in the code.
- `copy_sprite_tiles_to_chip_memory`: Computes a destination address in Chip RAM at offset an address from a column index and a row field, then copies five words from a source table (indexed by a level counter multiplied by 320 plus an offset of 16480) into that destination with strides of 32768, 49152, and 65536 bytes between successive words.
- `compute_view_offset_scan_map`: Computes a vertical view offset by reading a global multiplier, shifting it left by 4, adding another global value, then shifting right by 4, and stores the result in a global variable.
- `frag_clr_move_lsr_add_sub_bpl_jmp`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 right by 4, then adds 2 to d0, then subtracts a fixed memory address from d0, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code.
- `spawn_objects_from_slot`: Iterates up to 6 sub-entries at offset 16 of a 32-byte slot in a0, checks each sub-entry type is valid and its horizontal coordinate (offset 2 shifted right by 4, minus a global) falls within range, then searches a table of 64 entries at a fixed address for a free slot.
- `spawn_object_from_template`: Copies a 39-longword template from a global table into a slot in an object array, initializes fields including coordinates computed by adding two offset pairs and calling a helper routine, then increments a counter and loops back if fewer than six objects have been processed.
- `process_tile_data_2`: Computes a source address from d0 by multiplying by 192 and adding a base offset, then shifts 39 longwords in the structure pointed to by a6 upward by one position.
- `copy_sprite_attributes_2`: Computes a memory address from d0 and d1 by shifting each right by 4 bits, multiplying d1 by 320, doubling d0, summing them with a base offset, then reads nine 16-bit words at fixed offsets (0, 320, 640) across three rows from that address and stores them into consecutive global word variables starting at an absolute address.
- `update_global_counter`: Reads a 16-bit value from a global variable, adds two to it, masks the result with 65534 (clearing bit 0), and writes it back.
- `iterate_tile_entries_2`: Iterates through tile data entries, performs arithmetic operations on coordinates, calculates memory addresses using bit shifts, and calls another routine to process the tile information.
- `frag_move_add_and_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then copies d0 to a fixed memory address, then masks d0 with 15, then compares d0 with 0, then branches if the last result was zero, then returns.
- `increment_and_reset_counters_2`: Increments a global word counter at offset 20744 and compares it to 20; if not equal, branches away.
- `draw_two_adjacent_map_columns`: Reads two global word values as coordinates, adds 20 to the first and 34 to the second (after adding the first coordinate again) to form the first argument pair, then calls another routine via an absolute address.
- `copy_color_data`: Computes source and destination addresses from d0 and d1 by doubling each value and adding base offsets.
- `advance_wrapped_counter_and_load`: Increments a global word counter at an absolute address, masks it with 31 (keeping only the low 5 bits), and stores it back.
- `frag_move_dbra_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies 1 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 10240 to a fixed memory address, then copies 64 to a fixed memory address, then copies 400 to a fixed memory address, then copies 33281 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
- `frag_move_dbra_rts_4`: Short code fragment that copies 4 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33284 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
