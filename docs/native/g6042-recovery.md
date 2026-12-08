# Game 6042 (aunt arctic adventure (1988)(mindware)[t +3]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06042). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (911532 top-level bytes in 36 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 58 of 58 named (0 author symbols), 58 of 58 described (10 by rule, 31 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 673 of 673 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1685 of 1685 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 772122 |
| code | 7136 |
| data | 96065 |
| padding | 6513 |
| unused | 29696 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| echo | 2 | 117 | 2 |
| Aunt Arctic Adventure (1988)(Mindware)[t +3].adf:aunt_arctic_adventure | 3 | 417 | 9 |
| Aunt Arctic Adventure (1988)(Mindware)[t +3].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 179 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 397 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 377 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 85 | 4 |
| Aunt Arctic Adventure (1988)(Mindware)[t +3].adf:aunt_arctic_adventure#unpacked | 2 | 85 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- runtime segment an address: 172 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 41 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 74 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 80 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- aunt arctic adventure (1988)(mindware)[t +3]/Aunt Arctic Adventure (1988)(Mindware)[t +3].adf:aunt_arctic_adventure: crunched executable decrunched by XFDMaster (HQC Cruncher 2.0 (xfd), 32992 -> 32424 bytes), 16 of 16 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 12 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### echo

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Aunt Arctic Adventure (1988)(Mindware)[t +3].adf:aunt_arctic_adventure

- `load_hunks_and_relocate`: Opens dos.library, walks the Amiga hunk table linked list starting at address a fixed address to find the last hunk entry, then allocates two memory arrays (one for original hunk addresses and one for a working copy) using AllocMem with MEMF_ANY.
- `frag_movea_lea_move_addq_rts`: Short code fragment that copies a location in the code to a0, then loads the address of a location in the code into a1, then copies the memory at a0 to the memory at a1, then adds 4 to a0, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then returns.
- `allocate_memory_or_free_buffers`: Computes an allocation size from a table entry, tests bits 31 and 30 of that entry to set chip and fast memory requirements, then calls Exec AllocMem.
- `close_library_and_permit`: Calls one conditional library function when a flag is set, then calls another routine and a further library function, and returns zero.
- `free_two_stored_buffers`: Frees each of two stored memory blocks through the Exec FreeMem call when its pointer is nonzero, using a count from a global variable incremented by one and shifted left by two to compute the size.
- `scan_string_between_library_calls`: Calls a library function at offset negative 60 from a stored library base, then measures a zero-terminated string from an address in a0 by looping until it finds a null byte while counting characters in d3.
- `decode_run_length_pixels`: Decodes run-length-encoded pixel data from a bit-packed stream into a destination buffer pointed to by a1, reading control bits via a bit-refill helper and either copying literal bytes or back-referencing previously decoded pixels with an offset and length.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `output_bits_to_color_register`: Writes successive bits from a packed value into the background colour register (COLOR00), shifting right each iteration, and refills the value from a word pointed to by a0 with the high bit set when it runs out.

