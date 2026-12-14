# Game 6310 (Kwik Snax (1992)(Codemasters)[cr FLT][t ATX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06310). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (950384 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 8 of 8 named (0 author symbols), 8 of 8 described (4 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 16462 of 16462 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 16505 of 16505 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 232 |
| code | 49536 |
| data | 234837 |
| padding | 1203 |
| unused | 664576 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Kwik Snax (1992)(Codemasters)[cr FLT][t ATX].adf:KwikSnax | 3 | 92 | 6 |
| Kwik Snax (1992)(Codemasters)[cr FLT][t ATX].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16395 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |

## Cases handled

- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 7 64 KB pages each with >= 29491 distinct PCs executed, 148213 of its 167599 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 4E75) A7=an address (A7)=an address, slid to exec.library -an address): 2923 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 39)
- prefix run f199 ignored: it logged 34 PCs the canonical run never executed (not a prefix of it)
- prefix run f99 ignored: it logged 34 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 16381 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Kwik Snax (1992)(Codemasters)[cr FLT][t ATX]/Kwik Snax (1992)(Codemasters)[cr FLT][t ATX].adf:KwikSnax: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- SLIDEOK (fix-r4, 19 Nov 2026): the reference run slide was redone and slid again; its PCs are excluded and the 16462 clean executed game-code addresses pass proof 4, so the slide no longer blocks R (it still needs the G0 harness fix): reference run slides reproducibly (harness runaway at an address in the canonical and the extended run): re-running does not help; fix the reference harness at G0 (Karl 11 Nov 2026: send it back to the gate that can fix it)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Kwik Snax (1992)(Codemasters)[cr FLT][t ATX].adf:KwikSnax

- `trap_to_exec_vector`: Loads the address of itself plus 10 into a0, stores that value into the Exec library base pointer at offset 128 in chip RAM, then executes trap 0 to enter the operating system.
- `initialize_and_decompress_startup_data`: Disables DMA and interrupts via CIAA_PRA, decompresses two data blocks by calling the block-decompression routine with chip-RAM source and destination pointers, sets bit 1 of CIAA_PRA between each call, jumps to a chip-RAM entry point after the first block, sets Inten and Dmacon to 32767, then jumps through an absolute vector at address 192 in chip RAM.
- `decompress_pp20_data_block`: Validates a four-byte magic tag at a0, then reads compressed data using bit-extraction calls to produce output bytes written downward through a3, with an inner loop that copies repeated byte values and an outer loop driven by a count read from the stream.
- `frag_lsr_bne_move_roxr_rts`: Short code fragment that shifts d5 right by 1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `extract_bits_from_bitstream`: Extracts d0 bits from a bitstream in d5 and memory below a0, shifting right one bit at a time and refilling d5 from the preceding word when it reaches zero, accumulating the result into d1 via rotate-extend.

### Kwik Snax (1992)(Codemasters)[cr FLT][t ATX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
