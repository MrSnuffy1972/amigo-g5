# Game 6108 (challenge of the matrix, the (1991)(scorpius software)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06108). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901632 top-level bytes in 21 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 393 of 393 named (62 author symbols), 393 of 393 described (133 by rule, 146 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1561 of 1561 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6945 of 6945 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 143002 |
| code | 10992 |
| data | 198127 |
| padding | 4743 |
| unused | 544768 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| picend | 1 | 380 | 16 |
| Mouseclick | 1 | 3 | 1 |
| picshow | 1 | 491 | 15 |
| NOISEPLAYER | 2 | 233 | 8 |
| Challenge of the Matrix, The (1991)(Scorpius Software).adf:Matrix | 1 | 1283 | 62 |
| Challenge of the Matrix, The (1991)(Scorpius Software).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 64 | 1 |
| NOISEPLAYER#unpacked | 7 | 4447 | 282 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 5 |

## Cases handled

- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-rs-m1500-unpk00): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 48 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- challenge of the matrix, the (1991)(scorpius software)/Challenge of the Matrix, The (1991)(Scorpius Software).adf:c/NOISEPLAYER: crunched executable decrunched by XFDMaster (PowerPacker 3.0 (xfd), 17752 -> 31820 bytes), 10 of 13 windows confirmed in reference RAM: recovered as a hunk executable
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 112 bytes, added as run-time units
- challenge of the matrix, the (1991)(scorpius software)/Challenge of the Matrix, The (1991)(Scorpius Software).adf:c/NOISEPLAYER: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### picend

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `write_nonempty_string_to_output`: When its nonzero argument is set, measures a null-terminated string and writes it through the DOS Write routine to the saved output handle, skipping empty strings.
- `load_file_into_buffer`: Locks a file by name, examines it to check for a regular file entry and read its size, allocates a buffer of that size, opens the file in mode 1005 decimal, reads the full contents into the buffer, closes the file, and returns the buffer pointer; on any failure it frees the allocated block and returns zero.
- `frag_move_movea_jsr_bsr_suba_bra`: Short code fragment that copies d6 to d1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d4 to a0, then calls another routine, then subtracts a0 from a0, then jumps to another point in the code.
- `allocate_block_with_size_header`: Allocates a memory block through the system allocator and, if the allocation succeeds, writes the first argument plus four into the block's first longword.
- `free_block_if_nonnull`: Frees the memory block at the pointer argument through the system FreeMem routine, doing nothing when the pointer is null.
- `terminate_string_at_length`: When a task field is set, saves the buffer pointer in a global slot and writes a null terminator at the position given by the length argument.
- `parse_next_argument_token`: Advances a global argument pointer past spaces, then extracts the next token, accepting quoted strings and stopping at a space or comma.
- `frag_movem_clr_move_movea_jsr_btst_rts`: Short code fragment that saves registers on the stack, then clears d0, then clears d1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests bit 12 of d0, then restores saved registers from the stack, then returns.
- `measure_c_string_length`: Counts the characters in a null-terminated string and returns the count, not including the terminator.
- `execute_graphics_sequence`: Calculates two 16-bit values by adding d0 and d1 and subtracting one, then calls another routine twice using these values, calls a third routine, and finally calls the third routine again using a value derived from the first calculation.
- `frag_movem_move_bsr_addq_rts`: Short code fragment that saves registers on the stack, then copies d0 to d2, then calls another routine, then adds 1 to d0, then adds 1 to d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies d1 to d3, then calls another routine, then restores saved registers from the stack, then returns.
- `execute_graphics_calls`: Calls a routine via a6 using coordinates from d0 and d1, then calls another routine via a6 using coordinates from d2 and d3.
- `fill_rectangle_via_rastport`: Extends the four word arguments in d0 through d3 to long words, saves them along with a0 and a1 on the stack, loads a graphics library base from a global variable, calls RectFill with the rast port pointer in a1 and the x, y, width, height coordinates from d0 through d3, then restores registers and returns.
- `close_named_screen_via_port`: Parses the next argument token; if it is null or a lone question mark, prints a usage message and returns zero.

### Mouseclick

- `program`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns.

### picshow

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `write_nonempty_string_to_output_2`: When its nonzero argument is set, measures a null-terminated string and writes it through the DOS Write routine to the saved output handle, skipping empty strings.
- `load_file_with_error_cleanup`: Locks a file by name, examines it to verify a regular file entry and obtain its size, allocates a buffer of that size, opens the file in mode 1005 decimal, reads the full contents into the buffer, closes the file, and returns the buffer pointer; on failure it frees the buffer and returns zero.
- `allocate_block_with_size_header_2`: Allocates a memory block through the system allocator and, if the allocation succeeds, writes the first argument plus four into the block's first longword.
- `free_block_if_nonnull_2`: Frees the memory block at the pointer argument through the system FreeMem routine, doing nothing when the pointer is null.
- `terminate_string_at_length_2`: When a task field is set, saves the buffer pointer in a global slot and writes a null terminator at the position given by the length argument.
- `parse_next_argument_token_2`: Advances a global argument pointer past spaces, then extracts the next token, accepting quoted strings and stopping at a space or comma.
- `frag_movem_clr_move_movea_jsr_btst_rts_2`: Short code fragment that saves registers on the stack, then clears d0, then clears d1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests bit 12 of d0, then restores saved registers from the stack, then returns.
- `measure_c_string_length_2`: Counts the characters in a null-terminated string and returns the count, not including the terminator.
- `execute_graphics_sequence_2`: Calculates two 16-bit values by adding d0 and d1 and subtracting one, then calls another routine twice using these values, calls a third routine, and finally calls the third routine again using a value derived from the first calculation.
- `frag_movem_move_bsr_addq_rts_2`: Short code fragment that saves registers on the stack, then copies d0 to d2, then calls another routine, then adds 1 to d0, then adds 1 to d2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies d1 to d3, then calls another routine, then restores saved registers from the stack, then returns.
- `execute_graphics_calls_2`: Calls a routine via a6 using coordinates from d0 and d1, then calls another routine via a6 using coordinates from d2 and d3.
- `fill_rectangle_via_rastport_2`: Extends four word arguments in d0 through d3 to long words, preserves them and a0/a1 on the stack, loads a graphics library base from a global pointer, invokes RectFill on the rast port in a1 using the coordinate and dimension arguments, then restores all saved registers and returns.
- `load_and_display_ilm_file`: Parses command-line arguments, loads an IFF ILBM image file into memory by scanning for BMHD, CMAP, and BODY chunks, applies a color palette via the graphics library SetRGB4 call, then opens a custom screen through the intuition library and renders the decoded bitmap pixel data onto it, using RLE decompression with literal and repeat runs.

### NOISEPLAYER

- `process_hunk_relocation_table`: Walks an Amiga executable hunk table checking for hunk type codes 1004 (end), 1003 (relocation data) and 1010 (end-of-table marker), allocating memory via AllocMem for each code-1003 hunk, copying longword data from the loaded segment into it, and building a linked list of allocated blocks while patching relocation entries in place.
- `delay_and_free_stack_space`: Decrements a word counter in d1, and when it reaches zero advances a pointer by the value stored at the address it points to.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_bytes_backward_with_bit_shift`: Reads a byte count from the stack, shifts it right by one and uses the result as an offset into a buffer pointed to by a3.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_bits_and_fill_bitplane`: Performs a multi-word bit shift using lsr, roxl, and roxr instructions across registers d4 and d5, refilling from memory below a0 when the shift register empties.
- `read_register_and_trap`: Reads a 16-bit value from the hardware register at offset 2849 into d4, executes a trap with code 6, then ORs d2 into d0.

### Challenge of the Matrix, The (1991)(Scorpius Software).adf:Matrix

