# Game 2503 (deliverance (1992)(21st century)(disk 1 of 3)[cr flt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02503). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906864 top-level bytes in 32 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 119 raw-word lines |
| Functions named and described | pass, 504 of 504 named (0 author symbols), 504 of 504 described (175 by rule, 180 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1080 of 1080 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7236 of 7236 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 6592 |
| code | 5334 |
| data | 885788 |
| padding | 6078 |
| unused | 3072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:Deliverance | 2 | 267 | 8 |
| Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:FairLight | 2 | 267 | 8 |
| Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 123 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 263 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 417 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 304 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 70 | 5 |
| Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:Deliverance#unpacked | 1 | 6530 | 403 |
| Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:FairLight#unpacked | 2 | 381 | 28 |

## Cases handled

- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_10: high-entropy data file (7.98 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_11: high-entropy data file (7.96 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_13: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_14: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_17: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_18: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_19: high-entropy data file (7.95 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_21: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_22: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_00: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_01: high-entropy data file (7.95 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_02: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_05: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_06: high-entropy data file (7.99 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_07: high-entropy data file (7.94 bits/byte), classified as packed data
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:DE_09: high-entropy data file (7.99 bits/byte), classified as packed data
- runtime segment an address: 91 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 252 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 108 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 147 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 47 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:Deliverance: crunched executable decrunched by XFDMaster (PowerPacker 4.0 (xfd), 18196 -> 32024 bytes), 13 of 14 windows confirmed in reference RAM: recovered as a hunk executable
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:FairLight: crunched executable decrunched by XFDMaster (PowerPacker 4.0 (xfd), 20056 -> 49392 bytes), 11 of 12 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 branch displacement, 1 immediate
- deliverance (1992)(21st century)(disk 1 of 3)[cr flt]/Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:Deliverance: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- `configure_hardware_and_copy_data` (runtime segment an address): Sets specific values in hardware registers and global variables before entering a loop that writes incrementing values to a memory range. Kind: disk hardware/track check. Pass path: the branch at an address (after bne.b).
- `read_drive_status_bits` (runtime segment an address): Polls a CIA status register for 32 samples, accumulating the bits into a mask, and records a result byte; it repeats until the returned code equals one. Kind: Disk hardware status check (CIAB_PRB read via read_drive_status_bits). Pass path: The routine reads the drive status bits (CIAB_PRB) in a loop, then u6__sub_0368() returns a value; the check passes when (short)uVar1 == 1, which exits the do/while loop and stores bVar2 / 1 at (unaff_A4 + 8)..
- `format_and_poll` (Deliverance#unpacked): Formats a number from a global variable as two decimal digits in a text buffer, then polls CIA-B port bits and runs helper routines, comparing the text against a stored string and copying data into a buffer when a match is found. Kind: disk hardware check. Pass path: the branch where CIAB_PRB is checked and the loop continues without triggering the sabotage path at DAT_00000290 == '\0'.
- `read_and_verify_disk_sector_2` (Deliverance#unpacked): Sets up disk read parameters through custom chip registers, waits for interrupt, scans raw track buffer for sync word, copies sector data and verifies checksum. Kind: disk hardware sync check. Pass path: The routine returns normally (no jump to failure path) when the checksum matches and the sync pattern is verified correctly..
- `process_input_data` (Deliverance#unpacked): Processes input data from a memory buffer, performs bitwise operations on memory locations, and stores results in a global variable. Kind: disk hardware check. Pass path: The routine sets bit 0 of *(byte *)(unaff_A4 + 8) upon successful completion, indicating a pass through the hardware check (likely involving CIAB_PRB)..
- `configure_hardware_and_copy_data_2` (FairLight#unpacked): Sets specific values in hardware registers and global variables before entering a loop that writes incrementing values to a memory range. Kind: disk hardware check. Pass path: The routine configures hardware and performs operations on CIAB_PRB, likely checking for specific hardware state or presence of a disk. The call to `u9__sub_0_06AC()` and the setup of custom registers suggest this is part of a disk verifica.
- `initialize_dma_and_audio_channels` (FairLight#unpacked): Writes the DMA and interrupt control registers, the CIA B port registers and the audio-channel registers, then waits for the vertical beam position counter to reach a threshold. Kind: disk hardware check. Pass path: The routine initializes DMA and audio channels, manipulates CIAB_PRB (port B) to set up hardware state, and configures timers and audio DMA channels. If the check passes, it continues execution normally without branching to a sabotage path .

## Functions


### Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:Deliverance

- `load_amiga_hunk_file`: Parses AmigaDOS hunk records for code, data, uninitialised data and 32-bit relocation entries, allocating memory for each section through exec, copying its contents, applying relocation offsets and freeing the scratch buffer.
- `spin_delay_counter`: Busy-waits by decrementing a 16-bit counter until it passes zero, with no other calls.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decrunch_backward_bitstream`: Unpacks a compressed block by reading bits from a stream, copying literal bytes and back-references backwards from the end of the output buffer until the output pointer reaches the start.
- `check_shifted_flag`: The routine tests whether a shifted version of a global variable is non-zero and returns early if it is; otherwise it returns.
- `tiny_sub`: Small routine of 1 instruction that subtracts d4 from d0.
- `shift_multiword_bit_buffer`: Shifts a multiword bit buffer across data registers using the extend flag, pulling bits from the preceding longword as needed, for a number of steps held in a counter.
- `raise_trap_invalidate_cache`: Raises a trap with exception number 6 and then invalidates a range of cache lines starting at a given address.

### Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:FairLight

- `decrunch_and_relocate`: Processes a compressed bitstream, unpacking literal bytes and back-references into a buffer while tracking positions and sizes.
- `decrement_register_loop`: Counts down a register from a starting value to zero using a loop that decrements it each iteration.
- `empty_return_routine`: An empty routine that returns immediately without performing any operation.
- `copy_bytes_backward_loop`: Reads a length value, branches when it is non-zero, and then copies blocks of bytes backward through a pointer while tracking a flag.
- `check_shifted_flag_2`: The routine tests whether a shifted version of a global variable is non-zero and returns early if it is; otherwise it returns.
- `shift_multiword_bit_buffer_2`: Shifts a multiword bit buffer across data registers using the extend flag, pulling bits from the preceding longword as needed for a given count.
- `consume_bits_from_buffer`: Consumes a number of bits from a multiword bit buffer and packs them into an accumulator register, refilling the buffer from a preceding longword when it runs empty.
- `install_bitstream_trap`: Executes a trap instruction that is used as a jump vector by the caller's bitstream decoder.

### Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_then_trap_zero`: Calls another routine, stores a fixed constant into a global variable, then executes trap zero and returns zero.
- `wait_for_hardware_flag`: It polls a bit in a global variable until it becomes set, then executes a sequence of other routines and loops.
- `configure_hardware_and_copy_data`: Sets specific values in hardware registers and global variables before entering a loop that writes incrementing values to a memory range.
- `update_memory_values`: Writes several specific values to a memory block pointed to by a register.
- `check_and_increment_byte`: Checks a byte at an offset; if it is negative one, it increments a global variable and loops until the byte is zero.
- `check_byte_and_decrement_memory`: Checks a byte at an offset and, if it is not negative one, decrements a word at a memory location relative to the program counter.
- `clear_memory_range`: Fills a range of memory starting at a specific address with zeros using a loop.
- `copy_data_from_table`: Reads a sequence of bytes from a global variable to determine how many bytes to copy from a table into a destination memory range.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_global_and_trap`: Stores a pointer to the current routine in a global variable and executes a trap instruction.
- `process_a5_state_loops_2`: Sets a byte and a word at fixed offsets in a structure addressed by a5 and runs nested polling loops that wait for those bytes to change, calling other routines during each wait.
- `toggle_flag_and_update_table`: Toggles a flag word; when it becomes zero, it advances a counter by two and writes a shared value into four table entries spaced sixteen bytes apart.
- `toggle_flag_and_fill_buffer`: Toggles a flag word; when it becomes zero and a countdown word stays non-negative after subtracting two, it writes a shared value into four table entries spaced sixteen bytes apart.
- `split_nibbles_into_table`: Calls a routine 32 times, then iterates over a table of 32 words, splitting each word into four-bit nibbles and storing them with their negated values into a destination structure.
- `find_max_nibble_value`: Scans the four nibbles of a 16-bit word and keeps the largest one in an accumulator register.
- `update_timer_table_entries`: Decrements a countdown at a fixed offset in the a5 structure and, when it reaches zero, resets it to four and walks 32 timer records, decrementing each active count and otherwise comparing a masked value against a stored word and updating that word.
- `decrement_and_reset_table`: Decrements a countdown at a fixed offset in the a5 structure and, when it reaches zero, resets it to four and walks 32 words, subtracting one from each nonzero 4-bit field in the high, middle and low positions.
- `initialize_dma_and_copper`: Saves the custom chip state, disables interrupts and DMA, configures the CIA control registers, polls the raster position until a set line is reached, writes audio channel setup entries, and re-enables DMA.
- `build_register_value_table`: Fills a table with four groups of paired words holding incrementing register-style values and the high and low halves of a fixed address, then writes 80 words of incrementing values interleaved with zeros.
- `restore_dma_and_interrupt_state`: Disables DMA and interrupt enables through the custom registers, restores saved values from globals, sets two global flags, then re-enables DMA by writing a fixed value.
- `store_pointer_and_word_fields`: Copies a longword from one structure into a pointer field of another and stores a word value in a second field.
- `set_intreq_values`: Writes two constant byte values to global variables that stand in for the interrupt request register.
- `set_cia_intreq_bits`: Writes two constant values to global variables that stand in for the CIA and interrupt request registers, then returns.
- `stub_unrecovered_short_routine`: Decompilation timed out, and the listed facts give only a five-instruction size and one caller, so no behaviour is recovered.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_then_loop_forever`: Disables interrupts and DMA, installs a trap handler, clears a low-memory table, waits for an interrupt request bit, runs a long sequence of helper calls that configure the hardware, then loops forever.
- `initialize_hardware_setup_sequence`: Clears a low-memory table, runs a trap, waits for an interrupt request bit, then makes a long sequence of helper calls that configure the hardware before looping forever.
- `clear_global_state`: Writes zero to a global variable five times and returns.
- `set_flag_and_table_byte`: Writes a constant byte to a global variable, then stores a byte derived from its sign into a table at an offset given by the low seven bits of that variable.
- `decode_joystick_port_movement`: Reads the joystick port movement register into a global, converts its bits with a Gray-code style step and a sign-extended shift and mask sequence, and stores the resulting direction value.
- `read_joy0dat_and_accumulate`: Reads the mouse port movement register, splits it into low and high bytes, passes each through a helper, accumulates the results into a global, and returns the sum in both halves of a 64-bit value.
- `wrap_short_difference`: Subtracts one short value from another and wraps a difference outside the range around plus or minus 126 by adding or subtracting 256, then returns the wrapped value.
- `read_keyboard_serial_code`: When the serial data interrupt flag is clear, reads a keyboard serial byte, decodes it through a table into state bits, and acknowledges the interrupt; otherwise it calls a handler through a stored pointer.
- `loop_forever_stub`: Loops forever without doing anything, so it is an idle loop rather than a recovered function.
- `stub_infinite_idle_loop`: The recovered listing is only an infinite do-nothing loop, even though the listed facts show 244 instructions that touch the colour, interrupt and raster registers, so no further body is recovered.
- `clear_zero_longword_block`: Writes zero to a block of 186 longwords starting at a fixed low-memory address, one entry at a time.
- `configure_blitter_registers`: Writes specific values to several hardware registers at fixed offsets of the custom hardware base, configuring blitter operation parameters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_no_op_stub`: Returns without doing anything, so it is a no-op stub.
- `format_digits_and_poll_ports`: Formats a number from a global variable as two decimal digits in a text buffer, then runs a polling loop over CIA-B port bits and small helper routines, comparing text against a stored string and copying a record into a buffer.
- `modify_byte_flags`: Reads a byte from a memory location, sets its high bits, clears a subset of them, and sets another group of bits in sequence.
- `noop_four_instructions`: This routine contains four instructions that execute and then return without performing any observable action on memory, registers, or hardware.
- `read_and_verify_disk_sector`: Sets up a disk read through the custom chip registers, scans the raw track buffer for the MFM sync word, copies the sector data and checks it against a checksum made from alternate bits, returning when the check passes.
- `return_immediately`: It executes five instructions and then returns without modifying any data or calling anything.
- `step_drive_head_to_track`: Compares a stored track position with a new one and steps the disk head that many times in the matching direction, updating the drive control flags before and after the steps.
- `select_drive_and_wait_ready`: Clears and sets drive select bits in a CIA port register, writes values to CIA timer and control registers, then waits until the status bits for drive ready and index settle.
- `start_drive_motor_and_count`: Clears and sets control bits on a drive port, increments a step counter, writes control values to CIA registers, and waits until a status bit clears.
- `write_drive_control_and_wait`: Writes zero and then the input byte to CIA port registers at fixed offsets, sets a control register to a fixed value, and waits until its busy bit clears.
- `read_drive_status_bits`: Polls a CIA status register for 32 samples, accumulating the bits into a mask, and records a result byte; it repeats until the returned code equals one.
- `update_drive_port_bits`: Clears one bit of a port byte selected by a register value, sets the low three bits, then clears a second bit chosen from the same value plus three.
- `set_drive_port_bits`: Sets three bits of a port byte and clears one bit chosen from a register value plus three.
- `set_drive_status_bits`: Sets the bit selected by a register value in a byte twice, calls another routine, then sets three low bits in a second byte.
- `tiny_ori_rts`: Small routine of 2 instructions that merges 120 into (a0), then returns.
- `stub_unrecovered_fifteen_instructions`: Decompilation timed out, and the listed facts give only a fifteen-instruction size and one call into another routine, so no behaviour is recovered.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_colour_and_dma_registers`: Decompilation timed out; the listed facts show it writes the background colour register and the DMA and interrupt enable registers, with one call into another routine.
- `configure_beam_control_register`: Decompilation timed out; the listed facts show it writes the beam control register and makes one call into another routine.
- `stub_unrecovered_seven_instructions`: Decompilation timed out, and the listed facts give only a seven-instruction size and one call into another routine, so no behaviour is recovered.
- `stub_unrecovered_four_instructions`: Decompilation timed out, and the listed facts give only a four-instruction size and one call into another routine, so no behaviour is recovered.
- `stub_unrecovered_seven_instructions_2`: Decompilation timed out, and the listed facts give only a seven-instruction size and one caller, so no behaviour is recovered.

### Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:Deliverance#unpacked

- `calculate_and_set_register`: Performs bitwise operations on values from a table, and if certain conditions are met, writes a value to a hardware register and calls another routine.
- `copy_table_and_jump`: Disables interrupts, clears a memory location using a loop, checks a byte at an offset from a pointer, and if not equal to 50, copies 8192 words from a source to a destination before jumping to a location at offset 256.
- `copy_table_entries_to_memory`: Copies 7778 longwords from a table to a destination memory location pointed to by a4, then sets d4 to the value of a4 and branches to another routine.
- `update_table_entry`: Adds a value from a register to an element in a table and reads the next value from a buffer into the register, then branches back if the value is positive.
- `update_table_values_2`: Processes a loop of data updates in a table, adding values from registers and performing arithmetic operations on array elements.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `read_joy0dat_and_accumulate_2`: Reads the mouse port movement register, splits it into low and high bytes, passes each through a helper routine, accumulates the results into a global variable, and returns the sum in both halves of a 64-bit value.
- `normalize_word_value`: Subtracts a word value from another word register, branches if positive, compares the result with negative 127, branches if greater, adds 256 to the result before branching.
- `validate_range`: Compares a word value with 127 and branches if less than, then subtracts 256 from the value before returning.
- `execute_function_pointer_2`: Sets a word value in memory, checks if a global variable contains a positive value, and calls the function pointed to by that variable if it.
- `update_global_byte`: Reads a byte from a table using a register value as an index, combines it with another byte through bitwise operations, and stores the result in a global variable.
- `execute_function_pointer`: Sets a word value in memory, checks if a global variable contains a positive value, and calls the function pointed to by that variable if it does.
- `clear_interrupts_and_loop`: Clears all interrupt requests and enables all interrupts, then enters an infinite loop that continuously writes a fixed value to a color register.
- `clear_interrupts`: Writes a word value to multiple hardware registers related to interrupts and color settings, then enters an infinite loop.
- `initialize_rendering_data`: Initializes rendering parameters by processing input values and storing them in a global structure, then enters a loop that updates pointers and handles conditional logic based on a status flag.
- `process_bit_operations`: Performs bitwise AND and OR operations on memory locations based on shifting and conditional logic derived from data in global tables.
- `update_counter_and_process_data`: Updates a counter in a global variable, performs bit operations on memory locations, and processes data from tables with conditional logic.
- `update_and_process_data`: Updates a counter, performs bit operations on memory locations, and processes data from global tables with conditional logic.
- `decrement_and_process`: Increments a counter, decrements values in global data structures, and performs bit operations on memory locations based on shifting and conditional logic.
- `setup_blitter_parameters`: Configures blitter registers for bit block transfer operations using input values, then performs a loop of blitter operations until a counter reaches zero.
- `execute_blitter_setup`: Calls another routine and then calls a second routine with specific values in registers d0 through d4.
- `perform_blitter_transfers`: Calls a routine with specific register values, calculates an offset into a table using a value from a global variable, and then calls the same routine again with different register parameters.
- `copy_memory_block`: Copies 68 longwords from the memory location pointed to by a0 to the memory location pointed to by a1 using a series of longword move operations.
- `validate_and_process_memory`: Loads an address from a global variable into a register, tests a byte value at an offset, branches if the value is zero, performs arithmetic operations on registers, and calls another routine with multiple parameters.
- `update_memory_structure`: Copies data between memory locations, performs arithmetic operations on a value from the source structure, calculates an offset using division, and modifies specific memory locations at that offset.
- `initialize_game_object`: Clears specific global variables, calls another routine to insert a node into a list, stores register values into specific structure offsets, and initializes various fields of a data structure with predefined values.
- `update_and_validate`: Reads values from global variables, performs arithmetic operations including subtraction and multiplication by two, checks conditions against thresholds, and updates a global variable with either a fixed value or a negated result based on comparison outcomes.
- `negate_and_read`: Negates a value from memory using an offset from a register and stores the result in another register.
- `validate_value_range`: Compares a value with negative 1024 and branches if greater, then sets the value to negative 240 before continuing.
- `validate_and_update_values`: Negates a value from memory, stores it, performs conditional arithmetic operations on global variables, compares values with thresholds, and updates memory locations based on comparison results.
- `load_and_negate_value`: Loads a 16-bit value from memory using an offset from a register, negates that value, and branches unconditionally to another location.
- `validate_and_limit_value`: Compares a 32-bit value with a fixed negative constant, branches if the value is greater, loads another fixed constant into the register, and branches unconditionally to another location.
- `negate_and_store`: Negates a 16-bit value in a register, uses it as an offset to read from a memory location, and stores the result into a global variable.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls process_collision_data, then calls set_collision_flag_and_jump.
- `set_collision_flag_and_jump`: Sets a 16-bit value at offset 18 of a structure to 64, then performs a bit test on a register and conditionally jumps to an address from a table, otherwise it initializes several fields in the structure and sets a pointer to another routine.
- `frag_move_rts`: Short code fragment that copies 2560 to a fixed memory address, then copies 1280 to a fixed memory address, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code (9 times in a row).
- `frag_lea_bsr_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls process_collision_boundaries_2, then calls process_collision_data.
- `process_collision_boundaries_2`: Sets a word value at offset 18 of a structure to 64, then calls another routine and performs a bit test on a register.
- `frag_move_rts_2`: Short code fragment that copies 2560 to a fixed memory address, then copies 1280 to a fixed memory address, then returns.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `jump_table_dispatch`: Contains a series of unconditional branch instructions that jump to various code locations, effectively implementing a jump table for dispatching execution flow.
- `frag_move_lea_bsr_bra`: Short code fragment that copies 1600 to a fixed memory address, then copies 1280 to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls process_collision_data, then jumps to another point in the code.
- `update_position_and_check`: Updates a position and checks if a specific value equals ten or thirty-six, branching to different locations based on the comparison results.
- `frag_move_jmp_2`: Short code fragment that copies a fixed memory address to d0, then jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_move_lea_bsr_bra_2`: Short code fragment that copies 3520 to a fixed memory address, then copies 1280 to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls process_collision_data, then jumps to another point in the code.
- `update_position_and_check_2`: Updates a position and checks if a specific value equals ten or thirty-six, branching to different locations based on the comparison results, then performs additional processing.
- `frag_move_jmp_3`: Short code fragment that copies a fixed memory address to d0, then jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_move_lea`: Short code fragment that jumps to another point in the code (2 times in a row), then copies 2560 to a fixed memory address, then copies 1280 to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `initialize_structure_data_2`: Clears a 16-bit counter in a global variable and sets bit 3 of the status byte at offset 34 of the structure in a6, then returns.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_bsr_bmi_rts`: Short code fragment that calls another routine, then branches if the last result was negative, then returns.
- `frag_move_lea_bra`: Short code fragment that copies 2560 to a fixed memory address, then copies 1280 to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `initialize_structure_data`: Initializes structure data by clearing specific memory locations, setting global variables, and preparing pointers for further processing.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_move_jmp_4`: Short code fragment that copies 5844 to the memory at an offset from a6, then copies a fixed memory address to d0, then jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_clr_move_lea_bsr_bra`: Short code fragment that clears a fixed memory address, then copies 2560 to a fixed memory address, then copies an address to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls frag_bsr_bmi_rts_move_lea, then jumps to another point in the code.
- `frag_bsr_bmi_rts_move_lea`: Short code fragment that calls another routine, then branches if the last result was negative, then returns, then copies 2560 to a fixed memory address, then copies an address to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls another routine.
- `frag_move_lea_bsr`: Short code fragment that copies 2560 to a fixed memory address, then copies an address to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls reset_collision_data.
- `reset_collision_data`: Sets a word value at offset 18 of a structure to 64, then calls another routine and performs a bit test on a register.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `jump_to_address`: Performs a series of unconditional jumps to different memory addresses and returns immediately.
- `frag_clr_move_lea_bsr_bra_2`: Short code fragment that clears a fixed memory address, then copies 2560 to a fixed memory address, then copies an address to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls load_collision_data, then jumps to another point in the code.
- `load_collision_data`: Loads two 32-bit values into global variables at offsets 1266 and 1270, then calls another routine with pointers to data at offsets 4094 and 0.
- `initialize_structure`: Sets a word value at offset 18 of a structure to 64, then calls another routine and performs a bit test on a register.
- `frag_move_lea_bra_2`: Short code fragment that copies 2560 to a fixed memory address, then copies 1280 to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_bsr_bmi_rts_2`: Short code fragment that calls another routine, then branches if the last result was negative, then returns.
- `frag_move_lea_bra_3`: Short code fragment that copies 2560 to a fixed memory address, then copies 1280 to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_bsr_bmi_rts_3`: Short code fragment that calls another routine, then branches if the last result was negative, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `adjust_position_and_velocity`: Updates position and velocity values based on input conditions and bit tests, then stores the modified values back to the structure.
- `adjust_velocity_limit`: Compares a word register with constant 192 and branches if less.
- `frag_btst_beq_cmp_bge_addi_bra`: Short code fragment that tests bit 2 of d2, then branches if the last result was zero, then compares d6 with 96, then branches if the comparison was greater or equal, then adds 16 to d6, then jumps to another point in the code.
- `adjust_and_compare_values`: Tests a word register for zero and positive values, adjusts another register accordingly, and performs comparisons with specific constants before branching.
- `frag_btst_beq_cmp_bge_addq_bra`: Short code fragment that tests bit 0 of d2, then branches if the last result was zero, then compares d7 with 56, then branches if the comparison was greater or equal, then adds 8 to d7, then jumps to another point in the code.
- `frag_tst_beq_bgt_addi_subq_movem_add_rt`: Short code fragment that tests d7, then branches if the last result was zero, then branches if the comparison was greater, then adds 16 to d7, then subtracts 8 from d7, then copies several registers to or from memory, then adds d0 to d7, then copies several registers to or from memory, then returns.
- `frag_clr_lea_bra`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `process_collision_data_3`: Calculates collision boundaries using coordinate and offset data, performs bitwise operations on memory locations to determine collision status, and updates position coordinates based on the results.
- `frag_moveq_bsr_bra`: Short code fragment that loads 2 into d0, then loads 0 into d1, then loads 48 into d2, then loads 8 into d3, then calls another routine, then jumps to another point in the code.
- `frag_clr_lea_bra_2`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `process_collision_data_5`: Calls several routines related to position adjustment, collision processing, and coordinate calculation, then checks specific bit flags in memory before returning.
- `frag_moveq_bsr_bra_2`: Short code fragment that loads 2 into d0, then loads 0 into d1, then loads 48 into d2, then loads 8 into d3, then calls another routine, then jumps to another point in the code.
- `calculate_collision_coordinates`: Performs bitwise operations on a byte value from memory, then calculates coordinate values using arithmetic and shifts.
- `calculate_and_store_coordinates`: Calculates coordinate values using bit operations and arithmetic, stores results in memory locations, then calls a table update routine.
- `frag_move_jmp`: Short code fragment that copies a fixed memory address to d0, then jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `process_collision_data_4`: Processes collision data by loading values from memory, performing arithmetic operations, and checking bits in memory locations before returning.
- `frag_move_rts_3`: Short code fragment that copies 1280 to a fixed memory address, then returns.
- `update_collision_position`: Stores a long value in memory location at offset 1270, calls another routine, tests a word register for zero, and branches if zero.
- `process_collision_reverse`: Stores a long value in memory location at offset 1270, calls another routine, tests a word register for zero, and branches if zero.
- `frag_bsr_subi_subq_beq_bra`: Short code fragment that calls another routine, then subtracts 48 from the memory at an offset from a6, then subtracts 1 from d7, then branches if the last result was zero, then jumps to another point in the code.
- `execute_conditional_initialization_2`: Calls three different routines, checks bit 4 of a byte at offset 39 of a global variable, and if bit 4 is not set, it clears a 16-bit value.
- `frag_addq_btst_bne_rts`: Short code fragment that adds 4 to a7, then tests bit 3 of a fixed memory address, then branches if the last result was not zero, then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_moveq_bsr_clr_move_lea_bra`: Short code fragment that loads 4 into d0, then loads 10 into d1, then loads 43 into d2, then loads 8 into d3, then calls initialize_structure_data_3, then clears the memory at an offset from a6, then copies 65296 to the memory at an offset from a6, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `initialize_and_check_condition`: Calls an initialization routine, checks a condition based on a memory value, and branches to different locations depending on the result of that check.
- `execute_conditional_initialization`: Calls three different routines, checks bit 4 of a byte at offset 39 of a global variable, and if bit 4 is not set, it clears a 16-bit value at offset 130 of a structure in a6, sets four registers to specific values, calls another routine, writes a 32-bit value to offset 56 of a structure in a6, and then calls a final routine.
- `frag_moveq_bsr_move`: Short code fragment that loads 4 into d0, then loads 10 into d1, then loads 43 into d2, then loads 8 into d3, then calls process_collision_data, then copies 7518 to the memory at an offset from a6, then calls toggle_and_process.
- `initialize_structure_data_3`: Clears specific 16-bit fields in a structure, sets a pointer to a table, and initializes several values including a global variable.
- `frag_clr_lea_bra_3`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_moveq_bsr_clr_move_lea_bra_2`: Short code fragment that loads 4 into d0, then loads 10 into d1, then loads 43 into d2, then loads 8 into d3, then calls reset_collision_flags, then clears the memory at an offset from a6, then copies 65296 to the memory at an offset from a6, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `initialize_and_validate`: Calls an initialization routine, validates a condition using a memory value, and branches to different locations based on the validation result.
- `update_structure_from_table_2`: Copies the next byte from the buffer in a0 to the keyboard queue and calls the queue handler when the byte is the end marker.
- `reset_collision_flags`: Clears two 16-bit fields in a structure and initializes a table pointer, then performs collision processing and updates position data based on bitwise operations with grid-based memory locations.
- `initialize_collision_structure`: Calls position data update routine, processes collision data, tests a byte value at offset 77 from a6, and branches based on the result.
- `update_collision_data_5`: Loads collision boundary coordinates from a table using a counter value, updates position data in a structure, and sets specific flags and values based on the loaded data.
- `update_collision_data_4`: Loads collision boundary coordinates from a table using a counter value, updates position data in a structure, and sets specific flags and values based on the counter result.
- `process_collision_boundaries`: Calculates collision boundaries using coordinate and offset data, performs bitwise operations on memory locations to determine collision status.
- `frag_moveq_bsr_move_lea_bra`: Short code fragment that loads 7 into d0, then loads 10 into d1, then loads 42 into d2, then loads 13 into d3, then calls initialize_collision_data, then copies 2 to the memory at an offset from a6, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls process_collision_data, then jumps to another point in the code.
- `initialize_collision_data`: Initializes collision-related data by setting up position coordinates and collision boundaries.
- `frag_moveq_bsr_move_lea_bra_2`: Short code fragment that loads 7 into d0, then loads 10 into d1, then loads 42 into d2, then loads 13 into d3, then calls process_collision_data, then copies 2 to the memory at an offset from a6, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls toggle_and_process, then jumps to another point in the code.
- `update_position_and_collision`: Updates position coordinates and performs collision testing with a grid-based structure using bitwise operations.
- `setup_collision_node`: Initializes collision node data by setting various fields in memory, updates linked list pointers, and calls a table update routine with specific parameters.
- `update_collision_bounds`: Calculates collision boundaries using coordinate and offset data, performs bitwise operations on memory locations to determine collision status, and stores updated position data.
- `frag_movea_bsr_bra`: Short code fragment that copies a fixed memory address to a0, then calls frag_bsr_subq_bgt_clr_rts, then jumps to another point in the code.
- `initialize_object_data`: Sets up object data fields including a counter, status flags, and position coordinates, then updates a global linked list and calls another routine to process structure data.
- `process_collision_data_2`: Calculates collision boundaries using coordinate and offset data, performs bitwise operations on memory locations to determine collision status.
- `frag_movea_bsr_bra_2`: Short code fragment that copies a fixed memory address to a0, then calls frag_bsr_subq_bgt_clr_rts, then jumps to another point in the code.
- `branch_on_byte_test`: Loads a pointer from a global variable into a3, checks if the byte at offset 33 of that pointer is zero, and otherwise calls another routine.
- `test_and_clear_global`: Loads a pointer from a global variable into a3, checks if the byte at offset 33 is zero, and otherwise calls another routine; it also decrements a byte at a global address and clears a global word if the result is not greater than zero.
- `frag_subq_bgt_clr_bra_movea`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the comparison was greater, then clears a fixed memory address, then jumps to another point in the code, then copies a6 to a0.
- `frag_bsr_subq_bgt_clr_rts`: Short code fragment that calls another routine, then subtracts 1 from a fixed memory address, then branches if the comparison was greater, then clears a fixed memory address, then returns.
- `frag_movea_move_andi_beq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then masks d0 with 16, then branches if the last result was zero, then jumps to another point in the code.
- `frag_movea_move_andi_beq_bra_2`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then masks d0 with 16, then branches if the last result was zero, then jumps to another point in the code.
- `initialize_new_node`: Calls another routine, updates a global variable, and populates a structure pointed to by a0 with specific 8-bit and 16-bit values at various offsets.
- `allocate_structure_entry_2`: Allocates a structure entry by setting up initial values for various fields including counters, flags, and pointers in the allocated structure.
- `process_collision_boundaries_3`: Processes collision boundaries by loading values from memory, performing arithmetic operations, and updating memory locations based on comparison results.
- `store_structure_data_2_2`: Copies memory locations, performs arithmetic operations on coordinates, and updates global variables with calculated values.
- `frag_clr_lea_move_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then returns.
- `clear_flag_and_set_status`: Clears a byte at offset 520 in a global variable and sets bit 3 of the status byte at offset 34 of a structure.
- `frag_clr_bsr_lea_move_rts`: Short code fragment that clears a fixed memory address, then calls clear_flag_and_set_status, then loads the address of a fixed memory address into a0, then copies 34752 to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `frag_sf_bsr_lea_move_clr_rts`: Short code fragment that clears a fixed memory address, then calls clear_flag_and_set_status, then loads the address of a fixed memory address into a0, then copies 34752 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `initialize_tables`: Clears a 16-bit global variable, calls another routine, and then uses two loops to copy data from one table to another and populate a third table with calculated 32-bit values.
- `setup_display_tables`: Sets up display tables by copying data from source locations to destination locations, initializes DMA and coprocessor registers, and handles conditional initialization based on a global variable's state.
- `initialize_dma_channels`: Clears word values at specific offsets in two memory regions, writes control words to custom hardware registers, and calls another routine to set a flag and status byte.
- `process_vertex_data`: Reads vertex data from two memory locations, extracts and shifts nibble values, stores them in corresponding memory regions, and processes multiple data sets using a loop.
- `update_texture_coordinates`: Copies a pointer value to a global variable, writes fixed values to other global variables, extracts and shifts nibble values from input data, and stores them in memory regions.
- `update_collision_data_6`: Decrements a counter and processes vertex data from two memory locations, performs arithmetic operations on coordinates, and updates memory regions with calculated values.
- `update_table_values`: Decrements a 16-bit global counter and, if non-zero, processes data from two tables by performing subtractions and updates a third table with adjusted values based on borrow conditions.
- `frag_bsr_bne_rts`: Short code fragment that calls clear_flag_and_set_status, then calls another routine, then calls update_table_values, then branches if the last result was not zero, then returns.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_bra_6`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_movea_moveq_clr_addq_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then loads 31 into d1, then clears the memory at an offset from a0, then clears the memory at an offset from a1, then adds 4 to a0, then adds 4 to a1, then loops back while counting down d1, then returns.
- `frag_movea_lea_bra`: Short code fragment that copies a fixed memory address to a0, then loads the address of the memory at an offset from a0 into a0, then copies a fixed memory address to a1, then jumps to another point in the code.
- `frag_move_rts_4`: Short code fragment that copies 15 to a fixed memory address, then copies 256 to a fixed memory address, then copies 16 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_bsr_move_bne_rts`: Short code fragment that calls clear_flag_and_set_status, then copies 15 to a fixed memory address, then copies 65280 to a fixed memory address, then copies 65520 to a fixed memory address, then copies 65535 to a fixed memory address, then calls another routine (2 times in a row), then branches if the last result was not zero, then returns.
- `fill_memory_with_zeros`: Writes zero values to a sequence of memory locations by looping 5119 times and incrementing a pointer by 10 each iteration.
- `initialize_rendering_params`: Sets up rendering parameters based on configuration data, calculates offsets for graphics buffers, and configures bit block transfer settings including source and destination modulo values.
- `update_render_parameters`: Updates rendering parameters based on global variables, stores calculated values into two memory locations, and configures custom hardware registers for bitmap operations.
- `clamp_and_accumulate_2`: Clamps a 16-bit value in a global variable between -112 and 0, then accumulates it with another global variable while updating multiple rendering parameters.
- `clamp_and_accumulate`: Clamps a 16-bit value in a global variable between -112 and 0, then accumulates it with another global variable while updating multiple rendering-related parameters.
- `update_globals_and_branch`: Reads and modifies multiple global variables based on conditional comparisons, updates memory locations with values from other global variables, and performs arithmetic operations including subtraction and bit shifts before branching to different code paths.
- `update_global_variables`: Performs arithmetic operations on global variables, updates memory locations with computed values based on conditional checks, and initializes several global variables with specific values.
- `initialize_registers_and_flags`: Initializes various global variables with different values based on conditional checks, performs bit operations, and updates multiple memory locations with computed results.
- `initialize_rendering_2`: Sets up rendering parameters based on a condition, updates pointers to graphics data structures, and configures multiple rendering stages with specific offsets and values.
- `initialize_rendering`: Sets up rendering parameters based on a condition, updates pointers to graphics data structures, and configures multiple rendering stages with specific offsets and data transfers.
- `initialize_rendering_3`: Sets up rendering parameters based on a condition, updates pointer values in a structure with address register contents, and continues updating until specific bit conditions are met.
- `update_pointer_with_condition_2_2`: Updates pointer values in a structure with address register contents, sets flags, and continues updating until specific bit conditions are met.
- `update_pointer_with_condition_2`: Updates pointer values in a structure with address register contents, sets flags, and continues updating until specific bit conditions are met, then performs conditional operations on array elements.
- `update_pointer_with_condition`: Updates a pointer in a structure with the value of an address register, sets a flag to 1, and continues updating until a specific bit condition is met.
- `update_timer_values`: Saves registers to stack, reads two-word values from a global variable, performs arithmetic operations including shifts and additions, writes results back to the same global variable, and restores registers.
- `initialize_linked_list`: Sets up a linked list structure by updating pointers in a loop that runs 60 times, then updates global pointers and clears a 16-bit value at a specific location.
- `setup_and_branch`: Loads an address into an address register and branches to another routine without making a function call.
- `process_function_pointer_chain`: Processes a chain of function pointers stored in memory by calling each function until reaching a null pointer, then returns to the previous stack frame.
- `allocate_structure_entry`: Checks if a counter at a global location is less than 60, and if so, performs linked list operations to insert a new structure entry, initializes its fields with zeros, and sets a flag byte.
- `insert_into_list_3`: Performs a linked list insertion by updating pointers between structures when a counter value is less than 60.
- `remove_node_from_list`: Removes a node from a linked list structure when the list count is less than 60, initializes node fields with zero values, and sets a flag byte to 255.
- `insert_node_into_linked_list`: Checks if a global counter is less than sixty; if so, it performs a circular linked list insertion by updating pointers between a new structure and existing nodes, increments the counter, clears fifty-three words in the new structure starting at offset eight, and sets a byte at offset twenty-nine to twenty-nine.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (movea.l) and then falls through into the code that follows, with no return of its own.
- `manage_linked_list_entry`: Manages a linked list entry by setting up pointers between structures, updating global variables with new values, and decrementing a counter before returning.
- `decrement_and_reset_counter`: Checks a 16-bit value at offset 70 of structure in a6, decrements it if positive, resets another 16-bit value at offset 66 if counter reaches zero, and updates a 32-bit value.
- `update_linked_list_entry`: Calls another routine to remove a node from a list, sets a byte at offset 28 of structure in a0, copies word values from memory region a2 to structure in a0, and updates multiple pointers and coordinates.
- `frag_movea_bsr_beq_sf_bra`: Short code fragment that copies the memory at an offset from a6 to a2, then calls check_range_conditions, then branches if the last result was zero, then clears the memory at an offset from a2, then copies a6 to a0, then jumps to another point in the code.
- `update_timer_and_reset_value`: Decrements a 16-bit value at offset 70 of structure in a6, resets it if positive, updates a 32-bit value at offset 54, and performs similar operations on another counter.
- `update_position_data`: Decrements a word value at offset 70 of the structure in a6, then if the result is not zero and greater than one, it returns immediately.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `tiny_moveq_moveq_rts`: Small routine of 3 instructions that loads 0 into d0, then loads 0 into d1, then returns.
- `update_position`: Updates position coordinates based on data from a table, then returns the updated values.
- `tiny_moveq_moveq_rts_2`: Small routine of 3 instructions that loads 0 into d0, then loads 0 into d1, then returns.
- `process_object_coordinates`: Stores a byte at offset 74 of structure in a6, decrements a 16-bit value at offset 70, calculates coordinates from memory data, updates multiple values including a 32-bit value.
- `tiny_moveq_moveq_rts_3`: Small routine of 3 instructions that loads 0 into d0, then loads 0 into d1, then returns.
- `store_structure_data`: Stores the contents of d0 and d1 registers into offsets 8 and 12 of the structure in a0, stores a1 into offset 58, stores a pointer from a table into offset 66, stores a value from that table into offset 54, and clears offsets 72 and 33 of the structure in a0.
- `update_structure_from_table`: Updates a structure's fields with values from another structure, computes a new value using data from a table, and clears two specific fields in the target structure.
- `setup_structure_parameters`: Initializes structure parameters by copying data from input registers to global variables, performs arithmetic operations on coordinates, and clears specific status flags.
- `frag_movea_bsr_move_sub_ext_asl_add_rts`: Short code fragment that copies the memory at an offset from a6 to a2, then calls update_structure_from_table, then copies the memory at an offset from a2 to d0, then copies the memory at an offset from a6 to a0, then subtracts the memory at an offset from a0 from d0, then sign-extends d0, then shifts d0 left by 4, then adds d0 to the memory at an offset from a6, then returns.
- `update_structure_from_table_3`: Reads word values from a structure pointed to by a6, performs arithmetic operations on these values, calculates an offset, and updates a 32-bit value in the same structure.
- `frag_movea_bsr_move_sub_ext_asl_add_rts_2`: Short code fragment that copies the memory at an offset from a6 to a2, then calls update_structure_from_table, then copies the memory at an offset from a2 to d0, then copies the memory at an offset from a6 to a0, then subtracts the memory at an offset from a0 from d0, then sign-extends d0, then shifts d0 left by 4, then adds d0 to the memory at an offset from a6, then returns.
- `update_position_data_2`: Loads word values from offsets 6 and 10 of a structure pointed to by a2, adds them to a word at offset 6 of another structure pointed to by a0, then shifts the result left by 4 bits and stores it in memory at offset 12 of the structure in a6.
- `initialize_graphics_data_2`: Initializes graphics data by loading addresses from memory locations into registers, performing arithmetic operations on them, and storing results to memory locations.
- `process_collision_data_6`: Processes collision detection parameters by loading values from memory locations, performing arithmetic operations with registers, and storing results to various offsets of a6.
- `update_collision_coordinates`: Updates collision coordinates by loading values from registers into memory locations at various offsets of a6.
- `process_collision_update`: Processes collision updates by loading values from registers into memory locations at various offsets of a6.
- `store_collision_values`: Stores collision-related values from registers into memory locations at various offsets of a6.
- `update_collision_parameters`: Performs arithmetic operations on register contents, stores values to memory locations at various offsets of a6, and uses conditional jumps based on sign tests.
- `update_collision_values`: Stores word values to memory locations at offsets 64, 72, 80, 84, and 88 of a6, performs arithmetic operations on registers, and branches based on a condition.
- `update_collision_data_7`: Stores word value from d2 to memory at offset 64 from a6, stores address from a2 to memory at offset 80 from a6, stores address from a1 to memory at offset 72 from a6, and stores address from a1 to memory at offset 84 from a6.
- `calculate_collision_bounds`: Loads address from memory location at offset 1124 into a1, performs arithmetic operations with registers d0 and d1, multiplies d1 by 240, adds result to a1.
- `update_collision_parameters_2`: Updates collision parameters by loading values from registers into memory locations at various offsets of a6.
- `initialize_graphics_registers`: Initializes several hardware registers including BLTAFWM, BLTCON0, BLTCON1, and custom+0, sets up memory addresses for graphics operations, and performs arithmetic on register contents.
- `process_collision_result`: Tests a word value at offset 2 from a6, and branches if bit 14 is set.
- `calculate_collision_coordinates_2`: Calculates coordinate values using arithmetic and shift operations, stores results to memory locations at offsets 80 and 88 of a6, and performs bitwise operations on register contents.
- `lookup_and_mask_value`: Performs a table lookup using indexed addressing with input values, applies bit masking operations, and returns the result of combining data from multiple memory locations.
- `process_collision_data`: Calculates collision boundaries using coordinate and offset data, performs bitwise operations on memory locations to determine collision status, and adjusts position values accordingly.
- `frag_lsl_sub_rts`: Short code fragment that shifts d7 left by 4, then subtracts d7 from the memory at an offset from a6, then returns.
- `process_collision_check`: Performs bitwise operations on word values from multiple memory locations, calculates a series of shifted and masked values, then performs a loop with conditional branches based on comparisons between computed values and data from structures.
- `frag_lsl_add_rts`: Short code fragment that shifts d7 left by 4, then adds d7 to the memory at an offset from a6, then returns.
- `update_position_and_collide`: Updates position coordinates by shifting and accumulating values, then performs collision testing with a grid-based structure using bitwise operations.
- `frag_lsl_sub_or_bset_bra`: Short code fragment that shifts d7 left by 4, then subtracts d7 from the memory at an offset from a6, then merges d0 into d6, then sets bit 5 of d6, then jumps to another point in the code.
- `perform_collision_detection_3`: Adds values from registers to memory locations, performs arithmetic operations on word values, and uses lookup table addressing to calculate parameters for data processing.
- `perform_collision_detection_2`: Shifts a long register left by 4 bits, adds it to memory at offset 8 from a6, performs bitwise OR with d0, sets bit 4 of d6, clears word value at offset 16 from a6.
- `frag_lsl_sub_bset_bra`: Short code fragment that shifts d7 left by 4, then subtracts d7 from the memory at an offset from a6, then sets bit 7 of d6, then jumps to another point in the code.
- `perform_collision_detection`: Processes word values from a structure through a series of arithmetic and bitwise operations, then performs a loop with conditional branches that test bits in memory locations and compare values against data from structures.
- `frag_lsl_add_bset_clr_rts`: Short code fragment that shifts d7 left by 4, then adds d7 to the memory at an offset from a6, then sets bit 6 of d6, then clears the memory at an offset from a6, then returns.
- `frag_lea_bra_7`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_sf_movea_tst_bne_lea_bra`: Short code fragment that clears the memory at an offset from a6, then copies the memory at a6 to a6, then tests the memory at a6, then branches if the last result was not zero, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_tst_beq_ble_subq_movea_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then tests the memory at an offset from a6, then branches if the comparison was less or equal, then subtracts 1 from the memory at an offset from a6, then copies a6 to a2, then jumps to another point in the code.
- `handle_object_collision`: Compares word values from two structures using multiple conditional jumps, updates memory locations with pointer values, sets a byte flag to 1, stores a constant value in memory, and recursively calls itself if certain conditions are met.
- `store_structure_data_2`: Stores structure data by copying memory locations, performing arithmetic operations on coordinates, and updating global variables with calculated values.
- `validate_collision_bounds`: Loads word values from a structure, performs arithmetic operations on them, compares the results with other values, and returns a negative value if any comparison fails or calls a function if all comparisons pass.
- `check_boundary_conditions`: Loads word values from memory at a fixed offset, performs arithmetic operations on them, compares the results with values from a structure, and returns -1 if any comparison fails or returns 0 otherwise.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `validate_collision`: Compares coordinate pairs from two rectangles and returns -1 if any pair fails the comparison, otherwise continues execution.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_sub_bra`: Short code fragment that copies several registers to or from memory, then subtracts d7 from d0, then jumps to another point in the code.
- `frag_movem_add_bra`: Short code fragment that copies several registers to or from memory, then adds d7 to d2, then jumps to another point in the code.
- `compute_difference_and_accumulate`: Performs subtraction and negation operations on long integers, accumulates results in a register, computes differences between values, and loads a byte from memory using an indexed address calculation.
- `initialize_object_parameters`: Sets up several registers with constant values, calls a routine to toggle and process data, clears a bit in memory, loads word values from a structure, performs arithmetic operations on them, stores the results in memory, and then branches to another routine.
- `calculate_coordinates`: Processes coordinate values from a structure, performs bit shifts and additions to compute new coordinates, then stores the results in memory locations relative to a6.
- `setup_object_structure`: Calls a routine to store data, sets a specific value in memory at offset 50 of a structure, loads pointers from memory locations, calls another routine to store data, and then calls a routine to toggle and process data with constant parameters.
- `update_linked_list_entries_2`: Updates linked list entries in a data structure by calculating offsets based on word values, then updating pointers in a series of memory locations.
- `clear_structure_flags`: Clears two byte flags at offsets 35 and 34 of a structure pointed to by a6, then loads word values from a memory location, performs arithmetic operations on them, and stores the results back to the structure.
- `frag_cmpi_blt_rts`: Short code fragment that compares a fixed memory address with 52, then branches if the comparison was less, then returns.
- `setup_structure_data`: Initializes several registers with specific values, calls two routines, calculates coordinates based on structure data, and prepares data for storage in a structure.
- `frag_cmpi_blt_rts_2`: Short code fragment that compares a fixed memory address with 52, then branches if the comparison was less, then returns.
- `setup_structure_data_2`: Initializes several registers with specific values, calls two routines, calculates coordinates based on structure data, and prepares data for storage in a structure with different memory offsets than routine R2.
- `setup_linked_list_node`: Initializes a linked list node by setting specific memory values, calls functions to insert nodes into lists, and updates structure fields with calculated values.
- `insert_and_store_structure`: Inserts a node into a linked list, stores several values including a pointer, and sets up flags and word values in a structure before calling another routine for final storage.
- `update_timer_and_flags`: Calls another routine to process data, modifies a global timer value, checks conditions against structure data, and adjusts structure fields accordingly.
- `frag_sf_bra`: Short code fragment that clears the memory at an offset from a2, then jumps to another point in the code.
- `calculate_table_index`: Performs arithmetic operations on register values to calculate an index, accesses a table using that index, and performs bitwise operations to determine a return value.
- `lookup_coordinate_value`: Calculates coordinates from structure data, uses those coordinates as an index into a lookup table, and returns a word value from that table.
- `compare_coordinates`: Performs coordinate calculations and comparisons against structure bounds, iterates through a loop to check conditions, and returns zero if all checks pass.
- `calculate_and_execute`: Calculates coordinates from structure data, uses those coordinates as an index into a lookup table, and executes a function pointer from the table if conditions are met.
- `update_linked_list_entries`: Updates linked list entries in a data structure by calculating offsets based on word values, then updating pointers in a series of memory locations to maintain list integrity.
- `insert_node_into_linked_list_2`: Performs a circular linked list insertion by updating pointers between a new struct when a global counter is less than sixty.
- `link_structure_entries`: Moves data between structures by copying pointers and updating linked list entries, performing multiple iterations to establish connections between linked structures.
- `frag_movem_bsr_move_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies several registers to or from memory, then copies a0 to the memory at a1, then copies a1 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a2, then copies a2 to a fixed memory address, then restores saved registers from the stack, then returns.
- `process_linked_list_entry`: Validates linked list entries, updates list pointers, executes function pointers from structures, and manages stack contents during processing.
- `validate_and_execute`: Validates coordinate boundaries against structure values, sets flags if conditions are met, and executes a function pointer from a table when validation passes.
- `check_range_conditions`: Compares four different combinations of a global 16-bit value added to a constant and values from a structure in a2 against specific thresholds, returning zero if all four comparisons pass or a negative value otherwise.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_moveq_movea_tst_bne_lea_bra`: Short code fragment that loads 7 into d7, then copies a fixed memory address to a0, then copies the memory at a0 to a0, then tests the memory at a0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `validate_collision_bounds_2`: Validates collision boundaries by loading values from memory locations, performing arithmetic operations with registers, and comparing results against fixed values.
- `validate_and_execute_3`: Checks conditions in a structure using values from registers, executes a function pointer if conditions are met, and loops back to itself if the result is non-zero.
- `calculate_offset`: Loads a zero-extended word from memory at offset 40c into d3, adds 23 to it, then performs bit shifts and additions on the result to calculate an address offset.
- `validate_and_execute_2`: Compares register contents with values in a structure, sets flags when conditions are met, executes function pointers from tables, and performs recursive calls based on memory tests.
- `validate_and_execute_function`: Compares multiple values in a structure against register contents, sets flags when conditions are met, and executes function pointers from the structure.
- `calculate_memory_offset`: Calculates memory addresses using offsets and arithmetic operations, loads word values from global variables, and prepares parameters for memory access.
- `check_and_execute`: Tests multiple conditions in a structure and executes a function pointer when all conditions are met, then returns.
- `frag_not_bsr_rts`: Short code fragment that inverts a fixed memory address, then calls another routine, then inverts a fixed memory address, then returns.
- `frag_movem_lea_not_andi_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then inverts d0, then masks d0 with 63, then copies d0 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `frag_not_bsr_rts_2`: Short code fragment that inverts a fixed memory address, then calls another routine, then inverts a fixed memory address, then returns.
- `lookup_and_store`: Uses a byte value to index into a lookup table, retrieves a word value, and stores a byte at an offset in another structure.
- `frag_not_bsr_rts_3`: Short code fragment that inverts a fixed memory address, then calls another routine, then inverts a fixed memory address, then returns.
- `process_toggle_sequence`: Iterates through multiple configuration entries, compares them with a global value, and calls a processing routine when they match.
- `toggle_and_process`: Toggles a byte value in memory, calls another routine, toggles the same byte value again, then returns.
- `save_and_test_flag`: Saves a word value from a register into a global variable, then tests a 16-bit value at offset 108 of a structure and branches if the value is zero.
- `load_and_test_flag_2`: Loads a memory address into address register a0 and tests a 16-bit value at offset 6c of that structure, branching to another routine if the value is non-zero.
- `load_and_test_flag`: Loads a memory address into address register a0 and tests a 16-bit value at offset 6c of that structure, branching to another routine if the value is not zero.
- `check_and_branch`: Loads an address into an address register, tests a 16-bit value at an offset and branches if not zero, otherwise continues to another routine.
- `compare_and_branch`: Compares a register value with byte values at specific offsets in multiple memory locations, branches to another routine if any comparison is not met, and otherwise continues execution with a branch to a different location.
- `check_and_clear_flag_2`: Tests a 16-bit value at offset 108 of the structure in a0 and branches to offset 14 on zero condition.
- `test_and_branch_bit_2`: Tests bit 10 of data register d1 and branches to another routine if the bit is clear, otherwise continues execution.
- `test_and_branch_bit`: Tests bit 10 of data register d1 and branches to another routine if the bit is clear, otherwise continues execution.
- `test_and_branch`: Tests bit 11 of the byte in d1 and branches to offset 14 if it is clear, otherwise it returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `check_and_clear_flag`: Tests a 16-bit value at offset 108 of the structure in a0 and branches to offset 14 on zero condition.
- `initialize_graphics_data`: Writes byte values from registers to specific offsets in a structure, loads a pointer from a table based on a computed index, and stores the result of a calculation at offset 2 of the structure.
- `initialize_audio_hardware_3`: Clears a byte array using a loop, populates hardware registers with values from a table, initializes fields in a structure with values from a table, and calls another routine twice to process audio data.
- `parse_and_dispatch_table_entries`: Saves all registers on the stack, stores a pointer from a0 to offset 20 of the structure in a6, adds 256 to a1 and reads a 16-bit value from a1 to a register.
- `initialize_structure_fields`: Copies a longword from a location offset 16 in a6 to offset 10 in a0, then clears several fields at offsets 16, 51, 107, 40, 34, 36, 38, 42, 32, 31 in a0, copies a longword from offset 20 in a6 to offset 18 in a0, and finally stores the values from d5, d6, and d7 into offsets 14, 54, and 52 of a0 respectively.
- `initialize_hardware_parameters_2`: Loads values from a structure into hardware registers for audio channels, performs conditional writes to DMA control register, and returns.
- `update_animation_state`: Updates animation parameters based on timing values and memory offsets, then sets a flag in another structure before returning.
- `frag_movea_adda_moveq_move_cmp_bne_bra`: Short code fragment that copies the memory at an offset from a0 to a3, then adds the memory at an offset from a0 to a3, then loads 0 into d0, then copies the memory at a3 to d0, then compares d0 with 73, then branches if the last result was not zero, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `initialize_object_properties`: Clears several fields in a structure, calculates values from other fields, and stores results to specific offsets before branching.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (addq.w, andi.w) and then falls through into the code that follows, with no return of its own.
- `decrement_timers`: Decrements a 16-bit counter and a byte counter in a global structure, then branches based on their values to update DMA and position data.
- `update_position_and_dma_3`: Reads a byte from a buffer, updates position and DMA-related data based on its value, and advances the buffer pointer.
- `process_dma_state`: Processes DMA state based on a lookup table index, updating various structure fields and handling DMA control register operations.
- `jump_to_update_dma_and_position_2_4`: Jump stub: passes control straight on to update_dma_and_position_2_4.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_tst_bne_move_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies 255 to the memory at an offset from a0, then copies the memory at a3 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_move_bra`: Short code fragment that adds 2 to the memory at an offset from a0, then copies the memory at a3 to the memory at an offset from a0, then jumps to another point in the code.
- `update_dma_parameters`: Increments a counter in a structure, reads data from memory tables, and updates DMA-related fields before returning.
- `frag_addq_move_bra_2`: Short code fragment that adds 3 to the memory at an offset from a0, then copies the memory at a3 (advancing a3) to the memory at an offset from a2 (2 times in a row), then jumps to another point in the code.
- `frag_addq_move_bra_3`: Short code fragment that adds 4 to the memory at an offset from a0, then copies the memory at a3 to the memory at an offset from a0, then copies the memory at a3 (advancing a3) to the memory at an offset from a2 (2 times in a row), then copies the memory at a3 to the memory at an offset from a0, then copies the memory at a3 (advancing a3) to the memory at an offset from a2, then jumps to another point in the code.
- `frag_addq_move_bra_4`: Short code fragment that adds 2 to the memory at an offset from a0, then copies the memory at a3 (advancing a3) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_move_lea_bra`: Short code fragment that adds 1 to the memory at an offset from a0, then copies the memory at a0 to a fixed memory address, then loads the address of the memory at an offset from a0 into a3, then copies a3 to the memory at an offset from a0, then copies the memory at a2 to the memory at an offset from a0, then jumps to another point in the code.
- `update_dma_and_position_2_4`: Updates DMA and position data based on input values and state flags, modifying memory locations through pointer arithmetic and conditional logic.
- `update_collision_data_3_2`: Loads a byte value from memory, tests another byte for zero, branches if not zero, adds the loaded value to a memory location, and then modifies data based on bit testing and shift operations.
- `update_collision_data_3`: Loads a byte value from memory, tests another byte for zero, branches if not zero, adds the loaded value to a memory location, and then modifies collision detection data by subtracting values from memory locations, decrementing counters, and updating flags based on comparison.
- `update_collision_data_2`: Loads a byte value from memory, tests another byte for zero, branches if not zero, adds the loaded value to a memory location, and then branches to a specific address.
- `update_collision_data`: Modifies collision detection data by subtracting values from memory locations, decrementing counters, and updating flags based on comparison results.
- `update_dma_parameters_3`: Updates DMA parameters by modifying word values at specific offsets in a structure based on comparisons between register contents and memory values, then increments a counter and stores a byte from a buffer.
- `update_dma_parameters_2`: Performs arithmetic operations on register values, compares results with another register, updates memory locations with calculated values, and branches based on comparison outcomes.
- `update_dma_control_register_3_2`: Copies a word value from a register to offset 26 of a structure, loads another address into a3 register, reads a byte from memory using a word pointer, and performs arithmetic operations on the result.
- `update_counter_and_compare`: Adds a value from one register to another, compares the result with a third register, branches if the result is positive or zero, stores the third register's value into a memory location, then branches unconditionally to the end.
- `update_dma_control_register_3`: Copies a word value from a register to offset 26 of a structure, loads another address into a3 register, reads a byte from memory using a word index, and updates control registers based on comparison results.
- `update_dma_control_register_2_2`: Loads a memory address into register a3, adds an 8-bit value at offset 1e of the structure in a0 to a register, tests an 8-bit value at offset 6a of that structure and branches to offset 50 if zero, otherwise copies that value to a register and branches to offset 5a.
- `update_dma_control_register_2`: Subtracts an 8-bit value at offset 46 of the structure in a1 from a register, and branches to offset 8 if the result is positive.
- `update_dma_control_register`: Subtracts an 8-bit value at offset 46 of the structure in a1 from a register, and branches to offset 8 if the result is positive.
- `set_dma_control_bit`: Loads a word value from memory into a register, performs a bitwise OR operation with another word value at a fixed offset, and stores the result back to that memory location.
- `frag_andi_move_bra`: Short code fragment that masks d1 with 15, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_tst_bne_bset_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_andi_neg_move_bra`: Short code fragment that masks d1 with 255, then negates d1, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_andi_move_bra_2`: Short code fragment that masks d1 with 255, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lsr_not_andi_move_bra`: Short code fragment that shifts d1 right by 2, then inverts d1, then masks d1 with 63, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lsr_not_andi_move_bra_2`: Short code fragment that shifts d1 right by 2, then inverts d1, then masks d1 with 63, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `process_memory_addresses`: Processes bit manipulation on a value, calculates a memory address, stores the result to a structure offset, then branches to another routine.
- `format_and_poll`: Formats a number from a global variable as two decimal digits in a text buffer, then polls CIA-B port bits and runs helper routines, comparing the text against a stored string and copying data into a buffer when a match is found.
- `frag_ori_andi_rts`: Short code fragment that merges 248 into the memory at a5, then masks the memory at a5 with 135, then merges 120 into the memory at a5, then returns.
- `frag_cmpi_blt_subi_rts`: Short code fragment that compares d3 with 97, then branches if the comparison was less, then subtracts 32 from d3, then returns.
- `read_and_verify_disk_sector_2`: Sets up disk read parameters through custom chip registers, waits for interrupt, scans raw track buffer for sync word, copies sector data and verifies checksum.
- `frag_and_add_or_rts`: Short code fragment that masks d2 with d6, then masks d3 with d6, then adds d2 to d2, then merges d3 into d2, then returns.
- `step_drive_head_to_track_2`: Tests a word value in a register and branches if it's positive, otherwise sets a bit in a memory location, clears the word value, waits for a specific status bit to clear, then calls another routine before continuing with a loop that decrements a counter.
- `select_drive_and_wait_ready_2`: Clears and sets specific bits in a memory location, writes fixed values to multiple memory addresses, then waits for specific status bits to become active.
- `write_disk_controller_command`: Loads a fixed byte value into a data register, calls another routine, clears two bits in a memory location, sets one bit in the same location, increments a word value at a specific address, then loads another fixed value into the data register.
- `write_disk_controller_command_pair`: Writes zero, a byte from a data register, and a fixed value of 25 to three different memory locations, then waits for a specific bit to clear.
- `process_input_data`: Processes input data from a memory buffer, performs bitwise operations on memory locations, and stores results in a global variable.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bclr.b, bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_move_addq_bclr_rts`: Short code fragment that merges 120 into the memory at a0, then copies d0 to d4, then adds 3 to d4, then clears bit d4 of the memory at a0, then returns.
- `frag_bset_bsr`: Short code fragment that sets bit d5 of the memory at a0 (2 times in a row), then calls another routine.
- `tiny_ori_rts_2`: Small routine of 2 instructions that merges 120 into (a0), then returns.
- `copy_and_process_data`: Copies data from one buffer to another using a loop, processes the copied data through multiple routines, and then clears memory locations.
- `decode_bitstream`: Processes compressed data using bit-level operations and table lookups, writing decoded bytes to output buffer while managing bit positions and counters.
- `decode_and_copy_data`: Decodes compressed data from a source buffer and copies it to a destination buffer using jump tables and various arithmetic operations.
- `frag_move_beq_moveq_bra`: Short code fragment that copies the memory just below a2 (moving a2 down) to d1, then branches if the last result was zero, then loads 6 into d2, then jumps to another point in the code.
- `decode_and_copy_data_2`: Decodes data by processing bytes from a buffer, uses bit manipulation to determine copy parameters, and branches to different code locations based on input values.
- `decode_data_bytes`: Processes bytes from a buffer using bit manipulation to determine copy parameters, and branches to different code locations based on comparison results.
- `frag_move_bra_2`: Short code fragment that copies 5120 to d3, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 13312 to d3, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 21504 to d3, then jumps to another point in the code.
- `process_encoded_bytes`: Processes encoded byte sequences, performs bit shifting and masking operations, calculates memory addresses, and prepares data for copying to buffers.
- `frag_move_bra_5`: Short code fragment that copies 0 to d3, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 63 to d3, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 126 to d3, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 189 to d3, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies 252 to d3, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies 315 to d3, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies 378 to d3, then jumps to another point in the code.
- `frag_move_bra_12`: Short code fragment that copies 441 to d3, then jumps to another point in the code.
- `frag_move_bra_13`: Short code fragment that copies 504 to d3, then jumps to another point in the code.
- `decode_and_copy_bytes`: Uses a lookup table to determine parameters for copying bytes from one buffer to another, then returns to a specific location.
- `copy_and_process_data_2`: Decodes data by shifting and masking bits, stores results to a buffer, and uses a jump table to process different cases based on input.
- `frag_move_beq_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d1, then branches if the last result was zero, then copies d1 to the memory at a0 (advancing a0) (3 times in a row), then jumps to another point in the code.
- `copy_and_process_data_3`: Copies data bytes from one buffer to another, processes control bytes to determine copy counts, and manages loop counters during data processing.
- `frag_ori_moveq_and_bne_cmpi_blt_move_rt`: Short code fragment that merges an address into the memory at a4 (advancing a4), then loads 2 into d0, then masks d0 with the memory at an offset from a6, then branches if the last result was not zero, then compares a fixed memory address with 50, then branches if the comparison was less, then copies 16384 to the memory at an offset from a6, then loads 0 into d0, then returns.
- `frag_move_moveq_rts`: Short code fragment that copies 16384 to the memory at an offset from a6, then loads 255 into d0, then returns.
- `validate_and_transform`: Compares data against constants using bitwise operations, performs XOR operations on memory blocks, and returns a specific value based on validation results.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_clr_move_btst_beq_bclr_rts`: Short code fragment that clears the memory at an offset from a5, then copies 20 to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then tests bit 0 of the memory at an offset from a5, then branches if the last result was zero, then clears bit 0 of the memory at an offset from a5, then returns.
- `frag_bset_ori_bsr_andi_bra`: Short code fragment that sets bit 7 of the memory at an offset from a5, then merges 120 into the memory at an offset from a5, then calls another routine, then masks the memory at an offset from a5 with 135, then calls another routine, then merges 120 into the memory at an offset from a5, then jumps to another point in the code.
- `frag_addq_bclr_bset_bsr_bra`: Short code fragment that adds 3 to d0, then clears bit 7 of the memory at an offset from a5, then sets bit d0 of the memory at an offset from a5, then calls another routine, then clears bit d0 of the memory at an offset from a5, then jumps to another point in the code.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs three instructions (addq.b, bset.b, bset.b) and then falls through into the code that follows, with no return of its own.
- `update_dma_control`: Updates DMA control registers by adding values to memory addresses and performing conditional branches based on comparison results.
- `frag_bsr_bset_bra`: Short code fragment that calls another routine, then sets bit d0 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_bclr_bsr_bset_bra`: Short code fragment that clears bit 0 of the memory at an offset from a5, then calls another routine, then sets bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_btst_beq_cmpi_blt_moveq_rts`: Short code fragment that clears a fixed memory address, then tests bit 5 of the memory at an offset from a5, then branches if the last result was zero, then compares a fixed memory address with 30, then branches if the comparison was less, then loads 0 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 4 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_bset_bra`: Short code fragment that sets bit 2 of the memory at an offset from a5, then jumps to another point in the code.
- `clear_and_poll_dma`: Clears bit 2 of memory at offset 256 from a5, then branches to another routine.

### Deliverance (1992)(21st Century)(Disk 1 of 3)[cr FLT].adf:FairLight#unpacked

- `call_then_trap_zero_2`: Calls another routine, pushes a memory address onto the stack, stores that address into a global variable, executes a trap-zero instruction, and returns zero.
- `wait_for_hardware_flag_2`: Polls bit 6 of a hardware register, then executes a sequence of subroutines based on the results of various conditional branches and bit tests, finally returning via an interrupt return.
- `configure_hardware_and_copy_data_2`: Sets specific values in hardware registers and global variables before entering a loop that writes incrementing values to a memory range.
- `update_memory_values_2`: Writes several specific values to a memory block pointed to by a register.
- `check_and_increment_byte_2`: Checks a byte at an offset; if it is negative one, it increments a global variable and loops until the byte is zero.
- `process_compressed_data`: Loads a byte value from a structure, compares it with negative one, branches if not equal, loads another address into a register, subtracts a fixed value from memory, and returns.
- `clear_memory_range_2`: Fills a range of memory starting at a specific address with zeros using a loop.
- `configure_hardware_and_copy_data_2_2`: Loads two memory addresses into address registers a0 and a1, initializes data registers d0 and d1 to zero, copies bytes from a0 to d0 while checking for positive values, and branches based on comparison results.
- `validate_and_calculate`: Compares a byte value with 254 and branches to another routine if not equal, otherwise performs pointer arithmetic and calculates a word difference.
- `initialize_loop`: Branches to a loop if a condition is met, then increments a pointer and sets a counter to zero before branching elsewhere.
- `copy_and_increment_loop`: Copies bytes from a table to memory locations while incrementing pointers and performing loop iterations based on counter values.
- `set_global_and_trap_2`: Stores the address of its own routine in a global variable and then issues a trap-zero instruction.
- `process_a5_state_loops`: Sets a byte and a word at fixed offsets in a structure addressed by A5 and runs nested polling loops that wait for those bytes to change, calling other routines during each wait.
- `toggle_flag_and_update_table_2`: Toggles a flag word in the structure addressed by A5, and when the flag becomes zero it advances a counter by two and writes one value into four table entries spaced sixteen bytes apart at a fixed offset of 168 bytes.
- `toggle_flag_and_fill_buffer_2`: Toggles a flag word at a fixed offset in the A5 structure, and when it becomes zero and a counter stays non-negative after subtracting two, it writes one value into four entries of the table at offset 168 with a stride of sixteen bytes.
- `unpack_compressed_table`: Calls another routine 32 times, then walks 32 source words and writes their 4-bit fields into a destination array by masking and shifting.
- `find_max_nibble`: Scans the four nibbles of a 16-bit word and keeps the largest one in a register, running exactly four times once per four-bit segment.
- `decrement_and_branch`: Decrements a 16-bit value at offset 384 of the structure in a5 and branches to another routine if the result is zero.
- `process_nested_loops_2`: Executes nested loops that manipulate values in tables and increment pointers based on specific conditions, performing bit operations and comparisons.
- `LBC000158`: Performs a series of nested loops that manipulate values in a table and increment pointers based on specific conditions.
- `decrement_and_check_counter`: Decrements a 16-bit counter at offset 384 of the structure in a5 and branches to another routine if the result is zero, otherwise returns immediately.
- `process_and_accumulate_bits`: Initializes a counter and processes 32 words from a table, clearing specific bit patterns from each word and accumulating the results in register d2 before returning.
- `initialize_dma_and_audio_channels`: Writes the DMA and interrupt control registers, the CIA B port registers and the audio-channel registers, then waits for the vertical beam position counter to reach a threshold.
- `build_copper_style_word_table`: Fills a global table with four groups of word pairs holding descending or incrementing values together with the high and low halves of a fixed address, then writes 80 words of incrementing values alternated with zeros; it stores the table pointer and final counter into the structure addressed by a6.
- `restore_dma_and_interrupt_state_2`: Disables DMA and interrupt enables through the custom registers, restores saved values from globals, sets two global flags, then re-enable DMA by writing a fixed value.
- `copy_and_store_values`: Copies a 32-bit value from one memory location to another, stores a 16-bit value into a different memory location, and returns.
- `lbl000352`: Writes the constant 255 to one variable and 32 to a global variable, which the listed facts associate with the interrupt request register.
- `configure_cia_interrupt_control`: Saves registers to the stack, reads a byte from a hardware register, writes a fixed constant to a memory location, restores registers from the stack, writes another fixed constant to a hardware register, and returns from the interrupt.
