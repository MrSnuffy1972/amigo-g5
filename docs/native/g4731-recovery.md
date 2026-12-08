# Game 4731 (Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04731). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3687136 top-level bytes in 30 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 52 of 52 named (0 author symbols), 52 of 52 described (0 by rule, 22 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 23194 of 23194 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 381292 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 24384 of 24384 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9485 |
| code | 81602 |
| data | 3163987 |
| padding | 958 |
| unused | 431104 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf:bootblock | 1 | 39 | 3 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf:bootblock | 1 | 39 | 3 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf:bootblock | 1 | 16 | 1 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf:bootblock | 1 | 39 | 3 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf boot-block load | 1 | 94 | 2 |
| logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1089 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23068 | 25 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf:blocks 500-710 (bytes 256000-364032)#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf:blocks 1100-1335 (bytes 563200-684032)#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: custom-format (non-DOS) disk, 1542 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: custom-format (non-DOS) disk, 1521 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf: custom-format (non-DOS) disk, 1598 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: custom-format (non-DOS) disk, 1529 non-empty blocks: matched against track-loaded segments
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf: the boot block reads 7168 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 562 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 22632 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.08)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 10-353 (bytes 5120-181248) hold a RNC2: Rob Northen RNC2 Compressor stream (176128 -> 231274 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 360-447 (bytes 184320-229376) hold a RNC2: Rob Northen RNC2 Compressor stream (45056 -> 74240 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 450-490 (bytes 230400-251392) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.06)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 500-710 (bytes 256000-364032) hold a RNC2: Rob Northen RNC2 Compressor stream (108032 -> 175530 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf:blocks 500-710 (bytes 256000-364032)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 720-783 (bytes 368640-401408) hold a RNC2: Rob Northen RNC2 Compressor stream (32768 -> 73216 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 790-1045 (bytes 404480-535552) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 88% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1050-1105 (bytes 537600-566272) hold a RNC2: Rob Northen RNC2 Compressor stream (28672 -> 72704 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1110-1143 (bytes 568320-585728) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.12)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1150-1377 (bytes 588800-705536) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 95% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1380-1558 (bytes 706560-798208) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.57)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf: blocks 1560-1599 (bytes 798720-819200) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.37)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 10-291 (bytes 5120-149504) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 300-361 (bytes 153600-185344) hold a RNC2: Rob Northen RNC2 Compressor stream (31744 -> 75264 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 370-399 (bytes 189440-204800) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.11)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 410-678 (bytes 209920-347648) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 680-747 (bytes 348160-382976) hold a RNC2: Rob Northen RNC2 Compressor stream (34816 -> 75264 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 750-770 (bytes 384000-394752) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.17)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 780-1056 (bytes 399360-541184) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 89% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1060-1116 (bytes 542720-571904) hold a RNC2: Rob Northen RNC2 Compressor stream (29184 -> 73216 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1120-1393 (bytes 573440-713728) hold 5 packed streams (C: Compact, RNC2: Rob Northen RNC2 Compressor) found by scanning, 89% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1400-1473 (bytes 716800-754688) hold a RNC2: Rob Northen RNC2 Compressor stream (37888 -> 69120 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1480-1500 (bytes 757760-768512) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.92)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1510-1584 (bytes 773120-811520) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.46)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf: blocks 1590-1599 (bytes 814080-819200) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.43)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf: 2 logged loads cover 8192 bytes of the image
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf: blocks 4-10 (bytes 2048-5632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.16)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf: blocks 20-350 (bytes 10240-179712) outside the filesystem hold data, not code (opcode density 0.021, entropy 6.93)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf: blocks 353-746 (bytes 180736-382464) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.89)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf: blocks 750-1599 (bytes 384000-819200) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.05)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 10-275 (bytes 5120-141312) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 96% of the bytes
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 350-380 (bytes 179200-195072) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.41)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 650-715 (bytes 332800-366592) hold a RNC2: Rob Northen RNC2 Compressor stream (33792 -> 69152 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 720-738 (bytes 368640-378368) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.23)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 1040-1094 (bytes 532480-560640) hold a RNC2: Rob Northen RNC2 Compressor stream (28160 -> 69120 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 1100-1335 (bytes 563200-684032) hold a RNC2: Rob Northen RNC2 Compressor stream (120832 -> 205762 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf:blocks 1100-1335 (bytes 563200-684032)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 1340-1404 (bytes 686080-719360) hold a RNC2: Rob Northen RNC2 Compressor stream (33280 -> 70656 bytes)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 1410-1489 (bytes 721920-762880) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.33)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 1491-1493 (bytes 763392-764928) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.09)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 1498-1553 (bytes 766976-795648) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.32)
- Street Fighter II - The World Warrior (1992)(U.S. Gold)[cr CSL][b dump]/Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf: blocks 1560-1599 (bytes 798720-819200) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.36)
- 2 never-loaded region(s), 381292 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 312832 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 3 of 4)[cr CSL].adf:bootblock

