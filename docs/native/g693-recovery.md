# Game 693 (lure of the temptress (1992)(virgin)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00693). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3604480 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 94 of 94 named (0 author symbols), 94 of 94 described (52 by rule, 40 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3 of 3 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1258 of 1258 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 21928 |
| code | 4312 |
| data | 3549056 |
| unused | 29184 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf:bootblock | 1 | 27 | 2 |
| logged disk load from Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf boot-block load | 1 | 1137 | 90 |
| logged disk load from Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf boot-block load | 1 | 94 | 2 |
| logged disk load from Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf boot-block load | 1 | 0 | 0 |

## Cases handled

- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: custom-format (non-DOS) disk, 1743 non-empty blocks: matched against track-loaded segments
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: custom-format (non-DOS) disk, 1735 non-empty blocks: matched against track-loaded segments
- lure of the temptress (1992)(virgin)[cr csl](disk 3 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 3 of 4).adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- lure of the temptress (1992)(virgin)[cr csl](disk 4 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 4 of 4).adf: custom-format (non-DOS) disk, 1748 non-empty blocks: matched against track-loaded segments
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: the boot block reads 5632 bytes from disk offset 512 to an address (found statically); recovered as a unit
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: the boot block reads 4096 bytes from disk offset 870912 to an address (found statically); recovered as a unit
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: the boot block reads 16896 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: 3 logged loads cover 26624 bytes of the image
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: blocks 12-14 (bytes 6144-7680) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.66)
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: blocks 43-51 (bytes 22016-26624) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.25)
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: blocks 57-57 (bytes 29184-29696) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.40)
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: blocks 59-60 (bytes 30208-31232) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.82)
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: blocks 63-64 (bytes 32256-33280) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.88)
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: blocks 69-1700 (bytes 35328-870912) outside the filesystem hold data, not code (opcode density 0.013, entropy 7.01)
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: blocks 1709-1715 (bytes 875008-878592) outside the filesystem hold data, not code (opcode density 0.007, entropy 7.12)
- lure of the temptress (1992)(virgin)[cr csl](disk 1 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf: blocks 1749-1759 (bytes 895488-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.11)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 10-10 (bytes 5120-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 12-28 (bytes 6144-14848) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.14)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 34-34 (bytes 17408-17920) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.40)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 36-37 (bytes 18432-19456) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.84)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 40-41 (bytes 20480-21504) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.88)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 1327-1523 (bytes 679424-780288) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.27)
- lure of the temptress (1992)(virgin)[cr csl](disk 2 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 2 of 4).adf: blocks 1525-1759 (bytes 780800-901120) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.19)
- lure of the temptress (1992)(virgin)[cr csl](disk 3 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 3 of 4).adf: blocks 8-8 (bytes 4096-4608) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.16)
- lure of the temptress (1992)(virgin)[cr csl](disk 3 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 3 of 4).adf: blocks 10-10 (bytes 5120-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- lure of the temptress (1992)(virgin)[cr csl](disk 3 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 3 of 4).adf: blocks 12-14 (bytes 6144-7680) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.29)
- lure of the temptress (1992)(virgin)[cr csl](disk 4 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 4 of 4).adf: blocks 10-10 (bytes 5120-5632) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.87)
- lure of the temptress (1992)(virgin)[cr csl](disk 4 of 4)/Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 4 of 4).adf: blocks 12-14 (bytes 6144-7680) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.44)
- 4 packed track region(s), 2454016 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf:bootblock

- `frag_bsr_move_jsr_lea_adda_jmp`: Short code fragment that calls another routine, then copies an address to the memory at an offset from a1, then copies 5632 to the memory at an offset from a1, then copies 512 to the memory at an offset from a1, then copies 2 to the memory at an offset from a1, then calls another routine, then loads the address of a fixed memory address into a0, then copies 66 to d0, then adds d0 to a0, then jumps to the address in a0.
- `initialize_display`: Sets up display registers with specific values, calls a library routine twice, clears a memory location, sets a word value at an offset, and calls the library routine again before returning.

### logged disk load from Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf boot-block load

