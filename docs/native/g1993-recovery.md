# Game 1993 (midwinter (1990)(microprose)(fr)[cr pdx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01993). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (911568 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 30 of 30 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 604 of 604 named (0 author symbols), 604 of 604 described (140 by rule, 385 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 309 of 309 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 109568 bytes, 483 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12123 of 12222 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2352 |
| code | 52402 |
| data | 598385 |
| padding | 381 |
| unused | 258048 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf:bootblock | 1 | 201 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 410 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 71 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1124 | 86 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 11264-16384 (code never loaded by a reference run) | 1 | 1125 | 7 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 247808-252928 (code never loaded by a reference run) | 1 | 0 | 0 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 259072-264192 (code never loaded by a reference run) | 1 | 0 | 0 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 270336-275456 (code never loaded by a reference run) | 1 | 0 | 0 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 461824-466944 (code never loaded by a reference run) | 1 | 110 | 5 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 473088-478208 (code never loaded by a reference run) | 1 | 133 | 8 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 484352-489472 (code never loaded by a reference run) | 1 | 105 | 9 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 495616-500736 (code never loaded by a reference run) | 1 | 255 | 7 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 506880-510464 (code never loaded by a reference run) | 1 | 169 | 4 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 529408-534528 (code never loaded by a reference run) | 1 | 973 | 26 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 540672-545792 (code never loaded by a reference run) | 1 | 775 | 36 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 551936-555520 (code never loaded by a reference run) | 1 | 495 | 29 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 563200-568320 (code never loaded by a reference run) | 1 | 458 | 34 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 574464-577024 (code never loaded by a reference run) | 1 | 245 | 11 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 578560-579584 (code never loaded by a reference run) | 1 | 65 | 7 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 586240-586752 (code never loaded by a reference run) | 1 | 84 | 6 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 589824-590336 (code never loaded by a reference run) | 1 | 16 | 1 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 597504-602112 (code never loaded by a reference run) | 1 | 295 | 23 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 608256-613376 (code never loaded by a reference run) | 1 | 492 | 37 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 619520-624640 (code never loaded by a reference run) | 1 | 911 | 50 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 642048-647168 (code never loaded by a reference run) | 1 | 788 | 53 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 657408-658432 (code never loaded by a reference run) | 1 | 172 | 6 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 687104-692224 (code never loaded by a reference run) | 1 | 878 | 42 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 709632-714752 (code never loaded by a reference run) | 1 | 1385 | 74 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 720896-726016 (code never loaded by a reference run) | 1 | 487 | 8 |
| Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 765952-771072 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: custom-format (non-DOS) disk, 1254 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 207 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 47 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 55 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 11264-16384 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 247808-252928 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 259072-264192 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 270336-275456 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 461824-466944 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 473088-478208 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 484352-489472 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 495616-500736 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 506880-510464 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 529408-534528 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 540672-545792 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 551936-555520 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 563200-568320 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 574464-577024 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 578560-579584 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 586240-586752 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 589824-590336 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 597504-602112 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 608256-613376 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 619520-624640 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 642048-647168 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 657408-658432 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 687104-692224 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 709632-714752 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 720896-726016 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: bytes 765952-771072 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: 26 logged loads cover 109568 bytes of the image
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: 15 track-loaded blocks found in recovered runtime segments and classified through them
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 11-20 (bytes 5632-10752) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.88)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 33-42 (bytes 16896-22016) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.93)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 44-53 (bytes 22528-27648) outside the filesystem hold data, not code (opcode density 0.019, entropy 4.21)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 55-64 (bytes 28160-33280) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.92)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 66-75 (bytes 33792-38912) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.50)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 77-86 (bytes 39424-44544) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.80)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 88-97 (bytes 45056-50176) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.69)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 99-108 (bytes 50688-55808) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.83)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 110-119 (bytes 56320-61440) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.79)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 121-130 (bytes 61952-67072) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.59)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 132-135 (bytes 67584-69632) outside the filesystem hold data, not code (opcode density 0.011, entropy 5.69)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 137-141 (bytes 70144-72704) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.17)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 143-152 (bytes 73216-78336) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.35)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 154-163 (bytes 78848-83968) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.68)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 165-174 (bytes 84480-89600) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.98)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 176-185 (bytes 90112-95232) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.89)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 187-196 (bytes 95744-100864) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.88)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 198-207 (bytes 101376-106496) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.88)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 209-218 (bytes 107008-112128) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.39)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 220-229 (bytes 112640-117760) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.33)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 231-240 (bytes 118272-123392) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.47)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 242-251 (bytes 123904-129024) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.97)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 253-262 (bytes 129536-134656) outside the filesystem hold data, not code (opcode density 0.011, entropy 5.86)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 264-273 (bytes 135168-140288) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.64)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 275-284 (bytes 140800-145920) outside the filesystem hold data, not code (opcode density 0.014, entropy 6.32)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 286-295 (bytes 146432-151552) outside the filesystem hold data, not code (opcode density 0.033, entropy 6.68)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 297-306 (bytes 152064-157184) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.69)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 319-328 (bytes 163328-168448) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.04)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 341-350 (bytes 174592-179712) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.68)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 352-361 (bytes 180224-185344) outside the filesystem hold data, not code (opcode density 0.037, entropy 7.07)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 363-372 (bytes 185856-190976) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.29)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 374-383 (bytes 191488-196608) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.85)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 385-394 (bytes 197120-202240) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.51)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 396-405 (bytes 202752-207872) outside the filesystem hold data, not code (opcode density 0.018, entropy 6.80)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 407-416 (bytes 208384-213504) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.52)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 418-427 (bytes 214016-219136) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.79)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 429-438 (bytes 219648-224768) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.40)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 440-449 (bytes 225280-230400) outside the filesystem hold data, not code (opcode density 0.025, entropy 6.93)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 451-460 (bytes 230912-236032) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.25)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 462-471 (bytes 236544-241664) outside the filesystem hold data, not code (opcode density 0.045, entropy 6.72)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 473-482 (bytes 242176-247296) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.16)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 495-504 (bytes 253440-258560) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.21)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 517-526 (bytes 264704-269824) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.25)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 539-548 (bytes 275968-281088) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.97)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 550-559 (bytes 281600-286720) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.98)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 561-570 (bytes 287232-292352) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.73)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 572-581 (bytes 292864-297984) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.22)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 583-592 (bytes 298496-303616) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.89)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 594-603 (bytes 304128-309248) outside the filesystem hold data, not code (opcode density 0.014, entropy 6.47)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 605-614 (bytes 309760-314880) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.70)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 616-625 (bytes 315392-320512) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.42)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 627-636 (bytes 321024-326144) outside the filesystem hold data, not code (opcode density 0.015, entropy 6.86)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 638-647 (bytes 326656-331776) outside the filesystem hold data, not code (opcode density 0.019, entropy 6.68)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 649-658 (bytes 332288-337408) outside the filesystem hold data, not code (opcode density 0.016, entropy 6.76)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 660-669 (bytes 337920-343040) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.49)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 671-680 (bytes 343552-348672) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.76)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 682-691 (bytes 349184-354304) outside the filesystem hold data, not code (opcode density 0.014, entropy 6.56)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 693-702 (bytes 354816-359936) outside the filesystem hold data, not code (opcode density 0.015, entropy 6.92)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 704-713 (bytes 360448-365568) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.28)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 715-724 (bytes 366080-371200) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.15)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 726-735 (bytes 371712-376832) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.85)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 737-746 (bytes 377344-382464) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.91)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 748-757 (bytes 382976-388096) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.16)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 759-768 (bytes 388608-393728) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.66)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 770-779 (bytes 394240-399360) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.15)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 781-790 (bytes 399872-404992) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.53)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 792-801 (bytes 405504-410624) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.79)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 803-812 (bytes 411136-416256) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.50)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 814-823 (bytes 416768-421888) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.61)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 825-834 (bytes 422400-427520) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.49)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 836-845 (bytes 428032-433152) outside the filesystem hold data, not code (opcode density 0.010, entropy 5.80)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 847-856 (bytes 433664-438784) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.91)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 858-867 (bytes 439296-444416) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.67)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 869-878 (bytes 444928-450048) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.78)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 880-889 (bytes 450560-455680) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.33)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 891-900 (bytes 456192-461312) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.56)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 913-922 (bytes 467456-472576) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.97)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 935-944 (bytes 478720-483840) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.53)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 957-966 (bytes 489984-495104) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.19)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 979-988 (bytes 501248-506368) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.30)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1001-1010 (bytes 512512-517632) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.55)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1012-1021 (bytes 518144-523264) outside the filesystem hold data, not code (opcode density 0.055, entropy 6.46)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1023-1032 (bytes 523776-528896) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.51)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1045-1054 (bytes 535040-540160) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.31)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1067-1076 (bytes 546304-551424) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.88)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1087-1087 (bytes 556544-557056) outside the filesystem hold data, not code (opcode density 0.023, entropy 0.94)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1089-1098 (bytes 557568-562688) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.44)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1111-1120 (bytes 568832-573952) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.37)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1232-1241 (bytes 630784-635904) outside the filesystem hold data, not code (opcode density 0.030, entropy 6.43)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1276-1279 (bytes 653312-655360) outside the filesystem hold data, not code (opcode density 0.044, entropy 4.80)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1298-1304 (bytes 664576-668160) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.17)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1306-1307 (bytes 668672-669696) outside the filesystem hold data, not code (opcode density 0.018, entropy 4.85)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1320-1329 (bytes 675840-680960) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.99)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1364-1366 (bytes 698368-699904) outside the filesystem hold data, not code (opcode density 0.055, entropy 4.46)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1368-1373 (bytes 700416-703488) outside the filesystem hold data, not code (opcode density 0.052, entropy 4.87)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1430-1439 (bytes 732160-737280) outside the filesystem hold data, not code (opcode density 0.013, entropy 5.81)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1452-1459 (bytes 743424-747520) outside the filesystem hold data, not code (opcode density 0.033, entropy 4.27)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1461-1461 (bytes 748032-748544) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.68)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1474-1483 (bytes 754688-759808) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.31)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1518-1527 (bytes 777216-782336) hold ASCII text
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1540-1549 (bytes 788480-793600) hold ASCII text
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1562-1571 (bytes 799744-804864) hold ASCII text
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1584-1593 (bytes 811008-816128) outside the filesystem hold data, not code (opcode density 0.035, entropy 6.19)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1650-1659 (bytes 844800-849920) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.86)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1672-1673 (bytes 856064-857088) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.81)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1675-1675 (bytes 857600-858112) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.11)
- midwinter (1990)(microprose)(fr)[cr pdx]/Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf: blocks 1697-1697 (bytes 868864-869376) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.15)
- 4 never-loaded region(s), 20480 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 20480 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf:bootblock

