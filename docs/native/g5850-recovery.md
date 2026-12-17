# Game 5850 (Elite v1.0 (1988)(Firebird)[cr Fantasy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05850). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 38 of 38 named (0 author symbols), 38 of 38 described (15 by rule, 21 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 658 of 658 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 939 of 939 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5710 |
| code | 3828 |
| data | 884926 |
| unused | 6656 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Elite v1.0 (1988)(Firebird)[cr Fantasy].adf:bootblock | 1 | 45 | 2 |
| logged disk load from Elite v1.0 (1988)(Firebird)[cr Fantasy].adf boot-block load | 1 | 894 | 36 |
| logged disk load from Elite v1.0 (1988)(Firebird)[cr Fantasy].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Elite v1.0 (1988)(Firebird)[cr Fantasy].adf boot-block load | 1 | 0 | 0 |

## Cases handled

- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: custom-format (non-DOS) disk, 1745 non-empty blocks: matched against track-loaded segments
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: the boot block reads 4096 bytes from disk offset 343552 to an address (found statically); recovered as a unit
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: the boot block reads 512 bytes from disk offset 422400 to an address (found statically); recovered as a unit
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: the boot block reads 5632 bytes from disk offset 354816 to an address (found statically); recovered as a unit
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: 3 logged loads cover 10240 bytes of the image
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: blocks 2-396 (bytes 1024-203264) outside the filesystem hold data, not code (opcode density 0.056, entropy 6.87)
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: blocks 407-670 (bytes 208384-343552) outside the filesystem hold data, not code (opcode density 0.027, entropy 6.06)
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: blocks 679-692 (bytes 347648-354816) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.82)
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: blocks 704-824 (bytes 360448-422400) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.21)
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: blocks 826-1283 (bytes 422912-657408) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.95)
- Elite v1.0 (1988)(Firebird)[cr Fantasy]/Elite v1.0 (1988)(Firebird)[cr Fantasy].adf: blocks 1287-1759 (bytes 658944-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.33)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Elite v1.0 (1988)(Firebird)[cr Fantasy].adf:bootblock

- `boot_block_load_and_init`: Sets the background color register, configures an IO structure with command 2 and blitter parameters, then issues two disk read operations via DoIO. It fills a loop counter five times using a helper subroutine, resets the background color to zero, initializes three audio channel registers starting at the audio DMA base address, and finally jumps to the loaded program entry point.
- `set_blitter_and_color_registers`: Subtracts 273 from d3 and writes the result to COLOR00, then stores values into a structure pointed to by a5 at offsets 28, 36, 40, and 44.

### logged disk load from Elite v1.0 (1988)(Firebird)[cr Fantasy].adf boot-block load

