# Game 3337 (debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03337). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902030 top-level bytes in 110 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 63 of 63 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 74 of 74 named (0 author symbols), 74 of 74 described (16 by rule, 0 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 778 of 778 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 531347 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1830 of 1830 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 202399 |
| code | 6928 |
| data | 654709 |
| padding | 26730 |
| unused | 11264 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:AVAIL | 11 | 376 | 12 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:intro | 5 | 232 | 6 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:FASTMEMFIRST | 7 | 207 | 6 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:debut | 1 | 637 | 31 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:bootblock | 1 | 181 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 129 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 62 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| MAMMA.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| BATALYX.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| DYLAN.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| IRIDIS.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| FLORENCE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| TRIP.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| ZEBERDEE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| DAISY.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| ANDES.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| DOOGLE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| OPEL.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| BRIAN.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| MADCAP.PHD (raw code file, load address unknown) | 1 | 0 | 0 |
| MAMMA.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| BATALYX.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| DYLAN.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| FLORENCE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| IRIDIS.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| TRIP.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| ZEBERDEE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| DAISY.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| ANDES.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| DOOGLE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| MAMMA.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| BATALYX.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| DYLAN.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| FLORENCE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| IRIDIS.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| TRIP.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| ZEBERDEE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| DAISY.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| ANDES.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| DOOGLE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SEGMENT.GRF (raw code file, load address unknown) | 1 | 0 | 0 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:earth.pln (raw code file, load address unknown) | 1 | 0 | 0 |
| MAMMA.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| BATALYX.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| DYLAN.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| FLORENCE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| IRIDIS.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| TRIP.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| ZEBERDEE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| DAISY.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| ANDES.DEF (raw code file, load address unknown) | 1 | 0 | 0 |
| DOOGLE.THC (raw code file, load address unknown) | 1 | 0 | 0 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:LIFE.GONE (raw code file, load address unknown) | 1 | 0 | 0 |
| RICKS.PHD (raw code file, load address unknown) | 1 | 0 | 0 |
| NICKS.PHD (raw code file, load address unknown) | 1 | 0 | 0 |
| GEESIN.PHD (raw code file, load address unknown) | 1 | 0 | 0 |
| ROGERS.PHD (raw code file, load address unknown) | 1 | 0 | 0 |
| DAVIDS.PHD (raw code file, load address unknown) | 1 | 0 | 0 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:INFO.GRF (raw code file, load address unknown) | 1 | 0 | 0 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:EINSTEIN (raw code file, load address unknown) | 1 | 0 | 0 |
| Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:HYRO.GRF (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- extended reference run ignored: it does not re-execute 797 of the 805 PCs the canonical run logged (131250 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 131214 of its 131250 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 4 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 131112 PCs the canonical run never executed (not a prefix of it)
- prefix run f75 ignored: it logged 131104 PCs the canonical run never executed (not a prefix of it)
- 187 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 4 first-run image unit(s) in 1 version group(s); 134 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:intro: Imploder (xfd) stream found by ancient scan (8144 -> 64328 bytes) but only 0 of 7 sampled windows are in reference RAM: not used
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/MAMMA.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/BATALYX.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/DYLAN.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/IRIDIS.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/FLORENCE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/TRIP.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/ZEBERDEE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/DAISY.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/ANDES.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:MORE/DOOGLE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SYD.B/OPEL.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SYD.B/BRIAN.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SYD.B/MADCAP.PHD: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/MAMMA.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/BATALYX.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/DYLAN.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/FLORENCE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/IRIDIS.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/TRIP.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/ZEBERDEE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/DAISY.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/ANDES.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PIPER/DOOGLE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/MAMMA.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/BATALYX.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/DYLAN.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/FLORENCE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/IRIDIS.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/TRIP.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/ZEBERDEE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/DAISY.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/ANDES.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:UMMAGUMA/DOOGLE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SEGMENT.GRF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:earth.pln: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/MAMMA.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/BATALYX.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/DYLAN.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/FLORENCE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/IRIDIS.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/TRIP.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/ZEBERDEE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/DAISY.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/ANDES.DEF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:SAUCER/DOOGLE.THC: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:LIFE.GONE: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PINKY/RICKS.PHD: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PINKY/NICKS.PHD: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PINKY/GEESIN.PHD: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PINKY/ROGERS.PHD: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:PINKY/DAVIDS.PHD: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:INFO.GRF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:EINSTEIN: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:HYRO.GRF: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- debut planet simulation (1991)(pandora)(disk 1 of 2)[cr scx]/Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:HERB.THC: raw file found loaded verbatim in first-run image an address at an address; classified through the recovered segment
- 54 never-loaded region(s), 531347 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:intro

## Copy protection found

- `run_game_load_save_cycle` (debut): Allocates game buffers, loads graphics and data, displays disk prompts, handles keyboard-selected save flows, programs display hardware, writes files, frees resources, and loops or exits by state. Kind: disk insert check. Pass path: The routine checks for the original disk insertion and proceeds with loading/save cycle only after a valid disk is detected. The 'PLEASE INSERT THE ORIGINAL DISK A' message indicates this is a disk verification check..
- `read_selected_joystick_bits` (debut): Selects one of two CIAB_PRB values from d0, performs timing multiplications in d2, reads CIAA_PRA, restores CIAB_PRB to 240, masks bits two and three, and returns. Kind: joystick bit check. Pass path: when joystick bits match expected values (d0 & 4 == 0 for first call, d0 & 4 != 0 for second call).
- `read_disk_words_after_dma_fill` (debut): Configures CIAB disk lines, fills 64 bytes with 18, starts disk DMA using d6 as sync, waits through a call, then scans equal words. Kind: disk track sync check. Pass path: the loop `for (; unaff_D6w == *unaff_A6; unaff_A6 = unaff_A6 + 1)` continues until the value in `unaff_D6w` no longer matches the data loaded into the buffer pointed to by `unaff_A6`, indicating a successful sync check and valid disk data r.
- `pulse_disk_control_until_ready` (debut): Manipulates CIAB control bits, performs delays of 8000 and 10000 iterations, tests CIAA bit 4, consumes a stored count, then sets bit 2. Kind: disk hardware check via CIAB_PRB. Pass path: The routine waits until a specific bit in CIAA_PRA (bit 4) becomes set, indicating that the disk is ready or has completed a certain operation. If this condition is met, the routine continues and eventually sets bit 2 of CIAB_PRB before ret.

## Functions


### Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:AVAIL

- `initialize_avail_command`: Allocates command state, opens dos.library, parses quoted and escaped arguments or obtains a startup message, changes directory, invokes the command body, and returns a status.
- `release_command_state_and_reply`: Finds the current task state, closes its library when present, forbids scheduling and replies to its message when present, frees 412 bytes, and returns the saved argument.
- `sum_memory_regions_by_attributes`: Traverses the executive memory-header list, tests each attributes word against the supplied mask, accumulates each matching upper-minus-lower address range in d2, and returns the total in d0.
- `report_available_memory`: Handles help and chip, fast, or total options, queries available and maximum memory values, formats selected figures or a full usage table, prints them, then releases command state.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `forward_format_arguments`: Preserves d2 and d3, loads two stack arguments, passes them with a pointer to following arguments to an indirect formatting target, repairs the stack, restores registers, and returns.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `format_then_write_buffer`: Uses RawDoFmt with a byte-output callback into a 140-byte stack buffer, measures the generated string, writes nonempty output through the supplied destination, restores registers, and returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:intro

- `run_intro_relocator_and_free_blocks`: Saves all registers, repeatedly obtains relocation pointers through a4, calls loaded code, frees three preceding allocation blocks, clears a slot, updates the saved a1 result, and returns.
- `resolve_relocation_pointer`: Copies d6 to d7, loads a PC-relative longword pointer, doubles that pointer d6 plus one times, adds four, returns the resulting address in a1.
- `apply_intro_relocations`: Obtains source, destination, and table pointers through a4, reads encoded relocation values, adds the destination base to selected longwords, handles copy commands, and stops after the second pass.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `decompress_backward_bitstream`: Copies initial longwords backward, then decodes flag bits, literal runs, lengths, and backward references from a0 into descending output at a3 until the configured output size is completed.
- `save_decompressor_state_and_restart`: Adds six then sets bits in d0, pushes d0, d1, and d2 backward through a4, restores saved decompressor registers, and branches back to its restart entry.

### Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:FASTMEMFIRST

- `initialize_fastmemfirst_command`: Allocates command state, opens dos.library, parses arguments or startup messaging, invokes the command body, then closes the library, replies when needed, frees 412 bytes, and returns.
- `reorder_fast_memory_headers`: Scans executive memory headers for a type-five region in the specified high range and a low type-three successor, then removes and reinserts the high region before restoring registers.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_234`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_252`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.

### Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:debut

- `jump_to_game_startup`: Immediately transfers execution to the game startup entry with a single absolute jump and performs no local register, memory, or stack work.
- `open_file_or_enter_failure`: Loads the DOS base, sets d2 to 1005 and d1 from a0, calls Open, tests d0, branches to failure when zero, otherwise returns.
- `flash_color_forever`: Writes 4095 and then zero to COLOR00 before jumping back to repeat those two color writes indefinitely.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `delete_then_recreate_file`: Saves a0, deletes its pathname, restores that pathname into d1, opens it with mode 1006, and on negative failure repeatedly increments COLOR00.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `write_buffer_to_dos_handle`: Moves a0 to d2, d1 to d3, and d0 to d1, clears d0, loads the DOS base, calls Write, and returns.
- `render_text_into_four_bitplanes`: Saves registers and text origin pointers, dispatches printable characters to the glyph copier, clears ten columns across four planes for spaces, and advances to the next row on carriage return.
- `advance_text_cursor_or_return`: Advances a1 for normal continuation, or loads the saved row origin, adds 400 to a0, advances a1, stores the new origin, and resumes scanning; the exit restores registers.
- `copy_glyph_to_four_bitplanes`: Maps a character index to font data and for ten rows copies four bytes into destination planes separated by 8000 bytes, advancing the screen pointer by 40 each row.
- `initialize_game_system_resources`: Forbids scheduling, opens the DOS library, disables selected DMA, invokes setup entries, allocates two 4096-byte work areas, performs detection, frees them, and permits scheduling.
- `run_game_load_save_cycle`: Allocates game buffers, loads graphics and data, displays disk prompts, handles keyboard-selected save flows, programs display hardware, writes files, frees resources, and loops or exits by state.
- `prepare_crossover_data_files`: Checks an input result and available memory, chooses an offset flag, recreates two files, writes configuration and game data blocks, closes handles, permits scheduling, delays, and returns.
- `read_keyboard_serial_code`: Repeatedly reads CIAA_SDR until nonzero, rotates the byte right once, subtracts it from 255, stores the resulting key code, and returns.
- `wait_for_joystick_press_release`: Permits scheduling, polls joystick bit two with ten-unit delays until released and then pressed, waits 100 units, forbids scheduling, and returns.
- `delay_40_frames_preserve_d0`: Saves the low word of d0, sets d1 to 40, calls the frame-delay entry, then restores d0 without performing a local return.
- `read_selected_joystick_bits`: Selects one of two CIAB_PRB values from d0, performs timing multiplications in d2, reads CIAA_PRA, restores CIAB_PRB to 240, masks bits two and three, and returns.
- `clear_all_palette_registers`: Loads the COLOR00 address, sets d7 to 15, clears 16 consecutive color words through a0, and returns.
- `wait_for_raster_line_16`: Preserves d0 and a0, repeatedly reads VPOSR and masks its vertical position until it equals 4096, restores both registers, and returns.
- `delay_d1_raster_frames`: Calls the raster-line wait entry, decrements d1 with dbra, repeats until the counter expires, and then returns to one of four callers.
- `clear_32000_byte_screen`: Loads the screen buffer pointer, sets d7 to 7999, clears 8000 consecutive longwords through a0, and returns after zeroing 32000 bytes.
- `deinterleave_screen_bitplanes`: Reads 4000 groups of four words from the source 32000 bytes into the screen buffer and writes them into four planes separated by 8000 bytes, then returns.
- `install_four_plane_copper_display`: Builds four bitplane pointers spaced by 8000 bytes, copies a terminated copper list, programs display registers, installs COP1LCH, calls setup code, and enables DMA.
- `disable_exec_and_start_disk_sequence`: Loads ExecBase into a6, disables multitasking, stores 2, calls two routines with d6 set to 41285 and d7 to 5, then branches onward.
- `continue_disk_retry_with_code_38`: Uses d7 for a backward counted branch, stores 38, calls setup code, loads a4 and a5, invokes comparison code, sets d4 to 2, then branches.
- `enable_exec_clear_d0_return`: After two alternative branches, loads ExecBase into a6, calls Enable, clears d0 as the return value, and returns.
- `call_enable`: Wrapper that calls the exec library function Enable and returns its result to the caller.
- `compare_two_word_streams`: Calls the same pointer-producing code for a4 and a5, then compares successive words while incrementing d4 until the first mismatch.
- `read_disk_words_after_dma_fill`: Configures CIAB disk lines, fills 64 bytes with 18, starts disk DMA using d6 as sync, waits through a call, then scans equal words.
- `pulse_disk_control_until_ready`: Manipulates CIAB control bits, performs delays of 8000 and 10000 iterations, tests CIAA bit 4, consumes a stored count, then sets bit 2.
- `delay_d1_times_10001`: Loads d0 with 10000, counts it down for each d1 iteration, and returns after both nested DBRA counters expire.

### Debut Planet Simulation (1991)(Pandora)(Disk 1 of 2)[cr SCX].adf:bootblock

- `bootblock_prepare_memory_and_dma`: Saves registers, issues several library calls, patches boot data, clears a memory range, installs structures, invokes loader code, enables DMA, and checks Exec fields.
- `draw_boot_records_twice`: Walks 32-byte records from a5 until a zero byte, calling drawing code at d3 values 50 and 434 for each record.
- `boot_draw_and_keyboard_dispatch`: First performs two library calls using d3, d4 and a5, then contains keyboard polling and command paths that patch data, call boot drawing, or jump through Exec.
- `restore_boot_state_then_reload`: Restores a0, a6, a saved field, and registers from the stack before returning; the following entry calls loaders with modes 5, 3, and 4.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `load_1024_bytes_or_cold_reboot`: Sets an I/O request buffer from a0 with length 1024 and calls its device function; following code tests ROM data and can jump to Exec reboot.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `install_trap_zero_vector`: Saves d0 through d7 and a0 through a6, stores a callback pointer, clears low memory, installs the trap vector, executes trap zero, restores registers, and returns.
- `run_first_image_display_session`: Saves processor and custom state, disables DMA and interrupts, installs a copper list, waits for interrupt requests and input, then restores display registers and saved enables.
- `write_five_split_image_pointers`: Splits five fixed image addresses into high and low words and stores them into ten pointer fields before returning.
- `apply_word_transform_16_times`: Loads d0 with 15, reads a word from a0 into d2, calls the transform, and repeats through DBRA before returning.
- `animate_word_grid_16_passes`: Stores the input count, delays with d1 set to 40959, transforms words from a0 every four bytes, resets a0 each pass, and repeats sixteen times.
- `decrement_three_nonzero_nibbles`: If d2 is nonzero, extracts its lowest three nibbles, decrements each nonzero nibble, recombines them in d6, writes the word through a0, and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `prepare_shift_image_registers`: Stores a fixed continuation pointer, loads a4 from a PC-relative longword, forms PC-relative a3 and a6 pointers, then branches to the next stage.
- `shift_image_bytes_right_eight_passes`: Runs eight passes over a byte range, shifting every byte right once with d1, then returns before separate unreachable frame-processing instructions.
- `select_glyph_and_copy_columns`: Subtracts 32 from d0, scales a nonzero result by eight, selects glyph data through a1, calls column copying, stores returned a0, and returns.
- `copy_eight_glyph_column_bytes`: Copies eight bytes from consecutive a1 positions to a2 positions spaced 48 bytes apart, then advances a0 by one and returns.
- `test_flag_then_skip_padding_data`: Reads the word at offset 30 from a5 into d1 and tests bit 3; the remaining zero-effect OR instructions represent padding data before return.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `restore_saved_context_return_minus_one`: Sets d0 to minus one, discards four stack bytes, stores an address, restores d2 through d7 and a2 through a6 from memory, and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
