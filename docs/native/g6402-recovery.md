# Game 6402 (Bob's Bad Day (1993)(Psygnosis)[0637]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06402). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9734804 top-level bytes in 255 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 29 of 29 units identical (bytes and relocations), 16 raw-word lines |
| Functions named and described | pass, 92 of 92 named (0 author symbols), 92 of 92 described (45 by rule, 36 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 654 of 654 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4791528 bytes, 26 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3508 of 3637 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4167208 |
| code | 9642 |
| data | 4430256 |
| padding | 56594 |
| unused | 1071104 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:bootblock | 1 | 34 | 1 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:bootblock | 1 | 34 | 1 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:bootblock | 1 | 10 | 1 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:bootblock | 1 | 10 | 1 |
| logged disk load from Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf | 1 | 15 | 1 |
| logged disk load from Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2162 | 58 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf bytes 2048-6144 (code never loaded by a reference run) | 1 | 109 | 1 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf bytes 2048-6144 (code never loaded by a reference run) | 1 | 109 | 1 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:INTRO.RNC#unpacked (raw code file, load address unknown) | 1 | 566 | 11 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:BOBMAIN2.RNC#unpacked (raw code file, load address unknown) | 1 | 4 | 1 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:ONEMEG.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:INTRO.RNC#unpacked (raw code file, load address unknown) | 1 | 566 | 11 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:BOBMAIN2.RNC#unpacked (raw code file, load address unknown) | 1 | 4 | 1 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:ONEMEG.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP1.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP3.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP0.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:ONEMEG.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP4.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP2.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP1.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP3.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP0.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:ONEMEG.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP4.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP2.RNC#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: AmigaDOS)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted*; T1.0-79.1: AmigaDOS)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:INTRO.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (161055 -> 394288 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:INTLUMP2.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (30702 -> 161408 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:BOBMAIN2.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (136692 -> 259836 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:ONEMEG.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (210298 -> 521782 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:INTRO.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (161055 -> 394288 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:INTLUMP2.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (30702 -> 161408 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:BOBMAIN2.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (136692 -> 259836 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:ONEMEG.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (210298 -> 521782 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP1.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (61652 -> 124112 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP3.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (48816 -> 129688 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP0.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (54720 -> 166760 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:ONEMEG.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (210298 -> 521782 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP4.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (52035 -> 151046 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP2.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (61273 -> 122374 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP1.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (61652 -> 124112 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP3.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (48816 -> 129688 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP0.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (54720 -> 166760 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:ONEMEG.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (210298 -> 521782 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP4.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (52035 -> 151046 bytes)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP2.RNC: RNC1: Rob Northen RNC1 Compressor-packed, unpacked with ancient (61273 -> 122374 bytes)
- extended reference run ignored: it does not re-execute 896 of the 896 PCs the canonical run logged (10386 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 1 64 KB pages each with >= 29491 distinct PCs executed, 9807 of its 10386 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 81)
- prefix run f150 ignored: it logged 10386 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 10386 PCs the canonical run never executed (not a prefix of it)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf: 5 executed PCs whose RAM was overwritten before any snapshot match its bytes 691104-691200: recovered as a unit run at an address
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf: 3 executed PCs whose RAM was overwritten before any snapshot match its bytes 691168-691248: recovered as a unit run at an address
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:INTRO.RNC#unpacked: 640 executed PCs whose RAM was overwritten before any snapshot match its bytes 236592-247536: recovered as a unit run at an address
- 6 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 2 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf: bytes 2048-6144 look like code no run loaded: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf: bytes 2048-6144 look like code no run loaded: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:INTRO.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:BOBMAIN2.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:ONEMEG.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:INTRO.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:BOBMAIN2.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:ONEMEG.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP1.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP3.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP0.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:ONEMEG.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP4.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:LUMP2.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP1.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP3.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP0.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:ONEMEG.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP4.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:LUMP2.RNC#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate, 2 displacement
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf: 3 logged loads cover 4096 bytes of the image
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf: 1 logged loads cover 4096 bytes of the image
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf: blocks 11-21 (bytes 5632-11264) hold ASCII text
- Bob's Bad Day (1993)(Psygnosis)[0637]/Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf: blocks 11-21 (bytes 5632-11264) hold ASCII text
- 18 never-loaded region(s), 4783336 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- runtime segment an address (from file Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:INTRO.RNC#unpacked +an address)
- Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:INTRO.RNC#unpacked (raw code file, load address unknown)
- Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:INTRO.RNC#unpacked (raw code file, load address unknown)

## Copy protection found

- none found

## Functions


### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:bootblock

- `boot_entry_2`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).adf:bootblock

- `boot_entry_3`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 2 of 2).ipf#adf:bootblock

- `boot_entry_4`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### logged disk load from Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf

- `increment_index_compare_limit`: Increments a global byte index at a table base and compares it against a signed 16-bit limit stored at offset 769 of a structure pointed to by a6+8; if the incremented value is not greater than or equal to the limit, stores it back.

### logged disk load from Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf

- `frag_moveq_movea_move`: Short code fragment that loads 0 into d5, then copies the top of the stack to a1, then copies the memory at a1 (advancing a1) to a5, then copies a1 to the top of the stack, then copies the memory at a2 (advancing a2) to d5, then copies the memory at a2 (advancing a2) to d6, then copies the memory at a2 (advancing a2) to the memory at an offset from a5, then loads 0 into d4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_blt_sequence`: Reads a frame counter from a global variable, checks it against a range of 44 frames starting at offset 84, selects an entry from a table indexed by the counter, and optionally calls a helper routine based on a byte value.
- `setup_blt_parameters`: Reads a frame counter from a global variable, bounds-checks it against 44, selects an entry from a table using the counter modulo 160, and derives bitplane dimensions and source pointer offsets from that entry.
- `update_blt_sprite_animation`: Calculates an index into a sprite animation table based on a frame counter stored in a global variable, cycling through animation frames with wrap-around at different thresholds.
- `configure_blt_sprite_parameters`: Increments a global index or decrements a countdown to select an entry from a data table, then computes Blitter pointer, modulo, control, first/last-word-mask and size values.
- `update_blitter_sprite_data`: Checks a global flag and returns if set; otherwise calls a helper routine seven times with incrementing indices.
- `render_intro_blt_frame`: Checks a global flag and a frame counter against bounds, issues several blit helper calls with incrementing offsets, then advances an intro step counter through multiple state-machine phases.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `process_intro_sequence_step`: Checks a global flag and returns if set; otherwise it advances an intro step counter, loads display parameters from a table for early steps, and uses a large range-based dispatch to play sound effects via a helper routine while updating various global state variables including blitter configuration and animation flags.
- `frag_cmp_bpl_move_bra`: Short code fragment that compares d0 with 10, then branches if the last result was not negative, then copies 14 to d0, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_moveq_bra`: Short code fragment that copies 152 to a fixed memory address, then loads 14 into d0, then jumps to another point in the code.
- `configure_blitter_display_setup`: Selects one of several descriptor tables by indexing into a jump table with d0, reads word parameters for bit-plane width, byte count, and source pointer from the chosen entry, and stores them into global variables.
- `update_blt_animation_frame`: Advances a global frame counter through several state-dependent branches that select an animation sequence, computes a source bitmap address from lookup tables at two chip-RAM offsets, then programs the blitter for four iterations to copy one row of chunks into both a copper-list buffer and a second destination in chip RAM, waiting on DMACONR bit 6 before starting each transfer.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (subi.w, bclr.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.w) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_blt_scroll_parameters`: Updates a frame counter that wraps at 270, selects an entry from a table of eight records to derive scroll offsets and blit dimensions, then configures two sets of Blitter registers (BLTCON0, BLTBMOD, BLTAPTH, BLTDPTH, BLTSIZE, etc.) for hardware blit operations.
- `frag_move_lea_addi_dbra_rts`: Short code fragment that copies 349 to d0, then copies an address to d1, then loads the address of a fixed memory address into a0, then copies d1 to the memory at a0 (advancing a0), then adds 240 to d1, then loops back while counting down d0, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_addq_cmpi_beq_bne_jsr_bra`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was zero, then compares a fixed memory address with 200, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_bne_jsr_bra`: Short code fragment that compares a fixed memory address with 300, then branches if the last result was zero, then compares a fixed memory address with 500, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_bne_jsr_bra_2`: Short code fragment that compares a fixed memory address with 600, then branches if the last result was zero, then compares a fixed memory address with 800, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares a fixed memory address with 900, then branches if the last result was not zero, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_movea_adda_jsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a0, then adds 79808 to a0, then loads the address of a fixed memory address into a2, then calls another routine, then jumps to another point in the code.
- `frag_lea_movea_adda_jsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a0, then adds 38848 to a0, then loads the address of a fixed memory address into a2, then calls another routine, then jumps to another point in the code.
- `frag_movea_adda_lea_jsr_rts`: Short code fragment that copies a fixed memory address to a0, then adds an address to a0, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `frag_lea_moveq_move_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `execute_nested_blit_loops`: Calls an initialization routine, then enters an outer loop that calls a random-number routine and a processing routine.
- `decrement_counter_with_blit_loops`: Calls an initialization routine, then enters an outer loop that calls a random-number routine four times (keeping the last result), a processing routine, and two inner loops of 12 and 13 iterations each calling another routine with advancing source and destination pointers.
- `initialize_large_buffer`: Clears 9999 longwords at chip memory address a fixed address to zero, then copies 16 words from the source in a2 into a table while zeroing two parallel arrays.
- `frag_moveq_lea_move_dbra_rts`: Short code fragment that loads 15 into d0, then loads 0 into d1, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies d1 to the memory at a0 (advancing a0), then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_moveq_lea_jsr_addq_cmp_bne_rts`: Short code fragment that loads 0 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then adds 2 to d0, then compares d0 with 64, then branches if the last result was not zero, then returns.
- `increment_nibble_differences`: Compares three successive nibble fields (mask 15, 240, 3840) of a 16-bit word at offset d0 in the array pointed to by a0 against corresponding fields in the array pointed to by a1.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `set_dma_channel_bit`: When the low six bits of the input are below four, stores the bit for that channel number in a global.
- `frag_move_moveq_bsr_dbra_lea_clr_rts`: Short code fragment that copies d2 to the stack, then loads 15 into d2, then copies d2 to d0, then calls another routine, then loops back while counting down d2, then loads the address of a location in the code into a0, then clears the memory at a0, then copies the top of the stack to d2, then returns.
- `update_object_properties`: Sets bit d0 in DMACON when d0 is less than 4, clears fields at offsets 73 and 32 of the structure in a5, copies byte 9 to offset 72, and ORs the bit mask into a global variable.
- `frag_move_moveq_cmp_beq_dbra_rts`: Short code fragment that copies d0 to the stack, then loads 121 into d0, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `frag_movea_lsr_bcc_move_beq_rts`: Short code fragment that copies the memory at a1 (advancing a1) to a5, then shifts d0 right by 1, then branches if the carry flag is clear, then copies the memory at an offset from a5 to d1, then branches if the last result was zero, then copies the memory at an offset from a5 to a0, then copies d1 to the memory at a0, then copies the memory at an offset from a5 to the memory at an offset from a0, then returns.
- `enable_dma_and_call_repeatedly`: Reads a global mask word, returns immediately if it is zero, otherwise sets bit 15 and writes the result to DMACON. Then calls another routine three times in sequence (via bsr) after loading a table address into a1, and finally branches into that same routine for a fourth invocation.
- `parse_display_list_and_spawn_objects`: Iterates through a display list pointed to by a global structure pointer, reading command bytes and data bytes.
- `or_immediates_into_structures`: ORs immediate constants into byte fields at offsets 28 of the structure in a0 and 270 of the structure in a2, clears bit d0 from bytes at offsets 270 of a6, 102 of a6, and 222 of a6, decrements a6 by two, tests bit d0 in a global variable indexed by a4, ORs constants into byte fields of a2, and branches to another address.
- `frag_add_move_bra`: Short code fragment that adds d4 to the memory at an offset from a5, then copies the memory at an offset from a5 to d5, then jumps to another point in the code.
- `compute_index_and_load_word`: Tests whether the byte in d4 is zero and exits if so; otherwise divides d3 by 3 and checks the remainder to decide between masking d4 with 15 or shifting it right by 4, then adds a byte from the address in a5.
- `frag_move_andi_bne_sub_bpl_moveq_bra`: Short code fragment that copies d4 to d1, then copies the memory at an offset from a5 to d0, then masks d1 with 240, then branches if the last result was not zero, then subtracts d4 from d0, then branches if the last result was not negative, then loads 0 into d0, then copies d0 to the memory at an offset from a5, then copies d0 to d1, then jumps to another point in the code.
- `frag_lsr_add_cmp_ble_moveq_move_bra`: Short code fragment that shifts d1 right by 4, then adds d1 to d0, then compares d0 with 64, then branches if the comparison was less or equal, then loads 64 into d0, then copies d0 to the memory at an offset from a5, then copies d0 to d1, then jumps to another point in the code.
- `frag_move_cmp_bge_sub_bra`: Short code fragment that copies the memory at an offset from a5 to d5, then compares d3 with 3, then branches if the comparison was greater or equal, then subtracts d4 from d5, then jumps to another point in the code.
- `compare_position_with_threshold`: Loads a word from offset 30 of the structure in a5 into d0 and exits if zero; otherwise loads a word from offset 18 of a5 into d1, adds a byte from offset 70 of a5 to d1, and compares the result against d0, branching based on whether it is higher or greater-or-equal.
- `frag_sub_cmp_bhi_move_clr_bra`: Short code fragment that subtracts d4 from d1, then compares d1 with d0, then branches if the comparison was higher (unsigned), then copies the memory at an offset from a5 to d1, then clears the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then copies d1 to d5, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `lookup_table_and_update_offset`: Stores the byte in d4 into offset 33 of the structure in a5 if nonzero, then reads a byte from a lookup table indexed by bits 2 through 6 of the byte at offset 32, multiplies it by the low nibble of offset 33, shifts right by 5, and adds the result to the word at offset 18.
- `frag_cmp_bne_bra`: Short code fragment that compares d4 with 241, then branches if the last result was not zero, then compares d3 with 3, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_cmp_bne_bra_2`: Short code fragment that compares d4 with 242, then branches if the last result was not zero, then compares d3 with 3, then branches if the last result was not zero, then jumps to another point in the code.
- `dispatch_event_243_setup_args`: Compares d4 with 243 and exits if not equal; then checks whether bits 1 or 2 of d3 are set, exiting if neither is.
- `frag_cmp_beq_bne_bclr_bra`: Short code fragment that compares d4 with 248, then branches if the last result was zero, then compares d4 with 249, then branches if the last result was not zero, then clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `set_fire_button_and_advance_channel`: Sets bit 1 of the CIAA_PRA hardware register (fire button), then loads a pointer from offset 20 of a5 into a1.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `store_global_and_return_offset`: Stores the address of a global variable into a slot in a structure in a5 and returns the sum of the value pointed to by a0 and the value of a0 plus six.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_bra`: Short code fragment that calls another routine (3 times in a row), then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf bytes 2048-6144 (code never loaded by a reference run)

- `initialize_chip_and_display`: Begins with a long run of no-op padding, then sets the supervisor stack pointer and issues a trap.

### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf bytes 2048-6144 (code never loaded by a reference run)

- `initialize_chip_and_display_2`: Begins with a long run of no-op padding, then sets the supervisor stack pointer and issues a trap.

### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:INTRO.RNC#unpacked (raw code file, load address unknown)

- `trap_infinite_loop`: Executes a single trap instruction (vector 1) and then enters an infinite loop, never returning to the caller.
- `frag_move_tst_bne_rts`: Short code fragment that copies an address to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 31 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns, then copies 20 to a fixed memory address, then returns.
- `setup_display_interrupts`: Stores display buffer addresses into global variables, writes a value enabling DMA channels and bitplane fetching into DMACON, configures display registers for position and timing including DIWSTRT, DIWSTOP, DDFSTRT, and DDFSTOP, sets up copper list high word and triggers COPJMP1, initializes sprite pointer high words, and calls subroutines to clear memory regions and configure interrupt requests.
- `copy_colors_set_blt`: Copies thirty one-word color values from a table in chip memory into the hardware color registers starting at COLOR01, then stores a global variable into COLOR00 and to a mirrored location.
- `frag_move_andi_bne_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 16384, then branches if the last result was not zero, then does the same 3 steps again, then copies the top of the stack to d0, then returns.
- `frag_move_cmp_beq_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `handle_cia_keyboard`: Reads the CIAA serial data register, rotates it right by one bit, inverts it, and stores the result into a global variable.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 63 to d0, then copies 65535 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `perform_blt_dma`: A large routine that first checks a global counter and if nonzero writes four copper-list move entries at a fixed address in chip memory, each spaced forty-eight bytes apart, then clears the counter.

### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).adf:BOBMAIN2.RNC#unpacked (raw code file, load address unknown)

- `frag_jmp`: Short code fragment that jumps to another point in the code (4 times in a row).

### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:INTRO.RNC#unpacked (raw code file, load address unknown)

- `trap_and_halt_loop`: Executes a trap instruction (vector 1) and then enters an infinite loop, doing nothing further.
- `frag_move_tst_bne_rts_2`: Short code fragment that copies an address to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_lea_moveq_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 31 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns, then copies 20 to a fixed memory address, then returns.
- `disable_dma_and_set_globals`: Stores two values into global variables, then writes a value with bit 15 clear to DMACON to disable DMA channels, and returns.
- `copy_colors_set_blt_2`: Copies thirty one-word color values from a table in chip memory into the hardware color registers starting at COLOR01, then stores a global variable into COLOR00 and to a mirrored location.
- `frag_move_andi_bne_rts_2`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 16384, then branches if the last result was not zero, then does the same 3 steps again, then copies the top of the stack to d0, then returns.
- `frag_move_cmp_beq_rts_2`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_tst_beq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `handle_cia_keyboard_2`: Reads the CIAA serial data register, rotates it right by one bit, inverts it, and stores the result into a global variable.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 63 to d0, then copies 65535 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `perform_blt_dma_2`: A large routine that first checks a global counter and if nonzero writes four copper-list move entries at a fixed address in chip memory, each spaced forty-eight bytes apart, then clears the counter.

### Bob's Bad Day (1993)(Psygnosis)[0637](Disk 1 of 2).ipf#adf:BOBMAIN2.RNC#unpacked (raw code file, load address unknown)

- `frag_jmp_2`: Short code fragment that jumps to another point in the code (4 times in a row).
