# Game 2990 (BubbleGun v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02990). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3244666 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 218 of 218 named (0 author symbols), 218 of 218 described (51 by rule, 164 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4239 of 4239 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1024 bytes, 6 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10818 of 10818 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 439756 |
| code | 44816 |
| data | 2695758 |
| padding | 80 |
| unused | 64256 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 104 | 8 |
| logged disk load from Disk.1 | 1 | 193 | 16 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 9590 | 151 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 816 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 43 | 22 |
| Disk.1 bytes 0-256 (code never loaded by a reference run) | 1 | 0 | 0 |
| Disk.1 bytes 768-1024 (code never loaded by a reference run) | 1 | 0 | 0 |
| Disk.1 chunks 1-2 (bytes 256-768) (code never loaded by a reference run, load address unknown) | 1 | 62 | 6 |

## Cases handled

- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: raw disk image (828416 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: raw disk image (609280 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BubbleGun_v1.0/BubbleGun_v1.0.hdf: hard-disk image (AmigaDOS OFS, 3488 blocks): its filesystem parses and all 6 files in it are byte-identical to the extracted tree BubbleGun_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 5 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: bytes 0-256 look like code no run loaded: recovered position-independently (load address unknown)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: bytes 768-1024 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: 7 logged loads cover 472064 bytes of the image
- Disk.1 chunks 1-2 (bytes 256-768) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 200 of 512 bytes decode)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 1846-1980 (bytes 472576-507136) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.65)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2002-2043 (bytes 512512-523264) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.30)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2062-2073 (bytes 527872-530944) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.18)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2092-2102 (bytes 535552-538368) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.38)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2122-2178 (bytes 543232-557824) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.33)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2180-2196 (bytes 558080-562432) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.72)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2198-2198 (bytes 562688-562944) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.85)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2200-2216 (bytes 563200-567552) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.10)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2218-2218 (bytes 567808-568064) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.85)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2220-2236 (bytes 568320-572672) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.04)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2238-2238 (bytes 572928-573184) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.85)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2240-2256 (bytes 573440-577792) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.87)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2258-2258 (bytes 578048-578304) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.85)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2260-2276 (bytes 578560-582912) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.41)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2278-2278 (bytes 583168-583424) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.85)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2281-2380 (bytes 583936-609536) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.44)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2406-2592 (bytes 615936-663808) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.97)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2594-2599 (bytes 664064-665600) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.37)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2602-2612 (bytes 666112-668928) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.92)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2614-2630 (bytes 669184-673536) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.65)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2632-2632 (bytes 673792-674048) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.85)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2634-2652 (bytes 674304-679168) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.82)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2654-2672 (bytes 679424-684288) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.73)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2674-2690 (bytes 684544-688896) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.71)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2692-2709 (bytes 689152-693760) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.94)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2711-2712 (bytes 694016-694528) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.49)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2714-2730 (bytes 694784-699136) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.59)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2732-2749 (bytes 699392-704000) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.65)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2751-2752 (bytes 704256-704768) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.49)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2754-2782 (bytes 705024-712448) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.66)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2784-2852 (bytes 712704-730368) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.98)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 2854-3086 (bytes 730624-790272) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.12)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 3088-3104 (bytes 790528-794880) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.12)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 3106-3106 (bytes 795136-795392) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.87)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 3108-3146 (bytes 795648-805632) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.94)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 3148-3164 (bytes 805888-810240) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.11)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 3166-3184 (bytes 810496-815360) outside the filesystem hold data, not code (opcode density 0.003, entropy 2.78)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 3186-3204 (bytes 815616-820480) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.99)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 3206-3223 (bytes 820736-825344) outside the filesystem hold data, not code (opcode density 0.003, entropy 2.47)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 3225-3226 (bytes 825600-826112) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.81)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.1: chunks 3228-3235 (bytes 826368-828416) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.86)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 0-0 (bytes 0-256) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.27)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 3-100 (bytes 768-25856) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.65)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 102-228 (bytes 26112-58624) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.65)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 233-289 (bytes 59648-74240) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.17)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 314-334 (bytes 80384-85760) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.56)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 336-352 (bytes 86016-90368) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.74)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 354-371 (bytes 90624-95232) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.31)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 373-374 (bytes 95488-96000) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.36)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 376-392 (bytes 96256-100608) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.87)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 394-412 (bytes 100864-105728) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.76)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 414-432 (bytes 105984-110848) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.64)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 434-452 (bytes 111104-115968) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.57)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 454-562 (bytes 116224-144128) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.06)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 564-788 (bytes 144384-201984) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.74)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 790-806 (bytes 202240-206592) outside the filesystem hold data, not code (opcode density 0.007, entropy 3.83)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 808-828 (bytes 206848-212224) outside the filesystem hold data, not code (opcode density 0.005, entropy 3.10)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 830-846 (bytes 212480-216832) outside the filesystem hold data, not code (opcode density 0.018, entropy 3.56)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 848-866 (bytes 217088-221952) outside the filesystem hold data, not code (opcode density 0.009, entropy 3.43)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 868-885 (bytes 222208-226816) outside the filesystem hold data, not code (opcode density 0.019, entropy 3.27)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 887-888 (bytes 227072-227584) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.71)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 890-906 (bytes 227840-232192) outside the filesystem hold data, not code (opcode density 0.006, entropy 3.81)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 908-928 (bytes 232448-237824) outside the filesystem hold data, not code (opcode density 0.005, entropy 2.89)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 930-946 (bytes 238080-242432) outside the filesystem hold data, not code (opcode density 0.018, entropy 3.63)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 948-949 (bytes 242688-243200) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.82)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 951-1048 (bytes 243456-268544) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.82)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1050-1282 (bytes 268800-328448) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.71)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1284-1300 (bytes 328704-333056) outside the filesystem hold data, not code (opcode density 0.003, entropy 2.23)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1302-1302 (bytes 333312-333568) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.40)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1304-1320 (bytes 333824-338176) outside the filesystem hold data, not code (opcode density 0.005, entropy 2.44)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1322-1340 (bytes 338432-343296) outside the filesystem hold data, not code (opcode density 0.005, entropy 2.41)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1342-1360 (bytes 343552-348416) outside the filesystem hold data, not code (opcode density 0.006, entropy 2.35)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1362-1379 (bytes 348672-353280) outside the filesystem hold data, not code (opcode density 0.006, entropy 2.32)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1381-1382 (bytes 353536-354048) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.34)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1384-1400 (bytes 354304-358656) outside the filesystem hold data, not code (opcode density 0.006, entropy 2.56)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1402-1419 (bytes 358912-363520) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.16)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1421-1422 (bytes 363776-364288) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.33)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1425-1522 (bytes 364800-389888) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.61)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1524-1756 (bytes 390144-449792) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.83)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1758-1774 (bytes 450048-454400) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.51)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1776-1794 (bytes 454656-459520) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.33)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1796-1814 (bytes 459776-464640) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.67)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1816-1833 (bytes 464896-469504) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.32)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1835-1836 (bytes 469760-470272) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.23)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1838-1854 (bytes 470528-474880) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.60)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1856-1874 (bytes 475136-480000) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.34)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1876-1893 (bytes 480256-484864) outside the filesystem hold data, not code (opcode density 0.003, entropy 1.87)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1895-1896 (bytes 485120-485632) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.71)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1899-1996 (bytes 486144-511232) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.47)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 1998-2147 (bytes 511488-549888) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.52)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2174-2230 (bytes 556544-571136) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.70)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2232-2248 (bytes 571392-575744) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.24)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2250-2267 (bytes 576000-580608) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.32)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2269-2270 (bytes 580864-581376) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.81)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2272-2288 (bytes 581632-585984) outside the filesystem hold data, not code (opcode density 0.007, entropy 2.65)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2290-2308 (bytes 586240-591104) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.59)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2310-2328 (bytes 591360-596224) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.34)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2330-2348 (bytes 596480-601344) outside the filesystem hold data, not code (opcode density 0.007, entropy 2.39)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2350-2367 (bytes 601600-606208) outside the filesystem hold data, not code (opcode density 0.007, entropy 2.31)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2369-2370 (bytes 606464-606976) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.60)
- BubbleGun_v1.0/BubbleGun_v1.0_hdf/BubbleGun/Disk.2: chunks 2372-2379 (bytes 607232-609280) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.86)
- 2 never-loaded region(s), 512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `toggle_hardware_bits` (Disk.1 +an address loaded at an address (1024 bytes)): Sets a word in a structure in a6, calculates a value by dividing d2 by two, and performs several bit-clearing operations on the CIAB_PRB register before calling two other routines and conditionally clearing bit 2 of a structure in a6. Kind: disk hardware/timing check. Pass path: The loop continues and executes the data copy block (the `do-while` loop copying from `puVar5` to `puVar4`) as long as the hardware state/timing conditions are met..
- `process_pattern_buffer_and_update` (Disk.1 +an address loaded at an address (360960 bytes)): Calculates pattern indices and offsets based on a division by eleven, then updates a hardware register and a structure in a0. Kind: disk hardware/sync check. Pass path: the loop continues and processes the pattern buffer via the memory copy loop.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_interrupt_vectors`: Stores a pointer from a0 into a global variable, calls a routine through a pointer at offset 40 of a structure in a2, writes two identical word values to offsets 674 and 730 of a structure in a5, and then jumps to a routine address stored in a structure at offset 192 or 198 of a5.
- `setup_interrupt_handlers`: Saves registers, writes two word values to specific memory locations, pushes two routine addresses onto the stack, and calls a routine before jumping to a location in a table.
- `frag_movem_lea_move_andi_addq_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies the memory at a0 to d0, then masks d0 with 1, then copies d0 to a fixed memory address, then adds 1 to d0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_eori_rts`: Short code fragment that exclusive-ors an address into a fixed memory address, then exclusive-ors 6400 into a fixed memory address, then returns.
- `call_external_function`: Multiplies a value in d0 by 512, loads a byte from a memory location into d2, and calls a function through a pointer retrieved from a table.
- `set_interrupt_handler`: Stores a routine address as the interrupt handler, programs a CIA interrupt control value and a control register, then sets interrupt enable bits and returns.
- `handle_cia_interrupt`: Checks if a specific interrupt request is active; if so, it clears the interrupt flag, clears a status register, sets bit 6 of a control register, performs bitwise operations on a value from a status register, and compares the result to a global variable.

### logged disk load from Disk.1

- `calculate_and_store_divided_value`: Divides a word from a global variable by 11, stores the result in a word at a memory location relative to the program counter, and then either stores 0 at another relative location or branches to another routine based on the lowest bit of the swapped result.
- `toggle_hardware_bits`: Sets a word in a structure in a6, calculates a value by dividing d2 by two, and performs several bit-clearing operations on the CIAB_PRB register before calling two other routines and conditionally clearing bit 2 of a structure in a6.
- `copy_data_block_with_hardware_toggle`: Sets bit 2 of a structure in a6, calls two routines, writes several word values to a structure in a0, and if a bit in a structure at offset 30 is set, copies a block of bytes from one memory location to another using a loop and then toggles bit 2 of a structure at offset 0 of a6.
- `frag_move_movea_bset_lea_addq_bsr_bra`: Short code fragment that copies 0 to the memory at a6, then copies an address to a6, then sets bit 2 of the memory at a6, then loads the address of a location in the code into a6, then adds 1 to the memory at a6, then calls another routine, then loads the address of a location in the code into a6, then copies 0 to the memory at a6, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `search_and_interleave_patterns`: Loops through a table looking for a specific word pattern, calls a routine to process data, and repeats this process for eleven iterations while checking a byte in a buffer.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `interleave_bit_patterns`: Iterates through a loop to combine bitwise patterns from two words in a table by masking them with 21845 and performing bit shifts, storing the results in a destination table.
- `frag_movem_move_nop_andi_beq_rts`: Short code fragment that saves registers on the stack, then copies 32 to the memory at an offset from a0, then pauses for one no-operation step (2 times in a row), then copies the memory at an offset from a0 to d0, then masks d0 with 32, then branches if the last result was zero, then copies 32 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `frag_btst_beq_nop_bra`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was zero, then pauses for one no-operation step (2 times in a row), then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_bset_btst_beq_bclr_bsr_bra`: Short code fragment that copies an address to a6, then sets bit 1 of the memory at a6, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 0 of the memory at a6, then clears bit 0 of the memory at a6, then sets bit 0 of the memory at a6, then calls another routine, then jumps to another point in the code.
- `frag_bclr_lea_move_rts`: Short code fragment that clears bit 1 of the memory at a6, then loads the address of a location in the code into a6, then copies 0 to the memory at a6, then returns.
- `toggle_cia_bits_with_delay`: Calculates a difference between a word from a local offset and a global variable to determine a loop count, then repeatedly toggles bits in a CIA B register while calling another routine and checking a bit in a CIA A register.
- `toggle_cia_bits`: Sets a bit in a CIA register, enters a loop that checks a bit in a hardware register and toggles bits in a CIAB register, and calls another routine while decrementing d0.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.