- `boot_entry_forbid_interrupts`: Pseudo-code is unavailable because the decompiler timed out, so this describes only the listed facts.
- `capture_pending_interrupt_bits`: When the interrupt master-enable bit is set, it stores the bits common to the interrupt enable and request registers, masked to their low fourteen bits, into a variable.
- `set_cia_port_bit_mask`: Builds a one-bit mask from a structure field and sets an extra bit when a second field is non-zero, storing the mask back into the structure.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `wait_status_bit_then_clear`: Calls an unnamed routine repeatedly while a status bit on a port stays set, then clears a word field of a structure.
- `step_pulses_toward_target`: Compares an input value with a stored position and, when they differ, updates the stored value and selects a direction bit.
- `pulse_control_port_count`: For each count in its input, writes a pair of control-port values one bit apart so that each pair produces a single pulse, then waits a fixed delay loop before the next pair.
- `poll_with_retry_count`: Stores two input words in a structure, then loops over a retry counter starting at two while calling unnamed routines to test a condition.
- `start_disk_read_wait_sync`: Sets up a disk transfer by writing fixed values to a structure and to the disk sync word and length registers, then polls a status bit until it sets or a 16-bit counter wraps.
- `decode_mfm_sector_blocks`: Scans a track buffer for disk sync words and decodes the odd and even bit pairs of the following longwords.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_vertical_blank_sequence`: Waits for the vertical blank to start, then clears a global flag and increments two 16-bit counters before calling a handler.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `init_captains_from_table`: Returns immediately unless a global longword matches a fixed address, then returns when a byte at offset 59 is nonzero, and otherwise when a byte at offset 60 is nonzero and a global word is at least four, it indexes a table by a tripled value and stores three bytes into three global words before setting several constants.
- `update_global_pointer_via_table`: Reads a global word, transforms it with a rotate and bit change, and loads a value from a table into a structure, setting a flag word to all ones or clearing it depending on the sign, then clears the flag word when it was zero.
- `update_pointer_with_calculated_value`: If a value at offset 0 of a global pointer is not 2, it combines a shifted value from one global with a scaled value from another global, stores the sum at the pointer, writes a carry-adjusted result two bytes later, and clears the global at offset 0.
- `clamp_two_values`: Returns early unless two global words equal one and eight, then shifts and subtracts from two global words, clamps each result to a range, increments a counter for each clamp, and stores all ones into a global word only when no clamp occurred.
- `frag_move_rts`: Short code fragment that copies 65535 to a fixed memory address, then returns.
- `accumulate_modified_pointer_values`: Sets bits in a structure based on the state of bytes indexed by two global pointers, then, when a flag word is nonzero, clears one of those bytes and adds the signed or unsigned version of a global pointer to two counters.
- `accumulate_joystick_input_to_counters`: When a flag word is nonzero, it reads a joystick register, derives a gray-code difference, and based on the state of specific bits adds a signed or unsigned version of two global pointers to two counters.
- `update_input_counters`: Checks a global word, then sets bits in a global word based on CIA and POT status, and adds processed values from a joystick register to two global longwords.
- `dispatch_via_table`: Reads a byte from a pointer in a0 and masks it, then clears a global word and sets others based on the masked bits before performing an indirect jump through a table indexed by the masked value.
- `frag_add_rts`: Short code fragment that adds d1 to a fixed memory address, then adds d0 to a fixed memory address, then returns.
- `clamp_global_variable_range`: Adds the value in d0 to a 32-bit global variable at offset 1FF3E, clamps it to a minimum of zero and a maximum of 326, then stores the result back.
- `clamp_global_variable_bounds`: Adds the value in d0 to a 32-bit global variable at offset 1FF3E, clamps it to a minimum of three and a maximum of 325, then stores the result back.
- `load_table_pair_values`: Clears two 32-bit global variables at offsets 1FED8 and 1FEDC, then, when two flag bytes at offsets 2A9B8 and 2A9BA are both zero, reads a pair of 32-bit values from a table indexed by a shifted global variable and stores them into those two variables.
- `enable_interrupts_set_vectors`: Points a register at the custom chip, clears both interrupt mask words at offsets 154 and 156 to enable all interrupts, stores seven routine addresses into the interrupt vector table, sets the DMA enable word at offset 154, and restores the saved registers before returning.
- `frag_movem_lea_move_btst_beq_and_andi`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies the memory at an offset from a6 to d0, then tests bit 14 of d0, then branches if the last result was zero, then masks d0 with the memory at an offset from a6, then masks d0 with 16383, then copies d0 to the memory at an offset from a6, then restores saved registers from the stack.
- `frag_move_rte`: Short code fragment that copies 3840 to a fixed memory address, then returns from the exception.
- `handle_cia_port_toggle`: Checks whether a specific interrupt bit and a status bit are both set, and if so saves a CIA port byte, runs a 100-iteration delay loop, clears that status bit, and toggles a bit in a global byte before setting or clearing a table entry based on the toggled value.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `stub_infinite_loop`: Spins forever in an empty loop, so the routine never returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `search_table_for_bounds`: Iterates through a table to find an entry where specific offsets match two global values, storing the loop count in a location at offset 100 of a6.
- `check_table_overlap`: Loops through a table to find an entry where two 16-bit values fall within a range defined by two global values, storing the index in a location at offset 100 of a6.
- `check_and_call_handler`: Checks if a global word is zero, then checks if it equals 35; if so, it calls a routine via a pointer and clears the global word.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_conditional_logic`: Performs a series of calls and checks a value at offset 100 of a6 to decide whether to call a routine from a table or continue a loop.
- `reset_status_words`: Stores the value 65535 into a word at offset 34 of a structure and clears the two words at offsets 36 and 38, then returns.
- `reset_status_words_2`: Stores the value 65535 into a word at offset 36 of a structure and clears the two words at offsets 38 and 34, then returns.
- `reset_status_words_3`: Stores the value 65535 into a word at offset 38 of a structure and clears the two words at offsets 34 and 36, then returns.
- `invert_word_at_address`: Inverts the bits of a 16-bit word at a specific memory address and then returns.
- `invert_word_at_address_2`: Inverts the bits of a 16-bit word at a specific memory address and then returns.
- `invert_word_at_memory_address`: Performs a bitwise NOT operation on a 16-bit word located at a specific memory address and returns.
- `copy_struct_blocks`: Copies 49 blocks of 64 words from the table at a fixed address into the table pointed to by a6, then sets three fields of that structure and conditionally calls a helper for each of six flags that are set.
- `clear_and_copy_blocks`: Clears a global word, stores the value 36 at offset 168 of the block in a6, and calls a routine.
- `update_scaled_value_3`: Checks a global word, calls another routine, and then uses a value from a structure multiplied by 74 to calculate an offset into a table to update a value in a structure and call another routine.
- `update_scaled_value_2`: Sets a value at offset 150 of a structure, calculates a value by multiplying a byte from a structure by 74 and adding it to a pointer, stores the difference between two global variables at offset 278 of a structure, calls two other routines, and then stores a global variable into offset 32 of a structure before jumping to a new address.
- `calculate_and_jump_2`: Checks a global word, calls another routine, and then uses a value from a structure multiplied by 74 to calculate an offset into a table, adds 30, and updates a value in a structure.
- `calculate_and_jump`: Writes 8 to a word at offset 150 of a structure, calculates an offset into a table using a value from a structure and a multiplier, adds 30 to a global variable, sets a word at offset 278 of a structure to 30, calls two routines, and then jumps to a fixed address.
- `update_scaled_value`: Calculates a value by adding a byte from a structure to the result of multiplying another byte from the structure by a word in a structure and dividing by 200, then clamps the result to 249 and stores it back into the structure at offset 3.
- `calculate_scaled_offset_2`: Calls another routine, then uses a value from a structure multiplied by 74 to index into a table, and performs comparisons and updates based on the results.
- `calculate_scaled_offset`: Calculates an offset by multiplying a byte from a structure by 74 and adding it to a pointer, then writes a value from a register to that offset; it also reads a byte from a global table, multiplies it by 74 if it is not negative, and writes the result to the same calculated offset.
- `call_and_restore_registers`: Calls another routine and restores the registers a0, a1, d0, d1, and a6 from the stack before returning.
- `update_structure_and_call`: Writes 3 to a global word, calls a routine, and if a global word is not zero, it decrements that global word and loops; if the word becomes zero, it calls another routine, updates a field in a structure using a pointer from a global variable, and resets the global word to 3.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `swap_and_render_disks`: Swaps two longword fields of the structure in a6, clears a global flag and a structure word, sets a global byte at offset 8 to 5, then calls a graphics routine twice with text pointers and register values before clearing a flag and returning.
- `load_and_verify_data_block`: Initializes several global variables and structure fields, then calls a routine to load data into a destination buffer.
- `branch_to_subroutine`: Writes the value negative 2 to a global variable and branches to another routine.
- `copy_data_block`: If a value in d4 is not negative, it copies a block of bytes from a source pointed to by a pointer in a structure to a destination pointed to by another field in that structure, then updates the destination pointer in the structure; otherwise it writes negative 2 to a global variable.
- `copy_buffered_block_bytes`: Calls a helper routine, and if its result is non-negative copies a number of bytes from a source table into a destination buffer that is read from the structure in a3, decrementing the count each iteration.
- `store_helper_pointer`: Saves registers, calls a helper routine, and if its result is non-negative stores the returned pointer into the field at offset 348 of the structure in a3 before restoring registers and returning.
- `copy_fixed_byte_count`: Saves registers, calls a helper routine, and if its result is non-negative copies a fixed number of bytes from a source table into a destination buffer read from the structure in a3, advancing both pointers each iteration.
- `xor_table_checksum`: Reads a 16-bit value from offset 360 of the structure in a6, multiplies it by sixteen, indexes a table using the result, and XORs a run of words from that table into an accumulator before storing the value and comparing it with a field at offset 6.
- `xor_table_elements`: Calculates a count based on a value at offset 360 of a structure in a6 multiplied by 16, then loops through a table starting at a pointer in a global variable to XOR its elements with a value from another global variable.
- `initialize_and_poll_hardware`: Sets bits in a control byte based on global values and writes it to a hardware register, then polls a status register in a loop that exits early when a bit clears.
- `pulse_control_port_bits`: Writes six byte values to a control port at offset 256 of a structure, each clearing one of five bits in turn and then restoring all bits, as a fixed pulse sequence that takes no data input, and returns.
- `poll_hardware_bit`: Tests bit 4 of a byte at an offset from a pointer in a6; if the bit is set, it calls another routine and loops back to the start of this routine, otherwise it sets d0 to 1 and branches to another routine.
- `clear_global_word`: Clears a 16-bit word at a global address and returns.
- `adjust_global_word`: Compares a global word to zero, calls another routine if it is negative, and then modifies the global word based on the difference between its original value and d0.
- `modify_joypad_status`: Reads a byte from a hardware register, sets the highest bit, and branches to another routine.
- `adjust_global_word_2`: Performs bitwise NOT and OR operations on bytes read from a global address and stores the result in a global variable at offset 256 of a4, then branches to another routine.
- `branch_to_next`: Performs a branch to another address.
- `execute_nested_loops`: Stores a byte from a register into a global variable, then executes two nested loops using a constant count of 520 and a value from a register, and finally returns.
- `init_and_run_status_check`: Saves all registers, initializes several global variables, calls a status routine, and if a passed word is zero calls two more routines before restoring registers and returning a combined value.
- `decrement_and_branch_2`: Writes a word to a global address, saves registers to the stack, calls two other routines, and then enters a loop that decrements d1 to repeat the process.
- `decrement_and_branch`: Restores a pointer from the stack to a0, restores two words to d0 and d1, decrements a global word at offset 38, and then branches based on the result.
- `update_structure_fields`: Writes several words and a longword into various offsets of a structure, then enters a loop that decrements a register based on a value from the structure, and finally writes a word to offset 36 of the structure and returns.
- `set_structure_word`: Stores the word 16384 at offset 36 of the structure in a6 and returns.
- `test_status_bits_and_update_structure`: Tests bit 3 and bit 5 of a byte at offset 4097 of a pointer in a4; if bit 3 is set and bit 5 is clear, it writes several words and a longword to offsets 36, 156, 20, 158, and 222 of a structure in a6, then branches to another routine.
- `process_masked_data_2`: Iterates through a table searching for a specific word, calls two other routines, and then uses a loop to copy data from a table into a destination using a value from a register.
- `branch_with_mask`: Loads the value negative 1 into a register and branches to an earlier instruction.
- `process_masked_data`: Saves registers to the stack, calls another routine, masks the high byte of a register, compares it to a constant, and if not equal, increments a pointer and the stack pointer before branching to an earlier instruction.
- `compare_calculated_values`: Calculates a value by adding a word in d2 to itself and adding it to a pointer in a0, then compares this against a value derived from adding a word from a global address and a bit from another global address.
- `combine_masked_values_2`: Loads two words from a table via a pointer in a2, calls another routine, and then performs a loop that decrements d1 to perform bitwise operations and comparisons using d2, d5, d6, and d7.
- `combine_masked_values`: Performs bitwise AND operations on d2 and d7 using d5, then shifts the result of the first AND left by one and ORs it with the result of the second AND.
- `process_masked_longword`: Combines a longword with a mask using exclusive or and addition, shifts the result, sets bit thirty-one, masks it back, ORs in the masked value, then clears bit thirty-one if bit zero of the preceding byte is set before storing the result through a0.
- `init_structured_state_2`: Waits until a status byte at a6 plus two has bit six clear, then stores a series of longwords and words into a structure at a6, adjusting pointers by a computed offset and storing different constant pairs depending on which branch is taken, then returns.
- `update_counter_and_call`: Compares a global word to a value from a pointer, decrements a counter in a global variable if they differ, and calls another routine twice to update that counter based on bitwise results.
- `frag_jsr_andi_addi_move_bset_movem_rts`: Short code fragment that calls another routine, then masks d0 with 511, then adds 75 to d0, then copies d0 to a fixed memory address, then sets bit 6 of a fixed memory address, then restores saved registers from the stack, then returns.
- `store_zero_byte_21`: Saves registers, stores incoming values into a global pair, then repeatedly adjusts the pair by plus or minus one while calling a helper routine eight times before storing a result into a structure.
- `check_and_store_values`: Checks a word at a global address, and if it is not zero, stores two words from global addresses into offsets 22 and 34 of a structure in a6 before calling another routine.
- `store_and_call_routine`: Stores two words from global addresses into offsets 32 and 34 of the structure in a6 and then calls another routine.
- `set_state_and_call_routine`: Clears a global longword, stores the value 43 at offset 360 of the block in a6, and calls a routine before returning.
- `update_global_pointers_2`: Compares a word from a global address to 28800; if it is not less than that value, it stores a longword and a word into two global addresses.
- `update_global_pointers`: Compares a word from a global address to 28800; if it is not less than that value, it stores a longword and a word into two global addresses and returns.
- `process_unreachable_data`: Processes data from memory locations using table lookups and arithmetic operations, handling multiple iterations with conditional branches and memory modifications.
- `initialize_game_state_2`: Performs extensive initialization by clearing multiple global words, calling several routines, and setting up a structure.
- `clear_global_values`: Clears three global word values, calls two other routines, and restores registers from the stack before returning.
- `initialize_graphics_data_2`: Sets up multiple graphics-related parameters in a data structure, including clearing and initializing various word values at specific offsets, then calls several helper routines to process RLE blocks and buffer tables.
- `copy_structure_elements`: Copies specific data elements from one structure to another using indexed addressing and loop control, updating global variables with values from a lookup table.
- `execute_conditional_routines`: Checks if a 16-bit word in a global variable is zero; if so, it sets a hardware register to 8200, executes a sequence of indirect calls and branch routines, otherwise it sets four consecutive words to zero and returns.
- `init_audio_registers_self`: Writes the constant 12 to the second audio period register, sets bit 0 of the DMA control register, sets bit 0 of the blit control register, and stores the address of itself at offset 63784 of a global structure.
- `setup_audio_channels_two_three`: Stores a routine address in a global variable, then copies channel, length, volume, and period data from a table into audio channels two and three and enables DMA channels two and three.
- `copy_audio_volume_registers`: Copies four consecutive words from global variables into the four audio volume registers, then returns.
- `configure_audio_channels`: Writes a value into the second audio volume register, clears the third and fourth audio volume registers, stores a pointer into a global vector table, and returns.
- `clear_audio_and_settings`: Sets the DMA controller, clears the volume of all four audio channels, stores several routine addresses in global variables, and clears six bytes in a global table.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `find_first_set_bit`: Reads a flag byte and returns immediately if it is zero, otherwise clears it, scans bits seven down to zero of a value for the first set bit while decrementing a counter, stores the counter, and loads a longword from a table using an offset derived from the bit index.
- `load_table_data_2`: Sets two hardware registers to 1, calculates an offset from a value in a global variable, and loads five values from a table into a series of global variables using that offset.
- `load_table_data`: Sets two hardware registers to 1, calculates an offset from a value in a global variable, and loads five values from a table into a series of global variables using that offset.
- `configure_audio_channel_zero`: Copies a channel, length, and volume from a table, sets the period of audio channel zero, and enables DMA channel one.
- `modify_global_variable`: Performs bitwise operations on a global variable and conditionally resets it to a specific value or a routine address.
- `set_bit_from_low_three_bits`: Reads the low three bits of a global word, sets the corresponding bit in a global byte, then calls another routine and returns.
- `find_bit_and_load`: Searches for a bit in a bitmask and loads a value from a table using a calculated offset.
- `load_audio_table_pointer`: Enables an audio channel and DMA request, then reads a counter, masks its low three bits, multiplies by fourteen and uses that offset to copy two longwords and three words from a table into a global variable, finally storing a routine address there.
- `load_audio_table_pointer_2`: Enables an audio channel and DMA request, then reads a counter, masks its low three bits, multiplies by fourteen and uses that offset to copy two longwords and three words from a table into a global variable, finally storing a routine address there.
- `configure_audio_channel_zero_2`: Copies a channel, length, and volume from a table, sets the period of audio channel zero, and enables DMA channel one.
- `modify_global_variable_alt`: Performs bitwise negation and conditional assignment to a global variable, potentially setting it to a routine address.
- `set_bit_from_low_bits_second`: Reads the low three bits of a global word, sets the corresponding bit in a different global byte, then calls another routine and returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `mask_interrupt_request_2`: Pushes d0, masks the interrupt request register with the decimal seven eight zero and stores the result into the interrupt enable register, then restores d0 and returns via the return from exception instruction.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 11264-16384 (code never loaded by a reference run)

