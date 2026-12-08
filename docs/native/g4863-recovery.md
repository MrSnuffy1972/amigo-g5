# Game 4863 (Space Ace (demo-rolling) (1990)(ReadySoft)[h Courbois]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04863). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901216 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 24 of 24 named (1 author symbols), 24 of 24 described (8 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 199 of 199 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 352466 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1029 of 1029 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 382025 |
| code | 3734 |
| data | 412990 |
| padding | 3139 |
| unused | 99328 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Space Ace (demo-rolling) (1990)(ReadySoft)[h Courbois].adf:Demo | 3 | 483 | 17 |
| Domain404 | 2 | 141 | 3 |
| Disk-Validator | 1 | 386 | 1 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h Courbois].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| Space Ace (demo-rolling) (1990)(ReadySoft)[h Courbois].adf:Output2 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Space Ace (demo-rolling) (1990)(ReadySoft)[h Courbois]/Space Ace (demo-rolling) (1990)(ReadySoft)[h Courbois].adf:Output2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- 1 never-loaded region(s), 352466 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Space Ace (demo-rolling) (1990)(ReadySoft)[h Courbois].adf:Demo

- `__H0_org`: Initializes game resources by allocating memory, opening libraries, and setting up hardware registers.
- `copy_chip_memory_and_set_cia_bit`: Saves all data and address registers to a global area, restores them, then copies an address longwords from chip RAM address zero to address an address in a loop.
- `increment_counter_and_request_interrupt`: Increments a word counter at offset 49c in chip RAM, then decrements another word at offset 4a0.
- `frag_move_lsr_cmp_blt_bra`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then compares d0 with 252, then branches if the comparison was less, then jumps to another point in the code.
- `toggle_flag_copy_data_and_load_colors`: Toggles bit 4 of a global word at offset 47a, then selects between two source buffers at offsets 404 and 414 based on the toggled value.
- `build_cop1_display_list`: Constructs two COP1 display list blocks in chip memory at offset 128 of the custom registers, each containing a move instruction followed by seven pairs of incrementing position values copied from a table at chip offset 1028, terminated by end-of-list markers.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then calls another routine, then copies 34752 to the memory at an offset from a6, then returns.
- `read_register_and_store_byte`: Loads a word pointer from an indexed address in a1 using d2 as an offset, stores a byte into offset 92 of the pointed structure, then ORs immediate value 94 into a byte at an indexed location through a0 and d0.
- `frag_movem_bsr_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `configure_blt_dma_and_bitblt`: Waits until bit 6 of the DMACONR register is clear, then writes 9c0 to BLTCON0.
- `initialize_structure_fields`: Initializes various fields of a structure by copying values from registers to specific offsets, setting fixed values at certain locations, and writing predefined constants to multiple memory addresses with different sizes.
- `decode_chunky_bitmap_planes`: Decodes chunky-encoded bitmap data from the stream pointed to by a6 into 16 planar bitmaps of 43 rows each, using a table in a0 for row-plane addressing with a stride of 44 bytes.
- `frag_bmi_add_adda_dbra_addq_cmp_bne_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `frag_sub_move_adda_dbra_addq_cmp_bne_rt`: Short code fragment that subtracts 129 from d0, then copies the memory at a6 (advancing a6) to the memory at a1, then adds d4 to a1, then loops back while counting down d0, then loops back while counting down d5, then adds 4 to d6, then compares d6 with 16, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `decode_multisprite_compressed_pixels`: Decodes compressed pixel data from the stream in a6 into four planar sprite bitmaps pointed to by a table at a0, using 44-byte row strides.
- `frag_bmi_add_adda_dbra_rts`: Short code fragment that branches if the last result was negative, then adds d0 to d0, then adds an indexed entry from a5 to a1, then adds an indexed entry from a5 to a2, then adds an indexed entry from a5 to a3, then adds an indexed entry from a5 to a4, then loops back while counting down d5, then loops back while counting down d7, then returns.
- `copy_pixel_data`: Copies pixel data from a compressed buffer to multiple memory locations, advancing pointers and handling repeat counts.

### Domain404

- `demo_init_and_cleanup`: Opens graphics.library, allocates chip memory for two bitmaps of 15000 bytes each and a small buffer, initializes them with dimensions 400 by 300 in 2 planes, copies 112 bytes of data into the buffer, then disables DMA and interrupts while waiting for both joystick fire button and middle mouse button to be released before restoring the original state and freeing all allocated memory.
- `frag_move_movem_bsr_jmp`: Short code fragment that copies the status register to the stack, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies the top of the stack to the status register, then jumps to another point in the code.
- `blit_frames_and_display_text`: Waits for the blitter to be idle, then performs two hardware blits of 1288 pixels each from chip memory into a framebuffer region.

### Disk-Validator

- `initialize_disk_validator_state`: Writes status digits into a display buffer, resets several fields in a global structure at offsets 652 through 776, and loops to build bitfield masks from range boundaries stored at offsets 644 and 648.

### Space Ace (demo-rolling) (1990)(ReadySoft)[h Courbois].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.
