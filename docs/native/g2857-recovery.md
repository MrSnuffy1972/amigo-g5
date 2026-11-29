# Game 2857 (BehindTheIronGate v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02857). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3343988 top-level bytes in 18 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 16 of 16 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 120 of 120 named (0 author symbols), 120 of 120 described (63 by rule, 53 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1632 of 1632 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 463190 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3165 of 3165 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 134818 |
| code | 12056 |
| data | 3196594 |
| padding | 8 |
| unused | 512 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 103 | 7 |
| BehindFloppy | 2 | 717 | 31 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 488 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1783 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 45 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| BehindTheIronGate (raw code file, load address unknown) | 1 | 0 | 0 |
| OSEmu.400 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/Disk.1: raw disk image (983040 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0.hdf: hard-disk image (AmigaDOS OFS, 3584 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree BehindTheIronGate_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 4 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 43 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 966 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0.hdf: 7 executed PCs whose RAM was overwritten before any snapshot match its bytes 663808-663984: recovered as a unit run at an address
- 11 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 4 first-run image unit(s) in 1 version group(s); 186 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/BehindTheIronGate: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/OSEmu.400: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/Disk.1: 4 logged loads cover 91648 bytes of the image
- 2 never-loaded region(s), 463190 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 890880 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `manage_dma_operations` (BehindFloppy): Manages DMA operations by configuring hardware registers, controlling bit states of memory locations, and executing loops with conditional branches based on counters and status checks. Kind: disk hardware check. Pass path: The routine manipulates CIAB_PRB to control hardware signals and performs repeated checks via u1__sub_0_07A8() and u1__sub_0_070A(), suggesting a hardware-based verification (likely involving disk drive or floppy motor control). The loop st.
- `undecodable_bytes` (runtime segment an address): Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed. Kind: disk hardware check. Pass path: The routine checks CIAB_PRB (disk hardware) and likely branches based on disk state. When the check passes, execution continues normally, but the specific branch taken when the check passes cannot be determined without knowing the exact ins.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_system_libraries`: Opens system libraries including exec library, sets up jump table entries for interrupt handlers, configures hardware registers including DMA control, and performs a final jump to execute the initialized code structure.
- `configure_hardware_registers`: Writes predefined values to multiple hardware registers including display control and interrupt settings, then performs a jump to another routine.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_movem_mulu_moveq_movea_jsr_rts`: Short code fragment that saves registers on the stack, then multiplies d0 by 5632 (unsigned), then multiplies d1 by 5632 (unsigned), then loads 1 into d2, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `update_screen_coordinates`: Calculates screen coordinates by multiplying width and height values with a fixed multiplier, adds the results to a global variable, and calls another routine through a function pointer.
- `wait_for_cia_status`: Polls a global variable until bit 6 is zero, provided that bit 7 of the CIAA Port A register is non-zero.

### BehindFloppy

- `initialize_memory_and_libraries`: Allocates memory blocks of specific sizes and initializes system libraries, setting up global variables with allocated pointers and performing hardware register configurations.
- `configure_hardware_and_copy_data`: Configures interrupt and DMA control registers, performs a loop of subroutine calls with decrementing counter, compares data values, and copies a fixed set of bytes from one memory location to another before executing the copied code.
- `frag_move_lea_dbra_jmp_moveq_rts`: Short code fragment that copies 10689 to d7, then loads the address of a fixed memory address into a0, then copies the memory at a3 (advancing a3) to the memory at a0 (advancing a0) (4 times in a row), then loops back while counting down d7, then jumps to another point in the code, then loads 1 into d0, then returns.
- `setup_character_data_2`: Initializes character data by copying word values to memory locations, performing bit manipulation operations, and calling decoding routines with specific parameters.
- `loop_decode_character_2`: Decodes character data in a loop by calling a subroutine 16 times, decrementing a counter each iteration, and processing data through multiple operations including memory addressing and bit shifts.
- `delay_and_setup`: Pauses execution for a specified duration using a delay function, then sets up character data by configuring hardware registers with predefined values and calling subsequent setup routines.
- `configure_display_params`: Configures display parameters by setting specific values in hardware registers related to graphics and video timing, then calls a routine to process character data based on these settings.
- `frag_lea_moveq_clr_addq_dbra_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d0, then clears the memory at a0, then adds 4 to a0, then loops back while counting down d0, then loads the address of a fixed memory address into a0, then copies 376 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then returns.
- `setup_character_data`: Sets up character data by copying word values to memory locations, performing bit manipulation operations, and calling decoding routines with loop counters.
- `loop_decode_character`: Decodes character data in a loop by calling a subroutine 16 times, decrementing a counter each iteration, and processing data through multiple memory addresses.
- `decode_character_data`: Decodes character data using lookup tables and bit manipulation operations, writing the decoded bytes to an output buffer while advancing pointers through a loop.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_movem_lea_movea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies a fixed memory address to a0, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `manage_dma_operations`: Manages DMA operations by configuring hardware registers, controlling bit states of memory locations, and executing loops with conditional branches based on counters and status checks.
- `process_graphics_data`: Processes graphics data by performing bitwise operations on memory values, XORing data with a global variable, and storing results in a destination buffer while counting down registers.
- `frag_move_eor_dbra_andi_rts`: Short code fragment that copies the memory at a3 (advancing a3) to d1, then exclusive-ors d1 into d0, then loops back while counting down d7, then masks d0 with an address, then returns.
- `initialize_graphics_structure`: Initializes various fields of a graphics structure with predefined values, reads a status word from the structure, checks a bit condition, and updates the structure based on that condition.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at a4, then branches if the last result was not zero, then returns.
- `frag_bset_bclr_bsr_rts`: Short code fragment that sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then calls another routine, then returns.
- `frag_bset_bclr_rts`: Short code fragment that sets bit 3 of the memory at a5, then sets bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `frag_bset_btst_beq_bsr_bra_clr_rts`: Short code fragment that sets bit 1 of the memory at a5, then tests bit 4 of the memory at a4, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code, then clears a fixed memory address, then returns.
- `adjust_timing_parameters`: Modifies timing parameters by clearing and setting a bit in memory, performing conditional arithmetic operations, and updating a global variable through a loop with decrementing counters.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 40 to d7, then calls another routine, then loops back while counting down d7, then calls another routine, then returns.
- `frag_tst_bmi_bpl_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was not negative, then returns.
- `frag_bclr_bsr_bset_rts`: Short code fragment that clears bit 0 of the memory at a5, then calls another routine, then sets bit 0 of the memory at a5, then returns.
- `decode_bit_stream_3`: Reads bits from a data stream and decodes them using a lookup table, writing decoded bytes to a destination buffer.
- `decode_bit_stream_2`: Processes a bit stream from a memory buffer using right rotation operations and branch conditions to decode values, then stores decoded byte.
- `decode_bit_stream`: Processes a bit stream from a memory buffer using right rotation operations and branch conditions to decode values, then stores decoded bytes.
- `decode_bits`: Processes bit streams from a memory buffer using right rotation operations and branch conditions to decode values, then stores decoded bytes into another memory area while managing control flow based on bit patterns.
- `frag_ori_bra`: Short code fragment that merges an address into d0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (clr.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_keyboard_interrupt`: Processes a keyboard interrupt by reading the serial data register, updating a global variable based on key mappings, and managing coprocessor jump addresses according to the variable's value.
- `copy_sprite_data`: Copies sprite-related data from a source structure to a custom hardware register block based on bit flags in a word value, and updates global variables accordingly.
- `initialize_sprite_data`: Initializes sprite-related data by copying structured information from tables into memory locations pointed to by a5, using byte values from a4 as indices to select specific entries.
- `copy_sprite_data_3`: Copies sprite-related data from a table into memory locations pointed to by a5, using byte values from a4 as indices to select.
- `copy_sprite_data_2`: Copies sprite-related data from two different tables into memory locations pointed to by a5, using byte values from a4 as indices to select table entries.
- `initialize_object_entry_2`: Initializes an object entry by setting its properties from a template table, clearing the entry's data, and calling initialization routines.
- `manage_object_entry`: Checks if an object entry is valid, copies its data to another location, updates flags and counters, then calls a function pointer stored in the object entry before clearing the original entry.
- `initialize_object_entry`: Initializes an object entry by setting specific bytes in a data structure and calling another routine, then returns.
- `frag_moveq_and_lsl_lea_movea_jmp_rts`: Short code fragment that loads 15 into d1, then masks d1 with a fixed memory address, then shifts d1 left by 2, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to a1, then jumps to the address in a1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics_registers`: Initializes graphics system registers by clearing memory locations, performing arithmetic operations on data from a fixed address, and setting up pointers for different screen layers.
- `initialize_graphics_system`: Initializes various graphics system registers and memory locations with predefined values, sets up memory pointers for different screen layers, and performs several data copying operations between memory regions using loop counters and address calculations.
- `rotate_and_copy_data`: Rotates and copies data between multiple memory regions while updating associated counters and flags.
- `update_dma_structure`: Updates DMA display list structures based on indexed table lookups and performs memory copying operations when certain conditions are met, otherwise it returns.
- `frag_movem_lea_clr_sub_eori_cmpa_blt_cm`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a5, then clears d6, then subtracts the memory at a5 (advancing a5) from d6, then exclusive-ors 6536 into d6, then compares a5 with 38814, then branches if the comparison was less, then compares d6 with a fixed memory address, then jumps to another point in the code.
- `decode_bitstream_data`: Processes bit-stream data from a buffer, performing bitwise operations and conditional decoding based on extracted bits, while writing results to a destination buffer.
- `decode_bitstream`: Processes a bit-stream from a buffer using bitwise operations and conditional decoding, writing results to a destination buffer.
- `decode_bits_2_2`: Processes bit-stream data from a buffer, performing bitwise operations and conditional decoding based on extracted bits, while writing results to a destination buffer.
- `decode_bits_2`: Processes bit-stream data from a buffer, performing bitwise operations and conditional decoding based on extracted bits, while writing results to another memory area.
- `frag_ori_bra_2`: Short code fragment that merges an address into d0, then jumps to another point in the code.
- `frag_movea_clr_sub_eori_cmpa_bcs_lea_cm`: Short code fragment that copies 44502 to a0, then clears d7, then subtracts the memory at a0 (advancing a0) from d7, then exclusive-ors 6366 into d7, then compares a0 with 45990, then branches if the carry flag is set, then loads the address of a fixed memory address into a0, then compares d7 with the memory at an offset from a0, then jumps to another point in the code.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_lea_moveq_sub_eori_cmpa_bcs_cmp_br`: Short code fragment that loads the address of a fixed memory address into a4, then loads 14 into d2, then subtracts the memory at a4 (advancing a4) from d2, then exclusive-ors 453 into d2, then compares a4 with 23602, then branches if the carry flag is set, then compares d2 with a fixed memory address, then jumps to another point in the code.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `process_input_flags`: Processes input flags based on a global variable's value, modifying bitmasks in a global structure and updating counters.
- `xor_sub_add_bytes`: Processes four bytes from a memory location using XOR, subtraction, and addition operations with intermediate results stored in registers.
- `accumulate_xor_bytes`: Accumulates byte values from memory locations using XOR and addition operations while applying bit masking to the final result.
- `wait_vposr_sync`: Waits for vertical retrace status register to reach specific values by polling until it equals -1, then -2, decrementing a counter each time.
- `frag_jmp_movea_rts`: Short code fragment that jumps to another point in the code, then copies the top of the stack to a3, then returns.
- `setup_dma_structure`: Initializes a DMA structure by setting up pointers, calculating addresses through multiplication and addition, and configuring hardware registers.
- `initialize_dma_structure`: Initializes a DMA structure by setting up pointers, calculating addresses through multiplication and addition, and configuring hardware registers including CIAA_PRA.
- `disable_dma_channels`: The routine writes to a global variable five times, the last write storing a value that sets bit 15.
- `update_gate_state`: Increments a global counter and conditionally clears a flag based on comparison with another value.
- `update_audio_parameters`: Reads audio configuration data from a table using index values, performs bit manipulations on input data, and stores computed results into memory locations.
- `process_object_data`: Reads object properties from a table using index values, performs bit manipulations on input data, and stores computed results into memory locations.
- `process_input_condition`: Reads a value from a structure, performs bit operations and conditional checks based on that value, updates fields in the structure, and stores results in another location.
- `process_input_condition_2`: Reads a value from a structure, performs bit operations and conditional checks based on that value, updates fields in the structure, and stores the result at a specific memory location.
- `lookup_and_adjust_value`: Performs a lookup in a table based on input conditions, adjusts an index value according to bit tests, and stores the resulting value in a global variable.
- `adjust_and_lookup`: Adjusts a value in memory based on input conditions and performs a lookup in a table to determine a result, which is then stored in another memory location.
- `calculate_and_store_value`: Processes input data through bitwise operations and arithmetic calculations to produce a result, which is then stored in memory.
- `process_input_data`: Processes input data through bitwise operations and arithmetic calculations to produce a result, which is then stored in memory.
- `store_nibble_value`: Extracts the lower nibble from a byte in memory and stores it at a specific offset in another memory area.
- `negate_and_advance_string`: The routine updates a signed byte field using a nibble from a byte at offset 1F and a table of values, then clears the field if its high bit is set.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 3 into d0, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_move_rts`: Short code fragment that copies the memory at a1 to a0, then copies the memory at an offset from a0 to the memory at an offset from a1, then returns.
- `setup_copper_list`: Configures a copper list by setting up various hardware registers and handling conditional logic based on input parameters, with potential interrupt setup.
- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_jmp`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
