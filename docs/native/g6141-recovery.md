# Game 6141 (cosmic bouncer (1988)(readysoft)[cr qtx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06141). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (913146 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 43 raw-word lines |
| Functions named and described | pass, 66 of 66 named (0 author symbols), 66 of 66 described (18 by rule, 36 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1512 of 1512 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4096 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2604 of 2604 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 22919 |
| code | 10890 |
| data | 682945 |
| padding | 808 |
| unused | 195584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf:bootblock | 1 | 22 | 2 |
| logged disk load from Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf boot-block load | 1 | 92 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2418 | 57 |
| Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf bytes 394240-398336 (code never loaded by a reference run) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 43 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |

## Cases handled

- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: custom-format (non-DOS) disk, 1371 non-empty blocks: matched against track-loaded segments
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: the boot block reads 22528 bytes from disk offset 856064 to an address (found statically); recovered as a unit
- runtime segment an address: 1512 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- cosmic bouncer (1988)(readysoft)[cr qtx]/Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf: bytes 394240-398336 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target, 1 immediate+address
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

- `update_graphics_tables`: Copies data between memory locations, updates global variables, configures audio DMA parameters, and sets up audio channel settings.
- `initialize_chip_memory_and_audio_pointers`: Clears multiple global variables, stores a pointer from a0 into one of them, then calls two routines through offsets from a library base.
- `initialize_audio_and_dma`: Configures audio channel 2 by setting its length, control high byte, period to 400, and volume to 64, then enables DMA channels via the DMACON register.
- `run_main_game_loop_frame`: Disables interrupts, saves registers, and checks the vertical blank bit; if set and a level counter is positive, it processes input, updates scrolling coordinates by multiplying a global value by 40 for two blitter entries, decrements multiple timers to trigger state changes or reset values, calls several subroutines for game logic, and finally restores interrupts before jumping to the system vector.
- `initialize_audio_dma_state`: Disables DMA via DMACON, enables interrupts by writing INTENA with bit 15 set, then calls subroutines to initialize state and configure audio and DMA.
- `initialize_audio_and_copy_sprites`: If a global flag is zero, initializes the audio channel by writing a sample address to the audio location register, setting length to 2048, period to 400, and volume to 64, then waits in a loop of 200 iterations before setting length to 1.
- `copy_and_merge_data_blocks`: Copies 20 longwords from the buffer in a0 to a global table at offset 17746, then if a global flag is nonzero, OR-merges 20 longwords from two other source tables into that same destination table.
- `setup_bitblt_operations`: Computes graphics coordinates and memory addresses from global variables using division and multiplication, then loops twice to configure the Amiga blitter by writing source and destination pointers, control word a fixed address, and size 1474 to hardware registers, polling DMACONR for blitter readiness before each transfer.
- `frag_clr_bsr_beq_cmp_bne_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then branches if the last result was zero, then compares d1 with a location in the code, then branches if the last result was not zero, then returns.
- `process_input_and_update_state`: Checks a state byte and CIAA_PRA bit 7 for joystick input; when the fire button is pressed it decrements a countdown word, loads new values from a table pointer into global variables, and resets the state on sentinel detection, then writes to INTENA and INTREQ registers and increments a frame counter before returning via RTE.
- `initialize_rendering_and_audio_state`: Calls a setup routine, computes memory addresses from global variables using multiplications by 20 and 40, then branches based on a state byte: either configures audio channel 2 registers (length, period, volume) with a delay loop and initializes multiple game-state memory locations, or dispatches through a function-pointer table at 16862.
- `frag_move_rte`: Short code fragment that copies 6144 to a fixed memory address, then returns from the exception.
- `load_constant_and_delay`: Loads the value 23 into register d0, executes 29 no-op instructions as a delay, then returns.
- `configure_audio_dma_channel`: Tests bit 0 of a global flag; if set, enables audio DMA via DMACON, writes sample data pointer to AUD2LCH, sets AUD2LEN to 2069, AUD2PER to 428, and AUD2VOL to 64, runs two delay loops of 160 iterations each, then disables DMA and sets AUD2LEN to 1.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_display_colors`: Calls a library routine at offset -60 from a6 in a loop until the result is at least 28, then sets COLOR00 to white (4095), clears three word fields at offsets 8, 22, and 36 of a global structure, and stores the value 256 into six separate global variables.
- `frag_move_clr_rts`: Short code fragment that copies 500 to a fixed memory address, then copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_movem_subq_mulu_lea_adda_bsr_rts`: Short code fragment that saves registers on the stack, then subtracts 1 from d6, then multiplies d6 by 38 (unsigned), then loads the address of a fixed memory address into a0, then adds d6 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_lea_bsr_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 380 to a fixed memory address, then copies 26776 to a fixed memory address, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 45 to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies 209 to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies 64 to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_rts_4`: Short code fragment that copies 181 to a fixed memory address, then calls another routine, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `initialize_rendering_data`: Calls a setup routine, then computes memory addresses from global variables using multiplications by 40 and shifts.
- `update_position_values`: Reads two 16-bit globals, stores their low bytes into four separate byte locations with offsets: one value is incremented by 8 before its second store, and the other is incremented by 20 (20) before its second store.
- `frag_tst_beq_lea_bpl_bsr_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then tests a fixed memory address, then branches if the last result was not negative, then loads the address of a fixed memory address into a0, then calls another routine, then clears a fixed memory address, then returns.
- `setup_bitblt_operations_2`: Loops twice to configure the Amiga blitter: each iteration polls DMACONR bit 6 for readiness, then writes BLTAPTH from a running source pointer, BLTDPTH from a table entry plus offset 1200, BLTCON0 as a fixed address, and BLTSIZE as 916, advancing the source by 560 each pass.
- `configure_bitblt_operations`: Calls a helper routine, stores the incoming pointer into a global variable, then makes five Graphics library calls through offsets -18, -30, -12, -24, and -6 of a library base loaded from a global.
- `update_movement_counters`: Calls another routine to get a joystick value in d0, then tests bits 1 and 9 to increment or decrement a horizontal counter at a global variable with bounds checks against 209 and 64; tests derived parity bits from the joystick word to increment (up to twice) or decrement a vertical counter at another global with bounds checks against 184 and 45.
- `update_opposite_movement`: Calls another routine to get a joystick value in d0, then tests bits 1 and 9 in reversed order compared to the other handler: bit 1 decrements the horizontal counter (bounded at 64) and bit 9 increments it (bounded at 209); derived parity from bit 0 decrements the vertical counter (bounded at 45) and parity from bit 8 increments it up to twice (bounded at 184).
- `configure_blitter_loop`: Loops ten times reading a byte from a table, multiplying it by 276 to compute a source address offset by a global base, then for each iteration waits until bit 6 of DMACONR is clear and programs the blitter with two operations: first a fill writing -1 as the mask at BLTCON0 with destination pointer from a computed chip-memory address, then a copy of 928 words using mode a fixed address.
- `copy_sprite_pattern_data`: Clamps a global variable to zero if negative, then copies sprite pattern data from indexed tables into bitplane memory using Blitter DMA transfers across seven sprites with two planes each, followed by two passes of byte-by-byte copying of 8-byte rows at stride 40 into separate destination offsets for two sprites across two planes each.
- `frag_movem_bsr_bne_move_bra`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then branches if the last result was not zero, then copies 22190 to a fixed memory address, then copies 65535 to a fixed memory address, then copies 40 to a fixed memory address, then restores saved registers from the stack, then jumps to another point in the code.
- `initialize_structure_fields`: Calls another routine to obtain a base address, then converts relative offsets at positions 4, 8, 12, and 16 of the structure into absolute pointers by adding the base.
- `process_bouncer_phases`: Iterates through active bouncers to calculate their screen coordinates based on phase offsets, then updates their sprite animation frames by cycling through horizontal and vertical direction states using a helper routine.
- `update_object_state`: Reads two words from offsets 10 and 12 of the structure in a0 and a pointer from offset 4, then calls a bit-shifting routine with a count of 2.
- `shift_bits_accumulate_words`: Reads 16-bit words from memory through a1, shifting each into d0 left by one bit at a time.
- `handle_keyboard_interrupt`: Reads the CIA-A interrupt control register and, if bit 3 is set, reads the keyboard serial data register, sets bit 6 of the CIA-A control register, calls another routine, and then clears bit 6 again.
- `set_bit_in_table_byte`: Loads a base address into a0, complements and rotates the byte in d0 right by one, then tests bit 7 of that result.
- `clear_bit_and_delay_loop`: Clears a single bit in a byte addressed through a0 using bit number from d0 masked to 3 and byte offset from d1 shifted right by 3 and masked to 15.
- `copy_boot_code_to_chip`: Raises the processor interrupt priority level to 7 by writing to the status register, then disables all interrupts and DMA by writing 32767 to INTENA, INTREQ, and DMACON. It copies bytes from a source address in chip memory starting at 28534 to destination address 32768 until 42 bytes have been transferred, then jumps unconditionally to the copied code at address 32768.
- `frag_movea_clr_cmpa_bne_subq_jmp`: Short code fragment that copies 0 to a0, then clears the memory at a0 (advancing a0), then compares a0 with 32768, then branches if the last result was not zero, then copies 32896 to a0, then compares a0 with an address, then branches if the last result was not zero, then copies a fixed memory address to a0, then subtracts 2 from a0, then jumps to the address in a0.
- `frag_move_tst_bmi_rts`: Short code fragment that copies a fixed memory address to d0, then tests a fixed memory address, then branches if the last result was negative, then returns, then copies a location in the code to d0, then returns.
- `initialize_audio_and_read_joysticks`: Checks whether a global variable is negative; if so it reads the CIAA_PRA register for joystick fire buttons and disk status, then calls routines to configure audio channels and set up DMA parameters by writing to DMACON with bit 15 set to enable DMA channels.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_bsr_jmp`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_move_rte_2`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
- `process_event_queues`: Calls an event-processing routine four times with pointers to four different global data structures at addresses 16028, 16080, 16184, and conditionally 16132.
- `configure_audio_channel`: Stores the input value into a global variable, then uses it as an index multiplied by 8 into a table at 41896 to load two pointers.
- `setup_audio_dma_parameters`: Saves all registers on the stack and calls another routine, then initializes all four Amiga audio channels by writing a common sample address from a global variable into each channel's LCH register, setting LEN to 1, PER to 200, and VOL to 64 for each.
- `frag_lea_bsr_cmpi_beq`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a0, then calls another routine, then does the same 2 steps again (2 more times), then compares a fixed memory address with 2, then branches if the last result was zero, then loads the address of a fixed memory address into a0.
- `frag_movea_clr_move_rts`: Short code fragment that copies the memory at a0 to a1, then clears the memory at an offset from a1, then copies the memory at a2 (advancing a2) to the memory at an offset from a1, then returns.
- `init_audio_channel_structs`: Populates four channel descriptor structures in memory, each containing a base pointer value, two longwords copied from a source table, and a small integer identifier (1, 2, 8, or 4), then calls a helper routine after each of the first three.
- `frag_clr_move_movea_rts`: Short code fragment that clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies the memory at a0 to a1, then clears the memory at an offset from a1, then copies the memory at an offset from a0 to a1, then copies the memory at a1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then returns.
- `process_event_queue`: Processes a linked-list event queue pointed to by offset 18 of the structure in a0, dispatching on command codes 128 through 132: code 128 initializes sprite position and dimensions from a sub-record, codes 129 and 130 toggle DMA audio bits via DMACON at a fixed address, code 131 sets a delay counter by multiplying with a table value, and code 132 loads animation frame data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_collision_data`: Writes structured collision data entries to a memory buffer, populating fields with incrementing values and copying data from a lookup table based on byte values from another buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_andi_rts`: Short code fragment that merges 136 into a fixed memory address, then masks a fixed memory address with 247, then merges 8 into a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_addq_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then adds 4 to a1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_swap_addq_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 (advancing a0) to d1, then copies d1 to the memory at an offset from a1, then swaps the halves of d1, then copies d1 to the memory at an offset from a1, then adds 8 to a1, then loops back while counting down d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_lsr_movea_clr_subq_tst`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then shifts d0 right by 2, then copies a location in the code to a0, then clears the memory at a0 (advancing a0), then subtracts 1 from d0, then tests d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
