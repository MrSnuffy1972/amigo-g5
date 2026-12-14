# Game 6079 (blue boy (1992)(micromania)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06079). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901730 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 15 of 15 named (0 author symbols), 15 of 15 described (8 by rule, 5 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 255 of 256 (99.61%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 266 of 266 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 918 |
| data | 1734 |
| padding | 6 |
| unused | 899072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Blue Boy (1992)(Micromania).adf:bootblock | 1 | 130 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 134 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |

## Cases handled

- extended reference run ignored: it does not re-execute 130 of the 818 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op A3A1) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- prefix run f150 ignored: it logged 120606 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120606 PCs the canonical run never executed (not a prefix of it)
- 129 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 2 first-run image unit(s) in 1 version group(s); 60 unexecuted gap bytes taken from the RAM snapshot; 1 not decodable

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Blue Boy (1992)(Micromania).adf:bootblock

- `decode_amiga_disk_sector_data`: Called as the boot block entry point, this routine decodes Amiga disk sector data by repeatedly calling a helper that fetches shifted bit words.
- `fetch_shifted_bit_word`: Returns the longword just before the address pointer, shifted right one bit with its top bit set.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movea_jsr_ori`: Short code fragment that copies 34799 to a fixed memory address, then copies 49152 to a fixed memory address, then copies a fixed memory address to a6, then calls another routine, then merges 0 into d0.
- `frag_movea_jsr_ori_move_bsr`: Short code fragment that copies an address to a1, then calls another routine, then merges 0 into d0, then copies d0 to a fixed memory address, then copies 40 to d0, then copies 1 to d1, then copies an address to d2, then calls another routine (2 times in a row).
- `load_and_read_disk_tracks`: Clears two global variables, stores decimal an address into a global pointer, then calls three subroutines for setup.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `initialize_floppy_drive_hardware`: Sets up the floppy disk controller by writing to DMACON, ADKCON, DSKSYNC, and DSKLEN registers, loads a track address from a global variable into DSKPTH, then polls CIAA_PRA bit 5 in a loop waiting for it to clear.
- `frag_move_bclr_bsr_rts`: Short code fragment that copies d0 to the stack, then copies 120 to a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_bset_bclr_bsr_rts`: Short code fragment that copies d0 to the stack, then copies 120 to a fixed memory address, then sets bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then calls another routine, then copies the top of the stack to d0, then returns.
- `step_floppy_head_direction`: Saves d0-d1 on the stack, reads a global step counter into d1, sets bit 2 of CIAB_PRB, and if bit 0 of d0 is set clears that bit.
- `frag_btst_beq_ori_clr_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then merges 0 into d0 (2 times in a row), then clears a fixed memory address, then returns.
- `frag_bclr_bset_rts`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then returns.
- `decode_nibble_track_data`: Begins with a delay loop of 6656 iterations using d0 and dbra.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (cmp.b, eori.b) and then falls through into the code that follows, with no return of its own.
