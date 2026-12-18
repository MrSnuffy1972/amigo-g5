# Game 1013 (seconds out (1988)(tynesoft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01013). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915392 top-level bytes in 33 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 284 of 284 named (0 author symbols), 284 of 284 described (30 by rule, 250 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2220 of 2220 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1913 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4413 of 4413 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 530018 |
| code | 21822 |
| data | 73898 |
| padding | 7542 |
| unused | 282112 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Seconds Out (1988)(TyneSoft).adf:.prg | 1 | 3028 | 184 |
| Seconds Out (1988)(TyneSoft).adf:bootblock | 1 | 127 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1483 | 97 |
| Seconds Out (1988)(TyneSoft).adf:.tos (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- seconds out (1988)(tynesoft)/Seconds Out (1988)(TyneSoft).adf:crowd: high-entropy data file (7.60 bits/byte), classified as packed data
- 25 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- seconds out (1988)(tynesoft)/Seconds Out (1988)(TyneSoft).adf:.tos: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 call target, 1 operand
- 1 never-loaded region(s), 1913 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Seconds Out (1988)(TyneSoft).adf:.prg

- `save_stack_and_call_routines`: Saves the current stack pointer into a global variable, then calls two other routines in sequence before returning.
- `copy_and_expand_data`: Copies 4000 words from a source to four different destination tables, then copies 8000 words from the first destination table to a new location pointed to by the stack.
- `process_linked_list`: Clears a global word, loads a pointer from a table using that word as an index, and if the pointer is not negative, loads four values from the structure at that pointer and calls another routine.
- `init_and_run_game_loop`: Splits the value an address into two bytes and stores them at offsets 1002 and 1003 of a global structure, then loads a series of data-table addresses and copies each into a destination table.
- `reset_state_and_run_game_loop`: Clears a set of global flag words and loads two blitter source pointers, then repeatedly runs the main game loop while decrementing two pending-pointer counters and inserting a short delay whenever a counter is still positive.
- `run_game_loop_dispatch`: Runs a repeating game loop that calls several update routines, checks global flags and a byte at offset 34 of the data segment, and dispatches based on a counter that wraps past one.
- `save_and_check_flags`: Pushes a register onto the stack, tests a byte and jumps to another routine when zero, otherwise clears a word, calls two routines, and when a counter is at least four and a flag is set calls two more routines before jumping to a shared label.
- `branch_to_self`: Performs a short branch to itself.
- `double_and_write_palette`: Reads a word from a data table at a0, doubles it, and writes the doubled word to both the COLOR00 palette register and a second table, repeating this for ten iterations.
- `clear_palette_colors`: Clears ten consecutive 32-bit color registers in the color palette and then returns.
- `update_status_bytes`: Shifts d1 right by eight bits, stores the original byte in d2, and performs several conditional checks and memory writes involving d1, d2, and various global variables.
- `compare_and_store_bytes`: Compares a word from a global variable with another global variable, and if the first is larger, shifts d1 right by eight bits and stores the resulting bytes into two different global variables.
- `test_byte_then_return`: Tests the byte at offset 45ac of the data segment and then returns without modifying any data.
- `load_pointer_and_call`: Builds an index from d0, loads a pointer from a table using it, adjusts the index, stores the loaded pointer into a global variable, then calls a routine before returning.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `store_zero_byte`: Contains a single byte of zeroed data that another routine references by address.
- `load_pointer_and_call_other`: Builds an index from d0, loads a pointer from a table using it, adjusts the index, stores the loaded pointer into a global variable, then calls a different routine before returning.
- `increment_counters_and_call`: Increments a global counter and sets a flag word to a maximum value.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `setup_blitter_parameters`: Loads a table address into a0, derives a pointer by adding an offset to a global value into a1, sets d0 to a constant, calls a routine, then returns.
- `setup_blitter_copy`: Loads a source pointer, adds offset 2400 to it, stores the constant 70 in a blitter control word at offset 4 of the structure in a6, then hands the pointers and mode to another routine.
- `copy_longword_blocks`: Copies 1000 long words from a source table into two separate destination tables until the first destination reaches the given address, then returns.
- `copy_word_blocks`: Copies 140 words from a source table into two destination tables, including copies at offsets 8000, 16000 and 24000, then returns.
- `store_value_and_dispatch`: Stores the value 169 at offset 6580 of a global structure and clears a counter, then loads a pointer from a table indexed by that counter and jumps to it, returning early when the pointer is the sentinel value.
- `update_counter_and_store`: Sets a global word to five, adds a masked copy of another global into it, and when the result is four or more stores the original value back while clearing a counter at offset 12 of the structure in a4, otherwise it returns.
- `dispatch_from_counter`: Sets a global word to two, increments a counter, derives a shifted index from it, and jumps to a dispatch table; if the entry matches a sentinel it returns, otherwise it sets several fields and jumps to the target.
- `wait_and_adjust_counter`: Waits until a global counter reaches zero, then calls a routine and adjusts a second global counter by a table value, clamping it and dispatching to a handler.
- `adjust_and_dispatch_counter`: Adjusts a global counter by a passed value, clamping it to a range and decrementing a slot counter, then calls a handler and dispatches to a routine from a table indexed by the counter.
- `dispatch_from_loaded_counter`: Reads two global words, adds one to another while clearing it, loads a counter, derives a shifted index, and jumps to a dispatch table that either returns or sets fields and jumps to the target.
- `init_table_state_a`: Copies a word from offset 56 of a table to a global variable, clears two other variables, stores the value 14 and the value 65535, then copies a word from offset 126 of the table.
- `init_table_state_b`: Copies a word from offset 46 of a table to a global variable, clears two other variables, stores the value 18 and the value 65535, then copies a word from offset 130 of the table.
- `init_table_state_c`: Copies a word from offset 56 of a table to a global variable, clears two other variables, stores the value 15 and the value 65535, then copies a word from offset 128 of the table.
- `init_counter_state`: Clears a global variable, stores the value 13 and the value 2 into two variables, then stores the value 105 into a fourth variable before returning.
- `store_state_constants`: Writes the decimal constants 1, 13, 2 and 105 into the 16-bit values at offsets 10, 8, 12 and 0 of the structure referenced by the zeroed data area, then returns.
- `set_state_value_one`: Loads the address of the zeroed data area into a register and stores the decimal constant 1 into its 16-bit value at offset 10, then returns.
- `set_state_value_two`: Loads the address of the zeroed data area into a register and stores the decimal constant 2 into its 16-bit value at offset 10, then returns.
- `set_state_value_three`: Loads the address of the zeroed data area into a register and stores the decimal constant 3 into its 16-bit value at offset 10, then returns.
- `reset_state_to_nine`: Clears the 16-bit values at offsets 10 and 12 of the zeroed data area, stores the decimal constant 9 into the value at offset 8, then returns.
- `reset_state_to_ten`: Clears the 16-bit value at offset 10 of the zeroed data area, stores the decimal constant 10 into the value at offset 8 and the constant 1 into the value at offset 12, then returns.
- `set_state_to_nine`: Stores the decimal constant 1 into the 16-bit value at offset 10 of the zeroed data area, the constant 9 into the value at offset 8, and clears the value at offset 12, then returns.
- `set_state_to_ten`: Stores the decimal constant 1 into the 16-bit value at offset 10 of the zeroed data area, the constant 10 into the value at offset 8, and the constant 1 into the value at offset 12, then returns.
- `index_table_by_counter`: Reads a counter from a global word, doubles it, and uses it as a shifted index into a table to load a word into another global word, then increments a second counter that wraps to zero when it passes one and advances the first counter, which wraps to zero when it reaches four.
- `update_counter_and_dispatch`: Increments a global counter, and when it reaches six stores a masked copy of another global into a flag word, sets a byte at offset 4 of a structure in a6, and jumps to a handler.
- `advance_subtask_counter_and_dispatch`: Tests a global flag and, when set, decrements a 16-bit counter that resets to four, then advances a wrapping counter that indexes a table and calls a routine.
- `adjust_and_set_flags`: Reads a global word, subtracts three when bit 3 is clear and the value exceeds three, adds three when bit 2 is clear and the value is below 221, then sets or clears two flag words at offsets 22 and 113 of the structure in a4 based on bit 1.
- `dispatch_with_counter_check`: Clears a register, sets a global word to four, adds a counter to another while clearing it, and jumps to a dispatch table that branches on a sentinel before setting fields and jumping to the target.
- `count_down_register`: Stores the byte 243 at offset 0 of a hardware register, then repeatedly decrements a counter while storing it there until it reaches 44, after which it stores the byte 255 there and writes the value an address into the register at offset 8.
- `count_up_register`: Stores the byte 44 at offset 0 of a hardware register, writes the value an address into the register at offset 8, then repeatedly increments a counter while storing it there until it reaches 244, after which it stores the byte 255 there and writes the value an address into the register at offset 8.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `update_palette_from_buffer_2`: Waits for a frame counter to reach zero, then copies sixteen 16-bit palette entries from a data area into the color register block, doubling.
- `copy_color_table`: Tests a flag word and returns without action when set, otherwise loops sixteen times copying a doubled word to the color register at offset 624 of the custom area and the original word to a table, then returns.
- `loop_pattern_copy_2`: Runs a loop five times, copying a byte from a table at offset d0 to a destination and calling another routine with the byte masked to 8 bits.
- `copy_pattern_bytes_2`: Copies bytes from a source table to two destination tables in a loop, using offsets to copy data at four different 8000-byte intervals.
- `copy_blitter_blocks`: Copies a block from address an address to address an address and then from address an address to address an address by calling the blitter helper twice with the same mode value.
- `adjust_table_byte`: Adds a byte from a register to a table entry, wraps the result below 10 when it reaches 14, decrements a counter, and repeats the process five times.
- `subtract_string_bytes`: Subtracts 101 from every byte of two null-terminated strings and skips over a run of forty-six zero words referenced by address.
- `loop_string_subtract_65`: Walks a null-terminated string through a pointer, and for each non-zero byte subtracts 65 from it before handing the result to another routine.
- `copy_triple_blocks`: Copies four words from a source block into four destination blocks at offsets 0, 32768, 65536 and 98304, advancing all pointers, and repeats the copy nine times.
- `copy_triple_blocks_loop`: Copies four words from a source block into two destination blocks at offsets 0, 8000, 16000 and 24000, advancing all three pointers, and repeats this eight times before decrementing an outer counter.
- `set_processor_status`: Sets bits 14 and 15 of the status register and returns.
- `copy_byte_from_offset`: Copies one byte from the location at offset 4696 in a2 to the byte at the global variable a fixed address, then returns.
- `process_data_segments_2`: Calculates and stores a pointer in a global variable, calculates and stores another pointer in a global variable, calls a routine, and then enters a nested loop that copies words between two tables at offsets of 8000, 16000, and 24000 while decrementing counters.
- `process_data_segments_3`: Runs a loop four times that calls another routine to process data from two tables, incrementing the table pointers by 7968 each iteration.
- `process_bit_shifts_2`: Runs a nested loop that performs bitwise shifts and logical operations on data from a source table and stores the results in a destination table.
- `lookup_and_jump`: Looks up a pointer in a table using a shifted index and checks whether it matches a sentinel value.
- `validate_and_dispatch_action`: Checks a flag word and a counter, and when the counter is out of range returns immediately.
- `update_state_and_call_subroutines`: Increments a global word, clears two global words, and performs arithmetic on a global word using values from a table in a0.
- `increment_and_dispatch`: Compares a global counter against a threshold and returns early if it is too large.
- `enable_audio_channel`: Stores the constant 608 in a hardware register, enables an audio channel, then sets a flag at offset 9494 of the structure in a6.
- `copy_indexed_word_block`: Looks up a pointer in a table indexed by a doubled register value, then copies pairs of words from the pointed-to block into a destination block eight times.
- `test_and_clear_word`: Tests a word at offset 10304 and jumps away when it is negative, otherwise clears that word and returns.
- `fill_pattern_blocks`: Clears or fills specific 16-bit word offsets in a table with either zero, a calculated value, or 65535, then calls another routine.
- `copy_memory_blocks_2`: Copies several longwords from the source at a0 to the destination at a1, swaps a1 and a2, and repeats this process in a loop controlled by d7 and d0 before returning.
- `fill_pattern_blocks_alt`: Clears or fills specific 16-bit word offsets in a table with either 65535, a calculated bit-shifted value, or zero, then calls another routine.
- `reset_global_parameters_2`: Clears several global words, sets a global word to 40, and copies a word from an offset of a table into a global variable.
- `manage_state_counter`: Tests a flag word and returns when set, otherwise adds a counter to another, stores a constant, clears several words, increments a counter, loads a word from a table indexed by a global value, and returns.
- `decrement_counters`: Decrements three counters, resetting the first two to 9 and 5 when they underflow, then clears a flag word and a byte before jumping to a shared exit.
- `loop_pattern_copy_short`: Runs a loop four times, copying a byte from a table at offset d0 to a destination and calling another routine with the byte masked to 8 bits.
- `execute_table_sequence`: Calls another routine, sets a global word to 1, clears two global words, uses a global word to index a table and stores a value in a global word, calls another routine, clears a global word, and enters a loop that increments a global word and calls another routine if it is less than 5, eventually performing a long decrement loop.
- `update_structured_tables`: Sets a base address in d7, then runs nested loops that call another routine to process data and eventually writes 65535 to several specific memory locations.
- `bitwise_and_tables`: Performs a bitwise AND operation between words at specific offsets in two tables and repeats this process sixteen times in a loop.
- `clear_global_variables`: Clears several 16-bit global variables and sets two specific global variables to 110 and 102 respectively.
- `clear_and_set_globals`: Clears the 16-bit word at offset 6462 of a global variable and sets the 16-bit word at offset 6464 to one, then returns.
- `loop_until_counter_reaches`: Clears a flag word and returns immediately if it is already clear.
- `copy_blocks_iteratively_2`: Copies eight 32-bit words and eight 16-bit words from the source table at offset an address to the destination table at offset an address, advancing both pointers by 10 each time, then returns.
- `load_address_into_a0`: Loads the address of a data area at offset an address into a0 and returns.
- `copy_table_data`: Copies several 32-bit words and 16-bit words from a source table to a destination table, repeating the process twenty-eight times in a loop.
- `update_counter_and_table`: Increments a global word, uses the result to fetch a word from a table via a scaled index in d0, and writes it to another global variable; if the counter reaches 4, it clears a global word and writes two other values before returning, otherwise it returns.
- `process_table_dispatch`: Decrements a 16-bit counter in a global variable and returns early unless it is zero and several other global flags are clear, then it compares a global value against a table of thresholds and, if it falls inside a range, toggles a flag byte and clears another variable, otherwise it selects a case from a dispatch table based on a counter and a state value.
- `clear_global_word`: Clears the 16-bit word at offset 12504 of a global variable, then returns.
- `dispatch_indexed_handler`: Reads a 16-bit index from a global variable and branches to one of several handlers based on its value, loading a mode constant and index into registers.
- `test_indexed_word`: Loads the address of a data table into a register, tests a word at an offset from that address using a register index, and branches away when the tested word is zero, otherwise storing two 16-bit constants into two registers.
- `compare_indexed_sum`: Adds a table word indexed by d0 to a global value and compares the two running sums against a second global value, returning early when the sums fall outside the range.
- `update_and_process_pointers`: Increments a counter, clears several fields, subtracts a table word, calls a routine, conditionally calls others, then reads a pointer list and advances an index when a sentinel is reached.
- `decrement_and_jump`: Tests a global counter and returns early if it is zero.
- `enable_audio_flag`: Enables an audio channel only when a flag word at offset 11736 is clear, then sets a flag at offset 11752 and returns.
- `store_immediates_pointers`: It stores a 32-bit immediate value into the stack pointer, then writes immediate values into the locations pointed to by a5, a0, a1, a7 and a4 while advancing or decrementing those pointers, and finally returns control.
- `dispatch_and_wrap_counter`: Tests a flag and returns early when set, otherwise loads two table words, calls a dispatch routine, increments a counter, and wraps it before configuring audio and returning.
- `clear_when_zero`: Tests a global word and returns without clearing it when nonzero, otherwise clears three global words and sets the tested word to 65535, then returns.
- `advance_and_check_state_flags`: Tests a global flag and, when set, advances a wrapping counter, clears several state words, and looks up a value in a table indexed by another counter, then returns.
- `process_flag_bit`: Stores the constant 5 into a global word and decrements a global counter when it exceeds 3.
- `increment_counters_and_set_flags`: Increments a global word at offset 6 and stores the maximum 16-bit value at offset 8, then calls another routine that also increments a global counter.
- `copy_structured_data_2`: Copies data from one memory area to another using nested loops, updating pointers in a5 and a6 by 36 decimal after each inner loop iteration.
- `loop_structured_copy`: Calls another routine, then enters a loop that calculates an offset, calls another routine, and increments d7 until it reaches 99.
- `update_loop_parameters`: Calls several routines to initialize registers, calculates an offset for a table in a6 using a loop based on d7 and d6, clears a global word, and then calls another routine before potentially performing more register operations and returning.
- `decrement_counter_loop`: It decrements a counter and branches back to the start of the routine while the counter is not zero, otherwise it returns.
- `load_area_call`: Loads the address of a data area into a6, calls a routine, then loads the address of a second data area into a6, then falls through into the next routine.
- `clear_memory_blocks`: Clears four blocks of memory by looping through a nested structure where each block is cleared using a 16-bit word increment.
- `call_with_registers`: Stores a constant into a hardware register at offset 740, calls a routine, stores another constant into the same register, calls the routine again, then returns.
- `dispatch_from_loaded_pointers`: Stores the value 2 at offset 184 of the structure in a6, checks a sentinel word at offset 446, then loads two pointers from a data area and calls them in sequence.
- `dispatch_from_loaded_pointers_b`: Stores the value 2 at offset 184 of the structure in a6, checks a sentinel word at offset 450, then loads two pointers from a data area and calls them in sequence.
- `build_code_and_copy_blocks`: Builds a character code from a table entry and stores it into three global bytes.
- `dispatch_from_loaded_pointers_c`: Calls another routine, stores the value 3 at offset 1000 and the value 5 at offset 184 of the structure in a6, checks a sentinel word at offset 454, then loads two pointers from a data area and calls them in sequence.
- `clear_multiple_tables`: Sets a global long value, then enters a nested loop that clears 8 words at a time across four different tables, repeating this process 21 times.
- `call_and_clear_globals`: Calls a routine, initializes a data register to zero, calls another routine, clears a global word, clears another global word, and falls through into the next routine.
- `dispatch_from_value`: Loads a value into a register, calls a routine, clears a word, tests a byte, and when nonzero calls another routine, otherwise returns.
- `process_audio_table_loop`: Loads a word from a table into d1, scales it, and uses it to index into a table at a0 to load a value into a global variable; if the value is not 65535, it loops, otherwise it clears a global word, sets d0 to 65535, calls another routine, and returns.
- `fetch_and_store_table_data`: Calculates an index by shifting and masking d0, fetches a long word from a table using that index, performs an XOR on d0, fetches another long word from the table, and stores the results in various global locations before checking a global word and potentially returning.
- `clear_memory_block`: Loads a pointer from a global variable and enters a loop that clears 8 consecutive long words, repeating this process 1000 times.
- `process_and_mask_words`: Processes two 32-bit words per iteration by combining and inverting them into masks, applies the masks to a destination table at offsets 0 and 8, decrements a counter, and when it reaches zero resets counters, advances pointers, and repeats until an outer counter is exhausted.
- `clear_and_jmp`: Clears a global word, then jumps to a routine that processes data using the incoming register and pointer values.
- `copy_scattered_bytes_2`: Copies five bytes from a source address calculated from a global variable and d0 to a destination address in a1, specifically targeting offsets of zero, 8000, 16000, and 24000 within a loop of six iterations.
- `setup_a6_a4_a5_pointers`: Loads the address at offset 6918a into a6 and copies it to a4, then loads the address at offset 3946 into a5, with no return and no call.
- `index_and_call_routine`: Reads a byte from a source table advancing the pointer, returns if it is 254, returns to a routine if it is 255, subtracts 65 from it, calls a routine, increments a register, and jumps back to reload and call the same routine again.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (bclr.b, addi.l) and then falls through into the code that follows, with no return of its own.
- `jump_via_a6`: Loads a6 from d6 and jumps to a routine, then advances a4 by 280 words, reloads a6, and jumps to the same routine again.
- `setup_a6_a4_a5_pointers_2`: Loads the address at offset 691a4 into a6 and copies it to a4, then loads the address at offset 39a2 into a5, with no return and no call.
- `decode_buffer_byte`: Reads a byte from a buffer and compares it against several marker values.
- `call_routine_loop`: Calls a routine, increments a register, and jumps back to a routine that reads bytes from a buffer, returning when it finds the byte 254 and repeating while it finds the byte 255.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs two instructions (bclr.b, addi.l) and then falls through into the code that follows, with no return of its own.
- `jump_via_a6_offset`: Loads a6 from d6 and jumps to a routine, then advances a4 by 320 words, reloads a6, and jumps to the same routine again.
- `compare_byte_sequences`: Compares up to six bytes from a table at a0 with bytes from a destination at a1, then either clears or sets a 16-bit value in a global variable based on the comparison result.
- `tiny_move`: Small routine of 1 instruction that copies 7 to d7.
- `update_byte_sequence`: Calculates an offset into a table based on a value in d7, calls another routine, and then enters a loop that copies five bytes from a source to a destination at specific intervals until d7 reaches zero, or otherwise copies five bytes from a source to a destination and returns.
- `update_state_range`: Returns immediately unless a flag is clear and a global state word is between 2 and 5.
- `read_indexed_table_word`: Tests a byte at offset 2 and branches away when it is nonzero, otherwise loads a word from a table indexed by a global counter, increments that counter by two, and reads a value from the same table.
- `dispatch_by_counter_value`: Checks a global counter, and when it equals 5 increments it and returns, and when it equals 6 clears a pointer and returns, otherwise it increments the counter, stores the value 2 at offset 184 of the structure in a6, checks a sentinel word, and calls two pointers from a data area.
- `clear_memory_and_poll`: Clears a 32000-byte block of global memory, stores a base address and a pointer value into global words, calls another routine, then polls a byte in a loop until it reaches a marker or a status bit is set.
- `clear_and_update_tables`: Calls another routine, clears several words at offsets 0, 8000, 16000, and 24000 from two different memory areas using a loop, then enters a second loop that updates a global word and calls another routine based on bitwise checks.
- `clear_and_copy_blocks`: Clears several longwords at specific offsets within a structure pointed to by a global pointer, then enters a nested loop that copies words from a source table to a destination table, repeating for a set number of iterations defined by d0 and d1.
- `update_indexed_structure_values_2`: Sets d0 to 35, d4 to 169, and d5 to 129, stores 2 in a global long at offset 440 of a structure in a6, and calls another routine; it then calculates an index from a global word, loads a value from a table into d4, and if the value is negative, clears several globals and performs two more jumps to another routine.
- `setup_blitter_pointers`: Loads a pointer into a register, loads a pointer from a global variable into another register and advances it by 3008, sets a register to thirty, calls a routine, and returns.
- `load_constant_d6`: It loads the decimal constant 3200 into a data register and then returns immediately.
- `copy_string_loop`: It copies bytes from the source pointer to the destination pointer, decrementing a counter in a register until it reaches zero or a zero byte is found.
- `filter_and_store_words`: Iterates through a list of words in memory until a terminator is found, and if a word matches a specific bitmask, stores a corresponding word from another location into a table at an offset determined by the lower nibble of the matched word.
- `open_libraries_sequentially_2`: Calls a function via a pointer in a6 twice, storing the result in a global variable if the return value is non-zero, using a value from a1 as an argument.
- `run_setup_sequence`: Calls a routine and, when its flag is clear, calls several other routines in sequence, stores the returned value into a global word, and then returns.
- `setup_interrupt_vectors`: Stores three global pointers into specific memory locations, clears a bit in a custom chip register, sets several custom chip registers, and copies nine words from a source table to a destination table using a loop.
- `reads_clears_global_byte`: Reads a byte from a global variable at offset 6, clears that variable, and returns the original byte value.
- `read_keyboard_store_byte`: Saves all registers, reads a byte from the keyboard serial register, calls a routine, stores the byte 76 into the keyboard serial register, restores all registers, pushes a pointer from a global variable, and returns.
- `manages_dma_and_irq`: Sets bit 7 of the DMA enable register, decrements a global counter, and when that counter is non-negative and a flag at offset 12 is zero it sets the blitter request register and the IRQ enable register, then returns.
- `update_display_bitplanes`: Checks bit 5 of the Amiga custom chip status register; if set, it increments a global counter, calculates four subsequent bitplane pointer addresses by adding 8000 to a base value, stores these pointers in a structure, and calls three separate routines.
- `tiny_or`: Small routine of 1 instruction that merges d0 into d0.
- `loops_when_value_zero`: Clears a 16-bit value at offset 6, tests it, and if it is zero it returns otherwise it loops forever.
- `configures_display_registers`: Writes a sprite pointer register, three display positioning registers, and a DMA control register, then stores a value in a global variable and returns.
- `store_doubled_value_registers`: Masks the incoming value in d1 to four bits, doubles it, and stores the value from d0 into a table at that offset, then shifts d0 left by one, adds two hundred and twenty‑eight to the offset, and stores the shifted value into the custom register area before restoring all registers and returning.
- `waits_for_flag_clear`: Polls bit 6 of a byte at offset 2 in the structure in a6 and spins in a loop while that bit stays set, then returns.
- `process_joystick_input_2`: Reads a byte from a CIAA register and a word from a hardware register to set various bits in d1, then stores d1 at a location pointed to by a value in d0.
- `transform_and_store_byte`: Rotates the byte in d0 right by one, inverts it, and masks it to eight bits, then stores it at offset seven of a data area.
- `clears_table_byte_indexed`: Clears a global variable at offset 6, masks an incoming index, and clears the byte at that offset in a table pointed to by a5, then returns.
- `save_and_call_subroutines`: Stores four values from registers a6, a0, d1, and d0 into global variables, calls a subroutine, and if the result in d0 is non-zero, calls two more subroutines before returning.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `clear_custom_registers`: Clears four consecutive custom-chip control registers starting at offset 168 and stepping by 16, repeating the store three times, then writes a value to offset 158 and a byte to offset 150 before returning.
- `store_and_call_sequences`: Loads several values from memory, stores them into a destination table at a6, and calls a routine five times, updating the values in d7 and d1 between calls.
- `execute_conditional_callback`: Performs arithmetic on d1 and d2, updates several global words based on a comparison with a value at a global offset, calls a routine, and then calls a function pointer retrieved from a table.
- `setup_blt_parameters_2`: Initializes several hardware registers for a bitblock transfer, including color and size registers, and then enters a loop that performs the transfer for a specified number of iterations using values from a0 and a1.
- `store_blitter_pointers`: Saves the a6 base, advances both pointers by eight thousand bytes, and stores them along with a fixed value and the value from d3 into blitter registers before restoring the base and returning, so it contains one call and no loop.
- `update_structure_fields_2`: Stores several values from registers and a global variable into a structure pointed to by a6, then calculates a return value using bit shifts and logical OR on d3.
- `init_struct_and_clear`: Writes the value 65535 into the words at offsets 68 and 70 of a structure in a6, stores pointers from registers a0 and a2 at offsets 80 and 84, copies register d1 into the words at offsets 100 and 102, clears the word at offset 66, writes 2544 into the word at offset 64, and returns.
- `initialize_complex_structure_2`: Calls three different routines, performs bitwise operations on d3 and d6, and stores the results into a structure at a6 at offsets 66 and 64, then calls three more routines.
- `store_incremented_pointers`: Loads a base address into a0 and a1, adds 8000 to both, stores a1 into a structure at offset 76, stores the constant an address at offset 80, and stores the incremented a0 into offsets 84 and 72 before returning.
- `store_pointers_in_loop`: Clears a global counter and loads a base address, then stores a word from a register into a structure at offset 88.
- `store_registers_and_loop`: Stores the 32-bit values in a4 and a5 into the structure in a6 at offsets 76 and 80, then decrements d7 and loops back to the store while d7 is nonzero, and otherwise stores d5 into d7 and returns.
- `save_registers_and_call`: Pushes all registers on the stack, calls a routine, then restores them.
- `initialize_structure_values_2`: Sets several fields in a structure pointed to by a6, including three word values from d1, three word values from a constant, and several cleared words, then calls another routine and updates three fields in the structure before returning.
- `calculate_address_offset`: Calculates an address by performing arithmetic on d1 and d0, then adds a value from a global variable to that address and returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `update_global_counter`: Checks a global word, then either adds or subtracts an address from a global long based on its sign and value, and writes the result to a hardware register.
- `configure_audio_hardware`: Checks d0 and a global word, then writes several values to hardware registers and uses values from tables to update audio parameters and a global word before returning.
- `tiny_subi`: Small routine of 1 instruction that subtracts 0 from d0.
- `clear_and_set_bit_6`: Clears bit 6 of the 8-bit value in d0 and sets bit 6 of the byte pointed to by a0, then decrements d0 again before returning.

### Seconds Out (1988)(TyneSoft).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `allocate_and_initialize_block`: Allocates memory blocks using a helper function, initializes them with a specific pattern (a fixed address), and copies 16 words from a source table to a destination buffer.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_to_indirect_address`: Jumps to the address contained in the longword at a fixed address.
- `initializes_data_with_sentinel_loop`: Writes the byte value 44 to a global variable at offset a fixed address and stores the long value a fixed address into a global pointer, then repeatedly calls another routine and increments a word counter by 2 until it reaches 244.
- `loop_pattern_copy`: Runs a loop five times, copying a byte from a table at offset d0 to a destination and calling another routine with the byte masked to 8 bits.
- `copy_pattern_bytes`: Copies bytes from a source table to two destination tables in a loop, using offsets to copy data at four different 8000-byte intervals.
- `execute_bitblock_transfers`: Calls a routine twice to perform bitblock transfers using the address in a0, the address in a1, and the value 30 in d0.
- `increment_table_value`: Adds d0 to a byte at an offset of 4 from a global address, then branches to another routine if the resulting byte is greater than 9, otherwise it jumps to a different address.
- `decrement_and_jump_2`: Decrements a byte at the address in a0 using d1, sets d0 to 1, and then either jumps to another routine or branches if d1 is positive.
- `copy_data_blocks_conditional`: Loops over 9 outer iterations, each performing an inner loop of 14 word copies at offsets 0, 8000, 16000, and 24000 from a source table to two destination buffers.
- `frag_ori_rts`: Short code fragment that merges 1792 into the status register, then returns.
- `copy_nested_data_blocks`: Performs a triple-nested loop that copies words between memory locations, updates several global pointers and counters, and calls another routine.
- `process_data_segments`: Runs a loop four times that calls another routine to process data from two tables, incrementing the table pointers by 7968 each iteration.
- `process_bit_shifts`: Runs a nested loop that performs bitwise shifts and logical operations on data from a source table and stores the results in a destination table.
- `process_data_and_execute_2`: Copies several blocks of data from a table to a new location while calling a subroutine, then performs arithmetic and bitwise operations to jump to a location in a table.
- `copy_table_entries`: Runs a loop that copies 16-bit words from a source table, determined by an offset in d0, to a destination table.
- `branch_on_sign`: Tests a longword at a global address and either branches to another routine or jumps to another routine based on the sign bit.
- `copy_memory_blocks`: Copies several longwords from the source at a0 to the destination at a1, swaps a1 and a2, and repeats this process in a loop controlled by d7 and d0 before returning.
- `branch_on_sign_and_bra`: Tests a longword at a global address and either branches to another routine or performs a branch to another routine.
- `fill_and_clear_memory_blocks`: Clears a global word, then performs a loop to fill memory blocks with 65535, followed by conditional logic to fill blocks with 32768 or 0, and finally calls a subroutine.
- `reset_global_parameters`: Clears several global words, sets a global word to 40, and copies a word from an offset of a table into a global variable.
- `frag_move_andi_lsl_lea_jmp`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 31, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d6, then copies an indexed entry from a0 to d5, then copies a fixed memory address to d4, then copies 7 to d0, then copies 4 to a fixed memory address, then jumps to another point in the code.
- `decrement_global_byte_2`: Decrements a byte at a global address and jumps to another routine if the result is not negative, otherwise it returns.
- `decrement_global_byte`: Writes 9 to a global byte, decrements the byte at the preceding address, and branches to another routine if the result is not negative, otherwise it jumps to a different address.
- `decrement_and_jump_logic`: Decrements a byte at a global address, and if the result is not negative, jumps to another routine.
- `copy_data_blocks`: Sets a global word to all ones, clears two global words, and then enters a loop that runs four times, copying data from a table to two destination tables using a subroutine.
- `bitwise_and_word_tables`: Loops 16 times performing bitwise AND of words at offsets 0, 8000, 16000, and 24000 from the table in a0 into the corresponding offsets in the table in a1, then repeats for the next four words at offsets 2, 8002, 16002, and 24002.
- `clear_globals_and_copy_table`: Clears numerous global word variables and stores constants 110 and 102 into specific globals.
- `increment_counter_and_check_limit`: Clears a global word counter, sets a step value to 1, tests a flag at an absolute address, calls a copy routine if the flag is nonzero, adds the step value to the counter, and compares the counter against 9; if the counter reaches or exceeds 9 it sets the step value to -1 and jumps to another location.
- `copy_display_buffer_to_chip_ram`: Loops 28 times copying four longwords at offsets 0, 8000, 16000, and 24000 plus four words at offsets 4, 8004, 16004, and 24004 from a source table in chip RAM to a destination starting at an absolute address, advancing both pointers by 40 bytes each iteration.
- `update_global_values`: Writes values to three global variables, uses a value from a table at an offset derived from a global variable to update another global variable, and returns if a global variable is greater than or equal to four.
- `reset_global_values`: Clears one global word, sets another to 101, and sets a third to 2.
- `clear_global_word_2`: Clears a 16-bit word in a global variable and returns.
- `frag_tst_beq_subq_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `frag_tst_bne_clr_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address (3 times in a row), then copies 65535 to a fixed memory address, then returns.
- `frag_move_lea_rts`: Short code fragment that copies a fixed memory address to d0, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a fixed memory address, then copies 65535 to a fixed memory address (2 times in a row), then returns.
- `update_counters_and_jump`: Increments a global word and branches if it is less than 2, otherwise it clears it, decrements another global word, increments a third global word, and if that word is less than or equal to 3, branches to a different address; otherwise it clears several other globals and jumps to another routine.
- `update_table_index_and_dispatch`: Tests bit 3 of a global flag; if set, calls update_table_index, then reads a table index from a global word and compares it against 10.
- `frag_move_lsr_and_andi_beq_eori_jmp`: Short code fragment that copies a fixed memory address to d6, then shifts d6 right by 1, then masks d6 with a fixed memory address, then masks d6 with 1, then branches if the last result was zero, then exclusive-ors 1 into a fixed memory address, then copies a fixed memory address to d6, then copies 67 to d5, then jumps to another point in the code.
- `increment_and_jump`: Increments a 16-bit global variable, sets another global variable to negative one, and jumps to another routine.
- `copy_structured_data`: Copies data from one memory area to another using nested loops, updating pointers in a5 and a6 by 36 decimal after each inner loop iteration.
- `clears_memory_blocks_in_loop`: Loops a number of times given by the input value in d0, decrementing until zero.
- `frag_move_jsr_jmp`: Short code fragment that copies an address to a fixed memory address, then calls dispatch_disk_command_sequence (2 times in a row), then copies an address to a fixed memory address, then calls frag_move_clr_jmp, then jumps to another point in the code.
- `frag_move_clr_jmp`: Short code fragment that copies 27 to d0, then clears d6, then copies 5 to d4, then copies 4 to d5, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `dispatch_disk_command_sequence`: Sets up command parameters by loading a command code, offset, and length into registers along with a mode value stored to a global variable, then tail-calls a data processing routine.
- `clear_four_tables_and_set_disk_state`: Clears eight words across four separate tables (each entry 24 bytes apart) over 21 iterations using a nested loop, then in a second path reads a longword from a table indexed by a shifted and masked value, stores the complement-indexed entry to an absolute address, extracts two bytes into global variables, clears a flag, and compares another global against 1 before returning.
- `clear_memory_block_2`: Loads a pointer from a global variable into address register a0, then loops one thousand times, each iteration clearing eight consecutive long words (thirty-two bytes) at the current pointer position and advancing by thirty-two bytes.
- `copy_scattered_bytes`: Copies five bytes from a source address calculated from a global variable and d0 to a destination address in a1, specifically targeting offsets of zero, 8000, 16000, and 24000 within a loop of six iterations.
- `process_byte_and_jump`: Loads a byte from a table at a5, compares it to specific values, and if it is not 254 or 255, subtracts 65 from it, calls another routine, and jumps to an address in a6 plus one.
- `frag_bclr_addi_movea_jmp`: Short code fragment that clears bit 0 of d6, then adds 8 to d6, then copies d6 to a6, then jumps to another point in the code.
- `jump_to_offset_address`: Adds a constant to a4, copies the result to a6, and jumps to the address contained in a6.
- `check_byte_and_jump`: Loads a byte from a table at a5, compares it to specific values, and if it is not 254, 255, or less than 10, adds 28 to it and jumps to another routine.
- `copy_and_jump_address`: Subtracts 65 from d0, copies the address in a6 to a1, calls a routine, moves the new a6 value to d6, increments d6, and jumps to the address in d6.
- `frag_bclr_addi_movea_jmp_2`: Short code fragment that clears bit 0 of d6, then adds 8 to d6, then copies d6 to a6, then jumps to another point in the code.
- `jump_to_offset_address_v2`: Adds a constant to a4, copies the result to a6, and jumps to the address contained in a6.
- `compare_table_values`: Enters a loop that compares a byte from a table at a specific address with a byte from another table, incrementing a counter and returning if the counter reaches five or if the comparison results in a specific condition.
- `write_constant_to_global`: Writes the value ffff to a 32-bit global variable.
- `copy_bytes_in_loop`: Calculates an offset for a1 based on d0 and d7, calls a routine, and then enters a loop that copies five bytes from a1 to a1 plus 11, decrementing d7 each iteration until it reaches zero or a global variable is zero.
- `copy_five_bytes`: Copies five consecutive bytes from the address in a0 to the address in a1 plus an offset of 11.
- `update_table_index`: Checks a global word, and if it is not zero, loads a word from a table at a0 using an index from a global word, increments that index, and if the loaded word is not negative, updates several globals and returns.
- `execute_indexed_command`: Compares a global word to 5 or 6, and if it is neither, decrements a global word, calculates an index, loads two words from a table into d4 and d5, and jumps to another routine after incrementing a global word and setting a global word to 2.
- `increment_global_word`: Increments a 16-bit global variable by 1.
- `clear_global_word_3`: Clears a 16-bit global variable.
- `clear_offsets_and_copy_words`: Clears 16 longwords at specific offsets within a structure derived from a global pointer, then enters a nested loop of 100 outer and 8 inner iterations copying words at offsets 0, 8000, 16000, and 24000 from a source table to a destination area, advancing both pointers by 40 bytes per outer iteration.
- `update_indexed_structure_values`: Sets d0 to 35, d4 to 169, and d5 to 129, stores 2 in a global long at offset 440 of a structure in a6, and calls another routine; it then calculates an index from a global word, loads a value from a table into d4, and if the value is negative, clears several globals and performs two more jumps to another routine.
- `frag_lea_movea_adda_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then adds 2960 to a1, then copies 30 to d0, then calls setup_blt_parameters, then returns.
- `expand_string_with_nulls`: Copies bytes from a source string in a0 to a destination in a1, expanding embedded null-terminated segments: when a null byte is encountered it reads the next byte as a repeat count and writes that many zero bytes to the destination.
- `filter_and_store_words_2`: Reads a pointer from offset fifty of a global structure, then iterates through a list of entries in memory until a terminator value is found.
- `open_libraries_sequentially`: Calls a function via a pointer in a6 twice, storing the result in a global variable if the return value is non-zero, using a value from a1 as an argument.
- `setup_interrupts_and_coppper`: Saves and replaces three interrupt vectors stored in global memory, clears the sprite control register at custom offset 322, writes to the interrupt enable and DMA control registers, copies 10 longwords from a source table to chip RAM at address 7fd28, sets the coppper start location to that address, and triggers the coppper jump.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (movea.w, movea.w) and then falls through into the code that follows, with no return of its own.
- `check_and_clear_global`: Loads a byte from a global variable into d0, and if that byte is non-zero, clears a different global variable.
- `frag_clr_move_beq_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `read_keyboard_and_update`: Saves registers, reads a byte from the keyboard serial register into d0, calls a routine, writes 76 decimal to the keyboard serial register, restores registers, and calls another routine.
- `handle_vertical_blank_interrupt`: Saves all registers, loads the custom chip base address, writes 128 to INTENA at offset 156 to disable interrupts, decrements a global counter and if it goes negative and another flag is zero, writes 15 to DMACON at offset 150 and 128 to INTREQ at offset 154 then returns via rte; otherwise it calls a joystick input routine before restoring registers and returning.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 16896 to the memory at an offset from a6, then copies 11393 to the memory at an offset from a6, then copies 62657 to the memory at an offset from a6, then copies 56 to the memory at an offset from a6, then copies 208 to the memory at an offset from a6, then copies an address to a fixed memory address, then returns.
- `wait_for_bit_clear`: Enters a loop that polls bit 14 of a byte at offset 2 of the structure in a6 until it is cleared.
- `process_joystick_input`: Reads a byte from a CIAA register and a word from a hardware register to set various bits in d1, then stores d1 at a location pointed to by a value in d0.
- `modify_table_byte`: Performs bitwise operations on d0, stores the result in a global byte, and then either writes a byte to a table or copies a byte from a table to another location based on a bit test.
- `clear_table_entry`: Clears a long global variable, masks d0 with bit 7, and clears a byte in a table at an offset determined by the masked d0 value, then returns.
- `store_and_call_subroutines`: Stores a6, a0, d1, and d0 into global variables, calls a subroutine, and then conditionally calls two more subroutines before restoring a6 and clearing d0.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `clear_dma_registers_and_set_audio`: Clears four 16-bit words at 16-byte intervals starting from an offset in the custom chip register block using a loop, sets the audio volume to 255, sets the audio frequency to 15, and calls another routine.
- `process_data_and_execute`: Copies several blocks of data from a table to a new location while calling a subroutine, then performs arithmetic and bitwise operations to calculate a value and calls a subroutine via a pointer.
- `setup_blt_parameters`: Initializes several hardware registers for a bitblock transfer, including color and size registers, and then enters a loop that performs the transfer for a specified number of iterations using values from a0 and a1.
- `configure_blt_registers`: Calls a subroutine, increments two pointers by 8000, and stores these pointers, a constant, and a value from d3 into specific offsets of a structure pointed to by a6.
- `update_structure_fields`: Stores several values from registers and a global variable into a structure pointed to by a6, then calculates a return value using bit shifts and logical OR on d3.
- `set_structure_constants`: Stores specific constant values and register contents into a structure pointed to by a6, then calculates a value in d3 using a left shift and logical OR with d2 before returning.
- `initialize_complex_structure`: Calls three different routines, performs bitwise operations on d3 and d6, and stores the results into a structure at a6 at offsets 66 and 64, then calls three more routines.
- `initialize_structure_pointers`: Calls another routine, adds 8000 to a0 and a1, stores a1 at offset 76 of a structure in a6, stores an address at offset 80 of the structure, stores a0 at offset 84 and offset 72 of the structure, then calls another routine and returns.
- `update_structure_loop`: Clears a global word, sets a5 to an address, sets d5 to d7, sets a4 to a1, writes d3 to offset 88 of a structure, calls a routine, increments a global word, and if it does not match a global value, updates a4 and a5 before jumping back to the start of the routine.
- `clear_and_loop`: Clears a longword at a specific address, stores a4 at offset 4c and a5 at offset 50 of a structure, then enters a loop that decrements d7 using d5 until it reaches zero.
- `initialize_and_configure_structure`: Saves registers, calls three different routines, calls a fourth routine, calls a fifth routine, writes d0 to offset 66 of a structure, performs a bitwise OR on d0 and writes it to offset 64 of a structure, writes d3 to offset 88 of a structure, and calls a routine three times.
- `initialize_structure_values`: Sets several fields in a structure pointed to by a6, including three word values from d1, three word values from a constant, and several cleared words, then calls another routine and updates three fields in the structure before returning.
- `calculate_offset_from_d1`: Calculates a value in a0 by performing multiple shifts and additions on d1, then adds a value derived from d0 to a0.
