# Game 4003 (Indy Heat): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04003). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (940556 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 23 raw-word lines |
| Functions named and described | pass, 276 of 276 named (0 author symbols), 276 of 276 described (138 by rule, 114 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1578 of 1578 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 73834 bytes, 58 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4254 of 4263 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 29103 |
| code | 11754 |
| data | 896112 |
| padding | 3 |
| unused | 3584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Indy Heat.adf:bootblock | 1 | 115 | 3 |
| logged disk load from Indy Heat.adf boot-block load | 1 | 94 | 2 |
| logged disk load from Indy Heat.adf boot-block load | 1 | 0 | 0 |
| logged disk load from Indy Heat.adf boot-block load | 1 | 0 | 0 |
| logged disk load from Indy Heat.adf boot-block load | 1 | 318 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 36 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2223 | 169 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 747 | 32 |
| Indy Heat.adf:blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown) | 1 | 730 | 58 |

## Cases handled

- Indy Heat/Indy Heat.adf: custom-format (non-DOS) disk, 1751 non-empty blocks: matched against track-loaded segments
- Indy Heat/Indy Heat.adf: the boot block reads 10752 bytes from disk offset 512 to an address (found statically); recovered as a unit
- Indy Heat/Indy Heat.adf: the boot block reads 2048 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- Indy Heat/Indy Heat.adf: the boot block reads 512 bytes from disk offset 893952 to an address (found statically); recovered as a unit
- Indy Heat/Indy Heat.adf: the boot block reads 1024 bytes from disk offset 894464 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-fresh-click-unpk01): 36 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 730 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 503 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- Indy Heat/Indy Heat.adf: 4 logged loads cover 14336 bytes of the image
- Indy Heat/Indy Heat.adf: blocks 22-92 (bytes 11264-47616) hold a IMP: File Imploder stream (36352 -> 73834 bytes)
- Indy Heat/Indy Heat.adf:blocks 22-92 (bytes 11264-47616)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Indy Heat/Indy Heat.adf: blocks 1742-1745 (bytes 891904-893952) hold a IMP: File Imploder stream (2048 -> 1276 bytes)
- Indy Heat/Indy Heat.adf: blocks 1749-1753 (bytes 895488-898048) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.71)
- Indy Heat/Indy Heat.adf: blocks 1755-1759 (bytes 898560-901120) outside the filesystem hold data, not code (opcode density 0.012, entropy 2.91)
- 1 never-loaded region(s), 73834 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 839168 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `manage_dma_operations` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Manages DMA operations by testing bits in hardware registers, calling multiple routines for data processing, and performing various arithmetic and memory operations. Kind: disk hardware check. Pass path: branch taken when ADKCON, DSKLEN, and DSKPTH values match expected hardware configuration.
- `setup_disk_dma_parameters` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Loads a hardware register address into a1, writes various values to offsets 36, 150, 158, 126, 32, and 156 of the register space, shifts d0 right by one bit, sets bit 15, and writes the result twice to offset 36 before returning. Kind: disk hardware sync/check. Pass path: branch taken when DSKSYNC check passes (bne.b an address or bne.b an address).
- `frag_move_tst_rts` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns. Kind: disk hardware check. Pass path: rts instruction is executed, followed by moveq #an address, d2 and clr.w -an address(a3).
- `frag_move_tst_bpl_moveq` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a3, then branches if the last result was not negative, then loads 255 into d1. Kind: disk hardware check. Pass path: branch taken when ADKCON register check passes.
- `frag_move_addq_bclr_bset_rts` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a3 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: branch taken when CIAB_PRB reading confirms valid disk hardware.
- `frag_moveq_move_bclr_bsr_rts` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns. Kind: disk hardware check. Pass path: CIAB_PRB read value matches expected hardware signature.
- `modify_cia_port_bits` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Modifies bits in a CIA port register by clearing specific bits, writing the modified value to a memory location, setting a bit, and writing again. Kind: disk hardware check. Pass path: The check passes when CIAB_PRB reads expected hardware values, typically following the dbra/d2 loop path in sub_B540 or the subq.w/d2 path in sub_B4EC, where the code continues to load data rather than jumping to a sabotage routine.
- `frag_bsr_move_rts` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: The check passes when CIAB_PRB reads expected hardware state, typically branching to load data or continue execution. Based on the call sites and the use of CIAB_PRB (which is a hardware register for Amiga's CIAB chip), this appears to be c.
- `update_cia_port_bits` (blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)): Saves registers d1 and d2 to stack, reads a byte from memory at offset a fixed address, sets bits 0-6, adds 3 to register d0, clears bit d0 of the read value, subtracts 3 from d0, uses d0 as an index into a table, tests bit 0 of the table value, and clears bit 2 of the original byte before returning. Kind: disk hardware check. Pass path: tst.b d1; bmi.b an address; bclr.b #an address, d0.

## Functions


### Indy Heat.adf:bootblock

