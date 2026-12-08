# Game 4767 (Dragon's Lair (demo-rolling) (1989)(ReadySoft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04767). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 16 of 16 named (0 author symbols), 16 of 16 described (7 by rule, 9 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 123 of 123 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 874 of 874 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 637564 |
| code | 2720 |
| data | 259015 |
| padding | 1821 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dragon's Lair (demo-rolling) (1989)(ReadySoft).adf:DLdemo | 3 | 864 | 15 |
| Dragon's Lair (demo-rolling) (1989)(ReadySoft).adf:bootblock | 1 | 10 | 1 |

## Cases handled

- Dragon's Lair (demo-rolling) (1989)(ReadySoft)/Dragon's Lair (demo-rolling) (1989)(ReadySoft).adf:DLdemo.CSD: high-entropy data file (7.73 bits/byte), classified as packed data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dragon's Lair (demo-rolling) (1989)(ReadySoft).adf:DLdemo

- `initialize_system`: Initializes system libraries and allocates memory blocks for video and audio processing, setting up hardware registers for DMA and interrupt control.
- `wait_vblank`: Waits for vertical blank by polling a hardware register and increments a counter when the condition is met.
- `write_dma_data`: Writes predefined DMA data values to a memory location based on conditional checks of input values, including special handling for specific word values and bit tests.
- `decode_animation_data`: Processes animation frame data by reading compressed instructions from a buffer, decompressing them into memory locations, and handling conditional branches based on read values.
- `frag_bmi_subq_adda_dbra_addq_cmp_bne_rt`: Short code fragment that branches if the last result was negative, then subtracts 1 from d0, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_pixel_data`: Decodes compressed pixel data from a buffer into multiple memory locations, handling both direct copies and repeated patterns.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to four memory locations, advancing pointers and handling repeat counts.
- `frag_addq_move_rts`: Short code fragment that adds 1 to a fixed memory address, then copies 32 to a fixed memory address, then copies a location in the code to the stack, then returns.
- `frag_movem_move_bne_subq_bsr_bra`: Short code fragment that saves registers on the stack, then copies a location in the code to d0, then branches if the last result was not zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `update_audio_parameters`: Adjusts audio length parameters for two sound channels based on a input value, updates global variables tracking audio state, and configures interrupt request flags.
- `unpack_bitstream`: Reads variable-length bit sequences from a source buffer, decodes them into bytes, and stores the results into a destination buffer until reaching a limit.
- `clear_memory_blocks`: Clears memory blocks by setting 2637 longwords to zero, iterating through two tables of pointers with a counter decrementing from three.
- `frag_movea_move_clr_rts`: Short code fragment that copies an address to a0, then copies 15 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0 (4 times in a row), then returns.

### Dragon's Lair (demo-rolling) (1989)(ReadySoft).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
