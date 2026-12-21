# Game 1213 (last ninja 3 (1991)(system 3)(disk 1 of 2)[cr company][t +6 dc]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01213). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1837902 top-level bytes in 23 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 27 of 27 units identical (bytes and relocations), 42 raw-word lines |
| Functions named and described | pass, 295 of 295 named (0 author symbols), 295 of 295 described (43 by rule, 74 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3541 of 3541 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 16896 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7652 of 7652 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 21615 |
| code | 51220 |
| data | 1762465 |
| padding | 42 |
| unused | 2560 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf:bootblock | 1 | 16 | 1 |
| Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf:bootblock | 1 | 53 | 3 |
| logged disk load from Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf boot-block load | 1 | 155 | 3 |
| logged disk load from Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf boot-block load | 1 | 37 | 2 |
| logged disk load from Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf boot-block load | 1 | 135 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4654 | 142 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1198 | 55 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1100 | 49 |
| Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf bytes 6144-23040 (code never loaded by a reference run) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 39 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 68 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |

## Cases handled

- last ninja 3 (1991)(system 3)(disk 1 of 2)[cr company][t +6 dc]/Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- last ninja 3 (1991)(system 3)[cr csl][t +6 legend](disk 2 of 2)/Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1745 non-empty blocks: matched against track-loaded segments
- last ninja 3 (1991)(system 3)(disk 1 of 2)[cr company][t +6 dc]/Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf: the boot block reads 5120 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- last ninja 3 (1991)(system 3)[cr csl][t +6 legend](disk 2 of 2)/Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf: the boot block reads 11264 bytes from disk offset 0 to an address (found statically); recovered as a unit
- last ninja 3 (1991)(system 3)[cr csl][t +6 legend](disk 2 of 2)/Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf: the boot block reads 11264 bytes from disk offset 0 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500-unpk00): 14 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1724 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 812 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 848 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- last ninja 3 (1991)(system 3)(disk 1 of 2)[cr company][t +6 dc]/Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf: bytes 6144-23040 look like code no run loaded: recovered position-independently (load address unknown)
- last ninja 3 (1991)(system 3)(disk 1 of 2)[cr company][t +6 dc]/Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf: 2 logged loads cover 22016 bytes of the image
- last ninja 3 (1991)(system 3)(disk 1 of 2)[cr company][t +6 dc]/Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf: 55 track-loaded blocks found in recovered runtime segments and classified through them
- last ninja 3 (1991)(system 3)(disk 1 of 2)[cr company][t +6 dc]/Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf: blocks 92-118 (bytes 47104-60928) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.58)
- last ninja 3 (1991)(system 3)(disk 1 of 2)[cr company][t +6 dc]/Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf: blocks 123-125 (bytes 62976-64512) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.47)
- last ninja 3 (1991)(system 3)(disk 1 of 2)[cr company][t +6 dc]/Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf: blocks 127-223 (bytes 65024-114688) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.46)
- last ninja 3 (1991)(system 3)[cr csl][t +6 legend](disk 2 of 2)/Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf: 2 logged loads cover 11264 bytes of the image
- RAMSCAN: 17 confirmed routine segment(s) from the run-end RAM image, 2510 bytes, added as run-time units
- 1 never-loaded region(s), 16896 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 1672192 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf:bootblock

- `initialize_and_process_table`: Initializes a data structure with fixed values, clears a region of memory by copying from a source, and then processes a table of bytes through a series of bit tests and shifts, storing results back into the table.

### Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf:bootblock

- `frag_bra_movem_bsr`: Short code fragment that jumps to another point in the code, then saves registers on the stack, then calls another routine, then restores saved registers from the stack.
- `setup_dma_interrupts`: Configures system DMA and interrupt settings, sets up copper pointers, waits for joystick button state changes, and initializes hardware components.
- `configure_hardware_registers`: Sets up hardware registers including DMA control, interrupt enable, and copper pointers, waits for specific joystick button states, and manages interrupt configurations.

### logged disk load from Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf boot-block load

- `decode_bitpacked_table`: Fills a block of memory by copying bytes from a global variable, then decodes a bit-packed stream and scatters the resulting values into a lookup table, branching on special marker bytes.
- `shift_and_store_nibble`: Reads a value from a pointer, stores a combined byte through another pointer, and returns the value shifted right with its carry bit set.
- `shift_and_reload_nibbles`: Loops over a count of nibbles, shifting a value right and reloading it from another routine whenever it becomes zero.

### logged disk load from Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf boot-block load

- `configure_hardware_and_io`: Configures hardware registers including DMA control and interrupt settings, performs I/O operations with the system, and checks for a specific text signature at a memory location.
- `initialize_dma_and_interrupts`: Sets up DMA and interrupt registers with specific values, configures copper pointers, and waits for joystick button states to change twice before restoring original interrupt settings.

### logged disk load from Last Ninja 3 (1991)(System 3)[cr CSL][t +6 Legend](Disk 2 of 2).adf boot-block load

