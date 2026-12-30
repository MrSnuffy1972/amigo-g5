# Game 1400 (tearaway thomas (1992)(soundware)[o]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01400). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (923832 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 3 of 3 named (0 author symbols), 3 of 3 described (3 by rule, 0 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5 of 5 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 922624 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 46 of 46 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 142 |
| data | 923690 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 3 |
| Tearaway Thomas (1992)(Soundware)[o].adf blocks 2-1803 (bytes 1024-923648) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 0 |

## Cases handled

- tearaway thomas (1992)(soundware)[o]/Tearaway Thomas (1992)(Soundware)[o].adf: custom-format (non-DOS) disk, 1802 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 27 of the 591 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 732E) A7=an address (A7)=an address, slid to exec.library -an address): 581 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- prefix run f150 ignored: it logged 120730 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120730 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpc04): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- Tearaway Thomas (1992)(Soundware)[o].adf blocks 2-1803 (bytes 1024-923648) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 922624 bytes decode)
- 1 static segment(s), 88 bytes: code static descent found outside every recovered unit (RECOV_STATIC)
- 1 never-loaded region(s), 922624 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_jsr_tst_beq_movea_moveq_bra_ad`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then jumps to another point in the code, then adds 8 to the memory at a2 (advancing a2), then masks the memory at a5 with 25711.
- `frag_move_eori_cmpa_bne_rts_movem_lea_b`: Short code fragment that copies the memory at a0 to d0, then exclusive-ors 188 into d0, then copies d0 to the memory at a0 (advancing a0), then compares a0 with a1, then branches if the last result was not zero, then returns, then saves registers on the stack, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine.
- `frag_movea_lea_jsr_tst_beq`: Short code fragment that copies the memory at an offset from a6 to a0, then loads the address of a location in the code into a1, then calls another routine, then copies d0 to a1, then tests d0, then branches if the last result was zero.