- `PROGRAM`: Short code fragment that calls another routine (3 times in a row).
- `GAMELOOP`: Calls title screen, initialization, assignment, matrix copy, energy bar, and score display routines once, then enters a repeating frame loop that calls pause, cycle, escape, speed calculation, sound off, fire check, move check, player movement, and timer routines followed by two delay-and-music segments separated by loading a global counter from another global variable.
- `frag_move_jsr_jmp`: Short code fragment that copies 15 to a fixed memory address, then calls another routine (2 times in a row), then jumps to another point in the code.
- `DELAY`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then returns.
- `MINETIME`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `EXPLODE`: Plays a fire sound effect, then iterates over a two-by-two grid of map cells starting from adjusted global address and location offsets.
- `SUBCHECK`: Compares a byte at the address in a0 against constants one, two, five, six, and eight, branching to call another routine when the value matches one, two, five, six, or eight; otherwise it returns without calling anything.
- `CALCSPEED`: Short code fragment that copies 1600 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then subtracts 600 from a fixed memory address, then returns.
- `JEWELPTS`: Clears a tile object, zeroes a byte at a global address, adds ten to a score word in a global variable, then calls routines for century checking, score display, matrix update, and sound playback before clearing a flag byte at offset seven of the score structure.
- `MINEIT`: Short code fragment that copies a fixed memory address to a1, then calls another routine (2 times in a row), then copies a fixed memory address to a0, then copies 0 to the memory at a0, then copies 1 to a fixed memory address, then calls another routine (2 times in a row), then copies 0 to a fixed memory address, then returns.
- `FIRECHECK`: Reads the CIAA_PRA register and exits if the fire button bit is set (sign flag).
- `LAYMINE`: Enables DMA channels by writing to the DMACON register, zeroes a weapon-type global, checks if a byte at a global address equals one and conditionally calls another routine, then stores five mine graphic pointers into global slots, copies the tile via another routine, saves the current position and bit location into mine-tracking globals, sets the byte at that address to nine, and plays a fire sound.
- `STDPTS`: Clears a tile object, zeroes a byte at a global address, increments a score word in a global variable by one, then calls routines for score addition, score display, matrix update, and an eat sound before clearing a flag byte at offset seven of the score structure.
- `REPTS`: Loads a bit location into a1, stores three standard tile graphic pointers and two null pointers into global graphic slots, calls another routine to copy the tile, sets a byte at a global address to one, increments a score word by one, then calls routines for an eat sound, score addition, score display, and matrix update before clearing a highlight flag and setting a repeat flag to one.
- `SUBMATRIX`: Decrements a tile counter and when it reaches 3, waits for vertical blank by polling the VHPOSR register, disables DMA, wipes the screen, displays a level-complete message via SENTC, plays a gong sound, delays, resets score and delay variables to zero or one, increments the current level and energy counters (capping energy at 10), updates the energy bar, and calls ASSIGN and COPYMATRIX to set up the next level.
- `HOLE`: Short code fragment that copies 0 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `ESCAPE`: Short code fragment that compares a fixed memory address with 117, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `DEAD`: Disables DMA by writing to DMACON, displays a game-over message via SENTC, plays three gong sounds, then polls CIAA_PRA in a loop waiting for a button press (sign bit set).
- `CENTURY`: Calls the score-adding routine ten times in succession by branching to it with bsr.w, then returns.
- `ADDSCORE`: Increments five global byte counters from least to most significant digit position; each counter is reset to zero when it reaches 10 and the next more-significant counter is incremented, cascading carry through all five positions.
- `MOVEYOU`: Checks a movement flag byte and decrements a delay counter; when the delay expires it adjusts a player address and bitplane offset by direction-specific deltas (13 rows vertically, 1 column horizontally) then clears the flag, otherwise it dispatches to one of four movement handler routines based on the direction value.
- `CHECKMOVE`: Returns immediately if a movement-in-progress flag is nonzero.
- `NULLOBJECT`: Short code fragment that copies 2292 to a fixed memory address, then copies 2192 to a fixed memory address, then copies 2232 to a fixed memory address, then copies 2212 to a fixed memory address, then copies 2252 to a fixed memory address, then returns.
- `MOVEUP`: Short code fragment that loads the address of a fixed memory address into a5, then copies the memory at an offset from a5 to d6, then branches if the last result was not zero, then subtracts 1 from a fixed memory address, then calls another routine, then returns.
- `MOVEDOWN`: Short code fragment that loads the address of a fixed memory address into a5, then copies the memory at an offset from a5 to d6, then branches if the last result was not zero, then adds 1 to a fixed memory address, then calls another routine, then returns.
- `MOVELEFT`: Short code fragment that loads the address of a fixed memory address into a5, then copies the memory at an offset from a5 to d6, then branches if the last result was not zero, then copies a fixed memory address to a0, then adds 1 to a0, then copies a fixed memory address to d0, then subtracts 1 from a fixed memory address, then calls another routine, then returns.
- `PRINTYOU`: Short code fragment that copies a fixed memory address to a0, then adds 1 to a0, then copies a fixed memory address to d0, then calls another routine (2 times in a row), then returns.
- `HORZSHOW`: Saves a global horizontal coordinate, shifts d0 right by one and stores the result back, writes a byte from a global table to the address in a0, advances a0 by 2, then sets or clears bit 0 of the byte at that new location depending on whether the original d0 was odd, and finally restores the saved coordinate.
- `CHY`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a0, then copies d0 to the memory at a0, then adds 16 to d0, then adds 2 to a0, then copies d0 to the memory at a0, then returns.
- `MOVERIGHT`: Short code fragment that loads the address of a fixed memory address into a5, then copies the memory at an offset from a5 to d6, then branches if the last result was not zero, then copies a fixed memory address to a0, then adds 1 to a0, then copies a fixed memory address to d0, then adds 1 to a fixed memory address, then calls another routine, then returns.
- `LETTER`: Checks if the character at a0 is a space; otherwise subtracts 96 to get an index and walks through an alphabet table in 16-byte steps to find the glyph, then copies 8 bytes of bitmap data into two screen regions separated by 7680 decimal bytes, advancing the destination by 40 decimal bytes per row.
- `SENTC`: Short code fragment that calls another routine, then subtracts 8319 from a1, then adds 1 to a0, then tests the memory at a0, then branches if the last result was not zero, then returns.
- `DIGIT`: Copies 8 bytes of digit bitmap data from a source in a0 to a destination in a1, advancing both pointers by 40 decimal bytes each iteration for the top half, then offsets the destination by 7680 decimal bytes and copies another 8 rows for the bottom half.
- `SHOWSCORE`: For each of six digit positions, computes a destination address in the bitplane at offsets from 7713 through 7718, reads the corresponding score byte from one of six global variables, loops to select the correct 16-byte glyph from a digit font table, and calls the DIGIT routine to render it.
- `ENERBAR`: Reads the energy level from a global variable; if nonzero, stores five graphic pointers into consecutive global slots and calls ENERSHOW in a loop that decrements the energy counter each iteration.
- `ENERSHOW`: Copies bitmap data from five separate graphic source pointers to a single destination buffer in five sections, each offset by 8000 decimal bytes from the previous; each section uses nested loops to copy 2-byte-wide rows across 7 iterations with a stride of 38 decimal bytes between rows.
- `CHAN1SAMP`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to the memory at an offset from a5, then copies 2078 to the memory at an offset from a5, then copies a fixed memory address to the memory at an offset from a5, then copies 64 to the memory at an offset from a5, then copies 33282 to the memory at an offset from a5, then returns.
- `EATSAMP`: Computes a sample address by adding an offset of 508 to a global base address and writes it to the audio channel 0 location register.
- `FIRESAMP`: Computes a sample address by adding an offset of 5024 to a global base address and writes it to the audio channel 0 location register.
- `CHINGSAMP`: Computes a sample address by adding an offset of 5688 to a global base address and writes it to the audio channel 0 location register.
- `GONG`: Sets up audio channels 0 and 1 with the same sample address (global base plus offset 8442), length 701, period 856, and initial volume 64, then enables DMA for both channels.
- `SOUNDOFF`: Short code fragment that loads the address of a fixed memory address into a5, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns, then copies 1 to the memory at an offset from a5, then returns.
- `CHAN2SAMP`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to the memory at an offset from a5, then copies 2078 to the memory at an offset from a5, then copies a fixed memory address to the memory at an offset from a5, then copies 64 to the memory at an offset from a5, then copies 33284 to the memory at an offset from a5, then returns.
- `CHAN3SAMP`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to the memory at an offset from a5, then copies 2078 to the memory at an offset from a5, then copies a fixed memory address to the memory at an offset from a5, then copies 64 to the memory at an offset from a5, then copies 33288 to the memory at an offset from a5, then returns.
- `MUSIC`: Decrements three independent delay counters; when any counter reaches zero, reads a note word and a delay word from the corresponding voice table at the current point offset, stores them into global variables, calls the appropriate channel sample routine, and advances the point by 4 bytes.
- `TITLESCREEN`: Waits for vertical blank, disables DMA, calls GOTITLE to display the title graphics, sets up a tile counter and message pointer, then enters a loop that cycles tiles, delays, and decrements a timer (initialized to 150).
- `TILECYCLE`: Advances a tile counter, finds and copies the corresponding tile into the bitplane at offset 4010, then displays a message from a pointer that is advanced by 16 bytes each call.
- `GOTITLE`: Displays a text message via SENTC, then copies four groups of five graphic tiles (each group loaded into consecutive global graphic pointers) at successive bitplane offsets spaced 3 words apart.
- `FINDOBJECT`: Selects on the tile type byte in D0 one of thirteen graphic sets (hole, standard tile, reinforced, killer, tower, jewel, energy, mine-off, mine-on, and four pusher directions) and stores the five corresponding bitmap pointers into consecutive global variables GRAPHIC1 through GRAPHIC5.
- `ASSIGN`: Selects a level block by indexing into a table of 104-byte entries using a global counter, then copies 104 bytes from that block into a buffer.
- `COPYMATRIX`: Advances a level pointer by 104 bytes, then runs a nested loop (3 rows by 12 columns) that calls FINDOBJECT and COPYTILE twice per iteration with a delay of 3000 between pairs.
- `WIPE`: Waits for vertical blank by polling bit 1 of the VHPOSR register at custom offset 6, then writes 47 to DMACON at offset 150.
- `INITBITMAP`: Allocates chip memory for a four-bitplane bitmap and a copper list, builds the copper list with bitplane and sprite pointer loads followed by null entries terminated by a move-to-cop1jl instruction, then writes the color palette (32 registers), display window dimensions, and bitplane control registers directly to custom hardware before enabling DMA.
- `COPYTILE`: Copies graphic data from five source addresses into a destination buffer pointed to by a1, writing 2 bytes per row across 23 rows with a 38-byte stride between rows.
- `INITVARS`: Sets initial values for numerous global variables: energy to 10, score to 0, current level to 1, colour to 4080, place to 0, tiles/flag/timer/collision flag to 0, three delay counters to 1, maximum value to 1600, three point values and a mine address to 0, five secondary counters to 0, and weapon type to 0.
- `PAUSE`: Checks whether the keyboard serial data register equals a specific key code; if so, writes 1 to the DMA control register, displays a pause message via a text-output routine at an offset into a bitmap table, then enters a loop that waits for the key release followed by a second loop calling delay, cycle, and music routines until the key is pressed again.
- `SAMPMEMORY`: Allocates 9844 bytes of chip memory via AllocMem with memory type 2, stores the returned pointer in a global variable, then copies 9843 bytes from a predefined sample data table into the allocated block using a byte-by-byte loop.
- `FREESAMPMEM`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `SPRITEMEM`: Allocates 72 bytes of chip memory via AllocMem with memory type 2, stores the returned pointer in a global variable, then copies 71 bytes from a predefined sprite data table into the allocated block using a byte-by-byte loop.
- `FREESPRITE`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `FREEBITMEM`: Writes 32864 to the DMA control register at offset 150 of Custom, opens graphics.library, stores its output RASTPORT pointer into the COP1LCH register and clears COPJMP1, then frees a bitplane memory block of 40000 bytes and a copper list block of 200 bytes via FreeMem.
- `CYCLE`: Reads a global colour variable and adjusts it by plus or minus 16 depending on a direction flag, bouncing at boundaries of 4080 and 3840.