- `configure_display_and_copper`: Pseudo-code is unavailable because the decompiler timed out, so this describes only the listed facts.
- `initialize_interrupt_state`: Fills seven consecutive table entries with the same constant, sets two state words to fixed values, and writes an interrupt enable mask with the high bit set.
- `decompress_run_length_bitplanes`: Decodes a run-length packed image: a negative count byte repeats the next byte, a positive count copies literal bytes, and skip counts advance over blank rows.
- `compute_integer_square_root`: Computes the integer square root of its input by the bit-pair method, consuming two input bits per iteration and building a partial result.
- `blit_masked_bitplane_rectangle`: Copies a rectangle across four bitplanes from a source address, combining each word with a mask and its complement so that unmasked pixels keep the destination.
- `write_joystick_test_sequence`: Stores one word constant eight times, then a small constant eight times, and finally zero, matching writes to the joystick test register.
- `copy_sixteen_longs_from_table`: Copies sixteen consecutive 32-bit values from a fixed constant table into the buffer that the address register points to.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 461824-466944 (code never loaded by a reference run)

- `frag_add_move_addq_rts`: Short code fragment that adds d1 to d1, then copies an indexed entry from a2 to the memory at an offset from a1, then adds 8 to a1, then adds d1 to d1, then copies an indexed entry from a4 to the memory at a3 (advancing a3), then adds 1 to d0, then returns.
- `validate_and_invoke_action`: Tests bits 4 and 5 of d1, reads a global word masked to its low nibble, optionally adds 10 and calls another routine, then checks byte 63 of the structure in a0 for value 3.
- `initialize_structure_array_from_template`: Loops 32 times to initialize an array of 74-byte structures starting at a fixed address.
- `frag_movem_lea_subq_bmi_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then subtracts 1 from d0, then branches if the last result was negative, then jumps to another point in the code.
- `frag_move_andi_add_lea_dbra_movem_rts`: Short code fragment that copies the memory at a2 to d1, then masks d1 with 127, then adds d1 to d1, then loads the address of an indexed entry from a2 into a2, then loops back while counting down d0, then restores saved registers from the stack, then returns.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 473088-478208 (code never loaded by a reference run)

- `frag_move_jsr_rts_2`: Short code fragment that copies d0 to d2, then calls another routine, then returns.
- `select_string_pointers_from_table`: Computes an offset as d1 multiplied by 100 plus d0 doubled, indexes into a table at a fixed address, and reads a byte.
- `load_string_pointers`: Indexes two pointer tables using two input values and loads the resulting pointers into offsets 22328 and 2232C of a global structure, advancing the first pointer past a question-mark marker when the pointed-to byte is that character, then restores the registers and returns.
- `store_scaled_offsets`: Shifts two registers right by one bit and stores them into a structure at an offset determined by a value in a6.
- `calculate_scaled_offsets`: Iterates through a list of words in a buffer to accumulate sums, then stores two scaled values into a structure at offsets 46 and 48.
- `process_coordinate_list`: Loops through four source lists to perform arithmetic operations involving bitwise XOR, shifts, and multiplication, storing the resulting longwords into a destination buffer.
- `process_coordinate_list_fixed`: Loops 99 times to copy a word from one list to a destination, then performs arithmetic on four other lists to calculate and store a value into the destination buffer.
- `calculate_weighted_sum_and_scale`: Iterates 99 times through four source lists to compute a sum of values, performs bitwise transformations and scaling using a global variable, and stores the resulting 16-bit values into a destination buffer.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 484352-489472 (code never loaded by a reference run)

- `copy_nested_blocks`: Calculates a destination address based on two values from a structure, then performs a nested loop to copy 50 blocks of 50 words each from the source to the destination.
- `copy_conditional_words`: Calls a decrement routine, calculates an offset into a global structure, and if a byte at that offset is non-negative, copies a series of words from a source to a destination and clears a trailing word.
- `frag_move_beq_bra`: Short code fragment that copies d0 to the stack, then copies the memory at a1 (advancing a1) to d0, then branches if the last result was zero, then copies d0 to the memory at a2 (advancing a2), then jumps to another point in the code.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies d0 to (a2), then copies (a7)+ to d0, then returns.
- `load_and_process_data`: Loads a word value from a table using an index, then uses that value to access another table and performs a conditional operation based on the result.
- `decrement_counter`: Decrements a counter located at offset -2 of a structure pointed to by a6, updates a global variable with -1, and then loops through a table using the counter as an index.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then copies 319 to the memory at an offset from a6, then copies 199 to the memory at an offset from a6, then returns.
- `fetch_table_value`: Checks a global word and a byte; if the word is zero and the byte is zero, it performs a calculation involving multiplication and division to fetch a word from a table, otherwise it returns a constant.
- `frag_moveq_cmp_bne_bra`: Short code fragment that loads 1 into d0, then compares d1 with 1, then branches if the last result was not zero, then loads 5 into d0, then jumps to another point in the code.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 495616-500736 (code never loaded by a reference run)

- `process_data_and_call`: Restores registers, loads four words from a pointer, and if the third word is non-negative, writes a constant to a structure offset and calls another routine.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `loop_object_updates`: Runs a loop six times, calling two routines in each iteration to calculate a weighted sum and update object properties, while storing a value from a structure into a destination.
- `calculate_weighted_sum`: Performs a series of multiplications and additions using data from multiple tables to compute a weighted sum value.
- `update_object_properties`: Updates various properties of an object in memory by reading values from global variables and writing them to specific offsets.
- `index_and_copy_block`: Computes an index from a global word multiplied by 74, clears bit 7 of the pointed byte, and sets it if a status flag is nonzero, then copies nine bytes from a global structure into offsets 32 through 64 of the pointed block.
- `restore_and_follow_pointer`: Computes an index from a global word multiplied by 74, clears two status words, and copies nine bytes from offsets 1 through 64 of a global structure into a pointed block, then reads a pointer and length from offsets 52 and 64 to fetch a masked byte from a table.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 506880-510464 (code never loaded by a reference run)

- `search_block_for_match`: Loops through a series of blocks to check if a pointer, a byte, and a specific character match the values found at a calculated offset from a base address.
- `frag_lea_dbra_moveq_movem_rts`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then loops back while counting down d1, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `frag_move_moveq_addi_divu_rts`: Short code fragment that copies d0 to the stack, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then adds 250 to d0, then divides d0 by 2 (unsigned), then copies d0 to the memory at an offset from a0, then copies the top of the stack to d0, then returns.
- `clamp_index_by_division`: Reads a byte from a global structure, adds 500, divides by 3, and stores the result into a global word only when it is smaller than the current value.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 529408-534528 (code never loaded by a reference run)

- `blit_shifted_masked_bitplane_row`: Loops over source words, shifting each pair by a bit count and merging them with a mask into four bitplanes spaced evenly apart.
- `accumulate_table_offsets`: Iterates through a buffer, fetching bytes and using them as indices into a table to accumulate a sum.
- `update_offset_values_2`: Compares a value in a structure against a sum, and if the condition is met, fetches a byte from a table, updates two structure offsets, and returns.
- `frag_movea_bra`: Short code fragment that copies the top of the stack to a1, then jumps to another point in the code.
- `update_offset_values`: Compares a value in a structure against a sum, and if the condition is met, fetches a byte from a table, updates two structure offsets, and increments a counter.
- `apply_bitmask_to_buffer_2`: Calculates a destination address based on a structure in a6 and a table, then iterates through a buffer to clear specific bits and set others using values retrieved from tables.
- `apply_bitmask_to_buffer`: Fills a buffer with four word values and then enters a loop to perform bitwise AND and OR operations on the buffer elements using a mask derived from a register.
- `update_bitmask_buffer`: Iterates through a buffer using a loop, clearing specific bits in each 16-bit word based on a mask and then setting bits at specific offsets within those words using values from five different registers.
- `copy_table_and_clear_globals`: Loads a pointer from a table indexed by a value multiplied by four, copies 30 consecutive 16-bit words from that table into fields of the structure in a6, writes the value 3 into 22 status fields of that structure and into six global variables, then zeroes a block of 9 global variables and three other global variables and sets two global variables to 24.
- `sync_and_mark_changed_values`: Compares several pairs of 16-bit values stored within a structure at offsets 210, 212, and 214 with their counterparts at offsets 260, 262, and 264; if any pair differs, it synchronizes the values and writes the constant 3 to a flag field at offset 204.
- `setup_tile_regions`: Checks two values in a structure, calculates a value based on a division, and if within a specific range, calls setup_offset_tile_region and setup_offset2_tile_region with adjusted coordinates and dimensions.
- `setup_offset_tile_region`: Reads two coordinates from the structure in a6, adds 5 to each, and stores the adjusted values along with a width of 26 and a height of 7 into the rectangle fields at offsets 110, 112, 114 and 116, then sets the flag byte at offset 36 to 1 before calling the tile-region routine and decrementing the counter at offset 160.
- `setup_offset2_tile_region`: Reads two coordinates from the structure in a6, adds 5 to each, and stores the adjusted values along with a width of 26 and a height of 7 into the rectangle fields at offsets 110, 112, 114 and 116, then sets the flag byte at offset 36 to 14 before calling the tile-region routine and decrementing the counter at offset 160.
- `process_scaled_range_entry`: Verifies a flag at offset 178 and a coordinate at offset 180 of the structure in a6, copies those coordinates to offsets 32 and 34, then reads a byte from a scaled table at offset 15 and calls the scaling routine before decrementing the counter at offset 178.
- `execute_multiple_tile_operations`: Checks a counter at offset 198, then performs a series of calls to another routine using various calculated values for rectangle offsets and flag parameters, including a loop that iterates based on a value in d1.
- `setup_offset_tile_region_loop`: Checks a coordinate at offset 206 and a counter at offset 204 of the structure in a6, initializes a structure via a routine, then adds table values to coordinates and stores a rectangle at offsets 32, 34, and 40 before calling the region routine and decrementing the counter at offset 204.
- `store_decimal_digits`: Splits the low word of d0 into its three decimal digits, stores the hundreds digit plus 121 at the word pointed to by a1, then the tens and units digits plus 121 at the following words, and returns.
- `process_clamp_tile_flags_loop`: Verifies that the value at offset 304 is non-negative and a global counter is nonzero, decrements that counter, stores two coordinates plus 30 into the rectangle fields at offsets 110, 112, 114 and 116, calls the tile-region routine, and then enters a loop to call another routine multiple times.
- `process_sequential_tile_region`: Decrementing a global counter, then, when a second global is zero, stores fixed coordinates into the rectangle fields at offsets 110, 112, 114 and 116 and calls the tile-region routine before issuing a sequence of decoding calls that each bail out when a counter reaches zero.
- `process_clamp_tile_flags`: Verifies that the value at offset 288 is non-negative and a global counter is nonzero, decrements that counter, stores two coordinates plus seven into the rectangle fields at offsets 110, 112, 114 and 116, calls the tile-region routine, then computes a count from a second global and calls the tile-flag routine once.
- `process_clamp_tile_flags2`: Verifies that the value at offset 292 is non-negative and a global counter is nonzero, decrements that counter, stores two coordinates plus seven into the rectangle fields at offsets 110, 112, 114 and 116, calls the tile-region routine, then computes a count from a second global and calls the tile-flag routine once.
- `decrement_and_update_tile_region`: Decrements a global counter when a structure field at offset 296 is non-negative and the counter is nonzero, then stores the two coordinates at offsets 296 and 298 as a rectangle corner and its plus-seven corner at offsets 110, 112, 114 and 116 before calling a tile-flag update routine and, if a second counter is nonzero, computing a divided value and storing coordinates and flags.
- `decrement_and_update_tile_region_b`: Decrements a global counter when a structure field at offset 300 is non-negative and the counter is nonzero, then stores the two coordinates at offsets 300 and 302 as a rectangle corner and its plus-seven corner at offsets 110, 112, 114 and 116 before calling a tile-flag update routine and, if a second counter is nonzero, computing a divided value and storing coordinates and flags.
- `update_tile_region`: Checks a global word and a signed word at offset 218 of the structure in a6; if the conditions are met, it calculates a value by multiplying a word at offset 222 by 27 and dividing by 251, then uses this value to update several fields in the structure in a6 and calls another routine twice.
- `store_and_mask_tile_region`: Reads the two coordinates at offsets 218 and 220 of the structure in a6, stores them as a rectangle corner at offsets 110 and 112 and the plus-twenty-six corner at offsets 114 and 116, sets a flag byte at offset 36, calls a tile-region masking routine, then decrements a counter at offset 216.
- `update_structure_values_and_call`: Copies two 16-bit values from offsets 218 and 220 of the structure in a6 to offsets 110 and 112, stores the first value and the first value plus 26 at offsets 114 and 116, increments the value at offset 116 by 2, sets a byte at offset 36 to 14, calls another routine, and decrements a 16-bit value at offset 216 by 1.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 540672-545792 (code never loaded by a reference run)

- `advance_cycle_counter_modulo_three`: Sets a size field to a fixed value, copies two words from one structure offset to another, and calls an unnamed routine.
- `write_offset_table`: Reads a short count from the first word pointed to by a0, then writes that many longwords into a global table reached through a pointer at offset 6844.
- `write_offset_table_2`: Reads a short count from the first word pointed to by a0, then writes that many longwords into a global table reached through a pointer at offset 6844.
- `process_vertex_data`: Processes vertex data by copying word values between memory locations and performing bit manipulation operations on the data.
- `copy_pointer_table`: Calculates a destination address based on a value in d0, then loops through a list of words starting at a0, using each word as a count to copy a sequence of longwords from a0 to the destination table.
- `copy_pointer_table_with_flags`: Calculates a destination address based on a value in d0, then loops through a list of words starting at a0, using each word as a count to copy longwords from a0 to the destination table while manipulating the most significant bits based on the input data.
- `initialize_graphics_data`: Copies data from fixed memory locations to graphics registers, initializes multiple memory blocks, and sets up color and display parameters for hardware rendering.
- `clear_memory_block_2`: Clears a large block of memory by performing nested loops that write zero to a series of memory locations starting from a pointer stored in a memory address pointed to by a6.
- `update_color_and_transfer_data`: Calls update_joystick_registers and performs three loops that write interleaved 16-bit values derived from a global variable and a constant into a destination buffer, calls transfer_memory_blocks after each loop, and finally writes values to the custom chip registers and several global pointers.
- `update_joystick_registers`: Updates multiple joystick-related registers with values from memory locations, clears a hardware status register, and performs bit manipulation on data.
- `copy_structure_pointers`: Copies pointers from one memory location to multiple destinations, including a table of pointers and several global variables.
- `transfer_memory_blocks`: Transfers 16-byte blocks of data between two memory regions by copying longword values sequentially.
- `update_coordinates`: Updates coordinate values in three different memory locations by reading from a global variable and writing word values with swapped bytes.
- `update_coordinate_values`: Updates coordinate values in three different memory locations by reading from another global variable and writing word values with swapped bytes.
- `update_and_copy_data`: Updates data in a structure and copies it to multiple memory locations, including a hardware register, while performing register swapping operations.
- `swap_custom_dma_addresses`: Saves several registers, points a0 at the custom chip area and a6 at a table of addresses, then swaps those addresses with a block of global pointers and redirects the custom DMA channel 0 register to one of them.
- `copy_and_swap_words`: Copies data from a source location to multiple destinations in memory while performing word swaps and updates pointers in a table structure.
- `move_and_shift_words`: Moves data between memory locations with shifting operations, performs several word transfers between fixed addresses, and updates a sequence of memory locations.
- `copy_memory_blocks`: Copies memory blocks in chunks of 40 bytes, processing 50 iterations with pointer arithmetic to move data between source and destination addresses.
- `copy_struct_fields_loop`: Copies ten 32-bit fields from the source pointer in a0 to the destination pointer in a1, then advances both pointers by 320 and repeats the copy until a counter in d0 reaches zero.
- `process_and_copy_data`: Copies data between memory locations using indexed addressing, processes the copied data through multiple arithmetic operations, and calls another routine to handle flags.
- `update_and_process_data`: Updates a table entry with register contents, performs address calculations, copies data from one memory location to another, and calls another routine for further processing.
- `process_and_clear_flags`: Clears a flag variable, compares it with a constant value, and if the comparison fails, processes data in a loop by modifying word values and updating a flag register.
- `frag_clr_cmpi_bcs_bsr_subq_bpl_move_rts`: Short code fragment that clears a fixed memory address, then compares a fixed memory address with 2, then branches if the carry flag is set, then calls another routine, then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then copies 7 to a fixed memory address, then returns.
- `decode_and_store_words`: Decodes words from one memory location and stores modified values to another location, processing 16 iterations with bit manipulation operations and conditional branches.
- `decode_and_store_words_2`: Decodes words from memory locations, performs bit manipulation operations on the decoded values, and stores modified results to specific memory addresses in a loop.
- `store_table_bytes`: Pushes registers d1 through d3 and a0 through a1 onto the stack, calls a helper routine, loads the address of a table into a0, pushes the byte count in d3, clears one byte at that offset in the table at a1, then jumps back into another routine.
- `copy_byte_table_add48`: Copies bytes from the buffer in a0 into the table at a1, adding 48 to each byte and counting down from the value in d3, and returns.
- `store_division_quotients`: Clears the 16-bit register d1, copies it into d2 and d3, loads a pointer to a global variable, then enters a loop that calls a routine dividing d0 by the divisor in d2 and stores the quotient byte at the current pointer position before advancing the pointer.
- `combine_div_quotients`: Clears the 16-bit register d1, then divides the 16-bit value in d0 by the unsigned divisor in d2 and stores the quotient in d1.
- `extract_high_word_divmod`: Divides the high word of the input in d0 by the unsigned divisor in d2, then combines the two quotients into a single value with the high division result in the high word and the low division result in the low word, and returns.
- `calculate_and_update_table_values`: Calculates a value using three calls to another routine and several divisions, then uses the result to subtract a byte from a table entry at an offset determined by a global variable and a value from a structure in a6, looping five times.
- `frag_moveq_move_beq_addq_andi_tst_rts`: Short code fragment that loads 0 into d1, then copies an indexed entry from a4 to d1, then branches if the last result was zero, then adds 1 to d4, then masks d4 with 3, then tests an indexed entry from a3, then returns.
- `frag_addq_andi_move_rts`: Short code fragment that adds 1 to d4, then masks d4 with 3, then copies 65535 to a fixed memory address, then returns.
- `determine_selection_index`: Calculates the difference between two global values, performs a series of comparisons and a call to another routine, and returns a value of 1, 2, or 3 based on the results.
- `frag_moveq_tst_bmi_movem_rts`: Short code fragment that loads 0 into d1, then tests d5, then branches if the last result was negative, then loads 2 into d1, then restores saved registers from the stack, then returns.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 551936-555520 (code never loaded by a reference run)

- `check_table_bounds_and_set_flag`: Checks if two values derived from global variables are within a specific range, and if they are, checks a byte in a table at an offset calculated from those values and sets a global variable to 1.
- `frag_move_bra`: Short code fragment that copies 65535 to a fixed memory address, then jumps to another point in the code.
- `store_indexed_value`: Reads a 16-bit value from a table indexed by d0 shifted left by four, and if that value is non-negative it calls a decoding routine, masks the low nibble of the result, and if that nibble is less than two it stores the masked value plus the table entry masked by three at the indexed table slot, otherwise it returns.
- `process_lookup_table_entry`: Loads a lookup table entry based on an index, performs conditional checks on the value, and updates related data structures depending on whether the value is negative or zero.
- `frag_subq_bmi_bne_addq_bra`: Short code fragment that subtracts 2 from d2, then branches if the last result was negative, then branches if the last result was not zero, then adds 1 to d5, then jumps to another point in the code.
- `validate_and_update_coordinates_2`: Validates coordinate differences against thresholds, updates flags based on comparison results, and modifies table entries depending on validation outcomes.
- `store_decremented_values_if_in_bounds`: Decrements d4, subtracts two global values from d4 and d5, and returns immediately if either result is negative or exceeds 200; otherwise, it checks a byte in a table at a calculated index and, if that byte is zero, stores the decremented d4 and the original d5 at offsets 4 and 6 of the structure indexed by d1 in a0.
- `process_entity_updates`: Iterates 40 times through a table, calling validate_and_update_coordinates and another routine to update structure fields and global variables if certain conditions are met.
- `validate_and_update_coordinates`: Validates coordinate differences against a threshold, updates flags based on comparison results, and modifies table entries depending on the validation outcome.
- `frag_clr_rts`: Short code fragment that clears an indexed entry from a0, then returns.
- `initialize_and_process_tiles_2`: Initializes tile data structures by clearing specific memory locations, processes tile information with bit operations, and calls a library routine to handle tile processing.
- `initialize_and_update_tiles`: Calls two tile processing routines, then updates a structure at an offset determined by a global variable, clearing several bytes and updating several global counters based on a sum of bytes from that structure.
- `initialize_and_process_tiles`: Initializes tile data structures by clearing specific memory locations, processes tile information with bit operations, and calls a library routine for further processing.
- `frag_move_movem_rts`: Short code fragment that copies d1 to a fixed memory address, then restores saved registers from the stack, then returns.
- `reset_indexed_block`: If a global word is non-negative it indexes a table in a0 by that value shifted left by four.
- `copy_and_sync_table_entries`: If a global variable is non-negative, it copies eight 16-bit words from a table to another location, appends two global words, and calls another routine; otherwise, it clears eight 16-bit words in a table.
- `frag_move_mulu_adda_moveq_clr_dbra_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then multiplies d0 by 28 (unsigned), then adds d0 to a0, then loads 7 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then copies an address to the memory at a0 (advancing a0), then jumps to another point in the code.
- `transfer_data_block`: Copies data from one memory location to another using a loop, handles special cases for certain values, and calls external routines to process the transferred data.
- `process_data_loop_2`: Processes a sequence of data words in a loop, handling special cases when encountering zero or maximum values, and calls external routines for further processing.
- `frag_movem_lea_move_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 31 to d0, then copies an address to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `update_table_via_indexed_lookup`: Fetches a word from a table using a doubled index derived from a global variable, stores it in a register, and modifies several fields in a structure pointed to by a6.
- `setup_and_clear_struct`: Loads a table address and calls a helper, then indexes a global table by the doubled value in d0 to fetch a word and stores it back.
- `initialize_and_process_data_table`: Calculates an offset from a global word, loads a pointer from a table, and populates a structure in a6 with specific values before calling process_data_loop and validate_and_update_table.
- `process_table_and_populate_structure`: Validates a table and calculates a sum from five entries, then clears three specific bytes using a helper routine.
- `process_data_loop`: Processes a sequence of data words in a loop, handling special cases when encountering zero or maximum values, and calls external routines for memory management.
- `frag_jsr_lea_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a1, then returns.
- `validate_and_update_table`: Validates data from a memory location against specific criteria, updates table entries based on comparison results, and performs loop iterations to process multiple data items.
- `frag_jsr_lea_rts_2`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a1, then returns.
- `fill_byte_table`: Performs a nested loop of 100 iterations each, checking if a word at a pointer from a global variable is greater than 2250; if so, and if a byte at a specific memory location is zero, it sets that byte to 3.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 563200-568320 (code never loaded by a reference run)

