# Game 1429 (playhouse strip poker (19xx)(r. brongers)[cr random access][a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01429). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903248 top-level bytes in 37 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 17 of 17 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 106 of 106 named (0 author symbols), 106 of 106 described (49 by rule, 33 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 635 of 635 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 12800 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2197 of 2197 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 761448 |
| code | 5278 |
| data | 124355 |
| padding | 11143 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf:strippoker | 2 | 87 | 3 |
| 12 | 1 | 2 | 1 |
| 15 | 1 | 2 | 1 |
| 8 | 1 | 2 | 1 |
| Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf:RANDOM_ACCESS | 2 | 139 | 6 |
| diskfont.library | 13 | 830 | 53 |
| Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 253 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 6 |
| logged disk load from Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf | 1 | 82 | 1 |
| logged disk load from Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf | 1 | 36 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf:strippoker#unpacked | 1 | 701 | 2 |

## Cases handled

- reference run failed (Karl 4 Nov 2026): run play-rs-m1500 slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 64714 of its 66024 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-m3000 slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 64714 of its 66024 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-menu slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 64714 of its 66024 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-mixed slid through memory (an address: 4 64 KB pages each with >= 29491 distinct PCs executed, 64714 of its 66024 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- runtime segment an address: 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 75 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- playhouse strip poker (19xx)(r. brongers)[cr random access][a]/Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf: 68 executed PCs whose RAM was overwritten before any snapshot match its bytes 484448-484912: recovered as a unit run at an address
- playhouse strip poker (19xx)(r. brongers)[cr random access][a]/Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf: 27 executed PCs whose RAM was overwritten before any snapshot match its bytes 484880-485120: recovered as a unit run at an address
- RAM snapshot an address: 23 executed PCs whose RAM was overwritten before any snapshot match its bytes 10800-10976: recovered as a unit run at an address
- 6 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 2 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- playhouse strip poker (19xx)(r. brongers)[cr random access][a]/Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf:strippoker: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 7632 -> 12800 bytes), 7 of 7 windows confirmed in reference RAM, loaded at an address: recovered as u16
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- playhouse strip poker (19xx)(r. brongers)[cr random access][a]/Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf: 2 logged loads cover 0 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- `init_and_obfuscate_block` (runtime segment an address): Calls a library routine to fetch a pointer and returns immediately if it is zero, otherwise calls two more library routines, clears the pointer, and sets a byte in a hardware register. Kind: obfuscated loader/integrity check. Pass path: The routine appears to be a self-modifying or multi-stage loader where the 'init_and_obfuscate' routine prepares a memory block (likely containing decrypted code or a jump table) and then executes it. The presence of the `CIAB_PRB` hardware.
- `wait_then_check_value` (strippoker#unpacked): Waits for a delay counter to reach zero by repeatedly subtracting one, then returns. Kind: disk hardware/timing check. Pass path: the instruction following the call (the routine returns to the main loader flow).

## Functions


### Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf:strippoker

- `unpack_bitstream_to_memory`: Reads a compressed bitstream using a bit reader to reconstruct data into a destination buffer, employing a combination of literal bit extraction and a dictionary-based decompression method where previously decoded bytes are referenced.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### 12

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.

### 15

- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.

### 8

- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.

### Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf:RANDOM_ACCESS

- `copy_and_enable_dma`: Copies a block of data from one location to another using a loop, calls a routine at the destination address, and sets bit 15 of a hardware register.
- `unpack_bitstream_to_memory_2`: Clears a block of memory, calls several library routines to allocate and manage memory, copies two blocks of data using loops, and performs a loop that increments a global variable until it reaches a specific threshold.
- `iterate_and_refresh_graphics`: Decrements a byte in a global variable and calls a routine with specific parameters; if the byte reaches zero, it resets the byte to five, calls two other routines, and increments a pointer in a global variable until it reaches a specific limit, at which point it resets the pointer to a new value and returns.
- `frag_move_subi_cmpi_bne_rts`: Short code fragment that copies 4688 to d6, then subtracts 1 from d6, then compares d6 with 0, then branches if the last result was not zero, then returns.
- `configure_audio_channels_2`: Sets the channel, length, volume, and period for all four hardware audio channels using a common data source, then enables DMA channels 0 through 3.
- `frag_move_rts`: Short code fragment that copies 15 to the memory at an offset from a6, then returns.

### diskfont.library

- `jump_to_offset`: As library code, it branches to an offset of 80 from the current instruction.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `manage_library_resources`: As library code, it attempts to open two different libraries, and if both are successful, it initializes a linked list structure by writing a pointer to itself and setting an offset to zero before returning.
- `manage_library_list_2`: This library routine iterates through a linked list, unlinking nodes that meet certain criteria and calling a library routine, then potentially unlinks additional nodes and decrements a counter in a structure.
- `manage_library_list`: As library code, it checks two values in a structure; if they meet specific criteria, it calls two library routines and performs a linked list insertion, otherwise it sets bit 7 of a byte at offset 14 of the structure in a6.
- `set_bit_and_clear_d0`: As library code, it sets bit 7 of a byte at an offset of 14 from a6 and clears register d0.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `check_bits_and_jump`: As library code, it decrements a word at an offset of 38 in a6, checks if it is zero, checks bit 7 of a byte at an offset of 14, and otherwise jumps to an offset of negative 18 from a6.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `compute_font_offset`: Calculates a signed offset value based on the difference between two 16-bit values and a bitwise comparison of two byte arrays.
- `process_font_character_table`: Iterates through a table of font character structures to find the entry with the highest metric value.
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
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `copy_null_terminated_string`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `increment_string_pointer`: This library routine checks if the byte at the address in a0 is zero; if it is not, it increments a0 and branches to another location.
- `copy_string_stub`: This library routine acts as a wrapper that calls another routine to copy a null-terminated string from a source to a destination pointer.
- `calculate_string_length`: Iterates through a null-terminated string to count the number of characters before the terminator.
- `compare_byte_sequences`: This library routine compares a byte from a pointer in a0 with a byte from a pointer in a1, and if they match, it enters a loop that continues to compare bytes from both pointers until a mismatch or a null terminator is found.
- `compare_byte_and_branch`: Loads a byte from a pointer in a0 into d0, decrements a1, sets a0 to the new value of a1, and compares the byte at the new a0 with d0.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `compare_byte_at_pointer`: This library routine loads a pointer from the stack into a0, retrieves a byte from the stack into d0, and compares it to a byte at the address in a0.
- `increment_and_branch`: This library routine increments the value in a0 and then branches to another location.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `find_char_backward`: This library routine calculates the length of a string and then scans it backwards from the end to locate the first occurrence of a specified character, returning a pointer to the character or null if not found.
- `validate_font_handle`: This library routine attempts two specific operations by calling another routine with different constant arguments.
- `parse_font_resource_data_2`: Iterates through a linked list of font resource structures, calculating string lengths to determine buffer offsets and copying string data into a destination buffer.
- `update_font_buffer_pointer`: Decrements a pointer stored at a negative offset from a6 by a value in d4, then calculates a new offset and copies a sequence of bytes from a source pointer in a1 to the updated destination buffer.
- `copy_font_data_to_buffer`: Copies a sequence of bytes from a source pointer in a1 to a destination buffer pointed to by a value at a negative offset from a6, incrementing a counter in d3 for each byte.
- `parse_font_resource_data`: Checks a bit in a register and, if set, opens a file, allocates memory, and iterates through a data structure to extract font information.
- `decrement_buffer_pointer_and_count`: Decrements a pointer stored at offset negative 4 of a structure in a6 by a 16-bit value from d4, updates that pointer in the structure, and decrements a counter in d2 by the same value before branching to a byte copying routine if the counter remains non-negative.
- `copy_font_data_bytes`: Copies a sequence of bytes from a source buffer into a destination buffer pointed to by a value in a structure, incrementing a counter for each byte copied until the counter matches a specified limit.
- `read_and_populate_font_data`: Calls a routine to read data from a source, and if a specific byte count is returned, populates a structure with a type, a pointer, a word, and two bytes from the stack frame.
- `process_library_status`: This library routine calls three other routines, then checks if a value in d2 is negative; if so, it returns the negation of that value, otherwise it returns zero.
- `return_zero_constant`: The library routine immediately returns a zero value without performing any other operations or accessing memory.
- `call_unknown_handler`: The routine invokes another unnamed function and returns.
- `call_external_handler`: The routine calls another unnamed routine and returns.

### Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_mouse_data`: Calls a library routine to forbid interrupts, reads the value from the mouse port into a register, and then enters a loop that waits for bit 6 of a CIAA register to be cleared.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_and_wait_cia`: Calls a library routine, stores two fixed values into global variables, and calls the library routine again.
- `initialize_data_tables`: Writes several values to global variables, calls another routine twice with different parameters, stores a pointer into a table at an offset of 50, and then writes the value 6 into five different global variables before entering a loop that checks a global variable against a constant.
- `frag_move_jsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies 7 to d0, then copies d0 to a fixed memory address (5 times in a row), then calls another routine, then copies 0 to a fixed memory address, then returns.
- `frag_move_subq_bne_rts`: Short code fragment that copies an address to d6, then subtracts 1 from d6, then branches if the last result was not zero, then returns.
- `frag_move_cmpi_bmi_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then compares a fixed memory address with 100, then branches if the last result was negative, then returns.
- `check_range_and_set_word`: Compares a word in a global variable at offset 30132 to 82; if the value is positive, it compares it to 75, and if that value is negative, it branches to another routine, otherwise it writes 65535 to a global variable at offset 32eb2.
- `frag_cmpi_bpl_move_rts`: Short code fragment that compares a fixed memory address with 58, then branches if the last result was not negative, then copies 65535 to a fixed memory address, then returns.
- `frag_cmpi_bmi_move_rts`: Short code fragment that compares a fixed memory address with 214, then branches if the last result was negative, then copies 65535 to a fixed memory address, then returns.
- `frag_cmpi_bpl_move_rts_2`: Short code fragment that compares a fixed memory address with 142, then branches if the last result was not negative, then copies 65535 to a fixed memory address, then returns.
- `frag_cmpi_bmi_move_rts_2`: Short code fragment that compares a fixed memory address with 142, then branches if the last result was negative, then copies 65535 to a fixed memory address, then returns.
- `frag_cmpi_bpl_move_rts_3`: Short code fragment that compares a fixed memory address with 72, then branches if the last result was not negative, then copies 65535 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `process_mouse_and_jump`: Saves eight data and six address registers, then calls a routine.
- `read_and_clamp_mouse`: Reads the two bytes of the mouse port data register and adjusts each against its previous value, clamping the results to fixed minimums and maximums before halving them twice.
- `adjust_global_values`: Adds a value to a global variable at offset 30126, then updates a second global variable at offset 30124 by subtracting its current value from the high byte of d2, and finally writes a calculated value back to the second global variable.
- `pack_flags_from_globals_2`: Adjusts a value at a global variable based on its sign, adds it to another global variable, clamps both variables within specific ranges, calculates half of each value, and calls another routine before returning.
- `pack_flags_from_globals`: Reads two adjacent words from a global variable, derives a bit-packed flag value from them, and stores both the derived value and a modified copy of the source word into two consecutive words of a structure at a fixed address, then returns.
- `initialize_obfuscated_blocks`: Sets up several pointers and addresses in global variables and calls a library routine or another routine multiple times to process them.
- `init_and_obfuscate_block`: Calls a library routine to fetch a pointer and returns immediately if it is zero, otherwise calls two more library routines, clears the pointer, and sets a byte in a hardware register.
- `obfuscate_memory_block`: Loops over four consecutive 32-bit words, applying an xor, a bitwise complement, and another xor to each one while decrementing a counter, then returns when the counter reaches zero.
- `open_libraries_and_resources`: Opens two libraries, stores their bases, then opens a third library and a custom resource, and returns without doing anything when a flag is set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_7`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### logged disk load from Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf

- `initialize_graphics_library_and_copy_data`: Allocates a block of memory, opens a library, and performs two large memory copies from static tables to new memory locations.

### logged disk load from Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf

- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `iterate_and_call_library_functions`: Decrements a byte in a global variable and, if it reaches zero, sets it to five and calls two library functions before entering a loop.
- `frag_move_subi_cmpi_bne_rts_2`: Short code fragment that copies 4688 to d6, then subtracts 1 from d6, then compares d6 with 0, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_audio_channels_2_2`: Sets the channel, length, volume, and period for all four hardware audio channels using a common data source, then enables DMA channels 0 through 3.
- `frag_move_rts_4`: Short code fragment that copies 15 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_jmp`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addq_move_movem_rts`: Short code fragment that adds 4 to a7, then copies an address to a fixed memory address, then copies several registers to or from memory, then returns.

### Playhouse Strip Poker (19xx)(R. Brongers)[cr Random Access][a].adf:strippoker#unpacked

- `read_mouse_and_init`: Reads the mouse data register, splits its low and high bytes into two global variables, stores a fixed value into several other global variables, and calls three other routines before returning.
- `wait_then_check_value`: Waits for a delay counter to reach zero by repeatedly subtracting one, then returns.
