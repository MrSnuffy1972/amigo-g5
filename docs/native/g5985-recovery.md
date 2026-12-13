# Game 5985 (spindizzy worlds (1989)(activision)[cr hz]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05985). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (904896 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 46 of 46 named (0 author symbols), 46 of 46 described (16 by rule, 16 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1078 of 1078 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1361 of 1361 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 3854 |
| data | 1050 |
| padding | 920 |
| unused | 899072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Spindizzy Worlds (1989)(Activision)[cr HZ].adf:bootblock | 1 | 13 | 1 |
| logged disk load from Spindizzy Worlds (1989)(Activision)[cr HZ].adf boot-block load | 1 | 89 | 4 |
| logged disk load from Spindizzy Worlds (1989)(Activision)[cr HZ].adf boot-block load | 1 | 119 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1140 | 24 |

## Cases handled

- spindizzy worlds (1989)(activision)[cr hz]/Spindizzy Worlds (1989)(Activision)[cr HZ].adf: the boot block reads 23552 bytes from disk offset 856064 to an address (found statically); recovered as a unit
- spindizzy worlds (1989)(activision)[cr hz]/Spindizzy Worlds (1989)(Activision)[cr HZ].adf: the boot block reads 1024 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 1005 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- spindizzy worlds (1989)(activision)[cr hz]/Spindizzy Worlds (1989)(Activision)[cr HZ].adf: 2 logged loads cover 0 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Spindizzy Worlds (1989)(Activision)[cr HZ].adf:bootblock

- `load_chip_segments_and_jump`: Sets up two chip memory segments via Exec SetClr function (offset -456 from the Exec base in a6): first loads a segment of length 23552 at chip address a fixed address with type flag 2 and clear mask a fixed address, then calls the loaded code at that address.

### logged disk load from Spindizzy Worlds (1989)(Activision)[cr HZ].adf boot-block load

