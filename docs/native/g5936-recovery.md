# Game 5936 (obliterator (1988)(psygnosis)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05936). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908728 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 67 of 67 named (0 author symbols), 67 of 67 described (33 by rule, 30 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 289 of 289 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1536 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1083 of 1083 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7870 |
| code | 5220 |
| data | 872598 |
| unused | 23040 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Obliterator (1988)(Psygnosis)[cr].adf:bootblock | 1 | 130 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 193 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 411 | 18 |
| Obliterator (1988)(Psygnosis)[cr].adf bytes 11264-12800 (code never loaded by a reference run) | 1 | 338 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |

## Cases handled

- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: custom-format (non-DOS) disk, 1713 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 280 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: bytes 11264-12800 look like code no run loaded: recovered position-independently (load address unknown)
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: 1 logged loads cover 1536 bytes of the image
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: 10 track-loaded blocks found in recovered runtime segments and classified through them
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: blocks 3-19 (bytes 1536-10240) outside the filesystem hold data, not code (opcode density 0.026, entropy 4.89)
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: blocks 26-154 (bytes 13312-79360) outside the filesystem hold data, not code (opcode density 0.029, entropy 6.17)
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: blocks 164-242 (bytes 83968-124416) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.27)
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: blocks 244-1515 (bytes 124928-776192) outside the filesystem hold data, not code (opcode density 0.009, entropy 5.64)
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: blocks 1518-1528 (bytes 777216-782848) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.16)
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: blocks 1535-1535 (bytes 785920-786432) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.16)
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: blocks 1540-1715 (bytes 788480-878592) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.64)
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: blocks 1727-1739 (bytes 884224-890880) outside the filesystem hold data, not code (opcode density 0.026, entropy 5.35)
- obliterator (1988)(psygnosis)[cr]/Obliterator (1988)(Psygnosis)[cr].adf: blocks 1749-1750 (bytes 895488-896512) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.51)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 24 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- `store_code_and_delay` (bootblock): Stores a fixed code byte in a global and then runs a fixed countdown delay loop before returning, touching a CIA port register. Kind: disk hardware check. Pass path: jsr an address(pc) followed by jsr an address(pc) and moveq #an address, d0.
- `frag_bclr_bset_jsr_bra` (bootblock): Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code. Kind: disk hardware check. Pass path: The routine clears bits in CIAB_PRB (likely to assert a drive motor or select a disk side), then waits for a bit in CIAA_PRA to become zero (possibly waiting for a disk sync mark or index pulse). If the check passes, it continues execution .
- `setup_disk_transfer` (bootblock): Configures disk transfer parameters by setting up registers, waiting for interrupt signals, and performing conditional operations based on hardware status. Kind: disk track sync check. Pass path: The routine sets up disk transfer with specific ADKCON, DSKLEN, and DSKPTH values, waits for a disk interrupt (via CIAB_ICR and CUSTOM_INTREQR), and then calls u0__sub_0254(). If the check passes, execution continues normally, likely loadin.
- `frag_bset_bclr_jsr_bra` (bootblock): Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code. Kind: disk hardware check. Pass path: jsr an address(pc) followed by bra.b an address.
- `initialize_display` (bootblock): Initializes display-related variables and clears a bit in a global control register, then jumps to a fixed address in memory. Kind: disk hardware check. Pass path: the execution continues normally through the instructions after the call, with d2 being processed and stored to memory.
- `rotate_and_shift_data` (runtime segment an address): Rotates data through two word locations using rotate left operations, then returns a calculated value based on input. Kind: disk hardware check (DSKPTH). Pass path: branch taken when 'tst.b an address(a1)' is non-zero, leading to execution continuing past the 'beq.b an address' instruction.
- `output_port_sequence` (Obliterator (1988)(Psygnosis)[cr].adf bytes 11264-12800 (code never loaded by a reference run)): Writes specific byte values to a CIA port register in sequence, followed by a countdown loop for timing delay. Kind: disk hardware check. Pass path: CIAB_PRB writes with specific values followed by a delay loop - check passes if hardware responds correctly to these port writes and delays.
- `frag_bclr_bset_jsr_bra_subq_beq` (Obliterator (1988)(Psygnosis)[cr].adf bytes 11264-12800 (code never loaded by a reference run)): Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code, then subtracts 1 from d6, then branches if the last result was zero, then calls another routine, then jumps to another point in the code. Kind: disk hardware check. Pass path: The routine clears bits in CIAB_PRB to assert chip select lines and then waits for a signal from CIAA_PRA (bit 5) to go low, indicating a successful hardware interaction. If the check passes, execution continues normally after the loop..
- `setup_disk_transfer_2` (Obliterator (1988)(Psygnosis)[cr].adf bytes 11264-12800 (code never loaded by a reference run)): Configures disk transfer parameters by writing specific values to CIA and custom hardware registers. Kind: disk track sync check. Pass path: The routine waits for a specific interrupt flag (INTREQR & 2) to be set, indicating successful disk transfer completion. If this condition is met before timeout (100000 iterations), it proceeds to call sub_0398(), suggesting the protection .
- `frag_bset_bclr_jsr_bra_2` (Obliterator (1988)(Psygnosis)[cr].adf bytes 11264-12800 (code never loaded by a reference run)): Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code. Kind: disk track check. Pass path: jsr an address(pc) followed by bra.b an address (the check passes and continues execution).
- `write_port_sequence` (Obliterator (1988)(Psygnosis)[cr].adf bytes 11264-12800 (code never loaded by a reference run)): Writes specific byte values to a CIA port register in sequence, followed by a countdown loop that creates a timing delay. Kind: disk track check. Pass path: CIAB_PRB writes followed by delay loop - check passes if hardware responds correctly.
- `initialize_disk_system` (Obliterator (1988)(Psygnosis)[cr].adf bytes 11264-12800 (code never loaded by a reference run)): Initializes disk system registers and performs multiple hardware setup operations including memory allocation, data processing, and interrupt configuration. Kind: disk hardware initialization with sync/checksum trap. Pass path: The routine initializes disk hardware registers (ADKCON, DSKLEN, DSKPTH) and waits for specific interrupt flags. A successful check would proceed through the loop that waits for CIA interrupts and then sets up the disk system for normal ope.

