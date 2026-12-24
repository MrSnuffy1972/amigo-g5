# Game 1988 (midwinter (1990)(microprose)(de)[cr supplex]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01988). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (904464 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 24 of 24 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 285 of 285 named (0 author symbols), 285 of 285 described (58 by rule, 98 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 285 of 285 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 95744 bytes, 228 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6414 of 6523 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 25694 |
| data | 646694 |
| padding | 140 |
| unused | 231936 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf:bootblock | 1 | 192 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 412 | 23 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 243 | 23 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 11264-16384 (code never loaded by a reference run) | 1 | 1125 | 7 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 247808-252928 (code never loaded by a reference run) | 1 | 0 | 0 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 259072-264192 (code never loaded by a reference run) | 1 | 0 | 0 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 270336-275456 (code never loaded by a reference run) | 1 | 0 | 0 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 461824-466944 (code never loaded by a reference run) | 1 | 0 | 0 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 473088-478208 (code never loaded by a reference run) | 1 | 116 | 6 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 484352-489472 (code never loaded by a reference run) | 1 | 100 | 8 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 495616-500736 (code never loaded by a reference run) | 1 | 179 | 4 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 506880-510464 (code never loaded by a reference run) | 1 | 37 | 3 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 529408-534528 (code never loaded by a reference run) | 1 | 451 | 22 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 574464-579584 (code never loaded by a reference run) | 1 | 39 | 6 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 585728-590336 (code never loaded by a reference run) | 1 | 99 | 3 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 597504-602112 (code never loaded by a reference run) | 1 | 78 | 4 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 608256-613376 (code never loaded by a reference run) | 1 | 335 | 29 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 619520-624640 (code never loaded by a reference run) | 1 | 224 | 9 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 642048-647168 (code never loaded by a reference run) | 1 | 148 | 8 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 657408-658432 (code never loaded by a reference run) | 1 | 182 | 6 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 687104-692224 (code never loaded by a reference run) | 1 | 878 | 42 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 709632-714752 (code never loaded by a reference run) | 1 | 1302 | 67 |
| Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 720896-726016 (code never loaded by a reference run) | 1 | 378 | 4 |

## Cases handled

- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: custom-format (non-DOS) disk, 1305 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 225 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 55 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 11264-16384 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 247808-252928 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 259072-264192 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 270336-275456 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 461824-466944 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 473088-478208 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 484352-489472 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 495616-500736 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 506880-510464 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 529408-534528 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 574464-579584 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 585728-590336 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 597504-602112 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 608256-613376 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 619520-624640 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 642048-647168 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 657408-658432 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 687104-692224 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 709632-714752 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: bytes 720896-726016 look like code no run loaded: recovered position-independently (load address unknown)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: 20 logged loads cover 95744 bytes of the image
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: 5 track-loaded blocks found in recovered runtime segments and classified through them
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 11-20 (bytes 5632-10752) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.88)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 33-42 (bytes 16896-22016) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.93)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 44-53 (bytes 22528-27648) outside the filesystem hold data, not code (opcode density 0.019, entropy 4.21)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 55-64 (bytes 28160-33280) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.92)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 66-75 (bytes 33792-38912) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.50)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 77-86 (bytes 39424-44544) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.80)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 88-97 (bytes 45056-50176) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.69)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 99-108 (bytes 50688-55808) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.83)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 110-119 (bytes 56320-61440) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.79)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 121-130 (bytes 61952-67072) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.59)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 132-135 (bytes 67584-69632) outside the filesystem hold data, not code (opcode density 0.011, entropy 5.68)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 137-141 (bytes 70144-72704) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.17)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 143-152 (bytes 73216-78336) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.35)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 154-163 (bytes 78848-83968) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.68)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 165-174 (bytes 84480-89600) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.98)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 176-185 (bytes 90112-95232) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.89)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 187-196 (bytes 95744-100864) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.88)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 198-207 (bytes 101376-106496) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.88)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 209-218 (bytes 107008-112128) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.39)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 220-229 (bytes 112640-117760) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.33)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 231-240 (bytes 118272-123392) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.47)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 242-251 (bytes 123904-129024) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.97)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 253-262 (bytes 129536-134656) outside the filesystem hold data, not code (opcode density 0.011, entropy 5.86)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 264-273 (bytes 135168-140288) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.64)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 275-284 (bytes 140800-145920) outside the filesystem hold data, not code (opcode density 0.014, entropy 6.32)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 286-295 (bytes 146432-151552) outside the filesystem hold data, not code (opcode density 0.033, entropy 6.68)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 297-306 (bytes 152064-157184) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.69)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 319-328 (bytes 163328-168448) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.04)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 341-350 (bytes 174592-179712) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.68)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 352-361 (bytes 180224-185344) outside the filesystem hold data, not code (opcode density 0.037, entropy 7.07)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 363-372 (bytes 185856-190976) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.29)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 374-383 (bytes 191488-196608) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.85)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 385-394 (bytes 197120-202240) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.51)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 396-405 (bytes 202752-207872) outside the filesystem hold data, not code (opcode density 0.018, entropy 6.80)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 407-416 (bytes 208384-213504) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.52)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 418-427 (bytes 214016-219136) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.79)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 429-438 (bytes 219648-224768) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.40)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 440-449 (bytes 225280-230400) outside the filesystem hold data, not code (opcode density 0.025, entropy 6.93)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 451-460 (bytes 230912-236032) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.25)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 462-471 (bytes 236544-241664) outside the filesystem hold data, not code (opcode density 0.045, entropy 6.72)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 473-482 (bytes 242176-247296) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.16)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 495-504 (bytes 253440-258560) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.21)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 517-526 (bytes 264704-269824) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.25)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 539-548 (bytes 275968-281088) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.97)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 550-559 (bytes 281600-286720) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.98)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 561-570 (bytes 287232-292352) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.73)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 572-581 (bytes 292864-297984) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.22)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 583-592 (bytes 298496-303616) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.89)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 594-603 (bytes 304128-309248) outside the filesystem hold data, not code (opcode density 0.014, entropy 6.47)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 605-614 (bytes 309760-314880) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.70)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 616-625 (bytes 315392-320512) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.42)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 627-636 (bytes 321024-326144) outside the filesystem hold data, not code (opcode density 0.015, entropy 6.86)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 638-647 (bytes 326656-331776) outside the filesystem hold data, not code (opcode density 0.019, entropy 6.68)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 649-658 (bytes 332288-337408) outside the filesystem hold data, not code (opcode density 0.016, entropy 6.76)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 660-669 (bytes 337920-343040) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.49)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 671-680 (bytes 343552-348672) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.76)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 682-691 (bytes 349184-354304) outside the filesystem hold data, not code (opcode density 0.014, entropy 6.56)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 693-702 (bytes 354816-359936) outside the filesystem hold data, not code (opcode density 0.015, entropy 6.92)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 704-713 (bytes 360448-365568) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.28)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 715-724 (bytes 366080-371200) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.15)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 726-735 (bytes 371712-376832) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.85)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 737-746 (bytes 377344-382464) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.91)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 748-757 (bytes 382976-388096) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.16)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 759-768 (bytes 388608-393728) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.66)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 770-779 (bytes 394240-399360) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.15)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 781-790 (bytes 399872-404992) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.53)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 792-801 (bytes 405504-410624) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.79)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 803-812 (bytes 411136-416256) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.50)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 814-823 (bytes 416768-421888) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.61)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 825-834 (bytes 422400-427520) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.49)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 836-845 (bytes 428032-433152) outside the filesystem hold data, not code (opcode density 0.010, entropy 5.80)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 847-856 (bytes 433664-438784) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.91)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 858-867 (bytes 439296-444416) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.67)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 869-878 (bytes 444928-450048) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.78)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 880-889 (bytes 450560-455680) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.33)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 891-900 (bytes 456192-461312) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.56)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 913-922 (bytes 467456-472576) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.97)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 935-944 (bytes 478720-483840) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.53)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 957-966 (bytes 489984-495104) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.19)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 979-988 (bytes 501248-506368) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.30)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1001-1010 (bytes 512512-517632) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.55)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1012-1021 (bytes 518144-523264) outside the filesystem hold data, not code (opcode density 0.056, entropy 6.46)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1023-1032 (bytes 523776-528896) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.51)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1045-1054 (bytes 535040-540160) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.31)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1056-1084 (bytes 540672-555520) outside the filesystem hold data, not code (opcode density 0.048, entropy 5.78)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1087-1120 (bytes 556544-573952) outside the filesystem hold data, not code (opcode density 0.039, entropy 5.30)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1232-1241 (bytes 630784-635904) outside the filesystem hold data, not code (opcode density 0.032, entropy 6.42)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1276-1279 (bytes 653312-655360) outside the filesystem hold data, not code (opcode density 0.044, entropy 4.87)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1298-1304 (bytes 664576-668160) outside the filesystem hold data, not code (opcode density 0.045, entropy 5.22)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1306-1307 (bytes 668672-669696) outside the filesystem hold data, not code (opcode density 0.014, entropy 4.70)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1320-1329 (bytes 675840-680960) outside the filesystem hold data, not code (opcode density 0.043, entropy 6.02)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1364-1366 (bytes 698368-699904) outside the filesystem hold data, not code (opcode density 0.053, entropy 4.48)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1368-1373 (bytes 700416-703488) outside the filesystem hold data, not code (opcode density 0.050, entropy 4.82)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1429-1439 (bytes 731648-737280) outside the filesystem hold data, not code (opcode density 0.016, entropy 5.87)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1441-1444 (bytes 737792-739840) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.65)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1450-1459 (bytes 742400-747520) outside the filesystem hold data, not code (opcode density 0.025, entropy 3.82)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1461-1505 (bytes 748032-771072) outside the filesystem hold data, not code (opcode density 0.016, entropy 5.98)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1518-1528 (bytes 777216-782848) hold ASCII text
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1534-1535 (bytes 785408-786432) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.09)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1537-1537 (bytes 786944-787456) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.10)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1540-1549 (bytes 788480-793600) hold ASCII text
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1552-1555 (bytes 794624-796672) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.70)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1562-1571 (bytes 799744-804864) hold ASCII text
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1584-1593 (bytes 811008-816128) outside the filesystem hold data, not code (opcode density 0.039, entropy 5.97)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1650-1659 (bytes 844800-849920) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.04)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1672-1674 (bytes 856064-857600) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.68)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1676-1676 (bytes 858112-858624) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.11)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1697-1698 (bytes 868864-869888) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1749-1751 (bytes 895488-897024) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.44)
- midwinter (1990)(microprose)(de)[cr supplex]/Midwinter (1990)(MicroProse)(De)[cr Supplex].adf: blocks 1753-1754 (bytes 897536-898560) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.13)
- 6 never-loaded region(s), 29184 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 20480 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf:bootblock