- `store_wrapped_difference_minus_one`: Subtracts the high word of one input from the low word of another.
- `increment_and_store_mode`: Adds nine to a 16-bit register and compares it against a global word, returning early when they are equal.
- `calculate_scaled_difference_2`: Sums four bytes from a buffer at offset 11 through 14 into a 16-bit value in d2, compares it to a global word, and if the value is greater, updates that global word with the difference multiplied by two.
- `calculate_scaled_difference`: Stores a word from d2 into a global variable, then reads a byte from a buffer at offset 10 of a0 and compares it to a global word.
- `frag_move_rts_6`: Short code fragment that copies d1 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `frag_movem_lea_move_mulu_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a6 to d0, then multiplies d0 by 74 (unsigned), then copies a fixed memory address to d1, then multiplies d1 by 74 (unsigned), then copies an indexed entry from a0 to an indexed entry from a0, then restores saved registers from the stack, then returns.
- `process_object_loop`: Calls three different routines, then enters a loop that runs 6 times, calling a routine at a pointer in a global variable and incrementing that global variable by 60 each iteration.
- `frag_move_jsr_bset_rts`: Short code fragment that copies 81 to d0, then calls another routine, then sets bit 7 of the memory at a2, then copies 70 to d0, then calls another routine, then sets bit 7 of the memory at a2, then copies 60 to d0, then calls another routine, then sets bit 7 of the memory at a2, then returns.
- `process_coordinates`: Processes coordinate values from a source structure, performs arithmetic operations including division and addition, and stores the results in a destination structure at offsets 34 and 38.
- `update_table_with_division`: Performs division on a value, increments the quotient, updates global variables with two register values, and modifies table entries based on calculated indices.
- `clear_and_increment_counters`: Clears 40 bytes starting at a memory location using a loop, then iterates through a table at a memory location, checking bytes and incrementing values at specific offsets in another table based on the contents of the table.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `count_matching_entries`: Clears a 16-bit global variable and iterates 32 times through a table, checking if a byte at offset 63 is positive, a pointer at offset 52 is non-zero, and a byte at a calculated offset within that pointer's target is equal to 8; if all conditions are met, it increments the global variable.
- `frag_moveq_move_bsr_rts`: Short code fragment that loads 0 into d1, then copies the memory at an offset from a0 to d1, then copies d1 to the memory at an offset from a6, then calls another routine (6 times in a row), then returns.
- `calculate_adjustment_2`: Performs arithmetic operations on byte values from memory, including multiplication, division, and comparison with a constant, then clears a specific bit in memory if the comparison succeeds.
- `update_attribute_a`: Loads a byte from offset 17 of a structure through a0 into a register, stores it as a word at offset 280 of another structure, then loads a byte from offset 23 of the first structure into the same register and stores it as a word at offset 284 of the second structure.
- `update_attribute_b`: Loads a byte from offset 18 of a structure through a0 into a register, stores it as a word at offset 280 of another structure, then loads a byte from offset 24 of the first structure into the same register and stores it as a word at offset 284 of the second structure.
- `update_attribute_c`: Loads a byte from offset 19 of a structure through a0 into a register, stores it as a word at offset 280 of another structure, then loads a byte from offset 25 of the first structure into the same register and stores it as a word at offset 284 of the second structure.
- `update_attribute_d`: Loads a byte from offset 20 of a structure through a0 into a register, stores it as a word at offset 280 of another structure, then loads a byte from offset 26 of the first structure into the same register and stores it as a word at offset 284 of the second structure.
- `update_attribute_e`: Loads a byte from offset 21 of a structure through a0 into a register, stores it as a word at offset 280 of another structure, then loads a byte from offset 27 of the first structure into the same register and stores it as a word at offset 284 of the second structure.
- `calculate_adjustment`: Performs a series of arithmetic operations on values from the stack frame, including multiplication, addition, division, and comparison.
- `process_object_data_a`: Saves all registers to the stack, calls another routine, initializes a counter to 31, loads data from a fixed address into a0, reads word values from offsets 0 and 2 of that structure, clears a register, reads a byte from offset 6, then sets multiple global variables with fixed values before entering a loop that processes data from a fixed memory location.
- `frag_move_adda_dbra_movem_rts`: Short code fragment that copies d6 to the memory at an offset from a0, then adds 16 to a0, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `initialize_structure_loop`: Initializes a loop that processes 32 structure entries, loading word values from a table and setting global variables with fixed values.
- `frag_move_adda_dbra_movem_rts_2`: Short code fragment that copies d6 to the memory at an offset from a0, then adds 16 to a0, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `copy_structure_data`: Copies data from a source structure to a destination buffer at address a fixed address, handling conditional logic based on byte values and performing pointer arithmetic to navigate through the source structure.
- `frag_move_add_lea_bra`: Short code fragment that copies the memory at an offset from a1 to the memory at a0 (advancing a0) (2 times in a row), then adds d0 to d0, then loads the address of an indexed entry from a1 into a1, then jumps to another point in the code.
- `frag_move_rts_7`: Short code fragment that copies an address to the memory at a0 (advancing a0), then returns.
- `copy_structure_data_v2`: Copies data from a source structure to a destination buffer at address a fixed address, handling conditional logic based on byte values and performing pointer arithmetic to navigate through the source structure with different comparison conditions than routine R3.
- `frag_move_add_lea_bra_2`: Short code fragment that copies the memory at an offset from a1 to the memory at a0 (advancing a0) (2 times in a row), then adds d0 to d0, then loads the address of an indexed entry from a1 into a1, then jumps to another point in the code.
- `frag_move_rts_8`: Short code fragment that copies an address to the memory at a0 (advancing a0), then returns.
- `compute_value_ratio`: Computes a ratio value by performing multiplication, division, and addition operations on data from a structure, then stores the result back to the structure at specific offsets after applying conditional adjustments based on comparison results.
- `clamp_scaled_structure_value`: Computes a scaled value from a structure and a global, clamps it to a maximum, stores the clamped result and a decremented source byte, then restores registers and returns.
- `clamp_signed_word`: Reads a signed word from a global variable and stores it in register d0, then clears that global word.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 574464-577024 (code never loaded by a reference run)

- `handle_selection_message`: Tests a global flag and returns if it is zero, otherwise sets a global word, writes three constants into a structure, indexes a table using the negated flag value to call a routine, and then selects one of several message addresses based on the flag before writing two constants and calling another routine.
- `update_status_string`: If a global word is non-negative, it initializes a character at a memory location, then loops 10 times through a structure, calling a routine if a specific word is non-zero and updating structure fields and a character buffer accordingly.
- `execute_tile_calls`: Checks a global word; if it is zero, it writes a byte to a memory location, sets up several registers, and enters a loop that runs nine times, calling another routine twice per iteration with updated values in the structure in a6 and a pointer from a global variable.
- `execute_looping_calls`: Performs two calls to another routine while updating structure members in a6, then enters a loop that increments a global byte and calls another routine while decrementing d7.
- `initialize_and_check_status`: Clears a memory block, sets a global word to three, and calls another routine; if a global word is non-zero, it decrements that global word in a loop.
- `initialize_data_block`: Compares a longword at a pointer with a constant, and if they do not match, writes that constant to a global word, updates the pointer with the constant, and clears a series of words and a longword in a loop.
- `loop_with_delay`: Sets a global word to fifty, then runs a loop that continues until a counter reaches zero, calling a routine at a specific address each iteration and decrementing the global word.
- `clear_memory_block`: Saves registers d0 and a0 to the stack, loads a fixed value into a register, decrements it, clears bytes starting at address a0, then loops back to clear more bytes until the counter reaches zero, finally restores the saved registers and returns.
- `update_table_via_call`: Sets a global word and a pointer, calls a routine, then runs a loop that adds the base address of a table to each element in a sequence of words.
- `store_addresses_update_counter`: Stores a constant address and a mode word into a structure, calls two routines, then updates a global counter by adding a base value and two and clearing its low bit, repeating this sequence for four different mode words before calling one final routine and returning.
- `update_vhposr_value`: Reads a word value from hardware register a fixed address, performs bit shifting and addition operations, and stores the final result in memory location 53842.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 578560-579584 (code never loaded by a reference run)

- `write_port_sequence_clearing_bits`: Writes six port values in turn to the same byte register at a fixed offset, each with a different single bit cleared, and ends with all bits set.
- `frag_btst_beq_moveq_bsr_bra`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then loads 1 into d0, then calls frag_move_ori_bra, then jumps to another point in the code.
- `frag_clr_rts_3`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_ori_bra`: Short code fragment that copies a fixed memory address to d1, then merges 128 into d1, then jumps to another point in the code.
- `frag_move_ori_not_subq_bra`: Short code fragment that copies d1 to d2, then merges 1 into d2, then inverts d1, then inverts d2, then subtracts 1 from d0, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `loop_and_store_byte`: Stores a byte value into memory, executes nested loops using multiplication and decrementing counters, then returns.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 586240-586752 (code never loaded by a reference run)

