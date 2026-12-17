# Game 6141 (cosmic bouncer (1988)(readysoft)[cr qtx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06141). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908554 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 23 raw-word lines |
| Functions named and described | pass, 57 of 57 named (0 author symbols), 57 of 57 described (21 by rule, 28 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 143 of 143 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4096 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1252 of 1252 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 23856 |
| code | 4818 |
| data | 683488 |
| padding | 808 |
| unused | 195584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf:bootblock | 1 | 22 | 2 |
| logged disk load from Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf boot-block load | 1 | 92 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1066 | 48 |
| Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf bytes 394240-398336 (code never loaded by a reference run) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 43 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |

## Cases handled

- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: custom-format (non-DOS) disk, 1371 non-empty blocks: matched against track-loaded segments
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: the boot block reads 22528 bytes from disk offset 856064 to an address (found statically); recovered as a unit
- runtime segment an address: 143 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: bytes 394240-398336 look like code no run loaded: recovered position-independently (load address unknown)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: 2 logged loads cover 26624 bytes of the image
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 22-22 (bytes 11264-11776) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.90)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 33-302 (bytes 16896-155136) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.77)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 308-495 (bytes 157696-253952) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.05)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 506-766 (bytes 259072-392704) outside the filesystem hold data, not code (opcode density 0.015, entropy 6.61)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 781-787 (bytes 399872-403456) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.31)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 792-807 (bytes 405504-413696) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.18)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 990-991 (bytes 506880-507904) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.87)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1001-1072 (bytes 512512-549376) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.27)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1089-1160 (bytes 557568-594432) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.34)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1177-1180 (bytes 602624-604672) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.21)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1188-1188 (bytes 608256-608768) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.30)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1199-1208 (bytes 613888-619008) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.34)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1210-1210 (bytes 619520-620032) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.77)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1221-1237 (bytes 625152-633856) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.46)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1243-1243 (bytes 636416-636928) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.25)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1254-1274 (bytes 642048-652800) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.00)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1276-1276 (bytes 653312-653824) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.18)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1287-1309 (bytes 658944-670720) outside the filesystem hold data, not code (opcode density 0.006, entropy 3.58)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1320-1320 (bytes 675840-676352) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.63)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1331-1353 (bytes 681472-693248) outside the filesystem hold data, not code (opcode density 0.009, entropy 4.05)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1364-1386 (bytes 698368-710144) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.19)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1397-1397 (bytes 715264-715776) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.78)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1408-1431 (bytes 720896-733184) outside the filesystem hold data, not code (opcode density 0.011, entropy 4.30)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1441-1441 (bytes 737792-738304) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.97)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1452-1514 (bytes 743424-775680) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.35)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1518-1518 (bytes 777216-777728) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.72)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1529-1565 (bytes 782848-801792) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.17)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1573-1573 (bytes 805376-805888) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.92)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1584-1611 (bytes 811008-825344) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.92)
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: blocks 1617-1617 (bytes 827904-828416) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.13)
- RAMSCAN: 4 confirmed routine segment(s) from the run-end RAM image, 666 bytes, added as run-time units
- 1 never-loaded region(s), 4096 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 5 packed track region(s), 77824 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `frag_ori_andi_rts` (runtime segment an address (routine scan, confirmed)): Short code fragment that merges 136 into a fixed memory address, then masks a fixed memory address with 247, then merges 8 into a fixed memory address, then returns. Kind: disk hardware check. Pass path: CIAB_PRB is read and modified in sequence to check disk drive hardware state.

## Functions


### Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf:bootblock

- `initialize_interrupts`: Sets up interrupt control registers by writing specific values to hardware addresses, enables interrupts with a bitmask, and configures system memory locations with fixed values before making a library call to initialize system resources.
- `frag_move_jmp`: Short code fragment that copies 65535 to a fixed memory address, then jumps to another point in the code.