- `stub_decompile_timeout_boot_entry`: Pseudo-code is unavailable because decompilation timed out.
- `store_pending_interrupt_mask`: If the master interrupt-enable bit of the interrupt enable register is set, stores the bits set in both the enable and request registers, limited to the low 14 bits, in a global variable.
- `set_port_mask_wait_flag`: Writes a fixed value to a global, builds a bit mask from a field in the structure and stores it there, then writes the inverted mask to the second CIA port.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `wait_port_bit_clear_word`: Calls a routine repeatedly while bit four of a byte at a fixed offset from the register pointer stays set, then clears a word field in the structure addressed by the second register.
- `step_drive_head_to_track`: Compares a target value with a current position field and, when they differ, updates the position and issues a series of control-port pulses.
- `pulse_control_port_count`: For each count in its input, writes a pair of control-port values one bit apart so that each pair produces a single pulse, then waits a fixed delay loop before the next pair.
- `store_params_then_loop_calls`: Stores two register values in the structure and makes a sequence of routine calls in a loop, setting a counter field on each pass and checking the sign of a value.
- `start_disk_read_wait_sync`: Sets up a disk transfer by writing fixed values to a structure and to the disk sync word and length registers, then polls a status bit until it sets or a 16-bit counter wraps.
- `decode_disk_sync_sectors`: Scans the buffer for disk sync words and decodes the interleaved odd and even bit fields of each sector, using XOR for the checksum.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_vertical_blank_sequence`: Waits for the vertical blank to start, then clears a global flag and increments two 16-bit counters before calling a handler.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `init_captains_from_table`: Returns immediately unless a global longword matches a fixed address, then returns when a byte at offset 59 is nonzero, and otherwise when a byte at offset 60 is nonzero and a global word is at least four, it indexes a table by a tripled value and stores three bytes into three global words before setting several constants.
- `update_global_pointer_via_table`: Reads a global word, transforms it with a rotate and bit change, and loads a value from a table into a structure, setting a flag word to all ones or clearing it depending on the sign, then clears the flag word when it was zero.
- `update_pointer_with_calculated_value`: If a value at offset 0 of a global pointer is not 2, it combines a shifted value from one global with a scaled value from another global, stores the sum at the pointer, writes a carry-adjusted result two bytes later, and clears the global at offset 0.
- `clamp_global_value`: Checks a global variable and, if certain conditions are met, clamps its value within a specific range or sets it to a constant.
- `frag_move_rts`: Short code fragment that copies 65535 to a fixed memory address, then returns.
- `accumulate_modified_pointer_values`: Sets bits in a structure based on the state of bytes indexed by two global pointers, then, when a flag word is nonzero, clears one of those bytes and adds the signed or unsigned version of a global pointer to two counters.
- `accumulate_joystick_input_to_counters`: When a flag word is nonzero, it reads a joystick register, derives a gray-code difference, and based on the state of specific bits adds a signed or unsigned version of two global pointers to two counters.
- `accumulate_mouse_delta`: Returns early unless a global word is nonzero, sets two bits in a structure based on button registers, then reads a mouse port, shifts both halves, masks them, and adds them into offsets 2 and 6 of the structure.
- `dispatch_via_table`: Updates several global words based on bits in a byte from a0, and if two 32-bit values at offsets 2 and 6 of a0 are zero, it performs an indirect jump through a table.
- `frag_add_rts`: Short code fragment that adds d1 to a fixed memory address, then adds d0 to a fixed memory address, then returns.
- `update_global_with_clamping`: Adds a value to a global variable and clamps the result so it does not drop below zero or exceed a certain threshold.
- `clamp_global_variable_bounds`: Adds the value in d0 to a 32-bit global variable at offset 1FF3E, clamps it to a minimum of three and a maximum of 325, then stores the result back.
- `load_table_pair_values`: Clears two 32-bit global variables at offsets 1FED8 and 1FEDC, then, when two flag bytes at offsets 2A9B8 and 2A9BA are both zero, reads a pair of 32-bit values from a table indexed by a shifted global variable and stores them into those two variables.
- `enable_interrupts_set_vectors`: Points a register at the custom chip, clears both interrupt mask words at offsets 154 and 156 to enable all interrupts, stores seven routine addresses into the interrupt vector table, sets the DMA enable word at offset 154, and restores the saved registers before returning.
- `frag_movem_lea_move_btst_beq_and_andi`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies the memory at an offset from a6 to d0, then tests bit 14 of d0, then branches if the last result was zero, then masks d0 with the memory at an offset from a6, then masks d0 with 16383, then copies d0 to the memory at an offset from a6, then restores saved registers from the stack.
- `frag_move_rte`: Short code fragment that copies 3840 to a fixed memory address, then returns from the exception.
- `handle_cia_port_toggle`: Checks whether a specific interrupt bit and a status bit are both set, and if so saves a CIA port byte, runs a 100-iteration delay loop, clears that status bit, and toggles a bit in a global byte before setting or clearing a table entry based on the toggled value.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `stub_infinite_loop`: Spins forever in an empty loop, so the routine never returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_global_state`: Loops until a global variable is non-zero, then loops until it becomes zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `calculate_table_index`: Sets a global variable to a constant and returns a value calculated using a modulo and a lookup in a table based on the global variable.
- `execute_conditional_pointers`: Checks if a global variable is zero, then sets it to a specific address and calls a routine at that address, followed by several other routine calls.
- `set_dma_and_audio_registers`: Sets a global variable to a constant and then loads its address into itself while touching audio and DMA registers.
- `setup_audio_channels_two_three`: Stores a routine address in a global variable, then copies channel, length, volume, and period data from a table into audio channels two and three and enables DMA channels two and three.
- `update_audio_channels`: Copies two 16-bit values from a table into the period and volume registers of audio channels two and three.
- `reset_audio_and_dma`: Sets the DMA controller to enable specific channels, clears the volume of audio channels two and three, and stores a routine address in a global variable.
- `clear_audio_and_settings`: Sets the DMA controller, clears the volume of all four audio channels, stores several routine addresses in global variables, and clears six bytes in a global table.
- `do_nothing_2`: this routine is empty and performs no operations before returning.
- `return_without_action`: The routine consists of a single return instruction and performs no work, so it does nothing beyond returning to its caller.
- `find_bit_and_load_table`: Checks a bit in a value constructed from a global variable, then loads a value from a table into a global variable based on the bit position.
- `load_sequence_from_table`: Loads a sequence of values from a table into a global variable and other memory locations using an offset calculated from a constant.
- `load_audio_channel_zero_data`: Calculates an offset based on a global variable, loads five values from a table at that offset into audio channel zero and other global variables, and enables DMA channel one.
- `configure_audio_channel_zero`: Copies a channel, length, and volume from a table, sets the period of audio channel zero, and enables DMA channel one.
- `modify_global_bit_pattern`: Performs bitwise operations and conditional checks on a global variable, potentially setting it to a constant or a routine address.
- `set_bit_from_table`: Loads a sequence of values from a table into a global variable and then sets a bit in a global variable based on a bitmask.
- `find_bit_and_load_table_alt`: Checks a bit in a value constructed from a global variable, then loads a value from a different table into a global variable based on the bit position.
- `load_sequence_from_table_alt`: Loads a sequence of values from a different table into a global variable and other memory locations using an offset calculated from a constant.
- `load_audio_channel_one_data`: Calculates an offset based on a global variable, loads five values from a table at that offset into audio channel one and other global variables, and enables DMA channel two.
- `configure_audio_channel_one`: Copies a channel, length, volume, and period from a table into audio channel one and enables DMA channel two.
- `modify_global_bit_state`: Tests a bit within a global variable and, if certain conditions are met, resets the global variable to a fixed value and clears it.
- `set_bit_from_table_alt`: Loads a sequence of values from a different table into a global variable and then sets a bit in a global variable based on a bitmask.
- `return_without_effect`: The routine is empty and performs no operations before returning.
- `mask_interrupt_request_2`: Pushes d0, masks the interrupt request register with the decimal seven eight zero and stores the result into the interrupt enable register, then restores d0 and returns via the return from exception instruction.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 11264-16384 (code never loaded by a reference run)

