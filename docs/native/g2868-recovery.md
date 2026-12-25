# Game 2868 (Beyond the Ice Palace): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02868). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (914048 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 58 of 58 named (0 author symbols), 58 of 58 described (23 by rule, 33 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 983 of 983 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1275 of 1275 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5861 |
| code | 4530 |
| data | 101447 |
| padding | 930 |
| unused | 801280 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Beyond the Ice Palace.adf:load | 2 | 152 | 5 |
| Beyond the Ice Palace.adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 473 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 82 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 46 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 512 | 27 |

## Cases handled

- runtime segment an address (play-lgpc01): 348 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 58 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 46 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 383 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 branch displacement
- Beyond the Ice Palace/Beyond the Ice Palace.adf:load: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- `configure_dma_and_audio` (runtime segment an address (play-lgpc01)): Sets bit 0 of the CIAA_PRA register and sets the audio control register to all ones, then calls a routine to store a value in a global variable, performs a loop to calculate a DMA mask, and copies 11 words from a table to a destination. Kind: DMA/Audio hardware configuration for custom disk access. Pass path: The routine proceeds to initialize DMA and audio registers, likely setting up a custom timing or audio-based verification loop/mechanism characteristic of Amiga disk protection..
- `process_bitmask_and_audio_registers` (runtime segment an address (play-lgpc01)): Calculates a value by masking and shifting a byte from a global variable, performs a bitwise rotation on two words from a table, and then checks four different bytes to conditionally call a routine with specific hardware register addresses and values. Kind: bitstream/timing-based disk signature check. Pass path: beq.b an address.

## Functions


### Beyond the Ice Palace.adf:load