- `run_main_game_loop_frame`: Clears bit 0 of d7, then waits until the vertical double-frequency bit in the custom chip's VPOSR register indicates the start of a new frame.
- `handle_trap_and_dispatch_command`: Begins with an exception return handler that sets bit 13 in the status word on the stack and returns via rte.
- `frag_move_bsr_dbra_movea_rts_btst_bne`: Short code fragment that copies a0 to the stack, then calls another routine (2 times in a row), then loops back while counting down d0, then copies the top of the stack to a0, then returns, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `reset_cia_timer_and_poll_interrupt`: Clears a global byte, writes two successive values to CIA port B with NOP delays between them, sets CIA-A Control Register A to 8, reads and discards the interrupt control register twice, loads both timer low and high bytes with 255, then polls bit 0 of the interrupt control register in a loop until it is set before returning.
- `write_cia_port_b_pair_conditionally`: Tests a global byte; if zero, writes values 116 and 117 to CIA port B with NOP delays between them, otherwise writes 112 and 111.
- `write_alternate_cia_port_b_pair`: Tests the same global byte as a sibling routine; if zero, writes values 118 and 119 to CIA port B with NOP delays between them, otherwise writes 114 and 115.
- `frag_subq_beq_bsr_bra`: Short code fragment that subtracts 1 from d6, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `read_disk_track_and_demultiply`: Configures Amiga disk DMA hardware registers including DSKPTH, DMACON, DSKSYNC, ADKCON, and DSKLEN, then polls INTREQR up to an address times waiting for bit 1 to be set.
- `scan_data_for_marker_byte`: Loops scanning through memory pointed to by a1, looking for two consecutive 16-bit words equal to 17545.
- `frag_move_btst_beq_bsr_bra`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code (2 times in a row).
- `frag_move_btst_beq_rts`: Short code fragment that copies 92 to a fixed memory address, then copies 36 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_nop_rts`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 245 to a fixed memory address, then returns.
- `frag_move_bsr_subq_bcs_dbra_rts`: Short code fragment that copies d7 to the stack, then calls another routine, then subtracts 1 from d7, then branches if the carry flag is set, then calls another routine, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies 4607 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_movea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies 2399 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `initialize_display_and_coprocessor`: Polls bit 5 of the custom interrupt request register until set, then disables DMA, clears sprite data pointers, writes -2 to a global variable used as a COPperse list address, loads that address into COP1LCH, triggers COPJMP1, re-enables DMA with display enabled, and clears BPLCON0 and COLOR00.
- `initialize_blitter_transfers`: Tests a global word at offset 36 of a structure; if it is nonzero the routine skips initialization.
- `configure_blit_transfer_and_wait`: Sets BLTDPTH to d0 plus 54 and BLTAPTH to d0 plus 56, sets both BLTAMOD and BLTDMOD to 10, computes a BLTCON0 value from a global variable by subtracting it from 16, shifting left by 12 bits total, and adding 2544, then sets BLTSIZE to 2071.
- `process_command_byte_dispatch`: Reads command bytes from a table using an index, dispatches based on value ranges (below 5 calls a sub-routine, 5-6 stores bit 0 to a global flag, 7 resets the index, 8-10 manages a two-slot queue by moving values between adjacent globals), and for values 12 or higher performs three blit transfers using source and destination pointers from global variables.
- `frag_ori_andi_rts`: Short code fragment that merges 248 into a fixed memory address, then masks a fixed memory address with 135, then merges 120 into a fixed memory address, then returns.
- `decode_byte_to_bitfield_value`: Subtracts 32 from d1, reads a byte from a table at address a fixed address indexed by that value, masks bits 3 through 5 and multiplies by 128, masks the lower 3 bits and multiplies by 4, then ORs the two results together and sign-extends to long before returning.
- `frag_move_lsl_rts`: Short code fragment that copies 1 to d0, then shifts d0 left by d1, then copies d0 to a fixed memory address, then returns.
- `configure_second_blit_transfer`: Adds d0 to d1 for the source pointer, adds 96 to d2 for the destination pointer, writes these to BLTAPTH and BLTDPTH respectively, sets BLTAMOD to 28 and BLTDMOD to 52, sets BLTCON0 to 2544 and BLTSIZE to 2050.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `frag_move_bsr_clr_rts`: Short code fragment that copies 0 to d2, then calls another routine, then clears a fixed memory address, then copies 65535 to a fixed memory address (2 times in a row), then clears a fixed memory address (3 times in a row), then copies 12800 to a fixed memory address, then returns.
- `scale_color_registers_by_factor`: Loops 5 times, each iteration reading a 16-bit word from a table at a fixed address, splitting it into three nibble fields (bits 0-3, 4-7, 8-11), multiplying each field by the value in d2, dividing each product by 15, masking back to the original bit positions, ORing the three scaled fields together, and writing the result sequentially to COLOR01 through COLOR05.
- `frag_lea_jsr_movea_move_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a1, then copies the memory at an offset from a1 to a fixed memory address, then jumps to another point in the code.
- `allocate_chip_memory_blocks`: Calls the OpenChip library function with allocation type 3 and size 41936, then stores the returned base address and a series of offsets derived by adding cumulative increments (3200, 6530, 9862, 6144, 12288, 18432) into three consecutive global pointer tables at offsets a fixed address, a fixed address, and a fixed address, and stores the final cumulative offset into a separate global variable.
- `frag_move_addi_cmp_bne_rts`: Short code fragment that copies 224 to d0, then copies d0 to the memory at a6 (advancing a6), then copies the memory at a0 (advancing a0) to the memory at a6 (advancing a6), then adds 2 to d0, then compares d0 with 240, then branches if the last result was not zero, then returns.
- `build_display_list_commands`: Constructs Amiga display list command words into a buffer pointed to by a global pointer, writing initial blitter and move commands, then loops to emit 16 identical beam-position move commands with incrementing row offsets.
- `initialize_audio_channels`: Saves registers a0 and a1, writes 1920 to the INTENA register and 255 to the ADKCON register, then calls two helper subroutines eight times each: four times with chip-RAM addresses at offsets a fixed address, a fixed address, a fixed address, and a fixed address, and four times with addresses in the custom audio channel registers starting at a fixed address through a fixed address, before restoring a0 and a1.
- `frag_move_clr_rts`: Short code fragment that copies 16 to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `frag_movea_move_rts`: Short code fragment that copies the memory at an offset from a0 to a1, then copies the memory at a1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then returns.
- `process_queued_command_buffers`: Saves registers d0-d5 and a0-a4, then subtracts a word from a global counter at offset 50 of a structure from another global word at offset 52; if the result is negative it clears that counter to zero.
- `process_command_stream`: Processes a command byte stream pointed to by offset 26 of the structure in a0, dispatching on opcodes (negative values for special commands like reset, data copy, and chain-link; non-negative values as regular commands).