- `frag_movem_bsr_move_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies 36 to a fixed memory address, then returns.
- `decode_rle_bitstream_to_buffer`: Reads control bits from the packed bit stream via the depacker bit-reader routines and decodes RLE-style data into a buffer pointed to by a global pointer, growing backwards.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Spindizzy Worlds (1989)(Activision)[cr HZ].adf boot-block load

- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a2, then copies 1023 to d7, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then loops back while counting down d7, then jumps to another point in the code.
- `initialize_display_and_clear_chip_memory`: Writes four word values to offsets 146, 148, 142, and 144 of the structure in a6 (custom chip color registers), stores a pointer to a code table at offset 128, clears words at offsets 256 through 266, and then zeroes eight consecutive longwords starting at chip memory address a fixed address.
- `frag_move_ori_rts`: Short code fragment that copies a location in the code to d0, then merges 51200 into d0, then copies d0 to a fixed memory address, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to the memory at a0, then copies 32767 to a fixed memory address, then returns.
- `handle_serial_interrupt_commands`: Reads INTREQR and checks bit 11; if clear it fills a color register area with a loop, otherwise it acknowledges the interrupt by writing to INTREQ, reads SERDATR, and dispatches based on the received byte value.
- `frag_move_st_clr_dbra_movea_bra`: Short code fragment that copies 16383 to d0, then sets a fixed memory address to all ones, then clears a fixed memory address, then loops back while counting down d0, then copies a location in the code to a0, then jumps to another point in the code.
- `frag_bsr_movea_move_movem_rte`: Short code fragment that calls another routine (2 times in a row), then copies d0 to a0, then calls another routine, then copies a0 to the memory at an offset from a7, then restores saved registers from the stack, then returns from the exception.
- `copy_bytes_into_buffer_in_loop`: Calls another routine to obtain a destination pointer into a0, then enters a loop that calls another routine three times per iteration to fetch 3-byte values, storing each byte through the post-incremented pointer in a0.
- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `store_masked_values_into_structure`: Calls another routine three times to fetch longword values, masks each result (the first with bit 0 cleared, the other two with the low byte cleared), and stores them at offsets 40, 36, and 44 of a global structure loaded into a1.
- `frag_bsr_move_lea_bra`: Short code fragment that calls another routine, then copies 3 to the memory at an offset from a1, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_bsr_move_lea_bra_2`: Short code fragment that calls another routine, then copies 2 to the memory at an offset from a1, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d1, then tests bit 14 of d1, then branches if the last result was zero, then copies 2048 to a fixed memory address, then copies d1 to d0, then returns.
- `frag_bsr_lsl_bra`: Short code fragment that calls another routine, then shifts d0 left by 8, then calls another routine, then shifts d0 left by 8, then calls another routine, then shifts d0 left by 8, then jumps to another point in the code.
- `frag_beq_clr_movea_bra`: Short code fragment that branches if the last result was zero, then clears a fixed memory address, then copies the top of the stack to a0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_global_and_trap`: Stores the address of its own routine in a global variable and then issues a trap-zero instruction.
- `main_frame_loop_with_input_check`: Saves all registers, raises the interrupt priority to supervisor level 7, calls an initialization routine, then lowers priority to level 4.
- `initialize_structure_from_pointer`: Waits for bit 6 of a byte at offset 2 of a6 to clear, then writes several longwords and words to offsets 40, 44, 50, 54, 64, and 58 of a6 using values derived from a pointer in a1.
- `load_chip_segment_from_disk`: Increments a global pointer and reads the byte it points to; if zero, it replaces the pointer with an address from a table.
- `update_sprite_data`: Loops nineteen times, reading signed word offsets from a table (falling back to a default table entry for negative values), computing screen positions by adding a base offset and subtracting fixed pixel amounts, and storing the resulting coordinates and control words into successive sprite descriptor entries in a structure pointed to by a6.
- `decrement_counter_and_cycle_pointer`: Decrements a byte counter at offset 19346 of the structure in a5 and, when it goes negative, resets it to 1.
- `frag_movea_addq_moveq_adda_dbra_rts`: Short code fragment that copies a location in the code to a0, then adds 1 to a0, then loads 24 into d0, then adds 1 to the memory at a0, then adds 2 to the memory at an offset from a0, then adds 4 to the memory at an offset from a0, then adds 32 to a0, then loops back while counting down d0, then returns.
- `adjust_word_arrays_with_offset`: Checks a flag at offset 19345 of the structure in a5; if set, it calls another routine three times to process word arrays with counts of 14, 2, and 11 elements.
- `clamp_word_array_with_minimum`: Loops d0+1 times, subtracting 273 from each 16-bit word pointed to by a1 and replacing it with the corresponding word from the source array in a0 if the result is less than that source value.
- `frag_lea_move_mulu_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 259 to d0, then copies the memory at a0 to d1, then multiplies d1 by 40 (unsigned), then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `fill_buffer_with_data`: Fills a buffer with sequential data including characters, calculated values, and aligned data structures through a loop that processes 100 iterations.
- `populate_data_structure`: Loops 100 times to write a 32-bit value and a 16-bit value into a destination buffer, periodically updating the destination pointer and a secondary table.
- `initialize_hardware_and_call_setup`: Reads DMACONR and INTENAR, saves them with bit 15 set into global variables, then loops 9 times adding a base address to entries in a pointer table.
- `initialize_complex_data_tables`: Performs several operations to initialize multiple tables with swapped 16-bit values, specific constants, and pointers, finally storing a pointer and a zero word into a structure in a6.
- `configure_hardware_and_pointers`: Writes 32767 to offsets 150 and 154 of a6, writes two 32-bit pointers to specific memory locations, sets bits in the interrupt control registers, and stores two 16-bit values and a pointer into a structure in a6.
- `expand_table_with_indexed_data`: Performs a nested loop where the outer loop runs 8 times and the inner loop runs 40 times, using a byte from an index table to calculate an offset multiplied by 11 into a large data table, then copies 11 bytes from that computed location into a destination buffer at offsets 0, 40, 80, 120, 160, 200, 240, 280, 320, 360, and 400.
- `update_swapped_values`: Swaps two 32-bit values from a table, subtracts 40 from one of them, and stores the resulting words and their swapped high words into a second table, then sets bit 5 of the interrupt request register and returns from an interrupt.
- `frag_movem_move_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then calls another routine, then restores saved registers from the stack, then copies 8192 to a fixed memory address, then returns from the exception.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code (2 times in a row).
- `clear_audio_registers_and_dma`: Clears a word at offset 302 of the code segment, zeroes four audio channel length registers (AUD0LEN through AUD3LEN), writes 15 to DMACON to enable DMA channels, and clears bit 1 in CIAA_PRA. It then returns immediately.
- `update_dma_control_structure`: Updates a control structure by reading data from a table using an index and bit-shift, then writes values to various offsets within the structure, including updating the DMA control register via a global variable.
- `parse_command_stream`: Iterates through a command stream in a structure, performing various actions based on opcode bytes such as updating DMA control registers, loading pointers from a table into a structure, or modifying bitfields.
- `store_byte_and_set_flags`: Stores a byte from a global variable at address a fixed address into the byte one position before the pointer in a3, then ORs a 24-bit constant (value an address) into the longword four bytes before that pointer, setting multiple flag bits in a single operation.