- `configure_display_and_copper`: Pseudo-code is unavailable because the decompiler timed out, so this describes only the listed facts.
- `initialize_interrupt_state`: Fills seven consecutive table entries with the same constant, sets two state words to fixed values, and writes an interrupt enable mask with the high bit set.
- `decompress_run_length_bitplanes`: Decodes a run-length packed image: a negative count byte repeats the next byte, a positive count copies literal bytes, and skip counts advance over blank rows.
- `compute_integer_square_root`: Computes the integer square root of its input by the bit-pair method, consuming two input bits per iteration and building a partial result.
- `blit_masked_bitplane_rectangle`: Copies a rectangle across four bitplanes from a source address, combining each word with a mask and its complement so that unmasked pixels keep the destination.
- `write_joystick_test_sequence`: Stores one word constant eight times, then a small constant eight times, and finally zero, matching writes to the joystick test register.
- `copy_sixteen_longs_from_table`: Copies sixteen consecutive 32-bit values from a fixed constant table into the buffer that the address register points to.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 473088-478208 (code never loaded by a reference run)

- `load_string_pointers`: Indexes two pointer tables using two input values and loads the resulting pointers into offsets 20CDE and 20CE2 of a global structure, advancing the first pointer past a question-mark marker when the pointed-to byte is that character, then restores the registers and returns.
- `accumulate_and_shift_values_2`: Saves two shifted values into a table, then loops decrementing a counter while accumulating and doubling two words read backward from that table, storing the shifted sums into a structure.
- `accumulate_and_shift_values`: Loops decrementing a counter while accumulating and doubling two words read backward from a source array, then shifts the accumulated sums left by a value taken from offset 30 of a structure and stores the doubled results at offsets 46 and 48 of that structure before returning.
- `transform_fourword_groups`: Loops over a number of four-word groups, summing them and combining the sum with a running value, then applies a shift and scaling computation using a global constant and stores the transformed 32-bit result to a destination array before decrementing the counter and returning.
- `transform_and_copy_words`: Copies a word from a source array to a destination array, then loops a fixed number of times summing four-word groups and applying a shift and scaling computation using a global constant before storing the transformed result to the destination array and returning.
- `process_and_accumulate_values`: Processes and accumulates values from multiple arrays, performs arithmetic operations on them, and stores the results in a destination array.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 484352-489472 (code never loaded by a reference run)

- `copy_word_blocks`: Copies a block of 32-bit words from a source table whose size depends on two values in a structure to a destination at offset 60000, repeating the copy for a fixed number of outer iterations while advancing the source pointer, then restores the registers and returns.
- `copy_words_from_buffer`: Reads a count from a structure, then loops that many times copying four words from a source buffer into a destination and clearing the final word before returning.
- `frag_move_beq_bra`: Short code fragment that copies d0 to the stack, then copies the memory at a1 (advancing a1) to d0, then branches if the last result was zero, then copies d0 to the memory at a2 (advancing a2), then jumps to another point in the code.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies d0 to (a2), then copies (a7)+ to d0, then returns.
- `print_string_with_space_separator`: Uses the value in d1 as an index (doubled twice for word offset) into a table of pointers at one address to load a pointer from another table, tests the byte it points to, and if nonzero calls a subroutine to output it; otherwise it writes a space character to a global buffer via a2, then loads a second pointer table entry with the same index and calls that subroutine.
- `clear_flag_and_lookup_table`: Loops through a linked structure pointed to by offset 134 of a6, storing minus-one at offset 8 of each ten-byte node until the count read from offset negative-two reaches zero.
- `select_scaled_table_entry`: Tests a global word; if it is zero and the low byte of d1 is also zero, it masks d0 to 8 bits, multiplies by 3, divides by 250, doubles the quotient, and reads a word from a table at a fixed address using that doubled value as an index.
- `select_and_store_table_values`: Compares d1b against 1 to choose between values 5 and 1 in d0, then uses d1 as an index multiplied by 3 into a table at address 22184, reading three consecutive bytes and storing each as a word into global variables at offsets a fixed address, a fixed address, and a fixed address, sets the word at offset 222 of the structure in a6 to 249, and clears a global word.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 495616-500736 (code never loaded by a reference run)

- `accumulate_table_indexed_product`: Reads a byte from a table indexed by a value at offset 150 of the structure in a6, multiplies four bytes from a second table by the low nibbles of a byte at offset 108, adds a third byte scaled by 250, and stores the 32-bit result at offset 146.
- `combine_table_indexed_factors`: Reads five bytes from a table indexed by values at offset 150, scales each by three and divides by 250, adds 16, and multiplies the resulting factors together with a value at offset 146 before dividing by 32 and scaling the quotient.
- `index_and_copy_block`: Computes an index from a global word multiplied by 74, clears bit 7 of the pointed byte, and sets it if a status flag is nonzero, then copies nine bytes from a global structure into offsets 32 through 64 of the pointed block.
- `restore_and_follow_pointer`: Computes an index from a global word multiplied by 74, clears two status words, and copies nine bytes from offsets 1 through 64 of a global structure into a pointed block, then reads a pointer and length from offsets 52 and 64 to fetch a masked byte from a table.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 506880-510464 (code never loaded by a reference run)