- `load_boot_address_and_trap`: Loads the address 22 bytes past its own position into a0, stores that pointer into the absolute memory location at offset 128 in chip RAM (the warm-start vector), then executes a software trap to hand control to Kickstart.
- `init_hardware_and_copy_boot_code`: Raises the processor interrupt priority to supervisor level 7, sets up the stack pointer and chip RAM base in a6, writes 32767 to the DMACON, INTENA, and INTREQ registers at offsets 150, 154, and 156 of the custom chip registers.
- `clear_buffer_copy_table_init_hardware`: Clears 10000 longwords starting at chip RAM address 16384, then copies 41 entries of three longwords each from a ROM table to a destination in chip RAM with a stride of 40 bytes per entry.

### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 4 of 4)[cr CSL].adf:bootblock

- `load_boot_address_and_trap_2`: Loads the address 22 bytes past its own position into a0, stores that pointer into the absolute memory location at offset 128 in chip RAM (the warm-start vector), then executes a software trap to hand control to Kickstart.
- `init_hardware_and_copy_boot_code_2`: Raises the processor interrupt priority to supervisor level 7, sets up the stack pointer and chip RAM base in a6, writes 32767 to the DMACON, INTENA, and INTREQ registers at offsets 150, 154, and 156 of the custom chip registers.
- `clear_chipmem_init_coprocessor`: Clears 10000 longs at chip memory address 16384, then copies 41 entries of 12 bytes from a ROM table at an address into chip memory at 18956 with a stride of 40 bytes per entry.

### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf:bootblock

- `load_chip_data_and_jump`: Sets up two memory ranges via offset 36 of the structure in a1 (first range length 7168 bytes at chip address a fixed address with size an address, then a second range of length 1024 at the same chip address) and calls an external routine through offset -456 of a6 for each.

### Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 2 of 4)[cr CSL][b dump].adf:bootblock

- `load_vector_and_trap_zero`: Loads the address of an inline data value at offset twenty-two from the program counter into a0, stores that pointer into a global variable at absolute short address one hundred twenty-eight, then executes a trap zero instruction.
- `disable_interrupts_copy_code_jump`: Raises the processor interrupt priority level to 7, sets the stack pointer near the top of chip RAM, and writes 32767 to three consecutive Custom chip registers at offsets 150, 154, and 156.
- `clear_buffer_and_copy_table_init_hardware`: Clears 10000 longwords starting at chip RAM address 16384, then copies 41 entries of three longwords each from a ROM table to a destination in chip RAM with a stride of 28 bytes per entry.