- `initialize_dma_transfer`: Configures DMA transfer parameters through a series of memory writes to specific offsets, then invokes a library routine to execute the transfer before proceeding with additional setup operations.
- `frag_move_eor_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `process_data_block`: Processes a data block by decrementing a counter in register d1, clearing register d2, shifting register d0 right by one bit, and looping back if the result is not zero.

### logged disk load from Indy Heat.adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Indy Heat.adf boot-block load

- `allocate_memory_and_initialize_structure`: Clears the color register at offset 128 in chip memory, allocates a block of an address bytes with fast memory flags via AllocMem, then initializes fields in the structure pointed to by a1 including storing a pointer at offset 40, a value of 5632 at offset 36, a word value of 2 at offset 28, and copies a3 into offset 44.
- `initialize_chip_and_allocate_memory`: Calls two initialization subroutines, sets a word at offset 28 of the structure in a5 to 9 and clears offset 36, calls an OS library function via offset negative 456 of the open library, then zeroes eight ten-byte entries starting at offset 0 of the structure in a4.
- `copy_vector_table_to_chip_ram`: Raises the interrupt priority level to 7 by writing 9984 to the status register, switches the stack pointer to a6, then copies nine longwords from a local table to chip RAM starting at address a fixed address.
- `open_screens_and_windows`: Calls the intuition library to open a screen and a window, storing their handles into the structure at offsets twelve and eight.
- `frag_lea_moveq_move_adda_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a5, then loads 114 into d7, then copies the memory at a0 (advancing a0) to the memory at a5 (advancing a5) (4 times in a row), then adds 26 to a5, then loops back while counting down d7, then returns.
- `frag_moveq_bra`: Short code fragment that loads 16 into d7, then loads 0 into d0, then jumps to another point in the code.
- `call_os_function`: Performs a library call through a function pointer located at offset 12 of the structure in a6, with an offset of -288 from that pointer.
- `copy_and_process_data`: Copies 2048 bytes from a source address to memory location 4096, then processes a series of data structures by updating their fields and calling a library routine.
- `allocate_chip_memory_blocks`: Loops over a range of chip memory addresses, storing each block's start address at offset 40, size 5632 at offset 36, cumulative byte count at offset 44, and value 2 at offset 28 of the structure in a5.
- `shift_and_copy_data_block`: Reads two offset values from the structure in a0 at offsets 4 and 8, copies three longwords from a secondary location into those offsets, then reads a count and a signed value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `traverse_tree_with_bit_testing`: Performs a binary search or tree traversal using a 16-bit index in d1 where the high byte tracks depth and the low byte tracks position.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_sprite_data_registers`: Loads the base address of the custom chips into a4, zeroes d0, then writes zero as a word to sixteen consecutive 16-bit sprite data registers starting at offset 324 in the custom chip memory, covering sprites 0 through 7 with both their primary and secondary data fields.
- `disable_interrupts_render_sprites`: Writes 32 to the custom chip interrupt-enables register to disable blitter interrupts, then polls bit 5 of the same register until it clears.
- `render_sprite_list_with_blitter`: Clears a table of 168 longwords at offset 17096 of the structure in a6, then iterates over a null-terminated list starting at offset 9 of a1, calling a helper for each entry to compute a horizontal offset accumulated into a counter at offset 17094.
- `compute_display_position_and_configure`: Adds coordinate values from a4 and global offsets to compute a screen position, then stores the result at offset 17770 in the structure pointed to by a6.
- `frag_move_bsr_movem_rts`: Short code fragment that copies d0 to the memory at an offset from a6, then calls another routine, then copies several registers to or from memory, then returns.
- `frag_move_bsr_movem_rts_2`: Short code fragment that copies d0 to the memory at an offset from a6, then calls another routine, then copies several registers to or from memory, then returns.
- `frag_move_addq_mulu_neg_lea_rts`: Short code fragment that copies a0 to the memory at an offset from a6, then copies the memory at a0 to d0, then adds 1 to d0, then multiplies d0 by the memory at an offset from a0 (unsigned), then negates d0, then loads the address of an indexed entry from a0 into a0, then copies a0 to the memory at an offset from a6, then returns.
- `call_helper_five_times_sequentially`: Moves the value in d0 to d6, then calls a nearby subroutine.
- `frag_move_lsr_bcc_rts`: Short code fragment that copies 2826 to d7, then shifts d6 right by 1, then branches if the carry flag is clear, then copies 3066 to d7, then returns.
- `blit_sprite_data_to_bitmap`: Calls a helper to resolve a source pointer, then reads a byte count and shift amount from the structure in a6.
- `compute_indexed_offset_with_bounds_check`: Masks d0 to 8 bits, loads a pointer from offset 17806 in a6, then compares the masked value against two bounds stored at offsets 6 and 4 of that structure.
- `initialize_hardware_and_clear_display`: Sets the stack pointer to an address derived from a global data area at offset 19158, writes 32767 to both DMACON and INTENA to enable all DMA and interrupts, then raises the supervisor interrupt mask to 7.
- `frag_lea_bsr`: Short code fragment that loads the address of the memory at an offset from a6 into a4, then calls another routine, then loads the address of the memory at an offset from a6 into a4, then calls another routine, then loads the address of the memory at an offset from a6 into a4.
- `frag_tst_beq_movea_bpl_move_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then copies the memory at an offset from a4 to a0, then tests the memory at an offset from a0, then branches if the last result was not negative, then copies d0 to the memory at an offset from a4, then returns.
- `shift_byte_array_and_validate_signature`: Tests a flag at offset 17840 in a6, reads a byte from offset 17, then shifts five bytes upward through the array starting at offset 17871, inserting the new byte at offset 17875.
- `frag_tst_beq_move_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then copies 9 to the memory at an offset from a0, then copies 9000 to the memory at an offset from a0, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d7, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_bsr_tst_bne_cmpi_st_bra`: Short code fragment that calls another routine, then tests the memory at an offset from a6, then branches if the last result was not zero, then calls another routine, then compares the memory at an offset from a6 with 69, then branches if the last result was not zero, then sets the memory at an offset from a6 to all ones, then calls another routine, then jumps to another point in the code.
- `copy_values_to_display_registers`: Tests a byte at offset 18041 in a6 and branches if nonzero.
- `frag_tst_bpl_st_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not negative, then sets the memory at an offset from a4 to all ones, then sets the memory at an offset from a6 to all ones, then returns.
- `swap_linked_nodes_update_copper`: Loops forever, checking a byte at offset 17061 from a6; when it is zero, swaps two pointers at offsets 6310 and 6314 in the structure pointed to by a6, writes pointer plus 1810 into the COP1LCH hardware register, calls another routine, then repeats.
- `frag_move_add_bhi_eori_swap_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then branches if the comparison was higher (unsigned), then exclusive-ors an address into d0, then swaps the halves of d0, then copies d0 to the memory at an offset from a6, then returns.
- `frag_lea_add_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds d0 to d0, then copies an indexed entry from a0 to d0, then returns.
- `transfer_amounts_between_entries`: Calls another routine, then loops over 8 entries of 10 bytes each starting at a fixed address; for each entry whose first long is zero and second long is nonzero, adds 78442 to the first long and subtracts it from the second.
- `decompose_value_into_digits_2`: Saves the input word and longword, then calls a helper routine six times with divisors one million, sixty-five thousand five hundred thirty-six, ten thousand, one thousand, one hundred, and ten to extract each decimal digit place.
- `compare_counter_and_select_value`: Loads 47 into d0, increments it by one word, subtracts d2 from d1, and if no carry adds d2 back to d1.
- `frag_moveq_subq_bpl_move_rts_2`: Short code fragment that loads 0 into d6, then subtracts 1 from d7, then branches if the last result was not negative, then copies d0 to the memory at a0 (advancing a0), then returns.
- `frag_tst_rts`: Short code fragment that tests the memory at an offset from a6, then returns.
- `frag_sf_add_move_bsr_bne_tst_beq_bra`: Short code fragment that clears the memory at an offset from a6, then adds the memory at an offset from a6 to d0, then copies d0 to the stack, then calls another routine (2 times in a row), then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was zero, then clears the memory at an offset from a6, then jumps to another point in the code.
- `frag_bsr_move_cmp_blt_addq_rts`: Short code fragment that calls another routine, then copies the memory at an offset from a6 to d0, then compares d0 with the top of the stack, then branches if the comparison was less, then adds 2 to a7, then returns.
- `frag_sf_bsr_bne_rts`: Short code fragment that clears the memory at an offset from a6, then calls another routine (3 times in a row), then branches if the last result was not zero, then returns.
- `copy_sprite_data_from_source`: Calls three initialization subroutines to set up parameters, then loads a pointer from offset 4212 of the structure in a6 and copies 104 longwords in a loop: each iteration stores the first longword at offset 10752 of the pointed-to block into the buffer at offset 18368 of a6, and stores the next sequential longword from the source into the buffer at offset 17948 of a6.
- `frag_move_ext_rts`: Short code fragment that copies a location in the code to d0, then sign-extends d0, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then returns.
- `read_random_bytes_from_tables`: Calls another routine three times, masking results with 31, 15, and 31 to form indices.
- `initialize_doubly_linked_list_nodes`: Initializes a circular doubly-linked list header at offset 17810 from a6 pointing to itself, then loops 64 times inserting nodes from a table into the list.
- `initialize_four_sub_structures`: Clears a byte at offset 17848 from a6, then calls another routine four times with pointers to structures at offsets 15834, 16710, 16418, and 16126 from a6.
- `frag_moveq_move_divu_lea_movea_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d0, then divides d0 by 11 (unsigned), then loads the address of the memory at an offset from a6 into a1, then copies a1 to a3, then jumps to another point in the code.
- `relink_node_in_linked_list`: Walks a doubly-linked list from a3 comparing a key at offset twelve against d0 until it exceeds or reaches an end marker.
- `relink_node_and_update_fields`: Searches a doubly-linked list starting from a2 for a node matching d1 and d3b; if not found by the end marker in a1, uses the next pointer.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `install_cia_timer_interrupt_handler`: Sets INTENA to mask bit 3 only, stores the address of a handler routine into the absolute vector at address 104, then writes to CIA-A interrupt control register to clear and configure timer-A interrupts with a latch value of 150 in the timer low byte.
- `handle_cia_keyboard_interrupt`: Reads the CIA-A serial data register, inverts and rotates it right by one to form a bitmask stored at offset sixteen of a global buffer.
- `handle_cia_interrupt_and_acknowledge`: Clears the appropriate bit in a CIA interrupt register based on d0, installs another routine as the vector at absolute address 104, acknowledges the CIA by writing to its interrupt control register at offset 3329 from the custom chip base, sets INTREQ bit 3, and reprograms the CIA timer A control register to 89.
- `handle_cia_interrupt_request`: Saves registers on the stack, stores its own address into the system vector at absolute address 104, clears bit 6 of the CIAA Control register, acknowledges the interrupt by writing to the CIAA Interrupt Control and Custom INTREQ registers, then restores registers and returns from exception.
- `init_car_object_fields_2`: Initializes eight car object structures pointed to by a4, setting speed values (30, 40, 50), lane indices (1 through 8), sprite offsets from a global table, driver name strings (ASCII: HAM, NOZA, LIZ, CPU), and acceleration/deceleration parameters at fixed field offsets.
- `init_car_object_fields`: Initializes eight car object structures pointed to by a4, setting speed values (30, 40, 50), lane indices (1 through 8), sprite offsets from two tables, pointer addresses, and position data copied from a global table.
- `frag_sf_bsr_bra`: Short code fragment that clears the memory at an offset from a4, then calls another routine (3 times in a row), then jumps to another point in the code.
- `frag_tst_bne_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then copies 3 to the memory at an offset from a4, then returns.
- `frag_tst_bne_move_rts_clr_sf`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then copies 100 to the memory at an offset from a4, then returns, then copies the memory at an offset from a4 to the memory at an offset from a4 (2 times in a row), then clears the memory at an offset from a4 (2 times in a row), then returns.
- `frag_move_moveq_rts`: Short code fragment that copies 30 to the memory at an offset from a4, then loads 1 into d0, then copies d0 to the memory at an offset from a4 (5 times in a row), then returns.
- `frag_bsr_moveq_bra`: Short code fragment that calls another routine, then loads 40 into d0, then jumps to another point in the code.
- `frag_move_lea_moveq_bra`: Short code fragment that copies a0 to the memory at an offset from a6, then loads the address of a location in the code into a0, then loads 0 into d0, then copies 534 to d1, then jumps to another point in the code.
- `initialize_batch_then_unlink_node`: Tests a flag byte at offset 17837 of the structure in a6; if zero it copies a pointer from offset 17602 to offset 17598, then loops eight times calling a helper with d3 incremented by 32 each iteration until d3 exceeds 256, and sets the flag byte to one.
- `frag_bsr_moveq_bra_2`: Short code fragment that calls another routine, then loads 40 into d0, then jumps to another point in the code.
- `frag_sf_lea_moveq_move_bra`: Short code fragment that clears the memory at an offset from a6, then loads the address of a location in the code into a0, then loads 0 into d0, then copies 534 to d1, then jumps to another point in the code.
- `frag_tst_beq_move_movea_bsr_subi_bpl_sf`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 256 to d3, then copies the memory at an offset from a6 to a0, then calls another routine, then subtracts 32 from d3, then branches if the last result was not negative, then clears the memory at an offset from a6, then jumps to another point in the code.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a6 into a1, then calls another routine, then loads the address of the memory at an offset from a6 into a1, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_lea_movea_moveq_move_bsr_addq_dbra`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then copies a0 to a2, then loads 31 into d7, then copies the memory at a2 (advancing a2) to d0, then calls another routine, then copies d0 to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `frag_moveq_bsr_lsr_ror_move_rts`: Short code fragment that loads 0 into d1, then calls another routine, then shifts d0 right by 4, then calls another routine, then shifts d0 right by 4, then calls another routine, then rotates d1 right by 8, then copies d1 to d0, then returns.
- `frag_moveq_and_mulu_lsr_ror_or_rts`: Short code fragment that loads 15 into d2, then masks d2 with d0, then multiplies d2 by d3 (unsigned), then shifts d2 right by 8, then rotates d1 right by 4, then merges d2 into d1, then returns.
- `initialize_blitter_descriptor_pointers`: Stores pointers to three structures within the data area of a6 (at offsets 24, 2118, and 4212) into global variables at offsets 6310, 6314, and 6386 respectively, calling an initialization routine for each.
- `initialize_structure_and_copy_table`: Calls a routine with value 53760 in d0 to obtain a pointer, stores it at offset 0 of the structure in a0, then calls another initialization routine.
- `frag_lea_clr_move_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a1, then clears the memory at a1, then copies a1 to the memory at an offset from a0, then returns.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies the memory at a0 to a1, then copies 3359 to d7, then clears the memory at a1 (advancing a1) (4 times in a row), then loops back while counting down d7, then returns.
- `blit_four_frames_with_vblank_sync`: Disables interrupts by writing 32 to the interrupt enable register, polls bit 5 of the custom interrupt request register until clear, then increments a counter at offset 6338 in the structure pointed to by a6.
- `blit_two_pointers_with_vblank_sync`: Disables interrupts by writing 32 to the interrupt enable register, polls bit 5 of the custom interrupt request register until clear, then increments a counter at offset 6338 in the structure pointed to by a6.
- `check_pointers_wait_blitter`: Compares two pointers in the structure pointed to by a6 at offsets 28 and 2122 against values stored at offsets 1830 and 3924 respectively; if both match, calls another routine once and then polls bit 6 of the DMA control register until it clears.
- `frag_movea_move_clr_addq_rts`: Short code fragment that copies the memory at an offset from a0 to a1, then copies d7 to the memory at a1 (advancing a1), then copies d6 to the memory at a1 (advancing a1), then copies a4 to the memory at a1 (advancing a1), then clears the memory at a1, then adds 6 to the memory at an offset from a0, then returns.
- `store_address_pair_to_structure`: Stores five address register values (a1 through a5) into consecutive 4-byte slots starting at offset 1848 of the structure in a0, splitting each 32-bit value into two 16-bit halves written to successive word offsets.
- `frag_bsr_lea_movem_move_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies several registers to or from memory (2 times in a row), then copies d7 to the memory at an offset from a0, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `test_flag_and_setup_blitter_regs`: Tests a byte at offset 17061 in the structure pointed to by a6 and branches away if nonzero.
- `process_block_with_blitter_wait`: Reads a count and index from the buffer in a0, sets up pointers via a2 and a1, disables interrupts by writing 32 to INTENA, then polls bit 5 of INTENAR until clear.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then calls another routine, then returns.
- `free_memory_block_in_list`: Disables interrupts by writing 32 to the interrupt enable register, polls bit 5 of the custom interrupt request register until clear, then increments a counter at offset 6338 in the structure pointed to by a6.
- `insert_node_into_sorted_list`: Searches a table of eight 10-byte entries starting at address 4096 to find which range contains the pointer in a0, selects one of two free-list heads at offsets 6318 or 6326 based on entry type, disables interrupts via INTENA, increments a nesting counter, aligns and stores a size field, then inserts the node into a sorted linked list by walking from the head.
- `frag_move_lea_cmpa_bne_add_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then loads the address of an indexed entry from a0 into a2, then compares a2 with the memory at a0, then branches if the last result was not zero, then copies the memory at a2 to the memory at a0, then copies the memory at an offset from a2 to d0, then adds d0 to the memory at an offset from a0, then returns.
- `frag_add_move_addq_andi_movea_sub_bra`: Short code fragment that adds a0 to d0, then copies a0 to d1, then adds 7 to d1, then masks d1 with 65528, then copies d1 to a0, then masks d0 with 65528, then subtracts a0 from d0, then jumps to another point in the code.
- `frag_lea_clr_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then clears the memory at a0, then clears the memory at an offset from a0, then does the same 3 steps again, then returns.
- `restore_stack_and_reinstall_handler`: Pops registers a5 and a6 from the stack frame, saves d0, calls a routine with a PC-relative table address, then copies 512 bytes from the local stack area using another routine.
- `frag_move_bsr_lea_rts`: Short code fragment that copies 13056 to d0, then calls another routine, then copies a0 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a0, then copies a0 to the memory at a0, then copies a0 to the memory at an offset from a0, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `allocate_and_load_segment_data`: Allocates 56 bytes of memory via a size-based allocation call using the value at offset 16 of the input structure in a0, stores the result at offset 12 of that structure, then reads two words from offsets 0 and 2 into d1 and d2.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `load_and_copy_segment_block`: Saves registers a0-a5, calls two routines on the input structure in a0.
- `frag_move_dbra_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2), then loops back while counting down d7, then jumps to another point in the code.
- `transfer_segment_via_dma`: Reads two words from offsets 0 and 2 of the structure in a0 into d1 and d2, loads the pointer at offset 12 into a0, zeroes d3, and calls the DMA transfer routine.
- `frag_cmp_movem_rts`: Short code fragment that compares d0 with d0, then restores saved registers from the stack, then returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `clear_structure_array_entries`: Dereferences a0 to get a base pointer, computes two addresses offset by 8022 and 21504 bytes respectively, then loops 84 times writing zeros to five longword positions per iteration: offsets 10752 from each base, offset 21504 from the second base, and the first longword at each advancing pointer.
- `frag_movem_movea_move_clr_bsr_rts`: Short code fragment that saves registers on the stack, then copies a0 to a1, then copies the memory at an offset from a1 to d0, then copies the memory at an offset from a1 to a0, then clears the memory at an offset from a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_clr_bra`: Short code fragment that compares the memory at a0 with an address, then branches if the last result was zero, then clears the memory at a0 (advancing a0), then clears the memory at a0, then jumps to another point in the code.
- `decode_bitpacked_chunk_header`: Reads a chunk header from the source buffer pointed to by a3, copying 12 bytes of configuration into the output buffer at a0 and storing a 4-byte count in d2 and a 2-byte signed flag in d3.
- `decode_bitpacked_run_header`: Reads bit-packed bytes backwards from the source buffer pointed to by a3, shifting each into d3 with carry propagation, to determine a run length stored in d4 and a type code in d0 (values 0 through 3).
- `decode_bitpacked_run_segment_3`: Reads three bytes backwards from the source buffer pointed to by a3, shifting each into d3 with carry propagation into d4, then adds 5 to d4 and sets d0 to 3 before branching to a shared decoding loop that reads repeat counts from a table and decodes bit-packed values.
- `frag_moveq_bra_2`: Short code fragment that loads 4 into d4, then loads 3 into d0, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 3 into d4, then loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 2 into d4, then loads 1 into d0, then jumps to another point in the code.
- `decode_bitpacked_run_segment_2`: Reads a repeat count from a table indexed by a register, then decodes that many bit-packed values from a source buffer pointed to by a3 into a destination buffer pointed to by a4, using variable-length bit reads from the compressed stream.
- `decode_bitpacked_run_segment`: Reads a repeat count from a table indexed by a register, then decodes that many bit-packed values from a source buffer pointed to by a3 into a 32-bit accumulator in d2 using a shift-and-refill loop.
- `copy_bytes_with_bit_shift`: Reads a 16-bit offset from a table indexed by a register, then shifts a multi-byte accumulator left one bit per iteration (pulling additional bytes from a source buffer when the low byte overflows) for a count read from another table entry.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `run_dma_with_flag_checks`: Saves registers d1-d3 and a0, calls a track segment offset computation routine, restores them, then writes the value 8191 to a hardware register at address a fixed address plus an offset of an address.
- `compute_track_segment_offset_with_dma`: Saves registers d1-d3 and a0, calls a track segment offset computation routine, restores those registers, then writes 33536 to the DMA control register to enable DMA channels.
- `frag_moveq_bra_8`: Short code fragment that loads 13 into d0, then jumps to another point in the code.
- `frag_moveq_tst_beq_bsr_lea_rts`: Short code fragment that loads 0 into d0, then tests the memory at an offset from a6, then branches if the last result was zero, then calls another routine, then loads the address of a location in the code into a0, then loads 0 into d0, then loads 0 into d1, then calls another routine, then returns.
- `check_flag_pair_and_run_batch`: Tests a byte at offset 45978 of the structure in a6 for non-zero and another byte at offset 45939 for zero; if both conditions hold, it calls several subroutines in sequence, then calls one more routine that loads 40 into d0, and finally stores 255 into the byte at offset 45939.
- `frag_move_lea_bsr_bra`: Short code fragment that copies d0 to the stack, then loads the address of a location in the code into a0, then calls another routine, then copies the top of the stack to d0, then jumps to another point in the code.
- `frag_moveq_move_suba`: Short code fragment that loads 0 into d1, then loads 0 into d2, then copies 32768 to d3, then subtracts a0 from a0.
- `compute_track_segment_offset`: Saves registers d1-d7 and a0-a5 on the stack, sets up a local frame in a3, and stores input parameters (d1-d3, a0, a1) into local variables at offsets -36 through -24.
- `initialize_disk_drive_channels`: Loops four times, each iteration clearing three word fields at offsets negative-4, negative-6, and negative-8 of the structure in a3, then checks bit 2 of CIAA_PRA for disk readiness.
- `initialize_disk_drive_hardware`: Loops up to four times checking bit 3 of CIAA_PRA for a disk-ready signal.
- `read_disk_sector_with_retry`: Loops up to ten times calling a DMA read setup with word count 64 from a buffer at offset 6 of a5, then checks the result via another routine.
- `process_sprite_update_cycle`: Loops up to eleven times, each iteration computing a per-sprite base address by multiplying a counter at offset negative-8 of the parameter block by 1088 and adding it to a structure pointer from offset negative-24.
- `frag_move_sub_mulu_rts_2`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a3 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts_2`: Short code fragment that copies the memory at an offset from a3 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a3, then adds 1 to the memory at an offset from a3, then returns.
- `frag_movea_moveq_lea_move_dbra_rts_2`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `interleave_word_bits`: Calls another routine, performs bitwise shifts and masks on the returned values in d0 and d2, and returns the result.
- `frag_move_and_add_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with a location in the code, then masks d1 with a location in the code, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_and_r`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with a location in the code, then returns.
- `fill_longwords_with_alternating_pattern_2`: Fills 256 consecutive longwords from a base pointer with a fixed alternating-bit pattern, writing eight per loop pass.
- `fill_blit_descriptors_in_loop`: Disables interrupts, then loops a counter at offset 6338 of the structure in a6, calling a helper each iteration to obtain a stride value and storing computed source and destination pointers into offsets 76, 80, and 84 of the structure in a2 along with blitter control words at offsets 64, 66, and 88.
- `queue_multiple_blit_descriptors`: Disables interrupts and increments a counter at offset 6338 of the structure in a6, then calls a helper four times in sequence, each time computing different source and destination addresses from offsets returned by the helper and storing blitter descriptor fields (offsets 64, 66, 76, 80, 84, 88) into the structure in a2 with varying control words.
- `reset_blitter_registers`: Calls another routine to wait for the blitter, then enables DMA by writing 32832 to DMACON, sets BLTCDAT to all-ones from a constant table, loads a word from that table into BLTCDAT at offset 112, and clears the BLTAMOD, BLTBMOD, and BLTDMOD registers at offsets 100, 98, and 102.
- `frag_move_lsr_bsr_2`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `encode_longword_with_xor_mask`: Masks d0 with a constant from a nearby table, XORs the result with an address to produce a parity-like pattern, then combines it with the masked original using shifts and bit 31 manipulation.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `frag_move_tst_rts_2`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq_2`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a3, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts_2`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a3 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts_2`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `step_position_to_target`: Compares a stored position from a table indexed by a value at offset negative 36 of the structure in a3 against the target in d2, calls a stepping routine once for each unit of absolute difference with direction one or negative one, and then stores the target into the same table entry.
- `poll_disk_ready_with_timeout`: Loops 85 times checking bit 4 of CIAA_PRA for a disk-ready signal, calling another routine with parameters 3 and -1 each iteration.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_masked_port_byte`: Reads a counter from offset negative thirty-six of the structure in a3 and the joystick port register, then clears one bit at a position selected by that counter.
- `frag_bsr_btst_bne_subq_rts_2`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq_2`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `initialize_track_segment_table`: Calls an initialization routine, then loads a pointer from offset 18788 of the structure in a6 into a0 and calls the DMA transfer routine with d1 as 1759, d2 as 1, and d3 as 32768.
- `frag_bsr_movea_lea_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a6 to a3, then loads the address of the memory at an offset from a6 into a0, then copies a0 to a1, then jumps to another point in the code.
- `copy_linked_list_and_transfer`: Copies pairs of longwords from nodes pointed to by a0 into the block pointed to by a3, advancing through a linked list until a0 equals a1, then loads a pointer from offset 18788 of the structure in a6 and calls the DMA transfer routine with d1 as 1759, d2 as 1, and d3 as 32769.
- `frag_move_bsr_rts`: Short code fragment that copies 512 to d0, then calls another routine, then copies a0 to the memory at an offset from a6, then returns.
- `frag_move_movea_bra`: Short code fragment that copies 512 to d0, then copies the memory at an offset from a6 to a0, then jumps to another point in the code.
- `frag_move_lea_movea_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then loads the address of the memory at an offset from a6 into a1, then copies a1 to a2, then jumps to another point in the code.
- `frag_cmp_beq_movea_cmpa_bne_rts`: Short code fragment that compares d0 with the memory at an offset from a1, then branches if the last result was zero, then copies the memory at a1 to a1, then compares a1 with a2, then branches if the last result was not zero, then compares d0 with d0, then returns.
- `frag_cmpa_rts`: Short code fragment that compares a7 with a6, then returns.
- `allocate_copy_and_link_block`: Allocates memory using the size at offset 8 of the input structure in a0 plus 4 bytes, then allocates a second block using that size plus 10 and 4 more bytes.
- `copy_block_and_link_node`: Copies a block of longwords from a source pointed to by a3 to a destination pointed to by a4 in a loop controlled by d7, then inserts the node at a1 into a doubly linked list headed by a global pointer at offset 15814 of the structure in a6.
- `frag_lea_move_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies a0 to the memory at a0, then copies a0 to the memory at an offset from a0, then returns.
- `frag_lea_bra_2`: Short code fragment that loads the address of the memory at an offset from a6 into a5, then jumps to another point in the code.
- `frag_move_movea_rts`: Short code fragment that copies a7 to the memory at an offset from a5, then copies the memory at a5 to a5, then copies the memory at an offset from a5 to a7, then returns.
- `unlink_node_and_free_block`: Reads a word from offset 532 of the node in a5, unlinks the node from its doubly linked list by patching the forward and backward pointers of its neighbors, decrements a counter at offset 6376 of the structure in a6, then tail-calls another routine to perform memory deallocation or insertion.
- `frag_moveq_ext_add_move_bsr_sub_bmi_add`: Short code fragment that loads 1 into d0, then sign-extends d0, then adds the memory at an offset from a6 to d0, then copies d0 to the stack, then calls another routine, then copies the memory at an offset from a6 to d0, then subtracts the top of the stack from d0, then branches if the last result was negative, then adds 4 to a7, then returns.
- `frag_move_bsr_subq_bne_addq_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then subtracts 1 from the top of the stack, then branches if the last result was not zero, then adds 2 to a7, then returns.
- `frag_lea_bsr_2`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then calls another routine, then loads the address of the memory at an offset from a6 into a0.
- `frag_move_clr_lea_rts`: Short code fragment that copies a0 to the memory at a0, then copies a0 to the memory at an offset from a0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at an offset from a0, then returns.
- `frag_move_bsr_bne_movea_bra`: Short code fragment that copies d0 to the stack, then copies d1 to the stack, then copies a0 to the stack, then calls another routine, then branches if the last result was not zero, then calls another routine, then copies the top of the stack to a0, then copies the memory at an offset from a7 to d1, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 8 to a7, then returns.
- `frag_lea_bra_3`: Short code fragment that loads the address of the memory at an offset from a6 into a2, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_game_state`: Updates global variables and performs audio hardware configuration, including setting timer periods and sample pointers, then copies data from a table to multiple memory locations.
- `frag_move_jmp`: Short code fragment that copies 20037 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rte`: Short code fragment that copies an address to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then copies a0 to the memory at an offset from a7, then returns from the exception.
- `update_position_counters`: Updates four 16-bit counters by adding three to each, then decrements them while checking against a threshold value.
- `increment_and_conditionally_update`: Increments two word-sized counters by two each, checks if one reaches a specific value, and updates a global variable when the condition is met.
- `update_counters_and_copy`: Increments four word-sized counters by two each, checks if one reaches a specific value, and updates a global variable when the condition is met.
- `update_and_calculate_coordinates`: Checks a condition based on a global byte value, updates two word-sized counters, and calculates coordinate offsets by loading values from tables.
- `frag_not_rts`: Short code fragment that inverts a fixed memory address, then returns.
- `initialize_structure_parameters`: Sets a 32-bit value at offset 64 of a structure in a6, copies a pointer to a6 offset 84, clears a 16-bit word at offset 102, and writes 276 and 33248 to offsets 88 and 150 respectively.
- `batch_calculate_coordinate_offsets`: Loads four 16-bit values from a source list into registers and calls another routine to process them into a destination structure pointed to by a1.
- `frag_ext_sub_bmi_cmp_bgt_moveq_bra`: Short code fragment that sign-extends d0, then subtracts d0 from d2, then branches if the last result was negative, then subtracts d1 from d3, then branches if the last result was negative, then compares d3 with d2, then branches if the comparison was greater, then loads 17 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra`: Short code fragment that exchanges d2 and d3, then loads 1 into d4, then jumps to another point in the code.
- `frag_neg_cmp_bgt_moveq_bra`: Short code fragment that negates d3, then compares d3 with d2, then branches if the comparison was greater, then loads 25 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra_2`: Short code fragment that exchanges d2 and d3, then loads 5 into d4, then jumps to another point in the code.
- `frag_neg_sub_bmi_cmp_bgt_moveq_bra`: Short code fragment that negates d2, then subtracts d1 from d3, then branches if the last result was negative, then compares d3 with d2, then branches if the comparison was greater, then loads 21 into d4, then jumps to another point in the code.
- `frag_exg_moveq_bra_3`: Short code fragment that exchanges d2 and d3, then loads 9 into d4, then jumps to another point in the code.
- `frag_neg_cmp_bgt_moveq_bra_2`: Short code fragment that negates d3, then compares d3 with d2, then branches if the comparison was greater, then loads 29 into d4, then jumps to another point in the code.
- `calculate_coordinate_offset`: Processes coordinate data from input registers and stores the results into various global variables at fixed offsets.
- `update_bitfield_from_tables`: Updates a global variable by XORing it with a constant, then enters a loop that reads values from four tables to set bits in a bitfield at a memory location pointed to by a2.
- `initialize_audio_and_sample_data`: Sets audio hardware registers to specific period and volume values, configures a DMA-driven structure with sample pointers and metadata, and calls another routine four times to process individual sample data entries.
- `initialize_structure_fields`: Clears multiple fields in a structure pointed to by a0, sets a byte at offset 29 to 63, and populates several other fields using values from a table indexed by a calculated offset.
- `update_dma_and_return`: Modifies a global byte and a counter, calls four routines with different pointer offsets, writes a word to the DMA controller register, and returns via an exception return.
- `update_entity_dma`: Updates DMA-related fields in a structure based on entity data and clears several counters.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_neg_move_bra`: Short code fragment that negates d1, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d1 to the memory at an offset from a0, then jumps to another point in the code, then copies d1 to the memory at an offset from a0, then jumps to another point in the code, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_entity_state_and_counters`: Iterates through a table to find a valid entry, updates a pointer and a counter in a structure, and performs several arithmetic operations on various counters and values within the same structure, including bitwise inversion and clamping values to a maximum of twelve or fifteen.

