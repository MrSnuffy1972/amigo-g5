# Game 4862 (Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04862). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 20 of 20 named (1 author symbols), 20 of 20 described (7 by rule, 9 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 68 of 68 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 610 of 610 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 380715 |
| code | 1924 |
| data | 410050 |
| padding | 1935 |
| unused | 106496 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX].adf:demo | 3 | 483 | 17 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX].adf:type | 2 | 117 | 2 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX].adf:bootblock | 1 | 10 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX].adf:output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX]/Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX].adf:output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `__H0_org` (demo): Initializes game resources by allocating memory, opening libraries, and setting up hardware registers. Kind: disk hardware check. Pass path: The routine modifies CIAB_PRB registers in a specific sequence, likely checking for presence of certain hardware (e.g., floppy drive or custom chip behavior). If the check passes (i.e., expected hardware state is detected), execution contin.

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX].adf:demo

- `__H0_org`: Initializes game resources by allocating memory, opening libraries, and setting up hardware registers.
- `copy_memory_and_set_color`: Copies a large block of memory from one location to another using a loop that processes 128KB of data, then sets a color register to a fixed value and finally enters an infinite loop.
- `update_counter_and_interrupt`: Increments a counter at a specific memory location, decrements another counter, and if the second counter becomes negative it sets it to 5 and checks a global variable condition before updating the interrupt request register.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `update_color_and_data`: Updates a global word value by toggling its high bit, then copies data between memory locations based on the updated value, and finally transfers color values from a table to a hardware register.
- `initialize_dma_descriptor`: Sets up a DMA descriptor structure by writing fixed values and calculated addresses to specific memory locations, then configures display window registers based on a conditional value.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `process_memory_operations`: Performs several memory operations including loading values from indexed addresses, modifying bytes with bitwise OR operations, transferring word values between memory locations, and performing bit tests on registers.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `configure_dma_channels`: Configures DMA channel settings by checking a bit in a global variable, updating register values accordingly, and setting up audio and display parameters before enabling interrupts and DMA.
- `initialize_structure_fields`: Initializes various fields of a structure by copying values from registers to specific offsets, setting fixed values at certain locations, and writing predefined constants to multiple memory addresses with different sizes.
- `decode_demo_data`: Processes compressed demo data by reading bytes from a buffer and writing structured data to memory locations pointed to by a table, with branching logic based on read values and loop counters.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_pixel_data`: Decodes compressed pixel data from a buffer into multiple memory locations, handling both direct writes and repeat counts.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX].adf:type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h QTX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
