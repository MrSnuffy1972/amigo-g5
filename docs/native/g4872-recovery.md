# Game 4872 (Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04872). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 33 of 33 named (1 author symbols), 33 of 33 described (11 by rule, 16 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 68 of 68 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1038 of 1038 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 380731 |
| code | 3232 |
| data | 412694 |
| padding | 3087 |
| unused | 101376 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:demo | 3 | 483 | 17 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:type | 2 | 117 | 2 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:cls | 2 | 20 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:wait | 2 | 392 | 12 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:bootblock | 1 | 26 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `__H0_org` (demo): Initializes game resources by allocating memory, opening libraries, and setting up hardware registers. Kind: disk hardware check. Pass path: The routine initializes hardware registers and manipulates CIAB_PRB in a way that suggests a disk drive or hardware state verification. If the check passes (i.e., the expected hardware state is found), execution continues normally, otherwis.

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:demo

- `__H0_org`: Initializes game resources by allocating memory, opening libraries, and setting up hardware registers.
- `copy_memory_and_loop`: Copies data from a source location to a destination location in a loop, then writes a fixed value to a color register and sets a bit in a hardware port before entering an infinite loop.
- `update_counter_and_interrupt`: Increments one counter while decrementing another, and if the second counter becomes negative it resets it to 5 and updates an interrupt request register based on a global condition.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `update_color_and_data`: Toggles a high bit in a global word value, copies data between memory locations based on the updated value, and transfers color values from a table to a hardware register.
- `configure_display_registers`: Initializes display register values by writing data to custom hardware registers at specific memory locations.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `memory_access_pattern`: Performs a series of memory accesses using indexed addressing modes, modifies bytes with bitwise operations, and performs bit tests on registers without returning.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `initialize_dma_and_interrupts`: Initializes DMA and interrupt settings by checking a hardware register, setting various control registers, and updating structure fields based on conditional logic before returning.
- `initialize_structure_fields`: Initializes various fields of a structure by copying values from registers to specific offsets, setting fixed values at certain locations, and writing predefined constants to multiple memory addresses with different sizes.
- `decode_demo_data`: Processes compressed demo data by reading bytes from a buffer, decompressing them into memory locations, and handling branching instructions based on decoded values.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_compressed_data`: Decodes compressed pixel data from a buffer, writing values to multiple memory locations while handling repeat counts and offset-based addressing.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:cls

- `open_dos_library`: Opens the DOS library through a function pointer stored in a global and calls a library entry on the result, returning the outcome of a second call or a fixed code of twenty when a flag is set.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:wait

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value in a field, writes a header with that value, fills a buffer with sequential words, and sets up a stack frame for a subsequent call.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `process_input_byte_2`: Reads a byte from a table using an index, stores it in a structure, then performs conditional operations based on the byte value before updating internal state.
- `process_input_byte`: Reads a byte from a table using an index, stores it in a structure, then performs conditional operations based on the byte value before updating counters and indices.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_velocity`: Calculates and stores updated velocity values based on position differences and table lookups, then performs a conditional jump to another routine.
- `validate_input_range`: Checks if input characters fall within specific numeric ranges and performs conditional operations based on those checks, updating internal state variables.
- `validate_and_process_input`: Checks if input characters fall within specific numeric ranges and performs conditional operations based on those checks, updating internal state variables accordingly.
- `update_position`: Updates position values based on table lookups and arithmetic operations, then performs conditional jumps based on comparison results.
- `initialize_rendering_loop`: Sets up initial values for counters and performs a series of operations including memory accesses and function calls.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX][v SystemZ v5.4][a hacktxt].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