- `compare_and_update`: Moves word values from memory locations to registers, performs comparisons between pointers and base addresses, compares long values at specific offsets, and updates flags based on comparison results.
- `frag_lea_dbra_moveq_movem_rts`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then loops back while counting down d1, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `clamp_index_by_division`: Reads a byte from a global structure, adds 500, divides by 3, and stores the result into a global word only when it is smaller than the current value.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 529408-534528 (code never loaded by a reference run)

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `blit_masked_word_planes`: Loops over d7+1 iterations, reading a 16-bit source word from the table at a4, shifting it right by d6 bits, and ANDing with a mask loaded from offset 62 of the structure in a6 (or all-ones after the first iteration).
- `frag_move_swap_clr_lsr_bra`: Short code fragment that copies a0 to d0, then swaps the halves of d0, then clears d0, then shifts d0 right by d6, then jumps to another point in the code.
- `store_word_pair_and_loop`: Stores two 16-bit values (d0 and d3) swapped into three positions within the structure pointed to by a5, then advances a5 by two bytes.
- `frag_addq_moveq_dbra_bra`: Short code fragment that adds 2 to a5, then loads 255 into d5, then loops back while counting down d7, then jumps to another point in the code.
- `frag_moveq_tst_bpl_move_movea_bmi_bra`: Short code fragment that loads 255 into d5, then tests the memory at an offset from a6, then branches if the last result was not negative, then copies the memory at an offset from a6 to d5, then copies the memory at an offset from a4 to a0, then tests d7, then branches if the last result was negative, then jumps to another point in the code.
- `composite_bitplane_words_to_screen`: Reads a word from a table pointed to by a4, rotates it left by d6 bits, then loops d7 times compositing four-bitplane data into screen memory at offsets 0, 8000, 16000, and 24000 of the pointer in a5.
- `frag_move_clr_swap_rol_bra`: Short code fragment that copies a0 to d0, then clears d0, then swaps the halves of d0, then rotates d0 left by d6, then jumps to another point in the code.
- `frag_move_swap_moveq_dbra_bra`: Short code fragment that copies d0 to the memory at an offset from a5, then copies d3 to the memory at an offset from a5, then swaps the halves of d0, then swaps the halves of d3, then copies d3 to the memory at an offset from a5, then copies d0 to the memory at a5 (advancing a5), then loads 255 into d5, then loops back while counting down d7, then jumps to another point in the code.
- `render_bitmask_and_parse_text`: Composites four-bitplane word data from lookup tables into screen memory at offsets 0, 8000, 16000 and 24000 of the pointer in a5 using AND/OR masking.
- `blend_bitmasks_into_bitmap_planes`: Masks d0 with d5 to form a combined mask, then for each of four bitmap planes at offsets 0, 8000, 16000, and 24000 from a5, applies an AND-OR blend using the complement of the mask against one data source and the masked bits against another, advancing a5 by two bytes.
- `frag_move_swap_rts`: Short code fragment that copies d0 to the memory at an offset from a5, then copies d3 to the memory at an offset from a5, then swaps the halves of d0, then swaps the halves of d3, then copies d3 to the memory at an offset from a5, then copies d0 to the memory at a5 (advancing a5), then returns.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 2 to a5, then returns.
- `sum_table_offsets_from_tokens`: Reads bytes sequentially from the buffer in a1 until a zero terminator; for each byte with value 33 or greater, looks up a mapped index via a table at a2, then uses that index (doubled twice to form a word offset) into a longword pointer table at a fixed address to read a 16-bit value and accumulate it along with a count in d1.
- `traverse_table_summing_offsets`: Pushes a1 onto the stack, indexes into a table at a fixed address using the negated low 7 bits of d0 doubled twice, then walks through a null-terminated byte list reading entries; for each entry greater than 32 it looks up a value via a second table at a fixed address indexed through a2 and adds that value plus 1 to d1, continuing until a zero terminator is found.
- `frag_movea_bra`: Short code fragment that copies the top of the stack to a1, then jumps to another point in the code.
- `update_offset_and_increment_counter`: Pops a value from the stack, adds it to the word at offset 32 of the structure in a6, compares the sum against the word at offset 52, and if the sum exceeds that limit, fetches a byte from offset 13 of a table pointed to by a2, stores d4 into offset 32, adds the fetched byte to d5 and stores it at offset 34, then increments the word at offset 66.
- `clamp_and_mask_tile_region`: Clamps a rectangle defined by two corner coordinates from the structure in a6 into a 128x128 tile grid, then applies a mask-and-combine operation to the corresponding 8000-word regions of a screen buffer, processing one tile column at a time in a loop.
- `copy_and_combine_word_regions`: Copies four words from registers d2 through d5 into four 8000-word regions starting at a0, looping over stack slots with d7.
- `apply_masks_to_array`: Computes the bitwise AND of two 16-bit values and its complement, then loops over an array of 16-bit words applying that mask and four separate masks to offsets 0, 8000, 16000 and 24000 of each entry before advancing and decrementing a counter.
- `sync_and_mark_changed_values`: Compares pairs of 16-bit values stored in a structure at offsets 210, 212, 214 and 226 through 240 with their counterparts at offsets 260, 262, 264 and 242 through 258, plus several pairs in global variables, and whenever a pair differs it overwrites the later value with the earlier one and writes the constant 3 to a nearby flag field, then returns.
- `store_decimal_digits`: Splits the low word of d0 into its three decimal digits, stores the hundreds digit plus 121 at the word pointed to by a1, then the tens and units digits plus 121 at the following words, and returns.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 574464-579584 (code never loaded by a reference run)

