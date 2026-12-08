# Game 6141 (cosmic bouncer (1988)(readysoft)[cr qtx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06141). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908554 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 23 raw-word lines |
| Functions named and described | pass, 25 of 25 named (0 author symbols), 25 of 25 described (10 by rule, 10 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 143 of 143 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4096 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 695 of 695 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 25492 |
| code | 2734 |
| data | 683935 |
| padding | 809 |
| unused | 195584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf:bootblock | 1 | 22 | 2 |
| logged disk load from Cosmic Bouncer (1988)(ReadySoft)[cr QTX].adf boot-block load | 1 | 92 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 509 | 16 |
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
