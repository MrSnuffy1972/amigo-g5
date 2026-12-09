# Game 3345 (Defenders of the Earth): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03345). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (920100 top-level bytes in 20 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 24 of 24 units identical (bytes and relocations), 37 raw-word lines |
| Functions named and described | pass, 124 of 124 named (0 author symbols), 124 of 124 described (56 by rule, 61 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1154 of 1154 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 12288 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4304 of 4304 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 640 |
| code | 32526 |
| data | 787604 |
| padding | 2 |
| unused | 99328 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Defenders of the Earth.adf:bootblock | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3281 | 33 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 330 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 67 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 67 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 41 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Defenders of the Earth.adf bytes 78848-79360 (code never loaded by a reference run) | 1 | 0 | 0 |
| Defenders of the Earth.adf bytes 101376-106496 (code never loaded by a reference run) | 1 | 250 | 15 |
| Defenders of the Earth.adf bytes 123904-129024 (code never loaded by a reference run) | 1 | 28 | 2 |
| Defenders of the Earth.adf bytes 135168-136704 (code never loaded by a reference run) | 1 | 62 | 1 |

## Cases handled

- Defenders of the Earth/Defenders of the Earth.adf: custom-format (non-DOS) disk, 1564 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 836 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 198 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 38 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 38 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 29 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 2 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Defenders of the Earth/Defenders of the Earth.adf: bytes 78848-79360 look like code no run loaded: recovered position-independently (load address unknown)
- Defenders of the Earth/Defenders of the Earth.adf: bytes 101376-106496 look like code no run loaded: recovered position-independently (load address unknown)
- Defenders of the Earth/Defenders of the Earth.adf: bytes 123904-129024 look like code no run loaded: recovered position-independently (load address unknown)
- Defenders of the Earth/Defenders of the Earth.adf: bytes 135168-136704 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-lgpc02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-k2-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-k2-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- Defenders of the Earth/Defenders of the Earth.adf: 4 logged loads cover 12288 bytes of the image
- Defenders of the Earth/Defenders of the Earth.adf: 31 track-loaded blocks found in recovered runtime segments and classified through them
- Defenders of the Earth/Defenders of the Earth.adf: blocks 22-31 (bytes 11264-16384) outside the filesystem hold data, not code (opcode density 0.032, entropy 5.41)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 33-42 (bytes 16896-22016) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.06)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 44-48 (bytes 22528-25088) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.14)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 55-64 (bytes 28160-33280) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.73)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 67-74 (bytes 34304-38400) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.96)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 77-86 (bytes 39424-44544) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.31)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 93-97 (bytes 47616-50176) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.22)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 99-108 (bytes 50688-55808) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.52)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 110-111 (bytes 56320-57344) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.69)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 118-119 (bytes 60416-61440) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.16)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 121-130 (bytes 61952-67072) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.74)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 132-141 (bytes 67584-72704) outside the filesystem hold data, not code (opcode density 0.012, entropy 3.45)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 143-152 (bytes 73216-78336) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.16)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 156-163 (bytes 79872-83968) outside the filesystem hold data, not code (opcode density 0.013, entropy 2.70)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 165-174 (bytes 84480-89600) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.26)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 176-185 (bytes 90112-95232) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.66)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 187-196 (bytes 95744-100864) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.35)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 209-218 (bytes 107008-112128) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.13)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 220-229 (bytes 112640-117760) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.82)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 231-240 (bytes 118272-123392) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.25)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 253-262 (bytes 129536-134656) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.31)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 275-284 (bytes 140800-145920) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.30)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 294-294 (bytes 150528-151040) outside the filesystem hold data, not code (opcode density 0.047, entropy 5.07)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 297-306 (bytes 152064-157184) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.86)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 319-328 (bytes 163328-168448) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.75)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 334-339 (bytes 171008-174080) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.37)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 341-350 (bytes 174592-179712) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.41)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 352-361 (bytes 180224-185344) outside the filesystem hold data, not code (opcode density 0.005, entropy 3.26)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 363-372 (bytes 185856-190976) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.94)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 374-383 (bytes 191488-196608) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.60)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 385-394 (bytes 197120-202240) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.32)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 396-405 (bytes 202752-207872) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.17)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 407-416 (bytes 208384-213504) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.30)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 418-427 (bytes 214016-219136) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.49)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 429-438 (bytes 219648-224768) outside the filesystem hold data, not code (opcode density 0.009, entropy 5.99)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 440-449 (bytes 225280-230400) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.44)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 451-460 (bytes 230912-236032) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.99)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 462-471 (bytes 236544-241664) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.75)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 473-482 (bytes 242176-247296) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.97)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 484-493 (bytes 247808-252928) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.69)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 495-504 (bytes 253440-258560) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.97)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 506-515 (bytes 259072-264192) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.97)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 517-526 (bytes 264704-269824) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.95)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 528-537 (bytes 270336-275456) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.88)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 539-548 (bytes 275968-281088) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.38)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 550-559 (bytes 281600-286720) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.01)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 561-561 (bytes 287232-287744) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.24)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 563-567 (bytes 288256-290816) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.36)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 569-570 (bytes 291328-292352) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.48)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 572-581 (bytes 292864-297984) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.65)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 583-592 (bytes 298496-303616) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.98)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 594-603 (bytes 304128-309248) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.49)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 605-610 (bytes 309760-312832) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.84)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 612-614 (bytes 313344-314880) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.06)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 616-625 (bytes 315392-320512) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.89)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 627-636 (bytes 321024-326144) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.26)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 638-647 (bytes 326656-331776) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.15)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 649-658 (bytes 332288-337408) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.36)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 660-669 (bytes 337920-343040) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.65)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 671-677 (bytes 343552-347136) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.13)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 679-680 (bytes 347648-348672) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.03)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 682-691 (bytes 349184-354304) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.81)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 693-702 (bytes 354816-359936) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.27)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 704-713 (bytes 360448-365568) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.56)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 715-724 (bytes 366080-371200) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.08)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 726-735 (bytes 371712-376832) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.87)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 737-746 (bytes 377344-382464) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.46)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 748-757 (bytes 382976-388096) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.68)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 759-768 (bytes 388608-393728) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.59)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 770-779 (bytes 394240-399360) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.31)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 781-790 (bytes 399872-404992) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.54)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 792-801 (bytes 405504-410624) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.51)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 803-812 (bytes 411136-416256) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.20)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 814-823 (bytes 416768-421888) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.70)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 825-834 (bytes 422400-427520) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.68)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 836-845 (bytes 428032-433152) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.82)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 847-856 (bytes 433664-438784) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.53)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 858-867 (bytes 439296-444416) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.05)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 869-878 (bytes 444928-450048) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.99)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 880-889 (bytes 450560-455680) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.04)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 891-900 (bytes 456192-461312) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.66)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 902-911 (bytes 461824-466944) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.23)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 913-922 (bytes 467456-472576) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.47)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 924-933 (bytes 473088-478208) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.24)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 935-944 (bytes 478720-483840) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.57)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 946-955 (bytes 484352-489472) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.54)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 957-966 (bytes 489984-495104) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.59)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 968-977 (bytes 495616-500736) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.19)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 979-988 (bytes 501248-506368) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.13)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 990-999 (bytes 506880-512000) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.86)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1001-1010 (bytes 512512-517632) outside the filesystem hold data, not code (opcode density 0.016, entropy 5.91)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1012-1021 (bytes 518144-523264) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.55)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1023-1032 (bytes 523776-528896) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.91)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1034-1043 (bytes 529408-534528) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.90)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1045-1054 (bytes 535040-540160) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.48)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1056-1065 (bytes 540672-545792) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.31)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1067-1076 (bytes 546304-551424) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.62)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1078-1087 (bytes 551936-557056) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.92)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1089-1098 (bytes 557568-562688) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.78)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1100-1109 (bytes 563200-568320) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.79)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1111-1120 (bytes 568832-573952) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.70)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1122-1129 (bytes 574464-578560) outside the filesystem hold data, not code (opcode density 0.009, entropy 5.90)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1133-1142 (bytes 580096-585216) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.54)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1149-1153 (bytes 588288-590848) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.28)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1155-1164 (bytes 591360-596480) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.82)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1166-1171 (bytes 596992-600064) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.15)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1173-1175 (bytes 600576-602112) outside the filesystem hold data, not code (opcode density 0.017, entropy 5.76)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1177-1186 (bytes 602624-607744) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.68)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1188-1197 (bytes 608256-613376) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.83)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1199-1208 (bytes 613888-619008) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.78)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1210-1219 (bytes 619520-624640) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.85)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1221-1230 (bytes 625152-630272) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.58)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1232-1241 (bytes 630784-635904) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.83)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1243-1252 (bytes 636416-641536) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.72)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1254-1263 (bytes 642048-647168) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.50)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1265-1274 (bytes 647680-652800) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.88)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1276-1285 (bytes 653312-658432) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.45)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1287-1296 (bytes 658944-664064) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.51)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1298-1307 (bytes 664576-669696) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.33)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1309-1318 (bytes 670208-675328) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.11)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1320-1329 (bytes 675840-680960) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.29)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1331-1340 (bytes 681472-686592) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.00)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1342-1351 (bytes 687104-692224) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.74)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1353-1362 (bytes 692736-697856) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.13)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1364-1373 (bytes 698368-703488) outside the filesystem hold data, not code (opcode density 0.000, entropy 7.11)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1375-1384 (bytes 704000-709120) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.23)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1386-1395 (bytes 709632-714752) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.67)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1397-1406 (bytes 715264-720384) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.54)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1408-1417 (bytes 720896-726016) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.24)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1430-1439 (bytes 732160-737280) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.00)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1441-1450 (bytes 737792-742912) outside the filesystem hold data, not code (opcode density 0.000, entropy 7.19)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1452-1461 (bytes 743424-748544) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.70)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1463-1472 (bytes 749056-754176) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.95)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1474-1483 (bytes 754688-759808) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.82)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1485-1494 (bytes 760320-765440) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.73)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1496-1505 (bytes 765952-771072) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.73)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1507-1516 (bytes 771584-776704) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.79)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1518-1527 (bytes 777216-782336) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.00)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1529-1538 (bytes 782848-787968) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.28)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1540-1549 (bytes 788480-793600) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.46)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1551-1560 (bytes 794112-799232) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.56)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1562-1571 (bytes 799744-804864) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.03)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1573-1582 (bytes 805376-810496) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.06)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1584-1593 (bytes 811008-816128) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.61)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1595-1604 (bytes 816640-821760) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.18)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1606-1615 (bytes 822272-827392) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.78)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1617-1626 (bytes 827904-833024) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.75)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1628-1637 (bytes 833536-838656) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.28)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1639-1648 (bytes 839168-844288) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.66)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1650-1659 (bytes 844800-849920) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.11)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1661-1670 (bytes 850432-855552) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.25)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1672-1681 (bytes 856064-861184) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.98)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1683-1692 (bytes 861696-866816) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.65)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1694-1703 (bytes 867328-872448) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.59)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1705-1714 (bytes 872960-878080) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.99)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1716-1725 (bytes 878592-883712) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.89)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1727-1736 (bytes 884224-889344) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.15)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1738-1747 (bytes 889856-894976) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.57)
- Defenders of the Earth/Defenders of the Earth.adf: blocks 1749-1758 (bytes 895488-900608) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.51)
- 2 never-loaded region(s), 5632 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 12288 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Defenders of the Earth.adf:bootblock