- `tiny_tst_rts`: Small routine of 2 instructions that tests d4, then returns.
- `compare_hardware_register_pair`: Doubles a value in d2, adds the base pointer from a5 to form an address in a0, then reads two 16-bit values from fixed memory addresses at 56352 and 56348.
- `xor_checksum_over_table_entries`: Loads two words from offset 48 of the structure in a2 into d2 and d7, calls another routine to process them, then loops 256 times XORing successive longwords from the table into an accumulator.
- `frag_and_asl_or_rts`: Short code fragment that masks d2 with d5, then masks d7 with d5, then shifts d2 left by 1, then merges d7 into d2, then returns.
- `process_masked_longword_2`: Combines a longword with a mask using exclusive or and addition, shifts the result, sets bit thirty-one, masks it back, ORs in the masked value, then clears bit thirty-one if bit zero of the preceding byte is set before storing the result through a0.
- `init_structured_state`: Waits until a status byte at a6 plus two has bit six clear, then stores a series of longwords and words into a structure, adjusting pointers by a computed offset and storing different constant pairs depending on which branch is taken, then returns.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 589824-590336 (code never loaded by a reference run)

- `copy_structure_fields_across_records`: Loops over a count in d0, reading a signed byte at offset 62 of each record pointed to by a0.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 597504-602112 (code never loaded by a reference run)

- `mask_interrupt_request_2_2`: Pushes d0, masks the interrupt request register with the decimal seven eight zero and stores the result into the interrupt enable register, then restores d0 and returns via the return from exception instruction.
- `invoke_routines_clear_bit`: Invokes two routines, clears a global long, copies a global word, calls two routines with configured values, invokes another routine, and clears a bit in a global word.
- `copy_structured_data_loop`: Calculates an offset using a global word and a table, then runs a loop that copies blocks of eight longwords from a source table to a destination address derived from a global pointer.
- `copy_data_with_pointer_increment`: Calculates a destination address using a global word and a table, then runs a loop that copies eight longwords from a source table to that destination, incrementing the source pointer by ten each iteration.
- `index_table_and_store_values`: Multiplies a global word by seventy-four to index a table, stores a byte and two divided values into global words, then derives and stores four related values before returning.
- `initialize_position_data`: Initializes position data by reading values from hardware registers and memory locations, performs arithmetic operations including multiplication and subtraction, and stores the results in a structure at offset 34 and 38.
- `store_computed_table_values`: Combines global values with multipliers, optionally masks two results, stores them into a table indexed by a global word, then restores a byte and returns.
- `frag_move_lea_mulu_adda_rts`: Short code fragment that copies a fixed memory address to d4, then loads the address of a fixed memory address into a0, then multiplies d4 by 74 (unsigned), then adds d4 to a0, then copies the memory at an offset from a0 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address (8 times in a row), then returns.
- `initialize_game_state`: Loads values from global variables at offsets 65500, 65502, and 65504 into a structure at a6, then calls several routines to set up the game state.
- `copy_custom_dma_addresses`: Saves registers, points a6 at the custom chip area, and copies three custom DMA addresses into a global structure before calling three helper routines and returning.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to the memory at an offset from a6 (2 times in a row), then returns.
- `update_game_state`: Reads a global word variable, stores it in another global location, then uses the value as an index to access a table and copy two words from the table entry to a structure.
- `load_region_and_init_expansion`: Reads a 16-bit index from a global variable, uses it to select a block from a table, copies two words from that block into the structure in a6 at offsets 32 and 34, then calls two routines unless a global word equals three.
- `dispatch_tile_regions`: Loads a word from a global variable into d0 and returns immediately when that value equals one, otherwise loads a structure base into a6 and calls a sequence of twenty-three routines in order.
- `load_and_store_value`: Loads a word value from memory location a fixed address, clears another memory location, performs conditional logic based on the loaded value, and stores a computed result in memory location 65260.
- `load_clamped_byte`: Reads a global 16-bit value, clears its second word and branches away when the low byte is negative, otherwise it stores zero there.
- `copy_video_data`: Saves registers d7, a0, and a1 to the stack, loads a fixed address into a0, sets up another address in a1, reads a word from a fixed location, copies that many words from a0 to a1, then calls another routine before restoring saved registers and returning.
- `clear_video_registers`: Writes zero values to multiple video-related hardware registers and clears a global variable, then calls another routine through a function pointer before returning.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address (2 times in a row), then returns.
- `frag_move_movea_jsr_rts`: Short code fragment that copies a0 to the stack, then copies a fixed memory address to a0, then calls the routine whose address is in a0, then copies the top of the stack to a0, then returns.
- `calculate_division_result`: Performs unsigned division operations on word-sized values from memory locations and stores results to specific addresses, with conditional logic based on register values.
- `frag_move_sub_bpl_clr_ext_divu_rts`: Short code fragment that copies a fixed memory address to d0, then subtracts a fixed memory address from d0, then branches if the last result was not negative, then clears d0, then sign-extends d0, then divides d0 by 5 (unsigned), then copies d0 to a fixed memory address, then returns.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 608256-613376 (code never loaded by a reference run)

- `frag_move_lea_asr_andi_rts`: Short code fragment that copies 800 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then shifts d0 right by 4, then masks d0 with 15, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `calculate_and_store_result`: Performs division on data from global variables, applies several arithmetic operations including bit shifts and additions, calls another routine to clear negative values, and stores a final computed value into a global word variable.
- `validate_and_compute_values`: Tests if a global word is non-negative, and if so, writes seven to one global byte and four thousand to another global word.
- `update_counter_and_flags`: Updates a counter value based on comparisons and sets a specific bit in a global variable when certain conditions are met.
- `compute_scaled_offset`: Subtracts a constant from a global word, multiplies the result by a value from another global word, performs a swap and multiplication, and stores the final result in a global word if the intermediate value is non-negative.
- `frag_move_rts_9`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `calculate_and_store_values`: Performs arithmetic operations on a source value and stores multiple calculated results at different memory locations.
- `compute_grid_differences`: Initializes grid data, calculates a scaled index from a byte in a structure, and computes absolute differences between two values to store them in a structure at offsets 34 and 38.
- `compute_absolute_differences`: Computes the absolute differences of two structure words, stores scaled and shifted values into a global block, and calls a routine using a pointer from a register.
- `modify_global_values`: Tests a global word, clears a global word if zero, otherwise loads two words from a table, modifies them by adding constants and masking, and branches.
- `frag_move_jsr_rts`: Short code fragment that copies 0 to d0, then copies 0 to d1, then copies 65535 to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine, then copies 65535 to a fixed memory address, then copies 61462 to a fixed memory address, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then returns.
- `initialize_grid_data`: Initializes grid data structures by setting up pointers and writing zero or negative one values to arrays of words and longs in a loop structure.
- `clamp_pack_nibbles`: Loops fifteen times, clamping each nibble of a source word below an input value to zero and packing the results into a destination word.
- `process_grid_coordinates`: Processes grid coordinates by calculating offsets, performing arithmetic operations on word values, and storing results to memory locations with conditional branching based on register states.
- `adjust_nibbles_loop`: Loops fifteen times, splitting each source word into four nibbles and each destination word into four nibbles, adjusting each destination nibble by the signed difference of the matching source nibble, then recombining the adjusted nibbles and storing the result before resetting the destination table.
- `frag_tst_bpl_clr_rts_cmp_move`: Short code fragment that tests d0, then branches if the last result was not negative, then clears d0, then returns, then compares d0 with d1, then branches if the last result was not negative, then returns, then copies d1 to d0, then returns.
- `frag_cmp_bpl_rts`: Short code fragment that compares d0 with d1, then branches if the last result was not negative, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `frag_cmp_blt_move_bra_neg_bgt_rts`: Short code fragment that compares d0 with d1, then branches if the comparison was less, then copies d1 to d0, then jumps to another point in the code, then negates d1, then compares d0 with d1, then branches if the comparison was greater, then copies d1 to d0, then negates d1, then returns.
- `frag_neg_cmp_bgt_move_rts`: Short code fragment that negates d1, then compares d0 with d1, then branches if the comparison was greater, then copies d1 to d0, then negates d1, then returns.
- `frag_cmp_blt_move_bra`: Short code fragment that compares d0 with d1, then branches if the comparison was less, then copies d1 to d0, then jumps to another point in the code.
- `frag_swap_cmp_bgt_move_rts`: Short code fragment that swaps the halves of d1, then compares d0 with d1, then branches if the comparison was greater, then copies d1 to d0, then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_move_rts_4`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_move_rts_5`: Short code fragment that copies 0 to a fixed memory address, then copies 16384 to a fixed memory address, then returns.
- `update_position_values`: Updates position-related values in memory by performing division operations on long integers from specific addresses and storing the results back to those same locations.
- `load_pair_from_table`: Reads a 10-bit index from a global variable, uses it to select a pair of words from a table, and stores that pair at offsets 34 and 36 of the structure, then returns.
- `load_pair_from_table_b`: Reads a 10-bit index from a global variable, uses it to select a pair of words from a table, and stores that pair at offsets 38 and 40 of the structure, then returns.
- `scale_and_accumulate_with_bounds`: Loads two words from a table using a masked index, multiplies them by a global factor, and adds the results to two global accumulators if the results fall within a specific range.
- `frag_clr_movem_rts`: Short code fragment that clears a fixed memory address, then restores saved registers from the stack, then returns.
- `scale_table_pair`: Reads a pair of words from a table selected by a 10-bit index, multiplies each by a shared factor, and returns the two scaled values as a 32-bit result.
- `accumulate_scaled_values_minus`: Indexes a table using a value reduced by 256 and masked, loads two words, scales both by 32, and adds them to two global accumulators before returning.
- `accumulate_scaled_values_plus`: Indexes a table using a value increased by 256 and masked, loads two words, scales both by 32, and adds them to two global accumulators before returning.
- `interpolate_table_values_3`: Loads a pointer from a global variable and three words from other global variables, then checks a global word; if it is zero and a comparison between two of the words passes, it performs arithmetic on one word and loads three words from the table pointed to by a0.
- `frag_sub_neg_move_bra`: Short code fragment that subtracts d2 from d0, then negates d0, then copies the memory at an offset from a0 to d3, then copies the memory at a0 to d4, then copies the memory at an offset from a0 to d5, then jumps to another point in the code.
- `interpolate_table_values_2`: Calculates the difference between three words, and if the result is negative, performs arithmetic on d0 and d1 using values from a table before branching.
- `interpolate_table_values`: Reads three words from a table, computes weighted differences of the second and third against the first, and stores the interpolated result at offset 12 of that global table.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 619520-624640 (code never loaded by a reference run)