### Challenge of the Matrix, The (1991)(Scorpius Software).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_movea_moveq`: Short code fragment that copies d0 to d2, then merges 0 into d0, then copies the memory at an offset from a5 to a0, then loads 105 into d1, then loads 46 into d4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `manage_library_resource`: This routine manipulates a table of data, performs several library calls to manage resources, and executes code via pointers stored in memory.

### NOISEPLAYER#unpacked

- `manage_library_resource_2`: This routine manipulates a table of data, performs several library calls to manage resources, and executes code via pointers stored in memory.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `handle_library_close_request`: If a message pointer is non-zero, it forbids tasks and replies to that message.
- `dispatch_music_player_request_2`: Loads a pointer from a global variable into address register a0 and compares the byte at that address against decimal 10 and decimal 63; if neither matches, it checks whether another global flag is zero and then masks the first word at the pointed-to location with decimal 65247 to compare against several two-byte command codes.
- `dispatch_music_player_request`: Compares byte at offset two of the structure in a0 against ASCII digits one through six to select a track number stored into a global variable.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 65534 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies d0 to the stack, then copies 65534 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `initialize_music_player`: Adds an interrupt server, checks for an already-open audio device via a library call, constructs a file path by copying a directory string and appending a slash followed by a filename from a data structure in a loop, then dispatches to format-specific initialization based on a global format-type byte compared against values 1 through 6, displaying corresponding status messages.
- `remove_interrupt_and_cleanup`: Calls two subroutines, sets a global flag byte to 1, then checks another global flag; if nonzero it loads an IORequest structure pointer into a0 and calls exec.RemIntServer (offset -114) with the device library base in a6, then calls one more subroutine before returning.
- `dispatch_command_byte_value`: Compares a global byte variable against values 4, 5, 6, 1, 2, 10, 7, 8, 9, and 11 in sequence, calling a different subroutine for each match via bsr or jsr, then returns; if no value matches it calls one more routine before returning.
- `process_input_switch`: Handles input processing by checking a global variable against multiple values and calling corresponding functions, with some cases sharing the same function call.
- `identify_file_format`: Compares the global variable's content against various magic numbers and sets a global variable to different byte values based on matching conditions, returning specific codes for each match.
- `write_smpl_mdat_strings`: Calls another routine twice with different filename pointers from global variables; after the first call succeeds and a global pointer is nonzero, writes the four bytes 'smpl' then 'mdat' sequentially through that pointer, returning the result of the second call.
- `parse_filename_find_mdat`: Clears eight global variables, then scans a buffer character by character looking for the sequence 'm', 'd', 'a', 't'; if found it stores a pointer to that location, calls another routine twice while writing 'smpl' and 'mdat' into the pointed-to buffer, and accumulates results; if a null terminator is reached first it sets a flag byte to 1 and calls another routine.
- `frag_move_addi_movea_jsr_tst_beq_rts`: Short code fragment that copies 65538 to d1, then copies a fixed memory address to d0, then adds 5100 to d0, then copies a fixed memory address to a6, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a fixed memory address, then returns.
- `free_memory_block_adjust_pointer`: Checks a global flag; if zero, subtracts 5000 from a pointer variable.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `update_color_register`: Reads a pointer from offset 4 of the structure in a2 into a local table, then iterates over packed data read from a source buffer pointed to by a0, calling helper routines to decode nibble values and copy bytes downward through the output buffer in a1.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_roxl_subq_bne_move_dbra`: Short code fragment that loads 0 into d1, then shifts d5 right by 1, then rotates d1 left through the extend flag by 1, then subtracts 1 from d7, then branches if the last result was not zero, then copies d6 to d7, then copies the memory just below a0 (moving a0 down) to d5, then loops back while counting down d0, then returns.
- `count_string_length_then_call`: Scans forward from a string pointer in a0, incrementing a counter until it encounters a null terminator byte.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `open_read_and_validate_file`: Sets a flag to 1, opens a file by name via dos.Open in mode 1005.
- `open_read_and_close_file`: Opens a file by name with mode 1005 using dos.Open, and if successful reads data into a buffer via dos.Read storing the byte count in a global variable, then closes the file with dos.Close.
- `allocate_and_open_device`: Saves registers, allocates 40 bytes of memory via exec.AllocMem, stores the pointer in a global variable, then allocates a signal via exec.AllocSignal and opens the input.device using exec.OpenDevice with an IORequest; on success it issues a command 9 DoIO call to begin reading, otherwise it frees resources and returns minus one.
- `close_device_and_free_resources`: Loads a global pointer to a previously allocated structure; if the IORequest command field at offset 28 equals 9 it changes it to 10 and calls exec.DoIO, then conditionally calls exec.CloseDevice, exec.FreeSignal, two cleanup subroutines on sub-structures, and finally frees the main 40-byte block via exec.FreeMem.
- `frag_movem_movea_moveq_move_bset_jsr_rt`: Short code fragment that saves registers on the stack, then copies a location in the code to a5, then copies a fixed memory address to a6, then loads 0 into d0, then copies the memory at an offset from a5 to d1, then sets bit d1 of d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_moveq_cmpi_beq_bra`: Short code fragment that saves registers on the stack, then copies a1 to a5, then copies a0 to a1, then loads 0 into d1, then compares the memory at an offset from a0 with 1, then branches if the last result was zero, then compares the memory at an offset from a0 with 2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_cmpi_beq_bne_move_andi_cmp_bra`: Short code fragment that calls another routine, then compares a fixed memory address with 6, then branches if the last result was zero, then compares a fixed memory address with 4, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then masks d0 with 72, then compares d0 with 72, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_bne_beq_bra`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was not zero, then compares the memory at an offset from a0 with 69, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_bne_beq_bra_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then compares the memory at an offset from a0 with 104, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_bne_beq_bra_3`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then compares the memory at an offset from a0 with 105, then branches if the last result was zero, then jumps to another point in the code.
- `check_flags_and_traverse_pointer`: Compares a global byte at offset 5312 to 3 and exits if not equal; otherwise tests bits 13 and 14 of a word at offset 8 from a0, then follows a pointer chain by loading the longword at offset 0 of a0 into a0 and repeating.
- `frag_move_bra`: Short code fragment that copies a1 to d0, then jumps to another point in the code.
- `update_pointer_via_call`: If a value in d1 is not zero, it copies a longword from a pointer in a0 to the address pointed to by d1, then calls a routine using a pointer from a6 and values from a5, finally returning with d0 set to the original value from a0.
- `allocate_port_and_signal`: Allocates a signal bit via exec.AllocSignal, allocates 34 bytes of memory via exec.AllocMem, initializes it as a message port with type 4, stores the signal bit at offset 15 and the task pointer from exec.FindTask at offset 16, then either adds the port to the system via exec.AddPort or initializes an empty message list.
- `release_port_and_free_signal`: If a0 is not null and the longword at offset 10 is nonzero, calls exec.RemPort to remove the port, sets the type byte at offset 8 to 255, clears the word at offset 20, frees the signal stored at offset 15 via exec.FreeSignal, then frees the memory block of size 34 via exec.FreeMem.
- `allocate_struct_with_size`: If a0 is nonzero, allocates 48 bytes of memory with flags 65537 via exec.AllocMem, sets the type byte at offset 8 to 5, stores the size value 48 as a word at offset 18, and stores the input pointer from a0 as a longword at offset 14.
- `free_struct_by_stored_size`: If a0 is not null, sets the type byte at offset 8 to 255, writes negative one as a longword to offsets 20 and 24, then calls exec.FreeMem using the size stored as a word at offset 18 of the structure.
- `frag_cmpi_bne_clr_bra`: Short code fragment that compares the memory at an offset from a0 with 206, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_clr_bra_2`: Short code fragment that compares the memory at an offset from a0 with 207, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `test_flags_and_set_global_byte`: Tests bit 9 of the word at offset 8 from a0 and exits if set; tests bits 6 and 7 and exits if both are clear; then compares the word at offset 6 to 78, and if equal sets a global byte at address 5311 to 255.
- `frag_cmpi_bne_st_rts`: Short code fragment that compares the memory at an offset from a0 with 79, then branches if the last result was not zero, then sets a fixed memory address to all ones, then returns.
- `dispatch_sound_effect_command`: Saves all data and address registers, then checks a global flag byte at offset 4893; if nonzero it restores registers and returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_jsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_jsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_clr_bsr_bra`: Short code fragment that clears d0, then calls another routine, then jumps to another point in the code.
- `frag_jsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `poll_joystick_and_update_counter`: Calls another routine, then checks whether a global byte equals 8; if so it tests a second flag byte, clears it when nonzero, increments a word counter wrapping to 0 after 31, and calls a third routine before returning.
- `handle_timer_and_joystick_input`: Tests a global byte flag; if nonzero it clears it, decrements a word counter (wrapping to 31 when negative), and calls another routine; then tests another flag byte and checks bit 6 of CIAA_PRA and bit 2 of POTGOR for joystick button presses, decrementing a countdown byte and branching back to an earlier address if still nonzero.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (subi.l, ori.b) and then falls through into the code that follows, with no return of its own.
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
- `frag_movem_lea_tst_bmi_bsr_bra`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then tests the memory at an offset from a6, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `frag_tst_beq_bne_lea_clr_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a0, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_bsr_movem`: Short code fragment that calls another routine (2 times in a row), then restores saved registers from the stack.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_movea_tst_beq_subi_rts`: Short code fragment that loads the address of a location in the code into a5, then copies the memory at an offset from a6 to a4, then tests the memory at an offset from a6, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a6, then returns.
- `frag_move_tst_beq_clr_rts`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a6, then tests the memory at an offset from a6, then branches if the last result was zero, then tests the memory at an offset from a6, then branches if the last result was zero, then clears the memory at an offset from a6 (2 times in a row), then copies 1 to the memory at an offset from a6, then returns.
- `scan_seven_entries_for_flag`: Copies a5 into a0, clears the byte at offset 10 from a6, then repeatedly calls another routine on successive four-byte entries starting from a0; after each call it tests the byte at offset 10 of a6 and exits early if nonzero, otherwise advances a0 by 4 and continues through seven iterations before returning.
- `check_byte_range_and_flag`: Compares the unsigned byte at offset 72 from a0 to 144 and exits if below; compares it to 254 and if equal sets that byte to 255, then tests the word at offset 8 from a0 for zero before returning.
- `frag_tst_beq_subi_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then returns.
- `dispatch_audio_channel_command_2`: Reads a command word from offset 104 of the structure in a0, uses it as an index (shifted left by 2) into a table pointed to by offset 40 of a0, and stores the result at offset 40 of the structure in a6.
- `frag_move_andi_asl_lea_adda_jmp`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 2, then loads the address of a location in the code into a1, then copies an indexed entry from a1 to d1, then loads the address of a location in the code into a1, then adds d1 to a1, then jumps to the address in a1.
- `frag_addi_bra`: Short code fragment that adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_rts`: Short code fragment that adds 1 to the memory at an offset from a0, then returns.
- `frag_cmpi_beq_move_cmp_bne_bra`: Short code fragment that compares the memory at an offset from a0 with 129, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_addi_bsr_move_rts`: Short code fragment that adds 1 to the memory at an offset from a5, then calls another routine, then copies 65535 to the memory at an offset from a6, then returns.
- `frag_tst_beq_cmpi_subi_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a0 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 255 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_subi_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a0, then copies the memory at an offset from a6 to the memory at an offset from a0, then jumps to another point in the code.
- `load_pattern_index_and_jump`: Reads a byte from offset 41 of the structure in a6, masks it with 127, stores the result as a signed byte at offset 72 of the structure in a0, then uses it (shifted left by 2) as an index into a table at offset 1024 of the base in a4 to compute and store a pointer at offset 40 of the structure in a0.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies 255 to the memory at an offset from a0, then returns.
- `frag_move_tst_bne_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `load_channel_pattern_and_command`: Saves the current pattern pointer and command word from the channel structure in a0, reads a new pattern index from offset 41 of the event structure in a6 (masked to 7 bits) and stores it at offset 72 of the channel, then resolves the corresponding pattern address from a table at offset 1024 relative to a4 and writes it to offset 40 of the channel.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `init_noise_player_state`: Checks a global flag at offset 0 of a data table; if already set it branches away, otherwise sets the flag to one, copies bytes from offsets 43 and 41 of the structure in a6 into offsets 25 through 27, and compares the byte at offset 24 against offset 25 to set or negate a direction byte at offset 28 before branching to another routine.
- `frag_move_clr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `parse_entity_data_block`: Reads a 16-byte entity data block indexed by a slot number from the structure in a5, using a base pointer in a4 plus an offset of 2048.
- `initialize_entity_offsets`: The routine copies six word values from a source pointer and an optional seventh into a structure in A5, and for each valid entry it writes a base-plus-table offset into a long field, clears a long field and sets a word field to all ones.
- `frag_bsr_clr_lea_move_movem_rts`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then loads the address of a location in the code into a1, then copies 2 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `frag_move_bra_5`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addi_bra`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then copies the memory at a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addi_bra_2`: Short code fragment that copies the memory at a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `init_entity_direction_state`: Increments a 16-bit counter at offset 4 of the structure in a5, then if a global flag is zero sets it to one and initializes direction fields at offsets 25 through 28 of the entity structure in a6 from bytes in a0, comparing the current position byte at offset 24 against the target byte at offset 25 to set or negate a direction sign byte at offset 28.
- `frag_move_clr_bra_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `init_three_audio_channels`: Loads three base addresses into registers (a6, a5, and a4 pointing to the audio DMA register block) then calls a subroutine three times, advancing a5 by 4 bytes and a4 by 16 bytes between each call, to configure three consecutive audio channels.
- `frag_tst_beq_bpl_bmi_subi_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then branches if the last result was not negative, then tests the memory at an offset from a5, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `process_channel_volume_and_loop`: Clears a flag byte at offset 259 of the record in a5, calls three subroutines, then manages a countdown timer from the structure in a6: when it reaches zero it reloads from offset 27 and accumulates into offset 24, resetting when matching offset 25.
- `dispatch_script_opcode`: Reads an opcode byte from the current script entry pointed to by a structure offset 48 of a5, indexed by a word counter at offset 64 of a5, and stores it into a pointer at offset 40 of a6.
- `frag_addi_rts_2`: Short code fragment that adds 1 to the memory at an offset from a5, then returns.
- `frag_addi_bra_2`: Short code fragment that adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_move_bra`: Short code fragment that clears the memory at an offset from a5 (3 times in a row), then copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_andi_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with an address, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then copies d0 to the memory at a4, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_cmpi_subi_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies 255 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subi_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `compute_channel_data_pointer`: Reads a byte at offset 41 of the structure in a6, masks off bit 7, shifts left by 2, and adds to the pointer at offset 0 to form an address.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a5, then returns.
- `compute_note_frequency_from_table`: Reads a byte at offset 41 of the structure in a6 and adds it to a byte at offset 17 of the record in a5, masks to 8 bits, doubles for word indexing, then looks up a word from a PC-relative table.
- `decrement_timer_and_accumulate`: When a flag byte in the record at A5 is set, adds a byte value to a short accumulator and, if a companion field is zero, mirrors the sum into a second record; it then decrements a counter byte and, at zero, reloads it from a companion byte and inverts and increments a byte field.
- `update_playback_position_with_wrap`: If a word at offset 192 of the record in a5 is nonzero, decrements a byte counter at offset 131 and reloads it from offset 130 when it reaches zero.
- `frag_add_cmp_beq_bcc_bra`: Short code fragment that adds the memory at an offset from a5 to d0, then compares d0 with d1, then branches if the last result was zero, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_tst_beq_subi_rts_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then returns.
- `decrement_volume_with_clamping`: Copies a byte from offset 114 to offset 113 of the record in a5, then compares a byte at offset 114 against a byte at offset 96.
- `frag_move_clr_rts`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5, then clears the memory at an offset from a5, then returns.
- `frag_move_add_cmp_ble_rts`: Short code fragment that copies the memory at an offset from a5 to d1, then adds d1 to the memory at an offset from a5, then compares d0 with the memory at an offset from a5, then branches if the comparison was less or equal, then returns.
- `dispatch_audio_channel_command`: Reads a command word from offset 40 of a configuration structure pointed to by a6, selects one of four audio channel state entries using the low two bits of the second byte as an index, and skips processing if that channel is already busy.
- `initialize_audio_channel_parameters`: Compares the byte at offset 40 of the structure in a6 with 246 and branches away if not equal.
- `frag_cmpi_bne_clr_bra_3`: Short code fragment that compares the memory at an offset from a6 with 245, then branches if the last result was not zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `init_channel_from_config`: Initializes a channel state structure by copying configuration bytes from offsets 40-43 of the config structure in a6 into specific fields of the channel at a5, including volume, period, and sample pointer resolved via a lookup table.
- `copy_channel_state_from_config`: Copies bytes from offsets 41 and 43 of the configuration structure in a6 into the channel state at offsets 130, 131, 192, and 193 of the structure in a5, then masks byte 40 of the config with 63, stores it at offset 17, uses it as an index into a word table to load a value into offset 160 after saving the previous value at offset 194, and branches to another routine.
- `frag_movem_lea_andi_asl_adda_move_clr_r`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then masks d0 with 3, then shifts d0 left by 2, then adds d0 to a5, then copies the memory at an offset from a5 to a fixed memory address, then clears the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `reset_game_state`: Clears and initializes a block of state pointed to by a6, copies values from a table indexed by a field in that block, updates several global variables and a small table, and then zeroes a set of globals.
- `set_direction_from_d0_bytes`: Saves registers a5-a6, loads two PC-relative table pointers into a6 and a5, checks a word at offset 46 of the structure in a6 for zero (bailing out if so), then stores the low byte of d0 at offset 25 and the high byte at offsets 26 and 27 of that structure.
- `frag_move_clr_movem_rts`: Short code fragment that copies 0 to the memory at an offset from a6, then clears the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `load_address_table`: Stores four addresses from a table into offsets 4, 8, 12, and 16 of a structure in a0, then restores a1 from the stack and returns.
- `frag_move_lea_clr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then clears the memory at an offset from a6, then copies the top of the stack to a0, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `load_table_entry`: Sets a 16-bit word at offset 64 of a structure in a6 to one, uses a value in d0 to fetch a 32-bit longword from a table into offset 68 of a structure in a5, clears offset 132 of a5, and sets offset 102 of a5 to all ones.
- `populate_structure_fields`: Sets a 16-bit word at offset 64 of a structure in a6 to one, copies d0 to offset 100 of a structure in a5, copies a1 to offset 68 of a5, clears offset 132 of a5, and sets offset 102 of a5 to all ones.
- `frag_bset_move_lea_movea_rts`: Short code fragment that sets bit 5 of d0, then copies a6 to the stack, then loads the address of a location in the code into a6, then copies d0 to the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `set_flagged_global_from_register`: Takes a word from a data register, sets bit six of it, and stores the result in a shared variable.
- `reset_audio_hardware`: Clears four audio volume registers, sets a value of fifteen in a hardware register, and uses a value from a table to write a word to a specific offset in another table after performing bitwise operations.
- `copy_table_data`: Copies data from two source locations to a destination table using a loop that runs thirty-one times.
- `store_self_reference_in_ram`: The routine writes a global variable into a RAM location, then stores the address of that global variable back into the global variable itself, and finally stores the address of another routine into a RAM location.
- `frag_move_lea_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to a fixed memory address, then copies the top of the stack to a6, then returns.
- `frag_movem_move_andi_beq_bsr`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then calls another routine.
- `frag_jsr_movem_move_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then copies a location in the code to the stack, then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies d0 to the stack, then copies 4095 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `generate_audio_parameters`: Performs multiple calculations involving multiplication and addition to populate several tables, then enters a loop to initialize a structure with various values and pointers.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `reset_audio_channel_state`: Decrements a longword counter at offset 15 of the stack frame and branches back if nonzero, then calls another routine.
- `frag_movea_move_bne_bsr_bra`: Short code fragment that copies the memory at an offset from a1 to a0, then copies the memory at an offset from a1 to d0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_add_tst_beq_bpl_cmp_bge_bra`: Short code fragment that adds the memory at an offset from a1 to d0, then tests the memory at an offset from a1, then branches if the last result was zero, then branches if the last result was not negative, then compares d0 with the memory at an offset from a1, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmp_ble_move_add_cmpi_bge_bra`: Short code fragment that compares d0 with the memory at an offset from a1, then branches if the comparison was less or equal, then copies the memory at an offset from a1 to d0, then adds the memory at an offset from a1 to d0, then compares d0 with 135, then branches if the comparison was greater or equal, then copies 135 to d0, then jumps to another point in the code.
- `clamp_volume_and_accumulate`: Clamps a 16-bit value in d0 to a maximum of one thousand and stores it at offset six of the structure in a0, then calls another routine.
- `process_audio_channel_mixing`: Clamps a word at offset 24 of the record in a1 to a maximum of 1019, then if a byte counter at offset 44 is nonzero adds a word from offset 32 to an accumulator at offset 30 and decrements the counter, negating the source and reloading the counter when it reaches zero.
- `blend_audio_samples`: If certain conditions are met, it performs a loop to add two bytes from different locations, shifts the result, and stores it back into a table.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then copies d0 to the memory at an offset from a1, then returns.
- `configure_audio_hardware`: Manages a list of pointers by decrementing counters and updating a pointer in a structure, then performs several calls to subroutines with different addresses in a1, updates hardware registers with values from a structure, and uses two loops to process data.
- `update_structure_fields`: Checks a bit in a word, and if set, copies values from a table into a structure pointed to by another part of the table.
- `frag_move_beq_andi_lsl_addi_movea_btst`: Short code fragment that copies the memory at an offset from a0 to d1, then branches if the last result was zero, then masks d1 with 255, then shifts d1 left by 1, then adds 2866 to d1, then copies d1 to a2, then tests bit 6 of the memory at an offset from a0, then branches if the last result was zero, then copies the memory at a2 to the memory at an offset from a1, then jumps to another point in the code.
- `init_channel_from_event`: Initializes a channel state structure pointed to by a1 from an event record in a0: ORs the current note word into a global flag, stores the instrument pointer and copies three pitch/volume fields from it, then computes the voice address as base plus the event's instrument byte times 40.
- `frag_movea_btst_bne_move_lsr_bra`: Short code fragment that copies the memory at an offset from a2 to a3, then tests bit 1 of the memory at an offset from a2, then branches if the last result was not zero, then copies the memory at an offset from a2 to d0, then shifts d0 right by 1, then copies d0 to the memory at an offset from a1, then jumps to another point in the code.
- `apply_channel_instrument_effects_2`: Processes packed nibble fields from bytes at offsets 3 through 7 of an event record in a0, applying pitch slide, volume, vibrato, and other instrument effect parameters to a channel state structure in a1.
- `apply_channel_instrument_effects`: Reads packed nibble fields from bytes at offsets 3 through 7 of the event record in a0, looks up corresponding pitch or parameter values from a word table indexed by a2, and writes them into offsets 18 through 45 of the channel state structure in a1.
- `parse_audio_channel_instrument_data`: Clears a word at offset 30 of the record in a1, masks d0 to 4 bits and sign-extends it into offset 32.
- `frag_andi_ext_move_clr_bne_btst_beq_bra`: Short code fragment that masks d0 with 15, then sign-extends d0, then copies d0 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies the memory at an offset from a0 to d0, then branches if the last result was not zero, then tests bit 7 of the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_bne_clr_bra_4`: Short code fragment that compares d0 with 255, then branches if the last result was not zero, then clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_btst_beq_move_clr_bra`: Short code fragment that tests bit 7 of the memory at an offset from a0, then branches if the last result was zero, then copies d0 to the memory at an offset from a1 (2 times in a row), then clears the memory at an offset from a1, then jumps to another point in the code.
- `parse_second_volume_parameter_byte`: Clears bit 7 of d0, negates and sign-extends it if the result is nonzero, then stores it as a word at offset 36 of the record in a1.
- `frag_clr_btst_beq_move_cmp_bgt_neg_bra`: Short code fragment that clears the memory at an offset from a1, then tests bit 6 of the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater, then negates d0, then jumps to another point in the code.
- `frag_bclr_bne_neg_move_bra`: Short code fragment that clears bit 7 of d0, then branches if the last result was not zero, then negates d0, then copies 135 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_ext_rts`: Short code fragment that copies 1019 to the memory at an offset from a1, then sign-extends d0, then copies d0 to the memory at an offset from a1, then returns.
- `frag_movea_jsr_bset_rts`: Short code fragment that copies a location in the code to a0, then calls the routine whose address is in a0, then sets bit 1 of a fixed memory address, then returns.
- `frag_movea_move_jsr_bset_rts`: Short code fragment that copies a location in the code to a0, then copies 20085 to the memory at an offset from a0, then calls another routine, then sets bit 1 of a fixed memory address, then returns.
- `frag_movea_move_jsr_bset_rts_2`: Short code fragment that copies a location in the code to a0, then copies 20085 to the memory at an offset from a0, then calls another routine, then sets bit 1 of a fixed memory address, then returns.
- `frag_movea_jsr_rts`: Short code fragment that copies a location in the code to a0, then calls another routine, then returns.
- `frag_movea_jsr_rts_2`: Short code fragment that copies a location in the code to a0, then calls another routine, then returns.
- `frag_movea_jsr_rts_3`: Short code fragment that copies a location in the code to a0, then calls another routine, then returns.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_moveq_movea_jsr_bset_rts`: Short code fragment that loads 1 into d0, then copies a location in the code to a0, then calls the routine whose address is in a0, then sets bit 1 of a fixed memory address, then returns.
- `frag_moveq_movea_jsr_rts`: Short code fragment that loads 0 into d0, then copies a location in the code to a0, then calls the routine whose address is in a0, then returns.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_parameters`: Copies a long value to a table, fills a block of memory with bytes from another source using a loop, and calculates a value based on a table lookup and arithmetic to store in a global variable before performing a loop that writes several long words to memory based on values in a structure.
- `frag_movem_bsr_moveq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `update_audio_channel_registers`: Decrements a global frame counter, then loops four times over audio channel structures advancing by 32 bytes each, writing the period word at offset 0 to the custom chip audio register at offset 6, copying the sample pointer longword from offset 4 into the register block, and writing the length word from offset 8 to offset 4.
- `frag_cmpi_bne_move_andi_add_bsr_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies the memory at an offset from a0 to d3, then copies the memory at an offset from a0 to d4, then masks d3 with 15, then masks d4 with 15, then adds d3 to d4, then adds the memory at an offset from a0 to d4, then calls another routine, then jumps to another point in the code.
- `process_sprite_batch_and_tick`: Loops over sprite entries advancing both the source pointer by 32 bytes and destination pointer by 16 bytes per iteration, calling a subroutine for each entry.
- `perform_dma_and_loop_copy`: Moves a byte between two memory locations, calls another routine, writes a word to a hardware register, and then enters a loop that performs a series of operations including a conditional branch and a call to another routine for four iterations.
- `process_dma_entity_commands`: Iterates over four entity slots starting at a channel index stored in a global variable, reading a 4-byte descriptor from a DMA data table to locate a command entry.
- `process_entity_command_byte`: Iterates over entities, clearing fields at offsets 12 and 13 of each entity structure, then reads a command byte from a data buffer pointed to by a2.
- `update_entity_attribute`: Clears a bit in the CIAA port and modifies various fields of a structure pointed to by a register based on a value in a register, including performing arithmetic on a 16-bit counter in a global variable and updating a byte in a table when a specific counter reaches thirty.
- `prepare_dma_audio_channel`: Clears bit 7 of the channel control byte at offset 0 of the structure in a2, then copies eight longwords from a pointer table into a destination buffer if that pointer is non-zero.
- `update_dma_configuration`: Copies a 32-bit word and a 16-bit word from a source structure to a destination and updates the DMA control register by setting bit 15 and adding a value from d1.
- `initialize_dma_audio_channel`: Initializes an audio playback channel structure in a2 by copying sample pointer, length, period, volume, and control parameters from a source note/event record indexed by d7 in a3.
- `copy_dma_channels_and_negate`: Copies a channel control byte from offset 2 of the source structure in a2 to offset 9 of the destination in a1, substituting a byte from offset 25 of a table indexed by d7 when that byte equals -1.
- `set_player_sprite_offset`: The routine writes a 16-bit value from a table indexed by a byte in D4 to the word at offset six from the pointer in A1.
- `update_channel_pattern_data`: Loops four times over channel structures spaced 32 bytes apart in a2 and hardware registers spaced 16 bytes apart in a1, calling another routine when the byte at offset 26 of each structure is non-zero.
- `update_channel_parameters`: Updates three sets of channel parameters by reading values from a pattern table indexed by a track number, calculating pitch or frequency offsets using bit shifts and multiplication/division, and writing results to output offsets.
- `decrement_and_check_counter`: Decrements a value in a loop, increments a word at offset 14 of a structure, and if a comparison with a value in another structure matches, clears a word at offset 14 and a byte at offset 29.
- `initialize_audio_hardware`: Clears a byte at offset 951 of the structure pointed to by a global pointer, then scans 127 bytes starting at offset 952 to find the maximum value.
- `frag_clr_move_rts_3`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_movea_addq_move_cmp_blt_clr`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then adds 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was less, then clears a fixed memory address, then jumps to another point in the code.
- `initialize_all_audio_channels`: Loads four channel configuration structures from a table into a6 and pairs each with the corresponding hardware audio register base address in a5, calling a setup subroutine for each of the four channels.
- `select_sample_from_period_byte`: Reads a byte from a global variable, divides it by three using signed division, and branches based on whether the high word of the result is zero or two.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `search_table_for_minimum_word`: Doubles d0 as a word index, reads a 16-bit value from offset 16 of the structure in a6 into d1, then loops up to 36 times reading words from a table starting at a global pointer.
- `frag_move_rts_3`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `dispatch_audio_events_per_channel`: Computes an offset into a command table using a global index byte and a pattern byte from a data structure, clears a word counter, then calls a per-channel event handler for each of the four audio channels with their respective hardware register bases.
- `process_audio_channel_event`: Reads a four-byte event from a command stream indexed by d1, extracts a channel number from nibbles of the first two bytes, and if nonzero loads a sample pointer from a table, sets playback parameters (period, length, repeat offset) from a 30-byte-per-entry data table in a3, and updates the DMA audio registers for channel a5.
- `process_audio_channel_command`: Advances the playback pointer at offset 10 of the structure in a6 by the value in d3, loads a word from a table indexed by d4 into offset 14, and copies offset 18 to offset 8 of the structure in a5.
- `apply_audio_channel_command`: Masks the word at offset 16 of the structure in a6 with 4095, writes the word at offset 20 to the DMACON register, clears the byte at offset 27, and copies data from offsets 4 and 8 of the structure into fields of another structure pointed to by a5.
- `configure_audio_channels`: Runs two delay loops of 300 iterations each, then writes a global word ORed with bit 15 to the DMA control register at custom offset 154.
- `frag_move_andi_clr_cmp_beq_bge_rts`: Short code fragment that copies the memory at a6 to d2, then masks d2 with 4095, then copies d2 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then compares d2 with d0, then branches if the last result was zero, then branches if the comparison was greater or equal, then copies 1 to the memory at an offset from a6, then returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6, then returns.
- `adjust_audio_sample_length_counter`: Reads a byte from offset 3 of the structure in a6 into offset 23 and clears offset 3 if nonzero.
- `adjust_audio_sample_length`: Subtracts d0 from the word at offset 16 of the structure in a6, then compares it with the word at offset 24.
- `compute_phase_increment_value`: Reads a byte at offset 3 of the structure in a6 and stores it at offset 26 if nonzero.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `dispatch_channel_command_byte`: Reads the command word at offset 2 of the structure in a6, extracts the low nibble as a command code, and branches to one of several handler subroutines (codes 0 through 4) or falls through to copy the value at offset 16 into offset 6 of the output structure in a5.
- `accumulate_period_offset_value`: Reads the byte at offset 3 of the structure in a6, shifts it right by 4 to extract the high nibble, and if that value is nonzero adds it as a word to the word at offset 18 of the same structure.
- `frag_moveq_move_andi_sub_bpl_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at an offset from a6, then branches if the last result was not negative, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `decrement_position_clamp_minimum`: Subtracts a byte parameter from a 16-bit position.
- `increment_position_clamp_maximum`: Adds a byte parameter to a 16-bit position.
- `dispatch_command_byte`: Reads a command byte at offset 2 from the structure in a6, masks it to its low four bits, and dispatches through a chain of comparisons against five values (14, 13, 11, 12, 15), returning immediately if none match.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `frag_not_rts`: Short code fragment that inverts a fixed memory address, then returns.
- `frag_move_subq_not_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then inverts a fixed memory address, then returns.
- `frag_cmpi_ble_move_rts`: Short code fragment that compares the memory at an offset from a6 with 64, then branches if the comparison was less or equal, then copies 64 to the memory at an offset from a6, then copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `clamp_byte_and_copy`: Clamps a byte at an offset from a pointer to a maximum value and, if the byte is non-zero, copies it to a global variable.
- `frag_movem_movea_moveq_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then loads 255 into d0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_moveq_jsr_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then loads 0 into d0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_lea_move_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then calls another routine, then returns.
- `frag_lea_move_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then calls another routine, then returns.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `disable_audio_playback`: Clears the audio playing flag and zeroes four audio channel period registers.
- `initialize_complex_structure`: Sets a bit in a hardware register, populates several pointers in a structure using offsets from a global variable, performs a loop to copy data, and initializes multiple fields in a large structure including audio registers and DMA settings.
- `frag_lea_tst_bne_rts`: Short code fragment that loads the address of a location in the code into a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `configure_audio_hardware_2`: Calls four routines to initialize data, writes to the custom chip registers, and then enters four separate loops that decrement values in a structure and write the results to specific hardware register offsets.
- `parse_next_audio_event`: Advances through an event stream pointed to by the structure in a0, wrapping offsets at 64 bytes and resetting a global channel counter after five events.
- `initialize_structure_from_data`: Initializes fields in the structure pointed to by a0 from source data, conditionally enables DMA by writing a word to the DMACON register at a fixed address, and copies multiple bytes from two lookup tables indexed by computed offsets into the structure.
- `frag_moveq_tst_beq_subq_bra`: Short code fragment that loads 0 into d7, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `process_sample_pattern_events`: Reads event bytes from a pattern data stream pointed to by a base pointer plus an offset stored at offset 50 of the player structure in a0, handling markers for loop-back (225), repeat-count masking (224), and DMA/audio-control setup (226) which writes DMACON at a fixed address and loads a voice descriptor from a table indexed by the event parameter.
- `process_sample_instrument_event`: Checks for an event marker byte of 231 at the data pointer in d0, then reads an instrument index from the second byte at a1 and uses it to compute an offset into a 10-byte-per-entry table via a4.
- `frag_cmpi_bne_moveq_move_lsl_movea_adda`: Short code fragment that compares d0 with 231, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a1 to d0, then shifts d0 left by d6, then copies a location in the code to a1, then adds d0 to a1, then copies a1 to the memory at an offset from a0, then copies d7 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_move_addq_bra`: Short code fragment that compares d0 with 232, then branches if the last result was not zero, then copies the memory at an offset from a1 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `process_sample_event_and_compute_period`: Checks for an event marker byte of 227 at the data pointer in a1, optionally advancing a sample offset and loading two parameter bytes into offsets 27 and 28, then reads a waveform index from a table pointed to by offset 18.
- `reload_sample_counter_and_check_marker`: Decrements a byte counter at offset 23 of the structure in a0 and if it reaches zero, reloads it from the byte at offset 24, then computes a pointer by adding the word at offset 16 to the long at offset 10.
- `frag_cmpi_beq_bne_move_andi_subq_bra`: Short code fragment that compares d0 with 225, then branches if the last result was zero, then compares d0 with 224, then branches if the last result was not zero, then copies the memory at an offset from a1 to d0, then masks d0 with 63, then subtracts 5 from d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `compute_audio_volume_and_period_2`: Stores a byte from the address in a1 into offset 45 of the structure in a0, increments the word at offset 16, then computes a waveform index by combining signed offsets 43, 8, and 44, masking to 127, and looking up a word from a table.
- `update_audio_volume_and_period`: Updates a volume counter at offset 29 of the structure in a0 by subtracting the value at offset 27 when bit 5 of d7 is clear, clamping to zero and setting bit 5 on underflow, then toggles bit 2 of d7.
- `compute_audio_volume_and_period`: Updates a counter at offset 29 of the structure in a0 by adding a value from offset 27, clamping it against d4 and toggling bit d2 of d7 when the limit is reached.
- `disable_audio_playback_2`: Clears the audio playing flag and zeroes four audio channel period registers.
- `configure_audio_and_data_tables`: Sets a bit in a hardware register, updates several pointers in a structure, performs three loops to copy and manipulate data into tables, and configures audio hardware registers before returning.
- `frag_lea_tst_bne_rts_2`: Short code fragment that loads the address of a location in the code into a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `configure_audio_hardware_3`: Calls four routines to initialize data, writes to the custom chip registers, and then enters four separate loops that decrement values in a structure and write the results to specific hardware register offsets.
- `parse_next_audio_command`: Reads a command byte from the data stream pointed to by the structure in a0, branching on whether it equals 73 or 48.
- `initialize_structure_from_data_2`: Initializes fields in the structure pointed to by a0 from source data, conditionally enables DMA by writing a word to the DMACON register at a fixed address, and copies multiple bytes from two lookup tables indexed by computed offsets into the structure.
- `frag_moveq_tst_beq_subq_bra_2`: Short code fragment that loads 0 into d7, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `process_sprite_command_stream`: Reads command bytes from a data stream pointed to by offset 18 of the structure in a0, advanced by the offset at offset 50.
- `load_sprite_table_entry`: When the command byte in d0 equals decimal 228, reads a second byte from the stream at offset 1 of a1, shifts it left by 4 to index into a lookup table via a4, then copies 4 bytes from that table entry into the sprite data pointer stored at offset 60 of the structure in a0 and also stores the same value at offset 68 of the structure.
- `process_sspm_sprite_command`: Handles command byte 233 by writing DMA control from offset 32 of the structure in a0 to DMACON, then looks up two sub-tables via a pointer table indexed by bytes 1 and 2 of the stream at a1.
- `load_pattern_table_pointer`: Compares d0 with 234 and if not equal branches away.
- `frag_cmpi_bne_move_addq_bra_2`: Short code fragment that compares d0 with 234, then branches if the last result was not zero, then copies the memory at an offset from a1 to the memory at an offset from a0 (2 times in a row), then adds 3 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_move_addq_bra_3`: Short code fragment that compares d0 with 232, then branches if the last result was not zero, then copies the memory at an offset from a1 to the memory at an offset from a0, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `process_sprite_command_and_render`: Reads a command byte from the stream in a1; if it equals 227, advances the sprite data pointer at offset 50 by 3 and stores two bytes into offsets 27 and 28 of the structure in a0.
- `parse_sprite_command_stream`: If the active flag at offset 15 of the structure in a0 is zero, decrements a countdown at offset 23 and reloads it from offset 24 when it reaches zero, then reads bytes from a command buffer pointed to by offset 10 plus an index at offset 16.
- `frag_cmpi_bne_addq_move_bra`: Short code fragment that compares d0 with 232, then branches if the last result was not zero, then adds 2 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_move_andi_subq_bra`: Short code fragment that compares d0 with 224, then branches if the last result was not zero, then copies the memory at an offset from a1 to d0, then masks d0 with 63, then subtracts 5 from d0, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `decrement_scroll_timer_and_clamp`: Tests the complement of the byte at offset 38 of the structure in a0, branching if zero.
- `update_scroll_position_with_clamping_2`: Updates a scroll position value by reading direction flags and speed parameters from a structure in a0, applying conditional adjustments based on boundary checks and looping through a calculation block.
- `update_scroll_position_with_clamping`: Updates a scroll position value by reading direction flags and speed parameters from a structure in a0, applying conditional adjustments based on boundary checks at offsets 27 through 29, then clamps the resulting vertical scroll coordinate between 113 and 3424 before returning it combined with a byte from offset 45 of the structure.
- `calculate_scroll_offset_value`: Performs arithmetic on a scroll position value in d0 using values from the structure in a0, conditionally modifies a direction byte at offset 46 by toggling bit 0, decrements countdown timers at offsets 5 and 39, adjusts a word counter at offset 56, then clamps the result between 113 and 3424 before returning it packed with a byte from offset 45 in the high word of d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_moveq_jsr_rts_3`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then loads 255 into d0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_moveq_jsr_rts_4`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then loads 0 into d0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `frag_lea_move_jsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then calls another routine, then returns.
- `frag_lea_move_jsr_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then calls another routine, then returns.
- `frag_lea_jsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
