# Game 1636 (robocop (1987)(ocean)[cr qtx][t +1 freestyle]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01636). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908320 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 13 raw-word lines |
| Functions named and described | pass, 95 of 95 named (0 author symbols), 95 of 95 described (21 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 721 of 721 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 512 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1414 of 1414 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1536 |
| code | 5644 |
| data | 542076 |
| padding | 152 |
| unused | 358912 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf:bootblock | 1 | 41 | 1 |
| logged disk load from Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf boot-block load | 1 | 34 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 334 | 23 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 33 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 77 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 621 | 52 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 89 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 137 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf bytes 2048-2560 (code never loaded by a reference run) | 1 | 19 | 0 |

## Cases handled

- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: custom-format (non-DOS) disk, 1057 non-empty blocks: matched against track-loaded segments
- 309 executed addresses below an address (an address) run the game's own code, not harness stubs (their opcode words are not the fake OS's): treated as game code (LOWCODE, 15 Nov 2026)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: the boot block reads 1536 bytes from disk offset 4096 to an address (found statically); recovered as a unit
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: the boot block reads 1024 bytes from disk offset 26112 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500): 309 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 33 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 73 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 60 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 70 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 134 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: bytes 2048-2560 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+displacement, 1 jump target
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: 3 logged loads cover 3072 bytes of the image
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.020, entropy 4.81)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 6-7 (bytes 3072-4096) outside the filesystem hold data, not code (opcode density 0.020, entropy 3.46)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 154-166 (bytes 78848-85504) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.09)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 176-188 (bytes 90112-96768) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.07)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 198-210 (bytes 101376-108032) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.90)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 220-232 (bytes 112640-119296) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.03)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 242-254 (bytes 123904-130560) outside the filesystem hold data, not code (opcode density 0.008, entropy 7.04)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 264-275 (bytes 135168-141312) outside the filesystem hold data, not code (opcode density 0.047, entropy 4.45)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 286-298 (bytes 146432-153088) outside the filesystem hold data, not code (opcode density 0.007, entropy 7.07)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 308-320 (bytes 157696-164352) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.04)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 330-342 (bytes 168960-175616) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.01)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 352-364 (bytes 180224-186880) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.77)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 374-386 (bytes 191488-198144) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.93)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 396-408 (bytes 202752-209408) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.01)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 418-430 (bytes 214016-220672) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.92)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 440-452 (bytes 225280-231936) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.98)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 462-474 (bytes 236544-243200) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.91)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 484-496 (bytes 247808-254464) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.01)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 506-518 (bytes 259072-265728) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.76)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 528-540 (bytes 270336-276992) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.70)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 550-562 (bytes 281600-288256) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.96)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 572-584 (bytes 292864-299520) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.79)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 594-606 (bytes 304128-310784) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.96)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 616-628 (bytes 315392-322048) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.51)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 638-643 (bytes 326656-329728) outside the filesystem hold data, not code (opcode density 0.011, entropy 4.49)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 646-650 (bytes 330752-333312) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.16)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 660-672 (bytes 337920-344576) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.04)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 704-716 (bytes 360448-367104) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.02)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 726-729 (bytes 371712-373760) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.02)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 735-738 (bytes 376320-378368) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.02)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 748-760 (bytes 382976-389632) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.08)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 770-782 (bytes 394240-400896) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.86)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 814-826 (bytes 416768-423424) outside the filesystem hold data, not code (opcode density 0.001, entropy 7.09)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 836-848 (bytes 428032-434688) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.10)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 858-870 (bytes 439296-445952) outside the filesystem hold data, not code (opcode density 0.024, entropy 5.94)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 880-892 (bytes 450560-457216) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.82)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 902-914 (bytes 461824-468480) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.86)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 924-936 (bytes 473088-479744) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.80)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 946-958 (bytes 484352-491008) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.93)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 968-980 (bytes 495616-502272) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.89)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 990-1002 (bytes 506880-513536) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.76)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1012-1024 (bytes 518144-524800) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.87)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1034-1046 (bytes 529408-536064) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.92)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1056-1068 (bytes 540672-547328) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.81)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1078-1090 (bytes 551936-558592) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.77)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1100-1112 (bytes 563200-569856) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.82)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1122-1134 (bytes 574464-581120) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.93)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1144-1156 (bytes 585728-592384) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.93)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1166-1178 (bytes 596992-603648) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.03)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1188-1200 (bytes 608256-614912) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.03)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1210-1222 (bytes 619520-626176) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.97)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1232-1244 (bytes 630784-637440) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.04)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1254-1266 (bytes 642048-648704) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.82)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1276-1288 (bytes 653312-659968) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.03)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1298-1310 (bytes 664576-671232) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.79)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1320-1332 (bytes 675840-682496) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.99)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1342-1354 (bytes 687104-693760) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.98)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1364-1376 (bytes 698368-705024) outside the filesystem hold data, not code (opcode density 0.011, entropy 7.10)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1386-1398 (bytes 709632-716288) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.87)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1408-1420 (bytes 720896-727552) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.88)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1430-1442 (bytes 732160-738816) outside the filesystem hold data, not code (opcode density 0.011, entropy 7.08)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1452-1464 (bytes 743424-750080) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.92)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1474-1486 (bytes 754688-761344) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.88)
- robocop (1987)(ocean)[cr qtx][t +1 freestyle]/Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf: blocks 1496-1508 (bytes 765952-772608) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.78)
- 4 packed track region(s), 140800 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `configure_dma_channels` (Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf boot-block load +an address to an address (1024 bytes)): Modifies hardware registers to control DMA and CIA port B. Kind: loader-based disk/track check. Pass path: The routine likely performs a hardware-level validation of the disk geometry or timing (sync/track) via the DMA configuration; a successful check allows the execution to proceed to the main game code, whereas a failure triggers a crash or a.
- `interpolate_colors` (runtime segment an address (play-rs-m1500)): Performs a nested loop to incrementally adjust color components in two tables to match a target, writing the results to a table and the hardware color registers. Kind: color interpolation routine with disk hardware check. Pass path: The routine modifies color registers based on interpolation logic; successful execution implies correct ADKCON register state or expected color values, likely validating a disk hardware signature or track sync pattern..
- `configure_hardware_and_sync` (runtime segment an address (play-rs-m1500)): Configures DMA, interrupts, and custom hardware registers, then enters a loop that processes data from a table based on bitwise operations and bit testing until a specific bit in a register is set. Kind: disk hardware sync/check. Pass path: The routine configures disk registers (DSKSYNC, DSKPTH, DSKLEN) and sets up ADKCON for disk access. If the check passes, execution continues normally after the loop; if not, it likely jumps to a sabotage path or triggers an error..
- `store_other_code_and_delay` (runtime segment an address (play-rs-m1500)): Stores a different fixed byte in place of the neighbouring routine's value, then runs the same countdown delay, touching the same CIA port register. Kind: disk hardware check. Pass path: CIAB_PRB writes followed by delay loop indicate a track/timing check where the hardware state is verified before proceeding.
- `copy_memory_block` (runtime segment an address (play-rs-m1500)): Modifies a global variable and copies a block of 1555 bytes from one memory location to another. Kind: disk hardware check. Pass path: The routine modifies CIAB_PRB to enable/disable a disk drive motor or select a specific track, and the subsequent calls to u5__sub_0000() suggest it's checking for correct hardware state or timing. If the check passes (i.e., expected hardwa.
- `frag_bset_bclr_bsr_subq_bra` (runtime segment an address (play-rs-m1500)): Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then subtracts 1 from a fixed memory address, then jumps to another point in the code. Kind: disk hardware check. Pass path: The routine writes to CIAB_PRB to manipulate disk drive signals and then waits for a specific bit in CIAA_PRA to change, indicating successful hardware interaction. If the check passes (i.e., the expected signal is detected), the routine co.
- `modify_global_bits` (runtime segment an address (play-rs-m1500)): Clears the two least significant bits and sets the first bit of a CIA port register, calls another routine, increments a global variable, and then enters a loop that continues as long as bit 5 of a register is set. Kind: disk hardware check. Pass path: The routine modifies CIAB_PRB to control disk hardware signals and then waits for a specific condition on CIAA_PRA (bit 5), likely checking for a particular disk drive or track state. A successful check would proceed past the loop waiting o.
- `store_code_and_pause` (runtime segment an address (play-rs-m1500)): Stores another fixed byte in a global, then runs a long countdown delay, touching the CIA port register. Kind: disk hardware check. Pass path: rts instruction is executed, followed by setting CIAB_PRB to an address (which likely enables disk motor or sets up hardware for data read).