- `frag_movem_bsr`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack.
- `setup_dma_interrupts_2`: Configures system DMA and interrupt settings, sets up copper pointers, waits for joystick button state changes, and initializes hardware components.
- `initialize_dma_and_interrupts_2`: Sets up DMA and interrupt registers with specific values, configures copper pointers, and waits for joystick button states to change twice before restoring original interrupt settings.
- `initialize_io_request`: Initializes an I/O request structure with command code 2 and specific data values, then performs a DoIO operation before setting the command to 9 and performing another DoIO operation.
- `decode_bitstream`: Reads bits from a stream using a bit reader function and decodes data into a memory buffer, processing bits based on conditional checks and performing bit manipulations.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `read_disk_bits`: Reads bits from a disk buffer using a bit reader function, performs conditional checks on bit values, and processes data based on comparison results.
- `update_color_register`: Updates a color register by masking its current value with data from another routine, then processes bits from that data to modify memory locations pointed to by a2, repeating until a counter reaches zero.
- `frag_move_and_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then masks a fixed memory address with d0, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `send_disk_command_and_decompress`: Sends a disk command of type 2 with length 512 bytes and sector address 81920 through an IORequest structure, retrying on error until it succeeds.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `adjust_coordinate_values`: Subtracts a reference value from four coordinate memory locations when a comparison condition is met, then updates the reference value to a fixed constant and adds it back to the same locations.
- `update_sprite_data`: Updates sprite data in a structure pointed to by a3 with position and size values from registers, increments counters, and manages memory pointers for sprite management through hardware register access.
- `initialize_object_array`: Clears a data structure array by setting long and word values to zero, then initializes another data structure with specific parameters based on a counter value.
- `sort_objects`: Sorts objects in a data structure by comparing their properties and swapping entries when necessary.
- `initialize_tables`: Initializes two memory tables by writing sequential values to them.
- `update_screen_positions_and_check`: Loads a pointer to a table entry indexed by a byte at offset 7 of a structure in a0, then reads six bytes from offsets 3 through 8 of that entry scaled by a field at offset 20.
- `update_scroll_offsets`: Updates scroll offset values in a global variable based on calculations from another global variable, then processes tile data using a loop that calls two other routines.
- `copy_character_graphics`: Computes a destination address in a global buffer using row and column indices multiplied by 200, then reads character codes from a source buffer pointed to by a1.
- `copy_sprite_frames_from_table`: Computes a destination address using a base pointer from a global variable, an offset in d0, and a row index in d1 scaled by 200 bytes.
- `copy_tile_data`: Copies tile-related data from a lookup table to a target memory location.
- `frag_lea_move_moveq_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 29 to d0, then loads 0 into d1, then calls another routine (2 times in a row), then returns.
- `load_resources_from_index_table`: Reads word entries from a global table indexed by a counter scaled by 8, passing each value to a resource-loading routine via d0 and a fixed address in a1.
- `check_state_and_dispatch`: Tests a global flag and compares another global variable against values 2, 3, and 6 to decide which of two other routines to call.
- `reset_flag_and_trigger_routine`: Compares a global variable against the constant negative one; if it does not match, writes 127 into a byte at a fixed address.
- `initialize_screen_when_active`: Checks a global flag for nonzero; if set, clears a byte at a fixed address, calls a routine, loads a data block of 21 bytes from a table and processes it with two other routines, then calls another routine with d0 equal to 16448 and d1 equal to 271, followed by one more routine call.
- `process_game_state`: Handles game state management by checking conditions and calling various system routines.
- `clear_and_fill_struct_buffer`: Clears 74 bytes at a fixed buffer address using a loop, then fills specific offsets with constants and values read from a level descriptor table indexed by a global counter.
- `setup_object_flags`: Sets up object flags and properties by writing specific values to memory locations.
- `frag_bclr_rts`: Short code fragment that clears bit 0 of the memory at a0, then returns.
- `frag_btst_bne_clr_bclr_rts`: Short code fragment that tests bit 6 of the memory at a0, then branches if the last result was not zero, then clears a fixed memory address, then clears bit 4 of the memory at a0, then returns.
- `process_sprite_list_entries`: Loops over 11 sprite entries of stride 74 bytes starting at a global base address, checking each entry's type field at offset 62 against a global value and bit 0 as an active flag.
- `update_entity_positions_and_collisions`: Iterates over entity structures, performing boundary collision checks against screen limits stored in chip RAM and updating positions.
- `update_sprite_positions_and_check`: Iterates over eight sprite entries of 74 bytes each starting at a fixed table, updating position fields from a helper routine or clearing active sprites that fail collision checks, then writes computed bounding-box coordinates into hardware blitter registers.
- `test_object_against_zones`: Checks that byte 7 of the object in a0 is zero and bits 5, 6, and 2 are clear, then iterates over a list of rectangular zone entries comparing d0, d1, and d2 against min/max bounds.
- `frag_cmpi_bne_andi_rts`: Short code fragment that compares a fixed memory address with 38, then branches if the last result was not zero, then masks the condition codes with 254, then returns.
- `frag_ori_rts`: Short code fragment that merges 1 into the condition codes, then returns.
- `frag_addi_andi_rts`: Short code fragment that adds 1 to a fixed memory address, then masks the condition codes with 254, then returns.
- `frag_andi_rts`: Short code fragment that masks the condition codes with 254, then returns.
- `frag_ori_rts_2`: Short code fragment that merges 1 into the condition codes, then returns.
- `apply_direction_offset_to_entity_2`: Sets bit 6 in the byte at a0, stores a byte from offset 13 of the structure in a1 into a global variable, then loads coordinate words from offsets 10, 12, and 14 of the entity.
- `frag_lea_move_cmp_bne_eori_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d6, then compares d6 with the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to d6, then exclusive-ors 3 into d6, then jumps to another point in the code.
- `apply_direction_offset_to_entity`: Reads a direction index from offset 32 of the structure in a0, masks it to two bits, and scales by 4 to look up X and Y word offsets from a table at a fixed address.
- `check_state_and_set_flag`: Tests bit 4 of the byte at a0 and branches if set, then compares a global variable against values 9, 21, and 25.
- `frag_ori_rts_3`: Short code fragment that merges 1 into the condition codes, then returns.
- `check_state_and_load_table_entry`: Tests bit 4 of the byte at a0 and branches if set, then compares a global variable against values 9, 21, and 25.
- `frag_ori_rts_4`: Short code fragment that merges 1 into the condition codes, then returns.
- `frag_btst_beq_bclr_clr_movem_move_andi`: Short code fragment that tests bit 4 of the memory at a0, then branches if the last result was zero, then clears bit 4 of the memory at a0, then clears a fixed memory address, then saves registers on the stack, then copies the memory at an offset from a0 to d6, then masks d6 with 31, then branches if the last result was not zero, then restores saved registers from the stack, then jumps to another point in the code.
- `compare_direction_and_flip_index`: Loads a byte from a table at a fixed address indexed by d6 and compares it against the byte at offset 33 of the structure in a0.
- `initialize_entity_with_type_zero`: Masks the word at offset 32 of a0 to get an index into a table at a fixed address, adds two word offsets from that table entry to incoming d0 and d1, and stores the results at offsets 10, 12, 22, and 24.
- `check_bit_flag_and_skip`: Tests bit 4 of the byte at offset 0 of the structure in a0; if set, clears it and zeroes a global word before saving d6 and a1 on the stack.
- `compare_direction_and_flip_index_alt`: Loads a byte from a table at a fixed address indexed by d6 and compares it against the byte at offset 33 of the structure in a0.
- `initialize_entity_from_direction_table`: Reads a direction index from offset 32 of the structure in a0, looks up X and Y offsets from a table at 9688, stores them into fields at offsets 10, 12, 22, and 24.
- `initialize_level_sprites`: Reads a level index from a global variable, looks up the corresponding sprite record table, clears display buffers, then iterates over 42 sprite entries copying properties such as position, appearance flags, animation data, and pointer references into per-sprite structures.
- `frag_movem_addi_move_jsr_rts`: Short code fragment that saves registers on the stack, then adds 1 to d0, then adds 32768 to d0, then copies 0 to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `handle_vblank_interrupt`: Interrupt handler that clears the custom interrupt request register, increments a global frame counter, reads joystick input and processes it into an input queue, then compares two tables of 32 entries each by calling a comparison subroutine twice.
- `compare_coordinates`: Compares coordinate values between two structures using bitwise operations.
- `frag_movem_lea_move_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 31 to d7, then copies the memory at a6 (advancing a6) to the memory at a0 (advancing a0), then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 31 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `load_level_and_render_sprites`: Sets up four graphics buffer pointers in global slots, loads compressed level data by finding BODY and DLTA chunks, decompresses bitmap and colormap data into a work buffer at a fixed address, configures blitter registers for a 64x256 transfer, then loops over sprite groups rendering each frame via the blitter with per-frame delays.
- `setup_rendering_context`: Initializes global variables with fixed memory addresses, clears a memory location, and calls multiple routines to set up rendering parameters including blitter registers and coprocessor data.
- `load_tilemap_data`: Loads tilemap data by copying values from source to destination memory locations.
- `load_and_decompress_image_resources_3`: Sets a global word to 65535 and clears another, then calls several helper routines including one that scans for ALTD tags, decompresses BODY chunk data, parses BMHD header fields, and unpacks CMAP bitplane map data.
- `find_chunk_tag_and_store_pointers`: Loops a count from a global variable minus one, searching forward through memory at a0 for the four-byte tag 'DLTA'. When found, it stores the address of a0 plus 8 into successive longword slots in a table at a fixed address, then advances a0 by 4 bytes past the tag.
- `process_level_data`: Processes level data by reading values from a buffer and writing them to memory locations, then calls another routine to handle each processed entry before continuing with a loop.
- `parse_level_data`: Parses level data by reading bytes from a buffer and writing them to memory locations.
- `decode_body_chunk_run_data`: Searches memory at a0 for the four-byte tag 'BODY', then decodes run-length data from the chunk into a buffer at a1.
- `frag_cmpi_beq_lea_bra_move_subi_rts`: Short code fragment that compares the memory at a0 with an address, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code, then copies the memory at an offset from a0 to a fixed memory address, then subtracts 8 from a fixed memory address, then returns.
- `parse_mhdd_header_fields`: Searches memory at a0 for the four-byte tag 'BMHD'. Once found, it reads a word from offset 8 and stores it in a global variable, shifts that value right by 3 and stores the result in another global variable, reads the next word into a third global variable, skips 4 bytes, then reads a byte and zero-extends it into a fourth global variable.
- `unpack_cmap_bitplane_data`: Searches memory at a0 for the four-byte tag 'CMAP', then unpacks bit-plane data from three source bytes per entry into 16-bit words stored sequentially in a table at a fixed address.
- `frag_jsr_bsr_move_dbra_rts`: Short code fragment that calls another routine (2 times in a row), then copies 15 to d7, then calls another routine, then loops back while counting down d7, then returns.
- `frag_jsr_bsr_move_dbra_rts_2`: Short code fragment that calls another routine (2 times in a row), then copies 15 to d7, then calls another routine, then loops back while counting down d7, then returns.
- `compare_and_update_flags`: Compares values from two memory locations, updates flags based on comparison results, and performs bit manipulation operations to combine multiple flag values.
- `update_and_combine_values`: Reads values from memory locations, performs bit shifting and masking operations, and updates combined values in memory.
- `frag_movem_lea_move_dbra_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then copies 31 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `parse_and_fill_sprite_tile_data`: Saves all registers, reads a pointer from a global address and advances it by 4, calls another routine, then reads two bytes for column and row indices.
- `load_and_decompress_image_resources`: Clears three global words, then parses and decompresses IFF-style image chunks (DLTA, BODY, CMAP) from a buffer at a fixed address into a display buffer.
- `initialize_text_display_buffer`: Clears a flag byte and a cursor word, then calls another routine to check a value against a global limit.
- `clear_and_copy_tile_data`: Clears memory locations with zero values in a loop, then copies tile character data from fixed addresses to multiple destinations while incrementing pointers through several iterations.
- `setup_blitter_registers_1`: Initializes blitter registers for a specific operation by setting up source and destination pointers, dimensions, and control words when a condition is not met.
- `setup_blitter_registers_2_2`: Initializes blitter registers for a specific operation by setting up source and destination pointers, dimensions, and control words when a condition is met.
- `process_keyboard_input_buffer`: Checks whether an active flag is set; if not, it reads a key code via another routine and appends uppercase letters A through Z to a four-entry buffer at a global address with a wrapping index.
- `initialize_blitter`: Sets up blitter registers with specific dimensions and control words using values from multiple memory locations, then calls a blitter initialization routine.
- `setup_blitter_params`: Configures blitter parameters including source and destination pointers, dimensions, and control words by loading values from memory locations and calling a setup routine.
- `process_tile_characters`: Processes tile character data by reading bytes from a buffer, performing character comparisons and arithmetic operations, then calls another routine to combine tile bits.
- `load_and_combine_tile_bits`: Loads tile data from memory, combines bits from multiple source locations, and stores the combined result in a destination buffer.
- `frag_move_asl_rol_andi_addi_dbra_rts`: Short code fragment that copies 5 to d2, then shifts d0 left by 8, then rotates d0 left by 4, then copies d0 to d1, then masks d1 with 15, then adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d2, then returns.
- `frag_clr_movem_move_asl_subi_or_dbra_rt`: Short code fragment that clears d0, then saves registers on the stack, then copies 5 to d2, then shifts d0 left by 4, then copies the memory at a0 (advancing a0) to d1, then subtracts 48 from d1, then merges d1 into d0, then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `setup_blitter_registers_2`: Initializes multiple blitter registers with specific values for graphics processing.
- `handle_keyboard_interrupt_request`: Saves registers, reads the CIAA interrupt control register twice to acknowledge and clear pending interrupts, then inverts and rotates right by one bit before storing the result into a global byte and a word.
- `frag_ori_move_subi_bne_andi_rts`: Short code fragment that merges 64 into a fixed memory address, then copies 32 to d0, then subtracts 1 from d0, then branches if the last result was not zero, then masks a fixed memory address with 191, then returns.
- `frag_btst_bne_ext_tst_lea_move_bra`: Short code fragment that tests bit 7 of d0, then branches if the last result was not zero, then sign-extends d0, then tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d1, then copies 255 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `frag_move_addi_andi_cmp_beq_lea_rts`: Short code fragment that copies a fixed memory address to d0, then copies d0 to d2, then adds 1 to d2, then masks d2 with 15, then compares d2 with a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies d1 to an indexed entry from a0, then copies d2 to a fixed memory address, then returns.
- `frag_clr_move_cmp_beq_addq_andi_rts`: Short code fragment that clears d1, then clears d0, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies a location in the code to d1, then adds 1 to d0, then masks d0 with 15, then copies d0 to a fixed memory address, then returns.
- `invoke_method_and_resolve_pointer`: Saves registers, reads a word from offset 2 of a structure pointed to by field at offset 42 in a0, stores it at offset 32, then calls the function pointer at offset 4 of that structure.
- `clear_bit_and_reset_fields`: Saves registers, clears bit 0 of the byte pointed to by a0, then loads a global structure base address.
- `frag_bset_rts`: Short code fragment that sets bit 2 of the memory at a0, then returns.
- `check_object_collision_and_decrement`: Loads a global index, multiplies it by 12 to index into a table at 119f8, and compares a word from a structure at 62 bytes offset of another structure against the first entry.
- `copy_tile_patterns_to_bitmap_buffers`: Calls several setup routines, clears two global variables, conditionally calls more routines based on a comparison with a constant.
- `frag_movem_lea_bsr_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then calls another routine, then copies 30 to a fixed memory address, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_and_process_data`: Copies word values from two source locations to a destination while applying bitwise operations, then advances the destination pointer and repeats this process a fixed number of times.
- `subtract_bcd_bytes`: Performs four successive BCD subtraction operations between bytes pointed to by two addresses, decrementing both pointers during each operation.
- `unpack_sprite_data_from_table`: Checks a global flag; if not matching a sentinel value, sets it to 127.
- `initialize_two_data_structures`: Loads four address registers (a4, a0, a5, a6) with fixed addresses, calls another routine via bsr, then reloads a4 with the same base address plus offset 74 and loads a0, a5, and a6 with different fixed addresses, falling through into subsequent code without returning.
- `update_timer_and_trigger_action`: Checks a byte at offset 9 of the structure in a4; if nonzero, decrements or increments it along with the byte at offset 8 depending on its sign.
- `copy_spread_bytes_to_interleaved`: Loops eight times, each iteration copying five individual bytes from source offsets zero, 240, 480, 720, and 960 relative to a2 into destination offsets zero, 40, 80, 120, and 160 relative to a1.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `copy_five_bytes_strided_grid`: Loops four times on the outer level and thirty-nine times on the inner level, copying five consecutive bytes from the source in a1 to the destination at a2 each time.
- `dispatch_state_transition_handler`: Reads two global flag bytes and returns early if either is nonzero.
- `copy_bytes_via_jump_table`: Uses a value in d0 shifted left by two as an index into a table at chip memory a fixed address, reading a word count from offset two and a byte offset from offset zero to locate the source data.
- `load_and_blit_scene_tiles`: Reads a state byte from a global variable, dispatching on it: for one value it clears two flag bytes and inverts a third before returning; otherwise it advances the state index, looks up a scene number from a lookup table, then copies sprite metadata (6-byte entries) and tile data (4-byte chunks) from ROM tables into chip memory using nested loops.
- `update_blitter_and_scan_entity_table`: Stores two coordinate values from global variables into a local buffer at offsets zero through six, each offset by minus fifteen and plus fifteen.
- `frag_tst_bne_lea_moveq_or_dbra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads 0 into d1, then loads 41 into d0, then merges an indexed entry from a0 into d1, then loops back while counting down d0, then tests d1, then branches if the last result was not zero, then returns.
- `advance_animation_frame_counter`: Increments a global byte at address seventeen thousand sixty-two and wraps it to zero when it reaches forty-two.
- `copy_bytes_to_two_interleaved_buffers`: Copies four bytes at a time from a source table into two destination buffers in a nested loop of 32 inner iterations and 4 outer iterations, advancing each destination pointer by 196 bytes per inner iteration and correcting by minus 6360 after the inner loop completes.
- `copy_bytes_to_two_interleaved_buffers_2`: Copies four-byte groups from a source table at a fixed address into two destination buffers using a nested loop: the inner loop iterates 32 times with a stride of 200 bytes between entries, and the outer loop repeats 4 times after adjusting both destination pointers by a negative offset.
- `copy_words_to_two_interleaved_buffers`: Copies three 16-bit words at a time from a source pointed to by a0 into two destination buffers in a nested loop of 8 inner iterations and 4 outer iterations, advancing each destination pointer by 194 bytes per inner iteration and correcting by minus 1560 after the inner loop.
- `scatter_copy_strings_with_stride_ten`: Reads five offset pairs from a table, then for each pair copies bytes from a source string to a destination buffer at a stride of 10 bytes per character until a negative byte terminates the source, writing each byte and advancing the destination by 10.
- `process_indexed_dispatch_table_entries`: Saves all registers, reads a global index byte, uses it to look up a function pointer from a table at a fixed address shifted by four bits per entry, and calls that pointer.
- `check_sprite_group_availability`: Saves all registers, then tests whether a byte at a fixed table indexed by d2.w is negative; if not, it reads that byte as an unsigned index and checks whether the corresponding entry in another table at a fixed address is zero.
- `update_sprite_group_counters`: Increments a counter at offset d2 in the structure pointed by a0, then iterates four entries from a table at a fixed address; for each entry whose primary sprite counter is zero it increments that counter and decrements all associated sub-sprite counters.
- `advance_animation_frame_counter_variant`: Increments a global byte at address seventeen thousand sixty-two and wraps it to zero when it reaches forty-two.
- `frag_tst_beq_subq_bne_bsr_lea_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `match_entry_and_compute_bounding_box`: Looks up an entry in a table indexed by a global counter, checks that the first byte is non-negative and non-zero and that the second byte matches a global value, then subtracts 15 from two coordinate pairs stored at offsets 4 and 6 to produce four bounding-box values written to a local buffer, and calls another routine passing the result.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 255 into d2, then jumps to another point in the code.
- `check_entity_collision_and_set_2`: Validates an entity at offset 74 of a structure pointed to by a global address, checking its type flags, state byte, and movement mode; if conditions pass it calls subroutines to find a colliding entity via a table indexed by multiplying entity indices by 22, compares position fields at offsets 14 and 52, and on match stores the found entity index into offset 52 and sets offset 30 to 32768.
- `check_entity_collision_and_set_direction`: Reads an entity index from offset fifty-two of two structures in a4 and a6, multiplies by twenty-two to index into a table in a5, and compares type bytes; if they match it checks whether the target entity is negative and computes its center coordinates.
- `compare_coordinates_and_set_direction`: Reads a signed value from a table indexed by a counter in a6, then compares two input coordinates against thresholds at offsets 10 and 12 of the structure in a6 to select one of four direction codes (4, 8, 2, or 1), and stores that code ORed with bit 15 into offset 30 of the structure if it differs from the current value there.
- `traverse_linked_list_copying_pairs`: Walks a linked list starting at a pointer in a5, reading entries until a sentinel value of minus one is found; for each entry it copies two 32-bit words from offsets 2 and 6 (or 6 and 2 depending on bit 7) into a scratch buffer and calls another routine, incrementing a counter and advancing by 22 bytes per node, then stores the final count or minus one at offset 52 of the structure in a4.
- `validate_entity_adjacency_and_assign`: Reads an entity index from offset fifty-two of structures in a4 and a6, indexes a table in a5 by multiplying by twenty-two, and compares type bytes; if they match it reads a word at the target entry and checks for value minus one.
- `select_direction_and_invoke_handler`: Compares a type byte from a structure pointer against a global value; if they match it computes horizontal and vertical distance signs to pick a direction code, calls a function pointer stored at offset 4 of the structure, clears a counter at offset 46, then indexes into two tables using the direction code to compute a new pointer stored at offset 42.
- `scale_global_value_by_constant`: Reads a 32-bit global variable, multiplies its upper and lower 16-bit halves each by the decimal constant 3549, combines the two products into a single 32-bit result, adds 41 to it, and writes the result back to the same global variable.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `convert_nibbles_to_hex_characters`: Takes a 32-bit value in d0, extracts four nibbles from most significant to least significant by rotating left 4 bits and masking with 15, then looks up each nibble index in a character table pointed to by a1 and stores the resulting byte sequentially into the buffer at a0.
- `process_level_objects_and_render`: Iterates over active level entries, computes object screen positions by masking coordinates to nine bits and subtracting offsets of 128 horizontally and 70 vertically, then calls a rendering routine for each visible object.
- `scroll_viewport_and_blit_tiles`: Reads viewport dimensions and scroll offsets from global variables, computes horizontal and vertical clipping margins using two lookup tables indexed by a direction value, then calculates source and destination pointers into a tile buffer at a fixed address and calls a blitter transfer routine to copy the visible region.
- `configure_single_blitter_dma_transfer`: Saves all registers, sets Blitter modulo and control registers from arguments in d0 through d4, computes the blitter size from two global words by shifting one left by 6 bits and OR-ing with the other, then writes source and destination pointers from a0 and a2 into the Blitter path registers before restoring registers and returning.
- `configure_repeated_blitter_dma_transfers`: Saves all registers, sets up initial Blitter control and size parameters from arguments in d0 through d4, then repeatedly writes Blitter source and destination pointers six times in sequence, incrementing the source pointer by a value from d5 each time and the destination pointer by twice that value, producing a tiled or repeated blit pattern.
- `clamp_scroll_and_blit_view`: Stores incoming tile coordinates into globals, clamps the scroll position against four boundary values stored in global variables, computes a blitter destination address from a base pointer and the clamped row and column, then calls one of two sub-routines to perform the actual blit depending on whether a mode flag equals 255.
- `configure_blitter_pattern_repeats`: Saves all registers, sets Blitter modulo and control registers with a fixed control word of 4042, then writes Blitter path and size registers five times in sequence, advancing the source pointer by d5 each iteration and the destination pointer by 40 bytes each time.
- `configure_blitter_with_bit_test_loop`: Saves all registers, sets Blitter modulo and size from arguments and globals, then loops four times testing successive bits of a global value shifted right each iteration.
- `advance_active_sprite_frame`: Calls an input-check routine; if it returns zero, resets a pointer and counter to defaults.
- `manage_sprite_dma_channels`: Manages up to four sprite DMA channels by searching for an available slot based on priority, writing volume data via a helper routine, and configuring the audio channel control registers with sample pointers and lengths derived from input parameters.
- `scan_interrupt_request_bits`: Saves all registers, reads the custom interrupt-enable and interrupt-request registers, masks the request with enable bits seven through ten, then scans bit by bit to find which of four channels is active.
- `update_sprite_position_entry`: An interrupt handler that masks a value, compares it against a stored entry at offset 24 in a table indexed by d3, and if changed, computes a pixel offset from a sub-table pointer, adds a signed delta derived from masking d5 to seven bits minus 64 plus a value at offset 32, stores the result at offset 6 of the output structure, saves a pointer, and writes an interrupt request to the custom chip register.
- `propagate_values_through_table`: Loops four times over a global table, adding the value at offset 4 to the value at offset 8 with carry into the extended result, then stores it back; after the loop copies one long from one global address to another and stores the base of the table into a second global variable.
- `update_audio_channel_volumes`: Loops four times over a table of four-byte entries, incrementing a per-channel phase counter at offset 3 and comparing it to a target period at offset 2; when they match the phase resets and a signed step adjusts the current volume byte at offset 0 toward a destination at offset 1.
- `write_sprite_volume_entries`: Takes a 16-bit value in d0 and a bitmask in d1, then loops four times writing each enabled entry as a 4-byte record (low byte, high byte of d0, high byte of d1, zero) into a global table at a stride of 4 bytes, while also storing the low byte of d0 into a parallel word array at a stride of 16 bytes.
- `frag_movem_move_lea_clr_dbra_rts`: Short code fragment that saves registers on the stack, then copies 34688 to a fixed memory address, then loads the address of a location in the code into a1, then copies 3 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then returns.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `copy_tile_data_to_buffer_2`: Packs parameters into a structure at a5, sets bit 3 of a global flag byte, calls a validation routine, then copies bytes from two source tables (at fixed addresses) into the output buffer pointed to by offset 18 of the structure using repeated calls to a copy helper.
- `validate_input_against_expected`: Reads two global bytes and checks that neither is negative and that one matches a byte at offset 28 of the structure in a5; if they match it calls another routine, then tests bit 2 of the CIAA peripheral data register.
- `update_position_data`: Loads a position value from a table indexed by a word at offset 4 of the structure in a5, stores it if the field at offset 14 is zero, then divides the position by 512 to compute values stored at offsets 6 and 10, and computes a derived coordinate at offsets 8 and 12 from the sum of position and the offset-14 value divided by 512.
- `copy_bytes_from_chip_table`: Uses the index in d0 (shifted left by three) to look up a source pointer from a table at chip memory offset zero and a byte count from the adjacent entry at offset four, adding an offset of six hundred forty to the source pointer.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `write_xored_value_then_delay`: Stores a value looked up by index from the shared table, exclusive-ORed with 125, into the shared variable, then spins a counter through about twenty thousand iterations as a delay.
- `validate_and_extract_digit_from_tag`: Calls another routine with two table addresses and checks its result; if it returns zero, reads a longword at offset 16 of a global structure, compares the upper three bytes against the ASCII value for 'ETC', and if they match subtracts 48 from the low byte to extract a digit.
- `perform_validation_check`: Loads a byte from d1 into d0, sets up constants and two address pointers, then calls another routine to perform a validation check.
- `validate_input_string`: Calls a validation routine that returns a character in d0; if the result is non-negative and matches the byte at offset 28 of the structure in a5, it calls another processing routine and checks whether that call returned zero, returning minus one on any failure path.
- `clear_screen_and_show_disk_error`: Saves registers, clears a 719-by-14-word grid of entries at a global buffer pointer using nested dbra loops, then displays a message from a text table via two library calls.
- `clear_screen_and_prompt_insert_disk`: Saves registers, clears a 719-by-14-word grid at a global buffer pointer using nested dbra loops, then writes the character '1' plus the value of d0 into byte offset 19 of a text table entry before displaying it via two library calls.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_st_bsr_bra`: Short code fragment that sets a fixed memory address to all ones (2 times in a row), then calls another routine, then jumps to another point in the code.
- `frag_lea_move_moveq_bsr_lsl_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a3, then copies an address to the memory at a3 (advancing a3), then loads 2 into d2, then loads 16 into d3, then calls another routine, then shifts d3 left by 1, then loops back while counting down d2, then returns.
- `read_joystick_port_bits`: Complements d3 and writes it along with control values to the CIA partner B port register in a strobing pattern.
- `handle_blitter_status_check_2`: If the value in register D3 equals negative three, it writes all-ones into two consecutive 32-bit global variables; otherwise it calls another routine twice in a row.
- `decode_mfm_sector_loop_3`: Splits a byte into sector and offset fields, then loops over the sector count, filling gaps with an alternating-bit pattern and decoding sectors while advancing the sector position.
- `fill_buffer_with_alternating_pattern`: Fills a buffer of 416 longwords with an alternating one-and-zero bit pattern, unless its first longword already holds that pattern.
- `validate_sector_number_retry_2`: Reads a byte and returns when it is below eleven, which is the valid sector range.
- `write_sector_sync_markers`: Loops over a count in d2, computing a slot position that wraps at eleven and storing a repeated sync pattern into each slot.
- `blit_mfm_decode_pass_2`: Programs the blitter with source, mask and destination pointers and a size computed from a sector offset, then runs one bit-mask pass over a track buffer.
- `advance_sector_position_by_count_2`: Steps a sector index forward by one for each count in d2, wrapping back to zero after the eleventh sector.
- `start_blitter_copy_pass_2`: Computes three blitter pointer values from its input and an offset, programs the blitter control and size registers for a two-row copy, then starts the blitter.
- `validate_sector_data_checksums`: Loads sector data via a helper, then loops over 11 blocks of 1088 bytes each, verifying checksums and embedded metadata fields (disk ID byte, track number) within each block.
- `modify_byte_by_flag_2`: It reads a byte through a pointer and inspects bit 0 of the preceding byte to choose a branch, then either sets bit 7 or clears bit 7 of the target byte before writing it back.
- `verify_checksum_and_compare_signature`: Reads ten longwords from memory at a0 (or via a helper routine when d2 is nonzero), XOR-folds them with mask a fixed address into a checksum, then calls another routine to recompute the expected checksum and compares.
- `interleave_two_bitplane_words_2`: It takes the even-positioned bits from the first longword, shifted left one bit, and the odd-positioned bits from the second longword, then ORs them into a single combined longword.
- `calculate_xor_checksum_masked_2`: It XOR-accumulates a run of longwords whose count comes from a passed value, advancing a pointer each iteration, then returns the running value masked with the alternating-bit pattern.
- `shift_bits_across_long_pair_2`: It shifts the first longword left and the following word right by the same count, then merges the two shifted halves into a single 32-bit result.
- `call_self_three_times_2`: Performs three sequential calls to the same routine and returns without altering any data itself.
- `store_masked_bit_pattern_2`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `scan_buffer_for_marker_and_match_table`: Scans a buffer starting at a0 for a two-byte marker equal to either 43690 or 21845.
- `conditional_blitter_setup_2`: Branches on a register value, loading and storing a word through a pointer on one path, and on the other path programs the blitter control, size and pointer registers for a decode pass before calling a routine.
- `start_blitter_decode_pass_2`: Programs the blitter control, size and pointer registers for a decode pass, using a shifted parameter and a computed size, then calls a routine.
- `initialise_disk_controller_fields_2`: It writes a DMA control word and an alternating fill pattern into fixed offsets of a control block, then clears three state fields within that block.
- `start_disk_dma_read_2`: Under a condition from the caller, loads the disk buffer pointer, programs the disk control register for an MFM read, enables disk DMA and starts a read of a fixed length.
- `start_disk_dma_write_2`: When bit three of a status byte is set, points the disk pointer at a buffer, writes control and DMA words, starts a write of a fixed length and returns the routine's result.
- `frag_move_btst_bne_subq_moveq_rts`: Short code fragment that copies an address to d0, then copies the memory at an offset from a0 to d1, then tests bit 1 of d1, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then copies 16384 to the memory at an offset from a0, then loads 255 into d0, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `deselect_drive_bit_2`: Reads a byte from register D1 and clears a single bit in the CIAB port B register, with the bit position selected by a stored drive index.
- `wait_drive_ready_status_2`: Writes all ones to a control register, calls two routines, then polls a status bit for a fixed count until it clears.
- `seek_drive_to_track_2`: Compares the stored track position with the target track, steps the head once for each track of difference, records the new position and returns 0.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_ciab_port_set_bit_2`: Reads a byte from a CIAB port and, when a flag indicates a positive value, clears one of its bits.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then copies 15000 to d0.
- `frag_subq_bne_rts`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `build_drive_select_bits`: Builds a drive-select port value by clearing the bit chosen from the drive index, clears a second bit when the drive's stored flag is set, and returns the value.
- `decode_run_length_pixels`: Decodes run-length pixel data into the output buffer using bit-reader primitives, writing literal bytes or copying repeated runs from prior positions.
- `frag_bne_rts`: Short code fragment that branches if the last result was not zero, then returns.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `init_audio_channels_and_hardware`: Clears two lookup tables (19 and 32 entries of four bytes each), then builds an audio channel descriptor table by walking a size/offset table at chip RAM address a fixed address, storing resolved pointers, word counts, a type tag of a fixed address, a value of 256, and thirteen handler function pointers per entry.
- `clear_audio_and_dma`: Clears the four audio volume registers, clears a bit in a global flag, writes a constant to another global, disables copper and DMA channels, and copies a value from a table into a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_display_and_interrupts`: Initializes the display and interrupt hardware by writing to the custom registers, sets up the display copper, and enables interrupts.
- `wait_for_flag_bit_set`: It writes the value 32 to a global variable and then spins in a loop until that variable's bit 5 becomes set, effectively waiting for an external agent to modify it.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `handle_blitter_status_check`: If the value in register D3 equals negative three, it writes all-ones into two consecutive 32-bit global variables; otherwise it calls another routine twice in a row.
- `decode_mfm_sector_loop_2`: Splits a byte into sector and offset fields, then loops over the sector count, filling gaps with an alternating-bit pattern and decoding sectors while advancing the sector position.
- `fill_buffer_with_gap_pattern`: It stores a fixed alternating-bit gap pattern into a buffer of 416 longwords, unless the first longword already holds that pattern, in which case it skips the work.
- `validate_sector_number_retry`: Reads a byte and returns when it is below eleven, which is the valid sector range.
- `decode_mfm_sector_loop`: Loops over a count of sectors, computing a destination offset from a passed value and a running counter.
- `blit_mfm_decode_pass`: Programs the blitter with source, mask and destination pointers and a size computed from a sector offset, then runs one bit-mask pass over a track buffer.
- `advance_sector_position_by_count`: Steps a sector index forward by one for each count in a register, wrapping back to zero after the eleventh sector, and calls a routine on each step.
- `start_blitter_copy_pass`: Computes three blitter pointer values from its input and an offset, programs the blitter control and size registers for a two-row copy, then starts the blitter.
- `validate_bitplane_interleave`: Verifies a bitplane memory layout by checking that two interleaved planes hold their expected alternating bit patterns, then repeatedly compares corresponding longwords across both planes and rejects mismatches, finally advancing through the buffer in fixed strides until the whole region is validated.
- `modify_byte_by_flag`: It reads a byte through a pointer and inspects bit 0 of the preceding byte to choose a branch, then either sets bit 7 or clears bit 7 of the target byte before writing it back.
- `check_bitplane_parity`: XORs the even-positioned bits of a run of longwords, then compares the result against a value derived from the same data and returns a flag byte depending on whether they match.
- `interleave_two_bitplane_words`: It takes the even-positioned bits from the first longword, shifted left one bit, and the odd-positioned bits from the second longword, then ORs them into a single combined longword.
- `calculate_xor_checksum_masked`: It XOR-accumulates a run of longwords whose count comes from a passed value, advancing a pointer each iteration, then returns the running value masked with the alternating-bit pattern.
- `shift_bits_across_long_pair`: It shifts the first longword left and the following word right by the same count, then merges the two shifted halves into a single 32-bit result.
- `call_self_three_times`: Performs three sequential calls to the same routine and returns without altering any data itself.
- `store_masked_bit_pattern`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `search_patterned_table`: It scans a table of paired short values, matching a run of -23462 and then comparing successive longwords against a table until a match is found, returning the associated index or -1 on exhaustion.
- `conditional_blitter_setup`: Branches on a register value, loading and storing a word through a pointer on one path, and on the other path programs the blitter control, size and pointer registers for a decode pass before calling a routine.
- `start_blitter_decode_pass`: Programs the blitter control, size and pointer registers for a decode pass, using a shifted parameter and a computed size, then calls a routine.
- `initialise_disk_controller_fields`: It writes a DMA control word and an alternating fill pattern into fixed offsets of a control block, then clears three state fields within that block.
- `start_disk_dma_read`: Programs the disk controller for an MFM read, stores the buffer pointer and transfer length, enables disk DMA, and starts a read of a fixed length.
- `start_disk_dma_write`: Polls a disk status bit and, when the transfer-complete flag is set, programs the disk control register for write precompensation, enables disk DMA channels, and starts a write of a fixed length.
- `wait_disk_transfer_done`: It polls a status word for a fixed number of passes, and when the transfer-complete bit is set it adjusts two fields and returns zero, otherwise it clears a field and returns -1 after the timeout.
- `tiny_moveq`: Small routine of 1 instruction that loads 255 into d1.
- `deselect_drive_bit`: Reads a byte from register D1 and clears a single bit in the CIAB port B register, with the bit position selected by a stored drive index.
- `wait_drive_ready_status`: Sets up a status register and waits for a disk status bit to clear within a fixed count, returning zero on success and an error code on timeout.
- `seek_drive_to_track`: Reads the stored track position from a global variable and compares it with a target track passed in a register.
- `poll_disk_flag_clear_timeout`: Polls a disk status bit in the port register for a bounded count, calling a routine on each pass.
- `read_ciab_port_set_bit`: Reads a byte from a CIAB port and, when a flag indicates a positive value, clears one of its bits.
- `read_ciab_port_delay`: Stores a value read from a CIAB port into a global variable, then spins in a loop that counts down from fifteen thousand before returning.
- `decrement_to_zero`: Decrements a counter in a register until it reaches zero, acting as a short busy-wait delay loop.
- `read_ciab_port_mask`: Reads a byte from a CIAB port and combines it with a bit mask derived from a shift amount.
- `setup_blitter_and_decrement_2`: Waits for a flag bit to clear, then programs custom graphics and blitter registers, zeroes a run of longwords in a global array, and sets up disk and interrupt control registers.
- `handle_input_button_decrement`: Reads a joystick or mouse button state and, when a button is pressed, decrements a per-button counter and adjusts a numeric value stored in a table.
- `setup_blitter_and_decrement`: Stores a fixed value into a global variable, sets a blitter pointer register, calls a routine, then decrements a counter byte and returns two input values.
- `copy_strided_byte_pairs`: Copies seven source bytes into a destination, writing each byte at a stride of 60 bytes and also at an offset 46 bytes further on within a destination buffer.
- `call_routine_sixteen_times`: Loops calling another routine sixteen times, then returns that routine's last result incremented by one.
- `init_and_wait_flag_bit_2`: Initialises a structure with a set of fixed control and pointer values, then polls a byte in that structure and loops until bit 6 of that byte is set.
- `init_and_wait_flag_bit`: Initialises a structure with a set of fixed control and pointer values, then polls a byte in that structure and loops until bit 6 of that byte becomes clear.
- `wait_while_flag_bit_set`: Polls a byte in a structure and loops until bit 6 of that byte becomes clear.
- `match_byte_counter_adjust`: Reads a byte from a global variable and from a location offset from a pointer, then stores the pointer's byte elsewhere.
- `decode_top_bit_byte_stream_2`: Looks up a type byte in a table indexed by a value, and for type one converts a number into its decimal digit characters stored into a global variable, with other types handled separately.
- `decode_top_bit_byte_stream`: Reads a byte stream from a pointer, branching on whether each byte has its top bit set, and writes the decoded bytes to a destination.
- `copy_bytes_with_strided_pairs`: Copies seven source bytes into a destination, writing each byte at a stride of 60 bytes and also at an offset 46 bytes further on within a destination stride of 92 bytes.
- `copy_bytes_at_strided_offsets`: Copies seven source bytes into a destination, advancing the source by 60 bytes and the destination by 46 bytes on each iteration.
- `build_pointer_table_from_strings`: Walks a run of zero-terminated strings starting at a fixed address and stores a pointer to each string into a table at a fixed address.

### Last Ninja 3 (1991)(System 3)(Disk 1 of 2)[cr Company][t +6 DC].adf bytes 6144-23040 (code never loaded by a reference run)

- `frag_pea_move_trap_rte`: Short code fragment that pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then raises software trap 0, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_pea_move_trap_rte_2`: Short code fragment that pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then raises software trap 0, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_btst_beq_bclr_movem_rts`: Short code fragment that copies 65535 to a fixed memory address, then tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then clears bit 3 of the memory at an offset from a6, then copies 3 to a fixed memory address, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_proximity_movement_value`: Checks that a global state word equals 282 and that bit 0 is set while bit 2 is clear in the flags at offset 74 of a global structure, then calls another routine and requires its result masked with 31 to be zero.
- `frag_move_movem_rts`: Short code fragment that copies 24 to d3, then copies d3 to the memory at an offset from a1, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpi_bne_lea_move_clr_andi_rts`: Short code fragment that compares d0 with 69, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then clears a fixed memory address, then copies 65534 to d0, then masks the condition codes with 254, then returns.
- `frag_cmpi_bne_clr_move_andi_rts`: Short code fragment that compares d0 with 95, then branches if the last result was not zero, then clears a fixed memory address, then copies a fixed memory address to d0, then compares d0 with 95, then branches if the last result was not zero, then clears a fixed memory address, then clears d0, then masks the condition codes with 254, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_rts_2`: Short code fragment that masks the condition codes with 254, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `test_value_against_range_bounds`: Compares a value in d0 against two 16-bit bounds at offsets 0 and 2 of the structure pointed to by a1, branching out if d0 is outside that range.
- `frag_andi_rts_3`: Short code fragment that masks the condition codes with 254, then returns.
- `lookup_tile_index_store_result`: Saves all registers, verifies A0 matches a global base address, computes an offset from words at offsets 30 and 32 of the structure masked with 32767, reads a byte from a pointer at offset 34 plus that offset, looks up a value in a table at 9876, multiplies it by 5 if a global word is non-negative, adds the product to the looked-up value, and stores the result into a global word.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bset_rts_2`: Short code fragment that sets bit 1 of the memory at a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `sort_pairs`: Sorts pairs of values in a structure using nested loops and conditional swaps, updating a flag to indicate whether any swaps occurred during the sorting process.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpi_beq_cmp_move_bset_movem_rts`: Short code fragment that compares d1 with 14, then branches if the last result was zero, then compares d0 with d1, then branches if the last result was zero, then copies 15 to d1, then sets bit d1 of d0, then copies d0 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `update_position_values`: Updates position-related values in a structure by performing arithmetic operations on coordinates and storing the results back into the structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `transform_data`: Transforms data between two memory locations using lookup tables, with nested loops that process byte values and store transformed results in a destination buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_memory_blocks`: Clears 9 longwords of memory starting at the address in a1, using a loop that decrements a counter in d4 and advances the pointer through post-increment addressing.
- `setup_blitter_registers`: Initializes multiple blitter registers including source and destination pointers, dimensions, and control words using values from registers and direct memory access to custom hardware registers.
- `frag_clr_move_movem_rte`: Short code fragment that clears a fixed memory address, then copies 32 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `reorder_global_data`: Reorders four longword values starting at a global variable address, moving them between specific memory locations with load and store operations.
- `update_coprocessor_data`: Updates coprocessor registers and performs conditional operations based on bit testing of a status word, including setting interrupt flags and modifying memory locations through hardware register access.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_bit_flags`: Sets specific bits in a byte value based on bit testing results from input register d0, using conditional branches to determine which bits to set in the target memory location pointed to by a0.