- `initialize_system`: Disables interrupts, configures DMA control registers, sets up stack and memory pointers, copies data from one location to another using a loop, then jumps to a specific address.
- `decode_bitstream`: Reads compressed bit data from a table, shifts values right while processing bits, and writes decoded bytes to a destination buffer.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_right_bits_with_early_exit`: The routine shifts a 32-bit value right by one bit repeatedly, loading a new 32-bit word from a table pointed to by a pointer each time the shifted value becomes zero, and stops early if a counter reaches -1.
- `initialize_library`: Opens a library using OldOpenLibrary, then waits for specific joystick button states before setting a global variable to 4660 and returning.

### Beyond the Ice Palace.adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_invert_data`: Copies 97 words from a source table to a destination table in five segments, inverting the first word of the first segment.
- `frag_bsr_movem_lea_movea_bra`: Short code fragment that calls another routine, then saves registers on the stack, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a2, then jumps to another point in the code.
- `calculate_address_offset`: Saves registers to the stack, loads the custom chip address into a0, and calculates a new address in a1 using a multiplication and an addition before branching to another routine.
- `calculate_blit_parameters`: Saves registers, calculates a base address using a multiplication and an offset, and then compares a value in d1 to 64 to determine a specific offset and address for a subsequent routine call.
- `calculate_bitmask_values`: Compares d1 to 177 and, if greater, calculates a value in d3 using negation, addition, and bit shifting; it then checks the sign of d0 to calculate a value in d6 using negation, bitwise AND, and logical shift right.
- `update_structure_fields`: Calculates values based on input registers and writes them to a structure at offset 64, then enters a loop that calls another routine to populate several fields in a structure.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `copy_and_invert_words`: Copies 81 words from a source table to a destination table in five segments, inverting the first word of the first segment.
- `frag_bclr_move_rts`: Short code fragment that clears bit 6 of a fixed memory address, then copies 127 to a fixed memory address, then copies 136 to a fixed memory address, then returns.
- `handle_keyboard_interrupt`: Reads a byte from the keyboard serial register, modifies it via bitwise operations, and writes the result to a table at an offset determined by the input, then clears an interrupt bit and returns via an exception.
- `process_joystick_input`: Reads joystick port data, calculates a bitmask based on direction and button states, and uses a lookup table to update a global variable and several other memory locations.
- `frag_tst_beq_clr_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then copies 12 to a fixed memory address, then copies 11 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_movea_bsr`: Short code fragment that copies a0 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a0, then copies a fixed memory address to a6.
- `execute_blt_graphics_sequence`: Calculates memory offsets, configures several hardware registers for bitblock transfer, and enters a loop that calls another routine and updates hardware registers to perform multiple graphical transfers.
- `wait_for_bit_clear`: Loops while bit 6 of a byte at offset 2 of a structure pointed to by a5 is set, otherwise it returns.
- `render_font_glyph_columns`: Sets up Amiga blitter registers for a 512-by-2 pixel transfer, then loops over a font data buffer converting each byte to a character index (mapping lowercase to uppercase via bitwise OR with 32, and replacing out-of-range or non-printable values with a period at index 46).
- `initialize_and_copy_data_buffers`: Clears a large block of memory starting at a global variable and populates several structured buffers by copying data from a table.
- `trigger_trap_and_loop`: Executes a trap instruction, clears a word in a global variable, and if the value is not three, returns; otherwise it enters an infinite loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_tst_bne_beq_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then calls another routine, then tests d0, then branches if the last result was zero, then returns.
- `map_character_to_value`: Iterates through a table of 128 bytes using a loop, performs transformations on the byte found at the index in d0, and returns the resulting value in d0.
- `transform_bytes_via_logic`: Reads two bytes from a structure, performs a series of bitwise rotations and XOR operations, and writes the modified bytes back to the same structure locations.
- `frag_move_rts`: Short code fragment that copies 53800 to a fixed memory address, then returns.
- `initialize_memory_blocks`: Writes a 16-bit value from d0 to a structure at offset 0, then calculates and writes three subsequent values at offsets 8, 16, and 24 by adding 8000 to the previous value, and finally updates a global pointer based on a comparison.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_trap_and_test`: Calls a routine at offset 1e, executes a trap, clears a 32-bit value at a global address, and branches if that value is zero.
- `copy_and_or_data_blocks`: Performs multiple nested loops to copy 16-bit words from a source table to a destination structure at specific offsets, and then performs bitwise OR operations between a source table and the destination structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_5`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_6`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `update_structure_from_table`: Sets bit 0 of the CIAA_PRA register, calls two routines, and then enters a loop that runs four times to populate a structure with values derived from a table and a pointer.
- `reset_audio_hardware`: Clears several memory locations, enables DMA channels, sets the audio control register, and sets all four audio volume registers to zero.
- `set_status_flags`: Checks four bytes at specific offsets from a pointer in a3 and, if a byte is non-zero, sets a corresponding byte to 1 at a different offset from that same pointer.
- `set_dma_channels`: Checks a byte at offset 1463 of a structure in a3; if non-zero, it sets the audio control register to all ones and enters a loop to set bits in d1 before writing d1 to the DMA control register.
- `update_audio_dma_parameters`: Iterates through a table to update audio channel parameters, including starting positions and lengths, and writes these values to the custom audio registers and DMA control registers.
- `update_audio_parameter_offset`: Reads a word from an offset in a structure, adds it to a pointer found at an offset in the same structure, and tests the word at the resulting address.
- `frag_clr_move_bset_bra`: Short code fragment that clears the memory at an offset from a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then sets bit 1 of the memory at an offset from a0, then jumps to another point in the code.
- `modify_structure_and_pointer`: Copies a word from one offset to another within a structure, stores a long value in a fourth offset, and loads a long value from a constant address into a register.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_sf_bra`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_st_move_clr_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_sf_bra_2`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then copies 0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then sign-extends d0, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `parse_hunk_table`: If a byte at offset 1464 of a3 is zero, it iterates through a table to calculate and store values in a structure, then performs two loops to fill memory with specific 16-bit patterns and updates several offsets in a3.
- `configure_dma_and_audio`: Sets bit 0 of the CIAA_PRA register and sets the audio control register to all ones, then calls a routine to store a value in a global variable, performs a loop to calculate a DMA mask, and copies 11 words from a table to a destination.
- `copy_and_update_structure`: Sets a byte at offset 24 of a1 to zero, writes d2 to the DMA controller, copies 11 words from a source to a1, updates several fields in a1 based on a table lookup, and performs a loop to write values to a1.
- `process_bitmask_and_audio_registers`: Calculates a value by masking and shifting a byte from a global variable, performs a bitwise rotation on two words from a table, and then checks four different bytes to conditionally call a routine with specific hardware register addresses and values.
- `update_dma_control_register`: Decrements a byte at offset 18 of a pointer in a1 and, if non-zero, branches to an earlier instruction; otherwise, it performs a series of register transfers from a structure pointed to by a4 into d2, a0, a4, a6, and a8, then writes d2 to the DMA control register with bits 15 and 9 set.
