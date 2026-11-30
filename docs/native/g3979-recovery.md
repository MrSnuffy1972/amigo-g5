# Game 3979 (hyperforce (1989)(prism leisure)[cr vf]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03979). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 156 of 156 named (144 author symbols), 156 of 156 described (45 by rule, 104 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 143 of 143 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 351266 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4625 of 4625 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 185431 |
| code | 19428 |
| data | 594506 |
| padding | 3451 |
| unused | 98304 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Hyperforce (1989)(Prism Leisure)[cr VF].adf:hf.go | 1 | 119 | 2 |
| echo | 2 | 117 | 2 |
| Hyperforce (1989)(Prism Leisure)[cr VF].adf:ad.go | 13 | 4153 | 146 |
| Hyperforce (1989)(Prism Leisure)[cr VF].adf:echo | 2 | 117 | 2 |
| Hyperforce (1989)(Prism Leisure)[cr VF].adf:vf.obj | 2 | 83 | 3 |
| Hyperforce (1989)(Prism Leisure)[cr VF].adf:bootblock | 1 | 10 | 1 |
| Hyperforce (1989)(Prism Leisure)[cr VF].adf:HYP.IMG (raw code file, load address unknown) | 1 | 36 | 0 |

## Cases handled

- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 000A) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- hyperforce (1989)(prism leisure)[cr vf]/Hyperforce (1989)(Prism Leisure)[cr VF].adf:vf.obj: ByteKiller 1.3 (xfd) stream found by ancient scan (7068 -> 13177 bytes) but only 0 of 5 sampled windows are in reference RAM: not used
- hyperforce (1989)(prism leisure)[cr vf]/Hyperforce (1989)(Prism Leisure)[cr VF].adf:HYP.IMG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 351266 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `CHECKSCORE` (ad.go): Compares current score against high scores, moves entries when necessary, displays the high score table, reads joystick input for name entry, and updates the display during player name input. Kind: checksum trap. Pass path: branch where u2__COMPARE() returns non-zero (i.e., score matches expected value), leading to DISP_HIGHTABLE() and printing of FMESS.

## Functions


### Hyperforce (1989)(Prism Leisure)[cr VF].adf:hf.go

