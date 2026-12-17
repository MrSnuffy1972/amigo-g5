# Game 1922 (indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01922). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2709296 top-level bytes in 88 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 18 of 18 units identical (bytes and relocations), 22 raw-word lines |
| Functions named and described | pass, 43 of 43 named (0 author symbols), 43 of 43 described (11 by rule, 1 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 147 of 147 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 51641 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 567 of 567 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1575363 |
| code | 2168 |
| data | 711757 |
| padding | 17576 |
| unused | 402432 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf:bootblock | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 414 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| 23.LFL (raw code file, load address unknown) | 1 | 0 | 0 |
| 24.LFL (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: custom-format (non-DOS) disk, 1028 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 118 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 2 of 3)/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 2 of 3).adf:Rooms/23.LFL: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 2 of 3)/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 2 of 3).adf:Rooms/24.LFL: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 286-330 (bytes 146432-169472) outside the filesystem hold data, not code (opcode density 0.026, entropy 6.23)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 341-348 (bytes 174592-178688) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.92)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 352-358 (bytes 180224-183808) outside the filesystem hold data, not code (opcode density 0.009, entropy 7.02)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 363-363 (bytes 185856-186368) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.61)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 374-374 (bytes 191488-192000) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.60)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 385-385 (bytes 197120-197632) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.58)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 396-402 (bytes 202752-206336) outside the filesystem hold data, not code (opcode density 0.011, entropy 7.02)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 407-412 (bytes 208384-211456) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.73)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 418-424 (bytes 214016-217600) outside the filesystem hold data, not code (opcode density 0.011, entropy 7.13)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 429-435 (bytes 219648-223232) outside the filesystem hold data, not code (opcode density 0.011, entropy 7.14)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 440-445 (bytes 225280-228352) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.92)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 451-455 (bytes 230912-233472) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.82)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 462-467 (bytes 236544-239616) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.02)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 473-478 (bytes 242176-245248) outside the filesystem hold data, not code (opcode density 0.015, entropy 7.11)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 484-491 (bytes 247808-251904) outside the filesystem hold data, not code (opcode density 0.008, entropy 7.20)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 495-502 (bytes 253440-257536) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.07)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 517-525 (bytes 264704-269312) outside the filesystem hold data, not code (opcode density 0.009, entropy 7.17)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 561-564 (bytes 287232-289280) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.32)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 572-574 (bytes 292864-294400) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.12)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 583-586 (bytes 298496-300544) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.40)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 594-596 (bytes 304128-305664) outside the filesystem hold data, not code (opcode density 0.012, entropy 5.80)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 605-606 (bytes 309760-310784) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.80)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 616-616 (bytes 315392-315904) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.61)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 671-675 (bytes 343552-346112) outside the filesystem hold data, not code (opcode density 0.015, entropy 7.12)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 682-683 (bytes 349184-350208) outside the filesystem hold data, not code (opcode density 0.014, entropy 5.50)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 693-698 (bytes 354816-357888) outside the filesystem hold data, not code (opcode density 0.012, entropy 7.12)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 726-734 (bytes 371712-376320) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.14)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 737-743 (bytes 377344-380928) outside the filesystem hold data, not code (opcode density 0.013, entropy 7.09)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 759-760 (bytes 388608-389632) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.70)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 770-775 (bytes 394240-397312) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.11)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 847-852 (bytes 433664-436736) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.58)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 858-862 (bytes 439296-441856) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.16)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 869-871 (bytes 444928-446464) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.94)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 990-993 (bytes 506880-508928) outside the filesystem hold data, not code (opcode density 0.018, entropy 6.74)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1056-1061 (bytes 540672-543744) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.09)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1067-1070 (bytes 546304-548352) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.99)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1078-1082 (bytes 551936-554496) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.68)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1089-1093 (bytes 557568-560128) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.89)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1100-1102 (bytes 563200-564736) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.14)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1111-1118 (bytes 568832-572928) outside the filesystem hold data, not code (opcode density 0.013, entropy 7.12)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1122-1128 (bytes 574464-578048) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.07)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1144-1151 (bytes 585728-589824) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.96)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1155-1161 (bytes 591360-594944) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.85)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1166-1173 (bytes 596992-601088) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.91)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1188-1192 (bytes 608256-610816) outside the filesystem hold data, not code (opcode density 0.014, entropy 7.07)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1199-1201 (bytes 613888-615424) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.99)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1221-1223 (bytes 625152-626688) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.91)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1298-1301 (bytes 664576-666624) outside the filesystem hold data, not code (opcode density 0.008, entropy 7.13)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1309-1312 (bytes 670208-672256) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.63)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1320-1322 (bytes 675840-677376) outside the filesystem hold data, not code (opcode density 0.016, entropy 5.95)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1342-1344 (bytes 687104-688640) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.61)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1353-1357 (bytes 692736-695296) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.09)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1364-1367 (bytes 698368-700416) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.62)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1375-1380 (bytes 704000-707072) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.78)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1386-1391 (bytes 709632-712704) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.44)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1397-1401 (bytes 715264-717824) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.74)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1408-1410 (bytes 720896-722432) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.93)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1430-1432 (bytes 732160-733696) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.97)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1441-1443 (bytes 737792-739328) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.17)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1452-1453 (bytes 743424-744448) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.78)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1529-1531 (bytes 782848-784384) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.40)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1540-1542 (bytes 788480-790016) outside the filesystem hold data, not code (opcode density 0.013, entropy 5.86)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1551-1552 (bytes 794112-795136) outside the filesystem hold data, not code (opcode density 0.010, entropy 5.77)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1562-1564 (bytes 799744-801280) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.03)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1584-1592 (bytes 811008-815616) outside the filesystem hold data, not code (opcode density 0.007, entropy 7.09)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1595-1602 (bytes 816640-820736) outside the filesystem hold data, not code (opcode density 0.009, entropy 7.11)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1606-1608 (bytes 822272-823808) outside the filesystem hold data, not code (opcode density 0.007, entropy 7.10)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1617-1617 (bytes 827904-828416) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.39)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1628-1629 (bytes 833536-834560) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.33)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1650-1653 (bytes 844800-846848) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.95)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1661-1663 (bytes 850432-851968) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.14)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1672-1672 (bytes 856064-856576) outside the filesystem hold data, not code (opcode density 0.020, entropy 6.55)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1683-1684 (bytes 861696-862720) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.58)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1694-1696 (bytes 867328-868864) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.16)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1705-1708 (bytes 872960-875008) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.70)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1716-1718 (bytes 878592-880128) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.16)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1727-1730 (bytes 884224-886272) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.70)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 1 of 3)[cr flt][t +1 flt]/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf: blocks 1738-1759 (bytes 889856-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.28)
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 2 of 3)/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 2 of 3).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- indiana jones and the last crusade (1989)(lucasfilm games)(disk 3 of 3)/Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 3 of 3).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- 2 never-loaded region(s), 51641 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 53 packed track region(s), 314880 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Indiana Jones and the Last Crusade (1989)(LucasFilm Games)(Disk 1 of 3)[cr FLT][t +1 FLT].adf:bootblock

