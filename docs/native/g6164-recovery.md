# Game 6164 (defenders of the earth (1990)(enigma variations)[cr pna]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06164). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (920098 top-level bytes in 19 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 23 of 23 units identical (bytes and relocations), 37 raw-word lines |
| Functions named and described | pass, 125 of 125 named (0 author symbols), 125 of 125 described (59 by rule, 62 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1106 of 1106 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 12288 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4364 of 4364 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 640 |
| code | 32936 |
| data | 785142 |
| padding | 4 |
| unused | 101376 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf:bootblock | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3304 | 35 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 333 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 72 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 67 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 43 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf bytes 78848-79360 (code never loaded by a reference run) | 1 | 0 | 0 |
| Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf bytes 101376-106496 (code never loaded by a reference run) | 1 | 307 | 17 |
| Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf bytes 123904-129024 (code never loaded by a reference run) | 1 | 0 | 0 |
| Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf bytes 135168-136704 (code never loaded by a reference run) | 1 | 62 | 1 |

## Cases handled

- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: custom-format (non-DOS) disk, 1560 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 836 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 152 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 39 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 38 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m3000): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 29 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: bytes 78848-79360 look like code no run loaded: recovered position-independently (load address unknown)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: bytes 101376-106496 look like code no run loaded: recovered position-independently (load address unknown)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: bytes 123904-129024 look like code no run loaded: recovered position-independently (load address unknown)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: bytes 135168-136704 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-rs-m3000)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-rs-m3000)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-rs-m3000)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address (play-rs-m3000)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address and runtime segment an address (play-rs-m3000)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m3000) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: 4 logged loads cover 12288 bytes of the image
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: 31 track-loaded blocks found in recovered runtime segments and classified through them
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 22-31 (bytes 11264-16384) outside the filesystem hold data, not code (opcode density 0.032, entropy 5.41)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 33-42 (bytes 16896-22016) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.06)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 44-48 (bytes 22528-25088) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.14)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 55-64 (bytes 28160-33280) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.73)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 67-74 (bytes 34304-38400) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.96)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 77-86 (bytes 39424-44544) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.31)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 93-97 (bytes 47616-50176) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.22)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 99-108 (bytes 50688-55808) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.52)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 110-111 (bytes 56320-57344) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.69)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 118-119 (bytes 60416-61440) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.16)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 121-130 (bytes 61952-67072) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.74)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 132-141 (bytes 67584-72704) outside the filesystem hold data, not code (opcode density 0.012, entropy 3.45)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 143-152 (bytes 73216-78336) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.16)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 156-163 (bytes 79872-83968) outside the filesystem hold data, not code (opcode density 0.013, entropy 2.70)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 165-174 (bytes 84480-89600) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.26)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 176-185 (bytes 90112-95232) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.66)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 187-196 (bytes 95744-100864) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.35)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 209-218 (bytes 107008-112128) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.13)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 220-229 (bytes 112640-117760) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.82)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 231-240 (bytes 118272-123392) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.25)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 253-262 (bytes 129536-134656) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.31)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 275-284 (bytes 140800-145920) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.30)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 294-294 (bytes 150528-151040) outside the filesystem hold data, not code (opcode density 0.047, entropy 5.07)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 297-306 (bytes 152064-157184) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.86)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 319-328 (bytes 163328-168448) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.75)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 334-339 (bytes 171008-174080) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.37)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 341-350 (bytes 174592-179712) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.41)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 352-361 (bytes 180224-185344) outside the filesystem hold data, not code (opcode density 0.005, entropy 3.26)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 363-372 (bytes 185856-190976) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.94)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 374-383 (bytes 191488-196608) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.60)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 385-394 (bytes 197120-202240) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.32)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 396-405 (bytes 202752-207872) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.17)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 407-416 (bytes 208384-213504) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.30)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 418-427 (bytes 214016-219136) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.49)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 429-438 (bytes 219648-224768) outside the filesystem hold data, not code (opcode density 0.009, entropy 5.99)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 440-449 (bytes 225280-230400) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.44)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 451-460 (bytes 230912-236032) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.99)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 462-471 (bytes 236544-241664) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.75)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 473-482 (bytes 242176-247296) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.97)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 484-493 (bytes 247808-252928) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.69)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 495-504 (bytes 253440-258560) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.97)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 506-515 (bytes 259072-264192) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.97)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 517-526 (bytes 264704-269824) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.95)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 528-537 (bytes 270336-275456) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.88)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 539-548 (bytes 275968-281088) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.38)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 550-559 (bytes 281600-286720) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.01)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 561-561 (bytes 287232-287744) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.24)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 563-567 (bytes 288256-290816) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.36)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 569-570 (bytes 291328-292352) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.48)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 572-581 (bytes 292864-297984) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.65)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 583-592 (bytes 298496-303616) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.98)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 594-603 (bytes 304128-309248) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.49)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 605-610 (bytes 309760-312832) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.84)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 612-614 (bytes 313344-314880) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.06)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 616-625 (bytes 315392-320512) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.89)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 627-636 (bytes 321024-326144) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.26)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 638-647 (bytes 326656-331776) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.15)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 649-658 (bytes 332288-337408) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.36)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 660-669 (bytes 337920-343040) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.65)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 671-677 (bytes 343552-347136) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.13)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 679-680 (bytes 347648-348672) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.03)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 682-691 (bytes 349184-354304) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.81)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 693-702 (bytes 354816-359936) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.27)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 704-713 (bytes 360448-365568) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.56)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 715-724 (bytes 366080-371200) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.08)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 726-735 (bytes 371712-376832) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.87)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 737-746 (bytes 377344-382464) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.46)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 748-757 (bytes 382976-388096) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.68)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 759-768 (bytes 388608-393728) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.59)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 770-779 (bytes 394240-399360) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.31)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 781-790 (bytes 399872-404992) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.54)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 792-801 (bytes 405504-410624) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.51)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 803-812 (bytes 411136-416256) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.20)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 814-823 (bytes 416768-421888) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.70)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 825-834 (bytes 422400-427520) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.68)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 836-845 (bytes 428032-433152) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.82)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 847-856 (bytes 433664-438784) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.53)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 858-867 (bytes 439296-444416) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.05)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 869-878 (bytes 444928-450048) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.99)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 880-889 (bytes 450560-455680) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.04)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 891-900 (bytes 456192-461312) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.66)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 902-911 (bytes 461824-466944) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.23)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 913-922 (bytes 467456-472576) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.47)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 924-933 (bytes 473088-478208) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.24)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 935-944 (bytes 478720-483840) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.57)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 946-955 (bytes 484352-489472) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.54)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 957-966 (bytes 489984-495104) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.59)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 968-977 (bytes 495616-500736) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.19)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 979-988 (bytes 501248-506368) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.13)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 990-999 (bytes 506880-512000) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.86)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1001-1010 (bytes 512512-517632) outside the filesystem hold data, not code (opcode density 0.016, entropy 5.91)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1012-1021 (bytes 518144-523264) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.55)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1023-1032 (bytes 523776-528896) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.91)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1034-1043 (bytes 529408-534528) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.90)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1045-1054 (bytes 535040-540160) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.48)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1056-1065 (bytes 540672-545792) outside the filesystem hold data, not code (opcode density 0.009, entropy 6.31)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1067-1076 (bytes 546304-551424) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.62)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1078-1087 (bytes 551936-557056) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.92)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1089-1098 (bytes 557568-562688) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.78)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1100-1109 (bytes 563200-568320) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.79)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1111-1120 (bytes 568832-573952) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.70)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1122-1129 (bytes 574464-578560) outside the filesystem hold data, not code (opcode density 0.009, entropy 5.90)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1133-1142 (bytes 580096-585216) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.54)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1149-1153 (bytes 588288-590848) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.28)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1155-1164 (bytes 591360-596480) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.82)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1166-1171 (bytes 596992-600064) outside the filesystem hold data, not code (opcode density 0.013, entropy 6.15)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1173-1175 (bytes 600576-602112) outside the filesystem hold data, not code (opcode density 0.017, entropy 5.76)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1177-1186 (bytes 602624-607744) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.68)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1188-1197 (bytes 608256-613376) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.83)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1199-1208 (bytes 613888-619008) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.78)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1210-1219 (bytes 619520-624640) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.85)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1221-1230 (bytes 625152-630272) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.58)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1232-1241 (bytes 630784-635904) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.83)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1243-1252 (bytes 636416-641536) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.72)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1254-1263 (bytes 642048-647168) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.50)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1265-1274 (bytes 647680-652800) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.88)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1276-1285 (bytes 653312-658432) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.45)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1287-1296 (bytes 658944-664064) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.51)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1298-1307 (bytes 664576-669696) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.33)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1309-1318 (bytes 670208-675328) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.11)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1320-1329 (bytes 675840-680960) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.29)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1331-1340 (bytes 681472-686592) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.00)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1342-1351 (bytes 687104-692224) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.74)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1353-1362 (bytes 692736-697856) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.13)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1364-1373 (bytes 698368-703488) outside the filesystem hold data, not code (opcode density 0.000, entropy 7.11)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1375-1384 (bytes 704000-709120) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.23)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1386-1395 (bytes 709632-714752) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.67)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1397-1406 (bytes 715264-720384) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.54)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1408-1417 (bytes 720896-726016) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.24)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1430-1439 (bytes 732160-737280) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.00)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1441-1450 (bytes 737792-742912) outside the filesystem hold data, not code (opcode density 0.000, entropy 7.19)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1452-1461 (bytes 743424-748544) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.70)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1463-1472 (bytes 749056-754176) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.95)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1474-1483 (bytes 754688-759808) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.82)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1485-1494 (bytes 760320-765440) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.73)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1496-1505 (bytes 765952-771072) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.73)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1507-1516 (bytes 771584-776704) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.79)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1518-1527 (bytes 777216-782336) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.00)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1529-1538 (bytes 782848-787968) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.28)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1540-1549 (bytes 788480-793600) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.46)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1551-1560 (bytes 794112-799232) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.56)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1562-1571 (bytes 799744-804864) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.03)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1573-1582 (bytes 805376-810496) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.06)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1584-1593 (bytes 811008-816128) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.61)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1595-1604 (bytes 816640-821760) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.18)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1606-1615 (bytes 822272-827392) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.78)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1617-1626 (bytes 827904-833024) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.75)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1628-1637 (bytes 833536-838656) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.28)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1639-1648 (bytes 839168-844288) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.66)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1650-1659 (bytes 844800-849920) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.11)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1661-1670 (bytes 850432-855552) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.25)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1672-1681 (bytes 856064-861184) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.98)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1683-1692 (bytes 861696-866816) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.65)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1694-1703 (bytes 867328-872448) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.59)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1705-1714 (bytes 872960-878080) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.99)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1716-1725 (bytes 878592-883712) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.89)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1727-1736 (bytes 884224-889344) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.15)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1738-1747 (bytes 889856-894976) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.57)
- defenders of the earth (1990)(enigma variations)[cr pna]/Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf: blocks 1749-1758 (bytes 895488-900608) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.51)
- 2 never-loaded region(s), 5632 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 10240 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf:bootblock