### logged disk load from Disk.1

- `initialize_display_and_validate_sequence`: Sets up display hardware registers including bitplane control, display enable, copper timing, and coincidence, then validates a four-byte sequence in a table before branching to another routine.
- `frag_movea_move_bra`: Short code fragment that copies an address to a0, then copies 3264 to the memory at an offset from a0, then jumps to another point in the code.
- `configure_display_and_sync_hardware`: Sets up the bitplane, display enable, and copper timing registers including start and stop positions for the display window and the coincidence period.
- `process_pattern_buffer_and_update`: Calculates pattern indices and offsets based on a division by eleven, then updates a hardware register and a structure in a0.
- `interleave_bit_patterns_alt_2`: Performs a loop that iterates up to 11 times, searching a table for specific word patterns, calling another routine, and updating a destination buffer based on a byte comparison.
- `interleave_bit_patterns_alt`: Performs a loop that takes two words from a table, masks them with 21845, shifts one, and ORs them together to store the result in a destination table.
- `wait_for_register_bit`: Writes 32 to an offset of a0, then enters a loop that waits until bit 5 of the word at offset 30 of a0 is set before writing 32 to the same offset again.
- `frag_btst_beq_nop_bra_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was zero, then pauses for one no-operation step (2 times in a row), then jumps to another point in the code, then returns.
- `toggle_cia_bits_2`: Sets bit 1 of a CIA register, enters a loop that waits for bit 4 of the CIAA_PRA register to be set, and performs bit manipulations on a CIA register before calling another routine and clearing bit 1 of a CIA register.
- `frag_movea_move_sub_beq_bmi_bclr_subq_b`: Short code fragment that copies an address to a6, then copies a fixed memory address to d1, then subtracts d1 from d0, then branches if the last result was zero, then branches if the last result was negative, then clears bit 1 of the memory at a6, then subtracts 1 from d0, then sets bit 0 of the memory at a6, then clears bit 0 of the memory at a6, then sets bit 0 of the memory at a6.
- `increment_and_loop`: Increments a 16-bit global variable, calls another routine, and enters a loop that performs bit manipulations on a value in a6 and checks bit 4 of a hardware register until a counter reaches zero.
- `initialize_function_pointer_table`: Loads the address of the routine into seven consecutive locations within a table starting at a specific offset in memory and then returns.
- `copy_long_values`: Copies fourteen long words from various locations in memory to a destination starting at a specific address.
- `initialize_data_tables`: Populates three different tables with long words derived from a source pointer, sets two specific memory locations to 46 and 255, and fills a seventh table with specific values.
- `populate_partial_tables`: Fills a table with long words derived from a source pointer and sets two memory locations to 46.
- `decrement_structure_counters`: Decrements four 16-bit counters at specific offsets within a structure in a0 using a loop, then writes the values 1, 2, 4, and 8 to offset 150 of that structure.
- `calculate_half_differences`: Calculates the unsigned half-difference between a constant and a value from a table, then stores the result in a corresponding table of words.
- `frag_move_bsr_bra`: Short code fragment that copies 1 to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine (3 times in a row), then jumps to another point in the code.
- `verify_and_clear_bit`: Clears a bit in a byte via a pointer, then performs two loops to check if a sequence of bytes at two different locations contains the value negative 81.
- `frag_movea_move_bra_2`: Short code fragment that copies 50522 to a1, then copies 3840 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_movea_move_rts`: Short code fragment that copies 50522 to a1, then copies 15 to the memory at an offset from a1, then returns.
- `initialize_structure_list`: Iterates three times to check a bit in a byte at an offset from a pointer, then writes several 16-bit values to a structure at that pointer and increments the pointer by a fixed amount each iteration.
- `populate_structure_tables`: If a global variable is zero, it calculates a value from another global variable, stores it in two locations, and populates two loops in a table using incrementing values.
- `copy_indexed_bytes`: Performs nested loops to copy pairs of bytes from a source table to a destination, using a value from a separate table to calculate the source offset.
- `populate_data_table`: Clears a block of memory with zeros, then iterates through a source table to calculate an index and write a byte and its incremented value to a destination table.
- `update_structure_list`: Stores a pointer in a global variable, then checks a bit in a byte at an offset from a pointer to decide whether to write several values to a structure and iterate through a list.
- `initialize_structure_parameters`: Stores several values into global variables, then iterates three times to write a calculated 16-bit value and other parameters into a structure at a pointer.
- `update_coordinate_buffers`: Updates several sets of coordinate or offset values by performing modular arithmetic and bounds checking against constants like 150, 160, and 160.
- `calculate_table_indices`: Calculates a long value using several 16-bit values and stores it in a global variable, then calculates a byte value based on a remainder and stores it in another global variable.
- `write_fixed_sequence`: Sets a global word to zero and writes a specific sequence of eight 16-bit words to a destination buffer pointed to by a1.
- `write_variable_sequence`: Sets a global word to zero, calculates a value from a global word, and writes a sequence of 16-bit words to a buffer, potentially writing an additional four words if the calculated value is non-zero.
- `update_table_entries`: Loads a long value from a global variable, then enters a loop that runs three times to store the low and high words of the value into a table at 8-byte intervals, finally storing a different word from another global variable into a separate table.
- `process_array_data`: Calculates values by dividing two globals, updates a global variable, and then enters a loop that populates a table with values derived from division and multiplication, calling another routine multiple times.
- `populate_array_with_division`: Calls another routine to populate an array, then if a global variable is non-zero, calculates a value using division by ten, stores it in a global variable, and calls another routine twice with different parameters.
- `populate_array_conditionally`: Calls another routine to populate an array, then checks a global variable; depending on whether it is zero or non-zero, it calls another routine with different parameters and finally clears the global variable.
- `populate_array_with_multiple_steps`: Calls another routine to populate an array, then if a global variable is non-zero, performs division and swap operations to update a global variable and calls another routine twice with different parameters.
- `populate_array_with_offset`: Calls another routine to populate an array, then if a global variable is non-zero, calculates a value using division, stores it in a global variable, and calls another routine twice with different parameters.
- `decrement_and_call_routine`: Checks two global variables and, if both are zero, decrements a third global variable and calls another routine, potentially setting one of two global variables based on a comparison.
- `update_structure_list_and_loop`: Updates a global variable and a structure list, then loops through a range of structures, performing bit tests and calling other routines to update specific fields based on byte values.
- `decrement_and_update_pointer`: Decrements two global word values, and if they remain positive, calculates an offset to update a table with a value derived from bit manipulation of the globals, then updates a global pointer with the resulting address.
- `populate_multiple_arrays`: Calls another routine to populate an array, then uses a global variable to select between different source tables to populate three separate arrays via another routine.
- `manage_array_state`: Manages a state variable by resetting it or filling a range of memory with the value 65535, and if a certain condition is met, calls another routine and copies seven values from one table to another.
- `validate_and_update_pattern`: Checks three global words, calculates offsets into a table using d0 and d1, and if a specific byte is found, enters a loop to search for a pattern and potentially calls another routine to update a global variable.
- `write_pattern_to_table`: Stores masked versions of two registers into a table, then either writes three specific bytes to a calculated offset in a table and calls another routine three times, or writes three different bytes and calls another routine three times, before looping through a table to compare values and calling another routine.
- `copy_byte_data`: Calculates two offsets based on the values in d0 and d1, then copies two bytes from a source table into a destination table at those calculated positions.
- `search_table_for_pattern`: Calculates indices from two global words, checks a byte at a calculated offset in a table, and if it matches a specific value, enters a loop to search for a matching byte pattern within a table.
- `increment_table_values`: Iterates through two tables and increments values in the first table based on differences in their high, middle, or low nibbles compared to the second table, then performs a loop based on a value in a structure.
- `increment_table_values_with_offset`: Iterates through a table and increments values based on nibble differences, using an 8-byte step for the second table and a 4-byte step for the first, then performs a loop based on a value in a structure.
- `initialize_structure_fields`: Stores several values into global variables, calculates a bitmask, and then populates various fields of a structure pointed to by a0 using values from d1, d2, and d3.
- `decrement_table_nibbles`: Iterates through a table and decrements the nibbles of each word if they are non-zero, then performs a loop based on a value in a structure.
- `decrement_two_tables`: Decrements nibbles in a first table through a loop, then performs a second loop to decrement nibbles in a second table using different step sizes, and finally waits for a bit in a structure to be set.
- `decrement_table_nibbles_variant`: Decrements nibbles in a table through a loop using specific step sizes, then performs a secondary loop to decrement nibbles in another table, and finally waits for a bit in a structure to be set.
- `loop_and_populate_structure`: Stores two words in a global variable, then loops through a count provided in a pointer, calculating an offset and calling another routine to update a structure field.
- `loop_with_division_and_update`: Stores values in global variables, calculates a loop count using division, and then loops to update a structure field by calculating an offset and calling another routine.
- `process_data_table`: Checks a global variable against 6, then iterates through a table of words, performing arithmetic and bitwise operations to write two words to a destination table based on comparisons of values at specific offsets.
- `copy_and_decrement_table`: If a global variable is less than 6 and another global is 0, it copies words from a source table to a destination table using a multiplier, then decrements a global variable and handles wrapping.
- `update_status_flags`: Checks three global variables for non-zero values and compares a word from a structure in a0 against bitmasks, then writes 1 to a specific global and sets a value in another global based on the result.
- `initialize_structure_loop`: Stores several registers into a structure pointed to by a0, then enters a loop that updates multiple fields in the structure, including bitwise combinations of d2 and d3, for a set number of iterations.
- `execute_sequential_calls`: Calls another routine seven times with varying values in d0, d1, and d2 derived from global words and constant increments.
- `copy_from_source_table`: Decrements a global variable and, depending on its value and a bitwise check, copies 16 words from one of three source tables to a destination table starting at offset 2.
- `clear_flag_in_structure`: If a global variable is 1, it checks a word at offset 24 of a structure in a3 and sets it to 0, then decrements another global variable.
- `process_and_write_table`: Iterates through a table, performing arithmetic on values at offsets 0, 2, and 4, then calculates a bitmask and writes two words to a destination table for each valid entry.
- `copy_table_and_set_values`: Copies words from a source table to a destination table, and if the first word copied is not zero, it updates two specific memory locations with values derived from a long register.
- `update_linked_list_elements`: Iterates through a table of 29 entries, performing arithmetic on values at various offsets and updating pointers or values based on comparisons and sign checks.
- `frag_tst_beq_move_bsr_bra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 0 to a fixed memory address, then calls another routine, then jumps to another point in the code, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `copy_and_update_tables`: Performs multiple block memory copies between various data tables using loops, then updates two 16-bit values at specific offsets in a global structure by reading from a table at an offset determined by a value at a different global location.
- `update_tables_and_copy_data`: Performs arithmetic on a global word to update three other global words, calls another routine twice or three times based on various comparisons and a status check, copies 2475 words from one table to another in a loop, and finally copies two words each from two different tables into two other global locations using an offset derived from the initial global word.
- `copy_pattern_buffer`: Calculates an offset into a table using a global word, calls another routine with a pointer and a constant, and then copies a word from one global location to another and clears a third global word.
- `update_game_state_and_copy_tables`: Checks a status value and a global variable to determine if it should update a structure, then performs several block memory copies from source tables to a destination structure based on the value of a global variable.
- `update_table_indices`: Sequentially calls a routine to modify table data using six different index pairs derived from two global words, incrementing the indices by specific amounts for each call.
- `initialize_game_state_and_tables`: Initializes a table with eight 16-bit values, clears several global word variables, and executes a sequence of state-dependent routines that update structure fields and coordinate buffers based on bitwise checks of a status word in a structure.
- `update_object_state_and_tables`: Copies a sequence of words from a global variable into a table, then enters a loop that iterates fifty times to update structure fields and call another routine.
- `update_game_parameters_logic`: Checks a global variable and, if zero, performs a sequence of table initializations, coordinate updates, and array populating via several subroutines.
- `update_game_parameters`: Calculates a value using division and bitwise masking, then calls several routines to update structures and tables.
- `update_input_and_dispatch_subroutines`: Calculates an offset into a table using a value multiplied by 96, sets a global variable to 1, calls another routine, sets that global variable to 0, and returns.
- `set_structure_fields`: If a bit is not set in a structure in a0, it writes several constants and bitwise combinations of d0 and d1 into specific offsets of that structure.
- `update_object_spatial_parameters`: Checks a global variable and, if zero, initializes several fields in a structure and calls another routine.
- `update_structure_data`: Calculates a base address from a global variable, populates a structure with various 16-bit values, modifies two fields based on a sum, and checks a byte in a table to potentially set a value at offset 44 of the structure.
- `process_complex_structure_list`: Iterates through a list of structures, performing complex arithmetic to calculate offsets, updating several global variables, and calling other routines to handle data based on bitwise results and structure contents.
- `update_entity_state_table_logic`: Iterates through a table of structures using an index, performing complex state updates including coordinate increments, timer decrements, and conditional data swaps between structure members based on specific field values.
- `process_entity_state_table`: Iterates through a table of structures, performing coordinate calculations and bitwise manipulations on entity data.
- `update_entity_state_table`: Increments a global index and iterates through a table of structures, modifying various 16-bit values at specific offsets based on the current index and state values.
- `process_entity_list`: Iterates through a list of structures, updates specific fields in each based on values from global variables, and writes several 16-bit constants to the structure at offsets 0, 2, 4, 6, 8, 10, 12, 14, 16, 20, and 24 before incrementing a global counter.
- `update_entity_attributes`: Calculates an offset into an array of structures based on a global index, then modifies several fields within the selected structure.
- `process_structure_list_item`: Compares a 16-bit value in a global variable to 5, and if it is less than 0, calculates an offset into a table using that value multiplied by 8, checks a byte at offset 6 of the resulting structure, and if non-zero, loads four 16-bit words from the structure into registers d0 through d3, calls another routine, and increments the global variable.
- `update_table_entries_2`: Calculates a table offset based on a global variable, updates several 16-bit and 32-bit values in that table using registers a1, a2, and a3, and restores two global variables from temporary storage.
- `process_state_machine_flags`: Checks several global word variables for specific non-zero values to determine which branch of logic to execute, potentially decrementing a global counter if a specific condition is met before calling another routine.
- `evaluate_state_machine_conditions`: Checks a series of global variables for non-zero values to determine which branch of logic to execute.
- `reset_and_cycle_state_index`: Clears three global variables and, if a fourth global variable is at least 7, resets it to 0, calculates an offset into a table by multiplying the variable by 560, and calls another routine with parameters derived from that offset.
- `reset_and_cycle_index`: Clears three global variables and, if a fourth global variable is not less than 7, calculates an offset into a table using a multiplication by 560, calls a subroutine with specific parameters, and then increments or resets the fourth global variable using a modulo 7 logic.
- `cycle_state_table_index`: Checks two global variables and, if both are zero, resets a third global variable to zero, calculates an offset into a table by multiplying a global value by 560, and calls another routine.
- `process_state_transition`: Checks two global variables and, if both are zero, resets a third global variable to zero, calculates an offset by multiplying a global variable by 560, calls another routine with a pointer and specific values, and then increments or resets a global variable based on its value.
- `update_complex_state`: Modifies several global variables and calls another routine multiple times using different table offsets and parameters derived from multiplying a global variable by 560, while performing conditional increments and resets on various state counters.
- `update_state_machine`: Updates various global variables and structure fields by performing conditional checks, multiplying a global index by 560 to index into several tables, and calling another routine with specific parameters to update data at those table locations.
- `update_table_and_call_subroutine`: Stores a pointer and two 16-bit values into a table, saves two global variables, increments one of those global variables, and calls another routine twice with different pointer and offset parameters before restoring the original global variables.
- `decrement_and_reset_counter`: Decrements a global variable and, if it becomes negative, resets it to 5 and updates either a global variable and a memory location at offset 44826 or a global variable and a memory location at offset 44824 based on another global variable.
- `initialize_structure_data`: If a global variable is 1 or 3, it performs a loop to write specific 16-bit values to a table; otherwise, if the variable is 0, it iterates through a table to update various pointers and 16-bit values in structures pointed to by the table.
- `manage_game_state_counters`: Updates several global state counters and flags based on joystick button inputs and internal timers.
- `manage_state_counters`: Checks several global variables and, depending on their values, increments or decrements two different global counters and updates a third global variable to specific values.
- `set_state_by_sum`: Checks if the sum of two global variables is non-zero; if so, it sets a global variable to 1 and then updates another global variable to either 5 or 11 based on its current value.
- `update_state_counter`: Compares a global variable to 1 and branches; otherwise it sets a global variable to 6, checks two other global variables, and either sets a global variable to a value from a table or calls another routine after setting a global variable to 2.
- `update_counters_with_bounds`: Checks several global variables and, if certain conditions are met, updates two global counters and a third global variable, potentially resetting them to 0 or 2.
- `update_entity_physics_and_state`: Calculates movement increments by adding signed 16-bit values to global variables, updates position-related counters using a table lookup, and performs conditional logic to update entity status and input thresholds.
- `frag_movea_move_btst_beq_bra`: Short code fragment that copies 50390 to a3, then copies 3840 to the memory at an offset from a3, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `process_entity_movement`: Updates a global variable based on a signed 16-bit value in d0, and if a byte in a provided buffer matches specific values, it performs complex table lookups to update a global variable and other state values.
- `update_table_and_counters`: Updates a global variable by adding or subtracting a 16-bit value from a register, then performs a table lookup using a byte from a pointer in a1 to index into a structure.
- `frag_move_subq_addq_lea_rts`: Short code fragment that copies 15 to a fixed memory address, then subtracts 1 from a fixed memory address, then adds 1 to a fixed memory address, then loads the address of the memory at an offset from a1 into a1, then returns.
- `populate_object_array`: Iterates through a loop to populate an array of structures with values from registers and memory, including setting 16-bit and 32-bit fields, and updates several pointers and counters.
- `reset_entity_state`: Checks a byte in a buffer against a table; if a match is found, it clears two global variables, otherwise it resets a global variable to 0 and increments another.
- `process_input_data`: Checks a byte at a pointer against several constants, performs table lookups based on global values, and updates several global variables and counters.
- `process_input_data_offset`: Compares a byte at a pointer to constants, performs table lookups using global values, and updates global counters and pointers.
- `process_input_threshold_and_fire_button`: Calculates a difference between two 16-bit values from global memory and compares it against a threshold; if the value is below a specific limit, it clears bit 7 of the CIAA Port A Data Register via a loop and then calls other routines to update data based on pointer-based table lookups.
- `wait_for_joystick_release`: If a specific condition is met based on a table lookup, it writes a value to a memory location and waits for bit 6 of the CIAA PRA register to clear.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_bne_movea_move_btst_beq_bra`: Short code fragment that compares the memory at a1 with 7, then branches if the last result was not zero, then copies 50390 to a3, then copies 3840 to the memory at an offset from a3, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `handle_entity_data`: Performs calculations using four global variables and a table, calls several other routines based on the results of comparisons, and uses a negation on a value from a table before calling more routines.
- `process_table_command_logic`: Calculates an offset into a table using two global words and performs conditional logic based on the byte value found at that offset.
- `execute_conditional_table_logic`: Executes several subroutines and performs conditional logic based on byte comparisons, including calculating offsets via multiplication and updating various global memory locations.
- `manage_table_data`: Performs complex table manipulations including copying data, performing arithmetic on word values, and updating multiple global variables based on conditional checks of bytes within a table.
- `update_object_properties`: Loops a set number of times to write various calculated values, including pointers and bitwise-modified constants, into a structure pointed to by a0.
- `initialize_object_list`: Stores several pointers and values into global variables and then loops to populate a structure with specific data and incrementing pointers.
- `update_object_list_with_scaling`: Calculates a bitwise-modified value, writes it to a global, and then loops to update a structure with calculated offsets and incrementing pointers.
- `update_object_list_with_shift`: Writes several values to a structure, including a bit-shifted value, and then loops to update the structure with incrementing pointers and global values.
- `populate_object_structure`: Loops to write multiple values, including a constant and calculated offsets, into a structure pointed to by a0.
- `populate_object_list_fixed`: Loops a fixed number of times to write specific constants and incrementing pointers into a structure pointed to by a0.
- `increment_global_offset`: If two global variables are non-zero, it calculates a value based on one of them and adds it to an offset in a structure.
- `process_entity_collision_data`: Iterates through a table of structures, checking specific flags and performing arithmetic on coordinate and dimension values to calculate offsets and quantities.
- `calculate_structure_offsets`: Calculates a value based on the difference of three global words, stores it in a global word, and updates a pointer in a global word by adding a calculated offset derived from a division and multiplication sequence, then calls another routine.
- `process_entity_collision_data_2`: Iterates through a table of structures using a loop, performing various arithmetic and bitwise operations on coordinate and dimension values to calculate offsets and update a structure's fields.
- `update_table_entry`: Stores a word from d1 into two global variables, calculates an offset into a table using d0 and d1, and if a bit in the table byte is not set, clears two bytes at a calculated offset and enters a loop that calls another routine while iterating through a list of sixteen words.
- `calculate_offset_and_call_routine`: Calculates an address by adding offsets derived from a global word and a subtraction to a base pointer, then uses a byte from a table and a second calculated offset to determine a final address for calling another routine.
- `initialize_structure_data_2`: Stores three values into a table, then enters a loop that updates a structure with pointers and calculated values based on a global variable and a counter.
- `initialize_structure_data_dual`: Stores three values into a table, then enters a loop that updates a structure with pointers and calculated values, using two separate pointers for the updates.
- `initialize_structure_data_conditional`: Stores three values into a table, then enters a loop that updates a structure, conditionally setting a value at offset 64 if a counter reaches zero.
- `update_structure_mask`: Stores a word and a long value into a table, then updates a structure with a calculated bitmask at offset 44 and a value at offset 68.
- `update_structure_shift`: Stores a long, a word, and a word into a table, then updates a structure with a bitmask at offset 46 calculated by shifting a value.
- `calculate_pointer_offsets`: Checks two values in a table and, if both are non-zero, performs arithmetic to increment two pointers using multiplication and addition.
- `frag_movea_move_sub_bsr_rts`: Short code fragment that copies a fixed memory address to a2, then copies 3 to d1, then copies a fixed memory address to d0, then copies 40 to d2, then subtracts d1 from d2 (2 times in a row), then calls another routine, then returns.
- `loop_structure_updates`: Checks a global word and, if non-zero, enters a loop that calls another routine and increments a global word until it matches the initial value of the global word.
- `update_structure_simple`: Stores a long, a word, and a word into a table, then updates a structure with a bitmask at offset 46 and a value at offset 70.
- `update_structure_mask_alt`: Stores a word, a word, and a word into a table, then updates a structure with a bitmask at offset 44 and a value at offset 68.
- `modify_table_data`: Clears a global word, calculates a table offset using d0 and d1, and if a bit in a table byte is not set, decrements a byte and a word, then clears two bytes in the table and enters a loop that calls another routine while iterating through sixteen words.
- `check_table_range`: Compares bytes at two different offsets within a table and, if either byte is between 27 and 53 inclusive, stores a word in a global variable.
- `populate_object_data`: Calculates an address using values from a global word and a subtraction, then uses a byte from a table to calculate a further offset and calls another routine.
- `update_object_timers_and_load_assets`: Decrements a series of 16-bit values in a table, then iterates through multiple object types to check for expiration or activation flags.
- `update_entity_table`: Checks a global variable against a constant and performs a table lookup to validate an entry; if valid, it updates a list of entities by shifting elements, performing arithmetic on their properties, and calling process_data_table_2.
- `process_data_table_2`: Loops through a table, performing arithmetic and bitwise operations on two words per entry to calculate and store a new word and a bitmask into another table, then clears a trailing long value.
- `copy_and_update_values`: If a global variable equals 6, it copies words from one location to another in a loop until a zero word is encountered, then writes a specific long value to a global structure.
- `check_condition_and_set_flags`: Checks several global variables and a specific byte in a table; if all conditions are met, it updates three global variables and a long value.
- `update_structure_fields`: Writes several values to a structure pointed to by a0, including bit-shifted versions of d4 and d3, and updates a global variable if a specific bit in a structure field is not set.