### Aunt Arctic Adventure (1988)(Mindware)[t +3].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a7, then calls another routine (7 times in a row), then jumps to another point in the code.
- `update_mouse_counter`: Reads mouse movement data from JOY0DAT, shifts right by 8, and compares the result to thresholds negative 15 and 15.
- `copy_animation_data`: Calculates an offset by doubling a global index, then copies two bytes from a table at that offset into two separate global addresses.
- `process_joystick_input`: Reads joystick fire button state from CIAA_PRA bit 6 and mouse button state from POTGOR bit 2, compares each against stored global values, and updates those globals when they differ.
- `clear_and_copy_table_entries`: Sets a global byte to negative one (255), then loads a destination address and a source structure address.
- `increment_and_render_two_digit_value`: Reads a global byte and compares it to 49; if not equal, increments a separate global byte at offset 50 in another memory region.
- `clear_and_copy_second_table_entries`: Sets a different global byte to negative one (255), then loads a destination address and a second source structure address.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 32767 to the memory at an offset from a5 (3 times in a row), then copies an address to the memory at an offset from a5, then clears the memory at an offset from a5, then copies 34752 to the memory at an offset from a5, then clears the memory at an offset from a5, then clears a fixed memory address, then returns.
- `disable_interrupts_and_jump`: Writes 32767 to DMACON, INTREQ, and INTENA to disable all DMA channels and interrupts.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0, then clears the memory at an offset from a0 (7 times in a row), then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `copy_table_data_and_zero_buffer`: In a nested loop of 16 outer iterations each performing 40 inner iterations, reads a byte from a local table via pointer in a2 and calls another routine to copy data into the structure at chip RAM address a fixed address, advancing the destination by 280 bytes per outer iteration.
- `copy_table_data`: Calculates an offset from a global table and copies several bytes from that table into a destination structure at specific intervals.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `enable_interrupts_and_trap`: Writes bit 15 to the INTENA hardware register at a fixed address to enable interrupts, loads the supervisor stack pointer with chip RAM address a fixed address, stores a fixed address into the jump vector table entry at offset 128, then executes a software trap.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_enter_loop`: Clears a global flag, saves all registers on the stack, disables DMA via DMACON, then calls several initialization subroutines.
- `main_game_loop_handler`: Initializes hardware registers and graphics subsystems, then enters a primary loop that polls joystick input via CIAA_PRA. It manages game state transitions by loading specific COPPER display lists into chip memory based on the current scene or mode, calls various subroutines to update logic and render frames, and handles vertical blank synchronization.
- `validate_memory_addresses`: Tests three different memory addresses by writing a sentinel value and reading it back, storing a corresponding address constant into a global variable at offset 10 for the first valid match.
- `frag_lea_move_cmpi_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1, then compares the memory at a1 (advancing a1) with an address, then branches if the last result was not zero, then returns.
- `frag_lea_move_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 40 to d0, then copies 29 to d1, then calls another routine, then returns.
- `execute_graphics_operations`: Performs multiple blitter operations by setting source and destination address pairs in global variables and calling helper routines to execute them.
- `frag_movea_adda_move_jsr_rts`: Short code fragment that copies a fixed memory address to a0, then adds a fixed memory address to a0, then copies 60 to d0, then copies 27 to d1, then calls another routine, then returns.
- `frag_lea_move_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 60 to d0, then copies 27 to d1, then calls another routine, then returns.
- `configure_blitter_parameters`: Sets up blitter parameters by computing memory addresses from a base pointer in a global variable plus three offset values stored at different global locations, storing each computed address into a global parameter field.
- `write_two_value_pairs`: Writes two fixed value pairs into shared variables and returns.
- `vertical_sync_wait`: Disables DMA by writing to the DMACON register, then polls the VHPOSR register waiting for the vertical beam to leave and re-enter the specified range.
- `frag_lea_move_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 31 to d0, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `frag_lea_move_adda_dbra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 31 to d0, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_ori_rts`: Small routine of 2 instructions that merges 84 into d7, then returns.
- `initialize_graphics_data`: Writes ten 32-bit constants into memory as pairs of 16-bit words, storing both the low word and the byte-swapped high word at consecutive offsets in two separate global data tables.
- `set_palette_values`: Writes five 32-bit color constants into a global data table as pairs of 16-bit words, storing both the low word and the byte-swapped high word at consecutive offsets starting from offset a fixed address.
- `load_sound_data`: Writes four 32-bit constants into a global data table as pairs of 16-bit words, storing both the low word and the byte-swapped high word at consecutive offsets starting from offset a fixed address.
- `update_palette_data`: Writes five 32-bit constants into a global data table as pairs of 16-bit words, storing both the low word and the byte-swapped high word at consecutive offsets starting from offset a fixed address.
- `update_state_variables`: Maps three separate global variables through lookup tables using sequential comparisons, writing transformed values into three other global variables.
- `render_numeric_stat_fields`: Reads several global numeric values, decomposes each into decimal digits by successive unsigned division by 10000, 1000, 100, and 10, then calls a digit-drawing routine for each digit at screen positions loaded from label tables.
- `frag_lea_lsl_move_adda_rts`: Short code fragment that loads the address of a fixed memory address into a0, then shifts d0 left by 1, then copies an indexed entry from a2 to d0, then adds d0 to a0, then copies the memory at an offset from a0 to the memory at an offset from a1 (5 times in a row), then returns.
- `reset_hardware_and_clear_memory`: Toggles bits in two byte-sized memory locations using a shift mask, disables DMA via DMACON, resets the coprocessor by writing to COP1LCH and COPJMP1, then clears 26000 longwords of memory starting at a fixed address.
- `initialize_dma_control`: Reads DMACONR into a global variable, enables all DMA channels, sets the COP1 jump address to a fixed location and triggers the coprocessor jump, then re-enables selected DMA channels.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decompress_packed_data_buffer`: Reads three header longwords from a local table to determine source pointer, destination size, and a checksum seed, then enters a main loop that calls a bit-refill routine and a bit-read routine to decode literal bytes and back-reference copy commands from a packed stream at a fixed address.
- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Aunt Arctic Adventure (1988)(Mindware)[t +3].adf:aunt_arctic_adventure#unpacked

- `decompress_packed_data_variant`: Reads three header longwords from a local table to set up source, destination, and checksum values, then decodes a packed bitstream at a fixed address by calling a bit-refill routine and a bit-read routine in a loop that produces literal bytes and back-reference copies.
- `frag_move_dbra_moveq_rts_2`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer_3`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