### Indy Heat.adf:blocks 22-92 (bytes 11264-47616)#unpacked (raw code file, load address unknown)

- `decompose_value_into_digits`: Copies the input value from d0 into d5 and d1, then calls a helper routine six times with decreasing divisors (an address, an address, 10000, 1000, 100, 10) to extract each decimal digit.
- `calculate_and_store_byte`: Calculates a value by adding 48 to register d0, subtracts register d2 from register d1, and branches based on the carry flag.
- `frag_moveq_subq_bpl_move_rts`: Short code fragment that loads 0 into d6, then subtracts 1 from d7, then branches if the last result was not negative, then copies d0 to the memory at a0 (advancing a0), then returns.
- `manage_dma_operations`: Manages DMA operations by testing bits in hardware registers, calling multiple routines for data processing, and performing various arithmetic and memory operations.
- `copy_bytes_from_bitstream_2`: Copies d2 bytes one at a time from the bitstream buffer pointed to by a3 (pre-decrementing) into the output buffer pointed to by a4 (pre-decrementing), using a backward-counting loop.
- `decode_bitstream_header_codes`: Reads five variable-length codes sequentially from a bitstream via a3, shifting d3 left and pulling new bytes as needed for each code.
- `decode_bitstream_segment_1`: Reads three variable-length codes from a bitstream via a3, shifting bits left and pulling new bytes as needed, accumulating them into d4 with an additional constant offset of 5 after the third code.
- `frag_moveq_bra_5`: Short code fragment that loads 4 into d4, then loads 3 into d0, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 3 into d4, then loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 2 into d4, then loads 1 into d0, then jumps to another point in the code.
- `decode_bitstream_segment_2`: Decodes one segment from a bitstream by reading variable-length codes through a lookup table at offset 4 of a structure in a1, shifting bits out of a word register and refilling from bytes pulled off the stack via a3.
- `decode_bitstream_segment`: Decodes a segment from a bitstream by reading variable-length codes through a lookup table at offset 4 of a structure in a1, shifting bits out of a multi-byte accumulator in d3 with carry propagation from the source buffer pointed to by a3.
- `copy_bytes_from_bitstream`: Reads a bit count from offset 16 of a table indexed by a word value, shifts that many bits out of a multi-byte big-endian accumulator in d3 and d5 to form an offset, then copies that many bytes backwards from the computed source position into a destination buffer pointed to by a4, decrementing a loop counter each iteration.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `write_sector_sync_marks`: Writes a fixed filler pattern followed by the standard sync word into a track buffer for each of four sector positions, calling helpers between writes.
- `retry_disk_dma_read`: Makes up to four attempts to read a disk by setting the DMA length register to 16384, loading the disk pointer from a global variable at offset -24 of the structure in a3, toggling the audio down-mix control register, and enabling disk DMA through DMACON. It checks bit 3 of CIAA_PRA before each attempt and stops early when a helper routine reports success or after all attempts are exhausted.
- `initialize_dma_parameters`: Sets up DMA transfer parameters by loading a hardware register address into a1, writing various values to specific offsets of the register space, and shifting d0.
- `validate_and_set_track_bounds`: Calls a helper to load word values, then verifies that d1 matches the word at offset -18 of the structure in a3, that d2 is less than 11, and that d3 is at most 11.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `process_game_object`: Processes a game object by calculating offsets, performing bit tests, and calling routines to update object state or handle collisions.
- `xor_check_then_dma_transfer`: XORs 1024 bytes at offset 64 of the structure in a5 against a reference buffer at offset 56, returning early if they differ.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a3 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a3 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a3, then adds 1 to the memory at an offset from a3, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `load_and_process_word_values`: Loads a memory address from a5 plus 8 into a0, calls another routine, copies the result to d0 and processes it through multiple register operations including masking, shifting, swapping, and comparisons before returning.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with a location in the code, then masks d1 with a location in the code, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `perform_data_xor_operation`: Saves register d2 to stack, shifts register d1 right by 2 bits, decrements d1, initializes d0 to zero, reads long words from memory pointed to by a0 and XORs them with d0, loops back if d1 is not zero, restores d2 from stack, performs AND operation with a constant, and returns.
- `fill_longwords_with_alternating_pattern`: Fills 256 consecutive longwords from a base pointer with a fixed alternating-bit pattern, writing eight per loop pass.
- `configure_dma_transfer`: Saves a2 to stack, writes 32 to a hardware register at offset 154, tests bit 5 of another hardware register at offset 29, increments a value at offset 6338 in memory, calls another routine, updates memory locations with calculated addresses, sets various DMA parameters, and returns.
- `update_dma_transfer`: Configures DMA transfer settings by manipulating interrupt enable registers, calling other routines to process data, and updating memory locations with calculated values.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies a location in the code to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `modify_and_store_data`: Performs bitwise operations on register d0 including AND with a constant, XOR with a modified value, adds the modified value to itself, shifts right by one bit, sets bit 31, and combines results through AND and OR operations.
- `setup_disk_dma_parameters`: Loads a hardware register address into a1, writes various values to offsets 36, 150, 158, 126, 32, and 156 of the register space, shifts d0 right by one bit, sets bit 15, and writes the result twice to offset 36 before returning.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a3, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a3 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_game_state_2`: Updates game state by performing arithmetic operations, calling other routines to modify input handling, and updating memory locations with calculated values.
- `handle_input_events`: Handles input events by testing bits in a CIA register, calling another routine multiple times, and clearing specific memory locations based on loop iterations.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a3 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `modify_cia_port_bits`: Modifies bits in a CIA port register by clearing specific bits, writing the modified value to a memory location, setting a bit, and writing again.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `update_cia_port_bits`: Saves registers d1 and d2 to stack, reads a byte from memory at offset a fixed address, sets bits 0-6, adds 3 to register d0, clears bit d0 of the read value, subtracts 3 from d0, uses d0 as an index into a table, tests bit 0 of the table value, and clears bit 2 of the original byte before returning.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `calculate_and_process_values`: Writes specific values to CIA registers at various addresses, performs arithmetic operations on registers d0, d1, d2, and d3, tests bits in register d0, compares values with register d0, performs shifts and additions, accesses a table using register d2 as index, and returns.
- `lookup_bitfield_with_sign_flags_2`: Computes two signed differences from input registers d1, d2, d3, takes absolute values while recording sign flags in bits 16 and 17 of d0, then repeatedly shifts both values right by one until each is at most 31.
- `lookup_bitfield_with_sign_flags`: Repeatedly shifts d1 and d2 right by one until both are below the unsigned value in d0, then uses their sum as an index into a table scaled by 32 to read a byte.