## Functions


### Obliterator (1988)(Psygnosis)[cr].adf:bootblock

- `frag_lea_move_nop`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 9984 to the status register, then pauses for one no-operation step (2 times in a row).
- `setup_dma_and_interrupts`: Configures DMA and interrupt settings by writing specific values to control registers, sets up a memory area by clearing words in a loop, and then calls several initialization routines before branching to a final address.
- `frag_move_jsr_dbra_movea_rts_btst_bne`: Short code fragment that copies a0 to the stack, then calls another routine (2 times in a row), then loops back while counting down d0, then copies the top of the stack to a0, then returns, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `store_code_and_delay`: Stores a fixed code byte in a global and then runs a fixed countdown delay loop before returning, touching a CIA port register.
- `frag_bclr_bset_jsr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `setup_disk_transfer`: Configures disk transfer parameters by setting up registers, waiting for interrupt signals, and performing conditional operations based on hardware status.
- `frag_bset_bclr_jsr_bra`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_btst_beq_bsr_jsr_bra`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code (2 times in a row).
- `frag_move_dbra_rts`: Short code fragment that copies d7 to the stack, then copies 5000 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `process_data_blocks`: Processes data blocks by comparing values, calculating addresses, and copying data between memory locations in a loop.
- `initialize_display`: Initializes display-related variables and clears a bit in a global control register, then jumps to a fixed address in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jmp_dbra_move_rts_bclr_btst_bne`: Short code fragment that jumps to another point in the code, then loops back while counting down d7, then copies the top of the stack to d7, then returns, then clears bit 5 of a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `delay_loop_with_trap`: Executes a countdown loop that makes repeated trap calls with a fixed counter value, then returns immediately after completing the iterations.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bset_btst_movem_movea_bra`: Short code fragment that sets bit d1 of the memory at an offset from a0, then tests bit d2 of the memory at an offset from a0, then saves registers on the stack, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a5 to a0, then jumps to another point in the code.
- `configure_blitter_dma_channels`: Loads two pointers from a global variable at offsets -24 and -20 of the frame pointer, then calls a blitter DMA configuration routine five times in succession, advancing both source and destination pointers by 8000 decimal between each call.
- `configure_blitter_dma`: Writes specific values to various blitter control registers including DMA configuration, bitplane control, and addressing parameters to prepare for graphics operations.
- `copy_memory_blocks`: Copies data between memory locations using multiple nested loops with different step sizes and performs memory transfers in a complex pattern across several blocks.
- `frag_move_subq_bne_rts`: Short code fragment that copies d1 to the stack, then copies 12288 to d1, then subtracts 1 from d1, then branches if the last result was not zero, then copies the top of the stack to d1, then returns.
- `frag_movem_movea_ext_lea_cmp_beq_adda_b`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a0, then sign-extends d0, then loads the address of the memory at an offset from a0 into a1, then compares d1 with the memory at a1, then branches if the last result was zero, then adds 12 to a1, then jumps to another point in the code.
- `frag_sub_asl_add_move_lea_movem_rts`: Short code fragment that subtracts the memory at an offset from a1 from d0, then shifts d0 left by 2, then adds the memory at an offset from a1 to d0, then copies an indexed entry from a0 to d0, then loads the address of an indexed entry from a0 into a0, then restores saved registers from the stack, then returns.
- `clamp_viewport_coordinates`: Stores two input values from d0 and d1 into a four-word global structure, then adds the word at offset 0 of the table in a1 shifted left by 3 to the third word and the word at offset 2 incremented by 1 to the fourth word.
- `execute_trap_sequence`: Executes a sequence of trap instructions with specific delay values, then calls another routine multiple times before looping back to repeat the process.
- `short_delay_loop`: Runs a brief countdown loop that executes trap instructions with a fixed counter value, then returns immediately after completing the iterations.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 137 to d0, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns (2 times in a row).
- `frag_lea_movea_jmp`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_move_movea_moveq_jsr_rts`: Short code fragment that copies a5 to the stack, then copies the memory at an offset from a5 to a0, then loads 0 into d0, then calls another routine, then copies the top of the stack to a5, then returns.
- `call_function_through_pointer`: Saves the current stack frame, calls a function through an indirect pointer at a fixed offset from the stack frame, executes a trap instruction, and restores the stack frame before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_st_rts_bra`: Short code fragment that sets the memory at an offset from a3 to all ones, then returns, then jumps to another point in the code, then returns.
- `process_graphics_data`: Processes graphics data by reading from memory locations, performing arithmetic operations on values, updating counters, and writing results to display buffers with conditional logic based on various flags and comparisons.
- `update_and_branch`: Reads a word value from memory, uses it as an offset to access another memory location, performs a test operation, and branches conditionally based on the result before updating a counter and branching unconditionally.
- `frag_clr_move_bset_bra`: Short code fragment that clears the memory at an offset from a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then sets bit 1 of the memory at an offset from a0, then jumps to another point in the code.
- `update_and_branch_2`: Updates a word value at offset 1C of the structure in a0 and stores a long value from a1 to offset 4 of that structure, then conditionally branches based on a global variable's status byte.
- `frag_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_st_move_clr_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_sf_bra`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_st_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then jumps to another point in the code.
- `frag_sf_bra_2`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `configure_audio_channel_from_descriptor`: Disables audio DMA via ADKCON, stores the descriptor index into a global variable, and sets an active flag byte in a parallel table indexed by that value.
- `initialize_blitter_sprite_entry`: Clears byte 24 of the structure in a1, writes d2 to DMACON, stores 64 as a word through a0, then copies 11 words from a table indexed by d0 into the structure at a1 using a loop.
- `frag_moveq_move_lea_subq_bmi_adda_bra`: Short code fragment that loads 0 into d7, then copies a location in the code to d7, then copies d7 to d1, then loads the address of a location in the code into a1, then subtracts 1 from d1, then branches if the last result was negative, then adds 38 to a1, then jumps to another point in the code.
- `setup_audio_channel_dma`: Clears byte 24 of the structure in a1, stores d0 into byte 21, enables DMA via DMACON with bit d7 set, then masks d0 to 7 bits and indexes a table with stride 10 to read a byte into offset 18.
- `frag_move_addi_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds 9216 to d0, then copies d0 to the memory at an offset from a6, then copies 512 to the memory at an offset from a6, then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies 256 to d0, then loops back while counting down d0, then returns.
- `rotate_and_shift_data`: Rotates data through two word locations using rotate left operations, then returns a calculated value based on input.
- `disable_dma_channels`: Clears the DMA control register to disable all DMA channels by setting bit 15 to zero.

### Obliterator (1988)(Psygnosis)[cr].adf bytes 11264-12800 (code never loaded by a reference run)

- `initialize_hardware`: Initializes hardware registers including CIA port directions, DMA control, interrupt enable, and interrupt request registers.
- `setup_graphics_registers`: Initializes multiple graphics hardware registers including bitplane pointers, display window settings, and coprocessor addresses with fixed values.
- `frag_lea_move_nop_2`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 9984 to the status register, then pauses for one no-operation step (2 times in a row).
- `reset_and_jump_to_chipset`: Raises the interrupt priority level to 7, disables all DMA by writing 32767 to DMACON then re-enables specific channels with 33296, clears all pending interrupts, sets the stack pointer to absolute address an address, and clears 32 words starting at the color register area.
- `frag_move_jsr_dbra_movea_rts_btst_bne_2`: Short code fragment that copies a0 to the stack, then calls another routine (2 times in a row), then loops back while counting down d0, then copies the top of the stack to a0, then returns, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `output_port_sequence`: Writes specific byte values to a CIA port register in sequence, followed by a countdown loop for timing delay.
- `frag_bclr_bset_jsr_bra_subq_beq`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code, then subtracts 1 from d6, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `setup_disk_transfer_2`: Configures disk transfer parameters by writing specific values to CIA and custom hardware registers.
- `frag_bset_bclr_jsr_bra_2`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_btst_beq_bsr_jsr_bra_2`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code (2 times in a row).
- `frag_move_dbra_rts_2`: Short code fragment that copies d7 to the stack, then copies 5000 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `write_port_sequence`: Writes specific byte values to a CIA port register in sequence, followed by a countdown loop that creates a timing delay.
- `process_data_blocks_3`: Processes 10 sets of data blocks by copying 128 words from a source table to memory locations at offsets 160 and 240, using a loop that iterates 256 times.
- `process_data_blocks_2`: Processes data blocks by copying bytes from a source table to memory locations at offsets 160 and 240, using a loop that iterates 256 times.
- `initialize_disk_system`: Initializes disk system registers and performs multiple hardware setup operations including memory allocation, data processing, and interrupt configuration.
- `frag_move_lsr_bsr_rts`: Short code fragment that copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine, then returns.
- `interleave_bits_and_store`: Masks and interleaves alternating bits from d0, conditionally clears its top bit based on a flag, then stores the result through a1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