## Functions


### Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf:bootblock

- `add_falling_counter_to_block`: Adds a counter that falls by one on each step to each byte of a 912-byte block at the start of the boot block buffer, then stores a constant in a global and exits.

### logged disk load from Robocop (1987)(Ocean)[cr QTX][t +1 Freestyle].adf boot-block load

- `initialize_dma_and_io`: Sets up DMA channels and I/O request structures for data transfer, configures hardware registers including CIAB port bits and custom DMA control, then performs a decompression operation using a floating-point value from a library call.
- `configure_dma_channels`: Modifies hardware registers to control DMA and CIA port B.
- `fill_io_request_then_call`: Initializes fields of an I/O request structure with specific command and buffer values, submits it using the DoIO library routine, and then calls another routine with a predefined address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics`: Sets up bitplane modification registers and clears multiple memory regions, including a section of audio sample data and several video buffer areas.
- `initialize_graphics_and_memory`: Sets a global variable to 4, then enters a loop that calls another routine to update bitplane modification registers and adjusts the global variable based on the returned value.
- `call_subroutine_sequence`: Calls another routine three times, returning the result of the final call, provided a global variable is zero.
- `update_display_position`: Calculates a value based on a register and a loop counter, then writes it to the display enable start and stop registers in a loop.
- `interpolate_colors`: Performs a nested loop to incrementally adjust color components in two tables to match a target, writing the results to a table and the hardware color registers.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies an address to a0, then copies 16382 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_movea_move_dbra_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies 7999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine, then returns.
- `frag_lea_movea_move_dbra_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies 7999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine, then returns.
- `frag_move_rts`: Short code fragment that copies 32767 to a fixed memory address (2 times in a row), then copies 5264 to a fixed memory address, then copies 5786 to a fixed memory address, then copies 0 to a fixed memory address, then copies 49184 to a fixed memory address, then copies 4095 to a fixed memory address, then copies 34640 to a fixed memory address, then copies 8192 to the status register, then returns.
- `frag_move_clr_rts`: Short code fragment that copies 16896 to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies 8000 to a fixed memory address (2 times in a row), then copies 56 to a fixed memory address, then copies 208 to a fixed memory address, then copies 15489 to a fixed memory address, then copies 1217 to a fixed memory address, then returns.
- `set_blitter_base_addresses`: Sets four blitter base address registers to specific values, increments a global variable, calls another routine, and sets the interrupt request register before returning via an interrupt return.
- `frag_movea_move_adda_rts`: Short code fragment that copies a fixed memory address to a0, then copies a0 to a fixed memory address, then adds 8000 to a0, then copies a0 to a fixed memory address, then adds 8000 to a0, then copies a0 to a fixed memory address, then adds 8000 to a0, then copies a0 to a fixed memory address, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 15 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `execute_complex_loop`: Calls several routines to clear hardware blitter mode registers and then enters a loop that conditionally calls other routines based on a counter and a global variable.
- `frag_bsr_eori_rts`: Short code fragment that calls another routine, then exclusive-ors 32768 into a fixed memory address, then returns.
- `frag_move_cmp_bge_clr_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then clears a fixed memory address, then copies the top of the stack to d0, then returns.
- `frag_cmpi_blt_clr_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the comparison was less, then clears a fixed memory address, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 65535 to a fixed memory address (2 times in a row), then copies 2544 to a fixed memory address, then copies an address to d6, then returns.
- `set_blt_pointers`: Writes three sets of source, destination, and size values to the hardware blitter registers, with each set using an address offset by a multiple of 8000.
- `set_fixed_blt_parameters`: Writes a fixed source address, a destination address from a register, and a fixed size to the hardware blitter registers in four successive iterations with increasing destination offsets.
- `manage_interrupt_mask`: Reads the interrupt request register, masks specific bits, and if a condition is met, updates the interrupt enable and DMA control registers before returning via an interrupt return.
- `enable_dma_and_interrupts`: If a global variable is non-zero, it updates the interrupt request and enable registers and sets the DMA control register using the value from the global variable, then clears the global variable.
- `configure_audio_channels`: Enables DMA and sets the channel, length, period, and volume registers for two audio channels using data from a table at an offset determined by a register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_global_variables`: Clears a 32-bit register and stores its zero value to two distinct global memory locations, then returns immediately.
- `frag_move_dbra_rts`: Short code fragment that copies 32 to d1, then copies 28672 to d0, then loops back while counting down d0, then loops back while counting down d1, then returns.
- `clear_memory_range`: Clears a block of memory starting at a specific address up to a second address, then jumps to another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_hardware_and_sync`: Configures DMA, interrupts, and custom hardware registers, then enters a loop that processes data from a table based on bitwise operations and bit testing until a specific bit in a register is set.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_multiple_buffers`: Clears two distinct memory blocks of sizes 14335 and 16383 bytes respectively, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_sequential_instructions`: This routine executes a sequence of single instructions by calling other subroutines.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (tst.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `setup_blitter_transfer`: Configures several hardware registers for a blitter operation, including source and destination addresses and dimensions, then enters a loop to process data.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `setup_blitter_parameters_3`: Configures blitter parameters based on object coordinates and dimensions, setting up hardware registers including modulo values and control registers.
- `setup_blitter_parameters_2`: Calculates blitter parameters based on input values, sets up multiple hardware registers including modulo values and control registers, then writes a 32-bit value to a global variable.
- `setup_blitter_parameters`: Calculates blitter parameters based on input values, sets up multiple hardware registers including modulo values and control registers, then performs several blitter operations with varying parameters.
- `configure_blitter`: Sets up multiple blitter registers including modulo values, control registers, and pointer addresses based on input parameters and performs a series of blitter operations with specific size settings.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_movem_rts`: Short code fragment that copies an address to the memory at a4, then restores saved registers from the stack, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `return_register_d0`: Returns the current value held in register d0.
- `enable_interrupts_and_reset_flags`: Sets two flag globals to one, clears two counters, then writes a value with the top bits set to the interrupt-enable register.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `write_hardware_registers_from_pointer`: Calculates an address using a register and writes several values from a pointer-indexed source to hardware registers.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `write_hardware_registers`: Calculates an address based on a register and writes several values from a pointer-indexed source to hardware registers.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `handle_keyboard_input`: Reads keyboard data from a hardware register, processes the input byte, updates a global variable based on the input, and manages interrupt flags during the operation.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then returns.
- `extract_low_nibble`: Returns the low four bits of a 16-bit register value.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `build_four_segment_pointer_pairs`: Reads a base longword, writes its high and low words into four eight-byte records, increases the base by 8000 for each record, and returns.
- `disable_interrupts_and_save_vectors`: Disables interrupts by clearing specific hardware registers, saves three existing interrupt vectors, installs new interrupt handlers including one for keyboard input, and then calls two setup routines before returning.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `configure_interrupt_dma`: When a pending mask is nonzero, it merges the mask into a shadow word and writes the mask in both set form and clear form to the DMA and interrupt registers, then clears the pending mask.
- `handle_blitter_interrupt`: Reads the IntReqReq register at a fixed address and checks for bit 7 (the blitter done interrupt).
- `update_dma_interrupt_flags`: Writes the input value from d0 to the INTREQ register, shifts it right by 7, and tests the result against two global bitmask variables.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_bsr_movea_jmp`: Short code fragment that calls another routine, then copies a fixed memory address to a0, then copies a0 to a1, then jumps to another point in the code.
- `configure_blit_from_pointer`: Writes fixed blitter masks, control and modulo values to hardware registers, sets up source and destination pointers from global variables, and configures a fixed size register value.
- `process_data_blocks`: Processes 16-bit data values by performing bit manipulation operations on source data and writing results to destination locations, then copies additional data chunks with specific memory offsets.
- `copy_and_adjust_bytes`: Copies bytes from one memory location to another while subtracting 128 from each byte value, processing 3049 bytes in total with a loop that decrements a counter.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies 7 to d2, then calls another routine, then copies d1 to a fixed memory address, then returns.
- `check_and_set_flags`: Tests bits in a global variable and modifies a local counter based on the results, then returns.
- `frag_btst_bne_bset_rts`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was not zero, then sets bit 7 of a fixed memory address, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then returns.
- `copy_word_blocks`: Copies word values from one memory location to another in nested loops, copying 6 words twice and incrementing pointers during the process.
- `initialize_memory_location`: Sets up a memory location with specific byte values and performs conditional branching based on comparison results between bytes.
- `negate_and_compare`: Negates a byte value in the data register and compares it with another byte value, branching based on the result of that comparison.
- `store_other_code_and_delay_2`: Copies a longword from a pointer in a0 to a global variable, loads two words from the pointer into d7 and d6, calls three different routines, and then calls a routine to copy a block of memory and another routine to store a fixed byte and pause.
- `update_hardware_registers`: Writes specific values to the interrupt and DMA control registers and sets the processor status register to disable interrupts.
- `store_other_code_and_delay`: Stores a different fixed byte in place of the neighbouring routine's value, then runs the same countdown delay, touching the same CIA port register.
- `copy_data_loop`: Decrements a value in d0 and executes a loop that calls a routine to copy a block of memory and another routine multiple times.
- `copy_memory_block`: Modifies a global variable and copies a block of 1555 bytes from one memory location to another.
- `clear_byte_array`: Clears 32 consecutive bytes in memory at an offset relative to a1 and returns.
- `frag_bset_bclr_bsr_subq_bra`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `modify_global_bits`: Clears the two least significant bits and sets the first bit of a CIA port register, calls another routine, increments a global variable, and then enters a loop that continues as long as bit 5 of a register is set.
- `check_global_and_branch`: Compares a value in d7 with a global variable and branches based on the result, potentially calling other routines or clearing a global variable.
- `frag_move_dbra_rts_2`: Short code fragment that copies d7 to the stack, then copies 7168 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `store_code_and_pause`: Stores another fixed byte in a global, then runs a long countdown delay, touching the CIA port register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_fire_button_then_close`: Loops reading the fire-button bit of the CIA A port and the potentiometer register until a state cell reaches three, then closes a library and copies 64 bytes of a routine into a fixed low-memory buffer.
- `conditionally_write_two_words`: When a flag cell is non-zero, writes a fixed 16-bit word into two cells, and then part of the routine is unreadable in the decompiler output.
- `wait_while_status_nonnegative`: Calls one unnamed routine repeatedly while a status cell is non-negative, then returns.
- `scan_string_then_call_library`: Calls the library routine at offset 240, then measures the length of a zero-terminated string that starts at a fixed offset from a base register, and finally calls the library routine at offset 60.
- `derive_state_from_counter`: Takes the top two bits of a 16-bit counter as a state value, scales that state by sixteen, and writes the result into four fixed memory cells.
- `copy_four_bytes_from_table`: Copies four consecutive bytes from a table entry, selected by a data register and scaled by four, into the buffer that the address register points to.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_and_jump_to_decompressor`: Saves registers to the stack, calculates a pointer to a table, stores that pointer and a constant into a structure, calls another routine, and then jumps to a long address.
- `nop_padding`: This routine is empty and contains no executable instructions.
- `decompress_bit_stream_backwards`: Decodes a bit-packed stream read from the end of a buffer, using lookup tables to drive back-reference copies that write output backwards.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_move_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 19065 to a fixed memory address (2 times in a row), then jumps to another point in the code.