- `frag_move_movem_pea_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies several registers to or from memory (2 times in a row), then pushes the address of the memory at an offset from a4 onto the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `reset_scene_and_run_state_dispatch`: Clears an 8000-word table at a fixed address, initializes eight entries with a constant word and zero, stores pointer values into four structure fields at offsets 2 and 6 from a base in a5, copies a block of data from ROM to a buffer when a global flag is zero or negative, then enters a polling loop waiting for a byte equal to 'h' at offset 6 of the structure in a6.
- `decrement_entity_timers_and_respawn`: Decrements a word counter at global offset 4656; when it reaches zero, resets it to 3 and checks bit 0 of a byte at offset 465b.
- `frag_subq_bne_addq_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then adds 4 to a fixed memory address, then returns.
- `update_entity_state_machine`: Reads a state index from a global variable at offset 4658, uses it to look up a word in a jump table and adds that value to the 16-bit field at offset 4 of the structure pointed to by a0, then increments the state index (wrapping at 40).
- `update_four_scroll_layer_offsets`: Clears several word fields in the structure pointed to by a6 (offsets 64 through 102), then updates four independent scrolling layer offset variables stored in global memory.
- `update_display_and_status`: Reads a packed 32-bit value from a global variable, extracts successive 4-bit nibbles shifted left by 6 to index into a tile table at absolute address a fixed address, and writes the resulting tile pointer along with scroll/control words into offsets 64 through 88 of the structure pointed to by a6, repeating this for each nibble while checking bit 6 of the status byte at offset 2.
- `process_enemy_wave_state`: Manages enemy wave state using countdown timers, spawning enemies from tables at offsets 38988 and 39036, checking a 12-byte formation array for active entries not equal to -1, calling two subroutines, and resetting counters when waves complete.
- `search_terminator_in_byte_table`: Sequentially compares successive bytes read through pointer a4 against the value in d0, advancing a4 by one byte after each comparison.
- `update_entity_spawn_and_lifecycle`: Loads an entity pointer from a global address, reads its x-coordinate and checks it against a scroll window defined by a global offset minus 32 and plus 330.
- `manage_wave_spawn_countdown`: First checks a global word at an absolute address; if nonzero it decrements it and returns.
- `initialize_entity_by_type`: Based on the type value in d6, writes an entity identifier, position coordinates, dimensions, animation or behavior flags, and size parameters into a structure pointed to by a5.
- `initialize_entity_by_type_2`: Searches an entity table for a free slot by scanning for a zero type field, reads a type value from a global variable and negates it, then uses a counter to cycle through spawn positions (left or right edge).
- `update_sprite_table_directional`: Checks a global flag; if nonzero, loads a speed value from a global word and negates it based on the sign of another global variable.
- `update_sprite_directional_movement`: Processes sprite movement by adjusting its vertical position based on a direction value, decrementing a step counter at offset 18 of the structure in a1, and loading new animation frame data from a table when the counter reaches zero.
- `process_sprite_state_counter`: Reads a 16-bit counter from the structure in a1 and branches on its value: when it equals 100, sets a global variable to 255; when it is between -11 and 11 inclusive, adds 1000 to the counter, clears offset 20 of the structure, looks up a table entry indexed by the counter shifted left by 3, stores two longwords from that entry into offsets 10 and 14 of the structure, and subtracts 2 from the word at offset 4.
- `process_sprite_with_bcd_counter`: A large routine that processes a sprite by reading its 16-bit state counter via a helper call, performing four BCD byte additions from a buffer pointed to by a0, and initializing a sprite decompression pass by raising interrupt priority and configuring DMA and bit-plane control registers.
- `check_flags_set_sprite_fields`: Tests two global words and branches if either is zero.
- `allocate_sprite_slots_from_pool`: Checks several global flags and exits if conditions are not met.
- `process_alternate_sprite_state`: A medium-sized routine that similarly reads a 16-bit sprite state counter through a helper call, adds four BCD bytes from a buffer in a0 using another helper, and initializes a decompression pass by setting interrupt priority to 39 and writing DMA enable and bit-plane control registers at offset 150 of the structure in a6.
- `frag_move_rts_2`: Short code fragment that copies 340 to a fixed memory address, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then returns.
- `initialize_sprite_decompression_only`: A routine that calls only the sprite decompression initialization helper, which raises interrupt priority to 39, sets DMA enable and bit-plane control registers at offset 150 of the structure in a6, and clears a global variable; it does not process state counters or perform BCD additions.
- `add_four_bcd_bytes`: Clears the extend flag then performs four successive abcd.b operations, adding bytes from the buffer pointed to by a0 (in reverse order) into consecutive bytes of a BCD accumulator at a fixed address relative to a1, propagating carries through all four digits.
- `init_sprite_decompression_pass`: Raises the interrupt priority to 39, sets DMA enable and bit-plane control registers at offset 150 of the structure in a6, clears a global variable then stores d2 into the adjacent global word.
- `set_ciab_port_bits_wait_joystick`: Reads two 16-bit values from consecutive global words, sets corresponding bits in a byte stored to a third global word, then writes to CIAB peripheral data register B at offset 256 of the chip memory at a fixed address: first 255, then 127, then the bitwise complement of the computed byte OR'd with 128.
- `frag_move_rts`: Short code fragment that copies 255 to the memory at an offset from a4, then copies 191 to the memory at an offset from a4, then copies 223 to the memory at an offset from a4, then copies 239 to the memory at an offset from a4, then copies 247 to the memory at an offset from a4, then copies 255 to the memory at an offset from a4, then returns.
- `frag_btst_beq_moveq_bsr_bra_clr_rts`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then loads 1 into d0, then calls another routine, then jumps to another point in the code, then clears a fixed memory address, then returns.
- `frag_move_tst_bpl_bsr_sub_beq_add_neg`: Short code fragment that copies d0 to d6, then tests a fixed memory address, then branches if the last result was not negative, then calls another routine, then subtracts a fixed memory address from d6, then branches if the last result was zero, then adds d6 to a fixed memory address, then copies d6 to d0, then branches if the last result was not negative, then negates d0.
- `write_alternating_bitmask_with_delay`: Reads a global byte and ORs it with 128 or 130 depending on the path taken.
- `iterate_sprite_decompression_passes`: Decrements d1 as a pass counter and loops over sprite descriptors, calling a decompression routine and then a validation routine for each one; if either returns negative the error path decrements a global retry counter at offset 42702 (initialized to 8), setting a flag byte at offset 42698 when it reaches zero.
- `initialize_audio_and_wait_flag`: Stores several values into fields of the structure in a6: 16384 at offset 36, 2 at offset 156, an absolute address at offset 32, and constants at offsets 158 and 126.
- `decompress_bitplane_sprite_data`: Scans a source buffer starting at an absolute address for pairs of marker words (value 17289) to locate sprite descriptors.
- `frag_move_subq_eor_dbra_and_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then subtracts 2 from d1, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with d5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_dma_and_audio_registers`: Writes a pattern of a fixed address and a fixed address followed by zeros into chip RAM starting near the end of the code segment, then sets byte fields at offsets 2436 and 2480 to -1.
- `allocate_audio_channel`: Selects one of four audio channels by comparing a requested priority against active channel priorities, then stops an existing channel's DMA if needed.
- `initialize_dma_command_dispatch`: Initializes registers d5, d4, d3, d2, and d0 to constants 255, 0, 16, 15, and 0 respectively, loads the address of the DMA control register into a6 and a table address into a5.
- `frag_tst_beq_lea_bra`: Short code fragment that tests the memory at a3 (advancing a3), then branches if the last result was zero, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `frag_tst_beq_lea_bra_2`: Short code fragment that tests the memory at a3 (advancing a3), then branches if the last result was zero, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `frag_tst_beq_lea_bra_3`: Short code fragment that tests the memory at a3, then branches if the last result was zero, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `decode_command_byte_stream`: Reads bytes from a fixed data buffer via a0, comparing each against the limit in d3.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `copy_bytes_to_struct_and_jump`: Advances the source pointer in a0 by one byte, then copies three bytes from the buffer at a0 into a local table built on the stack via a1.
- `load_audio_extended_sprite_block`: Loads a table address into a1, copies two bytes from the command stream in a0, reads back a word pointer, adds the chip-memory base in a5, and stores the resulting longword at offset 42 of the structure in a6 plus a following word at offset 46.
- `frag_move_beq_suba_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then copies the memory at a0 to d0, then subtracts d0 from a0, then jumps to another point in the code.
- `frag_move_addq_bra_jmp`: Short code fragment that copies d5 to the memory just below a0 (moving a0 down), then adds 2 to a0, then jumps to another point in the code, then copies d4 to the memory at an offset from a6, then copies 4 to the memory at a6, then copies d4 to the memory at an offset from a5, then jumps to the address in a4.
- `frag_move_jmp`: Short code fragment that copies d4 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `store_state_and_dispatch`: Stores d4 as a word at offset 50 of the structure in a6, writes 4 as a word at offset 0 of a6, saves a0 at offset 1154 of a5, then tail-jumps through a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_with_shifted_index_lookup`: Shifts d1 right by 3 and stores the result at offset 16 of the structure in a6.
- `frag_move_jmp_5`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_direction_and_dispatch`: Stores d1 at offset 16 of the structure in a6, then computes zero minus the low byte of d2; if non-negative it loads a word from a table indexed by twice that value into offset 18, otherwise stores d4 there.
- `frag_move_jmp_3`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_shifted_value_and_dispatch`: Stores d1 shifted right by 3 at offset 16 of the structure in a6, then computes an index from d2 and either loads a word from a lookup table into offset 18 or stores d4 there.
- `frag_move_jmp_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_direction_and_dispatch`: Stores d1 at offset 16 of the structure in a6, then computes zero minus the low byte of d2; if non-negative it loads a word from a table indexed by twice that value into offset 18, otherwise stores d4 there.
- `frag_move_jmp_3`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `add_constant_and_table_lookup`: Adds 15 to d0 in byte mode; if the result is non-negative it doubles d0, reads a word from a local table into offset 18 of a6, saves a0 at offset 1414 of a5, and tail-jumps through a4.
- `frag_move_jmp_4`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_with_byte_sum_table_lookup`: Adds d1 to d0 as bytes and if the result is non-negative, doubles it for a word index into a jump table loaded via a PC-relative lea, storing the looked-up word at offset 18 of a6.
- `frag_move_jmp_6`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `decode_bytes_compute_and_dispatch`: Reads three bytes from consecutive offsets in a0 and concatenates them into a global variable, then stores the sum of that value and a5 at offset 20 of a6.
- `frag_move_jmp_7`: Short code fragment that copies d4 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `frag_move_jmp_8`: Short code fragment that copies d4 to the memory at an offset from a6, then copies 1 to the memory at a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `parse_byte_stream_dispatch_commands`: Loads a pointer to a byte stream at absolute address and reads bytes in a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_shifted_value_table_lookup`: Shifts d1 right by 3 and stores the result at offset 32 of the structure in a6.
- `frag_move_jmp_9`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_value_and_dispatch_table_entry`: Stores d1 at offset 32 of the structure in a6, then computes zero minus d2 as a byte index; if non-negative it doubles the index and loads a word from a jump table into offset 34 of the structure in a6, otherwise stores d4 there.
- `frag_move_jmp_10`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_shifted_value_table_lookup`: Shifts d1 right by 3 and stores the result at offset 32 of the structure in a6.
- `frag_move_jmp_9`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_with_register_byte_sum`: Adds d1 to the low byte of d0 and checks the sign; if non-negative it doubles the result and loads a word from a jump table into offset 34 of the structure in a6, otherwise stores d4 there.
- `frag_move_jmp_11`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `build_state_and_dispatch_entry`: Reads three bytes from offsets 1 through 3 of the buffer in a0 to form a 32-bit value stored into a global variable, then adds that value to a5 and stores the result at offset 29 of the structure in a6.
- `frag_move_jmp_12`: Short code fragment that copies d4 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `frag_move_jmp_13`: Short code fragment that copies d4 to the memory at an offset from a6, then copies 2 to the memory at a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `parse_opcode_stream_from_buffer`: Loops reading bytes from an absolute buffer starting at address c5fe1; if a byte is greater than or equal to d3 it reads a word from the structure in a5 indexed by the accumulated value, shifts it right by 5 into offset 64 of the structure in a6, then performs a table lookup using zero minus d2 into offset 66 and tail-jumps through a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `shift_value_and_dispatch_entry`: Shifts d1 right by 3 bits and stores the result at offset 64 of the structure in a6, then computes 25 minus d2 as a byte index; if non-negative it doubles the index and loads a word from a jump table into offset 66 of the structure in a6, otherwise stores d4 there.
- `frag_move_jmp_14`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_raw_value_and_dispatch_entry`: Stores d1 directly at offset 64 of the structure in a6, then computes zero minus d2 as a byte index; if non-negative it doubles the index and loads a word from a jump table into offset 66 of the structure in a6, otherwise stores d4 there.
- `frag_move_jmp_15`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_with_thirteen_offset_second`: Adds 13 to the low byte of d0 and checks the sign; if non-negative it doubles the result and loads a word from a jump table into offset 66 of the structure in a6, otherwise stores d4 there.
- `frag_move_jmp_16`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_with_register_sum_second_group`: Adds d1 to the low byte of d0 and checks the sign; if non-negative it doubles the result and loads a word from a jump table into offset 66 of the structure in a6, otherwise stores d4 there.
- `frag_move_jmp_17`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `store_sprite_frame_and_advance_pointer`: Reads four bytes from the buffer in a0, combines them into a 32-bit value stored into a global variable, then adds that value to a base pointer and writes the sum to offset 29 of the structure in a6.
- `frag_move_jmp_18`: Short code fragment that copies d4 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `frag_move_jmp_19`: Short code fragment that copies d4 to the memory at an offset from a6, then copies 8 to the memory at a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Defenders of the Earth.adf bytes 101376-106496 (code never loaded by a reference run)