### logged disk load from Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_input_and_update_state`: Checks input status from hardware registers including joystick/mouse fire buttons, updates game state variables based on input conditions, and manages interrupt flags for system response by modifying interrupt enable and request registers.
- `frag_move_rte_2`: Short code fragment that copies 6144 to a fixed memory address, then returns from the exception.
- `load_constant_and_return`: Loads the value 23 into register d0, executes a long sequence of no-operation instructions as padding or delay, then returns.
- `configure_audio_dma_channel`: Checks bit 0 of a global variable and if set, writes to Amiga custom chip audio DMA registers for channel 2: sets the DMA control to enable audio DMA, loads a source address from a global variable into the audio length counter register, sets period to 428 and volume to 64, runs two delay loops of 160 iterations each, then disables audio DMA and sets the audio length to 1.
- `frag_move_clr_rts`: Short code fragment that copies 500 to a fixed memory address, then copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 45 to a fixed memory address, then calls another routine, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies a location in the code to a fixed memory address (2 times in a row), then copies 68 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies a location in the code to a fixed memory address (2 times in a row), then copies 36 to a fixed memory address, then returns.
- `frag_move_rts_6`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_8`: Short code fragment that copies 1 to a fixed memory address (2 times in a row), then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then returns.
- `initialize_rendering_data_structures`: Calls another routine, then computes a base memory address from several global variables using multiplication by 40 and addition; conditionally adjusts the address based on comparisons of two global counters against thresholds 57 and 13.
- `update_position_byte_values`: Reads a 16-bit value from one global variable and stores its low byte to two separate byte locations, adding 8 before storing to the second; reads another 16-bit global variable and stores its low byte to two more locations, adding 20 before storing to the last one.
- `frag_tst_beq_lea_bpl_bsr_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then tests a fixed memory address, then branches if the last result was not negative, then loads the address of a fixed memory address into a0, then calls another routine, then clears a fixed memory address, then returns.
- `setup_blitter_transfer_operations`: Saves all registers, waits for the blitter by polling bit 6 of DMACONR, then loops twice configuring blitter source and destination pointers from a table entry and a chip memory address, setting BLTCON0 to a fixed address and BLTSIZE to 916, advancing the source pointer by 560 bytes each iteration.
- `configure_blitter_and_load_bitmap`: Calls another routine to set up blitter transfer operations, saves all registers, stores a0 into a global variable, then makes five library calls through a base pointer loaded from a table: one with command 6, one with command 1, one with command 7 and value 41 in d1, one with command 2, and one with command 38 using a different data source.
- `update_movement_counters_forward`: Calls another routine to get a status word, then tests bits 1 and 9 of that word to increment or decrement a horizontal counter in a global variable with bounds checks against 209 and 64; also tests parity-derived bits from the status word to adjust a vertical counter with bounds at 184 and 45.
- `update_movement_counters_reverse`: Calls another routine to get a status word, then tests bits 1 and 9 in reversed order compared to a similar routine: bit 1 decrements the horizontal counter (bounded at 64) while bit 9 increments it (bounded at 209); parity-derived bits adjust the vertical counter downward from 184 or upward toward 45.
- `configure_blitter_loop_with_offsets`: Reads a byte from a table, multiplies it by 276 to compute a source address offset added to a base, then runs an outer loop of 10 iterations each containing an inner loop of 2 blitter operations that wait for the blitter, set destination and source pointers, BLTCON0 to a fixed address, and BLTSIZE to 1474, advancing source by 92 bytes and destination by 16000 per operation.
- `init_bouncer_object`: Reads a command stream, validates a global identifier, then for each of two bouncers computes an offset by multiplying an index by 1068 into a base table and copies two words from the computed location into a destination structure.
- `update_bouncer_positions_and_wrap`: Updates two bouncer objects by computing their positions from a base address and an index multiplied by 264, storing the result as four word fields in each output structure.
- `store_constants_into_structure_fields`: Loads the constant 18540 into d1, copies it as four separate words into offsets 2, 6, 10, and 14 of the structure pointed to by a2, stores the long a fixed address at address 18540, clears a word at offset 8 of the structure in a0, then branches unconditionally to another location.
- `read_two_bits_and_increment_counter`: Saves all registers, loads a buffer pointer from offset 4 of the structure in a0 into a1, reads two words from offsets 10 and 12 into d0 and d1, then calls another routine to shift 2 bits from the word stream.
- `frag_cmp_bne_subq_bra`: Short code fragment that compares d3 with 2, then branches if the last result was not zero, then subtracts 1 from d7, then jumps to another point in the code.
- `extract_bits_and_store_sprite_data`: Compares d3 with 3 and branches if not equal; when equal it calls another routine to shift 10 bits from the word stream into d0, masks d3 to 10 bits and checks for 1023 before subtracting 32, then stores d1 at offset 12, d0 at offset 10, and a1 at offset 4 of the structure in a0 before restoring registers and returning.
- `shift_bits_from_word_stream`: Takes a bit count in d2 and reads 16-bit words from the buffer pointed to by a1, shifting them left into d0 one bit at a time; when the shift counter reaches zero it loads the next word and resets the counter to 16, continuing until all requested bits are shifted, then returns the upper 16 bits of the result in d3.
- `handle_keyboard_interrupt`: Reads the CIA-A interrupt control register and, if bit 3 is set, reads the keyboard serial data register, sets bit 6 of the CIA-A control register, calls another routine, and then clears bit 6 again.
- `toggle_bit_in_color_register_array`: Loads address 19786 into a0, complements d0, rotates it right by 1 bit, copies d0 to d1, and tests bit 7; if set it branches to another routine.
- `clear_bitmask_and_wait_for_blank`: Masks d0 to 3 bits and d1 to 4 bits, then clears one bit in a bitmask array indexed by those values at address in a0.
- `copy_bytes_and_jump_chip`: Disables interrupts by masking the status register to 9984, clears all three interrupt request registers at a fixed address, a fixed address, and a fixed address by writing 32767, then copies bytes from a source address in chip RAM to destination 32768 until the source pointer reaches 28574, and finally jumps to address 32768.
- `frag_clr_cmpa_bne_movea_subq_jmp`: Short code fragment that clears the memory at a0 (advancing a0), then compares a0 with 32768, then branches if the last result was not zero, then copies 32896 to a0, then compares a0 with an address, then branches if the last result was not zero, then copies a fixed memory address to a0, then subtracts 2 from a0, then jumps to the address in a0.
- `frag_move_tst_bmi_rts`: Short code fragment that copies a fixed memory address to d0, then tests a fixed memory address, then branches if the last result was negative, then returns.
- `frag_move_rts`: Short code fragment that copies a location in the code to d0, then returns.
- `read_joystick_status`: Reads the joystick/mouse fire buttons and disk status from a hardware register and returns immediately without modifying any data.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_bsr_jmp`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_move_rte`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
- `process_collision_data`: Calls a subroutine multiple times with different memory addresses to process collision-related data, and conditionally calls another routine based on the value of a global variable.
- `configure_audio_channels`: Initializes audio channel configurations by loading parameters from memory tables, copying data to audio registers, and setting up sample data pointers for multiple channels.
- `setup_audio_dma_parameters`: Initializes audio DMA parameters by writing specific values to audio registers including sample addresses, lengths, periods, and volumes, then executes a delay loop before enabling DMA channels.
- `load_and_process_data`: Loads addresses into registers and calls a routine to process data structures, repeating this sequence three times with different memory locations, then compares a word value with a constant and branches if equal.
- `frag_movea_clr_move_rts`: Short code fragment that copies the memory at a0 to a1, then clears the memory at an offset from a1, then copies the memory at a2 (advancing a2) to the memory at an offset from a1, then returns.
- `setup_audio_channels`: Initializes multiple audio channel configurations by loading different addresses into a register, setting up various parameters including hardware addresses, memory values, and channel flags, then calls a processing routine for each configuration before making a conditional branch.
- `frag_clr_move_movea_rts`: Short code fragment that clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies the memory at a0 to a1, then clears the memory at an offset from a1, then copies the memory at an offset from a0 to a1, then copies the memory at a1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then returns.
- `update_collision_data`: Processes collision-related data and updates object properties based on conditional flags and hardware register states, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_collision_data`: Writes structured collision data entries to a memory buffer, populating fields with incrementing values and copying data from a lookup table based on byte values from another buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_andi_rts`: Short code fragment that merges 136 into a fixed memory address, then masks a fixed memory address with 247, then merges 8 into a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_addq_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then adds 4 to a1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_swap_addq_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 (advancing a0) to d1, then copies d1 to the memory at an offset from a1, then swaps the halves of d1, then copies d1 to the memory at an offset from a1, then adds 8 to a1, then loops back while counting down d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_lsr_movea_clr_subq_tst`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then shifts d0 right by 2, then copies a location in the code to a0, then clears the memory at a0 (advancing a0), then subtracts 1 from d0, then tests d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