### logged disk load from Disk.1

- `handle_hardware_interrupt`: Calls a subroutine, writes a value to a custom hardware register offset, and enters a loop that waits for a specific bit in the custom interrupt request register before updating the CIAA peripheral register.
- `initialize_audio_and_tables`: Iterates through a table to find a specific byte, then clears a series of memory locations, sets a bit in the CIAA_PRA register, and clears several audio volume registers.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `process_audio_command`: Saves registers to the stack, increments a byte at a fixed address, and then branches to different subroutines based on a comparison of a byte loaded from a PC-relative address.
- `update_audio_hardware_registers`: Updates the four audio period registers by calling a command processor for each channel and then calculates a new period value from a table and a global variable to update the third audio channel's period register.
- `process_attribute_command_2`: Extracts a command from a structure in a6 to look up and update various attributes, including sound hardware registers, DMA control, and table-based status values.
- `dispatch_attribute_command_nibble`: Extracts a nibble from a byte at offset 2 of a structure in a6 and branches to different subroutines based on its value, or stores a word from offset 16 of the structure into offset 6 of a structure in a5 if the nibble matches specific values.
- `update_attribute_value`: Processes a command by modifying a 16-bit value at offset 16 of a structure in a6 based on a nibble extracted from offset 3, then stores the result in offset 6 of a structure in a5.
- `search_table_and_update_status`: Searches a table for a word that is greater than a value from a structure in a6, then stores the found word at offset 24 of that structure and updates a status byte at offset 22 based on a comparison with a value at offset 16.
- `process_scaled_value`: Updates a 16-bit value at offset 16 of a structure in a6 using a signed byte from offset 23, performs a table lookup based on a value at offset 18, and stores the final result in offset 6 of a structure in a5.
- `calculate_scaled_difference`: Retrieves a value from a table using an index derived from a byte at offset 39 of the structure in a6, scales it by a multiplier at offset 38, and adds the result to a word at offset 16 of the structure in a6 to be stored at offset 6 of the structure in a5.
- `process_attribute_command`: Reads a command byte from a structure in a6 and branches to specific subroutines based on its lower and upper nibbles.
- `extract_nibble_to_offset_18`: Extracts the lower nibble from a byte at offset 3 of the structure in a6 and stores the result into offset 18 of the same structure before returning.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_move_tst_bsr_bra`: Short code fragment that pauses for one no-operation step, then copies 1 to a fixed memory address, then tests a fixed memory address, then calls another routine, then copies 1 to a fixed memory address, then copies 0 to a fixed memory address, then copies 20 to a fixed memory address, then copies 26 to a fixed memory address, then jumps to another point in the code, then copies 0 to a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_nop_rts_bra`: Short code fragment that pauses for one no-operation step, then returns, then jumps to another point in the code.

### Disk.1 chunks 1-2 (bytes 256-768) (code never loaded by a reference run, load address unknown)

- `scan_buffer_for_marker_and_copy`: Scans a source buffer in a1 for the two-word marker 17545, calling another routine with a count of 4 when found.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `interleave_bitmasked_word_pairs`: Loops a count given in d0, masking each source word at the pointer in a4 with 21845 and shifting the masked word at the start of that buffer left by one bit, then OR-ing the two results into a single word stored to the output pointer in a3.
- `poll_bit_until_set_in_register`: Writes the value 32 to offset 156 of the structure pointed to by a0, then spins in a tight nop loop until bit 5 of the word at offset 30 of that same structure is set.
- `frag_btst_beq_bset_bclr_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 0 of the memory at a6, then clears bit 0 of the memory at a6, then sets bit 0 of the memory at a6, then calls another routine, then jumps to another point in the code.
- `frag_bclr_lea_move_rts_2`: Short code fragment that clears bit 1 of the memory at a6, then loads the address of a location in the code into a6, then copies 0 to the memory at a6, then returns.