- `initialize_game`: Initializes system resources by clearing memory, setting up hardware registers, and loading data structures.
- `frag_lea_move_subi_bne_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 89088 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.

### echo

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Hyperforce (1989)(Prism Leisure)[cr VF].adf:ad.go

- `frag_move_bra_2`: Short code fragment that copies a7 to a fixed memory address, then jumps to another point in the code.
- `SETUP_AMIGA`: Initializes Amiga graphics subsystem by opening DOS and graphics libraries, allocating memory for screen buffers, setting up bitmaps and raster ports, and configuring viewports.
- `DISPSCREEN`: Waits for the vertical blank period by checking the beam position and updating the copper list address based on the current screen buffer.
- `PRTPANEL`: Processes two screen buffers by calling pipe and panel rendering routines, then sets specific memory locations to maximum values using a loop with a counter.
- `SETAPLANE`: Short code fragment that copies 199 to d0, then copies an address to the memory at a0, then copies an address to the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then adds 40 to a0, then loops back while counting down d0, then returns.
- `PRTAPANEL`: Copies pixel data from a source table to a destination buffer using indexed addressing with incrementing offsets.
- `PRTAPIPE`: Copies 191 words from a global table to a destination buffer with specific offsets and increments, then advances the destination pointer by 20 bytes per iteration.
- `CHECKALIENSSCATT`: Examines multiple spread tables for specific flags and calls a scatter checking routine when those flags are set, processing all nine spread tables in sequence.
- `CHECKASCATTER`: Calculates an index from alien data and checks against multiple alien tables using a helper routine, returning coordinate values from the last check.
- `CHECK`: Performs collision detection between two game objects by comparing coordinate ranges and updating a hit flag when overlap occurs.
- `SCANSPREAD`: Checks multiple spread flag tables for active bits and clears the main spread flag when all tables are inactive.
- `PRINTHELP`: Displays help text on the screen by setting cursor positions and printing strings, then waits for a specific joystick input before returning.
- `CHECKHEROALIENS`: Performs collision detection between hero and alien objects by calling a checking routine for each alien table, and updates game state when a hit occurs.
- `ALIENCHECK`: Performs collision detection between an alien object and a hero, updating the alien's state and triggering visual effects when a hit occurs.
- `CHECKHEROBOMBS`: Checks for collisions between hero and bomb objects using a checking routine, and updates game state when a collision is detected.
- `BOMBCHECK`: Performs collision detection between a bomb object and a hero, updating the hero's state and triggering visual effects when a hit occurs.
- `LAZERINIT`: Checks if the player's ship has crashed, if the fire button is pressed, and if the direction is set to fire.
- `ERASELAZER`: Clears a laser effect by copying data from a storage table to a display buffer and sets a flag to zero.
- `SPREADINIT`: Sets up a spread pattern by checking conditions, initializing flags and counters, then calling a preparation routine multiple times with different table addresses and parameters.
- `POSSPREAD`: Initializes a spread entry by setting specific values in a data structure and attempts to place it into a list with a loop that searches for an empty slot.
- `MOVESPREAD`: Updates spread pattern flags and modifies specific bits in a list of print entries based on conditions.
- `DISP_HIGHTABLE`: Opens a high score file, reads its contents into a screen buffer, displays the data on screen, and then closes the file handle.
- `DISPHIGH`: Short code fragment that saves registers on the stack, then copies 0 to a fixed memory address, then copies 9 to a fixed memory address, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `PRTSTRING2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then tests d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `CHECKSCORE`: Compares current score against high scores, moves entries when necessary, displays the high score table, reads joystick input for name entry, and updates the display during player name input.
- `MOVEENTRIES`: Shifts data entries backward in memory by copying bytes from one location to another with a decrementing loop.
- `COMPARE`: Compares two score values digit by digit and returns a flag indicating if the first is higher than the second.
- `PRINTCHAR`: Displays a character on screen by mapping it to a graphical pattern and writing pixel data to video memory.
- `INCSCORE`: Increments a score value stored in memory, handling carry operations when digits reach nine.
- `PRTSCORE`: Short code fragment that copies a fixed memory address to the stack, then copies a fixed memory address to a fixed memory address, then calls another routine, then copies a fixed memory address to a fixed memory address, then calls another routine, then copies the top of the stack to a fixed memory address, then returns.
- `PRTASCORE`: Sets cursor position and prints each digit of a score value by converting binary digits to ASCII characters and calling a character printing routine.
- `PRTLIVES`: Switches between two screen buffers to print lives information twice, then restores the original screen buffer and continues execution.
- `PRTALIVES`: Prints a fixed number of life indicator characters, then conditionally prints additional life indicators based on the current lives count.
- `DISPLAYTITLE`: Clears all pens, opens and reads a title screen file into a buffer, displays the loaded data, and sets up title screen copper lists.
- `SETUP_TITLECOPPE`: Configures copper list pointers for the title screen by setting up low and high word values for multiple display planes.
- `SETUP_SCREENCOPP`: Sets up copper list pointers for two screen planes by calculating and storing low and high word values for multiple display planes.
- `SETUP_HIGHCOPPER`: Initializes high copper registers with screen address values and sets up pointer table entries for copper list management.
- `BLANKALLPENS`: Writes low and high word values of multiple memory addresses to corresponding pen location registers, then sets up copper list pointers and status bytes.
- `STATIC_TO_SCREEN`: Reads data from a file handle into multiple memory locations with specific offsets, performing multiple read operations sequentially.
- `PRTFUEL`: Initializes fuel display parameters and calls a fuel rendering routine twice to draw fuel indicators at specific screen locations.
- `PRTAFUEL`: Copies pixel data from a fuel frame buffer to another location using a loop with specific memory offsets and increment values.
- `DECFUEL`: Decrements a fuel counter when a delay timer reaches zero, and updates related display variables.
- `CHECKENDSHIP`: Decrements a global lives counter and triggers game over logic if lives reach zero, otherwise updates ship crash state and clears fire release flag.
- `CHECKACTIONS`: Decrements and checks multiple countdown timers, calling other routines when timers reach zero, and updates bonus amount.
- `CA1`: Decrements a speed up counter and when it reaches zero, processes a list of entries by setting specific bits in their data structures, then handles additional game state updates.
- `SETBACKINKS`: Writes specific color values to multiple background ink registers in the graphics hardware.
- `SETSPEEDINKS`: Writes specific color values to multiple speed ink registers in the graphics hardware.
- `CHECKSHIPOVER`: Reads a byte from a calculated map address and performs different actions based on its value, including updating game state variables and triggering visual effects.
- `CONSPEEDMAP`: Initializes a speed map array to zero, generates random values to populate the map with specific entries, fills some data structures with predefined values, and sets up game speed zone parameters.
- `RNDSPEEDMAP`: Scans through a speed map table, filling empty entries with a random value after counting five consecutive zeros.
- `PRTACTION`: Short code fragment that copies a fixed memory address to a1, then adds 3552 to a1, then copies a0 to a fixed memory address, then jumps to another point in the code.
- `PRTACTION2`: Copies pixel data from an action frame buffer to a screen location using a loop with specific memory offsets and increment values, clearing the source after copying.
- `CLRMESSAGE`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `HEROINIT`: Clears memory areas, reads map data to determine hero position, calculates coordinates and attributes based on map values, sets up hero table entries with calculated values, and calls a sprite entry routine.
- `NEWWAVE`: Manages wave progression by checking delay counters and calling initialization routines for alien tables when conditions are met.
- `NW5`: Short code fragment that calls another routine (4 times in a row), then returns.
- `NEWFRAME`: Updates frame numbers based on wave progression and sets specific values in a data structure depending on the current frame number.
- `BOMBINIT`: Finds an available bomb entry in a table and copies properties from another object to initialize it.
- `CHECKBOMBPOS`: Checks bomb table entries for specific bit conditions and modifies corresponding bits in bomb and alien data structures.
- `STARTPATH`: Updates path pointers and initializes alien movement data by copying values from a path table to multiple alien data structures.
- `MOVEALIENS`: Processes a list of aliens, updating their positions and states based on specific conditions.
- `ENDALIEN`: Clears an alien hit indicator, updates alien object properties, increments score, and triggers sound effect.
- `CHECKENDALIENS`: Checks if any aliens have reached a specific state and calls another routine to handle the end condition.
- `CEAL2`: Short code fragment that tests bit 5 of the memory at an offset from a0, then branches if the last result was zero, then sets bit 6 of the memory at an offset from a0, then returns.
- `SCANPRINTLIST`: Scans through a print list to find a matching entry based on byte comparison and returns a flag.
- `SPLOUT`: Small routine of 2 instructions that clears d0, then returns.
- `INITPOSITION`: Loads four bytes from a table using a calculated index based on the second byte of input data, then stores them at specific offsets relative to the input pointer.
- `SCROLL`: Performs screen scrolling by calling graphics library functions and updates a global variable after the operation.
- `ASCROLL1`: Updates background scroll position and handles screen transition logic based on game state, then calls additional routines to render the updated display.
- `ASCROLL2`: Updates scroll-related counters and pointers based on game state, then calls another routine to handle scrolling logic.
- `ASCROLL`: Handles asynchronous screen scrolling with different parameters than regular scrolling and updates a global variable.
- `CLRSCRNS`: Library stub: loads its arguments and the graphics library base, calls BltClear and returns its result to the caller.
- `SETUPSCRNS`: Initializes screen rendering by setting up raster ports, configuring scroll parameters, calling a setup routine for each screen, and updating various game state variables related to screen counters and map pointers.
- `SETUP`: Short code fragment that copies a fixed memory address to a0, then loads 8 into d0, then calls another routine, then subtracts 960 from a1, then loops back while counting down d0, then returns.
- `PRTELROW`: Copies pixel data from a source buffer to a target screen location using bit manipulation and table lookups.
- `TESTHEX`: Short code fragment that copies 32 to a fixed memory address, then copies 0 to a fixed memory address, then copies d7 to d6, then swaps the halves of d6, then calls another routine, then copies d7 to d6, then calls another routine, then returns.
- `PRINTWORD`: Short code fragment that copies d6 to d5, then shifts d5 right by 8, then calls another routine, then copies d6 to d5, then calls another routine, then returns.
- `PRINTBYTE`: Converts a byte value into two hexadecimal characters and prints each character using a character lookup table.
- `INITPROG`: Initializes game state variables, copies map data from one location to another, and sets up initial game values including mouse position.
- `ONCEONLYINIT`: Short code fragment that copies 165 to d6, then calls another routine, then copies 166 to d6, then calls another routine, then copies 167 to d6, then calls another routine, then copies 168 to d6, then calls another routine, then copies 169 to d6.
- `RNDLAND`: Modifies map data by finding empty spaces and placing a specific value in predetermined locations.
- `READ_JOYSTICK`: Reads joystick and mouse input from hardware registers, processes the input to determine direction and fire status, and updates global variables accordingly.
- `DUMMY`: Empty routine: returns to the caller immediately without doing anything.
- `ERASPR`: Clears sprite graphics from the screen buffer based on sprite properties and screen write mode, using calculated memory addresses for source and destination.
- `PUTSPRITE`: Processes sprite animation state and renders the sprite to the screen buffer using calculated address offsets.
- `CALCADD`: Short code fragment that adds 1 to d0, then multiplies d1 by 40 (unsigned), then shifts d0 left by 1, then adds d0 to d1, then adds a fixed memory address to d1, then subtracts 960 from d1, then copies d1 to a1, then returns.
- `ADDSPRENTRY`: Searches through a list of sprite entries to find an empty slot, then stores a pointer to the sprite data in that slot and initializes various flags and values in the sprite structure.
- `DELSPRENTRY`: Finds a specific sprite entry in a list by comparing pointers and clears the corresponding slot in the list, while also clearing several flags in the sprite's data structure.
- `ERAALLSPR`: Iterates through a sprite storage array, processes each active sprite entry by checking bit flags, increments a counter for valid entries, calls erase and delete routines based on flag states, and updates the array index during iteration.
- `PRINTALLSPR`: Iterates through a sprite list and calls another routine to display each non-hidden sprite, decrementing a counter until it reaches zero.
- `CLRPRTLIST`: Short code fragment that loads 44 into d0, then loads the address of a fixed memory address into a0, then tests the memory at a0, then branches if the last result was zero, then copies the memory at a0 to a1, then clears bit 7 of the memory at a1, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `READ_SAMPLES`: Allocates memory for audio samples, opens a file, reads the sample data into allocated memory, and then closes the file handle.
- `FINDLENGTH`: Opens a file using a system call, seeks to determine its size, and then closes the file handle before returning the calculated length.
- `MUSIC_INITIALISE`: Short code fragment that copies a fixed memory address to a0, then calls another routine, then jumps to another point in the code.
- `PREPARE`: Parses through audio sample data to extract header information, calculates half the sample size, stores the adjusted size and pointer in a table, then advances the data pointer for subsequent processing.
- `DRIVER`: Short code fragment that copies 50426 to the stack, then copies several registers to or from memory, then copies a fixed memory address to d0, then branches if the last result was not zero, then copies d0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `NOTSTOP`: Processes input from a global variable, updates pointers to sound data tables, clears specific bits in a voice offset structure, and calls setup routines before setting flags in global variables.
- `SETSUB`: Uses an index to retrieve a pointer from a table, accesses data at an offset determined by a counter value, updates the counter, and based on the retrieved byte value either continues or branches to different routines.
- `OKT`: Short code fragment that adds 64 to d0, then masks d0 with 255, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `OKY`: Short code fragment that shifts d0 left by 2, then loads the address of a fixed memory address into a1, then adds d0 to a1, then loads the address of a fixed memory address into a2, then adds d2 to a2, then copies the memory at a1 to the memory at a2, then copies the memory at a1 to a fixed memory address, then returns.
- `STARTPLAYER`: Sets up player voice parameters and initializes playback state.
- `SET_DMA`: Short code fragment that sets bit d1 of a fixed memory address, then jumps to another point in the code.
- `NO_DMA`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then tests the memory at an offset from a0, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `DECHROM`: Short code fragment that subtracts 1 from the memory at an offset from a0, then calls another routine, then jumps to another point in the code.
- `INCHROM`: Short code fragment that adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `NOTBEAT`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then clears the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `READBYTE`: Reads a byte from a sequence in memory, advances a counter, and processes control commands including tempo, pitch, and playback flags.
- `ISITOFF`: Short code fragment that compares d0 with 254, then branches if the last result was not zero, then clears a fixed memory address, then clears d0, then jumps to another point in the code.
- `GETTEMPO`: Reads a byte from a buffer, extracts its lower four bits, and stores the result into a global tempo variable.
- `GETENV`: Reads environment data from a buffer, processes note length and channel settings, and updates global variables accordingly.
- `NOTELEN`: Reads a byte from a buffer, processes it to determine note length and playback settings, then stores the result in a structure.
- `UCHROM`: Short code fragment that compares d0 with 126, then branches if the last result was not zero, then copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then jumps to another point in the code.
- `STRILL`: Short code fragment that compares d0 with 125, then branches if the last result was not zero, then copies 1 to d0, then copies d0 to the memory at an offset from a0, then copies the memory at a3 (advancing a3) to d0, then adds 1 to d4, then copies d0 to the memory at an offset from a0, then copies d0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `PERMTRILL`: Short code fragment that compares d0 with 124, then branches if the last result was not zero, then copies 2 to d0, then jumps to another point in the code.
- `GLISSD`: Checks if the byte in d0 equals 123, and if so, clears a global variable at offset 28 of a0 and sets another global variable at offset 24 of a0 to 1.
- `DELVIB`: Updates vibrato parameters for a sound channel, modifies pitch and envelope settings, and manages voice counter and DMA control registers.
- `EFFECTS`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `DOVIBRATO`: Updates vibration parameters using data from a table, modifies step size and vibration height values, then branches to another routine based on conditions.
- `NOMORE`: Decrements a speed counter and updates related values based on comparison with a global speed limit, then branches to another routine.
- `NODELAY`: Updates a vibration frequency value by adding another value to it, then decrements a step counter and branches to another routine if the counter is negative.
- `ENDSV`: Short code fragment that copies the memory at an offset from a0 to d4, then masks d4 with 255, then subtracts 1 from d4, then tests d4, then branches if the last result was negative, then copies a fixed memory address to d0, then subtracts a fixed memory address from d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `ENDAV`: Short code fragment that copies a fixed memory address to d0, then loads the address of a fixed memory address into a1, then adds d3 to a1, then copies d0 to the memory at a1, then restores saved registers from the stack, then jumps to another point in the code.
- `TRILLCHECK`: Reads a byte from a table using a value from the structure as index, and updates a counter in the structure based on the table lookup result.
- `NOTNED`: Increments a scroll offset value in a global variable by one, then updates a display buffer with a word value from another global table using calculated offsets.
- `GLISSCHECK`: Updates glissando parameters based on input data and calls a routine to set glissando values.
- `GLISS_DOWN`: Updates a frequency value in a table using values from registers and pointers, then checks conditions based on global variables to determine the next action.
- `NORMATT`: Processes voice attack parameters and updates sound synthesis variables based on bit shifts and comparisons.
- `CHECKREL`: Updates a byte value at offset 96 of the structure in a0 by subtracting another byte value at offset 92 from it, then stores the result back to the same location.
- `CUTVOICE`: Short code fragment that clears the memory at an offset from a0, then sets bit d1 of a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was negative, then jumps to another point in the code.
- `UPDATE`: Updates audio channel registers for sound playback by calculating and storing sample addresses and lengths from various tables, then decrements a speed counter and resets it when it reaches zero.
- `CLEARSND`: Short code fragment that loads 0 into d0, then copies an address to a5, then copies d0 to the memory at an offset from a5 (3 times in a row), then loads the address of a fixed memory address into a5, then copies d0 to the memory at an offset from a5 (3 times in a row), then returns.
- `XSETUP`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then returns.
- `TRILLSETUP`: Scans the eight bits of a global mask and copies the index of each set bit into a list in the record, ending the list with the value 255 and clearing a pending-flag field.
- `SETGLISSES`: Computes a glissando value by interpolating between table entries based on input parameters, then performs bit manipulation operations on the result while updating a counter variable.
- `FHSDF`: Calculates a slide distance value by reading from a lookup table based on two parameters, performs arithmetic operations on the result, and stores the final value in a global variable.
- `SETENVS`: Copies six parameter bytes for a channel from the table row chosen by the channel's index byte.
- `FETCHWAV`: Loads audio sample data from a patch table into various audio registers and memory locations, including setting up sample pointers and DMA control registers.
- `SOUNDNOTE`: Reads a word from a global table at an index derived from a record byte and stores it into a global slot, with two identical stores.
- `BLAST`: Sets up audio frequency and volume parameters for multiple channels by reading from predefined tables and registers, then configures DMA control to enable audio output.
- `SETINT`: Library stub: loads its arguments and the exec library base, calls AddIntServer and returns its result to the caller.
- `VBLINT`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `FXLOAD`: Opens a file using DOS library calls, reads sound data into memory, closes the file handle, and then processes the loaded sample data through another routine.
- `TRIGFX`: Short code fragment that copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies 8 to a fixed memory address, then returns.
- `STARTFX`: Initializes and triggers an audio effect by loading sample data from a table into audio registers, waits for specific intervals, and sets up DMA control for playback.
- `frag_bchg_ori`: Short code fragment that flips bit d1 of the memory at a0 (advancing a0), then merges 0 into d0, then merges 176 into d0, then merges 0 into d0, then merges 88 into d0, then merges 0 into d0 (3 times in a row), then merges 16 into d0, then merges 0 into d0.
- `SAMPLE_SAMPLE_WH`: Parses a sample header structure to extract format information and sample data pointers, then stores this information in a table for later audio processing.

### Hyperforce (1989)(Prism Leisure)[cr VF].adf:echo

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value, writes a header and fills a buffer with sequential words, then copies sixteen words between areas and installs a function pointer before returning.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Hyperforce (1989)(Prism Leisure)[cr VF].adf:vf.obj

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Hyperforce (1989)(Prism Leisure)[cr VF].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