- `store_word_return_or_byte`: Stores a word argument into a state word and returns the low byte of its input with the high seven bits forced on.
- `search_and_update_table`: Checks if a global variable equals 4 and is non-negative, then iterates through a table to find a match for a specific value; if found and certain bounds are met, it updates two global variables and a third value at a fixed address.
- `frag_lea_dbra_movem_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loops back while counting down d6, then restores saved registers from the stack, then returns.
- `adjust_table_coordinates`: Reads a pair of coordinates from a structure, selects a pair of words from a table using an index, scales them, and stores the adjusted result at offsets 12 and 16 of that structure, then returns.
- `copy_words_forward`: Copies four 32-bit words from a source table at offset a fixed address into a destination table via a pointer from a global variable, advancing both pointers each iteration.
- `copy_words_backward`: Copies four 32-bit words from a source table via a pointer in a global variable into a destination table at offset a fixed address, advancing both pointers each iteration.
- `compute_and_store_table_indices`: Computes two 32-bit indices from global variables and stores them into a table, then stores two computed values back into that table.
- `process_input_sequence`: Calls another routine and checks a byte from a global word against specific constants, setting different global words to one if the byte is 'X' or 'M', and sets a global word to negative one while looping through calls to another routine if the byte is 'P'.
- `wait_for_byte_state`: Stores -1 into a global word at offset f926, then loops calling the clamping routine while a byte equals 80, then loops again while that byte differs from 80, and finally stores 0 into the global word before returning.
- `compute_division_round`: Stores the signed value from a global variable divided by four into another global variable at offset a fixed address, and writes the constant 4 into the global at offset a fixed address.
- `update_grid_state_logic`: Updates a grid state via another routine and performs several arithmetic operations involving multiplication and division to store scaled values into a structure in a6.
- `process_conditional_shift`: Writes -255 to offset e6 of a structure, copies a pointer from a global variable to offset e4 of the structure, and then performs conditional branches based on the sign and zero status of a value at a global address and a value loaded from another global address.
- `frag_neg_asr_beq_bra`: Short code fragment that negates d0, then shifts d0 right by 2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 0 to d0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 1 to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 2 to d0, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 3 to d0, then jumps to another point in the code.
- `calculate_scaled_index`: Writes 4 to offset ec of a structure, copies two words from a global table to offsets d2 and d4 of the structure, and then stores a value derived from a global variable and a bitwise operation into offset d6 of the structure.
- `update_scaled_coordinates`: Reads two shorts from a table indexed by a masked global value, multiplies them by a global factor, and adds the resulting long values to two global variables if they fall within a specific range.
- `frag_clr_movem_rts_2`: Short code fragment that clears a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_move_neg_asr_tst_bne_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then negates d1, then shifts d1 right by 2, then copies d1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then copies 0 to d2, then jumps to another point in the code.
- `adjust_coordinate_value`: Adjusts a coordinate value by subtracting a constant, adding another value, and applying conditional logic to ensure the result stays within valid bounds before storing it back.
- `update_coordinate_system_2`: Updates coordinate system values by performing multiplication and addition operations on position components, then applies boundary checks to ensure results stay within specified limits.
- `update_coordinate_system`: Initializes coordinate system parameters, performs division operations on position values, updates memory locations with calculated results, and manages hardware register states.
- `process_and_dispatch`: Returns immediately when a global flag is set, otherwise clears a global buffer, divides two global coordinates by a doubled divisor to update indices and offsets, stores the quotients and remainders, sets a flag, and calls a series of routines while swapping a global pointer.
- `copy_struct_blocks_check`: Increments a counter in a structure, copies blocks from a source table to a destination table, then indexes a byte table and calls a routine when a stored word equals four and a table byte is below five.
- `compute_vector_operations`: Saves all registers to the stack, loads data from fixed memory locations into a6, reads word values from offsets 16e2a and 16e2c, shifts them right by 5 bits each, calls another routine with those values, then calls two more routines with addresses loaded from fixed memory locations before setting a global variable and calling another routine.
- `compute_vector_determinant`: Computes vector determinants using multiplication and subtraction operations on word-sized values, with conditional logic that may return early or set flags based on sign comparisons.
- `handle_collision_detection`: Handles collision detection by performing arithmetic operations on coordinates, checking bit states, and setting flags in memory locations while managing pointer offsets and conditional branches.
- `frag_move_movem_rts_2`: Short code fragment that copies a0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `filter_and_store_bytes`: Reads a byte from a pointer in a1, checks if it is within a specific range, and if so, performs a bitwise AND with a constant before storing the result at the address in a0.
- `frag_move_movem_rts_3`: Short code fragment that copies a0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_move_movea_rts`: Short code fragment that copies a0 to the stack, then copies a fixed memory address to a0, then copies 32 to the memory at a0 (advancing a0), then copies a0 to a fixed memory address, then copies the top of the stack to a0, then returns.
- `frag_move_movea_rts_2`: Short code fragment that copies a0 to the stack, then copies a fixed memory address to a0, then copies 0 to the memory at a0, then copies an address to a fixed memory address, then copies the top of the stack to a0, then returns.
- `process_coordinate_transform`: Processes coordinate transformations by performing multiplication and division operations on word values from memory, storing intermediate results to specific addresses with complex conditional logic.
- `fill_table_with_values`: Fills a table with specific 16-bit values arranged in a pattern of zeros and ones across multiple memory locations.
- `fill_interleaved_tables_2_2`: Calculates a memory range based on a global variable and populates four tables spaced 8000 words apart with alternating values from two registers.
- `fill_interleaved_tables_2`: Sets up four destination pointers spaced 8000 words apart and enters a loop that writes values from two registers into these four tables, alternating between the two values, for a specified number of iterations.
- `fill_interleaved_tables`: It fills four interleaved tables with values from d0 and d1, advancing each table by 8000 words per iteration, looping eight times, then restores the caller's registers and returns.
- `update_grid_state`: Updates grid state information by performing arithmetic operations on coordinates, checking bounds conditions, and managing pointer values while handling conditional branches based on register states.
- `compute_scaled_table_values`: Reads two shorts from a table indexed by a masked global value, stores shifted and scaled products of those values into several fields of a structure, copies two other values into another routine's storage, and divides them by a global divisor.
- `compute_division_table`: Divides two global words by a divisor and stores their quotients and remainders in a structure, then combines several other global values into three more fields.
- `transform_coordinate_table`: Iterates through a table to perform complex fixed-point coordinate transformations, involving multiplications, swaps, and divisions to calculate new positions and status bits, then stores the results into a destination structure.
- `frag_cmp_ble_bset_bge_bra`: Short code fragment that compares d3 with a location in the code, then branches if the comparison was less or equal, then sets bit 1 of d6, then compares d4 with a location in the code, then branches if the comparison was greater or equal, then sets bit 2 of d6, then jumps to another point in the code.
- `frag_cmp_ble_bset_movem_lea_move_addq_b`: Short code fragment that compares d4 with a location in the code, then branches if the comparison was less or equal, then sets bit 3 of d6, then copies several registers to or from memory, then loads the address of the memory at an offset from a3 into a3, then copies a2 to the memory at an offset from a5, then adds 8 to a2, then jumps to another point in the code.
- `frag_move_subq_bne_movea_rts`: Short code fragment that copies 65535 to the memory at an offset from a5, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies the top of the stack to a6, then returns.
- `process_coordinate_transformations`: Checks a global flag and, if set, enters a loop that performs complex fixed-point coordinate transformations and scaling on a series of data structures.
- `frag_cmp_ble_bset_bge_bra_2`: Short code fragment that compares d3 with a location in the code, then branches if the comparison was less or equal, then sets bit 1 of d6, then compares d4 with a location in the code, then branches if the comparison was greater or equal, then sets bit 2 of d6, then jumps to another point in the code.
- `branch_and_set_bit`: Compares a word at a PC-relative offset with d4, then branches if less than or equal; otherwise it sets bit 3 of d6, restores registers d3-d6 from a stack pointer in a3, updates a3, writes a word from a2 to an offset from a5, increments a2, and branches to another routine.
- `frag_move_subq_bne_movea_rts_2`: Short code fragment that copies 65535 to the memory at an offset from a5, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies the top of the stack to a6, then returns.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 642048-647168 (code never loaded by a reference run)

