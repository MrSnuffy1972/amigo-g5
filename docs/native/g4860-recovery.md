# Game 4860 (Space Ace (demo-rolling) (1990)(ReadySoft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04860). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 18 of 18 named (1 author symbols), 18 of 18 described (6 by rule, 10 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 68 of 68 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 493 of 493 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 380715 |
| code | 1610 |
| data | 406600 |
| padding | 1603 |
| unused | 110592 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft).adf:demo | 3 | 483 | 17 |
| Space Ace (demo-rolling) (1990)(ReadySoft).adf:bootblock | 1 | 10 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft).adf:output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Space Ace (demo-rolling) (1990)(ReadySoft)/Space Ace (demo-rolling) (1990)(ReadySoft).adf:output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `__H0_org` (demo): Initializes game resources by allocating memory, opening libraries, and setting up hardware registers. Kind: disk hardware check. Pass path: The routine initializes hardware registers and performs a series of operations on CIAB_PRB, suggesting it's checking for specific hardware state or presence (e.g., disk drive or floppy controller). If the check passes, execution continues n.

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft).adf:demo

- `__H0_org`: Initializes game resources by allocating memory, opening libraries, and setting up hardware registers.
- `copy_memory_block`: Copies a large block of memory from one location to another using a loop that processes an address words, then writes a fixed value to a color register and sets a bit in a hardware port before entering an infinite loop.
- `update_counter_and_interrupt`: Increments a counter at a specific memory location, decrements another counter, and if the second counter becomes negative it sets it to 5 and checks a global variable condition before updating the interrupt request register.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `update_color_and_data`: Updates a global word value by toggling its high bit, then copies data between memory locations based on the updated value, and finally transfers color values from a table to a hardware register.
- `initialize_dma_sequence`: Sets up DMA transfer parameters by writing fixed values to memory locations and configuring display registers.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `process_memory_operations`: Performs several memory operations including loading a word from an address calculated with indexed addressing, storing a byte to another address, performing bit operations on registers, and transferring data between memory locations using movep instructions.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `configure_graphics_dma`: Configures graphics DMA settings based on interrupt status and performs conditional updates to display and audio registers.
- `initialize_structure_fields`: Initializes various fields of a structure by copying values from registers to specific offsets, setting fixed values at certain locations, and writing predefined constants to multiple memory addresses with different sizes.
- `decode_demo_data`: Processes compressed demo data by reading bytes from a buffer, decompressing them into memory locations, and handling conditional branches based on the decoded values.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_pixel_data`: Decodes compressed pixel data from a buffer into multiple memory locations, handling both direct copies and repeat counts.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Space Ace (demo-rolling) (1990)(ReadySoft).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