- `add_16bit_values_with_carry`: Reads two pairs of bytes from a table and performs 16-bit addition with carry propagation using roxl.b and addx.b.
- `frag_move_addq_andi_rts`: Short code fragment that copies a location in the code to d0 (2 times in a row), then adds 2 to a fixed memory address, then masks a fixed memory address with 127, then returns.
- `initialize_sprite_table_entries`: Loops 128 times, calling another routine each iteration and storing the returned byte into a table pointed to by a0.
- `or_combine_words_replicate_output`: Loops d7+1 times, reading four 16-bit words from the source in a2 and OR-ing them together into d1, then writing that combined word as four consecutive 16-bit values to the destination in a3.
- `or_combine_longs_replicate_output`: Loops d7+1 times, reading four 32-bit longs from the source in a2 and OR-ing them together into d1, then writing that combined long as four consecutive 32-bit values to the destination in a3.
- `or_combine_mixed_width_replicate_output`: Loops d7+1 times, reading three pairs of a 32-bit long and a 16-bit word from the source in a2, OR-ing the longs into d3 and the words into d2.
- `or_combine_dual_long_replicate_output`: Loops d7+1 times, reading eight 32-bit longs from the source in a2.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 919 to d7, then calls another routine, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 599 to d7, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 335 to d7, then calls another routine, then loads the address of a fixed memory address into a2, then copies 41 to d7, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 209 to d7, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_4`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 251 to d7, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_5`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 80 to d7, then calls another routine, then returns.
- `combine_and_replicate_chipset_data`: Loads ten-word blocks from a source table in chip memory, OR-folds three overlapping groups of longs and words into d3, d4, and d5, then writes the combined result four times consecutively to a destination buffer via a3.
- `frag_lea_move_bsr_rts_6`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 511 to d7, then calls another routine, then returns.
- `unpack_data_and_set_display_mode`: Calls three sub-routines in sequence to process data from two source buffers (at chip RAM offsets a fixed address and a fixed address) with iteration counts of 125, 17, and 43.

### Defenders of the Earth.adf bytes 123904-129024 (code never loaded by a reference run)

- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads 30 into d7, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `frag_move_lsr_andi_lsl_lea_adda_ror_rts`: Short code fragment that copies d1 to d0, then shifts d1 right by 4, then masks d0 with 15, then shifts d0 left by 5, then loads the address of a location in the code into a0, then adds d0 to a0, then copies a fixed memory address to d0, then copies an indexed entry from a0 to d0, then rotates d0 right by 4, then returns.

### Defenders of the Earth.adf bytes 135168-136704 (code never loaded by a reference run)

- `update_counter_states`: Updates multiple counter values in a structure based on comparison results and bit operations, with conditional branches that modify counters and update state flags.
