# Game 6353 (Navy Moves (1989)(Dinamic)[h FLT]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06353). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902464 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 21 of 21 named (0 author symbols), 21 of 21 described (6 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 42 of 42 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 512 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 380 of 380 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 2074 |
| data | 878370 |
| padding | 4 |
| unused | 22016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Navy Moves (1989)(Dinamic)[h FLT].adf:bootblock | 1 | 47 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 319 | 16 |
| Navy Moves (1989)(Dinamic)[h FLT].adf bytes 1024-1536 (code never loaded by a reference run) | 1 | 14 | 2 |

## Cases handled

- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: custom-format (non-DOS) disk, 1715 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 42 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: bytes 1024-1536 look like code no run loaded: recovered position-independently (load address unknown)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: 1 logged loads cover 512 bytes of the image
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 4-22 (bytes 2048-11776) outside the filesystem hold data, not code (opcode density 0.017, entropy 5.87)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 33-43 (bytes 16896-22528) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.21)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 66-643 (bytes 33792-329728) outside the filesystem hold data, not code (opcode density 0.010, entropy 5.76)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 646-739 (bytes 330752-378880) outside the filesystem hold data, not code (opcode density 0.056, entropy 5.47)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 741-936 (bytes 379392-479744) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.12)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 938-1055 (bytes 480256-540672) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.05)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 1057-1185 (bytes 541184-607232) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.48)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 1188-1387 (bytes 608256-710656) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.10)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 1389-1507 (bytes 711168-772096) outside the filesystem hold data, not code (opcode density 0.001, entropy 7.01)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 1510-1689 (bytes 773120-865280) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.17)
- Navy Moves (1989)(Dinamic)[h FLT]/Navy Moves (1989)(Dinamic)[h FLT].adf: blocks 1691-1759 (bytes 865792-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.77)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Navy Moves (1989)(Dinamic)[h FLT].adf:bootblock

- `read_disk_block_into_memory`: Calls another routine to set up an I/O request structure, then allocates 12292 bytes of chip memory through the exec library.
- `open_intuition_and_call_function`: Saves all registers, opens intuition.library via OldOpenLibrary using a library name string, then calls the function at offset 160 (decimal) in the opened library's jump table with a pointer to a data structure and the constant value 160 as arguments, restores registers, and returns.
- `open_graphics_library_setup_cop`: Saves all registers, opens graphics.library via OldOpenLibrary using a name string from the code segment, reads the negative and positive size fields from offset 50 of the returned library pointer and writes them to the COP2 low-word register, then loads a PC-relative address into the COP1 low-word register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_chip_memory_block`: Disables all interrupts by writing 32767 to both the Custom interrupt enable and interrupt request registers, then copies a fixed address longwords from chip memory address 8192 down to address 1280 in a loop.
- `initialize_display_and_interrupts`: Sets up bitplane display registers and coprocessor pointers while configuring DMA and interrupt settings, then performs a delay loop before updating interrupt and DMA control registers.
- `update_animation_table`: On a vertical-blank interrupt, increments or decrements three 4-bit fields in each of 31 words of an animation table at a fixed address depending on a direction flag, calls a helper routine to apply the results, then decrements a frame counter and clears the animation state when it reaches zero.
- `handle_cia_keyboard_interrupt`: Checks the Custom interrupt enable and request registers for bit 3 and the CIA-A interrupt flag, then acknowledges the interrupt by writing 8 to the interrupt request register.
- `frag_movea_move_dbra_movem_rte`: Short code fragment that copies an address to a0, then copies 3 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns from the exception.
- `handle_custom_bit_interrupt`: Checks whether bit 14 of the Custom interrupt enable register is set, then tests bits 7 through 10 of the masked interrupt request to identify which of four possible sources triggered.
- `frag_move_rol_and_bne_or_bra`: Short code fragment that copies d1 to d0, then rotates d0 left by 7, then copies d0 to the memory at an offset from a5, then copies d1 to d3, then masks d1 with a fixed memory address, then branches if the last result was not zero, then copies d0 to the memory at an offset from a5, then merges d3 into a fixed memory address, then copies d3 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_not_and_movem_rte`: Short code fragment that inverts d1, then masks a fixed memory address with d1, then restores saved registers from the stack, then returns from the exception.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_bsr`: Short code fragment that copies a1 to the stack, then copies a fixed memory address to a0, then calls another routine, then copies the top of the stack to a1, then copies a fixed memory address to a0.
- `frag_move_adda_dbra_rts`: Short code fragment that copies 31 to d0, then adds 2 to a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then adds 2 to a0, then loops back while counting down d0, then returns.
- `frag_movea_move_dbra_bra`: Short code fragment that copies an address to a0, then copies 31 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then copies 15 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_movea_dbra_rts`: Short code fragment that copies a1 to a fixed memory address, then copies an address to a0, then copies 31 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then copies 15 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_bsr_tst_bne_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `calculate_bit_position`: Takes the low byte of d0, divides it by 8 to get a byte index, swaps the quotient into the upper word for addressing, subtracts the remainder from 7, and tests that bit position in the byte at the computed address within a table starting at an absolute address.
- `scan_byte_for_star_value`: Checks whether the low byte of d0 is at least 128, branching out if so.

### Navy Moves (1989)(Dinamic)[h FLT].adf bytes 1024-1536 (code never loaded by a reference run)

- `initialize_stack_and_trap`: Sets the supervisor stack pointer to a fixed address, writes 32767 to both the Custom interrupt enable and interrupt request registers to disable all interrupts, loads a PC-relative address into a0 and stores it at absolute address 132 in the supervisor vector table, then executes a trap instruction number 1.
- `frag_lea_movea_move_lsr_dbra_jmp`: Short code fragment that loads the address of a location in the code into a5, then copies an address to a0, then loads the address of a location in the code into a1, then copies 40 to d0, then shifts d0 right by 1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then jumps to another point in the code.