### logged disk load from Street Fighter II - The World Warrior (1992)(U.S. Gold)(Disk 1 of 4)[cr CSL][b dump].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `render_stage_background_tiles`: Dispatches on a state word: in one state it decodes text characters into an eight-plane bitmap buffer using a font table, advancing a pointer and incrementing the state; in another state it computes parallax scroll offsets from two coordinate values and draws background tiles row by row using integer square root approximation and fixed-point scaling for depth effects.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `check_timer_and_update_subsystems`: Saves registers d0-d7 and a0-a6, increments a global byte counter at offset a fixed address, then compares two nearby global bytes; if the first is greater than or equal to the second it clears that counter.
- `update_audio_channel_periods`: Updates four audio channel period values by reading command nibbles from a control word, searching a frequency table for matching entries, and writing results to AUD0LCH through AUD3LCH hardware registers.
- `update_scroll_layer_state`: Initializes or updates a scroll layer structure pointed to by a6, extracting high-nibble command flags from bytes 0 and 2, looking up layer parameters from a table indexed by those flags via a3, computing scroll positions and thresholds, then dispatching sub-handlers based on the low nibble of byte 2 including values 3, 5, and 9.
- `dispatch_scroll_command_nibble`: Calls another routine, reads the low nibble of the word at offset 2 of the structure in a6, and if nonzero branches to one of several handlers indexed by that nibble (values 0 through 6, 7, 10, and 14).
- `process_scroll_command_nibble`: Reads a scroll command nibble from offset 3 of the structure in a6, masked by high or low nibble depending on a global direction flag at offset 1597 divided by 3, and subtracts or adds it to the 16-bit scroll position at offset 16 of that structure.
- `look_up_scroll_target_threshold`: Searches a table of 12-bit thresholds indexed by the byte at offset 18 of the structure in a6, with each entry group spaced 74 bytes apart, finding the first threshold greater than or equal to the masked word at offset 0.
- `update_scroll_position_and_clamp_bounds`: Reads a word from offset 24 of the structure in a6; if nonzero, adjusts the word at offset 16 by adding or subtracting the byte at offset 23 depending on the sign bit of offset 22, clamping against the value at offset 24.
- `process_controller_input_state_machine`: A large multi-branch routine that reads bytes from offsets in the structure pointed to by a6, uses a lookup table via a4 for directional mapping, computes scaled deltas from nibble fields, and updates word values at offsets 6 and 8 of the structure in a5.
- `dispatch_command_byte_nibble`: Reads the low nibble of byte 2 in the structure pointed to by a6 and branches to one of six handlers for values 9, 11, 12, 13, 14, or 15; otherwise falls through to read the high nibble of byte 3 and dispatches via a second branch chain covering values 0 through 15.
- `dispatch_controller_input_command`: Reads the low nibble of a byte at offset 3 in the structure pointed to by a6 and uses it as an index into a large jump table to dispatch one of many sub-behaviors.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `transform_bcd_digit_pairs_via_multiply`: Extracts three nibble-like fields (bits 0-3, 4-7, and 8-11) from d1 and d0, subtracts the d0 fields from the d1 fields, multiplies each difference by d2, shifts right by 4, masks the results, adds back the original d0 nibbles, and OR-combines all three into d3 as a packed output value.
- `integer_sqrt_approximation`: Computes an integer square root of an unsigned input by starting from a bit-length estimate and repeating divide-and-average steps until the estimate stops changing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_bset_rts`: Short code fragment that merges 40 into the memory at a6 (advancing a6), then merges 4 into the stack, then sets bit d7 of the memory at an offset from a1, then returns.
- `expand_bitmask_to_structure`: Reads a bitmask from a buffer in a0 and, for every set bit, sets a corresponding bit in a multi-byte structure pointed to by a1 at offsets 8, 9, and 10.
- `propagate_collision_bits`: The routine reads a small bitfield from a source byte pointer and, using a set of bit indices supplied in registers, sets corresponding bits in two bytes located at offsets eight and nine from a base pointer, and continues the same pattern into further bytes.
- `expand_bitmask_adjacency_bits`: Reads individual bits from a source bitmask buffer pointed to by a0, byte by byte across offsets 0 through at least 8, and for each set bit found, sets a corresponding adjacent bit in the destination structure pointed to by a1 at offsets 7 through 12.
- `expand_bitmask_to_adjacency_matrix`: Reads a multi-byte bitmask from a buffer in a0 and, for every set bit, updates a corresponding bit in a target structure pointed to by a1 at offsets 7, 8, and 9 based on a predefined mapping of bit positions.
- `propagate_bitfield_mappings`: Reads bits from a source bitfield at a byte pointer and, based on bit indices stored in registers, conditionally sets specific bits in a series of destination bytes located at increasing offsets from a base pointer.
- `expand_bitmask_to_structure_2`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination structure pointed to by a1 at offsets 6, 7, and 8.
- `copy_bitfield_to_bytes`: The routine tests individual bits in four consecutive bytes pointed to by a pointer and sets corresponding bits in three bytes at offsets six, seven and eight from a base pointer.
- `propagate_bitmask_bytes`: The routine copies bits from three bytes pointed to by a pointer using a set of bit indices supplied in registers, and ORs the corresponding bits into three consecutive bytes pointed to by another pointer.
- `map_bits_to_bitmask`: Reads a bitstream from a buffer in a0 and, based on the value of each bit, sets specific bits in a three-byte bitmask located at offsets 5, 6, and 7 of a structure pointed to by a1.
- `propagate_bitmask_flags`: The routine reads a four-byte bitmask from a pointer and, using several input registers as bit selectors, sets corresponding bits in three bytes located at offsets five, six and seven from a base pointer.
- `copy_bitfield_to_bytes_2`: The routine copies bits selected by eight bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer offset.
- `map_bitmask_to_structure`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination structure pointed to by a1 at offsets 4 through 7.
- `map_collision_bits`: The routine reads a source byte stream through a pointer and, based on a set of bit tests driven by several registers, sets individual bits in three consecutive bytes pointed to by another pointer.
- `propagate_bitmask_to_bytes`: The routine copies bits from four bytes pointed to by a pointer into three bytes at an offset from a pointer.
- `map_bitmask_to_structure_2`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a target structure pointed to by a1 at offsets 3 through 6.
- `expand_bitmask_to_structure_3`: Reads a bitmask from a source buffer pointed to by a0 and, based on the status of specific bits, sets corresponding bits in a destination structure pointed to by a1 at offsets 3, 4, and 5.
- `map_bits_to_bitmask_2`: Reads a sequence of bits from a source buffer pointed to by a0 and, based on the position of each set bit, sets corresponding bits in a destination buffer pointed to by a1 at various offsets.
- `copy_bits_to_output_bytes`: The routine copies bits from four input bytes pointed to by a pointer, using bit positions supplied in registers, into four output bytes pointed to by an integer pointer.
- `copy_bitfield_to_bytes_3`: The routine copies bits selected by a set of bit indices from four consecutive bytes pointed to by a pointer into three consecutive bytes pointed to by an integer pointer, setting destination bits according to the source bits.
- `map_bits_to_bitmask_3`: Reads bits from a source buffer pointed to by a0 and, based on the bit position, sets corresponding bits in a destination buffer pointed to by a1.
- `copy_bitplane_mask`: The routine copies bits from a four-byte source pointed to by a pointer, using bit positions supplied in registers, into four consecutive bytes pointed to by an integer pointer by setting individual bits with OR operations.
- `propagate_bitmask_bytes_2`: The routine reads a source byte stream via a pointer and, using a set of bit positions supplied in registers, conditionally sets bits in three destination bytes pointed to by an offset.
- `map_bit_permutation`: Reads bits from a source buffer pointed to by a0 and, based on a bit-mapping pattern defined by registers d0 through d7, sets corresponding bits in a destination buffer pointed to by a1.
- `map_bitfield_to_bytes`: Maps bits from four input bytes pointed to by a0 into four output bytes pointed to by a1 using a fixed permutation defined by d0, d1, and d2 through d7.
