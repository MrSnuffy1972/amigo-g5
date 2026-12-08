# Game 4768 (Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04768). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 21 of 21 named (0 author symbols), 21 of 21 described (6 by rule, 9 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 123 of 123 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1044 of 1044 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 637564 |
| code | 3478 |
| data | 258257 |
| padding | 1821 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a].adf:DLdemo | 3 | 864 | 15 |
| Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a].adf:bootblock | 1 | 180 | 6 |

## Cases handled

- Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a]/Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a].adf:DLdemo.CSD: high-entropy data file (7.73 bits/byte), classified as packed data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a].adf:DLdemo

- `initialize_system`: Opens dos, graphics, and intuition libraries, allocates memory blocks for video and audio buffers, loads file data into those buffers via file I/O, sets up custom chip DMA registers (AUD0LCH, AUD0LEN, BLTCON, etc.) and interrupt control, installs custom interrupt handlers saving the previous ones, and checks CIAA_PRA for joystick input.
- `copy_words_to_display_buffer`: Waits until the vertical blank position from VHPOSR is at least 244 and a global counter has reached its threshold, then increments that counter by 6 and toggles bit 4 of a global offset.
- `write_dma_data_values`: Writes a longword constant to a display buffer pointer obtained from a global structure, then reads successive word opcodes and dispatches on them: for values between 224 and 255 it stores the next word into a table indexed by that value, for specific opcode values (142, 144, 146, 148) it writes predefined constants, for values 264 or 266 it clears a word, and for even-valued opcodes it skips ahead.
- `decode_compressed_tile_data`: Reads a control byte from the stream pointed to by a6; if bit 5 is set, reads a 32-bit color value and fills four rows of 10 tile pointers (each 659 longs) with that color.
- `frag_bmi_subq_adda_dbra_addq_cmp_bne_rt`: Short code fragment that branches if the last result was negative, then subtracts 1 from d0, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_multiscreen_tile_data`: Decodes compressed tile data from the stream in a6 into four parallel screen buffers pointed to by a0, writing pixel bytes with a row stride of 44 bytes across all four planes.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.
- `frag_addq_move_rts`: Short code fragment that adds 1 to a fixed memory address, then copies 32 to a fixed memory address, then copies a location in the code to the stack, then returns.
- `frag_movem_move_bne_subq_bsr_bra`: Short code fragment that saves registers on the stack, then copies a location in the code to d0, then branches if the last result was not zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `update_audio_parameters`: Adjusts audio length parameters for two sound channels based on an input value, updates global variables tracking audio state, and configures interrupt request flags.
- `unpack_variable_length_bitstream`: Reads a bitstream from a source pointed to by a0, decoding bit sequences of varying lengths into bytes and storing them into a destination buffer pointed to by a2 until the buffer reaches the limit in a1.
- `clear_memory_blocks`: Clears memory blocks by setting 2637 longwords to zero, iterating through two tables of pointers with a counter decrementing from three.
- `frag_movea_move_clr_rts`: Short code fragment that copies an address to a0, then copies 15 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0 (4 times in a row), then returns.

### Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `allocate_memory_run_main_loop`: Allocates chip memory for multiple sub-buffers, initializes chipset registers including DMACON and INTENA, opens graphics.library, then enters a main loop that polls CIAA_PRA bit 6 for a fire button press and waits for vertical beam position to reach scanline 194 before performing a rotate-left-through-carry shift across sprite priority words in the allocated buffer.
- `build_copper_list_and_set_video_registers`: Writes a copper list of 32 sprite entries into the buffer at offset 8 of a5, patches two words, points COP1LCH at it, then programs BPLCON1, BPLCON2, DIWSTRT, DIWSTOP, DDFSTRT, DDFSTOP and clears BPL1MOD and COP1LCL.
- `initialize_boot_memory`: The routine writes constants to a pointer-based structure, calls another routine twice, copies a block of words from a global variable backwards into itself using a counter, and returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, lea.l) and then falls through into the code that follows, with no return of its own.
- `write_chipset_register_pairs`: Loops writing pairs of chipset register values to a destination buffer: each iteration stores a source address in d0, a word read from the table in a1 combined with constant 384, and the bitwise complement of that word combined with constant 386.