- `frag_movem_pea_jmp`: Short code fragment that copies several registers to or from memory (2 times in a row), then pushes the address of the memory at a4 onto the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clears_seven_word_slots_and_initializes`: Clears seven 16-bit global variables spaced at intervals of 32 bytes starting from an absolute address, then stores the constants 1365 and 819 into two consecutive globals.
- `frag_cmpi_bne_clr_move_rts`: Short code fragment that compares a fixed memory address with 176, then branches if the last result was not zero, then clears a fixed memory address (5 times in a row), then copies 1 to a fixed memory address, then returns.
- `initialize_game_state_variables`: Clears an 8000-word table at chip memory, initializes eight entries with a constant and zero, stores pointer values into three slots of a structure in a6, copies a block of data from a fixed source, then polls a byte at offset 6 of the structure in a6 in a loop.
- `decrement_timers_and_respawn_entity`: Decrements a word counter at global offset 4656; when it reaches zero, resets it to 3 and checks bit 0 of a byte at offset 465b.
- `frag_subq_bne_addq_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then adds 4 to a fixed memory address, then returns.
- `advance_entity_state_machine`: Reads a state index from a global variable at offset 4658, uses it to look up a word in a jump table and adds that value to the 16-bit field at offset 4 of the structure pointed to by a0, then increments the state index by 2, wrapping to zero when it exceeds 38.
- `update_four_scroll_layer_offsets`: Clears several word fields in the structure pointed to by a6 (offsets 64 through 102), then updates four independent scrolling layer offset variables stored in global memory.
- `update_display_and_status`: Reads a packed 32-bit value from a global variable, extracts successive 4-bit nibbles shifted left by 6 to index into a tile table at a fixed address, and writes the resulting tile pointer along with scroll/control words into offsets 64 through 88 of the structure pointed to by a6, repeating this for each nibble while checking bit 6 of the status byte at offset 2.
- `process_enemy_wave_state`: Manages enemy wave state using countdown timers, decrementing a global counter and loading spawn parameters from tables at offsets 39756 and 39780 when it reaches zero.
- `search_terminator_in_byte_table`: Sequentially compares successive bytes read through pointer a4 against the value in d0, advancing a4 by one byte after each comparison.
- `update_entity_spawn_and_lifecycle`: Loads an entity pointer from a global address, reads its x-coordinate and checks it against a scroll window defined by a global offset minus 32 and plus 330.
- `manage_wave_spawn_countdown`: First checks a global word; if nonzero it decrements it and returns.
- `initialize_entity_by_type`: Based on the type value in d6, writes an entity identifier, position coordinates, dimensions, animation or behavior flags, and size parameters into a structure pointed to by a5.
- `spawn_entity_by_type`: Finds the first free slot in an entity table by scanning for a zero type field, then reads a spawn direction value from a global variable (negating it to get a type code) and calls initialize_entity_by_type with that type.
- `update_sprite_table_directional_movement`: Checks a global flag word; if nonzero it exits immediately, otherwise loads a speed value from a global word into d5 and negates it based on the sign of another global variable (or zeroes d5 if that variable is zero).
- `update_sprite_directional_movement`: Processes sprite movement by adjusting its vertical position based on a direction value stored at offset 18 of the structure in a1, decrementing a step counter at offset 18 and loading new animation frame data from a table when the counter reaches zero.
- `process_sprite_action_state`: Reads a word from the structure in a1 and branches on its value: if it equals 100, sets a global byte to 255; if between -11 and 11, adds 1000 to the first field, clears offset 20, looks up two longs from a table indexed by the value shifted left by 3, stores them at offsets 10 and 14, decrements the word at offset 4 by 2, and returns.
- `process_sprite_state_and_bcd_arithmetic`: A large routine that calls a sprite action state processor to read a word from the structure in a1, then performs four BCD byte additions via successive abcd.b operations on bytes from the buffer pointed to by a0, and also calls a hardware configuration helper that writes values 15 and 32784 sequentially to offset 150 of the structure in a6 and clears a global word.
- `check_flags_set_sprite_fields`: Tests two global words and branches if either is zero.
- `allocate_sprite_slots_from_pool`: Checks several global flags and exits if conditions are not met.
- `handle_sprite_state_with_bcd_update`: A medium-sized routine sharing the same three callees as R1: it invokes the sprite action state processor on the structure in a1, executes four BCD byte additions from the buffer in a0 using abcd.b instructions, and calls the hardware configuration helper that raises the supervisor state mask to 9984, writes 15 and 32784 to offset 150 of the structure in a6, and clears a global word.
- `frag_move_rts`: Short code fragment that copies 340 to a fixed memory address, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then returns.
- `configure_hardware_and_clear_global`: A 205-instruction routine that calls another routine which raises the supervisor state mask to 9984, writes values 15 and 32784 sequentially to offset 150 of the structure in a6, and clears a global word.
- `add_four_bcd_bytes`: Clears the extend flag then performs four successive abcd.b operations, adding bytes from the buffer pointed to by a0 (in reverse order) into consecutive bytes of a BCD accumulator at a fixed address relative to a1, propagating carries through all four digits.
- `configure_hardware_and_call_routine`: Raises the supervisor state mask to 9984, writes values 15 and 32784 sequentially to offset 150 of the structure in a6, clears a global word, stores d2 into another global word, then calls another routine.
- `poll_joystick_and_debounce`: Reads two global words, builds a bitmask by setting bit positions derived from those values, writes the result to the CIAB parallel register after pulsing it high then low.
- `frag_move_rts_2`: Short code fragment that copies 255 to the memory at an offset from a4, then copies 191 to the memory at an offset from a4, then copies 223 to the memory at an offset from a4, then copies 239 to the memory at an offset from a4, then copies 247 to the memory at an offset from a4, then copies 255 to the memory at an offset from a4, then returns.
- `frag_btst_beq_moveq_bsr_bra_clr_rts`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then loads 1 into d0, then calls another routine, then jumps to another point in the code, then clears a fixed memory address, then returns.
- `frag_move_tst_bpl_bsr_sub_beq_add_neg`: Short code fragment that copies d0 to d6, then tests a fixed memory address, then branches if the last result was not negative, then calls another routine, then subtracts a fixed memory address from d6, then branches if the last result was zero, then adds d6 to a fixed memory address, then copies d6 to d0, then branches if the last result was not negative, then negates d0.
- `write_alternating_bitmask_with_delay`: Reads a global byte and ORs it with 128 or 130 depending on the path taken.
- `iterate_sprite_decompression_loop`: Decrements a counter in d1 and exits if negative, otherwise calls a setup routine and stores 8 into a global variable.
- `initialize_audio_and_wait_flag`: Stores several values into fields of the structure in a6: 16384 at offset 36, 2 at offset 156, an absolute address at offset 32, and constants at offsets 158 and 126.
- `decompress_bitplane_sprite_data`: Scans a source buffer starting at an absolute address for pairs of marker words (value 17289) to locate sprite descriptors.
- `frag_move_subq_eor_dbra_and_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then subtracts 2 from d1, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with d5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_dma_and_audio_registers`: Writes a pattern of fixed longwords (a fixed address, a fixed address) and zeros into chip RAM starting near the end of the code segment, then sets byte fields at offsets 2436 and 2480 to -1.
- `start_audio_channel`: Selects one of four audio channels based on a priority comparison against stored volume thresholds, then clears the corresponding Paula AUD0VOL through AUD3VOL register, sets DMACON to enable that channel's DMA (bit values 1, 2, 4, or 8), stores the new volume byte and a pointer into per-channel state fields at offsets 444–454 of the sound structure, and marks the channel active.
- `initialize_display_processor_registers`: Sets up initial values in d2 through d5 and loads addresses for the DMACON register, a data table, and a command stream pointer.
- `frag_tst_beq_lea_bra`: Short code fragment that tests the memory at a3 (advancing a3), then branches if the last result was zero, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `frag_tst_beq_lea_bra_2`: Short code fragment that tests the memory at a3 (advancing a3), then branches if the last result was zero, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `frag_tst_beq_lea_bra_3`: Short code fragment that tests the memory at a3, then branches if the last result was zero, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `dispatch_byte_command_handler`: Reads a byte from a chip memory table via a0, compares it against d3, and branches on the result.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `store_entity_state_and_jump`: Advances a source pointer by one word, copies three bytes from it into a local buffer via a secondary pointer, then computes an address by subtracting the buffer pointer and adding a base register value.
- `load_blitter_display_list_segment`: Copies two bytes from the command buffer in a0 into a local area, reads a word pointer, adds a base address from a5, and stores the resolved long at offset 42 of the structure in a6 plus a word at offset 46.
- `frag_move_beq_suba_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then copies the memory at a0 to d0, then subtracts d0 from a0, then jumps to another point in the code.
- `frag_move_addq_bra_jmp`: Short code fragment that copies d5 to the memory just below a0 (moving a0 down), then adds 2 to a0, then jumps to another point in the code, then copies d4 to the memory at an offset from a6, then copies 4 to the memory at a6, then copies d4 to the memory at an offset from a5, then jumps to the address in a4.
- `frag_move_jmp`: Short code fragment that copies d4 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `dispatch_second_command_handler`: Stores d4 into offset 50 of a6, writes the constant 4 as a word at offset 0 of a6, saves a0 at offset 1154 of a5, then jumps through a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_index_store_word_jump`: Computes an index by subtracting d2 from 12, adding 13, and checking if the result is negative.
- `frag_move_jmp_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_handler_with_table_lookup`: Shifts d1 right by 3 bits and stores the result at offset 16 of the structure in a6.
- `frag_move_jmp_3`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `assemble_long_store_fields_jump`: Reads four bytes from the address in a0, combines them with an existing byte into a 32-bit value stored in a global variable, then adds that value to a5 and stores the result at offset 20 of a6.
- `frag_move_jmp_4`: Short code fragment that copies d4 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `frag_move_jmp_5`: Short code fragment that copies d4 to the memory at an offset from a6, then copies 1 to the memory at a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `process_bytecode_dispatch_loop`: Reads bytes from a fixed buffer in a loop, comparing each against a threshold in d3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_shifted_value_and_dispatch`: Stores d1 shifted right by 3 into offset 32 of the structure in a6, then computes an index from constants 12 and 15 combined with d2; if non-negative it loads a word from a lookup table into offset 34, otherwise stores d4 there.
- `frag_move_jmp_6`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_value_and_dispatch_second_instance`: Stores d1 directly into offset 32 of the structure in a6, then computes an index as zero minus d2 plus zero.
- `frag_move_jmp_7`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_index_store_word_dispatch`: Computes an index as 15 minus the low byte of d2 plus 15; if the result is non-negative it doubles it and loads a word from a table indexed by that value, otherwise uses d4.
- `frag_move_jmp_8`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_value_and_dispatch_second_instance`: Stores d1 directly into offset 32 of the structure in a6, then computes an index as zero minus d2 plus zero.
- `frag_move_jmp_7`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_shifted_value_and_dispatch`: Stores d1 shifted right by 3 into offset 32 of the structure in a6, then computes an index from constants 12 and 15 combined with d2; if non-negative it loads a word from a lookup table into offset 34, otherwise stores d4 there.
- `frag_move_jmp_6`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_via_byte_sum_index`: Adds d1 to d0 as bytes and tests the sign of the result.
- `frag_move_jmp_9`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `store_fields_and_dispatch_indexed`: Reads three bytes from a0 into a global variable, stores a computed address at offset 26 of the structure in a6, saves d4 and d5 at offsets 30 and 32, writes 33282 at offset 0, then adds d1 to d0 as bytes.
- `frag_move_jmp_10`: Short code fragment that copies d4 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `frag_move_jmp_11`: Short code fragment that copies d4 to the memory at an offset from a6, then copies 2 to the memory at a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `process_byte_stream_with_dispatch`: Loads an absolute address into a0 and reads bytes in a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_index_and_dispatch`: Shifts d1 right by 3 bits and stores the result as a word at offset 64 of the structure in a6.
- `frag_move_jmp_12`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_state_from_d2_index`: Stores the word in d1 at offset 64 of the structure pointed to by a6, then computes an index as zero minus the byte in d2 and tests it for non-negative.
- `frag_move_jmp_13`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_state_with_constant_offset`: Computes an index by subtracting the byte in d2 from 15 and adding 13, then tests it for non-negative.
- `frag_move_jmp_14`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_via_indexed_table_lookup`: Subtracts the byte in d2 from the byte in d0, tests the result for non-negative via the sign flag after adding zero.
- `frag_move_jmp_15`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_with_table_lookup`: Adds 15 to d0 and tests the result for sign.
- `frag_move_jmp_16`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatches_via_word_lookup_table`: Subtracts a byte in d2 from the low byte of d0, then checks the sign after doubling; if non-negative it loads a 16-bit value from a PC-relative table indexed by the doubled result into offset 42 of the structure pointed to by a6, otherwise it uses the word in d4 instead.
- `frag_move_jmp_17`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `decode_instruction_and_dispatch`: Reads four bytes from the buffer in a0, combines them into a 32-bit value via repeated byte insertion, and stores it at offset 116 of the structure in a6.
- `frag_move_jmp_18`: Short code fragment that copies d4 to the memory at an offset from a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.
- `frag_move_jmp_19`: Short code fragment that copies d4 to the memory at an offset from a6, then copies 8 to the memory at a6, then copies a0 to the memory at an offset from a5, then jumps to the address in a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf bytes 101376-106496 (code never loaded by a reference run)

