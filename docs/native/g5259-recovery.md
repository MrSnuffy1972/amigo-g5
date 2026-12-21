# Game 5259 (Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05259). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3701828 top-level bytes in 377 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 11 raw-word lines |
| Functions named and described | pass, 213 of 213 named (0 author symbols), 213 of 213 described (50 by rule, 110 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 59 of 59 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1312478 bytes, 92 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7464 of 7475 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 273761 |
| code | 5956 |
| data | 2394641 |
| padding | 54158 |
| unused | 973312 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Intro.Exe | 2 | 267 | 8 |
| Loader.exe | 1 | 116 | 3 |
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:bootblock | 1 | 205 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 110 | 6 |
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf bytes 1024-5632 (code never loaded by a reference run) | 1 | 0 | 0 |
| Intro.Exe#unpacked | 1 | 1046 | 87 |
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO2.BIN#unpacked (raw code file, load address unknown) | 1 | 82 | 1 |
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:PUGGSY.BIN#unpacked (raw code file, load address unknown) | 1 | 5566 | 90 |
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO.BIN#unpacked (raw code file, load address unknown) | 1 | 75 | 1 |
| Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPBITS2.LBM#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MAPBITS2.LBM#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MAPBITS2.LBM#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO2.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (54555 -> 469870 bytes)
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:PUGGSY.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (81104 -> 412934 bytes)
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (258357 -> 392810 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPBIG: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (302 -> 10884 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPBLOCKS.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3814 -> 7296 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1064 -> 4096 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1SECRET32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1164 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1SECRET.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (9837 -> 61440 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPSCRN.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (17181 -> 32256 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1ENV00.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (81 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1FRONT.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (15686 -> 100800 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1GAMEOVER.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (15864 -> 45820 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1WATER.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (315 -> 2560 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1SECRET.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (100 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1OPTSCRN.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3989 -> 26880 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPSCRN.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (14900 -> 33916 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1CREATBIG.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1482 -> 4800 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1LEVLCOMP.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (26394 -> 46506 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPBITS2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (971 -> 10752 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1WELLDONE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (7059 -> 27648 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAP.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21978 -> 35840 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1GOBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16053 -> 52480 bytes)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPF.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1140 -> 4096 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PYRAMID.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (234 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2GOBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16053 -> 52480 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2BRBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (7959 -> 26880 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2BEACH32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2486 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2WOOD32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2704 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2COVE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2653 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2LAKE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3608 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PIRATBOS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20233 -> 35656 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2OPTIONS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21067 -> 41620 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2SCALE3.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (176 -> 384 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2GALLEON.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (6833 -> 19920 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2LIGHT.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (147 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PARWATER.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1087 -> 1728 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2ENV06.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (73 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PYRABOSS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21345 -> 40968 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2STARFALL.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (22542 -> 46650 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2SCABACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (4987 -> 26880 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2SCALE1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (11690 -> 36402 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2WOOD.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (27347 -> 65280 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2COVE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (28433 -> 65280 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2WOODF1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (783 -> 1536 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2BIGRAC.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (5349 -> 16704 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2ENV04.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (128 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PYRAMID32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2752 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MW2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21305 -> 51200 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2GUARDPIC.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (8200 -> 22528 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2ENV02.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (124 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2REDTKEEP.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (25929 -> 42110 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2WOOD.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (408 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2KEEP32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2139 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2KEEPF4.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (386 -> 1536 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2BEACH.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (22436 -> 46100 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2REDTREE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (26921 -> 43270 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2KEEP.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16589 -> 46080 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2LITEHOUS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (11220 -> 29466 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2KEEPF2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (525 -> 1536 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2TOWN32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3810 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MAPF.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1140 -> 4096 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PIRATE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (23505 -> 41672 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2LIGHT.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20021 -> 49920 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2LAKE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (27410 -> 65280 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2KEEP.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (208 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2WEIRD1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3645 -> 26880 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PARROT.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3836 -> 17280 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2ENV08.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (75 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MAPE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1064 -> 4096 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2LAKE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (429 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2BADGER.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16205 -> 56832 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2TOWN.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (46168 -> 84480 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2ENV07.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (139 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2LEVLCOMP.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (26394 -> 46506 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2SCALE2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2050 -> 12288 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2UNIRAC.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1947 -> 5280 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PIRAMIDS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (9356 -> 20998 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2WOODF2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (798 -> 1536 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PARBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3478 -> 19200 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2ENV05.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (164 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2TOWN.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (333 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MW3.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (13046 -> 51200 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2BEACH.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21318 -> 53760 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2ENV03.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (120 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MAPBITS2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (971 -> 10752 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2COGS.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16205 -> 56832 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MW1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16802 -> 51200 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2LIGHT32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2474 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2REDTREEB.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20575 -> 40968 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2SPLINTER.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (12347 -> 31584 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2ENV01.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (95 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2BEACH.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (274 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2KEEPF3.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (528 -> 1536 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2GMOD.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (9200 -> 17840 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PYRAMID.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21842 -> 57600 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2COVE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (626 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MAPBLOCKS.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3814 -> 7296 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MAPSCRN.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (14900 -> 33916 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2TITLE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (25107 -> 42938 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2KEEPF1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (397 -> 1536 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PARROTFI.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (561 -> 4608 bytes)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2PARROTSH.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (434 -> 864 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MAPE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1064 -> 4096 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3RACLAN32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3650 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FINISHED.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (24892 -> 45218 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3TEMPLE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2143 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ENV15.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (80 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FORGE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (417 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MINE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (22767 -> 65280 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3AZTCTMPL.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20380 -> 46638 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3DKSKULLB.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16967 -> 35836 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ENV13.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (100 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3RACLAN.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (27436 -> 69120 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3SKULL32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2963 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3TEMPLE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16913 -> 46080 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MAPBLOCKS.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3814 -> 7296 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3LEVLCOMP.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (26394 -> 46506 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ENV11.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (134 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3HEART.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (18387 -> 49920 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FLAME2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (689 -> 1536 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3RACLAN.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (225 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FIREMBOS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20028 -> 35182 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3KING.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (15438 -> 105840 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3TEMPLE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (151 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3DRAGON.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (8528 -> 24480 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MILL32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2505 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3BADGBOSS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (25468 -> 46806 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3DIAMOND.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (9200 -> 17840 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MAPSCRN.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (14900 -> 33916 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MINE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3109 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3SKULLF1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (521 -> 1536 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3HEART.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (182 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MAPBITS2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (971 -> 10752 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3DRAGBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (6514 -> 26880 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FALLS.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19116 -> 53760 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3BSPLITS.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1115 -> 15360 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MW4.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19492 -> 51200 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ENV09.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (102 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3OPTIONS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21067 -> 41620 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FORGE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (24184 -> 43772 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ENV16.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (73 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3DARKBLDE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (24084 -> 48876 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3BADGBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (5037 -> 26880 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FALLS.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (180 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MILL.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (331 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ENV14.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (99 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FALLS32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2347 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3HEART32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2571 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ANGLTEAR.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19848 -> 48286 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3SKULL.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (23961 -> 49920 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3BLADE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (24148 -> 53760 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ENV12.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (73 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3DSKLCAST.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (25962 -> 43598 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MFIRHART.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (22403 -> 44232 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3BADGER.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (17693 -> 33792 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3BADGMILL.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19808 -> 39088 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3HIDNCITY.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (23943 -> 45744 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MINE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (340 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3BLADE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2758 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3END2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (8462 -> 19600 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3HIDNCBOS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19959 -> 38518 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ENV10.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (92 -> 1312 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FLAME1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (655 -> 1536 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3SKULL.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (115 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3BLADE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (252 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3DOME.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2464 -> 4608 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3LASER.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (755 -> 4032 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MAPF.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1140 -> 4096 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FORGE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2256 -> 8192 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3SUPRFINI.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (28718 -> 65030 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MILL.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21643 -> 61440 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MW5.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (15025 -> 51200 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3FORGE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (23001 -> 57600 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3KINGBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (17083 -> 26880 bytes)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3ENV17.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (112 -> 1312 bytes)
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO.BIN#unpacked: 56 executed PCs whose RAM was overwritten before any snapshot match its bytes 50432-51120: recovered as a unit run at an address
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf: bytes 1024-5632 look like code no run loaded: recovered position-independently (load address unknown)
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:S/Intro.Exe: PowerPacker 4.0 (xfd) stream found by ancient scan (18088 -> 96580 bytes) but only 0 of 13 sampled windows are in reference RAM: not used
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:S/Loader.exe: CrunchMania Addr (xfd) stream found by ancient scan (2228 -> 2700 bytes) but only 2 of 2 sampled windows are in reference RAM: not used
- S/Intro.Exe: code lead from fmtread (96580 bytes, hunk exe), 0 of 13 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO2.BIN#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:PUGGSY.BIN#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO.BIN#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPBITS2.LBM#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf:2MAPBITS2.LBM#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf:3MAPBITS2.LBM#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Puggsy (1994)(Psygnosis)(Boot)[cr SR][f AGA]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf: 1 logged loads cover 4608 bytes of the image
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- puggsy (1994)(psygnosis)[1113](disk 3 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 3 of 4).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- puggsy (1994)(psygnosis)[1113](disk 4 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 4 of 4).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- 6 never-loaded region(s), 899544 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Intro.Exe
- runtime segment an address (from file Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO.BIN#unpacked +an address)
- Intro.Exe#unpacked
- Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO.BIN#unpacked (raw code file, load address unknown)

## Copy protection found

- none found

## Functions


### Intro.Exe

- `load_hunk_relocations_and_data`: Parses Amiga hunk headers by comparing 16-bit type codes (HUNK_CODE, HUNK_DATA, HUNK_RELOC32) to identify segment types, allocates memory for code and data hunks via the Exec library, copies relocation entries into allocated segments, and adjusts the end of the loaded program area by freeing excess memory.
- `resolve_relocation_and_allocate`: Contains two code paths: the first walks backward through a table pointed to by a5, decrementing d1 and doubling an offset each iteration until d1 underflows, then advances past the entry.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decompress_bitstream_to_video_buffer`: Reads a length byte from the stack pointed to by a0; if nonzero, calls helper routines to extract multi-bit values from a bitstream using shift and rotate operations on d5 controlled by d4.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `decompress_bitstream_to_videobuffer`: Performs multi-bit extraction from a bitstream using a loop that shifts d5 right by the count in d4 and rotates carry into d1, repeating for d0 iterations.
- `read_register_and_trap`: Reads a word from the hardware register at offset 49357 of the address in a2 into d4, sets bits 2, 6, and 7 in d1 via an OR immediate with value 68, executes a supervisor call trap, then ORs the result in d0 into d1.

### Loader.exe

- `decompress_huffman_encoded_data`: Saves registers d1-d7 and a0-a7, then copies a header from a PC-relative table to chip memory at a fixed address using a longword copy loop.
- `frag_subq_bne_moveq_move_lsr_swap_rts`: Short code fragment that subtracts 1 from d7, then branches if the last result was not zero, then loads 16 into d7, then copies d6 to d0, then shifts d6 right by 1, then swaps the halves of d6, then copies the memory just below a2 (moving a2 down) to d6, then swaps the halves of d6, then shifts d0 right by 1, then returns, then shifts d6 right by 1, then returns.
- `mask_shifted_register_value`: Copies d6 to d0, shifts d6 right by the count in d1, subtracts d1 from d7 and branches if positive, otherwise rotates d6 right by d7, reloads a word from the stack into d6, rotates left by d7, doubles d1, and ANDs d0 with a word from a lookup table indexed by d1 before returning.

### Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `copy_boot_code_and_jump`: Sets the supervisor state to mask level 0, initializes the supervisor stack pointer from a PC-relative address, sets the user stack pointer, then copies 1022 bytes of code from a PC-relative source to chip memory at address a fixed address using a byte-by-byte loop with dbra.
- `init_chipset_and_blitter`: Sets up stack pointer, clears registers d2-d7, stores initial values into global variables, writes to COLOR00 and DMACON, sets up a blitter descriptor with pattern a fixed address and control word 17545, then calls subroutines.
- `frag_subi_bpl_bsr_jmp`: Short code fragment that subtracts 5368 from a fixed memory address, then branches if the last result was not negative, then calls another routine, then jumps to another point in the code.
- `frag_btst_bne_move_bset_bra`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then tests bit 0 of d0, then branches if the last result was not zero, then sets bit 2 of a fixed memory address, then jumps to another point in the code.
- `initialize_floppy_drive_and_seek_track`: Clears bit 2 of the disk motor control register, sets up DMA, disk track position from a global variable, sync marker, step rate, and head load timing registers, then clears the disk change interrupt request.
- `scan_bitmaps_and_handle_disk`: Checks that d6 is at least 8, then scans forward in memory for two consecutive words equal to 17545 as a marker.
- `deinterleave_and_scan_bitmaps`: Multiplies d0 by 488 to compute a byte offset into a1, advances a0 by 72 bytes, then calls an interleave routine with width 488 and height 512.
- `frag_move_add_btst_bne_addq_beq_rts`: Short code fragment that copies 5368 to d5, then adds d5 to a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_bclr_bset_move_bsr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 160 to d0, then calls another routine, then returns.
- `interleave_bit_planes_loop`: Loops d0 times, reading two long words from buffers pointed to by a0 and a0 plus the offset in d1, masking each with the alternating-bit mask an address, shifting the first left by one bit, OR-ing them together, and writing the result to the output buffer at a1; after the loop it updates a0 to point past the interleaved source data.
- `frag_move_bsr_addi_rts`: Short code fragment that copies 125 to a fixed memory address, then copies 3 to d0, then calls another routine, then copies 133 to d0, then adds 112 to d0, then copies d0 to a fixed memory address, then copies 80 to d0, then calls another routine, then returns.
- `frag_move_bsr_addi_rts_2`: Short code fragment that copies 253 to a fixed memory address, then copies 3 to d0, then calls another routine, then copies 135 to d0, then adds 112 to d0, then copies d0 to a fixed memory address, then copies 80 to d0, then calls another routine, then returns.
- `frag_asl_bsr_move_cmp_beq_dbra_rts`: Short code fragment that shifts d0 left by 1, then calls another routine, then copies d1 to d2, then calls another routine, then compares d2 with d1, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `frag_move_lsr_andi_asl_add_rts`: Short code fragment that copies a fixed memory address to d1, then shifts d1 right by 8, then copies a fixed memory address to d2, then masks d2 with 1, then shifts d2 left by 8, then adds d2 to d1, then returns.
- `reset_interrupts_and_cia_ports`: Writes 32767 to both DMACON and INTENA to enable all DMA and interrupts, writes 127 to CIAA_PRA and another hardware port to reset joystick and disk lines, then clears d0 and d1 to zero before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_divu_move_mulu_sub_rts_bra`: Short code fragment that divides d0 by 11 (unsigned), then copies d0 to d2, then multiplies d2 by 11 (unsigned), then subtracts d2 from d1, then returns, then copies 3840 to a fixed memory address, then copies 15 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_frame_counter_events`: Increments a global frame counter at 52420 and dispatches actions based on its value: calls another routine at counts 200, 500, and 800; resets the counter to zero at count 900; or sets up source and destination pointers and calls the copy-and-clear routine at counts 1, 300, and 600.
- `frag_lea_moveq_move_dbra_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `clear_and_copy_display_data`: Clears 8000 longwords of zero starting at chip RAM address a fixed address, copies 15 words from the buffer in a2 to a table at 52422, then copies a block of 255 rows by 3 columns by 9 longwords from the source in a0 into chip RAM at a fixed address using three nested dbra loops.
- `frag_moveq_lea_move_dbra_rts`: Short code fragment that loads 15 into d0, then loads 0 into d1, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies d1 to the memory at a0 (advancing a0), then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_moveq_lea_jsr_addi_cmpi_bne_rts`: Short code fragment that loads 0 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then adds 2 to d0, then compares d0 with 64, then branches if the last result was not zero, then returns.
- `approach_target_by_nibble`: Compares the low nibble, middle nibble, and high nibble of a word at offset d0 in the buffer pointed to by a0 against the corresponding nibbles of a word at the same offset in the buffer pointed to by a1, then increments or decrements the a0 word by 1, 16, or 256 respectively to move it toward the target value.

### Intro.Exe#unpacked

- `frag_movem_lea_move_trap_moveq_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then raises software trap 0, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `reset_and_jump_to_address_two`: Calls exec.SuperState to drop to supervisor mode, then executes a reset instruction and jumps to the address stored at memory location 2.
- `initialize_hardware_and_wait_loop`: Raises the interrupt priority level, disables chip DMA by writing to the CIA partner register, then calls several initialization subroutines.
- `frag_bsr_move_clr_rte`: Short code fragment that calls another routine (2 times in a row), then copies 9984 to the status register, then calls another routine, then clears the memory at an offset from a6, then returns from the exception.
- `frag_bsr_lea_move`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then copies the memory at an offset from a6 to d0, then calls another routine, then does the same 2 steps again (2 more times), then copies a fixed memory address to the memory at a0 (advancing a0) (2 times in a row).
- `set_values_to_max`: stores a maximum signed word value into three consecutive word-sized locations relative to a pointer.
- `frag_bsr_lea_move_clr_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to the memory at an offset from a6 (3 times in a row), then copies the memory at a0 (advancing a0) to a fixed memory address (2 times in a row), then clears the memory at an offset from a6, then returns.
- `frag_ori_move_rts`: Short code fragment that merges 32768 into d0, then copies d0 to the memory at a0 (advancing a0), then returns.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_movem_move_bsr_rte`: Short code fragment that saves registers on the stack, then copies 32 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `decrement_counters_with_wait_loop`: Loads a pointer to two byte counters in a table via a0, then enters a loop that waits until the byte at offset 6 of the structure in a6 equals 1.
- `increment_counters_with_joystick_check`: Loads a pointer to two byte counters and sets d0 to 66, then loops waiting until the byte at offset 6 of the structure in a6 equals 1.
- `fill_table_with_increasing_values`: Loads a pointer to a table via a0, sets d0 to 6 and d1 to 0, then waits until bits masked by a fixed address from the word at offset 4 of the structure in a6 equal 4096.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `fill_table_with_decreasing_values`: Loads a pointer to a table via a0, sets d0 to 6 and d1 to 4095, then waits until bits masked by a fixed address from the word at offset 4 of the structure in a6 equal 4096.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a3, then copies 0 to the memory at an offset from a3, then loads the address of a location in the code into a3, then copies 0 to the memory at an offset from a3, then copies an address to the memory at an offset from a3, then returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a3, then copies 41472 to the memory at an offset from a3, then loads the address of a location in the code into a3, then copies 2 to the memory at an offset from a3, then copies an address to the memory at an offset from a3, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6 (4 times in a row), then does the same 4 steps again, then returns.
- `populate_pointer_table_entries`: Loads the address of a data block into a0 and copies it to d0, then loads a second table address into a0 and sets d7 to 1.
- `render_font_characters_to_bitmap`: Reads characters from a source string via a0, searching each in a lookup table of alphabet and punctuation characters referenced by the text.
- `frag_st_move_rts`: Short code fragment that sets a fixed memory address to all ones, then copies a0 to a fixed memory address, then returns.
- `initialize_chip_memory_pointers`: Loads a base address into a0 and stores it in a global variable, then scans 127 byte entries starting at offset 952 to find the first value greater than zero.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `init_audio_channel_volumes`: Sets up four audio channels by loading the base address of each channel's hardware registers (AUD0LCH through AUD3LCH) into a5 and a pointer to its configuration table into a6, then calls a subroutine that reads the low nibble of a command byte at offset 2 of the structure in a6 and dispatches accordingly.
- `setup_audio_dma_channels`: Computes an audio sample offset by reading a pattern index byte, scaling it by 32, and adding a base address, then clears a word counter.
- `decode_sprite_command_entry`: Reads a command word from a table indexed by d1 into the structure pointed to by a6, extracts a 12-bit sprite identifier from the high nibbles of bytes 0 and 2, looks up the matching entry in a sorted table of 37 words via a linear search loop, then populates fields at offsets 4, 8, 14, 18, 19, 10, 36, and 40 of the structure from a 30-byte-per-entry data table indexed by d4.
- `process_audio_command_entry_2`: Looks up the 12-bit value at offset 0 of the structure in a6 against a sorted table of 37 word entries to find a matching index, then reads the corresponding entry data and stores computed fields into offsets 10, 14, 36, and 8 of related structures.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_audio_command_entry`: Looks up the 12-bit value at offset 0 of the structure in a6 against a sorted table of 37 word entries to find a matching index, then reads a word from a secondary table indexed by the byte at offset 18 and stores it at offset 16.
- `enable_audio_dma_and_advance_row`: Delays, enables accumulated audio DMA, writes four channel sample pointers and lengths, advances row and pattern counters, handles delay flags, restores registers, and returns.
- `dispatch_entity_command_nibble`: Calls another routine, then reads the low nibble of the command byte at offset 2 of the structure in a6 and branches through a series of comparisons to handle cases one through six, seven, ten, and fourteen.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `select_velocity_from_global_counter`: Reads a byte from a global address, divides it by 3 using signed division, swaps to get the quotient, then branches based on whether the result is 0 or 2.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `search_table_for_matching_entry`: Doubles d0, reads a byte from offset 18 of the structure in a6, multiplies it by 72 to index into a table via a0, then reads a word from offset 16 of the structure in a6.
- `frag_move_rts_2`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `decrement_position_with_lower_bound`: Tests a global byte and returns if nonzero.
- `increment_position_with_upper_bound`: Tests a global byte and returns if nonzero.
- `find_threshold_from_table`: Reads the 12-bit value at offset 0 of the structure in a6 and searches a per-type lookup table (indexed by the byte at offset 18, stride 72 decimal bytes) for the first entry greater than or equal to that value.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `advance_position_toward_target`: If the word at offset 24 of the structure in a6 is nonzero, adds or subtracts the byte at offset 23 to the word at offset 16 depending on whether the flag at offset 22 is zero.
- `update_and_compare_values`: Subtracts d0 from the word at offset 16 of the structure in a6, then compares it with the word at offset 24 and clamps or resets those values if needed.
- `merge_input_nibbles_into_direction_byte`: Reads the byte at offset 3 of the structure in a6 and branches if zero.
- `compute_velocity_from_direction`: Reads the direction byte at offset 27 of the structure in a6, extracts a speed index by shifting right 2 and masking with 31, then selects a velocity value based on the mode bits (masked with 3) at offset 30.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_andi_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_horizontal_movement_velocity`: Merges the low and high nibbles of the byte at offset 3 into the byte at offset 28 of the structure in a6, then selects a direction value from a table or by negating based on flags in offsets 29 and 30.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `calculate_horizontal_velocity_component`: Reads a byte from a table indexed by d0 into d2, multiplies it by the low nibble of the byte at offset 28 of the structure in a6, then shifts right 6 to scale the result.
- `clamp_and_update_value`: Calculates the difference between two values, clamps the result between zero and sixty-four, stores it in a structure, and updates a byte by merging a shifted nibble from a neighboring byte.
- `decrement_vertical_position_counter`: Reads the byte at offset 3 of the structure in a6 and branches if zero.
- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `increment_counter_with_clamp`: Reads the high nibble of the byte at offset 3 of the structure in a6 into d0 after shifting right 4, then branches if zero.
- `decrement_and_clamp_byte`: Subtracts the low nibble of the byte at offset 3 of the structure in a6 from the byte at offset 19, clears that byte to zero when the result is negative, and stores the resulting byte as a word at offset 8 of the structure in a5.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `clamp_and_store_byte`: Reads a byte from offset 3 of a structure in a6, clamps its value to a maximum of sixty-four, and stores the result in both a byte at offset 19 and a word at offset 8 of a structure in a5.
- `compute_combined_nibble_product`: Reads the byte at offset 3 of the structure in a6, splits it into high and low nibbles, multiplies the high nibble by 10, adds the low nibble, then compares the sum against 63.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `dispatch_low_nibble_command`: Calls another routine, then reads the low nibble of the command byte at offset 2 of the structure in a6 and branches through a chain of comparisons to one of seven handlers for values 9 through 15, falling through to a default handler for all other values.
- `dispatch_command_nibble_byte`: Reads the high nibble of the command byte at offset 3 of the structure in a6 and branches through a jump table with cases zero through fifteen (skipping case eight).
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `frag_move_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `decrement_countdown_timer_guard`: Tests a global byte variable and branches away if nonzero, then checks the byte at offset 3 of the structure in a6 for a zero low nibble.
- `frag_move_bra_4`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a6, then returns.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `decode_and_copy_title_data`: Reads a nibble from a table entry and, if a global variable and the entry satisfy a modulo condition, copies two 32-bit words and one 16-bit word from the table through a pointer, performs two delay loops, writes a modified value to a global variable, and then copies two more 32-bit words from the table.
- `frag_tst_bne_moveq_move_andi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_moveq_move_andi_cmp_bne_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `frag_moveq_move_andi_cmp_bne_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a fixed memory address, then branches if the last result was not zero, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d1 to the stack, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_tst_bne_move_andi_lsl_or_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then tests d0, then branches if the last result was zero.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO2.BIN#unpacked (raw code file, load address unknown)

- `reset_and_initialize_system`: Sets the stack pointer, calls an initialization routine, disables DMA and interrupts by writing 32767 to DMACON and INTENA, masks both CIA interrupt registers, triggers a supervisor trap via COPJMP1, then re-enables DMA with specific display settings, loads a custom display driver structure, checks the disk-change bit in INTREQR, and conditionally calls further initialization routines or installs a new vector.

### Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:PUGGSY.BIN#unpacked (raw code file, load address unknown)

- `run_main_initialization_sequence`: Sets the stack pointer and calls an external routine, then disables DMA and interrupts by writing all-ones masks to DMACON and INTENA, clears both CIA interrupt control registers, stores a long constant into a global variable at offset 132, and executes a supervisor call trap.
- `frag_lea_move_moveq_swap_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 71168 to d0, then loads 2 into d7, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `reset_level_state_variables`: Stores two long-word constants into consecutive global variables, copies a word from one global to another, decrements a word by one and stores the low byte to a separate global, then zeroes seven additional word-sized global variables in sequence.
- `load_two_chipset_blocks_via_blit`: Reads a byte from a global variable and copies it to two other globals, sets blitter source and destination pointers (one from a fixed address, one from a base pointer plus offset an address), enables DMA via DMACON, calls the blitter routine, then disables DMA; repeats the same pattern for a second block using different global destinations, and finally calls two more subroutines with additional pointer arguments.
- `frag_movea_move_lea_jsr_rts`: Short code fragment that copies a fixed memory address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `frag_movea_adda_move_lea_jsr_rts`: Short code fragment that copies a fixed memory address to a1, then adds 38472 to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `frag_movea_adda_move_lea_jsr_rts_2`: Short code fragment that copies a fixed memory address to a1, then adds an address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `frag_movea_adda_move_lea_jsr_rts_3`: Short code fragment that copies a fixed memory address to a1, then adds an address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `load_four_chipset_blocks_via_blit`: Calls an external routine, then performs four identical blit transfers: each sets the blitter source from a base pointer plus a different offset (an address, an address, an address, an address), sets the destination to successive global byte locations, enables DMA via DMACON, calls the blitter routine, and disables DMA.
- `frag_movea_adda_move_lea_jsr_rts_4`: Short code fragment that copies a fixed memory address to a1, then adds an address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `load_blocks_and_clear_word_arrays`: Performs two chipset-to-memory blit transfers using source offsets an address and an address from a base pointer, storing destination pointers in globals; then zeroes thirty-two consecutive words at offset 1088 from the second destination, and another thirty-two words starting sixty-four bytes further.
- `frag_movea_adda_move_lea_jsr_rts_5`: Short code fragment that copies a fixed memory address to a1, then adds an address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `load_chipset_blocks_with_early_return`: Performs two blit transfers using source offsets an address and an address from a base pointer to successive global byte destinations, enabling and disabling DMA around each blitter call; after the first return there is unreachable code that performs a third blit transfer with offset an address.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1679 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `install_interrupt_vectors_and_masks`: Masks both CIA interrupt control registers by writing 7f, enables all custom interrupts via INTENA then sets specific bits with e018, stores three vector addresses into the supervisor vector table at offsets 6c, 68, and 78, sets CIAA ICR to 88 and CIAB ICR to 82 for selective interrupt enabling, and raises the software interrupt level to 2.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_move_andi_ori_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 192, then merges 0 into d0, then copies d0 to a fixed memory address, then copies 127 to a fixed memory address, then copies 130 to a fixed memory address, then copies 108 to a fixed memory address, then copies 55 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `load_level_and_initialize_gameplay`: Checks a global level-type code against values 7 through 12 and specific identifiers (18 and 62) to set a flag, then calls dozens of sub-routines in sequence to initialize the display, load sprites, configure blitter windows, set up scroll tables, and prepare gameplay state; if the type code equals 48 it additionally writes screen dimensions and clears several globals before finalizing.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 8 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then clears the memory at a0, then returns.
- `frag_lea_move_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 479 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `set_display_register_high_bits`: Checks a global word variable against values 17 and 35; if either matches, loops nineteen times OR-ing bit 15 into consecutive words starting at a fixed address; otherwise checks if the variable equals 10 and if so sets bit 15 in only the third word of that table.
- `frag_cmpi_bne_lea_adda_clr_rts`: Short code fragment that compares a fixed memory address with 19, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then adds a fixed memory address to a0, then adds an address to a0, then clears the memory at an offset from a0, then returns.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 63 into d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then loads the address of a fixed memory address into a0, then loads 19 into d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `patch_display_driver_or_fill_tables`: If a global variable equals 20, computes an address by adding a base pointer stored at another global location plus a large offset, then writes two 32-bit values containing Motorola 68000 opcodes into that structure at offsets 288 and 384.
- `process_level_by_type_code`: Checks a global type code and branches on three values.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d7, then loads 0 into d0, then copies d0 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `load_sound_effect_by_id`: Reads a global effect identifier and branches on its value (7, 9, 10, 11, 12, 18, 34, 54, or 62) to select one or two sound sample descriptors from a table.
- `frag_lea_moveq_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 23 into d7, then copies an address to d0, then copies d0 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `load_sprites_via_dma`: Performs two DMA-based sprite loads by copying a byte from a global variable into a destination buffer, setting source and destination pointers in global variables, enabling DMA via a write to DMACON with value 33296, calling another routine, then disabling DMA by writing 16 to DMACON. Each load uses a different chip-base-relative offset added to a global base address.
- `load_level_and_dispatch`: Indexes into a table at a fixed address using a global counter minus one multiplied by 8, storing the entry pointer and an offset-adjusted base address into two global variables.
- `frag_lea_adda_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds a fixed memory address to a0, then adds an address to a0, then loads 19 into d7, then clears the memory at an offset from a0 (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `configure_blitter_display_windows`: Calls another routine four times, setting BltAfwm, BltAccRead, BltDpth, and BltSize registers between each call to configure four distinct display windows with different bitplane depths, widths, and heights.
- `load_level_sprites_via_dma`: Calls another routine, then indexes into a table at offset 20 of the current entry (selected by decrementing a global level counter and multiplying by 64) to load sprite data via DMA. It performs five separate DMA transfers, each enabling DMA through DMACON with value 33296, calling another routine, then disabling DMA with value 16, using different source addresses from the chip-base-relative table.
- `remap_sprite_tile_indices`: Loops over 10 entries of a structure at offset 8, masking each word to 12 bits and searching a lookup table for a match to replace it with a mapped value.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_lea_moveq_move_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 1919 to d7, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_lea_moveq_move_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 19 into d7, then loads 0 into d6, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then copies d6 to the memory at a1 (advancing a1), then adds 192 to d6, then loops back while counting down d7, then returns.
- `copy_sprite_data_to_buffer`: Loops over 20 entries in a source table, reading a word count from each entry and copying that many 32-bit longs from a chip-base-relative data area into a destination buffer.
- `initialize_blitter_and_setup_display`: Calls three sub-routines then configures the blitter by writing all-ones to BLTAFWM, a single bit to BLTAMOD, zero to BLTDPTH, 2048 to BLTAPTH, and word value 49180 to BLTSIZE. After another call it loops 20 times, computing a source address from a global base plus an offset table entry at stride 8, calling a processing routine for each iteration.
- `frag_movea_moveq_move_dbra_rts`: Short code fragment that copies an address to a0, then loads 0 into d0, then copies 6623 to d7, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `build_sprite_offset_table`: Clears a global accumulator and zeroes 42 longs in a table starting at a global address.
- `compute_sprite_chip_offsets`: Calls another routine, clears a global variable, then computes a base address from a level index into a table and stores it in a global.
- `fill_display_list_entries`: Writes two 16-byte display list entries by splitting a 32-bit value (read from a global plus 4) into high and low words at offsets 2 and 6, incrementing by 48 each iteration.
- `write_scroll_pattern_and_update_camera`: Writes a repeating 18-bit pattern into a table at chip address corresponding to a fixed address, storing two word values per entry across three entries with an 8-byte stride.
- `decode_and_copy_tile_maps`: Decodes compressed tile data into two separate chip memory buffers by calling a decompression routine four times, copying 1024 longs between source and destination in two passes.
- `decode_sprite_tile_data`: Looks up an 8-byte tile entry from a global table indexed by the low 10 bits of a word in a0 shifted left by 3, copies it to a temporary buffer, then conditionally byte-swaps the 8 bytes (bit 12 set) and applies a per-byte lookup through a palette or remap table at an absolute address (bit 11 set).
- `initialize_disk_drive_state`: Writes three chip-memory words (two with value 43690 and one with value 17545), reads a byte index from a global variable to look up a byte in a table, stores the result into two other globals, sets a word to 80 and another to 0, then calls three sub-routines in sequence before setting a word to 65535 and calling one more routine.
- `frag_move_lsr_cmp_beq_dbra_rts`: Short code fragment that copies a fixed memory address to d1, then shifts d1 right by 8, then copies d1 to d2, then copies a fixed memory address to d1, then shifts d1 right by 8, then compares d2 with d1, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `wait_for_vertical_blank_interrupt`: Increments a global frame counter by 5, clears a separate counter at a different global address, saves d0-d1 and the status register, raises the interrupt mask to level 3, then enters a loop that reads INTREQR waiting for bit 5 (vertical blank) to be set.
- `send_floppy_drive_step_commands`: Writes a byte pattern to the disk data register, adds a global byte value to constant 133 and writes the result back, sets a global flag to 1, then calls a sub-routine.
- `update_joystick_input`: Writes value 253 to CIAB_PRB, stores 5 in a global variable, calls a delay routine, then reads that global, adds it to 135, and writes the result back to CIAB_PRB. Sets the global to 1, calls the delay routine again, then returns.
- `wait_for_joystick_input`: Waits for specific bits in a hardware register to become set or cleared, then updates hardware port registers and calls other routines to process joystick input.
- `step_motor_by_position_delta`: Waits for bit 5 of CIAA_PRA to clear, then compares the current position in d0 against a stored global value after halving both; if they differ it pulses CIAB_PRB bits 0 and 1 in a loop to step a motor by the absolute difference, setting or clearing bit 1 of CIAB_PRB to choose direction.
- `frag_move_andi_divu_swap_rts`: Short code fragment that copies d0 to d1, then masks d1 with 65535, then divides d1 by 11 (unsigned), then copies d1 to d2, then masks d1 with 255, then masks d2 with an address, then swaps the halves of d2, then returns.
- `frag_lsr_subq_moveq_move_eor_dbra_andi`: Short code fragment that shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with an address, then returns.
- `decrypt_data_with_rotating_nibble_key`: Loops over a byte-count value derived from the upper byte of d3 combined with 7, performing a rotating nibble-based decryption on a 32-bit value in d0.
- `convert_case_between_ranges`: Converts lowercase ASCII letters in d2 or d1 to uppercase by subtracting 32 if they fall in the range 97 to 122, converts uppercase letters in d1 to lowercase by adding 32 if they fall in the range 65 to 90, and otherwise executes a busy-wait loop decrementing d2 from 32767 before returning.
- `load_and_verify_disk_tracks`: Sets a retry counter to 4 and loops: waits for the disk drive motor, configures the floppy controller registers (disk path, sync, length), scans chip memory at offset 2048 for a synchronization marker pattern, reads track data via a checksum-verified read routine, extracts a byte value using bit interleaving with mask a fixed address, and stores it into a global variable.
- `initialize_display_and_wait_disk`: Copies 32 words from a source table into a display structure, sets up two sprite coordinate tables with base addresses and increments of 48 bytes per entry, loads the coprocessor list pointer, enables DMA via the DMACON register writing value 34784, clears all interrupt requests, then waits in a loop for bit 5 of INTREQR and checks CIAA_PRA bit 7 before calling subroutines to complete initialization.
- `blit_sprites_from_table`: Reads bytes from a command list and searches a lookup table for matching entries; when found it computes a chip memory address using bit-shift arithmetic, calls another routine to set blitter parameters, then writes directly to the Blitter control registers (BLTDPTH, BLTAPTH, BLTSIZE) to initiate a blit operation.
- `copy_block_or_load_disk_data`: Reads a word from a global variable, doubles it, and uses it as an index into a table of pointers to load a base address.
- `interleave_even_bits_block`: It walks backward through a block of 32-bit words, interleaving the even bits of one source with the even bits of another into a destination, repeating until the counter reaches zero.
- `count_zero_words_in_table`: Iterates 256 times over consecutive longwords starting at a fixed memory address, accumulating a sum with carry extension into d0 and d2, then returns the bitwise complement of the accumulated result in d0.
- `set_joystick_control`: Sets joystick control registers to specific values, checks for a button press, and updates a global variable based on that check.
- `frag_addq_andi_rts`: Short code fragment that adds 1 to a fixed memory address, then masks a fixed memory address with 1, then returns.
- `process_game_state_update`: Checks a global flag at offset an address, then processes game state by calling multiple sub-routines (including conditional skips based on a level index compared against six specific values), decrementing a countdown timer at offset an address, and updating bit flags in a table at offset an address based on the level index using division by three to locate the correct byte.
- `frag_jsr_move_bsr_clr_rts`: Short code fragment that calls another routine, then copies 256 to a fixed memory address, then calls another routine, then copies 33024 to a fixed memory address, then calls another routine, then clears a fixed memory address (2 times in a row), then copies 16 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `decrypt_and_scramble_data_block`: Reads bit patterns from a mask table using a control byte stream, builds two 32-bit words by testing individual bits against a source byte, then XORs four words with constants (291, 17767, 35243, 52719), applies arithmetic transforms including subtraction and addition of fixed values.
- `select_tile_offset_by_range`: Compares values in d4 and a byte from a0 against thresholds 32, 64, and 80 to select one of three pointer offsets (base, plus 4, or plus 8) from a3 and computes a corresponding index in d7 or d6 by subtracting the threshold; performs this selection twice for two different source values.
- `swap_bits_between_words`: Reads longwords pointed to by a1 and a2, tests bit positions specified by d7 and d6 respectively, and swaps those bit states between the two words; if both pointers are equal it performs the swap in-place on the single word, otherwise it updates both memory locations.
- `scan_map_for_tile_matches`: Clears a 40-entry table of words, then reads four bytes from a level data structure and scans a 70-by-128 byte grid in chip memory; when a grid byte matches one of the four values it stores the row column coordinates and a match flag into the output table as four-byte entries.
- `update_scroll_and_blitter_display_list`: Computes a source address from two global coordinates, writes two rows of copper-style move entries into a display list buffer using a loop of 2 iterations with stride 48, then clamps a global vertical scroll value to at most 192 and stores it packed into a hardware register.
- `blit_display_chunks_from_table`: Checks a dirty flag; if set, clears it and computes chip memory source addresses from two global coordinates shifted right by 5.
- `reset_game_state_variables`: Writes zero or specific default constants to approximately 50 consecutive global word variables starting at offset 1ac98, clears an 18-byte block via a dbra loop, and conditionally initializes scroll position and camera variables when a mode variable equals 48.
- `update_object_positions_collisions`: Calls another routine with a chip memory pointer then iterates over a table of 19 objects checking type bytes at offset 30; for matching types it computes screen coordinates, checks collision bits in a bitmask array using row and column extraction, and updates position or state fields accordingly.
- `compute_nearest_direction_index`: Compares two coordinate pairs from global variables against thresholds with offsets 16 and 24 to compute a quadrant-based index in d4 by testing sign differences and magnitude ratios, then uses that index to look up a word from a table at offset 20dcc and stores the result into a global variable.
- `load_level_data_from_table`: Clears several global counters, computes an offset into a level table using a global index multiplied by 24, then if the index equals 55 loads chip memory pointers and display parameters from that entry.
- `dispatch_sound_effects`: Contains twelve blocks that each save the status register, raise interrupt priority to level 7, store a handler address into a global dispatch pointer at a fixed chip memory location, call through offset 8 of that structure, and restore the status register.
- `poll_joystick_input_buttons`: Reads JOY1DAT to detect joystick direction bits (bit 1 for left, bit 9 for right) and computes edge detection by shifting and XOR-ing with the original value.
- `reset_level_scroll_state`: Clears approximately thirty global words and longwords used for scrolling coordinates, tile-map state, and camera parameters to zero (with one exception set to 192), copies two coordinate globals into paired destination globals, sets a word to 2, then returns.
- `probe_bitplane_x_offset`: Tests whether a specific bit is set in a bitplane data structure at a horizontal offset advanced by the value in d5 from the base coordinates in d0 and d1.
- `probe_bitplane_y_offset`: Similar to a horizontal probe but advances the vertical coordinate in d1 by d5 instead of d0, testing bit occupancy in the bitplane data at each step.
- `traverse_compressed_tile_map`: Walks a compressed tile map in chip memory starting from a position derived from two global coordinates, decoding run-length and sub-address entries to accumulate pixel values into a running total while stepping through rows and columns.
- `select_and_validate_display_region`: Reads a global mode selector and branches on values 7, 8, or 9 to set a countdown counter and load a bounding-box table pointer.
- `clamp_and_pack_coordinates`: Clamps a negative value in d1 to zero, then adds either 32 or 56 to the result depending on a global flag.
- `clear_screen_with_blitter_fill`: Calls a blitter-wait routine, then writes all-ones to BLTAFWM, a single bit to BLTAMOD, zero to BLTDPTH, sets BLTAPTH to a fixed chip address, and writes 14340 to BLTSIZE to perform a large fill blit.
- `configure_blitter_and_build_display_list`: Calls a blitter-wait routine, then configures the blitter by writing to BLTAMOD, BLTBPTH, BLTCMOD, BLTAPTH, BLTDPTH, BLTSIZE, and BPLCON registers for a full-screen fill.
- `wait_blit_and_set_copper`: Polls bit 14 of DMACONR until the blitter is busy, then returns.

### Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr SR][f AGA].adf:INTRO.BIN#unpacked (raw code file, load address unknown)

- `initialize_interrupts_dma`: Masks a byte at the address in a0 with the value 23 (clearing bits 3, 5, 6, and 7), then sets bits 0, 4, and 5 of a global word by OR-ing with 49.