- `call_single_routine_from_boot`: Boot block entry of seven instructions that makes one call to another routine and is reached from the Kickstart strap.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_interleaved_words_to_planes`: Deinterleaves four consecutive words per step from a source buffer into four destination planes spaced 8000 bytes apart, advancing 40 bytes per destination row and 160 bytes per source row.
- `frag_lea_move_andi_lsl_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 8999 to d7, then copies the memory at a0 to d0, then masks d0 with 255, then shifts d0 left by 7, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_tst_beq_move_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then copies 8 to a fixed memory address, then returns.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies an address to a0, then copies 6719 to d7, then clears the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d7, then returns.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `copy_and_clear_blocks`: Copies 829 longwords from a source table at address an address into a destination buffer pointed to by a global pointer, then clears 1169 longwords in the destination.
- `frag_lea_moveq_movem_clr_bsr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then loads 9 into d7, then saves registers on the stack, then clears d7, then calls another routine, then restores saved registers from the stack, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `frag_clr_move_bne_rts`: Short code fragment that clears d0, then copies the memory at a1 (advancing a1) to d0, then branches if the last result was not zero, then returns.
- `frag_lea_cmpi_bne_move_bcs_subi_bra`: Short code fragment that loads the address of a fixed memory address into a6, then compares d0 with 63, then branches if the last result was not zero, then copies 91 to d0, then compares d0 with 65, then branches if the carry flag is set, then subtracts 65 from d0, then jumps to another point in the code.
- `frag_lea_cmpi_bcs_subi_bra`: Short code fragment that loads the address of a fixed memory address into a6, then compares d0 with 48, then branches if the carry flag is set, then subtracts 48 from d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares d0 with 32, then branches if the last result was not zero, then copies 28 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares d0 with 46, then branches if the last result was not zero, then copies 10 to d0, then jumps to another point in the code.
- `render_font_glyph_planes`: Reads a glyph index from a rotating global counter via a lookup table, then for each of seven rows OR-combines bytes from four source planes spaced 8400 bytes apart and writes the result into destination planes spaced 5376 bytes apart using AND-mask/OR-merge operations.
- `frag_lea_move_adda_clr_bne_rts`: Short code fragment that loads the address of a fixed memory address into a4, then copies a fixed memory address to d0, then adds d0 to a0, then clears d0, then copies the memory at a1 (advancing a1) to d0, then branches if the last result was not zero, then returns.
- `frag_lea_cmpi_bcs_subi_bra_2`: Short code fragment that loads the address of a fixed memory address into a6, then compares d0 with 65, then branches if the carry flag is set, then subtracts 65 from d0, then jumps to another point in the code.
- `frag_lea_cmpi_bcs_subi_bra_3`: Short code fragment that loads the address of a fixed memory address into a6, then compares d0 with 48, then branches if the carry flag is set, then subtracts 48 from d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_3`: Short code fragment that compares d0 with 32, then branches if the last result was not zero, then copies 28 to d0, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_4`: Short code fragment that compares d0 with 46, then branches if the last result was not zero, then copies 10 to d0, then jumps to another point in the code.
- `merge_bitplanes_with_mask`: Loops 6 times reading bytes from five source planes spaced at offsets of negative 8400, 0, 8400, 16800, and 25200 from a base pointer, ORs them together to form a mask, then applies that mask via AND-then-OR to merge the plane data into five destination locations spaced 8000 bytes apart.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_audio_registers`: Initializes multiple audio register fields in a global structure with zero or default values, clears several word and long values, sets volume registers, and configures DMA control.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_audio_registers_2`: Initializes multiple audio register fields in a global structure with zero or default values, clears several word and long values, sets volume registers to zero, and configures audio hardware control.
- `clear_audio_registers`: Initializes multiple audio register fields in a global structure with zero or default values, clears several word and long values, sets volume registers to zero, and enables DMA channels by setting bit 15 of the DMA control register.
- `load_audio_parameters`: Copies data from a source buffer to specific offsets within a global audio structure, including long values and word values, then sets a flag to one.
- `process_audio_dma`: Processes audio DMA operations by checking conditions on audio parameters, writing audio data to custom registers, enabling DMA channels, and performing delay loops before updating audio settings.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `process_audio_data_2`: Processes audio data by reading commands from a buffer, updating pointers, handling different command types, and managing sequence state transitions.
- `save_registers_and_call`: Saves multiple registers on the stack, then calls another routine twice in sequence, and finally restores the saved registers from the stack.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_flags`: Modifies specific bits in a global variable using bitwise AND operations with immediate values, then stores the results at two different offsets within the same global structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_byte_with_bounds_checks`: Stores a byte value into multiple offsets of a structure pointed to by a5, including offsets -3, -2, -1, 8198, and 8322, applying different bit masks at each offset.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_flags`: Modifies specific bits in a global variable using bitwise AND operations with immediate values, then stores the results at two different offsets within the same global structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_audio_data`: Processes audio data by updating counters and memory locations, performs calculations involving short values and bit operations, and calls a trap function when certain conditions are met.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_status`: Sets audio status bytes at memory locations offset 2082 and 2006 relative to a5 register, clears specific bits in d0 and stores the result at the beginning of the stack frame.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_audio_data`: Processes audio data by updating counters and memory locations, performs calculations involving short values and bit operations, and calls a trap function when certain conditions are met.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_status`: Sets audio status bytes at memory locations offset 2082 and 2006 relative to a5 register, clears specific bits in d0 and stores the result at the beginning of the stack frame.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_audio_data`: Processes audio data by updating counters and memory locations, performs calculations involving short values and bit operations, and calls a trap function when certain conditions are met.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_status`: Sets audio status bytes at memory locations offset 2082 and 2006 relative to a5 register, clears specific bits in d0 and stores the result at the beginning of the stack frame.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_audio_data`: Processes audio data by updating counters and memory locations, performs calculations involving short values and bit operations, and calls a trap function when certain conditions are met.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_audio_status`: Sets audio status bytes at memory locations offset 2082 and 2006 relative to a5 register, clears specific bits in d0 and stores the result at the beginning of the stack frame.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_sprite_entries_from_table`: Loops over a count in d7, advancing the structure pointer in a6 by 54 bytes per iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_lea_dbra_rts`: Short code fragment that merges 124 into the memory at a4, then merges 8 into d1, then loads the address of the memory at an offset from a6 into a6, then loops back while counting down d7, then returns.