- `project_point_with_clip_flags`: Divides the x and y offsets by depth to get screen coordinates, stores the point and its depth, and sets outcode bits against a bounds rectangle.
- `perform_intersection_check_2`: Calculates differences between coordinates, performs division and multiplication operations on these values, and checks if the results fall within specific bounds before storing projected point coordinates and clip flags.
- `frag_cmp_ble_bset_bge_bra_3`: Short code fragment that compares d3 with a location in the code, then branches if the comparison was less or equal, then sets bit 1 of d6, then compares d4 with a location in the code, then branches if the comparison was greater or equal, then sets bit 2 of d6, then jumps to another point in the code.
- `frag_cmp_ble_bset_move_addq_rts`: Short code fragment that compares d4 with a location in the code, then branches if the comparison was less or equal, then sets bit 3 of d6, then copies a location in the code to d7, then copies d3 to an indexed entry from a3, then copies d4 to an indexed entry from a3, then copies 1 to an indexed entry from a3, then copies d6 to an indexed entry from a3, then adds 8 to a fixed memory address, then returns.
- `tiny_cmp_rts`: Small routine of 2 instructions that compares d0 with d0, then returns.
- `append_projected_vertex_to_buffer`: Checks if a vertex is already processed and, if not, performs intersection checks on coordinate pairs to determine a destination index.
- `frag_move_bpl_bra`: Short code fragment that copies the memory at an offset from a5 to d1, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 37008 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `update_intersection_buffer_data_2`: Calls another routine and, if the result is not zero, writes a 16-bit value from a structure offset to a destination buffer at an offset determined by a second value, then writes a 16-bit value and a 32-bit constant to subsequent offsets in that buffer, updates two offsets in the source structure with the index, increments a global pointer by eight, and branches to another location.
- `update_vertex_buffer_from_intersection_2`: Performs intersection checks on coordinate pairs and, if successful, writes two 16-bit values and a 32-bit constant to a destination buffer at an offset from a2.
- `frag_move_bpl_bra_2`: Short code fragment that copies the memory at an offset from a5 to d1, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 37008 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `update_intersection_buffer_and_increment`: Calls another routine and, if the result is not zero, writes a 16-bit value, a 16-bit value from a global variable, and a 32-bit constant to a destination buffer at an offset determined by a second 16-bit value from a global variable, then updates two global variables and increments a pointer in a global variable by 8 before branching to another location.
- `update_vertex_buffer_from_intersection`: Checks for intersections and, if successful, writes two 16-bit values and a 32-bit constant to a destination buffer at an offset from a2, then updates several fields in the structure pointed to by a5 and increments a global variable by 8.
- `frag_move_bpl_bra_3`: Short code fragment that copies the memory at an offset from a5 to d1, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 37008 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `update_intersection_buffer_data`: Calls another routine and, if the result is not zero, writes a 16-bit value from a structure offset to a destination buffer at an offset determined by a second value from the structure, then writes a 16-bit value and a 32-bit constant to subsequent offsets in that buffer, updates two values in the structure, increments a global pointer, and jumps to another routine.
- `update_vertex_list_from_intersection_2`: Calls another routine to check for intersections and, if successful, writes two 16-bit values and a 32-bit constant to a destination buffer at an offset determined by a projected point index, then updates two tracking indices in a structure and increments a global counter by 8.
- `frag_move_bpl_bra_4`: Short code fragment that copies the memory at an offset from a5 to d1, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies 37008 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `process_intersection_result`: Calls another routine and, if the result is not zero, writes a 16-bit value and two subsequent values (a 16-bit value and a 32-bit constant) to a destination buffer using an offset, then updates two fields in a structure and increments a global pointer.
- `update_vertex_list_from_intersection`: Checks for intersections using another routine and, if successful, writes two 16-bit values and a 32-bit constant to a destination buffer pointed to by a2, then updates several fields in the structure in a5 and increments a global variable by 8.
- `frag_move_bpl_bra_5`: Short code fragment that copies the memory at an offset from a5 to d1, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies 37008 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `update_structure_field_via_offset`: Loads two words from a structure in a5, calls another routine, and if the result is zero, writes a word to a memory location pointed to by a2, updates two fields in the structure in a5, increments a global word, and jumps to another routine.
- `update_structure_from_offsets_30_and_350`: Loads two words from offsets 30 and 350 of a structure in a5 into d6 and d7, calls another routine, and if the result is zero, writes a word from d6 to a2 at an offset determined by d6, then writes d7 and a 32-bit constant to the following offsets, updates two values in the structure in a5, increments a global pointer by 8, and branches to another routine.
- `update_structure_from_offsets_16_and_336`: Checks if a word at offset 6 of a structure in a5 is non-zero, otherwise loads words from offsets 16 and 336 of a5 into d0 and d1, and if both are non-negative, writes d0 and d1 and a 32-bit constant to a2 at an offset determined by a constant, updates two values in the structure in a5, increments a global pointer by 8, and branches to another routine.
- `frag_move_bpl_bra_6`: Short code fragment that copies the memory at an offset from a5 to d1, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies 37008 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `update_structure_from_offsets_30_and_382`: Loads words from offsets 30 and 382 of a structure in a5 into d7 and d6, calls another routine, and if the result is zero, writes d7 and a word from offset 336 of a5 to a2 at an offset determined by d6, then writes a 32-bit constant to the following offset, updates two values in the structure in a5, increments a global pointer by 8, and branches to another routine.
- `update_structure_and_pointer`: Loads two words from offsets 30 and 350 from a5 into d6 and d7, calls another routine, and if the result is zero, writes a word from d6 to an offset from a2, writes d7 to offset 2 from that same location, writes a longword of all ones to offset 4 from that location, updates two values in a5, increments a global pointer, and returns.
- `project_multiple_points`: Tests several offsets in a5 and, if the value is zero, writes a word from a5, a word from a specific offset in a5, and a longword of all ones to a location indexed by a2 and a value from a5, then updates a corresponding global variable and increments a global pointer; this process repeats for up to five different offsets in a5.
- `frag_tst_bne_move_addq_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then copies a location in the code to d7, then copies the memory at an offset from a5 to an indexed entry from a2 (2 times in a row), then copies an address to an indexed entry from a2, then copies d7 to the memory at an offset from a5 (2 times in a row), then adds 8 to a fixed memory address, then returns.
- `frag_tst_bne_move_rts_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a5 to a fixed memory address (6 times in a row), then returns.
- `frag_move_rts_10`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address (6 times in a row), then returns.
- `increment_counter_on_negative`: Loads three words from a table in a3 using indices in d4, d5, and d6, calculates the difference between the words at offset 0 and offset 2 for the first two indices, and calculates the difference between the words at offset 2 and offset 0 for the third index, then calls another routine and increments a global counter if the first difference is negative.
- `compare_table_indexed_differences_and`: Reads two 16-bit values from a table in a3 indexed by offsets from a global, computes the difference of their values at offset 2, calls perform_intersection_check, and increments a 16-bit global variable if the result of the subtraction is negative.
- `perform_intersection_check`: Performs intersection checks between geometric objects by calculating differences, performing multiplication and division operations, and setting flags in memory locations with complex conditional logic.
- `compute_product_difference`: It multiplies the 16-bit value in d0 by the 16-bit value in d3, multiplies the 16-bit value in d1 by the 16-bit value in d2, subtracts the second product from the first, and returns the 32-bit result in d3.
- `calculate_xor_difference`: Loads two indices from a table in a2 using a value from a4, retrieves four words from a3 using those indices, subtracts two constants from the first and third words, negates the second and fourth words, and performs a series of XOR operations to determine a value in d5, then branches based on the sign of d4.
- `frag_muls_sub_bpl_move_rts`: Short code fragment that multiplies d3 by d0 (signed), then multiplies d2 by d1 (signed), then subtracts d2 from d3, then branches if the last result was not negative, then copies 36736 to d4, then copies d4 to the memory at a4, then returns.
- `frag_move_rts_11`: Short code fragment that copies 32911 to d4, then copies d4 to the memory at a4, then returns.
- `copy_indexed_word_sequence`: Copies four words from a global variable into the auto-incrementing structure pointed to by a6, then stores two words from a table indexed by that value into a structure in a3, repeating the sequence four times before incrementing the global variable by 32 and returning.
- `interpolate_and_update_status_flags`: Performs linear interpolation between two coordinate pairs to calculate a new value based on a target constant, then updates status flags in a table and a global variable based on comparison results.
- `update_clipping_and_scaling_2_2`: Performs linear interpolation and scaling for three different coordinate sets based on threshold comparisons, updating status flags and global counters with the resulting values.
- `update_clipping_and_scaling_2`: Updates status flags and global counters based on comparisons of a value against two threshold constants, then performs a scaled calculation using multiplication and division to update a second set of status flags and counters.
- `update_clipping_and_scaling`: Updates global counters and status flags based on a comparison of a value against two threshold constants, then performs a scaled calculation using multiplication and division to update another set of global values and status flags.
- `update_clip_and_points`: Sets a global word to 12, increments a global word, stores d7 and a constant into global locations, sets bit 0 or 1 of d3 based on comparisons of d7 against global values, and if a condition is met, copies a longword from a3 to a location in a2 and clears a word at offset 6 of that location, then updates a global pointer.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d5 to d4, then returns.
- `setup_and_call_region_routines`: Calls a routine, stores four constants into four global words, calls two more routines, loads four base pointers from global variables into a0-a3, and then calls three additional routines before returning.
- `clear_large_block`: Pushes registers onto the stack, resolves a base pointer from a global and adds 16384, then uses a loop controlled by a counter set to 63 to clear 64 consecutive blocks of 34 zeroed words each and advance the pointer by 64 words per iteration, and finally restores the registers and returns.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 657408-658432 (code never loaded by a reference run)

- `copy_indexed_table_pair`: Masks the input word into an even index, then copies two 16-bit entries from two constant tables into fixed destination words.
- `compute_rotated_vector_components`: Loads two vectors and a rotation matrix from global variables, multiplies and shifts them to compute two rotated components, adds the original scaled values and stores the results in two global variables.
- `normalize_and_calculate_scaled_offset`: Divides two 16-bit values by a third value to obtain normalized quotients, then uses these quotients to calculate a scaled memory offset into a structure pointed to by a pointer in a global variable.
- `frag_sub_neg_move_bra_2`: Short code fragment that subtracts d2 from d0, then negates d0, then copies the memory at an offset from a0 to d3, then copies the memory at a0 to d4, then copies the memory at an offset from a0 to d5, then jumps to another point in the code.
- `calculate_scaled_index_offset`: Calculates a value by adding two 16-bit words and subtracting a third, then either performs arithmetic to negate the difference between the first and third values and the second and third values before loading three 16-bit words from offsets 4, 492, and 496 of a structure in a0, or it simply loads a 16-bit word from offset 492 of the structure in a0 into d3; otherwise it branches to another routine.
- `compute_scaled_index`: Reads three 16-bit values from consecutive and earlier offsets of the structure pointed to by a0, scales them by the words in d0, d1 and d2, combines them, divides by d2, and stores the resulting 16-bit value into the global variable at offset 47960.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 687104-692224 (code never loaded by a reference run)

