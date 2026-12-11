# Game 3426 (double sphere (1990)(digital excess)[cr skr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03426). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 177 of 177 named (0 author symbols), 177 of 177 described (66 by rule, 107 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2977 of 2977 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9524 of 9524 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 560968 |
| code | 27288 |
| data | 263712 |
| unused | 49152 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Double Sphere (1990)(Digital Excess)[cr SKR].adf:bootblock | 1 | 167 | 5 |
| logged disk load from Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load | 1 | 5887 | 5 |
| logged disk load from Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load | 1 | 3470 | 167 |
| logged disk load from Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load | 1 | 0 | 0 |

## Cases handled

- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: custom-format (non-DOS) disk, 1471 non-empty blocks: matched against track-loaded segments
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: the boot block reads 15360 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: the boot block reads 93184 bytes from disk offset 743424 to an address (found statically); recovered as a unit
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: the boot block reads 165888 bytes from disk offset 563200 to an address (found statically); recovered as a unit
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: the boot block reads 187904 bytes from disk offset 16384 to an address (found statically); recovered as a unit
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: the boot block reads 131072 bytes from disk offset 225280 to an address (found statically); recovered as a unit
- 10 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 9 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 5 jump target, 2 immediate+displacement, 2 immediate+address
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: 5 logged loads cover 593408 bytes of the image
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 418-439 (bytes 214016-225280) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.76)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 696-724 (bytes 356352-371200) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.84)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 726-805 (bytes 371712-412672) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.51)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 807-808 (bytes 413184-414208) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.54)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 816-825 (bytes 417792-422912) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.04)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 828-841 (bytes 423936-431104) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.98)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 845-858 (bytes 432640-439808) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.83)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 862-874 (bytes 441344-448000) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.00)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 876-890 (bytes 448512-456192) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.49)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 894-898 (bytes 457728-460288) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.72)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 902-977 (bytes 461824-500736) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.60)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 981-983 (bytes 502272-503808) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.55)
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 1012-1099 (bytes 518144-563200) hold ASCII text
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 1430-1451 (bytes 732160-743424) hold ASCII text
- double sphere (1990)(digital excess)[cr skr]/Double Sphere (1990)(Digital Excess)[cr SKR].adf: blocks 1650-1759 (bytes 844800-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.10)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_hardware_and_dispatch_command` (Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load +an address to an address (187904 bytes)): Calls several routines to initialize data and tables, modifies interrupt enable and keyboard serial registers, and checks joystick and disk status bits. Kind: loader-based disk integrity/track check. Pass path: The routine likely performs a specific track/sector read via trackdisk.device to verify the presence of non-standard data or specific disk geometry (Double Sphere's signature) before jumping to the actual game code at +an address..
- `frag_bsr_move_bclr_btst_bne_clr_bra` (Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load +an address to an address (187904 bytes)): Short code fragment that calls another routine, then copies 255 to a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 3 of a fixed memory address, then branches if the last result was not zero, then clears d7, then calls another routine, then copies 255 to a fixed memory address, then jumps to another point in the code. Kind: hardware/register status check. Pass path: the loop continues (u4__sub_1801A is called) if (bVar1 & 8) == 0.
- `loop_device_io` (Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load +an address to an address (187904 bytes)): Opens a device, performs an I/O operation, and closes the device, repeating the process in a loop if the operation returns a non-zero value and calling another routine. Kind: disk/track check. Pass path: iVar1 == 0 (break loop).

## Functions


### Double Sphere (1990)(Digital Excess)[cr SKR].adf:bootblock

- `initialize_boot_environment`: Allocates memory and opens a library, then performs DMA and interrupt configuration to set up a custom data table through a loop.
- `frag_btst_beq_move_lea_tst_subi_movea_j`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was zero, then copies a0 to the stack, then loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then subtracts 273 from the memory at a0, then copies the top of the stack to a0, then jumps to another point in the code.
- `frag_btst_beq_movem_lea_tst_bne_move_sf`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was not zero, then copies 4 to the memory at a0, then clears d0, then calls another routine, then jumps to another point in the code.
- `frag_subq_movem_bra`: Short code fragment that subtracts 1 from the memory at a0, then restores saved registers from the stack, then jumps to another point in the code.
- `rotate_and_store_words`: Performs a loop 23 times, where for each iteration it compares the lower nibbles of a word from a table and a word from a global variable, potentially incrementing the global word, and then performs bitwise rotations on both words before storing the results back into a table.

### logged disk load from Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load

- `unpack_bitstream_and_copy_data`: Copies a block of data from a global variable to a destination buffer, then processes a bitstream by shifting bits from a source to reconstruct values used to index a table and write bytes to a destination.
- `process_bit_stream_2`: Checks a header at a pointer in a0, then enters a loop that processes a bit stream by shifting values and copying bytes to a destination table based on specific bit patterns.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by 1, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `process_bit_stream`: Loops through a bit stream by shifting a value right and checking the carry, effectively processing bits from a source, and then writes a zero to a location at an offset of 448 from a pointer in a6.

### logged disk load from Double Sphere (1990)(Digital Excess)[cr SKR].adf boot-block load

- `initialize_hardware_and_dispatch_command`: Calls several routines to initialize data and tables, modifies interrupt enable and keyboard serial registers, and checks joystick and disk status bits.
- `copy_and_initialize_data`: Copies 259 bytes from one location to another, then copies 207 bytes from another location to a third, and finally clears several memory locations and sets two specific words in a global structure.
- `frag_move_eori_tst_beq_st_bra`: Short code fragment that copies 86182 to a fixed memory address, then exclusive-ors 255 into a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then copies 86189 to a fixed memory address, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 240 to a fixed memory address, then jumps to another point in the code.
- `update_status_bytes`: Compares a byte at a global variable to 1, then either writes 4 to one global variable and 31 to another before branching, or decrements the first global variable, increments the second, writes a pointer to a third, and stores a byte to a fourth.
- `process_string_data`: Stores several values to global variables, calls another routine, and then enters a loop that converts numeric ASCII characters from a table into space-separated characters in a destination buffer based on a count in a global variable.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 82690 to a fixed memory address, then copies 32776 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 8 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 32776 to a fixed memory address, then returns.
- `handle_keyboard_input`: Checks a byte in a global variable, and if it is 65, decrements two counters and processes a byte from the keyboard serial register through a series of bitwise operations to update a global variable and potentially a table.
- `frag_cmpi_bne_clr_bra`: Short code fragment that compares d0 with 68, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bcc_move_bne_bra`: Short code fragment that compares a fixed memory address with 10, then branches if the carry flag is clear, then copies a fixed memory address to d7, then compares d0 with 64, then branches if the last result was not zero, then copies 32 to a fixed memory address, then jumps to another point in the code.
- `update_lookup_table`: If a byte in d0 is not 68, it fetches a byte from a table using d0 as an offset, stores it in a destination, updates a global pointer, increments a global word and a byte, and then jumps to a fixed address.
- `parse_command_list`: Iterates through a list of bytes, looking for a specific marker, and if found, executes a routine three times and then performs arithmetic on a value fetched from the list.
- `configure_blitter`: Waits for a bit in a hardware register to clear, then sets the source and destination addresses, the area size, and various control registers for a blitter operation.
- `handle_command_and_counters`: Checks a hardware register, saves registers, and if a global byte is non-zero, calls several routines and performs arithmetic on global values.
- `set_boundary_values`: Calculates a value based on a global word, performs bitwise operations and swaps, and stores the result in two global locations, repeating this process for a second global word if a specific byte is non-zero.
- `frag_move_bsr_clr_bra`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then calls another routine, then clears a fixed memory address, then copies a fixed memory address to d7, then jumps to another point in the code.
- `process_joystick_input`: Clears a hardware register, reads a joystick port, and depending on the input value, either decrements or increments two 16-bit values in global variables while performing bounds checking and updating status bytes.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 3999 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `fill_memory_with_patterns`: Calls another routine, then enters a loop 4 times to write a pattern of words to a memory area starting at 70000, where the values are derived from a base word and an incrementing address.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_movea_move_or_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to d0, then merges d0 into a fixed memory address, then copies 32767 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then copies 85436 to the memory at an offset from a0, then copies 33760 to a fixed memory address, then returns.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies 32767 to a fixed memory address, then copies 0 to the memory at an offset from a0, then copies 32768 to a fixed memory address, then returns.
- `initialize_multiple_tables`: Fills one table with 20 entries of alternating values, then fills three separate tables with 16 entries of alternating values and zeros.
- `frag_move_rts_3`: Short code fragment that copies 32 to a fixed memory address, then copies a fixed memory address to a fixed memory address (2 times in a row), then copies 84192 to a fixed memory address, then copies 32800 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 32 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 32800 to a fixed memory address, then returns.
- `initialize_multiple_tables_2`: Increments a word at an offset of 4 from a pointer, and if the value is less than 180, performs arithmetic on a value from a table to calculate a new value, stores it in the pointer location, and fills a subsequent table with a sequence of values and the calculated result.
- `initialize_data_buffers`: Checks a hardware register and if a global byte is zero, it calls another routine with three different pointers and then calls another routine to process data.
- `increment_decrement_counter`: Decrements a byte in a global variable if it is non-zero, otherwise it sets it to 1 and performs conditional addition or subtraction on a 16-bit global word, updating another global word with the result.
- `initialize_audio_and_tables`: If a global byte is non-zero, it decrements it and returns; otherwise, it sets a global byte and enters loops that perform bitwise manipulations on words from a table and writes them to another location.
- `process_input_and_state`: Calls several routines, checks a global byte, and if non-zero calls another routine.
- `update_game_state_parameters`: Checks joystick fire button status via the CIAA_PRA register and modifies several global variables based on bitwise flags.
- `check_and_update_flags`: Checks bits 4 and 6 of a global variable and, if both are clear, performs two range checks using values from a structure in a0 and calls another routine twice; if the checks pass, it modifies bits 4, 5, and 6 of the global variable before returning.
- `check_value_bounds`: Compares d0 against a global word and checks if the absolute difference is within a specific range, then performs a similar range check on d1 against another global word and returns 1 if both conditions are met, otherwise it returns 0.
- `evaluate_threshold_conditions`: Checks bit 4 of a global variable and compares a 16-bit value against 282; depending on the results of these comparisons and other global bytes, it sets or clears bits in a global variable and calls another routine.
- `update_counters_and_swap`: Calculates the difference between two 16-bit values from a table, updates a bit in a global byte based on a signed comparison of two other values, modifies two 16-bit values in a table using a calculated offset, and performs a 5-iteration loop to swap bytes between two memory locations.
- `check_status_bits`: Checks bit 7 of a global byte and compares another global byte against 50; if certain bit patterns are found in a global variable, it clears a global byte and calls one of several different routines.
- `update_status_byte`: Compares a 16-bit value at a global address to 4438, then calls another routine, performs bitwise operations on d7, and writes a modified byte to a global address.
- `compare_thresholds`: Calls two routines, then compares a value from a global address against a threshold derived from another global variable, returning early based on several conditional checks.
- `frag_lea_move_cmp_blt_bra`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a location in the code into a4, then loads the address of a location in the code into a3, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d0 with d1, then branches if the comparison was less, then jumps to another point in the code (2 times in a row).
- `update_input_and_state_counters`: Increments a global byte and compares it against a constant to trigger a state update; it then reads bit patterns from two memory locations to update a global state byte via various bitwise operations and calls update_game_state_parameters, update_status_flags, clear_and_set_flags, process_joystick_input_state, and update_structure_state based on the input results.
- `update_status_counters`: Increments a global variable and performs several conditional checks to call another routine, modifies a global byte using bitwise operations, and decrements a global 32-bit value.
- `sync_structure_and_update_counters`: Copies several words and bytes from a source table to a destination table, then updates a global status byte and modifies various 16-bit counters and state bytes within structures based on the value of a status flag.
- `update_status_flags`: Compares two 16-bit values and two 8-bit values from a table, then sets or clears various bits in a global byte based on the results of these comparisons and the magnitude of the differences.
- `clear_and_set_flags`: Compares a 16-bit value or an 8-bit value from a table against specific constants, and if a match is found, clears a 16-bit value and an 8-bit value in a table and sets a specific bit in a global byte before returning.
- `manage_timer_and_state_counters`: Checks a global byte and calls another routine if it is zero; otherwise, it decrements the global byte and compares it against two different thresholds to either decrement a counter or reset it to zero.
- `update_parameter_and_status`: If a byte at a global address is 15, it checks another global byte; if that byte is non-zero, it increments it and checks if it reaches 30, otherwise it clears several global bytes and returns.
- `sync_parameter_values`: Loads three pointers, writes specific values to global variables, calls another routine, and sets bits in a global variable based on comparisons of values from a table.
- `frag_moveq_move_lsr_eor_rts`: Short code fragment that loads 0 into d7, then copies a fixed memory address to d7, then shifts d7 right by 8, then copies a fixed memory address to d6, then exclusive-ors d6 into d7, then returns.
- `frag_lea_clr_move_bclr_bra`: Short code fragment that loads the address of a location in the code into a5, then clears a fixed memory address, then copies a fixed memory address to d7, then loads the address of a location in the code into a4, then loads the address of a location in the code into a3, then clears bit 0 of a fixed memory address, then jumps to another point in the code.
- `process_joystick_input_state`: Clears the joystick test register, reads the joystick data register, and updates a global state variable based on specific input bit patterns.
- `frag_bset_bclr_bra_cmpi_bne`: Short code fragment that sets bit 2 of the memory at a5, then sets bit 3 of the memory at a5, then clears bit 0 of the memory at a5, then jumps to another point in the code, then compares d7 with 3, then branches if the last result was not zero.
- `update_structure_state`: Modifies bits in a byte at a5, then performs multiple conditional checks on d7 and a3 to update 16-bit words in a structure or increment a value in a4.
- `decrement_structure_value`: If a 16-bit value at offset 2 of a structure in a4 is non-zero, it decrements that value and returns; otherwise, it sets the word at offset 0 of the structure to zero and returns.
- `frag_tst_beq_subq_rts_sf`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a4, then returns, then clears the memory at an offset from a4, then returns.
- `frag_cmpi_bne_bra_move`: Short code fragment that compares the memory at a4 with 2, then branches if the last result was not zero, then jumps to another point in the code, then copies 1 to the memory at a4, then jumps to another point in the code.
- `frag_cmpi_bne_bra_move_2`: Short code fragment that compares the memory at a4 with 1, then branches if the last result was not zero, then jumps to another point in the code, then copies 2 to the memory at a4, then jumps to another point in the code.
- `update_structure_values`: Compares a byte at offset 1 of a structure in a4 to specific values and, based on the result, writes two 16-bit words to offsets 2 and 4 of a structure in a3 and updates the byte at offset 1 of the structure in a4 before calling another routine.
- `frag_move_rts_5`: Short code fragment that copies 32 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies an address to a fixed memory address, then copies 32800 to a fixed memory address, then returns.
- `frag_move_rts_6`: Short code fragment that copies 32 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 32800 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies 1 to a fixed memory address, then copies 160 to a fixed memory address, then copies 140 to a fixed memory address, then returns.
- `update_game_state_and_render_data`: Checks various status bits in a global variable to update two 16-bit counters and a status byte, potentially calling a data packing routine and a rendering routine.
- `pack_bitfield_data`: Reads a 16-bit value from a table, performs bitwise operations and shifts, and stores two 16-bit words into a destination pointed to by a0, where the second word has its high bit set if a specific condition is met.
- `execute_game_logic_sequence`: Checks a hardware register, saves the status register and registers, and then executes a long sequence of calls to various routines, including conditional logic based on global counters and table lookups.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_bra_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_bne_tst_subq_rts_move`: Short code fragment that compares the memory at a0 with 12, then branches if the last result was zero, then compares the memory at a0 with 28, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns, then copies 1 to a fixed memory address, then compares the memory at a0 with 40.
- `frag_blt_move_rts_addq_cmpi_bls_sf_clr`: Short code fragment that branches if the comparison was less, then copies 12 to the memory at a0, then returns, then adds 4 to the memory at a0, then compares the memory at a0 with 56, then branches if the comparison was lower or same (unsigned), then clears the memory at a1, then clears the memory at a0, then copies 27910 to a fixed memory address, then returns.
- `update_clamped_value`: Reads a byte from a table using an offset from a4, modifies it based on a bit in a4, and adds it to a byte at offset 1 of a3, clamping the result between 92 and 227.
- `process_table_entry`: Calls another routine, loads a pointer from a table using a value from a global variable, pushes it to the stack, calls another routine, and then branches to another routine.
- `populate_coordinate_table`: Calls two routines to fetch data, then enters a loop that writes a sequence of values into a table, where each entry consists of a 16-bit value and a 16-bit value derived from a global variable, incrementing the first value by 4 and the second by 116 in each iteration.
- `decrement_and_clamp_counter`: Decrements a byte at a1; if it reaches zero, it sets it to 4 and adds a 16-bit value from a0 to itself, clamping the result between 0 and 32.
- `write_transformed_coordinates`: Calculates two 16-bit values by combining a byte from a1 with a bit from a1, and stores these values into a destination at a0 and at offset 116 of the same destination, with the second entry having bit 7 set.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `store_interleaved_data`: Runs a loop for a count in d7 that stores a 16-bit value from d6 and a 16-bit value from the high word of d0 into a destination at a0, incrementing d6 by 4 and d0 by 116 each iteration.
- `call_open_library_2`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_close_library_2`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `initialize_data_tables`: Stores a longword into a global variable, calls another routine twice with different parameters, and then calls another routine three times with specific values for d6 and d7.
- `store_incrementing_data`: Runs a loop for a count in d7 that stores a 16-bit value starting at 478 into a destination at a0, followed by the high word of d0, incrementing the stored value by 4 and adding d1 to d0 each iteration.
- `frag_movea_move_or_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to d0, then merges d0 into a fixed memory address, then copies 32767 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then copies an address to the memory at an offset from a0, then copies 33776 to a fixed memory address, then returns.
- `frag_movea_move_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies 32767 to a fixed memory address, then copies 0 to the memory at an offset from a0, then copies 32768 to a fixed memory address, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine (5 times in a row), then jumps to another point in the code.
- `merge_five_memory_sources`: Loads five pointers from a table and performs a loop for 47 iterations, merging bytes from the five sources using bitwise OR into a destination pointed to by a5.
- `merge_five_memory_sources_alt`: Loads five pointers from a different table and performs a loop for 47 iterations, merging bytes from the five sources using bitwise OR into a destination pointed to by a5.
- `merge_offset_memory_sources`: Loads a pointer from a table, calculates four subsequent pointers at 78-byte offsets, and performs a loop for 77 iterations, merging bytes from these five sources using bitwise OR into a destination pointed to by a5.
- `merge_memory_buffers`: Loads six pointers from a table, then performs a loop that bitwise ORs the values from those six memory locations into a destination byte and stores the result in a seventh location, repeating this 35 times.
- `execute_multiple_merges`: Performs four consecutive calls to another routine, each time using a different set of six pointers derived from a base table and specific offsets.
- `frag_move_or_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then merges the memory at a1 (advancing a1) into d1, then merges the memory at a2 (advancing a2) into d1, then merges the memory at a3 (advancing a3) into d1, then merges the memory at a4 (advancing a4) into d1, then copies d1 to the memory at a5 (advancing a5), then loops back while counting down d0, then returns.
- `increment_and_clear_counters`: Increments a global byte, and if it reaches 5, clears it and checks another global byte, potentially clearing it and calling two routines before incrementing it again.
- `manage_state_counter_cycle`: Checks a bit in a global byte to determine if it should increment a 16-bit counter or reset it, and if the counter reaches 1000, it modifies a secondary status byte and calls another routine.
- `frag_move_bsr`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then calls another routine, then copies a fixed memory address to a fixed memory address (2 times in a row).
- `calculate_offset_differences`: Calculates differences between a global pointer and a global byte, performs conditional checks, and if certain conditions are met, sums two bytes from a table into a global variable and calls another routine.
- `merge_data_tables`: Adjusts two byte values from global variables, loads two values from tables into registers, and then executes a loop that copies words from one memory location to another.
- `check_global_flags`: Checks a byte from a global variable against a mask, and if the result is non-zero, either calls another routine after modifying the global variable or calls a third routine.
- `handle_input_and_flags`: Checks bits in a global variable and the CIAA_PRA register, calls other routines to handle joystick input or update specific global flags, and writes longwords and words to global memory.
- `frag_clr_cmpi_bne_bset_rts`: Short code fragment that clears a fixed memory address, then compares d7 with 256, then branches if the last result was not zero, then sets bit 0 of a fixed memory address, then returns, then compares d7 with 1, then branches if the last result was not zero, then sets bit 1 of a fixed memory address, then returns.
- `frag_move_lea_bsr_rts`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a4, then copies 112 to a fixed memory address, then copies 1 to a fixed memory address, then calls another routine, then copies 2 to a fixed memory address, then returns.
- `frag_move_lea_bsr_rts_2`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a4, then copies 112 to a fixed memory address, then copies 1 to a fixed memory address, then calls another routine, then copies 2 to a fixed memory address, then returns.
- `calculate_address_offset`: Calculates a value by dividing a register by 16, swapping the high and low words, multiplying a value by 40, and performing several bit shifts and additions to update registers.
- `calculate_address_offset_alt`: Performs a division on a register, swaps the high and low words, multiplies a value by 40, and uses bit shifts and additions to modify registers.
- `execute_sequential_calls`: Calls eleven different routines in sequence.
- `frag_moveq_lea_bsr_bra`: Short code fragment that loads 0 into d7, then loads the address of a fixed memory address into a5, then calls another routine (2 times in a row), then jumps to another point in the code.
- `execute_routine_sequence`: Calls fifteen different routines in succession and then performs a loop that runs five times, calling another routine in each iteration.
- `frag_bsr_move_clr_rts`: Short code fragment that calls another routine, then copies 2544 to a fixed memory address, then clears a fixed memory address, then copies a0 to a fixed memory address, then copies a1 to a fixed memory address, then copies an address to a fixed memory address, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies d2 to a fixed memory address, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `configure_blitter_registers`: Calls another routine to wait for the blitter, then writes several values to the blitter hardware registers including destination, source, and mode registers.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_bsr_adda_dbra_rts`: Short code fragment that copies the memory at a5 to d0, then copies the memory at an offset from a5 to d1, then calls another routine, then copies a0 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then adds 14 to a5, then loops back while counting down d7, then returns.
- `frag_lea_move_addq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies the memory at a5 to d0, then adds 8 to d0, then copies d0 to the memory at a5, then copies the memory at an offset from a5 to d1, then calls another routine, then copies a0 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then returns.
- `initialize_data_pointers`: Writes a byte to a global variable, loads a pointer into a4, writes three long values to global variables, calls another routine, and then updates a4 and a global variable.
- `process_data_loop_5`: Runs a loop ten times, calling another routine and performing calculations on a byte from a4 to store a result in a global variable.
- `format_numeric_string`: Writes values to global variables, calls another routine, and then performs several arithmetic operations involving swapping, masking, and multiplying a value from a global variable before calling another routine multiple times.
- `frag_move_addi_bsr_rts`: Short code fragment that copies d6 to a fixed memory address, then adds 364 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `update_and_format_numeric_string`: Checks two global bytes to decide whether to decrement one or both, or set the first to 59 and decrement the second; then, it calculates a value by multiplying the first byte by 100, adding the second byte, and performing three successive divisions by 1000, 64, and 10, calling another routine after each division before storing the final result as an ASCII character at the address in a0.
- `frag_addi_move_clr_swap_rts`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then clears d1, then swaps the halves of d1, then returns.
- `frag_move_moveq_bsr`: Short code fragment that copies 9 to a fixed memory address, then copies 33 to a fixed memory address, then loads 0 into d7, then copies a fixed memory address to d7, then calls another routine, then copies 280 to a fixed memory address, then copies 33 to a fixed memory address, then loads 0 into d7, then copies a fixed memory address to d7.
- `frag_divu_move_bsr_swap`: Short code fragment that divides d7 by 10 (unsigned), then copies d7 to d6, then calls another routine, then swaps the halves of d7, then copies d7 to d6.
- `frag_mulu_addi_move_bsr_rts`: Short code fragment that multiplies d6 by 14 (unsigned), then adds 364 to d6, then copies d6 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `setup_blitter_transfer`: Calls another routine, calculates a destination address, and writes several values to a global variable and a hardware register before calling another routine.
- `update_blitter_state`: Compares a global byte to 2, and if equal, clears it, calls another routine, and writes specific values to the blitter hardware registers before incrementing the global byte.
- `run_blitter_loop`: Loads pointers from a table, writes a value to a global variable, calls another routine, and then executes a loop that runs five times.
- `configure_blitter_loop`: Loads several pointers and constants into registers, calls another routine, and then executes a loop that performs blitter operations using a counter from a global variable.
- `run_blitter_with_offset`: Fetches a pointer from a table using a value from a global variable, calls another routine, and then executes a loop that performs blitter operations with a specific offset.
- `execute_dual_blitter_sequences`: Performs two separate sequences of blitter operations, where each sequence involves loading pointers from tables and executing a loop controlled by a global variable.
- `calculate_and_blit_scaled`: Calculates two offsets by multiplying a byte from a global variable by specific constants, then executes a loop to perform blitter operations using these calculated addresses.
- `execute_iterative_subroutine_calls`: Copies a pointer from a global variable to another global variable, then enters a loop that runs 5 times, calling frag_bsr_move_clr_rts in each iteration with specific values in d0, d2, and d4, and returns.
- `loop_data_processing_alt`: Copies a pointer from a global variable to another global variable, then enters a loop that runs 5 times, calling another routine in each iteration.
- `process_data_loop`: Loads a pointer from a global variable into a0, stores it in another global variable, and then executes a loop five times calling another routine with specific parameters and updating pointers.
- `execute_repeated_subroutine_call`: Loads a pointer from a global variable into a register, stores that pointer into another global variable, and then executes a loop four times calling frag_bsr_move_clr_rts with specific values in d0, d2, and d4 before returning.
- `execute_repeated_routine_call`: Loads a pointer from a global variable into a register, stores it in another global variable, and executes a loop four times calling frag_bsr_move_clr_rts with specific values in d0, d2, and d4.
- `process_data_loop_2`: Loads a pointer from a global variable into a0, stores it in another global variable, and then executes a loop five times calling another routine with specific parameters and updating pointers.
- `execute_repeated_routine_call_2`: Loads a pointer from a global variable and a local address into registers, then executes a loop four times calling another routine while incrementing the pointer in register a1 by 2058 and the pointer in register a0 by 30 each iteration.
- `execute_repeated_routine_calls`: Loads a pointer from a global variable into a1 and a relative address into a0, then executes a loop four times calling another routine with d1, d2, and d4 set to specific values, while incrementing the address in a0 and updating a1 with an offset.
- `execute_repeated_subroutine_calls`: Loads a pointer from a global variable into a1 and a relative address into a0, then executes a loop four times calling frag_bsr_move_clr_rts with d1, d2, and d4 set to specific values while incrementing the pointers in a0 and a1 by fixed offsets.
- `execute_repeated_subroutine_with_pointer`: Loads two pointers from global memory, sets up four registers with specific values, calls another routine, and then enters a loop that executes four times, incrementing the pointers by specific offsets during each iteration.
- `process_data_loop_3`: Loads a pointer from a global variable into a1, and then executes a loop five times calling another routine with specific parameters and updating pointers.
- `process_data_loop_4`: Loads two pointers from global variables into a1, and then executes a loop five times calling another routine with specific parameters and updating pointers.
- `update_state_table_indices`: Increments three separate counters, using their values as indices to fetch bytes from a table and update three other global variables.
- `update_global_counter`: Checks two global bytes; if both are zero, it fetches a byte from a table using a global index, doubles it, and adds it to a global counter while clamping the result between zero and 290.
- `adjust_counter_value`: Fetches a byte from a table using an index from a global variable, doubles it, and if a specific byte in another global variable is 2, adds this value to a counter (clamping at 290) or subtracts it from the counter (clamping at 0).
- `frag_lea_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 31 to d0, then copies the memory at a1 to the memory at a0, then adds 4 to a0, then adds 2 to a1, then loops back while counting down d0, then returns.
- `process_complex_state_logic`: Manages several state bytes and performs bitwise manipulations on 16-bit values in a table through nested loops, while also calling another routine to update a global word.
- `set_table_parameters`: Compares a byte in a global variable against 1, 2, or 3, and based on the result, writes two different longword pointers and two different word values to four specific global variables.
- `clear_and_fill_tables`: Clears several memory areas using loops, writes a sequence of constant values to a global structure, calls another routine, and then fills a memory area with a pattern using a loop.
- `init_music_sample_table`: Searches a byte table for the smallest value, then builds a pointer table by linking zeroed entries to sample start addresses indexed from a second table, sets bit 1 of a global variable, clears several global variables, and returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_hardware`: Increments a global byte, performs conditional checks to call another routine with various hardware register addresses, and updates DMA and audio registers using values from a table.
- `update_audio_and_dma_parameters`: Processes a command structure to update audio hardware registers, DMA control, and a pointer-based table of parameters.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `update_structure_parameter`: Processes a command byte from a structure in a6 to perform various arithmetic or bitwise operations on values at offsets 16 and 18 of that structure, and modifies the CIAA port A data register based on a bit in a byte at offset 3.
- `execute_sequential_calls_2`: Calls several routines in sequence, writing the value 65261 to a global variable after the first two calls and 65262 after the fourth call.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `call_close_library_3`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_blt_bit_map`: Library stub: loads its arguments and the graphics library base, calls BltBitMap and returns its result to the caller.
- `call_blt_template`: Wrapper that calls the graphics library function BltTemplate and returns its result to the caller.
- `call_clear_e_o_l`: Library stub: loads its arguments and the graphics library base, calls ClearEOL and returns its result to the caller.
- `call_clear_screen`: Library stub: loads its arguments and the graphics library base, calls ClearScreen and returns its result to the caller.
- `merge_data_blocks`: Iterates through a list of blocks, and if a block's value is less than or equal to a threshold, it copies a segment of data from one table to another, then copies an 11-byte segment from a second table to the first, and finally copies a segment from the destination back to the source.
- `frag_adda_dbra_rts`: Short code fragment that adds 12 to a1, then loops back while counting down d1, then returns.
- `frag_bsr_move_bclr_btst_bne_clr_bra`: Short code fragment that calls another routine, then copies 255 to a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 3 of a fixed memory address, then branches if the last result was not zero, then clears d7, then calls another routine, then copies 255 to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `loop_device_io`: Opens a device, performs an I/O operation, and closes the device, repeating the process in a loop if the operation returns a non-zero value and calling another routine.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `display_intuition_alert`: Opens a library, uses the returned pointer to call a function that provides a string, then calls a display alert routine with that string and a specific parameter, and finally closes the library.
