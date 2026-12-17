# Game 5262 (Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05262). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3604560 top-level bytes in 336 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 110 of 110 named (0 author symbols), 110 of 110 described (11 by rule, 43 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3 of 3 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1312478 bytes, 92 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6102 of 6113 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 182344 |
| code | 924 |
| data | 2364982 |
| padding | 47158 |
| unused | 1009152 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:bootblock | 1 | 218 | 16 |
| logged disk load from Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf boot-block load | 1 | 164 | 1 |
| logged disk load from Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf bytes 1024-5632 (code never loaded by a reference run) | 1 | 0 | 0 |
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:INTRO2.BIN#unpacked (raw code file, load address unknown) | 1 | 82 | 1 |
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:PUGGSY.BIN#unpacked (raw code file, load address unknown) | 1 | 5566 | 90 |
| Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:INTRO.BIN#unpacked (raw code file, load address unknown) | 1 | 75 | 1 |
| Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MAPBITS2.LBM#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MAPBITS2.LBM#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPBITS2.LBM#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: file 3FINISHED.MOD (header 24892 bytes, blocks hold 976): its blocks are judged as raw blocks outside the filesystem
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:INTRO2.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (54555 -> 469870 bytes)
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:PUGGSY.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (81104 -> 412934 bytes)
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:INTRO.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (258357 -> 392810 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PYRAMID.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (234 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2GOBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16053 -> 52480 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2BRBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (7959 -> 26880 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2BEACH32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2486 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2WOOD32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2704 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2COVE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2653 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2LAKE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3608 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PIRATBOS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20233 -> 35656 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2OPTIONS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21067 -> 41620 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2SCALE3.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (176 -> 384 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2GALLEON.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (6833 -> 19920 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2LIGHT.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (147 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PARWATER.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1087 -> 1728 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2ENV06.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (73 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PYRABOSS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21345 -> 40968 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2STARFALL.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (22542 -> 46650 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2SCABACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (4987 -> 26880 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2SCALE1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (11690 -> 36402 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2WOOD.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (27347 -> 65280 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2COVE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (28433 -> 65280 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2WOODF1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (783 -> 1536 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2BIGRAC.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (5349 -> 16704 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2ENV04.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (128 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PYRAMID32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2752 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MW2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21305 -> 51200 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2GUARDPIC.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (8200 -> 22528 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2ENV02.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (124 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2REDTKEEP.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (25929 -> 42110 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2WOOD.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (408 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2KEEP32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2139 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2KEEPF4.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (386 -> 1536 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2BEACH.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (22436 -> 46100 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2REDTREE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (26921 -> 43270 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2KEEP.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16589 -> 46080 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2LITEHOUS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (11220 -> 29466 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2KEEPF2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (525 -> 1536 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2TOWN32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3810 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MAPF.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1140 -> 4096 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PIRATE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (23505 -> 41672 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2LIGHT.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20021 -> 49920 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2LAKE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (27410 -> 65280 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2KEEP.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (208 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2WEIRD1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3645 -> 26880 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PARROT.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3836 -> 17280 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2ENV08.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (75 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MAPE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1064 -> 4096 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2LAKE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (429 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2BADGER.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16205 -> 56832 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2TOWN.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (46168 -> 84480 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2ENV07.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (139 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2LEVLCOMP.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (26394 -> 46506 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2SCALE2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2050 -> 12288 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2UNIRAC.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1947 -> 5280 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PIRAMIDS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (9356 -> 20998 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2WOODF2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (798 -> 1536 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PARBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3478 -> 19200 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2ENV05.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (164 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2TOWN.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (333 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MW3.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (13046 -> 51200 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2BEACH.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21318 -> 53760 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2ENV03.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (120 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MAPBITS2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (971 -> 10752 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2COGS.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16205 -> 56832 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MW1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16802 -> 51200 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2LIGHT32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2474 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2REDTREEB.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20575 -> 40968 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2SPLINTER.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (12347 -> 31584 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2ENV01.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (95 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2BEACH.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (274 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2KEEPF3.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (528 -> 1536 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2GMOD.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (9200 -> 17840 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PYRAMID.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21842 -> 57600 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2COVE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (626 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MAPBLOCKS.BIN: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3814 -> 7296 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MAPSCRN.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (14900 -> 33916 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2TITLE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (25107 -> 42938 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2KEEPF1.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (397 -> 1536 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PARROTFI.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (561 -> 4608 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2PARROTSH.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (434 -> 864 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MAPE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1064 -> 4096 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3RACLAN32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (3650 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3TEMPLE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2143 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3ENV15.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (80 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3FORGE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (417 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MINE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (22767 -> 65280 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3AZTCTMPL.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20380 -> 46638 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3DKSKULLB.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16967 -> 35836 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3ENV13.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (100 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3RACLAN.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (27436 -> 69120 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3SKULL32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2963 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3TEMPLE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (16913 -> 46080 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3FIREMBOS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (20028 -> 35182 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3DIAMOND.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (9200 -> 17840 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MAPSCRN.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (14900 -> 33916 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MAPBITS2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (971 -> 10752 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3DRAGBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (6514 -> 26880 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3FALLS.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19116 -> 53760 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3BSPLITS.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1115 -> 15360 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MW4.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19492 -> 51200 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3ENV09.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (102 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3OPTIONS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21067 -> 41620 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3FORGE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (24184 -> 43772 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3ENV16.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (73 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3DARKBLDE.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (24084 -> 48876 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3BADGBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (5037 -> 26880 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3FALLS.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (180 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MILL.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (331 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3ENV14.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (99 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3FALLS32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2347 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3HEART32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2571 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3ANGLTEAR.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19848 -> 48286 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3SKULL.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (23961 -> 49920 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3BLADE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (24148 -> 53760 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3ENV12.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (73 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3DSKLCAST.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (25962 -> 43598 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MFIRHART.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (22403 -> 44232 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3BADGER.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (17693 -> 33792 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3BADGMILL.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19808 -> 39088 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3HIDNCITY.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (23943 -> 45744 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MINE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (340 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3BLADE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2758 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3END2.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (8462 -> 19600 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3HIDNCBOS.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (19959 -> 38518 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3ENV10.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (92 -> 1312 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3BLADE.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (252 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3DOME.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2464 -> 4608 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3LASER.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (755 -> 4032 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MAPF.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (1140 -> 4096 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3FORGE32.CMP: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (2256 -> 8192 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3SUPRFINI.MOD: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (28718 -> 65030 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MILL.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (21643 -> 61440 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MW5.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (15025 -> 51200 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3FORGE.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (23001 -> 57600 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3KINGBACK.LBM: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (17083 -> 26880 bytes)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3ENV17.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (112 -> 1312 bytes)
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
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf: the boot block reads 4096 bytes from disk offset 417280 to an address (found statically); recovered as a unit
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf: the boot block reads 9216 bytes from disk offset 428032 to an address (found statically); recovered as a unit
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf: the boot block reads 512 bytes from disk offset 0 to an address (found statically); recovered as a unit
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf: bytes 1024-5632 look like code no run loaded: recovered position-independently (load address unknown)
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:INTRO2.BIN#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:PUGGSY.BIN#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:INTRO.BIN#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf:2MAPBITS2.LBM#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf:3MAPBITS2.LBM#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf:1MAPBITS2.LBM#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+displacement, 1 operand
- Puggsy (1994)(Psygnosis)(Boot)[cr DLM][t +14 TRZ]/Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf: 4 logged loads cover 4608 bytes of the image
- Puggsy (1994)(Psygnosis)[cr DLM](2)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 3 of 4)(2).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: blocks 893-893 (bytes 457216-457728) outside the filesystem hold data, not code (opcode density 0.023, entropy 7.16)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: blocks 901-901 (bytes 461312-461824) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.81)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: blocks 924-924 (bytes 473088-473600) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.62)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: blocks 947-947 (bytes 484864-485376) outside the filesystem hold data, not code (opcode density 0.004, entropy 7.09)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: blocks 960-960 (bytes 491520-492032) outside the filesystem hold data, not code (opcode density 0.008, entropy 7.02)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: blocks 964-967 (bytes 493568-495616) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.29)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: blocks 1323-1333 (bytes 677376-683008) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.02)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: blocks 1335-1336 (bytes 683520-684544) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.79)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: blocks 1601-1609 (bytes 819712-824320) outside the filesystem hold data, not code (opcode density 0.012, entropy 7.19)
- Puggsy (1994)(Psygnosis)[cr DLM](3)/Puggsy (1994)(Psygnosis)[cr DLM](Disk 4 of 4)(3).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- puggsy (1994)(psygnosis)[1113](disk 2 of 4)/Puggsy (1994)(Psygnosis)[1113](Disk 2 of 4).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- 6 never-loaded region(s), 899544 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 11 packed track region(s), 127488 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:INTRO.BIN#unpacked (raw code file, load address unknown)

## Copy protection found

- none found

## Functions


### Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:bootblock

- `initialize_bootblock_entry`: Calls a routine to copy the boot block to chip memory, disables DMA via DMACON, clears both CIAA interrupt control registers, re-enables DMA with bit 15 set, initializes supervisor and user stack pointers from PC-relative addresses, loads a program pointer into a0, stores it in a global variable, and enters supervisor mode via trap.
- `copy_boot_block_to_chip_memory`: Sets the supervisor mode bits to 8192, initializes both the supervisor stack pointer and user stack pointer from PC-relative addresses, then copies 1024 bytes in a loop from a local source into chip memory at address an address.
- `initialize_chipset_and_load_data`: Sets up the supervisor stack pointer and user stack pointer, zeroes all data registers, writes DMACON to enable DMA channels, clears COLOR00, stores a six-byte signature pattern at an offset from a base address in a2, then calls three sub-routines in sequence.
- `frag_subi_bpl_bsr_jmp`: Short code fragment that subtracts 5368 from a fixed memory address, then branches if the last result was not negative, then calls another routine, then jumps to another point in the code.
- `frag_btst_bne_move_bset_bra`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then tests bit 0 of d0, then branches if the last result was not zero, then sets bit 2 of a fixed memory address, then jumps to another point in the code.
- `read_disk_sector_data`: Configures DMA, disk controller registers, and interrupt request for a disk read, waits for completion, then scans the buffer for sync markers to extract sector data with bit-deinterleaving, clamping the row count between 8 and 10.
- `scan_disk_sector_sync_markers`: Validates that a row count in d6 is at least 8 (clamping to 8 if not), then scans through data pointed to by a0 looking for two consecutive 16-bit sync markers of value 17545, extracts and bit-masks two longwords using pattern an address to compute a byte value in d0, checks it against a global threshold, and branches to process or skip based on the comparison.
- `deinterleave_boot_screen_planes`: Loops over rows, multiplying a row index by 488 to compute source offsets, then calls a bit-plane interleave routine with width 488 and height 512.
- `frag_move_add_btst_bne_addq_beq_rts`: Short code fragment that copies 5368 to d5, then adds d5 to a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_bclr_bset_move_bsr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 160 to d0, then calls another routine, then returns.
- `interleave_bit_planes_loop`: Loops d0 times, reading two long words from buffers pointed to by a0 and a0+d1, masking each with the alternating-bit mask an address, shifting the first left by one bit, OR-ing them together, and writing the result to the output buffer at a1; after the loop it updates a0 to point past the interleaved source data.
- `frag_move_bsr_addi_rts`: Short code fragment that copies 125 to a fixed memory address, then copies 3 to d0, then calls another routine, then copies 133 to d0, then adds 112 to d0, then copies d0 to a fixed memory address, then copies 80 to d0, then calls another routine, then returns.
- `frag_move_bsr_addi_rts_2`: Short code fragment that copies 253 to a fixed memory address, then copies 3 to d0, then calls another routine, then copies 135 to d0, then adds 112 to d0, then copies d0 to a fixed memory address, then copies 80 to d0, then calls another routine, then returns.
- `frag_asl_bsr_move_cmp_beq_dbra_rts`: Short code fragment that shifts d0 left by 1, then calls another routine, then copies d1 to d2, then calls another routine, then compares d2 with d1, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `frag_move_lsr_andi_asl_add_rts`: Short code fragment that copies a fixed memory address to d1, then shifts d1 right by 8, then copies a fixed memory address to d2, then masks d2 with 1, then shifts d2 left by 8, then adds d2 to d1, then returns.
- `load_program_via_disk_io`: Performs three consecutive disk I/O operations using an IORequest structure pointed to by a1: the first loads 4096 bytes from chip memory address a fixed address into a fixed address and jumps to that address, the second loads 9216 bytes from a fixed address into a fixed address and jumps to a fixed address, and the third loads 512 bytes from address zero into a fixed address.

### logged disk load from Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf boot-block load

- `decompress_imp_data`: Decompresses IMP!-tagged compressed data by reading a header with source and destination offsets, copying 6 four-byte entries into a local lookup table, then decoding variable-length bitstream tokens to expand bytes from the source region into the output buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_divu_move_mulu_sub_rts_bra`: Short code fragment that divides d0 by 11 (unsigned), then copies d0 to d2, then multiplies d2 by 11 (unsigned), then subtracts d2 from d1, then returns, then copies 3840 to a fixed memory address, then copies 15 to a fixed memory address, then jumps to another point in the code.

### Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:INTRO2.BIN#unpacked (raw code file, load address unknown)

- `reset_and_initialize_system`: Sets the stack pointer, calls an external routine, disables DMA and interrupts by writing 7fff to DMACON and INTENA, masks both CIA interrupt control registers, triggers a supervisor trap via COPJMP1, then re-enables DMA with specific display settings, loads a custom display driver structure, checks the disk-change bit in INTREQR, and conditionally calls further initialization routines or installs a new vector.

### Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:PUGGSY.BIN#unpacked (raw code file, load address unknown)

- `initialize_game_system`: Sets the stack pointer, disables DMA and interrupts via hardware registers, triggers a supervisor trap, then branches to the main initialization sequence which sets interrupt priority, loads chipset blocks, clears memory arrays, configures display windows, and initializes game state variables.
- `frag_lea_move_moveq_swap_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 71168 to d0, then loads 2 into d7, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `reset_level_state_variables`: Stores two long-word constants into consecutive global variables, copies a word from one global to another, decrements a word by one and stores the low byte to a separate global, then zeroes seven additional word-sized global variables in sequence.
- `load_two_chipset_blocks_via_blit`: Reads a byte from a global variable and copies it to two other globals, sets blitter source and destination pointers (one from a fixed address, one from a base pointer plus offset 2468a), enables DMA via DMACON, calls the blitter routine, then disables DMA; repeats the same pattern for a second block using different global destinations, and finally calls two more subroutines with additional pointer arguments.
- `frag_movea_move_lea_jsr_rts`: Short code fragment that copies a fixed memory address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `frag_movea_adda_move_lea_jsr_rts`: Short code fragment that copies a fixed memory address to a1, then adds 38472 to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `frag_movea_adda_move_lea_jsr_rts_2`: Short code fragment that copies a fixed memory address to a1, then adds an address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `frag_movea_adda_move_lea_jsr_rts_3`: Short code fragment that copies a fixed memory address to a1, then adds an address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `load_four_chipset_blocks_via_blit`: Calls an external routine, then performs four identical blit transfers: each sets the blitter source from a base pointer plus a different offset (27de2, 2ac62, 2cb62, 2f9e2), sets the destination to successive global byte locations, enables DMA via DMACON, calls the blitter routine, and disables DMA.
- `frag_movea_adda_move_lea_jsr_rts_4`: Short code fragment that copies a fixed memory address to a1, then adds an address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `load_blocks_and_clear_word_arrays`: Performs two chipset-to-memory blit transfers using source offsets 2630a and 2728a from a base pointer, storing destination pointers in globals; then zeroes thirty-two consecutive words at offset 440 from the second destination, and another thirty-two words starting sixty-four bytes further.
- `frag_movea_adda_move_lea_jsr_rts_5`: Short code fragment that copies a fixed memory address to a1, then adds an address to a1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the memory at a0 to a fixed memory address, then copies 33296 to a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then returns.
- `load_chipset_blocks_with_early_return`: Performs two blit transfers using source offsets 34952 and 3659e from a base pointer to successive global byte destinations, enabling and disabling DMA around each blitter call; after the first return there is unreachable code that performs a third blit transfer with offset 5339e.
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
- `patch_display_driver_or_fill_tables`: If a global variable equals 20, computes an address by adding a base pointer stored at another global location plus offset an address, then writes two 32-bit values containing Motorola 68000 opcodes into that structure at offsets 288 and 384.
- `process_level_by_type_code`: Checks a global type code and branches on three values.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d7, then loads 0 into d0, then copies d0 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `load_sound_effect_by_id`: Reads a global effect identifier and branches on its value (7, 9, 10, 11, 12, 18, 34, 54, or 62) to select one or two sound sample descriptors from a table.
- `frag_lea_moveq_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 23 into d7, then copies an address to d0, then copies d0 to the memory at a0 (advancing a0), then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `load_sprites_via_dma`: Performs three DMA-based sprite loads by setting source and destination pointers in global variables, enabling DMA via a write to the DMACON register with value 33296, calling another routine, then disabling DMA by writing 16 to DMACON. Each load copies a byte from a source buffer into a different global variable before initiating the transfer.
- `load_level_and_dispatch`: Indexes into a table at a fixed address using a global counter minus one multiplied by 8, storing the entry pointer and an offset-adjusted base address into two global variables.
- `frag_lea_adda_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds a fixed memory address to a0, then adds an address to a0, then loads 19 into d7, then clears the memory at an offset from a0 (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `configure_blitter_display_windows`: Calls another routine four times, setting BltAwmMod, BltCon0, BltDpth, and BltSize registers between each call to configure four distinct display windows with different bitplane depths, widths, and heights.
- `load_level_sprites_via_dma`: Calls another routine, then indexes into a table at offset 20 of the current entry (selected by decrementing a global level counter and multiplying by 64) to load sprite data via DMA. It performs five separate DMA transfers, each enabling DMA through DMACON with value 33296, calling another routine, then disabling DMA with value 16, using different source addresses from the chip-base-relative table.
- `remap_sprite_tile_indices`: Loops over 10 entries of a structure at offset 8, masking each word to 12 bits and searching a lookup table for a match to replace it with a mapped value.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_lea_moveq_move_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 1919 to d7, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_lea_moveq_move_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 19 into d7, then loads 0 into d6, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then copies d6 to the memory at a1 (advancing a1), then adds 192 to d6, then loops back while counting down d7, then returns.
- `copy_sprite_data_to_buffer`: Loops over 20 entries in a source table, reading a word count from each entry and copying that many 32-bit longs from a chip-base-relative data area into a destination buffer.
- `initialize_blitter_and_setup_display`: Calls three sub-routines then configures the blitter by writing to BLTCON0, BLTAHLF, BLTAMOD, BLTDPTH, and BLTSIZE registers.
- `frag_movea_moveq_move_dbra_rts`: Short code fragment that copies an address to a0, then loads 0 into d0, then copies 6623 to d7, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `build_sprite_offset_table`: Clears a global accumulator and zeroes 42 longs in a table starting at a global address.
- `compute_sprite_chip_offsets`: Calls another routine, clears a global variable, then computes a base address from a level index into a table and stores it in a global.
- `fill_display_list_entries`: Writes two 16-byte display list entries by splitting a 32-bit value (read from a global plus 4) into high and low words at offsets 2 and 6, incrementing by 48 each iteration.
- `initialize_scroll_and_camera`: Writes a repeating 18-bit pattern into a table at chip address corresponding to a fixed address, storing two word values per entry across three entries with an 8-byte stride.
- `decode_and_copy_tile_maps`: Calls a decompression routine four times to decode compressed tile data into two separate chip memory buffers, copying 1024 longs between source and destination in each of two passes.
- `decode_sprite_tile_data`: Looks up an entry in a global table indexed by the low 10 bits of the value in a0 shifted left by 3, then optionally reverses byte order if bit 4 and applies a lookup-table substitution if bit 3 are set in the high byte.
- `initialize_disk_drive_state`: Writes three chip-memory words (two with value 43690 and one with value 17545), reads a byte index from a global variable to look up a byte in a table, stores the result into two other globals, sets a word to 80 and another to 0, then calls three sub-routines in sequence before setting a word to 65535 and calling one more routine.
- `frag_move_lsr_cmp_beq_dbra_rts`: Short code fragment that copies a fixed memory address to d1, then shifts d1 right by 8, then copies d1 to d2, then copies a fixed memory address to d1, then shifts d1 right by 8, then compares d2 with d1, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `wait_for_disk_interrupt_count`: Adds 5 to a global counter, clears another global word, saves registers and status register, raises supervisor priority to 9984, then polls INTREQR for bit 5 in a loop while incrementing the second global until it matches the first; on match it restores registers and status and returns, otherwise it calls a delay routine and jumps through a vector.
- `send_disk_drive_command_sequence`: Writes value 125 to CIAB_PRB, computes a byte by adding a global to 133 and writes the result back to CIAB_PRB, sets a global counter to 1, calls a timing routine, then toggles bits 0 and 1 of CIAB_PRB in sequence while calling delay routines with value 120 between each toggle; finally tests CIAA_PRA bit 2 and branches accordingly.
- `update_joystick_input_register`: Writes value 253 to CIAB_PRB, stores 5 in a global variable, and calls a delay routine.
- `wait_for_joystick_input`: Waits for specific bits in a hardware register to become set or cleared, then updates hardware port registers and calls other routines to process joystick input.
- `step_motor_by_direction`: Waits until bit 5 of CIAA_PRA clears, then compares the current position in d0 against a stored previous value (halved) to determine direction; it pulses CIAB_PRB bits 0 and 1 to step a stepper motor clockwise or counter-clockwise by calling another routine repeatedly for the computed number of steps.
- `frag_move_andi_divu_swap_rts`: Short code fragment that copies d0 to d1, then masks d1 with 65535, then divides d1 by 11 (unsigned), then copies d1 to d2, then masks d1 with 255, then masks d2 with an address, then swaps the halves of d2, then returns.
- `frag_lsr_subq_moveq_move_eor_dbra_andi`: Short code fragment that shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with an address, then returns.
- `rotate_and_xor_data_loop`: Loops eight times, each iteration rotating a 32-bit value in d1 left by four bits to select a nibble index, then combining that nibble with the high byte of another value in d0 via XOR and shifting d0 left by four bits.
- `convert_case_between_ranges`: Converts lowercase ASCII letters in d2 or d1 to uppercase by subtracting 32 if they fall in the range 97 to 122, converts uppercase letters in d1 to lowercase by adding 32 if they fall in the range 65 to 90, and otherwise executes a busy-wait loop decrementing d2 from 32767 before returning.
- `load_disk_track_data`: Retries up to five times to read track data from the disk into chip memory, configuring the floppy controller registers and scanning for a sync marker in the DMA buffer before extracting and storing sector information into display tables.
- `initialize_display_and_wait_disk`: Copies 32 words from a source table into a display structure, sets up two sprite coordinate tables with base addresses and increments of 48 bytes per entry across two iterations each, loads the coprocessor list pointer, enables DMA via DMACON writing value 34784, clears all interrupt requests, then waits in a loop for bit 5 of INTREQR and checks CIAA_PRA bit 7 before calling subroutines to complete initialization.
- `blit_sprites_from_table`: Reads bytes from a command list and searches a lookup table for matching entries; when found it computes a chip memory address using bit-shift arithmetic, calls another routine to set blitter parameters, then writes directly to the Blitter control registers (BLTDPTH, BLTAPTH, BLTSIZE) to initiate a blit operation.
- `copy_block_check_type_flag`: Reads a global index, shifts it left by two, and uses it to look up a pointer from a table at an absolute address.
- `interleave_even_bits_block`: It walks backward through a block of 32-bit words, interleaving the even bits of one source with the even bits of another into a destination, repeating until the counter reaches zero.
- `count_zero_words_in_table`: Iterates 256 times over consecutive longwords starting at a fixed memory address, accumulating a sum with carry extension into d0 and d2, then returns the bitwise complement of the accumulated result in d0.
- `set_joystick_control`: Sets joystick control registers to specific values, checks for a button press, and updates a global variable based on that check.
- `frag_addq_andi_rts`: Short code fragment that adds 1 to a fixed memory address, then masks a fixed memory address with 1, then returns.
- `process_game_state_update`: Checks a global flag, then processes game state by calling multiple sub-routines, decrementing a countdown timer, and updating bit flags in a 16-byte table at offset a fixed address based on a level index.
- `frag_jsr_move_bsr_clr_rts`: Short code fragment that calls another routine, then copies 256 to a fixed memory address, then calls another routine, then copies 33024 to a fixed memory address, then calls another routine, then clears a fixed memory address (2 times in a row), then copies 16 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `decrypt_and_scramble_data_block`: Reads bit patterns from a mask table using a control byte stream, builds two 32-bit words, then XORs four words with constants (291, 17767, 35243, 52719), applies arithmetic transforms, and runs two loops of 80 and 80 iterations calling helper routines to further process the data.
- `select_tile_offset_by_range`: Compares values in d4 and a byte from a0 against thresholds 32, 64, and 80 to select one of three pointer offsets (base, plus 4, or plus 8) from a3 and computes a corresponding index in d7 or d6 by subtracting the threshold; performs this selection twice for two different source values.
- `swap_bits_between_words`: Reads longwords pointed to by a1 and a2, tests bit positions specified by d7 and d6 respectively, and swaps those bit states between the two words; if both pointers are equal it performs the swap in-place on the single word, otherwise it updates both memory locations.
- `scan_map_for_tile_matches`: Clears a 40-entry table of words, then reads four bytes from a level data structure and scans a 70-by-128 byte grid in chip memory; when a grid byte matches one of the four values it stores the row column coordinates and a match flag into the output table as four-byte entries.
- `update_scroll_camera_blitter`: Computes chip-memory source addresses from camera scroll offsets stored in global words, writes blitter control values into a table at a fixed address using a two-iteration loop, then clamps the horizontal scroll to a maximum of 192 and stores the combined result with bit 0 set into a hardware register.
- `render_scrolling_background_via_blitter`: Checks a dirty flag; if set it clears it, computes chip-memory source addresses from camera scroll offsets stored in two global words, and loops eight times writing BLTAPTH, BLTDPTH, and BLTSIZE registers to fill screen rows with mode 6146.
- `reset_game_state_variables`: Writes zero or specific default constants to approximately 50 consecutive global word variables starting at offset 1ac98, clears an 18-byte block via a dbra loop, and conditionally initializes scroll position and camera variables when a mode variable equals 48.
- `update_object_positions_collisions`: Calls another routine with a chip memory pointer then iterates over a table of 19 objects checking type bytes at offset 30; for matching types it computes screen coordinates, checks collision bits in a bitmask array using row and column extraction, and updates position or state fields accordingly.
- `compute_nearest_direction_index`: Compares two coordinate pairs from global variables against thresholds with offsets 16 and 24 to compute a quadrant-based index in d4 by testing sign differences and magnitude ratios, then uses that index to look up a word from a table at offset 20dcc and stores the result into a global variable.
- `load_level_data_from_table`: Clears several global counters, computes an offset into a level table using a global index multiplied by 24, then if the index equals 55 loads chip memory pointers and display parameters from that entry.
- `dispatch_sound_effects`: Contains twelve blocks that each save the status register, raise interrupt priority to level 7, store a handler address into a global dispatch pointer at a fixed chip memory location, call through offset 8 of that structure, and restore the status register.
- `read_joystick_button_state`: Reads JOY1DAT and CIAA_PRA to determine which buttons are pressed, then sets or clears individual bits (0 through 7) in a global byte at offset 454 of chip memory accordingly.
- `reset_level_scroll_state`: Clears approximately thirty global words and longwords used for scrolling coordinates, tile-map state, and camera parameters to zero (with one exception set to 192), copies two coordinate globals into paired destination globals, sets a word to 2, then returns.
- `probe_bitplane_x_offset`: Tests whether a specific bit is set in a bitplane data structure at a horizontal offset advanced by the value in d5 from the base coordinates in d0 and d1.
- `probe_bitplane_y_offset`: Similar to a horizontal probe but advances the vertical coordinate in d1 by d5 instead of d0, testing bit occupancy in the bitplane data at each step.
- `traverse_compressed_tile_map`: Walks a compressed tile map in chip memory starting from a position derived from two global coordinates, decoding run-length and sub-address entries to accumulate pixel values into a running total while stepping through rows and columns.
- `setup_level_display_list`: Selects one of three coordinate tables based on a global level index (7, 8, or 9), then performs an axis-aligned bounding-box overlap test between the player position and each table entry.
- `clamp_and_pack_coordinates`: Clamps a negative value in d1 to zero, then adds either 32 or 56 to the result depending on a global flag.
- `clear_screen_with_blitter_fill`: Calls a blitter-wait routine, then writes to BLTCON0, BLTAHLF, BLTAMOD, BLTDPTH, and BLTSIZE registers to fill chip memory starting at address a fixed address with a solid pattern using a single large blit operation.
- `build_sprite_display_list`: Calls a blitter-wait routine then configures the blitter for a full-screen fill.
- `wait_blit_and_set_copper`: Polls bit 14 of DMACONR until the blitter is busy, then returns.

### Puggsy (1994)(Psygnosis)(Disk 1 of 4)(Boot)[cr DLM][t +14 TRZ].adf:INTRO.BIN#unpacked (raw code file, load address unknown)

- `mask_global_and_byte_flags`: Clears all bits except bits 0, 1, 2 and 4 of the byte pointed to by a0, then sets bits 0, 4 and 5 in a global variable.