- `copy_and_dispatch_stream`: Loops over a source buffer, copying pairs of bytes to a destination and to offset 160 of that destination, then dispatches to different routines based on masked nibbles of consecutive source bytes, incrementing a counter and advancing both pointers each pass until the counter reaches a global word.
- `apply_coordinate_offsets`: Applies word offsets to pointer registers, stores byte values to memory locations, reads bytes from a buffer with specific offsets, performs bitwise operations on them, and conditionally calls other routines based on comparison results.
- `process_byte_operations_2`: Increments two pointers, stores bytes from registers to memory locations, reads a byte from a buffer, performs bitwise operations on it, and conditionally calls other routines based on comparison results.
- `process_byte_values`: Processes byte values from memory using bitwise operations, compares results against thresholds, and calls other routines based on condition.
- `process_byte_operations`: Reads bytes from memory locations pointed to by a0 and a1, performs bitwise operations on them, and conditionally calls other routines based on comparison results.
- `store_byte_values`: Stores byte values from registers to specific memory locations relative to a pointer, reads a byte from another buffer, performs bitwise operations on it, and conditionally calls other routines based on comparison results.
- `handle_bit_operations_3`: Processes byte values from memory using bitwise operations, compares results against thresholds, and calls other routines based on conditional branches to handle different bit patterns.
- `process_byte_values_2`: Reads bytes from a buffer using offsets, performs bitwise operations on them, and conditionally calls other routines based on comparison results.
- `process_byte_data`: Increments two pointers, stores byte values from registers at specific memory locations, reads a byte from a pointer with offset, performs bit operations and comparisons to determine conditional execution paths.
- `handle_bit_operations_2`: Processes byte values from memory using bitwise operations, compares results against thresholds, and calls other routines based on conditional checks to update state information.
- `process_byte_data_2`: Processes byte values from memory using bitwise operations, compares results against thresholds, and calls other routines based on conditional branches to handle different data paths.
- `handle_byte_data`: Increments two pointers, stores byte values from registers at specific memory locations, reads a byte from a pointer with offset, and performs bit operations with comparisons.
- `handle_bit_operations`: Decrements two pointers, stores byte values from registers at specific memory locations, reads a byte from a pointer with offset, performs bit operations and comparisons to determine conditional execution paths.
- `initialize_coordinate_loop`: Initializes pointers and word registers from global variables, clears a byte value at a specific memory location, and calls another routine while incrementing a counter.
- `process_directional_bytes`: Reads byte values from a buffer, performs bitwise operations on them, and conditionally calls other routines based on comparison results.
- `loop_coordinate_processing`: Clears a word register, processes byte values with bit operations, performs comparisons, and calls multiple routines while incrementing pointers in a loop until a threshold is reached.
- `process_coordinate_processing`: Decrements two pointers, stores byte values from registers at specific memory locations, reads bytes from pointers with bit operations and comparisons to determine processing paths.
- `process_direction_data_3`: Increments two pointers, stores byte values from registers at specific memory locations, reads a byte from a pointer, and performs bit operations with comparisons.
- `handle_coordinate_validation`: Processes coordinate data by performing bitwise operations on byte values, compares results against thresholds, and calls other routines based on conditional branches to validate coordinate states.
- `process_coordinate_data`: Adds word values to two pointers, stores byte values from registers at specific memory locations, reads bytes from pointers with bit operations and comparisons to determine conditional execution paths.
- `process_coordinate_data_3`: Increments a pointer, stores byte values from registers at specific memory locations, reads a byte from a pointer, and performs bit operations with comparisons.
- `handle_coordinate_processing`: Decrements two pointers, stores byte values from registers at specific memory locations, reads bytes from pointers with bit operations and comparisons to determine conditional execution paths.
- `handle_direction_data`: Processes directional information by performing bit operations on byte values, compares results against thresholds, and calls other routines based on conditional branches to handle different direction states.
- `update_coordinate_pointers`: Increments two pointers, stores byte values from registers at specific memory locations, and performs bit operations on byte values with comparisons.
- `process_direction_data`: Decrements a pointer, stores byte values from registers at specific memory locations, reads a byte from a pointer with offset, performs bit operations and comparisons to determine conditional execution paths.
- `process_directional_data`: Adds word values to a pointer, stores byte values from registers at specific memory locations, and performs bit operations on byte values with comparisons.
- `process_coordinate_data_2`: Handles coordinate transformations by performing bit operations on byte values, compares results against specific thresholds, and calls other routines to process the transformed data.
- `process_direction_data_2`: Processes directional information by performing bit operations on byte values, compares results against thresholds, and calls other routines to handle direction-specific calculations.
- `frag_movem_lea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 4999 to d0, then clears d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `process_grid_data`: Handles grid-based coordinate processing by calculating offsets into memory tables, reading values from specific locations, and storing computed results with various data transformations.
- `process_grid_elements`: Iterates through a table, checking if the absolute difference between two values and a third value is within a specific range, then calls another routine to calculate and store coordinates if the conditions are met.
- `frag_addq_bra`: Short code fragment that adds 8 to a0, then jumps to another point in the code.
- `frag_bsr_move_movem_rts`: Short code fragment that calls process_grid_data, then copies d7 to a fixed memory address, then restores saved registers from the stack, then returns.
- `calculate_and_store_coordinates_3`: Calculates coordinate values using division and multiplication operations, applies bounds checking to results, and stores calculated values into memory locations with specific offsets.
- `calculate_and_store_coordinates_2`: Performs coordinate transformations using division and multiplication operations, applies bounds checking to results, and stores calculated values in memory locations for later use.
- `decode_two_bytes`: Extracts the high byte of each input value in d0 and d1, subtracts 101 from the second byte of each, adds a different global variable to each result, and packs the two signed results into a 32-bit return value.
- `validate_and_store_loop`: Clears a global counter, then loops a number of times dividing two stored values by a divisor, storing the results, and if both lie within plus or minus nine it stores a computed word and a second value before returning.
- `calculate_and_store_coordinates`: Loads data from global memory locations, performs division operations on coordinates, applies bounds checking, calculates scaled values using multiplication, adds offsets, and stores results in memory with incrementing counters.
- `broadcast_value_loop`: Loops a number of times taken from a global variable, and each iteration computes a value from two inputs, then writes that value to three different locations in a structure, advances the pointer by sixteen, and finally restores the saved registers and returns.
- `compute_offset_address`: Calculates a memory address by shifting and scaling input values, then adds the result to a global pointer and returns the final address.
- `compute_table_index`: Computes an index value from two input parameters using bit shifts and arithmetic operations, then uses this index to access a table and updates another pointer.
- `set_table_entry`: Uses input values to calculate an offset into a table, then stores a byte value at that location in the table.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 709632-714752 (code never loaded by a reference run)

- `frag_move_addi_bsr_movea_bra`: Short code fragment that copies a fixed memory address to d6, then copies d6 to d7, then adds 16 to d7, then calls process_data_structure, then copies a fixed memory address to a2, then copies a fixed memory address to a3, then copies a fixed memory address to a4, then copies a fixed memory address to a5, then jumps to another point in the code.
- `frag_btst_bne_move_bra`: Short code fragment that tests bit d7 of d0, then branches if the last result was not zero, then copies d0 to the memory at a3 (advancing a3), then jumps to another point in the code.
- `update_linked_list_collision_data`: Traverses a linked list of entries to perform bitwise AND and OR operations on data retrieved from a table, then updates a global buffer with new 32-bit values and modifies the list pointers.
- `update_linked_list_table_entries`: Copies a 32-bit value from a global pointer into a destination buffer, increments the global pointer by 8, and updates two 16-bit fields within a structure at an offset determined by a register.
- `process_linked_list_and_update_table`: Iterates through a linked list of values, performing bitwise operations and XOR comparisons using data from a table, then updates a structure and a global pointer while calling another routine if a negative value is encountered.
- `frag_movea_bra_2`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a3, then jumps to another point in the code.
- `process_difference_table`: Clears bit 7 of a byte at an offset from a0 and d0, then enters a loop that compares two 16-bit values from a table, stores the XOR result and the index into a destination buffer, and updates a pointer from a global variable.
- `frag_movea_bra_3`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a4, then jumps to another point in the code.
- `mark_and_collect_indices`: Enters a loop that reads a 16-bit index, sets bit 7 of a byte at an offset from a0 and that index, and if the bit was not set, stores the index into a destination buffer, repeating until a negative index is read from a second table.
- `process_data_structure`: Processes data from multiple memory locations using bit manipulation and arithmetic operations, updating pointers and handling conditional logic based on comparison results.
- `frag_btst_bne_move_bra_2`: Short code fragment that tests bit d7 of d2, then branches if the last result was not zero, then copies d2 to the memory at a3 (advancing a3), then jumps to another point in the code.
- `update_entity_status`: Loads two words from a structure using offsets derived from registers d2 and d0, checks a bit in a word at offset 6, and if set, increments a pointer in a5, modifies a global variable, and calls another routine.
- `update_entity_structure`: Increments a value in a table, sets a bit in a global variable, and writes that variable to an offset in a structure, then calls another routine.
- `frag_movea_bra_bclr_move_bpl_rts`: Short code fragment that copies a fixed memory address to a5, then jumps to another point in the code, then clears bit 7 of an indexed entry from a0, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was not negative, then returns.
- `frag_bclr_move_bpl_rts`: Short code fragment that clears bit 7 of an indexed entry from a0, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was not negative, then returns.
- `calculate_vector_components`: Performs vector calculations involving multiple arithmetic operations including multiplication, division, and subtraction to compute components for geometric processing.
- `compute_line_intersection`: It loads three shorts from a0 plus offsets d1 and d0, computes an intersection point by multiply and divide, sets flag bits in d4 from the signs of the computed values, and writes two coordinates plus a repeated coordinate and flag word into the buffer at a1.
- `compute_line_intersection_2`: It loads three shorts from a0 plus offsets d1 and d0, computes an intersection point by multiply and divide, sets flag bits in d4 from the signs of the computed values, and writes two coordinates plus their negation and a flag word into the buffer at a1.
- `interpolate_line_segment`: It loads three shorts from a0 plus offsets d1 and d0, derives an interpolated value by multiply and divide, sets a flag bit in d4 from the sign of twice the value, and writes two coordinates plus a repeated coordinate and flag word into the buffer at a1.
- `interpolate_linear_path`: It loads three shorts from a0 plus offsets d1 and d0, derives an interpolated value by multiply and divide, and writes a coordinate plus its interpolated value and negation and a zero flag word into the buffer at a1.
- `compute_coordinate_values`: Calculates coordinate values using arithmetic operations on input parameters, with conditional logic determining which results to store in output locations.
- `adjust_vector_parameters`: Adjusts vector parameters through arithmetic operations and bit manipulation, then stores computed values based on comparison results.
- `process_geometric_data`: Processes geometric data using multiplication, division, and subtraction operations to compute new coordinate values for geometric transformations.
- `compute_vertex_attributes`: Computes vertex attributes by performing arithmetic operations on input parameters, with conditional logic determining which results to store based on comparisons.
- `compute_index_and_store_flags`: Reads two 16-bit values from a table indexed by d0 and d1, computes a divided-and-multiplied offset from a global at offset ffee, sets bit 2 of d4 if the result is below the global at fff2 and bit 3 if it is below the global at fff0, then writes four 16-bit words through a1.
- `compute_index_and_store_flags_2`: Reads two 16-bit values from a table indexed by d0 and d1, computes a divided-and-multiplied offset from a global at offset ffec, sets bit 2 of d4 if the result is below the global at fff2 and bit 3 if it is below the global at fff0, then writes four 16-bit words through a1.
- `compute_index_and_store_values`: Reads two 16-bit values from a table indexed by d0 and d1, computes a divided-and-multiplied offset from a global at offset fff2, and writes four 16-bit words through a1 with the computed value, the global value, the constant 1, and a cleared flag.
- `compute_index_and_store_values_2`: Reads two 16-bit values from a table indexed by d0 and d1, computes a divided-and-multiplied offset from a global at offset fff0, and writes four 16-bit words through a1 with the computed value, the global value, the constant 1, and a cleared flag.
- `frag_movem_lea_move_bsr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 29 to d0, then copies the memory at a0 (advancing a0) to a fixed memory address, then calls another routine, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `update_mesh_data`: Updates mesh data structures by processing multiple arrays of values, performing arithmetic calculations, and handling loop iterations for data manipulation.
- `frag_andi_move_cmp_beq_rts_ori`: Short code fragment that masks d2 with 65533, then masks d3 with 65533, then copies an indexed entry from a0 to d4, then compares d4 with an indexed entry from a0, then branches if the last result was zero, then compares d4 with an indexed entry from a0, then branches if the last result was zero, then returns, then merges 2 into d2, then returns.
- `tiny_ori_rts`: Small routine of 2 instructions that merges 2 into d2, then returns.
- `compute_vector_product`: Calculates a vector product using multiplication and addition operations, then performs sign checks and comparisons before returning.
- `frag_move_eor_bpl_tst_rts`: Short code fragment that copies d0 to d4, then exclusive-ors d3 into d4, then copies d1 to d5, then exclusive-ors d2 into d5, then exclusive-ors d4 into d5, then branches if the last result was not negative, then tests d4, then returns.
- `frag_muls_sub_tst_rts`: Short code fragment that multiplies d3 by d0 (signed), then multiplies d2 by d1 (signed), then subtracts d2 from d3, then tests d3, then returns.
- `process_table_entries`: Saves a word value to stack, reads table entries with indexed addressing, performs conditional checks on values, updates data structures through pointer arithmetic, and calls other routines for further processing.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movea_bra_4`: Short code fragment that copies a fixed memory address to a5, then jumps to another point in the code.
- `test_and_set_flag`: Loads a 16-bit value from a table, performs a series of moves and clears, and then tests a 16-bit value at an offset from a0 to conditionally set bit 0 of d4.
- `frag_bset_tst_bmi_bra`: Short code fragment that sets bit 1 of d4, then tests an indexed entry from a0, then branches if the last result was negative, then sets bit 2 of d4, then jumps to another point in the code.
- `check_conditions_and_call`: Sets bits 3 and 6 of d4, compares a 16-bit value from a table with d1, and if they are equal, checks d7 and d6 to potentially call another routine.
- `frag_bsr_move_bpl_rts`: Short code fragment that calls process_table_entries, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was not negative, then returns.
- `update_maximum_value`: Updates a maximum value in memory by performing division operations and comparing results with existing values.
- `populate_structure_from_table`: It stores the constant 16384 into the word at offset 16 of the structure pointed to by a0, then reads two words from a global table offset by a register-calculated amount and writes them plus their negation into several fields of that structure before restoring registers and returning.
- `fill_structure_data`: Copies data from a lookup table to a structure, setting specific offsets with values from the table and negating certain values.
- `initialize_structure_fields`: Initializes various fields in a structure by copying values from a lookup table and setting some to zero or negative values.
- `setup_structure_values`: Sets up specific fields in a structure with values from registers, negates one value, and initializes several other fields to zero.
- `perform_matrix_multiplication`: Executes a series of multiplication and addition operations on data from three pointers, storing results in a fourth pointer.
- `transform_vector_coordinates`: Transforms vector coordinates using multiplication and addition operations, then stores the results in memory with specific offsets.
- `calculate_transformed_values`: Calculates transformed values by performing multiplication and subtraction operations on data from two pointers, storing results in a third pointer.
- `compute_coordinate_transform`: Computes coordinate transformations using multiplication and addition/subtraction operations, storing results in memory with specific offsets.
- `frag_movem_move_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (4 times in a row), then copies the memory at a1 (advancing a1) to the memory at a1 (advancing a1), then restores saved registers from the stack, then returns.
- `transform_coordinate_data`: Saves register contents to stack, loads multiple values from global memory locations, negates specific values, performs multiplication operations with pointers, and calls other routines to compute transformed coordinates.
- `compute_transformed_values`: Saves register contents to stack, calculates a masked index value from global memory locations, performs arithmetic operations on values, and calls other routines to compute coordinate transformations with negated inputs.
- `update_pair_values`: Loads two 16-bit values from memory locations, combines them with another value from the stack, calls a transformation routine, and stores the results back to memory.
- `lookup_and_transform_values`: Performs a lookup operation on a table using a masked index, then calculates transformed values using multiplication and subtraction operations.
- `compute_scaled_product`: Computes a scaled product of two signed 16-bit values and stores the result in a 32-bit register, then performs bit manipulation operations on the result.
- `calculate_vector_magnitude`: Computes the magnitude of a vector using coordinate differences and performs division operations to scale the result.
- `compare_offset_ranges`: Subtracts two global values from two 32-bit values at offsets 6 and 10 of a5, takes the absolute value of the results, and returns 0 if both absolute differences are less than 5000, otherwise it returns via a branch.
- `return_constant`: Returns the constant 1 in d0 to the caller without any other effect.
- `calculate_and_store_scaled_values`: Subtracts two global values from two 32-bit values at offsets 6 and 10 of a5, multiplies the results, adds them, calls another routine, and then updates two global variables based on the result and a constant.
- `frag_move_rts_12`: Short code fragment that copies 600 to a fixed memory address, then copies d1 to a fixed memory address, then returns.
- `process_vector_scaling`: Copies two words from a table to global variables, calculates a vector magnitude, and computes a scaled product.
- `increment_global_and_scale_structure`: Increments a global word, reads two 16-bit values from a global location, and if a register is not negative, negates one of the values and calls compute_scaled_product; it then stores two values into a structure at offsets 36 and 38 and calls calculate_vector_components_2 before returning.
- `calculate_vector_components_2`: Performs multiplication and addition operations on coordinate values, applies conditional logic based on comparison results, and handles vector calculations with scaling and bounds checking.
- `compare_absolute_differences`: Calculates the absolute difference between two pairs of values from a structure, compares them against a global variable, and returns zero if both differences are less than the global variable, otherwise it returns one.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `calculate_scaled_magnitude`: Checks a global variable, calculates a vector magnitude, and performs a series of multiplications and swaps to compute a value.
- `scale_and_store_products`: Multiplies two input values by a constant, shifts both products right, and stores the results into two global words before returning.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address (2 times in a row), then returns.
- `subtract_hardware_offsets`: Reads two 32-bit values from hardware registers, subtracts them from the 32-bit values at offsets 6, 10, 28, and 32 of the structure in a5, and returns.
- `frag_movem_move_add_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then adds d0 to the memory at an offset from a5, then adds d1 to the memory at an offset from a5, then adds d0 to the memory at an offset from a5, then adds d1 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `call_for_each_hardware_register`: Saves a register, loads four different hardware register addresses into a register in turn, calls a routine with each, restores the saved register, and returns.
- `call_for_each_hardware_register_2`: Saves a register, loads four different hardware register addresses into a register in turn, calls a routine with each, restores the saved register, and returns.

### Midwinter (1990)(MicroProse)(Fr)[cr PDX].adf bytes 720896-726016 (code never loaded by a reference run)

- `compute_weighted_table_adjustment`: Multiplies two input words, combines the product with a state word using the result of an unnamed routine, and selects an additive adjustment from five table-keyed branches.
- `process_structured_updates`: Checks a global variable and a value at offset 38 of a structure, then performs a series of calculations involving multiple calls to other routines and updates several global variables and structure members at offsets 6, 10, 36, 38, and 40.
- `frag_move_movea_rts_3`: Short code fragment that copies 0 to a fixed memory address, then copies the top of the stack to a5, then returns.
- `store_clamped_difference`: Computes the larger of the absolute differences between two 32-bit values read from offset 6 and offset 10 of the structure in a5, scales it right by one bit, subtracts it from 45, clamps the result to zero when negative, and stores the byte at absolute address 58041.
- `copy_structure_fields`: Sets bits 6 and 7 of two hardware registers, zeroes a byte at offset 26 of the structure in a5, and copies three fields from a source structure into offsets 6, 10, and 24 of the destination structure before returning.
- `store_clamped_difference_byte`: Computes the larger of the absolute differences between two 32-bit values read from offset 6 and offset 10 of the structure in a5, scales it right by one bit, subtracts it from 32, clamps the result to zero when negative, and stores the byte at absolute address 58033.
- `lookup_even_index_table_word`: Masks the input word to an even index and returns the 16-bit entry of a constant table at that index.
- `interpolate_and_store_values`: Reads a value, stores a table entry at offset 36, then splits the value into three fields and combines them with other registers to compute two quotients that are added to base values and stored at offsets 266 through 272 before calling a final routine.
