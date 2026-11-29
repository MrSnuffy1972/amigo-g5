# Game 1745 (zany golf (1988)(electronic arts)[a3]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01745). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 58 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 115 of 115 named (23 author symbols), 115 of 115 described (35 by rule, 43 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 720 of 720 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 106865 bytes, 55 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1981 of 1981 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 287285 |
| code | 14120 |
| data | 466839 |
| padding | 13580 |
| unused | 119296 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Zany Golf (1988)(Electronic Arts)[a3].adf:Zany | 15 | 1574 | 59 |
| Zany Golf (1988)(Electronic Arts)[a3].adf:bootblock | 1 | 10 | 1 |
| QUICKSCORE.UNV (raw code file, load address unknown) | 1 | 0 | 0 |
| SPRITES8.SPR (raw code file, load address unknown) | 1 | 0 | 0 |
| FILE1 (raw code file, load address unknown) | 1 | 2656 | 55 |
| HOLE6.REG (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf: file c/sigfile (header 93 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/SIGN9.UNV: high-entropy data file (7.64 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE8.UNV: high-entropy data file (7.78 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE6.UNV: high-entropy data file (7.69 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/SIGN5.UNV: high-entropy data file (7.65 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE4.UNV: high-entropy data file (7.75 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE2.UNV: high-entropy data file (7.75 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE0.UNV: high-entropy data file (7.81 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE9.UNV: high-entropy data file (7.78 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE7.UNV: high-entropy data file (7.79 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/SIGN6.UNV: high-entropy data file (7.61 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE5.UNV: high-entropy data file (7.77 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/MARQUEE.UNV: high-entropy data file (7.75 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE3.UNV: high-entropy data file (7.77 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE1.UNV: high-entropy data file (7.77 bits/byte), classified as packed data
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/QUICKSCORE.UNV: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/SPRITES8.SPR: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/FILE1: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf:files/HOLE6.REG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- zany golf (1988)(electronic arts)[a3]/Zany Golf (1988)(Electronic Arts)[a3].adf: blocks 11-21 (bytes 5632-11264) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.21)
- 3 never-loaded region(s), 41329 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Zany Golf (1988)(Electronic Arts)[a3].adf:Zany

- `open_dos_library_at_entry`: Program entry that opens the dos library by name through the exec library table, then calls a disk signature routine and two other routines.
- `poll_port_a_and_interrupts`: Reads the port A status register and writes the interrupt enable register.
- `verify_disk_and_enable_interrupts`: Displays a message requesting the original copy of the game, waits for a specific bit in the CIAA port A register to clear, and then calls a routine to handle disk signaling.
- `chain_two_subroutine_calls`: Calls two other routines in sequence and returns.
- `process_table_loop`: Performs a loop of 62 instructions that repeatedly loads a value from a table, processes it, and stores the result back through a pointer, using chained subroutine calls to helper routines and a data handler pointer.
- `multiply_32bit_words`: Multiplies two 32-bit values taken from the data registers using 16-bit partial products, adding the two cross terms to the low-word product.
- `forward_string_library_call`: On first use it sets a one-byte flag and makes an initialising library call.
- `wait_interrupt_and_store_byte`: Waits for an interrupt by writing to the interrupt enable register, then reaches a handler through a handler pointer and runs a seventeen-instruction routine that reads from a table and stores a byte from a register through a pointer.
- `load_handler_from_table_and_store_byte`: Reads a handler address from a table referenced by the text FILE1, then reaches that handler through a handler pointer and runs a seventeen-instruction routine that reads from a table and stores a byte from a register through a pointer.
- `poll_file_after_delay`: Clears pending interrupt requests, enables interrupts and busy-waits for about one million loop iterations.
- `execute_eight_instruction_routine`: An eight-instruction routine called from one unnamed routine, with no further calls, library use or hardware access recorded.
- `dispatch_handler_to_two_routines`: A seven-instruction routine reached through a handler pointer in the data and from one unnamed routine.
- `DiskSig`: The 202-instruction routine named DiskSig, which calls memory allocation and freeing library functions and ten other routines.
- `scan_entries_until_flagged`: Steps through indexed entries, calling a lookup routine for each one until it reports a flag of 1.
- `read_sectors_via_trackdisk`: Opens the trackdisk device, creates and deletes a standard I/O request, reads sectors and turns the motor off, with memory allocation and freeing calls.
- `copy_block_and_set_flags`: Copies a fixed 19-byte block from a global variable into a buffer at the first argument, then writes a bit pattern derived from the second argument into the buffer and stores the third argument eight bytes later.
- `set_interrupt_and_adkcon_bits`: Sets the interrupt enable bits from the high word of the first argument and the disk control bits from its low word, stores the third argument in a fixed low-memory location, then calls a routine with the second argument.
- `poll_port_a_and_write`: A 40-instruction routine called by DiskSig and one unnamed routine that reads the port A register and writes the port B register of the second CIA chip.
- `run_port_b_update_sequence`: A 78-instruction routine called by DiskSig and one unnamed routine that writes the port B register of the second CIA chip.
- `set_port_b_output_bits`: A 19-instruction routine called from five unnamed routines that writes the port B register of the second CIA chip.
- `write_port_b_register_value`: A six-instruction routine called from six unnamed routines that writes the port B register of the second CIA chip.
- `return_zero_value`: It is a brief routine that simply returns the constant zero in the primary result register to its caller and performs no other recorded action.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `write_port_b_and_forward`: An 11-instruction routine called from two unnamed routines that writes the port B register of the second CIA chip and calls one other routine.
- `read_port_a_and_forward`: A 61-instruction routine called by DiskSig and one unnamed routine that reads the port A register, which holds the fire-button and disk status bits, and calls two other routines.
- `forward_three_routine_calls`: A 19-instruction routine called by DiskSig that calls three other routines.
- `forward_two_routine_calls`: A 16-instruction routine called by DiskSig that calls two other routines.
- `FindSector`: A 29-instruction routine named FindSector, reached from one unnamed routine.
- `call_findsector_and_secbase`: A 117-instruction routine called by DiskSig and one unnamed routine that calls FindSector, SecBase and four other routines.
- `SecBase`: A 30-instruction routine named SecBase, called from three unnamed routines.
- `forward_to_two_routines`: A 64-instruction routine called by one unnamed routine that calls two other routines.
- `execute_seventeen_instruction_routine`: A 17-instruction routine called from two unnamed routines, with no calls, registers or text recorded.
- `call_secbase_and_seven_routines`: A 58-instruction routine called by one unnamed routine that calls SecBase and seven other routines.
- `call_two_routines_once`: A 15-instruction routine called by one unnamed routine that calls two other routines.
- `execute_twelve_instruction_routine`: A 12-instruction routine called from three unnamed routines, with no calls, registers or text recorded.
- `return_through_frame_cleanup`: A 28-instruction routine called by one unnamed routine that calls a two-instruction routine which removes the stack frame and returns.
- `tiny_unlk_rts`: Small routine of 2 instructions that removes the stack frame held in a6, then returns.
- `_AllocMem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `_FreeMem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `_FindTask`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `_AllocSignal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `_FreeSignal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `_AddPort`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `_RemPort`: Library stub: loads its arguments and the exec library base, calls RemPort and returns its result to the caller.
- `_OpenDevice`: Library stub: loads its arguments and the exec library base, calls OpenDevice and returns its result to the caller.
- `_DoIO`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `CreateStdIO`: A routine named CreateStdIO of eleven instructions that calls CreatePort.
- `DeleteStdIO`: It releases a previously created message port by freeing its memory and deleting the port structure, acting as the cleanup counterpart to the track disk read routine.
- `ReadSecs`: It submits a synchronous input-output request to the track disk device and waits for that request to complete.
- `WriteSecs`: It submits a write input-output request to the track disk device so that recorded sectors are transferred to the storage medium.
- `FormatSecs`: A routine named FormatSecs of 24 instructions that calls two other routines.
- `branch_to_two_routines`: An eight-instruction routine called by FormatSecs that calls two other routines.
- `issue_io_request`: It is a very short five-instruction routine that issues a single input-output request to a device and returns.
- `UpdateTD`: It queries the current state of the track disk device by submitting an input-output request that reports the disk status.
- `MotorOff`: It stops the drive mechanism by submitting an input-output request that powers the disk motor off.
- `DiskStatus`: It reads and reports the overall status of the track disk device by submitting an input-output request that returns the device condition.
- `_CreatePort`: A routine named CreatePort of 52 instructions, called from CreateStdIO. It calls the library functions for adding a port, allocating memory and a signal, finding a task, freeing a signal and creating a list.
- `_DeletePort`: A routine named DeletePort of 20 instructions, called from DeleteStdIO. It calls routines that free memory and a signal and remove a port.
- `_NewList`: A six-instruction routine named NewList, called from CreatePort, with no further calls recorded.

### Zany Golf (1988)(Electronic Arts)[a3].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### FILE1 (raw code file, load address unknown)

- `chain_two_unnamed_calls`: An eight-instruction entry in a raw code file, called from one unnamed routine, that calls two other routines.
- `load_and_store_byte`: Loads a word from the stack into a register, uses it as an address pointer, reads multiple bytes from that address, and stores one of them through another pointer.
- `frag_move_movea_jmp`: Short code fragment that copies d1 to d0, then copies d0 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_2`: Short code fragment that copies d2 to d0, then copies d0 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_3`: Short code fragment that copies d0 to d2, then copies d0 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_4`: Short code fragment that copies d0 to d1, then copies d0 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_5`: Short code fragment that copies d1 to d2, then copies d1 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_6`: Short code fragment that copies d2 to d1, then copies d1 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_7`: Short code fragment that copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies d2 to the memory at a0, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_8`: Short code fragment that copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies d0 to the memory at a0, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_9`: Short code fragment that copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies d1 to the memory at a0, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `copy_and_modify_bytes`: Copies two bytes from an address to another location with offset, then performs a memory access using a register and stores a byte value at that address.
- `indexed_byte_access`: Loads data from the stack, uses it as an address pointer, stores a byte value, then performs multiple indexed reads from another address with complex addressing and jumps to different locations based on the results.
- `frag_move_andi_movea_jmp`: Short code fragment that copies the memory at a5 (advancing a5) to d1, then masks d1 with 255, then copies d1 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_andi_movea_jmp_2`: Short code fragment that copies the memory at a5 (advancing a5) to d0, then masks d0 with 255, then copies d0 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_10`: Short code fragment that copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies the memory at a0 to d2, then copies d2 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_11`: Short code fragment that copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies the memory at a0 to d0, then copies d0 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_movea_jmp_12`: Short code fragment that copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies the memory at a0 to d1, then copies d1 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `read_and_store_byte_with_offset`: Loads a word from the stack into a register, uses it as an address pointer, copies two bytes from that address to another location with offset, then performs a memory access using a register and stores a byte value at that address.
- `frag_move_movea_jmp_13`: Short code fragment that copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_add_movea_jmp`: Short code fragment that copies d2 to d5, then adds the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies the memory at a0 to d0, then copies d0 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_add_movea_jmp_2`: Short code fragment that copies d1 to d5, then adds the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies the memory at a0 to d2, then copies d2 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_add_movea_jmp_3`: Short code fragment that copies d1 to d5, then adds the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies the memory at a0 to d0, then copies d0 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `frag_move_add_movea_jmp_4`: Short code fragment that copies d2 to d5, then adds the memory at a5 (advancing a5) to d5, then copies d5 to a0, then copies the memory at a0 to d1, then copies d1 to d4, then copies the memory at a5 (advancing a5) to d5, then copies d5 to a0, then jumps to the address in a0.
- `process_and_setup_audio`: Processes a byte value by subtracting and rotating bits, then jumps to different locations based on conditions, and calls two other routines to set up audio channels and DMA.
- `setup_audio_channels_and_dma`: A 389-instruction routine called by one unnamed routine that writes the four audio volume registers, the audio control register and the DMA control register.
- `copy_tile_graphics`: Copies tile graphics data based on a global variable index into multiple destination buffers, then updates related structure fields with processed tile information.
- `process_tile_graphics_data`: Processes tile graphics data based on joystick input, updates global variables with tile coordinates, and performs bit manipulation on graph.
- `update_tile_graphics`: Processes tile graphics data based on joystick input, updates global variables with tile coordinates, and performs bit manipulation on graphic buffers at multiple offsets.
- `keyboard_input_handler`: Reads from hardware registers related to keyboard input, performs bit operations on the values, stores results in memory locations, and handles keyboard state transitions based on input data.
- `data_buffer_processor`: Loads word values from memory locations, rotates them, and returns; also clears a buffer area and processes data through multiple pointers with loop operations.
- `load_and_store_words`: Calls another routine to get a long value, adds it to a global pointer, loads bytes from memory, rotates them right by eight bits, and stores the resulting words in a buffer area until it encounters a specific word value.
- `update_input_state`: Updates input-related global variables based on joystick data and increments counters, then performs conditional calls to other routines depending on state flags.
- `rotate_and_update_flags`: Processes tile data by rotating bytes right by eight bits, updating flags in memory based on bit tests, and managing pointer arithmetic through a loop that iterates fifteen times.
- `process_and_copy_words`: Calls another routine to get a long value, adds it to a global pointer, loads bytes from memory, rotates them right by eight bits, and stores the resulting words in two buffer areas while copying data between locations.
- `update_tile_flags`: Processes tile data by rotating bytes right by eight bits, updating flags in memory based on bit tests, and managing pointer arithmetic through global variables.
- `audio_sequence_controller`: Manages audio sequence state by decrementing counters, reads from tables using indexed addressing, performs bit operations on values, and updates volume registers in hardware.
- `frag_ror_swap_rts`: Short code fragment that rotates d0 right by 8, then swaps the halves of d0, then rotates d0 right by 8, then returns.
- `memory_clear_and_initialize`: Clears word values in two memory areas with a loop, initializes a counter, sets up a memory location with specific values, and returns after performing these operations.
- `process_game_data`: Processes game data structures using input values from global variables, performs bit manipulations and conditional updates on memory locations, then jumps to another routine based on computed values.
- `manage_data_structures`: Initializes several global variables, processes data structures by checking conditions, manipulating pointers, updating counters, copying values between locations, and managing memory areas with specific operations on word values.
- `data_structure_manager`: Processes data structures by checking conditions, manipulating pointers, updating counters, copying values between locations, and managing memory areas with various bit operations.
- `process_golf_ball`: Updates the position and state of a golf ball based on velocity and collision data, then handles ball movement and interaction with game elements.
- `update_position_value`: Loads a byte from a global structure, masks it with 63, shifts the result left by two bits, uses it as an address to read two words, rotates them right by eight bits, and compares the combined value with another value in memory.
- `frag_bsr_move_asl_rts`: Short code fragment that calls another routine, then copies the memory at an offset from a4 to d0, then shifts d0 left by 1, then returns.
- `update_golf_state`: Loads a byte from a global structure, performs bit masking and shifting operations, reads word values from calculated addresses, and stores a byte value to another global structure location before returning.
- `calculate_and_store_value`: Reads two words from a structure, rotates them right by eight bits, subtracts a long value from the result, and if there's no carry, divides the difference by another word value.
- `handle_byte_operations`: Loads two words from a structure into global variables, clears a counter, calculates an address using another byte value, calls another routine to process data, and based on conditions, updates global variables and stores bytes in memory locations.
- `compare_and_clear_flag`: Loads a byte from a structure, uses it as an address to read a long value, shifts the long value right by one bit, adds one to the result, compares it with a byte value in another structure, and if they're not equal, it clears a flag byte in that structure.
- `store_byte_value`: Loads a byte from a global structure, masks it with 64, and if the result is zero, it shifts a long value right by one bit, adds one to it, calculates an address using another byte value from the structure, and stores the shifted value at an offset in that structure.
- `frag_move_ror_swap_add_movea_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a4 to d7, then rotates d7 right by 8, then swaps the halves of d7, then rotates d7 right by 8, then adds a4 to d7, then copies d7 to a0, then copies the top of the stack to d7, then returns.
- `frag_move_ror_swap_add_movea_rts_2`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a4 to d7, then rotates d7 right by 8, then swaps the halves of d7, then rotates d7 right by 8, then adds a4 to d7, then copies d7 to a0, then copies the top of the stack to d7, then returns.
- `process_golf_data`: Processes golf-related data by reading values from a structure, updating global variables, and performing calculations on coordinates before calling itself recursively.
- `process_memory_data`: Stores a long value in a global variable, loads a specific long value, calls another routine to process data, compares values from memory, and if they're not equal, it copies data between global variables and updates byte values with incrementing counters.
- `process_data_structure`: Calls another routine to get a long value, compares it with a value at the start of a memory area, and if they're equal, it processes data by reading from memory locations, rotating values right by eight bits, and storing results in global variables.
