# Game 6334 (merv the merciless (19xx)(probe software)[t +1 three amigos]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06334). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (919312 top-level bytes in 29 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 67 of 67 named (0 author symbols), 67 of 67 described (15 by rule, 44 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2060 of 2060 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 226720 bytes, 12 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3995 of 3995 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 414119 |
| code | 28400 |
| data | 123556 |
| padding | 6613 |
| unused | 346624 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:type | 2 | 363 | 12 |
| disk-validator | 1 | 386 | 1 |
| Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervie | 2 | 116 | 3 |
| Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:fuckacc | 3 | 223 | 6 |
| Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervok | 2 | 116 | 3 |
| Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2198 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 55 | 1 |
| Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervie#unpacked | 1 | 130 | 3 |
| Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervok#unpacked | 1 | 130 | 3 |
| Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervtest (raw code file, load address unknown) | 1 | 130 | 3 |
| Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:prog (raw code file, load address unknown) | 1 | 130 | 3 |

## Cases handled

- runtime segment an address: 1905 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 42 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- merv the merciless (19xx)(probe software)[t +1 three amigos]/Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervie: crunched executable unpacked with ancient scan (Time Cruncher 1.7 (xfd), 11260 -> 53334 bytes), 10 of 10 windows confirmed in reference RAM, loaded at an address: recovered as u8
- merv the merciless (19xx)(probe software)[t +1 three amigos]/Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:fuckacc: TNM Cruncher 1.1 (xfd) stream found by ancient scan (6016 -> 8916 bytes) but only 0 of 4 sampled windows are in reference RAM: not used
- merv the merciless (19xx)(probe software)[t +1 three amigos]/Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervok: crunched executable unpacked with ancient scan (Time Cruncher 1.7 (xfd), 12316 -> 102308 bytes), 9 of 9 windows confirmed in reference RAM, loaded at an address: recovered as u9
- merv the merciless (19xx)(probe software)[t +1 three amigos]/Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervtest: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- merv the merciless (19xx)(probe software)[t +1 three amigos]/Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:prog: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- merv the merciless (19xx)(probe software)[t +1 three amigos]/Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:PROG3: raw file found loaded verbatim in runtime segment an address at an address; classified through the recovered segment
- 4 never-loaded region(s), 226720 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `allocate_level_subsystems_2`: Allocates multiple subsystems for a level by calling an allocation function repeatedly with different resource types, storing returned handles at offsets 600, 604, and 608 of the structure in a2.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_byte_offset_and_dispatch`: Computes a byte offset by shifting a long value at offset 220 of the structure in a1 left by two bits, adding the base pointer stored at offset 224, reads a byte from that address via a0, then divides a pointer loaded from offset 928 of a4 by four and passes it along with a constant 240 to a function through a5, then branches onward.
- `compute_index_and_dispatch`: Computes a byte offset by reading a long at offset 220 of the structure in a1, shifting it left by two bits, and adding the base pointer at offset 224, then reads a byte from that computed offset relative to a0.
- `advance_level_and_allocate_subsystems`: Increments a counter at offset 224 of the structure in a1, compares it against a byte from a table indexed by a value at offset 220, and branches out if the counter exceeds that byte.
- `allocate_level_subsystems`: Sets a flag at offset 616 of the game state structure pointed to by a2, then repeatedly calls a routine via a5 with command code 232 and source pointers from offsets in the game state (216, 220, 148, 248, 292) to allocate or initialize subsystems.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### disk-validator

- `initialize_disk_validator_state`: Initializes disk validator state by writing digit characters into a display buffer at computed offsets, resetting several global counters and flags (including zeroing fields at offsets 760, 764, 768 and setting offset 756 to the value at offset 600 minus three), then iterates over a table of entries computing per-entry shift amounts, bit masks, and word indices from a base index stored in a global variable.

### Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervie

- `decode_rle_bitstream_to_vram`: Reads a packed bitstream from a data table via two helper routines, decoding variable-length RLE tokens into bytes that are stored back-to-front into chip RAM at offset a fixed address.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_right_bits_with_early_exit`: The routine shifts a 32-bit value right by one bit repeatedly, loading a new 32-bit word from a table pointed to by a pointer each time the shifted value becomes zero, and stops early if a counter reaches -1.

### Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:fuckacc

- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `parse_hunk_headers_build_segments`: Reads hunk header entries from a source structure, allocates chip memory for each segment based on the count field multiplied by 8, fills per-segment size fields with an incrementing offset plus 2, then iterates through hunk type codes (999–1002) to copy or relocate data into the allocated segments via linked-list node copying and stream decompression subroutines.
- `copy_linked_list_node_fields`: If a flag in d5 is nonzero it increments d6, sets d5 to 1, and returns.
- `unpack_stream_with_pointer_shift`: Decompresses a packed stream like its neighbour, reading bits through a shift routine that takes a 32-bit value from the four bytes before the source pointer, shifts it right and sets its top bit.
- `shift_pointer_value_2`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_bitmask_and_store_pointer`: Shifts a bit mask right one bit per iteration, reloading it from the previous longword when it empties, and stores the low word of an address into a global on each step.

### Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervok

- `decompress_rle_to_buffer`: Reads compressed tokens from a data table via pointer in a0, decodes each token by calling helper routines to read shift counts and random bits, then writes decoded bytes into the output buffer pointed to by a2 using nested loops with dbra.
- `shift_pointer_value_3`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_right_bits_with_early_exit_2`: The routine shifts a 32-bit value right by one bit repeatedly, loading a new 32-bit word from a table pointed to by a pointer each time the shifted value becomes zero, and stops early if a counter reaches -1.

### Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_exception_vector_zero`: Loads the address of a data block into address register a0, stores that pointer into a global variable at offset 128, then executes a trap instruction to invoke the operating system exception handler.
- `initialize_chipset_and_clear_memory`: Sets up user and supervisor stack pointers, masks and enables CIA-A interrupts, saves the CIA-A control register value, copies two blocks of data from chip RAM to lower memory, installs three interrupt handler vectors in the executive vector table, calls a sub-routine, then disables most custom interrupts.
- `frag_move_rte_jsr_jmp`: Short code fragment that copies 4095 to a fixed memory address, then returns from the exception, then calls another routine (5 times in a row), then jumps to another point in the code.
- `advance_scrolling_and_reset_state`: Increments a scroll counter at offset 5AC of a global area and when it reaches a threshold stored at offset 5AE resets the counter, then calls clear-bit and set-bit routines on three bitplane pointers using row and column data from lookup tables.
- `clear_bit_in_grid_cell`: Computes a byte offset from the row in d2 (multiplied by 34) and the column in d1 (divided by 8), adds it to the base pointer in a0, then clears the appropriate bit within that byte using a mask built from the remainder of the column divided by 8.
- `set_bit_in_grid_cell`: Computes a byte offset from the row in d2 (multiplied by 34) and the column in d1 (divided by 8), adds it to the base pointer in a0, then sets the appropriate bit within that byte using a mask built from the remainder of the column divided by 8.
- `poll_audio_dma_completion`: Increments a global counter and when it reaches 100, checks three pending flags; for each set flag it programs an audio channel's length, period, volume, and DMA control registers, then polls DMACONR until the corresponding audio DMA bit clears, at which point it resets that flag.
- `copy_map_block_to_display_buffer`: When a global flag equals 1, computes a source offset from a tile index by dividing by 20 and 6 to get row and column, then copies a 3-by-25 grid of six-byte entries from a map table at a fixed address into the display buffer at a fixed address using nested loops; if the tile index is below 40 it also sets several global flags and triggers audio DMA.
- `copy_second_map_block_to_buffer`: When a global flag equals 1, checks that a tile index does not exceed 220 (clamping it to 222 if so), then computes a source offset by dividing the index by 20 and 6 for row and column, and copies a 3-by-25 grid of six-byte entries from a map table at a fixed address into a display buffer at a fixed address using nested loops.
- `checks_command_byte_dispatch_flag`: Compares a global flag at offset 2808 against 1; if not equal, branches away.
- `process_command_byte_dispatch`: Compares the command byte in D0 against values 58 and 59, branching to separate handlers for each; otherwise copies a tile block from chip memory at address a fixed address using coordinates from registers A5 and A4 via a subroutine call, then increments both counters and loops back.
- `dispatches_command_byte_values_2`: Compares the command byte in D0 against two specific values, branching to separate handlers for each match.
- `dispatches_command_byte_values`: Compares the command byte in D0 against two specific values, branching to separate handlers for each match.
- `copy_tile_block_to_vram`: Computes source and destination addresses from input registers D0, D1, and D2 using multiplication by 34 and 448 respectively, then copies a grid of 52 words (arranged as 4 rows of 13) from the source table at chip memory offset a fixed address to the destination in video memory.
- `vblank_interrupt_handler_dispatch`: Saves all registers, acknowledges the vertical blank interrupt via INTREQ, reads VPOSR to compute the current raster line, and dispatches through a jump table based on that line value.
- `advance_scroll_row_and_blit`: Advances source and destination pointers by fixed offsets, decrements a loop counter with DBRA, then increments a row index; when twelve rows are done it decrements a global scroll-row counter.
- `scroll_screen_and_blit_tile_row`: Scrolls the display by advancing source and destination pointers through a loop of seventeen blitter transfers of four rows each, then increments a row counter until it reaches twelve.
- `advance_tile_row_and_compute_blitter`: Advances a row counter over seventeen iterations, decrementing a vertical position global and checking two state flags.
- `render_level_tiles_and_manage_state`: Loops seventeen times to configure the blitter for copying four rows of thirty-two pixels from a source table to a destination buffer, then processes game state variables including resetting scroll coordinates and copying data blocks between memory addresses based on conditional flags.
- `finish_blit_and_clear_pixel_buffer`: Adds 6912 to a0 and 3072 to a1, then loops back via dbra on d6 to repeat the blit setup.
- `load_bitplane_data_tables`: Opens dos.library, first trying the standard open and falling back to an older version if needed.
- `copy_word_block_to_bitplane`: Copies single words from a source area starting at a fixed address to a destination bitplane area starting at a fixed address in a four-level nested loop structure: the innermost loop copies 4 words with a stride of 2560 between them, then adjusts the source pointer and repeats through outer loops with strides of 510 and 480.
- `handle_audio_dma_interrupts`: Checks four custom interrupt request bits; for audio it programs AUD0LCH, AUD0LEN, AUD0PER and AUD0VOL from a two-entry table or a fixed sample, cycling through entries.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `initialize_copper_dma_and_interrupts`: Writes a copper list address to COP1LCH, strobes COPJMP1 to start execution immediately, then writes value 33249 to DMACON enabling DMA channels and interrupt dispatch.
- `frag_movem_move_andi_tst_bne_jsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then masks d0 with 64, then tests d0, then branches if the last result was not zero, then copies 16 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `update_scroll_and_parse_command`: Adjusts a scroll index toward a target, writes hardware display registers for the new position, computes sprite pointers from a base address minus an offset times 86, and fills a buffer with word values clamped between 9255 and 11815.
- `handle_cia_keyboard_interrupt`: CIA-A interrupt handler that sets INTREQ bit 3, reads CIAA_ICR, and if no pending serial transfer exists reads the keyboard data from CIAA_SDR, rotates and inverts it to decode a key code, then stores the previous CIAA_CRA value into a global byte and writes decimal 97 to CIAA_CRA and decimal 255 to CIAA_SDR to complete the handshake.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics_resources`: Opens the graphics library, allocates chip memory for a bitmap of 320 by 200 pixels with a depth of one, and creates a view at coordinates ten comma twenty.

### Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervie#unpacked

- `initialize_game_system_2`: Sets up the interrupt vector table at address zero, copies chip memory blocks to work RAM areas, initializes custom registers for DMA and interrupts, clears multiple sprite or object data tables, loads a secondary code block from expansion memory, and enters the main game loop which polls CIA-A interrupt flags and processes input state.
- `clear_globals_and_zero_tables`: Initializes ten global word and long variables to specific values, loads two table base addresses into a1 and a2, then iterates 16 times writing zeros to four consecutive words at each pointer position in both tables, finishing by clearing one more global word.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies 1 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervok#unpacked

- `initialize_game_system_3`: Sets up the Amiga hardware by acknowledging CIA interrupts, copying chip memory blocks to fast RAM, configuring custom registers for DMA and interrupts, installing vector handlers, clearing multiple work buffers, decompressing data from a packed table, initializing game state variables, and calling two sub-routines that appear to load or process additional data.
- `reset_variables_and_clear_buffers`: Stores initialization constants into ten global memory locations, sets up two pointers to separate buffer areas in chip memory, and uses a 16-iteration dbra loop to write zero words sequentially through both buffers via post-indexed addressing, then clears a trailing global variable.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies 1 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:mervtest (raw code file, load address unknown)

- `initialize_game_state_and_hardware`: Clears CIA interrupts, copies data blocks from chip memory to fast memory, initializes interrupt vectors, sets up custom registers for DMA and display, and enters a main loop that polls input and updates game state variables.
- `reset_game_state_variables`: Sets several global word variables to zero or one, stores a long pointer value and two constants of 270 into separate globals, then loops 16 times clearing four words per iteration across two chip-memory tables via post-increment pointers in a1 and a2, and finally zeroes another global word.
- `frag_move_rts_3`: Short code fragment that copies 1 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies 1 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### Merv the Merciless (19xx)(Probe Software)[t +1 Three Amigos].adf:prog (raw code file, load address unknown)

- `initialize_game_system`: Clears CIA interrupts, copies chip memory blocks between chip RAM regions, zeroes work areas, installs vector table entries, sets custom registers for DMA and interrupts, initializes game state variables, and calls a subroutine to load additional data.
- `initialize_state_and_clear_tables`: Writes initial values to multiple global variables including setting one flag to 1, storing a long address, and placing the constant 270 in two globals, then clears sixteen entries of four words each in two separate tables using pointer-based iteration with dbra on d7 before zeroing a final global.
- `frag_move_rts_4`: Short code fragment that copies 1 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies 1 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