- `frag_move_bra`: Short code fragment that copies 3840 to a fixed memory address, then copies 2048 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 0 to a fixed memory address, then copies 3840 to a fixed memory address, then jumps to another point in the code.
- `setup_graphics`: Configures multiple graphics hardware registers including DMA control, bitplane control, and color settings, initializes a table of values, sets up a coprocessor list address, and configures display timing registers.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 15 into d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `frag_movea_lea_jsr_tst_beq_move_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies an address to d0, then returns.
- `frag_lea_jsr_tst_beq_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies an address to d0, then returns.
- `frag_lea_jsr_tst_beq_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies an address to d0, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `initialize_blitter_descriptor_block`: Saves all data and address registers on the stack, then fills a 24-byte structure pointed to by a4 with source and destination pointers derived from a0 (offset by 512), stores negative one at offset 22, calls another routine, and restores registers before returning.
- `load_and_decompress_four_blocks`: Saves registers, calls two subroutines for setup, stores returned pointer and word values into offsets 8, 12, and 14 of the structure in a4.
- `loop_call_delay_per_iteration`: Loads a pointer from offset 8 of the structure in a4 into a0, reads two word values from offsets 14 and 12 of that structure into d2 and d1, advances a0 by 512 bytes, then loops decrementing d2 and incrementing d1.
- `frag_bsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `load_decompress_and_configure_display`: Saves registers, calls three subroutines for setup and error checking, stores a pointer and two word values into the structure in a4, computes block parameters by dividing by 12, then calls another routine to process a block.
- `frag_bsr_movem_rts_2`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `initialize_and_process_hundred_blocks`: Saves all registers, calls three subroutines checking for errors after each, then fills a buffer at offset 4 of the structure in a4 with longword pattern a fixed address (128 iterations).
- `frag_bsr_movem_rts_3`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_bsr_cmpi_bne_rts`: Short code fragment that saves registers on the stack, then copies 1 to the memory at an offset from a4, then copies 16 to d3, then calls another routine, then compares d0 with 65535, then branches if the last result was not zero, then copies 2 to the memory at an offset from a4, then restores saved registers from the stack, then returns.
- `poll_joystick_fire_buttons`: Initializes the CIAA port A data direction register, then loops 32 times reading port B while testing bit 5 of CIAA interrupt control to detect which of the two joystick ports has its fire button pressed, accumulating a bitmask and returning the inverted result in d0.
- `frag_move_lea_movea_rts`: Short code fragment that copies a4 to the stack, then loads the address of a location in the code into a4, then copies 255 to the memory at an offset from a4 (2 times in a row), then copies the top of the stack to a4, then returns.
- `frag_lea_tst_bne_move_bra`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a5, then loads the address of a location in the code into a4, then tests d0, then branches if the last result was not zero, then copies 8 to the memory at an offset from a4, then copies 3 to the memory at an offset from a4, then jumps to another point in the code.
- `set_blitter_dimensions_conditionally`: Checks whether a word at offset 16 of the structure in a4 equals 2; if so, writes 16 to offset 18 and 4 to offset 20, then compares d0 against the value at offset 22, storing it there if different and setting bytes at offsets 26 and 30 to negative one before loading zero into d7 and returning.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 253 into d7, then returns.
- `start_cia_timer_b_interrupt`: Saves d6 and d7, reads CIAB control register A preserving the upper two bits while setting bit 3, writes 127 to the CIAA data direction register A, loads a 16-bit interval from d7 into the Timer A low and high words of CIAB, then checks whether the interrupt flag is set before restoring registers and returning.
- `frag_move_btst_beq_subq_bne_moveq_rts`: Short code fragment that copies an address to d7, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then subtracts 1 from d7, then branches if the last result was not zero, then loads 255 into d7, then returns, then loads 0 into d7, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 0 into d7, then returns.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a4 to d0, then copies d7 to the stack, then copies 361 to d7, then calls another routine, then copies the top of the stack to d7, then clears bit d0 of a fixed memory address, then calls another routine, then returns.
- `pulse_cia_port_bit_twice`: Sets bit 7 of CIAB port B, then sets a second bit selected by a value at offset 20 of a structure in a4.
- `configure_cia_port_and_delay`: Calls a delay routine with d7 set to 72, then builds a byte in d1 starting from 127, clears a bit selected by offset 20 of the structure in a4, and sets bit 2.
- `toggle_cia_port_bits_with_delay`: Calls another routine, builds a control byte starting from 126 and clearing a bit selected by offset 20 of the structure in a4.
- `strobe_clear_bit_one`: Clears bit 1 of d7, writes the result twice to the port at a5, then sets bit 0 and writes again.
- `frag_btst_beq_st_bsr_bra_clr_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets the memory at an offset from a4 to all ones, then calls another routine, then jumps to another point in the code, then clears the memory at an offset from a4, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a4, then returns.
- `step_counter_toward_target`: Reads a target byte from offset 27 of the structure in a4 and compares it with a current counter at offset 26, then loops incrementing or decrementing the counter by one toward the target while calling another routine each step.
- `step_counter_toward_target_2`: Subtracts the byte at offset 26 of the structure in a4 from d2, clears the byte at offset 24, calls another routine, then increments the byte at offset 26.
- `frag_bsr_movem_moveq_rts`: Short code fragment that calls frag_btst_beq_st_bsr_bra_clr_rts, then restores saved registers from the stack, then loads 254 into d7, then returns.
- `frag_moveq_btst_bne_rts`: Short code fragment that loads 0 into d7, then tests bit 3 of a fixed memory address, then branches if the last result was not zero, then loads 251 into d7, then returns.
- `validate_and_decompress_block`: Computes an offset into a buffer from a byte at offset 33 of the structure in a4 multiplied by 1040, calls a checksum routine on it, and compares the result against values at offsets 31 and 33 plus a constant.
- `frag_move_andi_beq_bsr_bra`: Short code fragment that copies a2 to d1, then masks d1 with an address, then branches if the last result was zero, then calls interleave_longword_bit_fields, then jumps to another point in the code.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls configure_blit_for_single_mode, then copies the top of the stack to d6, then loads 0 into d7, then returns.
- `tiny_move_moveq_rts`: Small routine of 3 instructions that copies (a7)+ to d6, then loads 249 into d7, then returns.
- `tiny_move_moveq_rts_2`: Small routine of 3 instructions that copies (a7)+ to d6, then loads 248 into d7, then returns.
- `frag_move_movea_andi_beq_dbra_bra`: Short code fragment that copies d6 to the stack, then copies a2 to a0, then copies a2 to d0, then copies the memory at an offset from a4 to a1, then masks d0 with 1, then branches if the last result was zero, then copies 511 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `copy_and_decompress_buffer_block`: Copies 128 longwords from the source at a0 to the destination at a1 using a dbra loop.
- `process_single_block_with_check`: Reads a byte from offset 31 of the structure in a4 and compares it with the value at offset 30; if equal, it exits immediately.
- `fill_chipmem_and_init_display`: Fills chip memory starting from a pointer at offset 0 of the structure in a4 with longword pattern a fixed address using two loops (one of 274 iterations, one of 35 iterations), writes sentinel words, then calls two subroutines.
- `frag_move_movea_cmpi_beq_dbra_moveq_bra`: Short code fragment that copies 16384 to the memory at an offset from a6, then copies the memory at an offset from a4 to a0, then compares the memory at an offset from a0 with 17545, then branches if the last result was zero, then loops back while counting down d6, then loads 250 into d7, then jumps to another point in the code.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 0 into d7, then returns.
- `configure_display_registers_directly`: Calls two subroutines and checks for error in d7, then writes display control values to hardware registers via a6 (bitplane control at offset 158, interrupt control at offset 150, DMA setup at offset 36).
- `fill_and_decompress_twelve_blocks`: Saves registers, fills a buffer region with 276 longwords of alternating-bit pattern, writes two words of value 17545 at offsets 1100 and 1102, then loops 12 times.
- `compute_longword_bit_parity`: Reads (d0 divided by 4 minus 1) longwords from the buffer at a0, XOR-folds them into d0, masks the result with alternating-bit pattern to produce a per-bit parity value, and returns it in d0.
- `frag_movem_move_lsr_bsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `spread_nibbles_across_bytes`: Masks d0 to even bits, shifts odd bits left by one and sets bit 31 of that shifted copy, ORs the two halves together, then tests bit 0 of the byte preceding a0; if set it clears bit 31 of the result and stores the longword through a0 with post-increment.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `frag_move_andi_lsl_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then shifts d0 left by 1, then merges d1 into d0, then returns.
- `configure_blit_for_five_modes`: Tests bit 6 of a flag word at offset 2 of the structure in a6 to select among five blitting configurations, each setting source and destination pointers at offsets 76, 80, and 84, control words at offsets 64 and 66, and a computed size at offset 88; the fifth path calls another routine three times with incremented pointer.
- `frag_move_bclr_btst_bne_bset_rts`: Short code fragment that copies the memory at a0 to d0, then clears bit 7 of d0, then tests bit 6 of d0, then branches if the last result was not zero, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then sets bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `configure_blit_for_single_mode`: Tests bit 6 of a flag word at offset 2 of the structure in a6; if clear, it computes source and destination pointers by adding d0 to a0 and a1 with offsets, stores them at offsets 76, 80, and 84, writes control words 7640 and 2 at offsets 64 and 66, and sets the size word at offset 88 derived from d0 shifted left by 2 with bit 3 set.
- `interleave_longword_bit_fields`: Loops (d0 divided by 4 minus 1) times, reading a longword from a0 and another from the address a0 plus d0 into a2, masking each to even bits, shifting the first left by one, ORing them together, and storing the interleaved result through a1 with post-increment.
- `interleave_byte_bit_fields`: Loops (d0 minus 1) times, reading a byte from a0 and another from the address a0 plus d0 into a2, masking each to bits pattern 85, shifting the first left by one, ORing them together, and storing the interleaved result as a byte through a1 with post-increment.
- `rotate_data_blocks_2`: Processes data blocks by rotating bits in pairs of long and word values, repeating the operation 32 times for each block before moving to the next block.
- `frag_dbra_move_roxl_bcs_bra`: Short code fragment that loops back while counting down d5, then copies the memory at a1 (advancing a1) to d6, then copies 31 to d5, then rotates d6 left through the extend flag by 1, then branches if the carry flag is set, then copies an indexed entry from a2 to d4, then jumps to another point in the code.
- `rotate_data_blocks_4`: Processes data blocks by rotating bits in pairs of long and word values, repeating the operation 32 times for each block before moving to the next one.
- `frag_move_bra_3`: Short code fragment that copies an indexed entry from a2 to d4, then jumps to another point in the code.
- `frag_dbra_move_roxl_bcs_bra_2`: Short code fragment that loops back while counting down d5, then copies the memory at a1 (advancing a1) to d6, then copies 31 to d5, then rotates d6 left through the extend flag by 1, then branches if the carry flag is set, then copies an indexed entry from a2 to d4, then jumps to another point in the code.
- `compare_data_bytes`: Compares a byte from memory with a register value, and branches conditionally based on equality results at multiple offsets from a base address.
- `frag_clr_bsr_bra`: Short code fragment that clears d4, then calls another routine, then jumps to another point in the code.
- `frag_clr_bsr_bra_2`: Short code fragment that clears d4, then calls another routine, then jumps to another point in the code.
- `frag_clr_bsr_bra_3`: Short code fragment that clears d4, then calls another routine, then jumps to another point in the code.
- `rotate_data_blocks_3`: Processes data blocks by rotating bits in pairs of long and word values, repeating the operation 32 times for each block before moving to the next block.
- `frag_dbra_move_bra`: Short code fragment that loops back while counting down d3, then copies d0 to d3, then jumps to another point in the code.
- `rotate_data_loop`: Processes data through multiple iterations of loading values from memory, performing bit rotation operations on them, and repeating this sequence for a fixed number of times.
- `rotate_data_step`: Processes data by loading values from memory, performing bit rotation operations, and repeating this sequence for a fixed number of times before falling through to another routine.
- `frag_dbra_move_roxl`: Short code fragment that loops back while counting down d5, then copies the memory at a1 (advancing a1) to d6, then copies 31 to d5, then rotates d6 left through the extend flag by 1, then rotates d4 left through the extend flag by 1.
- `rotate_data_blocks`: Processes data blocks by rotating bits in pairs of long and word values, repeating the operation 32 times for each block before moving to the next.
- `process_color_data`: Copies data between memory locations in a loop, processes color values by masking and decrementing bits, and calls other routines multiple times while iterating through the data.
- `fade_colors`: Processes color data by loading values from memory, performing bit operations on them, and writing results to graphics registers in a loop that decrements a counter until it reaches zero.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `write_cia_timer_delay`: Saves d6 and d7, reads CIAB control register A preserving the upper two bits while setting bit 3, writes 127 to the CIAA data direction register, then stores the low byte of d7 into the timer A low word and the high byte into the timer A high word.
- `frag_move_btst_beq_subq_bne_moveq_rts_2`: Short code fragment that copies an address to d7, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then subtracts 1 from d7, then branches if the last result was not zero, then loads 255 into d7, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 0 into d7, then returns.
- `frag_move_bclr_bsr_rts`: Short code fragment that copies 127 to a fixed memory address, then copies 127 to d0, then copies the memory at an offset from a4 to d1, then clears bit d1 of d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_bclr_rts`: Short code fragment that copies 255 to a fixed memory address, then copies 255 to d0, then copies the memory at an offset from a4 to d1, then clears bit d1 of d0, then copies d0 to a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `set_cia_port_bits_and_delay`: Calls a delay routine with d7 set to 72, then builds a byte in d1 starting from 127, clears a bit selected by offset 12 of the structure in a4, and sets bit 2.
- `frag_bsr_move_bclr_beq_btst_bset_bra`: Short code fragment that calls another routine, then copies 126 to d7, then copies the memory at an offset from a4 to d6, then clears bit d6 of d7, then copies the memory at an offset from a4 to d1, then branches if the last result was zero, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of d7, then jumps to another point in the code.
- `write_cia_bits_and_compare_delay`: Clears bit 1 of d7, writes it twice through a5, sets bit 0 and writes again.

### logged disk load from Lure of the Temptress (1992)(Virgin)[cr CSL](Disk 1 of 4).adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