- `or_combine_words_replicate_output`: Loops d7+1 times, reading four 16-bit words from the source in a2 and OR-ing them together into d1, then writing that combined word as four consecutive 16-bit values to the destination in a3.
- `or_combine_longs_replicate_output`: Loops d7+1 times, reading four 32-bit longs from the source in a2 and OR-ing them together into d1, then writing that combined long as four consecutive 32-bit values to the destination in a3.
- `or_combine_mixed_width_replicate_output`: Loops d7+1 times, reading three pairs of a 32-bit long and a 16-bit word from the source in a2, OR-ing the longs into d3 and the words into d2.
- `or_combine_dual_long_replicate_output`: Loops d7+1 times, reading eight 32-bit longs from the source in a2.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 919 to d7, then calls another routine, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 599 to d7, then calls another routine, then returns.
- `frag_bsr_rte`: Short code fragment that calls another routine, then returns from the exception.
- `combine_bitmaps_with_replicate_output`: Sequentially loads eight source-destination pointer pairs and element counts into registers a2, a3, and d7, calling various OR-combine-and-replicate subroutines to merge data from chip memory into display buffers.
- `combine_second_bitmap_set_replicate`: Performs seven OR-combine-and-replicate operations on a different set of source-destination pairs and counts than R1, using four long-width calls, two word-width calls, and one mixed-width call.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 5 to d7, then jumps to another point in the code.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 335 to d7, then calls another routine, then loads the address of a fixed memory address into a2, then copies 41 to d7, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 209 to d7, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_4`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 251 to d7, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_5`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 80 to d7, then calls another routine, then returns.
- `combine_and_replicate_chipset_data`: Loads ten-word blocks from a source table in chip memory, OR-folds three overlapping groups of longs and words into d3, d4, and d5, then writes the combined result four times consecutively to a destination buffer via a3.
- `frag_lea_move_bsr_rts_6`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 511 to d7, then calls another routine, then returns.
- `combine_bitmaps_with_inline_loop`: Calls the dual-long combine subroutine for 447 elements, then executes an inlined loop that reads three groups of four values (three longs and one word each) from a source buffer, ORs them together, writes the combined result four times to the destination, and decrements a global counter at offset 42656 initialized to 448 until it reaches zero.
- `frag_lea_move_bsr_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies 125 to d7, then calls another routine, then copies 17 to d7, then calls another routine, then loads 43 into d7, then calls another routine, then returns.

### Defenders of the Earth (1990)(Enigma Variations)[cr PNA].adf bytes 135168-136704 (code never loaded by a reference run)

- `update_counter_states_from_structure`: Reads two state fields at offsets 6 and 8 of the structure in a0.