- `update_scaled_value`: Reads byte 5 of the structure in a0, adds 100, multiplies by a word at offset 278 of a6, divides by 200, then adds byte 3 of the structure.
- `pulse_control_port_bits`: Writes six byte values to a control port at offset 256 of a structure, each clearing one of five bits in turn and then restoring all bits, as a fixed pulse sequence that takes no data input, and returns.
- `frag_move_ori_bra`: Short code fragment that copies a fixed memory address to d1, then merges 128 into d1, then jumps to another point in the code.
- `frag_move_ori_not_subq_bra`: Short code fragment that copies d1 to d2, then merges 1 into d2, then inverts d1, then inverts d2, then subtracts 1 from d0, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_move_mulu_dbra_rts`: Short code fragment that copies d1 to the memory at an offset from a4, then copies 520 to d3, then multiplies d4 by d4 (unsigned), then loops back while counting down d3, then loops back while counting down d0, then returns.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 585728-590336 (code never loaded by a reference run)

- `tiny_moveq_tst_rts`: Small routine of 3 instructions that loads 0 into d4, then tests d4, then returns.
- `process_masked_longword`: Combines a longword with a mask using exclusive or and addition, shifts the result, sets bit thirty-one, masks it back, ORs in the masked value, then clears bit thirty-one if bit zero of the preceding byte is set before storing the result through a0.
- `initialize_viewport_structure_fields`: Tests bit 6 of a flag byte in the structure pointed to by a6; if clear, it writes three pointer fields at offsets 76, 80, and 84 from registers a0 and a1, stores constants at offsets 64, 66, and 88, and clears fields at offsets 68, 98, and 102.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 597504-602112 (code never loaded by a reference run)

- `clear_audio_channel_one_volume`: Clears a set of state words through a masked sequence that ends at zero, and touches the audio channel one volume register.
- `mask_interrupt_request_2_2`: Pushes d0, masks the interrupt request register with the decimal seven eight zero and stores the result into the interrupt enable register, then restores d0 and returns via the return from exception instruction.
- `copy_table_block_forward`: Computes a base address from a global word, then copies eight longs from a source table into a destination block using a loop that advances both pointers, then restores registers and returns.
- `copy_table_block_reverse`: Computes a base address from a global word, then copies eight longs from a source block into a destination table using a loop that advances both pointers, then restores registers and returns.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 608256-613376 (code never loaded by a reference run)

- `scale_and_validate_value`: Loads a word value from a global address, subtracts a constant from it, checks if the result is negative, multiplies two word values, performs arithmetic right shift operations, and stores the final result in a global address.
- `frag_move_rts_6`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `compute_coordinate_differences`: Computes coordinate differences using lookup tables and stores the results in multiple memory locations for further processing.
- `compute_absolute_differences`: Computes the absolute differences of two structure words, stores scaled and shifted values into a global block, and calls a routine using a pointer from a register.
- `test_flag_decrement_counter`: Tests a global flag word and returns immediately when it is zero, otherwise decrements a global counter by 64 in both d0 and d1, masks the results to 10 bits, and branches to a shared routine.
- `frag_move_jsr_rts_2`: Short code fragment that copies 0 to d0, then copies 0 to d1, then copies 65535 to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine, then copies 65535 to a fixed memory address, then copies 61486 to a fixed memory address, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then returns.
- `frag_lea_move_mulu_adda_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at an offset from a1 to d0, then multiplies d0 by 74 (unsigned), then loads the address of a fixed memory address into a1, then adds d0 to a1, then returns.
- `decrement_counter_and_dispatch`: Saves registers a0 and a1, tests a global byte flag at an absolute address and exits if nonzero; otherwise calls another routine, decrements a 16-bit global counter, and based on the sign and low bits of that counter either branches out or calls yet another routine before exiting.
- `frag_bsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_movem_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `decode_nibble_pairs_with_offset`: Loops 16 times reading 16-bit words from a source buffer, extracts three 4-bit nibbles from each word, subtracts a common offset d0 from each (clamping to zero if negative), combines the results into a single 16-bit value by shifting and OR-ing, and stores it to a destination buffer; finally writes the destination address to a global pointer variable.
- `frag_movem_lea_moveq_move_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `decode_nibble_pairs_with_delta_encoding`: Loops 16 times reading 16-bit words from a source buffer, extracts three 4-bit nibbles from both the source word and the previous output word, computes signed differences between corresponding nibbles, applies a sign-extended doubling adjustment when nonzero, shifts and ORs the results into a 16-bit value stored to the destination buffer; finally writes the destination address to a global pointer variable.
- `frag_tst_bpl_clr_rts`: Short code fragment that tests d0, then branches if the last result was not negative, then clears d0, then returns.
- `frag_cmp_bpl_rts`: Short code fragment that compares d0 with d1, then branches if the last result was not negative, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `frag_cmp_blt_move_bra`: Short code fragment that compares d0 with d1, then branches if the comparison was less, then copies d1 to d0, then jumps to another point in the code.
- `frag_neg_cmp_bgt_move_rts`: Short code fragment that negates d1, then compares d0 with d1, then branches if the comparison was greater, then copies d1 to d0, then negates d1, then returns.
- `frag_cmp_blt_move_bra_2`: Short code fragment that compares d0 with d1, then branches if the comparison was less, then copies d1 to d0, then jumps to another point in the code.
- `frag_swap_cmp_bgt_move_rts`: Short code fragment that swaps the halves of d1, then compares d0 with d1, then branches if the comparison was greater, then copies d1 to d0, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_move_rts_4`: Short code fragment that copies 0 to a fixed memory address, then copies 16384 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 0 to a fixed memory address, then copies 16384 to a fixed memory address, then returns.
- `read_words_from_indexed_table`: Masks a global word at 65364 with 1022 to form a byte offset into a base table, reads a 16-bit value from that position and stores it to a global variable, then adds 256 to the address, reads another 16-bit value and stores it to the next global variable.
- `read_second_pair_of_indexed_words`: Masks a global word at 65366 with 1022 to form a byte offset into the same base table used by the previous routine, reads a 16-bit value from that position and stores it to a global variable, then adds 256 to the address, reads another 16-bit value and stores it to the next global variable.
- `scale_table_pair_and_check_bounds`: Masks a global index with 1022 to form a byte offset into a table at an absolute address, reads two 16-bit values from that position and 256 bytes further, multiplies each by a global multiplier, sign-extends the high words, adds the results to two global 32-bit accumulators, then checks both against bounds of 5000 and 46200 before restoring registers.
- `scale_table_values_by_multiplier`: Masks d0 with 1022 as an offset into a base table, reads two 16-bit values from that position and 256 bytes further, multiplies each by the value in d2 using signed multiply, sign-extends both results, adds d3 to the first and d4 to the second, then returns; a preceding block clears a global word and restores registers from the stack.
- `scale_table_pair`: Reads a pair of words from a table selected by a 10-bit index, multiplies each by a shared factor, and returns the two scaled values as a 32-bit result.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 619520-624640 (code never loaded by a reference run)

- `copy_string_lowercasing`: Copies each byte from the source pointed to by a1 into the destination pointed to by a0, converting uppercase letters to lowercase while skipping any character outside that range, until it reaches a zero byte, then returns.
- `frag_move_movem_rts_2`: Short code fragment that copies a0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `fill_interleaved_tables_2`: Fills four interleaved tables with values from d0 and d1, advancing each table by 8000 words per iteration and looping eight times, then restores the registers and returns.
- `fill_interleaved_tables`: It fills four interleaved tables with values from d0 and d1, advancing each table by 8000 words per iteration, looping eight times, then restores the caller's registers and returns.
- `compute_division_table`: Divides two global words by a divisor and stores their quotients and remainders in a structure, then combines several other global values into three more fields.
- `rotate_and_store_coordinates`: For each entry in a source table, it transforms the 32-bit coordinates using a rotation table and stores the rotated values plus a counter and status flags into a destination structure, then advances both pointers.
- `frag_cmp_ble_bset_bge_bra`: Short code fragment that compares d3 with a location in the code, then branches if the comparison was less or equal, then sets bit 1 of d6, then compares d4 with a location in the code, then branches if the comparison was greater or equal, then sets bit 2 of d6, then jumps to another point in the code.
- `frag_cmp_ble_bset_movem_lea_move_addq_b`: Short code fragment that compares d4 with a location in the code, then branches if the comparison was less or equal, then sets bit 3 of d6, then copies several registers to or from memory, then loads the address of the memory at an offset from a3 into a3, then copies a2 to the memory at an offset from a5, then adds 8 to a2, then jumps to another point in the code.
- `frag_move_subq_bne_movea_rts`: Short code fragment that copies 65535 to the memory at an offset from a5, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies the top of the stack to a6, then returns.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 642048-647168 (code never loaded by a reference run)

- `project_point_with_clip_flags`: Applies a two-by-two rotation from stored coefficients to a point and writes the transformed vector.
- `compute_clamped_delta`: Loads two groups of three words from structures indexed by a3, subtracts the corresponding values, and uses signed division and multiplication to compute two results that are clamped to the range between negative 32000 and 32000.
- `frag_cmp_ble_bset_bge_bra_2`: Short code fragment that compares d3 with a location in the code, then branches if the comparison was less or equal, then sets bit 1 of d6, then compares d4 with a location in the code, then branches if the comparison was greater or equal, then sets bit 2 of d6, then jumps to another point in the code.
- `frag_cmp_ble_bset_move_addq_rts`: Short code fragment that compares d4 with a location in the code, then branches if the comparison was less or equal, then sets bit 3 of d6, then copies a location in the code to d7, then copies d3 to an indexed entry from a3, then copies d4 to an indexed entry from a3, then copies 1 to an indexed entry from a3, then copies d6 to an indexed entry from a3, then adds 8 to a fixed memory address, then returns.
- `tiny_cmp_rts`: Small routine of 2 instructions that compares d0 with d0, then returns.
- `store_sign_result`: Reads a pointer from a4 and loads two words from a table in a2 using that pointer, then subtracts global constants from indexed words in a3, computes the sign of the products, and stores a constant into the pointer depending on which sign combination occurs.
- `frag_muls_sub_bpl_move_rts`: Short code fragment that multiplies d3 by d0 (signed), then multiplies d2 by d1 (signed), then subtracts d2 from d3, then branches if the last result was not negative, then copies 36736 to d4, then copies d4 to the memory at a4, then returns.
- `frag_move_rts_7`: Short code fragment that copies 32911 to d4, then copies d4 to the memory at a4, then returns.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 657408-658432 (code never loaded by a reference run)

- `copy_indexed_table_pair`: Masks the input word into an even index, then copies two 16-bit entries from two constant tables into fixed destination words.
- `compute_rotated_vector_components`: Loads two vectors and a rotation matrix from global variables, multiplies and shifts them to compute two rotated components, adds the original scaled values and stores the results in two global variables.
- `interpolate_position_from_division`: Divides two 32-bit global values by a global 16-bit divisor, stores the quotients and remainders into four consecutive globals, computes a parity-based direction flag, selects a pointer from a global base adjusted by a computed offset, then reads three 16-bit values from offsets around that pointer to prepare for interpolation based on the direction flag.
- `interpolate_position_between_endpoints`: Reads three 16-bit values from offsets in the structure pointed to by a0, selects which values to use based on sign tests of computed differences, shifts each selected value left by 4 bits, computes differences and scaled products using d0, d1, and d2 as parameters, divides the sum by d2, adds the quotient to the base value, and stores the result to a global variable.
- `prepare_interpolate_d1`: Combines d0 and d1, subtracts d2, and branches when the result is negative, then negates the differences of d2 from d0 and d1 and loads three words from offsets minus 396, minus 392, and 4 of the structure in a0 before falling through to the next routine.
- `compute_scaled_index`: Reads three 16-bit values from consecutive and earlier offsets of the structure pointed to by a0, scales them by the words in d0, d1 and d2, combines them, divides by d2, and stores the resulting 16-bit value into the global variable at offset 47960.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 687104-692224 (code never loaded by a reference run)

- `copy_and_dispatch_stream`: Loops over a source buffer, copying pairs of bytes to a destination and to offset 160 of that destination, then dispatches to different routines based on masked nibbles of consecutive source bytes, incrementing a counter and advancing both pointers each pass until the counter reaches a global word.
- `store_dual_bytes_indexed_dispatch`: Adds word d6 to the source pointer in a0 and word d7 to the destination pointer in a1, stores byte d3 at offset 0 and byte d4 at offset 160 of the destination.
- `store_dual_bytes_forward_dispatch_2`: Increments both source pointer a0 and destination pointer a1 by one, stores byte d3 at offset 0 of the destination and byte d4 at offset 160.
- `store_two_bytes_backward_dispatch_flags`: Decrements the destination pointer in a1 by one, stores bytes from d3 at offset 0 and d4 at offset 160.
- `store_dual_bytes_dispatch_flags`: Advances both source pointer a0 by d6 and destination pointer a1 by d7, stores byte d3 at offset 0 of the destination and byte d4 at offset 160.
- `store_dual_bytes_dispatch_flags_2`: Advances the destination pointer in a1 by one, stores byte d3 at offset 0 and byte d4 at offset 160 of that destination, then tests bits 1-0 of the source byte at a0 against 1 and calls another routine if equal.
- `store_two_bytes_and_dispatch_bit_tests`: Decrements both source and destination pointers by one, stores bytes from d3 at offset 0 and d4 at offset 160 in the destination.
- `store_dual_bytes_dispatch_bitmask`: Adds d7 to the destination pointer in a1, stores byte d3 at offset 0 and byte d4 at offset 160.
- `write_bytes_and_dispatch_bit_flags`: Increments source and destination pointers by one, stores bytes from d3 and d4 into the output buffer at offset 0 and 160 respectively, then tests bits 7-6 of a byte indexed by d6 from the source for value 64 and bits 1-0 for value 3, calling two different subroutines when each condition is met, and decrements both pointers before returning.
- `store_bytes_and_dispatch_on_flags`: Decrements the destination pointer in a1 by one, stores bytes from d3 and d4 at offsets 0 and 160 respectively.
- `store_bytes_and_dispatch_bit_flags`: Advances the destination pointer in a1 by d7, stores bytes from d3 at offset 0 and d4 at offset 160, then reads a byte from the source table indexed by d6.
- `store_dual_bytes_forward_dispatch`: Increments the destination pointer in a1 by one, stores byte d3 at offset 0 and byte d4 at offset 160.
- `write_bytes_and_dispatch_alt_flags`: Decrements source and destination pointers by one, stores bytes from d3 and d4 into the output buffer at offset 0 and 160 respectively, then tests bits 5-4 of a byte indexed by d6 for value 16 and bits 3-2 for value 8, calling two different subroutines when each condition is met, and increments both pointers before returning.
- `initialize_pointers_run_decode_loops`: Loads source, destination, input table, and stride values from five global variables into a0, a1, a2, d6, and d7 respectively, clears a counter in d1, and zeroes the byte before the destination.
- `loop_decode_bytes_with_dispatch`: Saves a0 on the stack, clears a 16-bit counter in d0, then enters a loop that reads bytes from the source at a0 and writes them to the destination at a1 while consuming input bytes from the table in a2.
- `iterate_copy_bytes_dispatch_flags`: Clears a counter in d0 and loops: at each iteration it tests bits 3-2 of the source byte at a0, and if zero reads a byte from the table in a2 into d3, stores it to the destination in a1, then performs three bitmask checks on source bytes calling subroutines on matches.
- `store_byte_and_dispatch_on_bitmasks`: Adds d6 to a0 and d7 to a1, stores the byte from d3 into the destination.
- `store_single_byte_dispatch_flags`: Advances both the source pointer in a0 and the destination pointer in a1 by one, stores byte d3 at the new destination, then tests bits 3-2 of the source byte against 4 and calls another routine if equal.
- `store_backward_byte_dispatch_flags`: Decrements the destination pointer in a1 by one, stores the byte from d3 there, then reads the source byte at a0 and tests bits 3-2 against 4 decimal.
- `store_byte_dispatch_dual_pointer_checks`: Advances both source pointer a0 by d6 and destination pointer a1 by d7, stores the byte from d3 at the destination.
- `store_forward_byte_dispatch_checks`: Increments the destination pointer in a1 by one, stores the byte from d3 there, then tests bits 1-0 of the source byte at a0 against 1.
- `write_byte_and_dispatch_two_flags`: Decrements source and destination pointers by one, stores the byte from d3 into the output buffer, then tests bits 1-0 of the source byte for value 1 and bits 7-6 for value 128, calling two different subroutines when each condition is met, and increments both pointers before returning.
- `store_byte_dispatch_bitmask_checks`: Adds d7 to the destination pointer in a1, stores the byte from d3 there, then reads a source byte indexed by d6 and tests bits 7-6 against 64 decimal.
- `store_byte_and_dispatch_on_bitmasks_2`: Increments both source and destination pointers by one, stores the byte from d3 into the destination, then reads a byte from the source table indexed by d6.
- `store_byte_backward_and_dispatch_flags`: Decrements the destination pointer in a1 by one, stores the byte from d3 there, then reads from the source table indexed by d6.
- `store_byte_dispatch_forward_checks`: Adds d7 to the destination pointer in a1, stores the byte from d3 there, then reads a source byte indexed by d6 and tests bits 5-4 against 16 decimal.
- `store_byte_forward_and_dispatch_masks`: Increments the destination pointer in a1 by one, stores the byte from d3 there, then reads from the source table indexed by d6.
- `store_byte_backward_and_dispatch_masks`: Decrements both source and destination pointers by one, stores the byte from d3 into the destination, then reads from the source table indexed by d6.
- `frag_movem_lea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 4999 to d0, then clears d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `scan_grid_for_isolated_cells`: Iterates over a grid of rows and columns using nested loops, checking each cell's value against zero and 3000 in a data table, then examining eight neighboring bytes for isolation.
- `walk_table_skip_entries`: Calls a routine to compute a combined value, then walks a table using a byte counter to advance the pointer, skipping entries whose offsets exceed 90, and finally stores 65535 into a global word.
- `frag_addq_bra`: Short code fragment that adds 8 to a0, then jumps to another point in the code.
- `frag_bsr_move_movem_rts`: Short code fragment that calls scan_grid_for_isolated_cells, then copies d7 to a fixed memory address, then restores saved registers from the stack, then returns.
- `fill_structure_entries_from_coordinates`: Loops over a count in d4, storing accumulated coordinate pairs from d2 and d3 into 16-byte output records at a1.
- `convert_coordinates_with_offset_scaling`: Reads two 16-bit values from offsets 2 and 4 of the structure in a0, shifts each right by 1, subtracts two global coordinate variables (negating one), adds 50 to each, doubles them, increments each by 1, then multiplies both by 100; a second path shifts d0 and d1 right by 8, subtracts 1 and 100 from each, negates one, and adds doubled global coordinates.
- `decode_two_bytes`: Extracts the high byte of each input value in d0 and d1, subtracts 101 from the second byte of each, adds a different global variable to each result, and packs the two signed results into a 32-bit return value.
- `project_objects_to_screen_coordinates`: Loops over a count from a global variable, reading 16-byte object structures and dividing their coordinate fields by a hardware register value to produce screen positions.
- `compute_screen_offset_for_objects`: Loops four times over 44-byte structures starting at a0, dividing each structure's coordinate fields by a hardware register value, checking the resulting offsets against bounds of plus or minus 8, then computing a linear screen offset from the scaled coordinates and storing it along with a word from the structure into output buffers.
- `broadcast_value_loop`: Loops a number of times taken from a global variable, and each iteration computes a value from two inputs, then writes that value to three different locations in a structure, advances the pointer by sixteen, and finally restores the saved registers and returns.
- `compute_linear_index_for_table_lookup`: Shifts d0 and d1 right by 2 then by 7 to extract coarse indices, subtracts 99 from the second index and negates it, multiplies by 100, adds the result to the first index, sign-extends and doubles the sum twice (multiplying by 4), then loads a base address from a global pointer and adds the computed offset to it in a0.
- `compute_packed_coordinate_offset`: Packs two 32-bit values from d0 and d1 into a single word offset by shifting each right by 2 then by 7, subtracting 99 from the second value, negating it, multiplying by 100, and adding to the first.
- `set_byte_flag_at_coordinate`: Packs two coordinate values from d2 and d3 using the same shift-and-combine arithmetic as R1, then stores the constant 1 as a byte into a table at offset a0 plus the computed word index.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 709632-714752 (code never loaded by a reference run)

