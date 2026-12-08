# Game 4769 (Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a2]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04769). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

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
| Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a2].adf:DLdemo | 3 | 864 | 15 |
| Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a2].adf:bootblock | 1 | 10 | 1 |

## Cases handled

- Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a2]/Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a2].adf:DLdemo.CSD: high-entropy data file (7.73 bits/byte), classified as packed data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a2].adf:DLdemo

- `init_demo_playback_system`: Opens dos, graphics, and intuition libraries, allocates video and audio chip RAM buffers totaling over 1 MB, sets up double-buffered audio DMA with period and volume registers on both channels, installs custom interrupt handlers, and enables audio interrupts via INTENA.
- `update_display_list_per_frame`: Waits until the vertical blank bit of VHPOSR is set and a global frame counter reaches a threshold, then increments that counter by 6 and toggles bit 4 of a global offset variable to select between two source tables.
- `process_command_stream`: Reads 16-bit opcodes from a command stream via a global pointer, dispatching on the opcode to write values into a table or skip data, until an odd-valued opcode terminates processing and a fixed sequence of longwords is written as a terminator block.
- `decode_frame_and_tile_data`: Reads a header byte from the stream at a6; if bit 5 is set, reads a 32-bit color value and fills eight 1024-byte blocks (each pointed to by a table of four-byte pointers) with that value repeated.
- `frag_bmi_subq_adda_dbra_addq_cmp_bne_rt`: Short code fragment that branches if the last result was negative, then subtracts 1 from d0, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_compressed_frame_to_bitplanes`: Decodes a compressed frame from the stream in a6 into four Amiga bitplane buffers pointed to by a0, using a 44-byte line stride.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_compressed_pixel_data`: Copies pixel data from a compressed buffer pointed to by a6 into four destination planes (a1 through a4), advancing each pointer by the stride in d6 after every row.
- `frag_addq_move_rts`: Short code fragment that adds 1 to a fixed memory address, then copies 32 to a fixed memory address, then copies a location in the code to the stack, then returns.
- `frag_movem_move_bne_subq_bsr_bra`: Short code fragment that saves registers on the stack, then copies a location in the code to d0, then branches if the last result was not zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `queue_audio_dma_bytes`: Clamps the byte count in d0 to a maximum of 65536, then writes a global audio buffer pointer to both AUD0LCH and AUD1LCH, advances that pointer by the clamped amount, and decreases a global remaining-space counter.
- `unpack_variable_length_bitstream`: Reads a bitstream from a source pointed to by a0, decoding variable-length bit sequences into bytes or back-references (offset/length pairs) and storing them into a destination buffer pointed to by a2 until the buffer reaches the limit in a1.
- `clear_buffer_pointers`: Loads two tables of pointers from global memory at 3258 and 3274, then iterates over 3 entries from each table.
- `frag_movea_move_clr_rts`: Short code fragment that copies an address to a0, then copies 15 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0 (4 times in a row), then returns.

### Dragon's Lair (demo-rolling) (1989)(ReadySoft)[a2].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
