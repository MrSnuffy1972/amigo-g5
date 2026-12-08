# Game 6333 (mercenary iii (1991)(novagen)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06333). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901328 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 5 of 5 named (0 author symbols), 5 of 5 described (1 by rule, 2 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 107 of 107 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 457818 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 130 of 130 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 460 |
| data | 311147 |
| padding | 921 |
| unused | 588800 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Mercenary III (1991)(Novagen)[cr CSL].adf:Crystal | 2 | 85 | 3 |
| Mercenary III (1991)(Novagen)[cr CSL].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 1 |
| Mercenary III (1991)(Novagen)[cr CSL].adf:Crystal#unpacked | 1 | 0 | 0 |
| Mercenary III (1991)(Novagen)[cr CSL].adf:Mercenary.03#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- mercenary iii (1991)(novagen)[cr csl]/Mercenary III (1991)(Novagen)[cr CSL].adf:Mercenary.00: Exploder Style Data File (xfd)-packed, unpacked with ancient (14828 -> 32256 bytes)
- mercenary iii (1991)(novagen)[cr csl]/Mercenary III (1991)(Novagen)[cr CSL].adf:Mercenary.03: Exploder Style Data File (xfd)-packed, unpacked with ancient (267852 -> 448432 bytes)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 000E) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- runtime segment an address: 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- mercenary iii (1991)(novagen)[cr csl]/Mercenary III (1991)(Novagen)[cr CSL].adf:Crystal: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 5760 -> 9386 bytes), 5 of 5 windows confirmed in reference RAM, loaded at an address: recovered as u3
- mercenary iii (1991)(novagen)[cr csl]/Mercenary III (1991)(Novagen)[cr CSL].adf:Mercenary.03#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 2 never-loaded region(s), 457818 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Mercenary III (1991)(Novagen)[cr CSL].adf:Crystal

- `decode_packed_stream_backwards`: Decodes a packed bitstream by calling a bit-reader refill helper and a multi-bit read routine, copying literal bytes and back-reference runs backwards from the end of a destination buffer toward its start.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Mercenary III (1991)(Novagen)[cr CSL].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_blitter_and_input_state`: Reads the CIA PRB port for button state and polls POTGOR for joystick input, then configures the blitter by writing BLTCON0, BLTAMOD, BLTAPTH, BLTDMOD, BLTDPTH, and BLTSIZE registers.