- `frag_move_addi_bsr_movea_bra`: Short code fragment that copies a fixed memory address to d6, then copies d6 to d7, then adds 16 to d7, then calls traverse_linked_list_with_callbacks, then copies a fixed memory address to a2, then copies a fixed memory address to a3, then copies a fixed memory address to a4, then copies a fixed memory address to a5, then jumps to another point in the code.
- `frag_btst_bne_move_bra`: Short code fragment that tests bit d7 of d0, then branches if the last result was not zero, then copies d0 to the memory at a3 (advancing a3), then jumps to another point in the code.
- `traverse_tree_compute_bitmask`: Walks two sibling chains rooted at offsets derived from d0 and offset 2 of the table in a0, computing an AND/OR bitmask from word values at offset 6 along each chain.
- `copy_record_advance_index`: Copies five 16-bit values from the stack into the output buffer pointed to by a1, advances a global index at offset a fixed address by 8, and stores two word indices into a table in a0 using d5 and d0 as offsets.
- `store_pair_and_swap_globals`: Stores two 16-bit values (d3 and d0) through a3 with post-increment, decrements d2 by 8, then reads two word indices from offsets -8 and -6 of the record in a1 and fetches words at offset 6 relative to each index from the table in a0; if the XOR of those two fetched words is nonzero it stores that result and the decremented d2 through a4.
- `frag_movea_bra_2`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a3, then jumps to another point in the code.
- `process_difference_table`: Clears bit 7 of a byte at an offset from a0 and d0, then enters a loop that reads two 16-bit values from offsets within the table in a0, XORs them, and if nonzero stores the result and the index into the buffer pointed to by a3.
- `frag_movea_bra_3`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a4, then jumps to another point in the code.
- `mark_and_collect_indices`: Enters an outer loop reading indices from a table pointed to by a2, and for each index follows a linked chain via offsets 0 and 2 in the structure at a0, setting bit 7 of a byte at offset 6 from a0.
- `traverse_linked_list_with_callbacks`: Walks a linked structure using pointers from global variables, reading 16-bit words at offsets within entries pointed to by a0.
- `frag_btst_bne_move_bra_2`: Short code fragment that tests bit d7 of d2, then branches if the last result was not zero, then copies d2 to the memory at a3 (advancing a3), then jumps to another point in the code.
- `traverse_table_and_mark_nodes`: Reads two word entries from a table at a0 indexed by d2, masks both with the low 15 bits, and tests bit 6 of a value read from offset 6 of the first entry.
- `traverse_and_mark_table_nodes`: Advances an offset by 2, stores it into a buffer at a5, reads a global word and sets bit 15 before writing it back into the table at a0.
- `frag_movea_bra_bclr_move_bpl_rts`: Short code fragment that copies a fixed memory address to a5, then jumps to another point in the code, then clears bit 7 of an indexed entry from a0, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was not negative, then returns.
- `frag_bclr_move_bpl_rts`: Short code fragment that clears bit 7 of an indexed entry from a0, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was not negative, then returns.
- `compute_line_intersection_quadrants`: Reads two pairs of 16-bit coordinates from table entries indexed by d0 and d1 in a0, computes the differences, then performs signed multiply-and-divide to find an intersection point along one segment.
- `compute_line_intersection`: It loads three shorts from a0 plus offsets d1 and d0, computes an intersection point by multiply and divide, sets flag bits in d4 from the signs of the computed values, and writes two coordinates plus a repeated coordinate and flag word into the buffer at a1.
- `compute_line_intersection_2`: It loads three shorts from a0 plus offsets d1 and d0, computes an intersection point by multiply and divide, sets flag bits in d4 from the signs of the computed values, and writes two coordinates plus their negation and a flag word into the buffer at a1.
- `interpolate_line_segment`: It loads three shorts from a0 plus offsets d1 and d0, derives an interpolated value by multiply and divide, sets a flag bit in d4 from the sign of twice the value, and writes two coordinates plus a repeated coordinate and flag word into the buffer at a1.
- `interpolate_linear_path`: It loads three shorts from a0 plus offsets d1 and d0, derives an interpolated value by multiply and divide, and writes a coordinate plus its interpolated value and negation and a zero flag word into the buffer at a1.
- `compute_intersection_with_slope_ratio`: Reads two 16-bit coordinate pairs from table entries indexed by d0 and d1 in a0, computes differences, then uses signed multiply-and-divide to project an intersection along one segment.
- `compute_intersection_adding_denominator`: Reads two coordinate pairs from table entries indexed by d0 and d1 in a0, computes differences, then adds the x-difference to the y-difference for the denominator instead of subtracting.
- `compute_intersection_with_vertical`: Reads two coordinate pairs from table entries indexed by d0 and d1 in a0, computes differences, then subtracts the y-difference from the y-component for the denominator.
- `compute_intersections_with_boundary`: Contains five sequential blocks.
- `compute_index_and_store_flags`: Reads two consecutive 16-bit values from a table indexed by d0 and d1, computes a divided-and-multiplied offset from a global at offset E9A4, sets bit 2 of a flag if the result is below the global at E9A8 and bit 3 if it is below the global at E9A6, then writes four 16-bit words through a1.
- `interpolate_and_clamp_flags`: The routine reads two 16-bit values from a table pointed to by a pointer and an index, computes a linearly interpolated 16-bit value between them using a fixed reference value, clamps the result with two global thresholds and builds a two-bit flag from the comparisons, then writes the reference value, the interpolated value, a constant and the flag to a short output buffer.
- `compute_index_and_store_values`: Reads two consecutive 16-bit values from a table indexed by d0 and d1, computes a divided-and-multiplied offset from a global at offset E9A8, and writes four 16-bit words through a1 with the computed value, the global value, the constant 1, and a cleared flag.
- `compute_index_and_store_values_2`: Reads two consecutive 16-bit values from a table indexed by d0 and d1, computes a divided-and-multiplied offset from a global at offset E9A8, and writes four 16-bit words through a1 with the computed value, the global value, the constant 1, and a cleared flag.
- `frag_movem_lea_move_bsr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 29 to d0, then copies the memory at a0 (advancing a0) to a fixed memory address, then calls another routine, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `initialize_sub_map_data_structures`: Reads eight 16-bit dimension counts from a global pointer into separate global variables, then computes cumulative byte offsets for six sub-tables by multiplying each count by its element size (2, 8, 8, 4, 6, 8 bytes).
- `frag_andi_move_cmp_beq_rts_ori`: Short code fragment that masks d2 with 65533, then masks d3 with 65533, then copies an indexed entry from a0 to d4, then compares d4 with an indexed entry from a0, then branches if the last result was zero, then compares d4 with an indexed entry from a0, then branches if the last result was zero, then returns, then merges 2 into d2, then returns.
- `tiny_ori_rts`: Small routine of 2 instructions that merges 2 into d2, then returns.
- `compare_and_orient_vector_pair`: Reads two 16-bit coordinate pairs from table entries indexed by d4 and d5 in a0, negates the y-components, then compares x and y values.
- `frag_move_eor_bpl_tst_rts`: Short code fragment that copies d0 to d4, then exclusive-ors d3 into d4, then copies d1 to d5, then exclusive-ors d2 into d5, then exclusive-ors d4 into d5, then branches if the last result was not negative, then tests d4, then returns.
- `frag_muls_sub_tst_rts`: Short code fragment that multiplies d3 by d0 (signed), then multiplies d2 by d1 (signed), then subtracts d2 from d3, then tests d3, then returns.
- `traverse_linked_list_checking_flags`: Walks a linked list indexed through a0 using word offsets at positions 0 and 2 of each node.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movea_bra_4`: Short code fragment that copies a fixed memory address to a5, then jumps to another point in the code.
- `check_linked_node_flags`: Reads two 16-bit values from offsets 2 and 0 in the table at a0 using index d0, follows a chain of two linked nodes by reading successive offsets, clears registers d4, d6, and sets d7 to -1.
- `frag_bset_tst_bmi_bra`: Short code fragment that sets bit 1 of d4, then tests an indexed entry from a0, then branches if the last result was negative, then sets bit 2 of d4, then jumps to another point in the code.
- `set_flags_and_compare_index`: Sets bit 3 of d4, ANDs d7 with d4, then sets the bit in d6 selected by d4.
- `frag_bsr_move_bpl_rts`: Short code fragment that calls another routine, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was not negative, then returns.
- `update_minimum_distance_and_init_object`: Computes a scaled squared distance from two 16-bit values read via an index into the structure in a0, compares it against a global variable at address a fixed address, and stores the new minimum if smaller.
- `populate_structure_from_table`: It stores the constant 16384 into the word at offset 16 of the structure pointed to by a0, then reads two words from a global table offset by a register-calculated amount and writes them plus their negation into several fields of that structure before restoring registers and returning.
- `initialize_object_from_table_entry`: Initializes a 17-word structure pointed to by a0 by setting offset 8 to 16384, loading two velocity components from a table at a fixed address indexed by d0 (one negated), and zeroing offsets 2, 6, 10, and 14.
- `initialize_object_with_table_velocities`: Initializes a structure pointed to by a0 by writing 16384 at offset 0, loading two velocity components from a table at a fixed address indexed by d0 (one negated into offset 14), and zeroing offsets 2, 6, and 12.
- `initialize_object_with_direct_velocities`: Initializes a structure pointed to by a0 by writing 16384 at offset 0, copying d0 into offsets 8 and 16, copying d1 into offset 10 and its negation into offset 14, and zeroing offsets 2, 6, and 12.
- `multiply_two_matrices_fully`: Multiplies two 3x3 matrices stored as 17-word structures indexed by d0, d1, and d2 from a base in a5.
- `transform_matrix_with_rotation`: Copies three words from offset 0-4 of the source in a0 directly to the destination in a1, then computes six transformed elements using d0 and d1 as scale factors.
- `transform_matrix_inverse_rotation`: Computes six output elements from the source matrix in a0 using scale factors d0 and d1.
- `transform_matrix_alternate_rotation`: Computes six output elements from the source matrix in a0 using scale factors d0 and d1.
- `frag_movem_move_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (4 times in a row), then copies the memory at a1 (advancing a1) to the memory at a1 (advancing a1), then restores saved registers from the stack, then returns.
- `apply_cascaded_matrix_transformations`: Saves all registers, then applies a chain of five matrix transformations to three structures at fixed addresses.
- `apply_partial_matrix_transformations`: Saves all registers, computes a masked index from two global variables by subtracting, adding 256, shifting right, negating, and masking with 511.
- `transform_coordinate_pairs_via_table`: Reads two pairs of 16-bit values from global variables and a word at offset 18 of the structure in a5 as an index, calls a table-lookup transformation routine, then stores the two result words back into globals.
- `compute_scaled_coordinate_pair`: Masks d2 with 1022, uses it as a byte offset into a table at a fixed address to read two 16-bit values (one at offset 0 and one at offset 256).
- `compute_scaled_coordinate_pair_negated`: Negates d2, then computes d4 as d0 times d3 plus d1 times the negated d2, and d3 as d1 times the original d3 minus d0 times the negated d2.
- `scale_and_divide_coordinates`: Squares the two 16-bit inputs in d0 and d1, passes the sum of one square and the other input to a subroutine at an absolute address, then shifts both original values left by 14 bits and divides each by the second input, returning the quotients in d2 and d3.
- `check_distance_against_threshold`: Reads two 32-bit values from offsets 6 and 10 of the structure in a5, subtracts corresponding global values at absolute addresses to compute signed differences (negating if negative), then compares both against the constant 5000; returns zero in d0 only when both differences are below that threshold, otherwise branches out.
- `return_constant`: Returns the constant 1 in d0 to the caller without any other effect.
- `compute_distance_and_update_scroll`: Reads two coordinate pairs from offsets 6 and 10 of the structure in a5, subtracts hardware register values to get deltas, squares each delta, sums them, and calls a routine through a jump table.
- `update_scroll_position_with_clamp`: Stores 600 into a global word, then loads two scroll-position words from a table indexed by a global offset.
- `scale_and_clamp_structure_coords`: Reads two coordinates from a structure and compares them with earlier stored values, returning early when they match, otherwise scaling them, clamping the result, and storing it back.
- `increment_then_scale_structure`: Increments a global word, reads two values from a structure, negates a register when a fourth register is negative, calls a scaling routine, stores both registers back, and calls another routine before returning.
- `scale_and_accumulate_position`: Reads three 16-bit values from offsets 22, 24 and 26 of the structure in a5, multiplies the values at offsets 24 and 26 by the value at offset 22, sign-extends the high words, and adds the results to the 32-bit fields at offsets 6 and 10 of the same structure.
- `check_abs_value_range`: Reads two 32-bit values from offsets 28 and 32 of the structure in a5, takes the absolute value of each after subtracting the reference values at offsets 6 and 10, and returns 1 only when both absolute values are at least the constant at 1B548, otherwise it returns 0.
- `frag_moveq_rts_movem_move_mulu_lea_adda`: Short code fragment that loads 1 into d0, then returns, then saves registers on the stack, then loads 0 into d0, then copies a fixed memory address to d0, then multiplies d0 by 74 (unsigned), then loads the address of a fixed memory address into a0, then adds d0 to a0, then loads 0 into d7, then copies the memory at an offset from a0 to d7.

### Midwinter (1990)(MicroProse)(De)[cr Supplex].adf bytes 720896-726016 (code never loaded by a reference run)

- `compute_weighted_table_adjustment`: Divides a state word by a table-derived divisor and combines it with the result of an unnamed routine.
- `copy_structure_fields`: Sets bits 6 and 7 of two hardware registers, zeroes a byte at offset 26 of the structure in a5, and copies three fields from a source structure into offsets 6, 10, and 24 of the destination structure before returning.
- `lookup_even_index_table_word`: Masks the input word to an even index and returns the 16-bit entry of a constant table at that index.
- `update_object_coordinate_fields`: Looks up a value from an array indexed by the low three bits of a computed value and stores it in an object field.
