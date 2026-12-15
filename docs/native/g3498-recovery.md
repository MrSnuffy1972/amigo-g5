# Game 3498 (e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03498). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802606 top-level bytes in 139 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 118 raw-word lines |
| Functions named and described | pass, 335 of 335 named (0 author symbols), 335 of 335 described (125 by rule, 181 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1822 of 1822 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8258 of 8258 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 770918 |
| code | 32190 |
| data | 717628 |
| padding | 27918 |
| unused | 253952 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:Super! | 2 | 83 | 3 |
| E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:Type | 2 | 117 | 2 |
| E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:Title.mus | 1 | 523 | 41 |
| E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:eswat | 1 | 7352 | 280 |
| E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:loader | 1 | 90 | 2 |
| E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 74 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |

## Cases handled

- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:wantbits.bit: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (11880 -> 18464 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:Blueprint.bit: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (25944 -> 69256 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:level3.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (17136 -> 43392 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:credit.bit: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (2012 -> 32032 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:level2.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (20908 -> 40704 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:USlogo.bit: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (7396 -> 32032 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:wantpic.bit: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (15308 -> 32032 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:ego.bit: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (4032 -> 32032 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:title.vc2: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (15068 -> 32032 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:HiTab.bit: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (14436 -> 32032 bytes)
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:level1.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (19500 -> 38784 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:levelD.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (10348 -> 23296 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:level7.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (24336 -> 47872 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:levelB.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (13356 -> 28544 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:level5.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (11168 -> 24960 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:Finish.dat: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (37944 -> 101440 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:levelF.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (15740 -> 39680 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:levelE.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (12100 -> 36608 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:level8.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (24176 -> 46592 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:levelC.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (11212 -> 23040 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:level6.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (10224 -> 26496 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:Change.bit: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (38372 -> 76800 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:levela.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (10148 -> 25472 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:level4.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (22236 -> 49408 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:Inter.DAT: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (19432 -> 59008 bytes)
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf:level9.raw: (Vic2) Data Cruncher (xfd)-packed, unpacked with ancient (13724 -> 30976 bytes)
- extended reference run ignored: it does not re-execute 1137 of the 1842 PCs the canonical run logged (36406 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 2 64 KB pages each with >= 29491 distinct PCs executed, 32768 of its 36406 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 10 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 35233 PCs the canonical run never executed (not a prefix of it)
- prefix run f75 ignored: it logged 35201 PCs the canonical run never executed (not a prefix of it)
- 83 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 4 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- e-swat - cyber police (1990)(u. s. gold)(disk 1 of 2)[cr angels - defjam]/E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:Super!: ByteKiller 1.3 (xfd) stream found by ancient scan (1508 -> 1525 bytes) but only 0 of 1 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement, 1 immediate+address
- e-swat - cyber police (1990)(u. s. gold)[cr angels - defjam][t +4 legend](disk 2 of 2)/E-Swat - Cyber Police (1990)(U. S. Gold)[cr Angels - Defjam][t +4 Legend](Disk 2 of 2).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:Super!

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:Title.mus

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_movem_move_cmp_bne_lea_jsr_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d5, then compares d5 with a fixed memory address, then branches if the last result was not zero, then copies 1 to d5, then loads the address of a fixed memory address into a2, then calls another routine, then jumps to another point in the code.
- `frag_cmp_bne_move_lea_jsr_bra`: Short code fragment that compares d5 with a fixed memory address, then branches if the last result was not zero, then copies 2 to d5, then loads the address of a fixed memory address into a2, then calls another routine, then jumps to another point in the code.
- `frag_cmp_bne_move_lea_jsr_bra_2`: Short code fragment that compares d5 with a fixed memory address, then branches if the last result was not zero, then copies 4 to d5, then loads the address of a fixed memory address into a2, then calls another routine, then jumps to another point in the code.
- `init_amiga_audio_channels`: Initializes all four Amiga Paula audio channels by writing period, length, control, and volume registers from a global data pointer, then clears per-channel state variables.
- `frag_lea_move_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 0 to d5, then calls another routine, then returns.
- `frag_move_add_lea_adda_clr_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then loads the address of a fixed memory address into a1, then adds d0 to a1, then copies the memory at a1 to a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.
- `frag_lea_move_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 1 to d5, then copies 33281 to d1, then calls another routine, then returns.
- `dispatch_music_channel_update`: Loads a data pointer into a0, sets the audio hardware base in a2, configures d5 to 1 and d1 to 33281, then calls an audio register update routine.
- `frag_lea_move_jsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 0 to d5, then calls another routine, then returns.
- `frag_move_add_lea_adda_clr_rts_2`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then loads the address of a fixed memory address into a1, then adds d0 to a1, then copies the memory at a1 to a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.
- `frag_lea_move_jsr_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 2 to d5, then copies 33282 to d1, then calls another routine, then returns.
- `update_audio_channel_state`: Loads a data pointer into a0 and the audio hardware base into a2, sets d5 to 2 and d1 to 33026, then calls an audio register update routine before returning.
- `frag_lea_move_jsr_rts_5`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 0 to d5, then calls another routine, then returns.
- `clear_table_entry`: Stores a value from a table indexed by a global variable into another global variable, then clears two global variables.
- `frag_lea_move_jsr_rts_6`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 4 to d5, then copies 33284 to d1, then calls another routine, then returns.
- `update_audio_register`: Updates a specific low byte of an audio hardware register via a routine call.
- `frag_lea_move_jsr_rts_9`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 0 to d5, then calls another routine, then returns.
- `clear_table_entry_2`: Stores a value from a table indexed by a global variable into another global variable, then clears two global variables.
- `frag_lea_move_jsr_rts_7`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 8 to d5, then copies 33288 to d1, then calls another routine, then returns.
- `frag_lea_move_jsr_rts_8`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 8 to d5, then copies 33288 to d1, then calls another routine, then returns.
- `process_music_channel_tick`: Processes one tick of a music channel by decrementing its frame counter, applying vibrato or pitch-slide adjustments to the current note value stored at offset 6, advancing through a slide-phase counter from 1 to 5 with wraparound, and writing the updated pitch to both the channel structure and the hardware DMA audio register.
- `advance_music_playback_state`: Reads a word from the pointer in a1 into offset 2 of the structure in a0, decrements that counter, stores the updated pointer at offset 22, sets a value at offset 18, and clears DMACON. It then branches to further processing that checks the state field at offset 4 and may write to DMACON again.
- `return_immediately_empty`: Contains a single rts instruction that returns immediately to the caller without performing any operation.
- `frag_movea_bra`: Short code fragment that copies the memory at a1 to a1, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `dispatch_command_from_buffer`: Reads a pointer from the buffer in a1 into a3, then checks whether the word at that address is zero.
- `frag_movea_cmpi_beq_addq_jmp`: Short code fragment that copies the memory at an offset from a0 to a1, then compares the memory at a1 with 0, then branches if the last result was zero, then adds 4 to the memory at an offset from a0, then copies the memory at a1 to a1, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to a4, then copies the memory at a4 (advancing a4) to the memory at an offset from a0, then copies a4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 1 to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (3 times in a row), then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `reset_dma_audio_on_type`: Compares the word at a0 against constants 6, 5 and 7, branching to different handlers for each match.
- `reset_audio_dma_state`: Writes a word from d5 to a hardware register, writes a constant to another hardware register, writes zero to an offset of 8 in a structure in a2, and clears a global variable while enabling DMA.
- `reset_audio_dma_state_v2`: Writes a word from d5 to a hardware register, writes a constant to another hardware register, writes zero to an offset of 8 in a structure in a2, and clears a global variable while modifying audio and DMA registers.
- `reset_audio_dma_state_v3`: Writes a word from d5 to a hardware register, writes a constant to another hardware register, writes zero to an offset of 8 in a structure in a2, and clears a global flag while modifying audio and DMA registers.
- `frag_move_bra_addq_movea_jmp`: Short code fragment that copies 1 to the memory at an offset from a0, then jumps to another point in the code, then adds 4 to a1, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies the memory at an offset from a0 to a1, then adds 4 to the memory at an offset from a0, then copies the memory at a1 to a1, then jumps to another point in the code.

### E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:eswat

- `initialize_stack_and_trigger_trap`: Clears the low byte of d0, loads an absolute address into a7 as the new stack pointer, writes a longword value to an absolute address, executes a software trap instruction, then branches to another location.
- `initialize_level_and_load_sprites`: Clears multiple global buffers (a 3600-byte block, a 1024-entry pointer table with stride 128, and a 208-entry word table with stride 220), resets HUD-related globals and sprite counters, then loads chip memory data into several destination areas in successive phases.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (movep.w, bset.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `reset_hud_and_init_level`: Clears several global variables, sets a 16-bit flag at offset 23218 to one, then calls three subroutines including one that initializes the level and spawns entities.
- `initialize_hud_and_draw_labels`: Initializes two HUD display structures at offsets 34 through 48, setting type flags and filling text fields with ASCII zero characters, then clears a global flag.
- `frag_btst_beq_st_sf_subq_bra`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was zero, then sets a fixed memory address to all ones, then clears a fixed memory address, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `check_key_range_store_index`: Reads a global byte variable; if it equals 27, branches away, otherwise checks whether it falls between 65 and 70 inclusive.
- `initialize_level_and_spawn_entities`: Reads a global level-type variable, validates it is between 128 and 137 inclusive, then sets scroll coordinates from per-level lookup values and initializes HUD display structures.
- `return_from_trap_handler`: Executes an rte instruction to return from an exception, followed by a trap instruction that triggers a software exception.
- `initialize_and_dispatch_level_data_2`: Checks a global level-type variable against thresholds and conditionally copies sprite word data from offset 32000 in a level structure into a local table, calls a screen-clearing routine, then loads text strings and dispatches rendering or animation subroutines.
- `copy_sprite_data_conditionally`: Loads a destination address into a2 and tests a global flag byte; if nonzero, it loads a source pointer from a global variable, adds an offset of 25600 decimal, and calls a copy routine.
- `initialize_and_dispatch_level_data`: Checks two global flags and conditionally calls a copy routine for sprite data at offsets from a global pointer.
- `xor_decrypt_sprite_planes`: Computes a source address by indexing into a table from a global pointer plus an offset, then XORs eight bytes read at stride-40 intervals from the source against nine destination locations in the buffer pointed to by a1 at offsets 0, 88, 132, 220, 308, 352, 440, 528, 572, 660, 748, 792, 880, 968, 1012, 1100, 1188, 1232, 1320, 1408, 1452, 1540, 1628 and 1672.
- `copy_wordmap_to_display_buffer`: Uses a global index to look up an offset from a jump table, adds d1, then computes a source address from a global pointer plus an offset of 27648 decimal.
- `scan_and_advance_coordinates`: Saves registers d0 through d3 into global variables at offsets fa22 through fa28, clears two coordinate globals, then calls a helper routine.
- `frag_moveq_dbra_rts`: Short code fragment that loads 10 into d6, then loads 255 into d7, then loops back while counting down d7, then loops back while counting down d6, then returns.
- `initialize_joystick_input_state`: Saves d7 on the stack and calls a setup routine.
- `initialize_sprite_data_and_call`: Clears a global word, then fills two structures pointed to by global pointers with hardcoded long values at offsets 0, 4, 8, 12, and 16.
- `decrement_timer_and_emit_sprites`: Decrements the 16-bit word at offset 22 of the structure in a0 by one; if the result is non-negative it returns.
- `frag_move_subq_bpl_bra`: Short code fragment that copies 3 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then copies 4 to the memory at an offset from a0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `process_entity_state_and_spawn_explosion`: Checks whether the entity state word at offset 0 of a0 is negative or its state field at offset 18 equals 2, exiting early if so.
- `check_state_and_advance_position`: Compares the word at offset 18 of a0 with 1 and exits if equal.
- `frag_lea_tst_bmi_move_add_movea_jmp`: Short code fragment that loads the address of a fixed memory address into a5, then tests the memory at an offset from a0, then branches if the last result was negative, then copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then copies a location in the code to a1, then jumps to the address in a1.
- `reset_entity_state_fields`: Compares the word at offset 18 of the structure in a0 against 4 and branches away if equal; otherwise adds 368 to a global counter and compares it with the word at offset 2, branching away if less.
- `decrement_timer_and_spawn_projectile`: Decrements the word at offset 20 of a0; if non-negative it returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `decrement_entity_timer_with_lookup`: Calls a subroutine with a table address in a1, then reads word at offset 26 of the entity in a0, doubles it as an index into a local PC-relative table to load d6.
- `decrement_timer_clear_state_fields`: Calls a subroutine with a table address in a1, then reads word at offset 26 of the entity in a0 doubled as an index into a local PC-relative table to load d6.
- `increment_timer_check_threshold_two`: Increments the word at offset 20 of the entity in a0 and compares it to 38; if below, it branches away.
- `frag_move_addi_moveq_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then adds 22 to d0, then copies d0 to a fixed memory address, then loads 0 into d6, then jumps to another point in the code.
- `increment_timer_check_threshold_three`: Increments the word at offset 20 of the entity in a0 and compares it to 38; if below, it branches away.
- `handle_entity_countdown_and_destroy`: Computes a countdown value as 60 minus the word at offset 20 of a0 and stores it in a global variable.
- `check_vertical_position_and_dispatch`: Tests the sign of the word at offset 0 of the entity in a0; if negative, compares the vertical position at offset 2 against a global value plus 336 and returns early if below.
- `decrement_vertical_position_check_bound`: Calls a routine, then subtracts 4 from the word at offset 2 of the entity in a0.
- `adjust_position_check_global_limit`: Calls a subroutine, then adds 6 to the word at offset 2 and subtracts 6 from the word at offset 20 of the entity in a0.
- `frag_st_bsr_bne_subi_bpl_move_bra`: Short code fragment that sets a fixed memory address to all ones, then calls another routine, then branches if the last result was not zero, then subtracts 8 from the memory at an offset from a0 (2 times in a row), then branches if the last result was not negative, then copies 3 to the memory at an offset from a0, then copies 120 to the memory at an offset from a0, then jumps to another point in the code.
- `update_entity_timer_and_call_handler`: Calls a routine and branches if the result is nonzero, otherwise adds 3 to the word at offset 2 of the entity in a0 and subtracts 3 from the word at offset 20.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_subi_bra`: Short code fragment that copies 5 to the memory at an offset from a0, then copies 32 to the memory at an offset from a0, then subtracts 32 from the memory at an offset from a0, then jumps to another point in the code.
- `decrement_counter_and_loop_back`: Stores 5 into the word at offset 0 of a0, tests the word at offset 20, and if positive increments the word at offset 6, decrements the word at offset 20, and branches back to an earlier point forming a loop.
- `check_entity_terrain_and_set_flag`: Calls two collision-checking sub-routines with parameters d6=128 and d7=64 using the entity's x and y coordinates.
- `update_entity_position_and_decrement`: Reads a terrain value at the entity's x coordinate and stores it at offset 6, then sets the state word at offset 0 to a value derived from bit 1 of a global variable plus 2.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_entity_and_dispatch_state`: Tests the sign of the word at offset 0 of the entity in a0; if negative, checks that the state at offset 18 is neither 4 nor 5 and that the vertical position at offset 2 is not below a global value plus 336.
- `decrement_timer_and_update_entity_state`: Decrements the word at offset 2 of the entity in a0 by 12 when the word at offset 24 is zero, then calls two sub-routines.
- `check_frame_and_timer_for_collision`: Compares the word at offset 26 of the entity in a0 to 2 and the word at offset 24 to 1; if both match, reads the horizontal position at offset 2 minus 36 and vertical position at offset 6 minus 10 as coordinates, loads d2=49, d3=3, d4 from offset 28, calls a collision-checking sub-routine, then calls another routine with a data table pointer.
- `frag_st_lea_bsr_beq_move_clr_bra`: Short code fragment that sets a fixed memory address to all ones, then loads the address of a location in the code into a1, then calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `set_state_and_decrement_countdown`: Stores 7 at offset 0 of the entity in a0 and decrements the word at offset 20 by 1.
- `decrement_global_timer_and_trigger_event`: Calls two collision-checking sub-routines with d6=64 and d7=100 using the entity coordinates.
- `frag_move_bra_4`: Short code fragment that copies 10 to a fixed memory address, then jumps to another point in the code.
- `frag_move_lea_tst_bmi_add_movea_jmp`: Short code fragment that copies 368 to d1, then loads the address of a fixed memory address into a5, then tests the memory at an offset from a0, then branches if the last result was negative, then copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then copies a location in the code to a1, then jumps to the address in a1.
- `check_scroll_and_spawn_entity`: Compares the word at offset 18 of a0 with 1 and exits if equal.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a1, then copies 98816 to d7, then jumps to another point in the code.
- `update_position_and_check_bounds`: Calls a helper routine, adds d7 to the x-coordinate at offset 2 of a0, then calls a lookup helper with that x-coordinate.
- `frag_move_addi_sub_cmp_blt_bra`: Short code fragment that copies d2 to the memory at an offset from a0, then copies a fixed memory address to d1, then adds 168 to d1, then subtracts the memory at an offset from a0 from d1, then compares d1 with 232, then branches if the comparison was less, then copies 3 to the memory at an offset from a0, then jumps to another point in the code.
- `check_distance_and_set_direction`: Compares d1 against -200; if less, stores 2 at offset 18 of the entity in a0 and loads the word at offset 2 plus 16 into d0 before calling a sub-routine.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a location in the code into a1, then loads 224 into d0, then loads 1 into d2, then jumps to another point in the code.
- `frag_bsr_beq_andi_ori_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then masks the memory at an offset from a0 with 1, then merges 2 into the memory at an offset from a0, then jumps to another point in the code.
- `check_entity_phase_and_spawn_effect`: First checks whether the word at offset 26 of a0 equals 1 and the bit at offset 24 is clear; if not it skips ahead.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_bsr_beq_move_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 65535 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `update_entity_direction_and_sprite`: Reads a direction word at offset 2 of the entity in a0, looks it up via a table routine, and stores the result at offset 6 while clearing offset 10.
- `check_direction_flag_and_advance`: Reads a word at offset 18 of the structure in a0 into d2, tests bit 2, and if clear loads a table address from a PC-relative location into a1 and calls a helper routine.
- `frag_addi_bsr_bge_clr_move_bra`: Short code fragment that adds 3 to the memory at an offset from a0, then calls another routine, then branches if the comparison was greater or equal, then clears the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `check_direction_and_branch_state`: Tests bit 3 of d2 and branches if clear, then loads a table pointer into a1 and calls a helper routine.
- `compute_direction_and_set_state`: Reads the x-coordinate from offset 2 of a0, adds 16, and calls a helper routine that returns a direction value in d1 and flags in d2.
- `frag_cmp_bgt_move_clr_ori_bra`: Short code fragment that compares d1 with 100, then branches if the comparison was greater, then copies an address to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 10 to the memory at an offset from a0, then merges 4 into d2, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `check_bounds_and_load_direction_table`: Compares d1 against 216 and exits if not greater.
- `frag_addi_move_lsr_andi_rts`: Short code fragment that adds 4 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then shifts d0 right by 2, then masks d0 with 30, then copies a location in the code to the memory at an offset from a0, then returns.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `set_entity_state_by_priority`: Reads a word at offset 2 of the structure in a0 into d0, checks whether a word at offset 46 of the entity in a1 is positive and exits if so.
- `frag_move_st_rts`: Short code fragment that copies 1 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then sets the memory at an offset from a1 to all ones, then copies 20 to the memory at an offset from a1, then returns.
- `advance_animation_frame_index`: Clears a global byte, decrements the word at offset 24 of a0, and if non-negative loads the word at offset 26 doubled twice as an index into a table in a1.
- `frag_move_add_tst_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then copies an indexed entry from a1 to the memory at an offset from a0, then tests a fixed memory address, then returns.
- `update_entity_state_and_spawn`: Checks a global game-mode word at least equals 2 and a global flag is nonzero, then verifies byte 49 of the entity in a1 is zero.
- `initialize_entity_from_position`: Reads the x-coordinate from offset 2 of a1 and calls a lookup helper, storing the returned value into offset 4.
- `set_entity_state_by_depth`: Checks whether a word at offset 46 of the entity in a1 is positive and exits if so.
- `frag_move_st_rts_2`: Short code fragment that copies 1 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then sets the memory at an offset from a1 to all ones, then copies 20 to the memory at an offset from a1, then returns.
- `frag_move_andi_beq_lea_bsr_bne_rts`: Short code fragment that copies a fixed memory address to d2, then masks d2 with 2, then branches if the last result was zero, then loads the address of a location in the code into a1, then calls another routine, then branches if the last result was not zero, then loads the address of a location in the code into a1, then calls another routine, then returns.
- `frag_lea_bsr_bne_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then branches if the last result was not zero, then loads the address of a location in the code into a1, then calls another routine, then returns.
- `test_rectangular_collision_bounds`: Saves d0 and d1, checks that a byte at offset 37 of a1 is nonzero, then tests whether d0 falls within a horizontal range defined by the word at offset 2 plus 32.
- `frag_moveq_movem_rts`: Short code fragment that loads 0 into d2, then restores saved registers from the stack, then returns.
- `select_direction_based_on_distance`: Saves d2 through d4, loads two global words adding 16 to each, subtracts d0 from both, then takes absolute values into d3 and d4.
- `apply_velocity_and_check_surface`: Adds the long value at offset 10 of a0 to the long at offset 6, then subtracts 4096 from offset 10.
- `iterate_entity_table_and_process_flags`: Loads a table base address into a0 and iterates over 32-byte entries until a sentinel value of 9999 is found.
- `reset_counter_and_check_callback`: Loads a grid base address into a5, resets a global word at offset a fixed address to -1, then tests the long at offset 14 of the entity in a0; if negative it returns, if zero it skips ahead, otherwise it calls the function pointer stored there.
- `iterate_and_dispatch_callback_table`: Loops over a global table starting at a fixed address, reading a word each iteration.
- `validate_index_against_bound`: Compares d2 against zero and also compares the unsigned word at the address in d4 against d2.
- `frag_subq_moveq_lea_bra`: Short code fragment that subtracts 6 from the memory at an offset from a0 (2 times in a row), then loads 4 into d3, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_addq_subq_moveq_lea_bra`: Short code fragment that adds 6 to the memory at an offset from a0, then subtracts 6 from the memory at an offset from a0, then loads 5 into d3, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_subq_addq_moveq_lea_bra`: Short code fragment that subtracts 6 from the memory at an offset from a0, then adds 6 to the memory at an offset from a0, then loads 5 into d3, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_addq_moveq_lea_bra`: Short code fragment that adds 6 to the memory at an offset from a0 (2 times in a row), then loads 4 into d3, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_addq_subq_bra`: Short code fragment that adds 8 to the memory at an offset from a0, then subtracts 8 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_subi_addq_bra`: Short code fragment that subtracts 8 from the memory at an offset from a0, then adds 8 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subq_bra`: Short code fragment that subtracts 8 from the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.
- `test_flag_and_collide_entity`: Sets d3 to 1, tests bit 0 of a global word at a fixed address; if clear it keeps d3 as 1, otherwise sets d3 to 2.
- `check_bounds_adjust_and_collide`: Sets d6 and d7 to 16 and 2, loads coordinates from offsets 2 and 4 of the entity in a0, calls a bounds-check routine; if it fails the routine exits.
- `frag_addq_subq_moveq_lea_bra_2`: Short code fragment that adds 3 to the memory at an offset from a0, then subtracts 3 from the memory at an offset from a0, then loads 9 into d3, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_addq_moveq_lea_bra_2`: Short code fragment that adds 3 to the memory at an offset from a0 (2 times in a row), then loads 9 into d3, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `decrement_position_and_collide_entity`: Subtracts 7 from the word at offset 2 of the entity in a0, reads a global word at a fixed address, shifts it right by 1, masks with 3, adds 15 to produce a direction value saved on the stack.
- `frag_addi_moveq_lea_bra`: Short code fragment that adds 12 to the memory at an offset from a0 (2 times in a row), then loads 2 into d3, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_addi_subi_moveq_lea_bra`: Short code fragment that adds 12 to the memory at an offset from a0, then subtracts 12 from the memory at an offset from a0, then loads 5 into d3, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `check_type_adjust_position_collide`: Compares the word at offset 6 of the entity in a0 against 2; if greater than 2 it proceeds with bounds checking using d6=16 and d7=2, otherwise skips to position adjustment.
- `collide_with_passed_direction`: Saves d3 on the stack, loads coordinates from offsets 2 and 4 of the entity in a0, sets d6 and d7 to 16, calls a bounds-check routine; if it fails the routine exits.
- `frag_addi_subi_moveq_bra`: Short code fragment that adds 16 to the memory at an offset from a0, then subtracts 16 from the memory at an offset from a0, then loads 9 into d3, then jumps to another point in the code.
- `collide_with_saved_long_direction`: Saves d3 as a full long on the stack, loads coordinates from offsets 2 and 4 of the entity in a0, sets d6 and d7 to 16, calls a bounds-check routine; if it fails the routine exits.
- `move_entity_left_with_collision_check`: Checks if the word at offset 6 of the entity in a0 exceeds 2, then loads coordinates from offsets 2 and 4 into d0 and d1 with collision dimensions 16 by 2.
- `move_entity_right_with_collision_check`: Checks if the word at offset 6 of the entity in a0 exceeds 2, then loads coordinates from offsets 2 and 4 into d0 and d1 with collision dimensions 16 by 2.
- `move_entity_up_with_collision_check`: Checks if the word at offset 6 of the entity in a0 exceeds 2, then loads coordinates from offsets 2 and 4 into d0 and d1 with collision dimensions 16 by 8.
- `process_entity_movement_and_decrement`: Loads words from offsets 2 and 4 of a0, compares offset 6 against 2, and exits if not greater.
- `lookup_position_and_collide_entity`: Loads the word at offset 2 of the entity in a0 into d1, checks offset 10: if nonzero calls a table-lookup routine and uses its result in d2, otherwise calls a second lookup.
- `move_entity_right_with_offset_reset`: Checks if the word at offset 6 of the entity in a0 exceeds 2, then loads coordinates from offsets 2 and 4 into d0 and d1 with collision dimensions 16 by 2.
- `move_entity_right_with_small_offset`: Checks if the word at offset 6 of the entity in a0 exceeds 2, then loads coordinates from offsets 2 and 4 into d0 and d1 with collision dimensions 16 by 2.
- `move_entity_down_left`: Checks that the word at offset 6 of the entity in a0 is greater than 2, then loads position words from offsets 2 and 4 into d0 and d1 with speed constants 16 and 2 in d6 and d7, calls a movement routine, and on success calls a collision routine.
- `frag_moveq_move_bsr_beq_subi_bra`: Short code fragment that loads 32 into d6, then loads 20 into d7, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then calls another routine, then branches if the last result was zero, then calls another routine, then subtracts 9 from the memory at an offset from a0, then loads 6 into d3, then jumps to another point in the code.
- `frag_moveq_move_bsr_beq_addi_bra`: Short code fragment that loads 32 into d6, then loads 20 into d7, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then calls another routine, then branches if the last result was zero, then calls another routine, then adds 9 to the memory at an offset from a0, then loads 5 into d3, then jumps to another point in the code.
- `move_entity_right_up`: Loads position words from offsets 2 and 4 of the entity in a0 into d0 and d1 with speed constants 32 and 20 in d6 and d7, calls a movement routine, and on success calls a collision routine.
- `move_entity_down_right`: Loads position words from offsets 2 and 4 of the entity in a0 into d0 and d1 with speed constants 16 and 8 in d6 and d7, calls a movement routine, and on success calls a collision routine.
- `move_entity_up_left`: Checks that the word at offset 6 of the entity in a0 is greater than 2, then loads position words from offsets 2 and 4 into d0 and d1 with speed constants 16 and 8 in d6 and d7, calls a movement routine, and on success calls a collision routine.
- `update_scroll_and_entity`: Loads position words from offsets 2 and 4 of the entity in a0 into d0 and d1 with speed constants 32 and 6 in d6 and d7, calls a movement routine, and on success calls a collision routine.
- `update_position_counter_and_collide`: Compares a global word at a fixed address against 1; if not equal it adds d0 to a global long at a fixed address, then copies the global words at a fixed address and a fixed address into offsets 2 and 4 of the entity in a0.
- `reset_entity_and_lookup_position`: Clears the word at offset 26, the byte at offset 1, and the word at offset 46 of a0.
- `initialize_or_copy_entity`: Checks a word at offset 54 of the structure in a1 and bit 7 of byte 0; if both conditions pass, resets multiple fields (ASCII zeros at offsets 38-43, counters, flags) and decrements the word at offset 54, then loads a value from a global table via a subroutine call and stores it at offset 4.
- `update_entity_state_machine`: Processes entity state based on type at offset 34, dispatching event callbacks via a jump table, decrementing timers at offsets 46 and 30, managing a flag at offset 35 with direction bit from offset 0, and computing movement targets using coordinate lookups when flags at offsets 24 and 25 are clear.
- `frag_moveq_cmpi_ble_jsr_rts`: Short code fragment that loads 4 into d7, then compares a fixed memory address with 3, then branches if the comparison was less or equal, then loads 2 into d7, then loads 0 into d0, then loads 0 into d1, then loads 1 into d2, then loads 0 into d3, then calls another routine, then returns.
- `frag_move_subi_bne_tst_moveq_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then subtracts 36 from d1, then branches if the last result was not zero, then subtracts 36 from d1, then tests the memory at an offset from a0, then branches if the last result was not zero, then loads 43 into d2, then jumps to another point in the code.
- `frag_addq_moveq_move_bsr_rts`: Short code fragment that adds 8 to d0, then loads 44 into d2, then loads 0 into d3, then copies the memory at an offset from a0 to d3, then copies the memory at an offset from a0 to d4, then calls another routine, then returns.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_move_subi_bne_tst_moveq_bra_2`: Short code fragment that copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then subtracts 36 from d1, then branches if the last result was not zero, then subtracts 36 from d1, then tests the memory at an offset from a0, then branches if the last result was not zero, then loads 41 into d2, then jumps to another point in the code.
- `frag_addq_moveq_add_move_bsr_sf_rts`: Short code fragment that adds 8 to d0, then loads 42 into d2, then loads 0 into d3, then adds d7 to d2, then copies the memory at an offset from a0 to d3, then copies the memory at an offset from a0 to d4, then calls another routine, then copies 242 to the memory at an offset from a1, then clears the memory at an offset from a1, then returns.
- `compute_offset_and_type`: Reads a word at offset 2 of the structure in a0 into d0 and a word at offset 4 into d1, then subtracts 36 from d1.
- `frag_addq_moveq_move_bsr_dbra_rts`: Short code fragment that adds 8 to d0, then loads 36 into d2, then loads 0 into d3, then copies the memory at an offset from a0 to d3, then copies the memory at an offset from a0 to d4, then loads 4 into d7, then calls another routine, then adds 1 to d2, then loops back while counting down d7, then returns.
- `clamp_difference_to_range`: Subtracts a global variable from the word at offset 2 of the structure in a0 and compares the result against 160.
- `find_matching_table_entry`: Scans a global table of 12-byte entries, checking each entry's type word at offset 0 for a valid non-negative value and type at most 2.
- `frag_lea_bra_2`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `tiny_move_moveq_rts`: Small routine of 3 instructions that copies d5 to d7, then loads 255 into d0, then returns.
- `decrement_timer_and_allocate_entry`: Adjusts d2 based on a global difficulty value (mapping 1 to 12, 2 to 13, or 7 to 14 when above threshold), then decrements the word at offset 28 of the structure in a0 by 1 or 2 depending on that same global.
- `initialize_table_entry_fields`: Searches a global table of 12-byte entries for one whose type word at offset 0 is zero or negative.
- `check_state_lookup_offset_collide`: Tests the byte at offset 37 of the entity in a0; if zero it returns.
- `process_sprite_descriptor_list`: Initializes the blitter with two setup calls, then iterates over a linked list of 12-byte entries pointed to by a global pointer.
- `load_sprite_pattern_data`: Loops 6 times, each iteration calling a subroutine four times with column offsets 6, 12, 22, and 29 to copy sprite data from a table pointed to by a1 into a buffer.
- `xor_sprite_data_into_buffer`: Computes a destination pointer from d0 and d1 using a row stride of 220 bytes into a global buffer.
- `copy_sprite_data_to_buffer`: Computes a destination pointer from d0 and d1 using a row stride of 220 bytes into the same global buffer as R5.
- `initialize_and_update_display_state`: Reads coordinates from offsets 38 and 42 of a0, constructs display values using a global counter divided by 3, then searches a table of 7 entries comparing against the x-coordinate to find a matching slot.
- `copy_pixel_block_quads`: Copies pixel data from a source bitmap pointed to by a0 into a destination buffer at a1, processing d6 blocks of d1 rows each.
- `transform_word_block_rows`: Iterates over rows controlled by d6, computing a row stride based on a value shifted from d0 and a global flag at a fixed address.
- `frag_movem_moveq_roxr_roxl_dbra_move_rt`: Short code fragment that saves registers on the stack, then loads 15 into d7, then rotates d5 right through the extend flag by 1, then rotates d0 left through the extend flag by 1, then loops back while counting down d7, then copies d0 to d5, then restores saved registers from the stack, then returns.
- `handle_vblank_interrupt`: Interrupt handler that checks two global words for specific values, optionally clears a 16-entry table at a fixed address, calls a joystick routine via a chip-memory pointer, decrements a frame counter with rollover from seconds to minutes, updates sub-frame timers with wraparound at 59 and 9, reads the INTREQ register at custom base plus 11, writes 32 to VBIWAIT at custom base plus 156, and returns with rte.
- `rotate_word_array_and_copy`: Toggles a global byte and if it becomes nonzero, rotates five 16-bit words at a global array left by one position (saving the first word and wrapping it to the end), then copies those five words into a second table at stride 4 bytes starting at offset 2.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `read_flagged_word_table`: Reads a 16-bit word from a global table indexed by d1 shifted right by 4 and doubled; if the sign bit is set, clears it with an AND of the low 15 bits and sets d4 to 1 as a flag, otherwise leaves d4 at 0.
- `read_flagged_word_table_b`: Reads a 16-bit word from a different global table indexed by d1 shifted right by 4 and doubled; if the sign bit is set, masks off the high bit and sets d4 to 1 as a flag, otherwise leaves d4 at 0.
- `compare_two_table_values`: Calls a table-reading subroutine with d0 set to 1 and d1 from d6, then tests the returned word in d2.
- `initialize_map_tile_entries_2`: Iterates over a 12-by-120 grid of word entries read from a source table, extracting tile type bits masked with 15872 and shifting right by 9.
- `initialize_map_tile_entries`: Iterates over a 12-by-120 grid of word entries read from a source table, extracting tile type bits masked with 15872 and shifting right by 9 to get an index into a pointer table.
- `initialize_map_tile_entry`: Stores -1 at offset 0, d2 at offset 14, d0 at offset 2, d1 at offset 6, and clears offset 18 of the structure in a1.
- `compute_crc32_checksum`: Computes a CRC-32 over a seed value loaded from a global variable, iterating (input minus 1) times with left shifts and conditional XOR against the polynomial constant; stores the final 32-bit result into a global variable and returns a 16-bit portion in d0.
- `frag_mulu_clr_swap_movem_rts`: Short code fragment that multiplies d0 by d5 (unsigned), then clears d0, then swaps the halves of d0, then restores saved registers from the stack, then returns.
- `validate_grid_coordinates`: Takes grid coordinates from d0, d1, d2, d3 and validates them against boundary constants (208 decimal for one axis, 368 for another); if all bounds are satisfied it packs the validated row and column into d7 and d2 and returns zero in d7 as a success flag, otherwise it returns negative one.
- `add_bcd_counter_value`: Adds a 32-bit value from d0 to a five-digit BCD counter stored across bytes at offsets 38 through 42 of a global structure, then propagates carries digit by digit: each byte exceeding 9 decimal is reduced by 10 and the next higher digit is incremented.
- `update_scroll_offset_table`: Tests a global flag byte; if nonzero, calls a routine twice with two different entity pointers, then checks the low two bits of a global word and decrements a countdown variable at offset 14 of that global.
- `frag_cmp_blt_subi_neg_add_clr_move_dbra`: Short code fragment that compares d0 with 144, then branches if the comparison was less, then subtracts 144 from d0, then negates d0, then adds d1 to d0, then clears the memory at a0 (advancing a0) (2 times in a row), then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then jumps to another point in the code.
- `frag_cmp_blt_subi_neg_add_move_dbra_clr`: Short code fragment that compares d0 with 16, then branches if the comparison was less, then subtracts 16 from d0, then negates d0, then adds d1 to d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then clears the memory at a0 (advancing a0) (2 times in a row), then jumps to another point in the code.
- `clear_buffer_and_blit_rows`: Clears seven longwords at the address in a0, then loads a word from a global variable into d0 and calls a blitter subroutine twelve times in a loop.
- `frag_addi_dbra_bsr_rts`: Short code fragment that adds 16 to d1, then loops back while counting down d7, then calls another routine, then returns.
- `check_entity_spawn_distance`: Tests that byte 37 of the entity structure in a1 is nonzero and word 46 is not positive, then reads a 16-bit value from a global table indexed by word 2 of the entity shifted right by four and doubled.
- `blit_sprite_rows_to_screen`: Checks a global flag, computes source and destination addresses using chip memory base and a row stride, then performs five sequential blit operations by setting BLTCON0 control word, BLTAPTH, BLTBPTH, BLTDPTH, and BLTSIZE registers at custom base plus 64 through 92.
- `blit_sprite_rows_via_blt`: Uses the Amiga blitter to copy sprite data from chip memory to a destination buffer; it computes BLTCON0 control word based on width parameters in d3, sets source and destination pointers through BLTAPTH and BLTDPTH, writes BLTSIZE, waits for bit 6 of DMACONR to clear between each of four sub-blocks per row, and loops over 16 rows via dbra.
- `store_status_and_dispatch`: Stores d0, d6, fields at offsets 38 and 42 of the structure in a5, and three consecutive bytes from d1 into global variables, then writes a space constant.
- `frag_ori_tst_ble_move_bra`: Short code fragment that merges 238 into d1, then merges 210 into d1, then merges 98 into d1, then merges 136 into d1, then tests the memory at an offset from a5, then branches if the comparison was less or equal, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 21061 to a fixed memory address, then jumps to another point in the code.
- `frag_move_cmp_blt_bra`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 12336 to a fixed memory address, then copies the memory at an offset from a5 to d0, then compares d0 with 99, then branches if the comparison was less, then copies 14649 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_blt_addq_subi_bra`: Short code fragment that compares d0 with 10, then branches if the comparison was less, then adds 1 to a fixed memory address, then subtracts 10 from d0, then jumps to another point in the code.
- `frag_add_bra`: Short code fragment that adds d0 to a fixed memory address, then jumps to another point in the code.
- `format_status_display_fields`: Reads a word from offset 50 of the structure in a5, doubles it, adds an ASCII offset, and stores bytes at two global addresses.
- `frag_subq_tst_bne_moveq_bra`: Short code fragment that subtracts 1 from d0, then tests d0, then branches if the last result was not zero, then loads 3 into d5, then jumps to another point in the code.
- `format_number_as_ascii_digits`: Initializes several global display words with fixed constants, then converts a 16-bit value from offset 28 of the structure in a5 into ASCII digits by repeatedly subtracting 100 and 10, incrementing digit characters stored at consecutive global addresses.
- `frag_move_cmp_blt_addi_subi_bra`: Short code fragment that copies 32 to a fixed memory address, then compares d0 with 10, then branches if the comparison was less, then adds 256 to d1, then subtracts 10 from d0, then jumps to another point in the code.
- `configure_blitter_shot_display`: Adds d0 to d1 and stores the sum into a global word, then sets up and invokes a blit pipeline sequence with parameters from a local table.
- `deinterleave_chunky_bitmap_data`: Sets up the blitter via a subroutine call, then deinterleaves a source bitmap at a fixed address into a destination buffer.
- `update_scroll_position_and_blit_2`: Saves four input register values into consecutive global word variables, clears two scroll-position globals, loads boundary parameters from a local table and calls another routine.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `switch_scene_graphics_layout`: Tests a global word at a fixed address against 3; if greater it selects one sprite descriptor address and sets a state variable to 2, otherwise it selects another address and sets the state to 1.
- `copy_sprite_data_and_display_messages`: Calls a text-display routine with a message string, then copies sprite data from a global structure into two separate destination buffers (at offsets a fixed address and a fixed address) using loops of 85 iterations each, copying eight longwords per iteration at fixed source strides.
- `parse_ilbm_chunk`: Parses IFF ILBM chunks, handling CAMG palette data, BMHD header info (dimensions and bytes-per-row), and BODY pixel data by decoding run-length-encoded scanlines into a row-pointer table at global address 1817A before calling another routine to apply bitmasks.
- `apply_bitmask_to_word_blocks`: Copies 40 longs from a source buffer to a local array, then for each of nine groups of four longs applies up to ten 32-bit bitmask patterns: each pattern is ANDed or NOT-ANDed with the data words according to control bits in d4, and the result is ORed into the destination at offsets 0, 40, 80, and 120 based on a selector byte.
- `select_valid_ilbm_entry`: Clears a global pointer, then checks a global flag; if nonzero, computes an offset into a table using a global index multiplied by 15 and tests three bytes at that location.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 15 into d0, then copies a1 to the memory at a0 (advancing a0), then adds 2 to a1, then loops back while counting down d0, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 3999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then clears a fixed memory address (2 times in a row), then returns.
- `frag_movem_moveq_move_cmp_beq_bsr_bra`: Short code fragment that saves registers on the stack, then loads 0 into d0, then copies the memory at a2 (advancing a2) to d0, then compares d0 with 126, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `handle_keycode_dispatch`: Compares the keycode in d0 against two values; if it matches the first, branches elsewhere, otherwise if it does not match the second, branches to a different handler.
- `copy_bytes_to_chip_memory`: Copies 8 bytes from a source table at stride 192 into chip memory at base address a fixed address with destination stride 80, using an index from a global variable scaled by 640 as an additional offset.
- `copy_nibble_pattern_data`: Copies 6 bytes from a nibble lookup table to a buffer in reverse order, extracting each 4-bit nibble from d0 by masking the low bits and shifting right by 4 each iteration, then calls another routine before restoring registers.
- `frag_movem_lea_moveq_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads 7 into d2, then jumps to another point in the code.
- `poll_joystick_handle_disk_swap`: Configures both CIA data-direction registers, polls the joystick port in a nested delay loop until fire button bit 5 is pressed or the loops expire, then calls an input routine and dispatches on its return value.
- `decode_huffman_bitstream`: Copies 256 longwords from the stack into a global table, reverses the last portion of a source buffer into a destination area offset by 64 bytes, then decodes a Huffman-coded bitstream using two lookup tables (one at the base of the global table and one 512 bytes past it).
- `process_command_table_entries`: Computes a rolling hash over a null-terminated string at a global pointer, searches a command table for a matching four-character tag, and on match copies word-sized data into a destination buffer.
- `advance_disk_track_position`: Takes a track position in d0, returns 4 if it exceeds 1760.
- `decode_disk_sector_data`: Configures the floppy disk controller DMA for raw sector reading with sync word 17545, waits for data interrupts, then scans up to ten thousand times through the DMA buffer for valid sector headers.
- `step_motor_to_target_position`: Compares the value in d6 against 165 and returns early if it exceeds that threshold, otherwise drives a stepper motor through CIAB port B by toggling bits 0, 1, and 2 while comparing the halved d6 value against a global step counter.
- `toggle_ciab_port_b_bits`: Stores a byte value into a global variable, then reads a word from another global and computes its negation plus offsets.
- `frag_sf_move_addq_lea_bset_bclr_rts`: Short code fragment that clears a fixed memory address, then copies a location in the code to d0, then adds 3 to d0, then loads the address of a fixed memory address into a5, then sets bit d0 of the memory at a5, then sets bit 7 of the memory at a5, then clears bit d0 of the memory at a5, then returns.
- `frag_move_sf_rts`: Short code fragment that copies 140 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_tst_bne_beq_subq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `wait_for_fire_button_release`: Sets d7 to 85 as a loop counter and sets bit 1 of CIAB port B. It repeatedly checks bit 4 of CIAA port A (the fire button); while held, it toggles bits 0 and 1 on CIAB port B in a pulsing pattern with a delay of 2000 iterations per pulse, decrementing d7 each cycle.
- `calculate_string_hash`: Calculates a value by iterating through a null-terminated string to determine its length, then performs a series of multiplications and additions involving the length and the ASCII values of the characters, finally returning the result in d0.
- `initialize_chipset_and_probe_ram`: Writes a value to a global variable, sets custom register at offset 154 to enable interrupts with bit 15 and bits 5-6, then tests bit 6 of the CIAA PRA register.
- `frag_move_bra_6`: Short code fragment that copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 0 into d1, then returns.
- `reset_disk_and_audio_state`: Calls a motor routine, stores 255 into two global bytes via separate calls, loads a word from a global into d6, and calls another routine.
- `frag_move_tst_sf_rts`: Short code fragment that copies 2 to the memory at an offset from a6, then copies 16384 to the memory at an offset from a6, then copies 16 to the memory at an offset from a6, then tests a fixed memory address, then clears a fixed memory address, then copies 32784 to the memory at an offset from a6, then returns.
- `configure_cia_timer_interrupts`: Disables custom interrupts by writing to INTENA, then installs a new interrupt handler address from a global variable into the vector table at offset 104.
- `handle_keyboard_interrupt`: Checks bit 3 of the CIAA interrupt control register at a fixed address; if set, reads the serial data register at a fixed address, inverts it, writes 87 to the CIAA control register, clears the serial data register, calls two subroutines with the inverted value, then waits until bit 3 clears.
- `set_bit_in_byte_table`: Loads a table address into a0, rotates d0 right by 1 bit, then extracts two fields: bits 0-6 are masked into d1 as an index and bits 0-2 are masked into d2 as a bit position.
- `frag_bclr_rts`: Short code fragment that clears bit d2 of an indexed entry from a0, then returns.
- `frag_ror_bmi_lea_andi_move_rts`: Short code fragment that rotates d0 right by 1, then branches if the last result was negative, then loads the address of a fixed memory address into a0, then masks d0 with 127, then copies an indexed entry from a0 to a fixed memory address, then returns.
- `initialize_coppper_and_audio`: Writes a sequence of 16-bit values to a memory buffer at a fixed address, loads its address into the COP1LCH register and triggers COPJMP1.
- `unpack_nibble_tables_to_memory`: Saves all data and address registers to a global area starting at a fixed address, then loads three PC-relative table addresses.
- `unpack_nibble_data_to_words`: Extracts nibbles from a word in d0 and uses them as offsets into a source table at a2.
- `copy_strided_data_blocks`: Loops 200 times in the outer loop, copying data from source blocks pointed to by a0 into destination structures at a2.
- `copy_sparse_data_to_structs`: Initializes d6 to 199 as an outer counter and d7 to 7 as an inner counter.
- `copy_quadruple_data_blocks`: Sets d6 to 199 for an outer loop of 200 iterations.
- `frag_lea_moveq_move_addq_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `frag_lea_moveq_clr_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d7, then clears the memory at an offset from a0, then adds 4 to a0, then loops back while counting down d7, then returns.
- `frag_lea_moveq_move_addq_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 15 into d7, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then adds 4 to a0, then loops back while counting down d7, then returns.
- `search_chip_memory_pattern`: Scans chip memory starting at a fixed address for a specific 4-byte pattern: 24, 252, 60, 248.
- `read_joystick_direction_buttons`: Reads JOY1DAT and JOY0DAT to extract directional and button states for two joysticks.
- `blit_queued_display_list_entries`: Walks a linked list of display-list nodes starting from the current pointer at offset 16 of a global structure, and for each node sets up blitter registers (BLTAPTH, BLTDPTH, BLTSIZE, BLTAMOD, BLTDMOD) to copy data, waiting for the blitter to be idle via DMACONR before each transfer.
- `frag_move_movem_rts`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then restores saved registers from the stack, then returns.
- `copy_sprite_data_blocks`: Takes an index in d0, subtracts 2, and if non-negative uses it to select a count from a lookup table indexed by that value.
- `iterate_grid_cells_for_collisions`: Iterates over grid cells by walking a linked structure from the entity in a5, computing screen-space coordinates for each cell and checking whether they fall within a horizontal range of 0 to 337 decimal.
- `update_scroll_position_and_blit`: Reads a scroll offset from a global and compares its upper nibble against a stored value in a structure at offset 20.
- `blit_tile_map_rows_via_blitter`: Takes a tile index in d0, shifts it right by 4 and doubles it to compute an offset into a source table and a destination structure.
- `wait_vertical_blank_and_store_positions`: Polls the VPOSR register in a loop until the upper byte is at or below 305 (vertical blank period).
- `allocate_blit_region_and_copy_block`: Computes a packed size from the bit-field in d0 (upper bits for width, lower 6 bits for height), advances a pointer at offset 8 of a global structure by the resulting byte count, and checks whether it exceeds a limit derived from offset 4 plus 28000.
- `configure_blt_for_sprite_display`: Sets up Amiga blitter DMA channels by writing path, modulo, size, and control registers at offsets 64 through 102 of the custom chip base.
- `store_sprite_frame_pointers_2`: Contains twelve consecutive ori.b instructions that OR immediate values into d1, forming a lookup or dispatch table of encoded byte constants, then branches to another address.
- `store_sprite_frame_pointers`: Repeatedly checks bit 6 of the flags byte at offset 2 in the structure pointed to by a6, and when clear stores a value from a lookup table indexed by d1 into offset 64, then saves registers a0, a1, a2 and d0 into offsets 80, 76, 72, 84 and 88 of that structure while advancing a1 by a3 and a2 by d2.
- `frag_btst_bne_move_adda_rts`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero, then copies a location in the code to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then copies a2 to the memory at an offset from a6 (2 times in a row), then copies d0 to the memory at an offset from a6, then adds d2 to a2, then returns.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies the memory at an offset from a0 to a0, then copies 11539 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `fill_character_cells_from_font_data`: Computes a destination address from a row index in d1 multiplied by 220 plus an offset in d0 added to a base pointer.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `invoke_blit_pipeline_sequence`: Loads a base address from a global pointer table indexed by a right-shifted constant, then calls three sub-routines in sequence.
- `expand_bitplane_data_with_masking`: Sets two global flag bytes based on bits 0 and 1 of d6, then loops over a source byte list in a0.
- `frag_movea_lsl_adda_rts`: Short code fragment that copies the top of the stack to a1, then shifts d5 left by 3, then adds d5 to a1, then returns.
- `blit_large_display_blocks_from_buffer`: Reads a base pointer from a global table and adds 4 to get the blitter destination.
- `set_bitmasks_across_display_rows`: Decrements a counter in d3 and exits if negative.
- `frag_neg_addi_lsl_or_lea_dbra_rts`: Short code fragment that negates d4, then adds 16 to d4, then shifts d0 left by d4, then merges d0 into the memory at an offset from a4 (3 times in a row), then merges d0 into the memory at a4 (advancing a4), then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d3, then returns.
- `copy_sprite_tile_data_grid`: Copies 16-bit words from a source buffer pointed to by a0 into a destination structure in a3 using a nested loop driven by d3 and d2, writing at offsets 0, 44, 88, and 132 within each row.
- `adjust_table_entries_to_targets`: Loops 32 times over a table of four-byte entries starting at a global address, comparing each entry's word at offset 2 against successive words read from the pointer in a0.
- `frag_addi_move_andi_cmp_beq_bhi_subi_br`: Short code fragment that adds 256 to d0, then copies d0 to d2, then copies d1 to d3, then masks d2 with 240, then masks d3 with 240, then compares d3 with d2, then branches if the last result was zero, then branches if the comparison was higher (unsigned), then subtracts 16 from d0, then jumps to another point in the code.
- `frag_addi_move_andi_cmp_beq_bhi_subi_br_2`: Short code fragment that adds 16 to d0, then copies d0 to d2, then copies d1 to d3, then masks d2 with 15, then masks d3 with 15, then compares d3 with d2, then branches if the last result was zero, then branches if the comparison was higher (unsigned), then subtracts 1 from d0, then jumps to another point in the code.
- `increment_and_compare_table_entries`: Increments a word in d0 by 1, stores it at offset 2 of the structure pointed to by a1, advances a1 by 4, and loops via dbra.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 1920 to the memory at an offset from a6, then copies an address to a fixed memory address, then copies 34688 to the memory at an offset from a6, then returns.
- `frag_lsl_movem_lea_movea_adda_bsr_rts`: Short code fragment that shifts d7 left by 2, then saves registers on the stack, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then adds 1024 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bra_move_rte`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then jumps to another point in the code, then copies 1920 to the memory at an offset from a6, then restores saved registers from the stack, then returns from the exception.
- `frag_cmp_bhi_beq_moveq_bra`: Short code fragment that compares d0 with 1, then branches if the comparison was higher (unsigned), then branches if the last result was zero, then loads 0 into d5, then loads 16 into d6, then jumps to another point in the code.
- `set_audio_volume_pair`: Computes two volume values from the word in d1: subtracts d1 from 32 to get one value, and adds 32 to d1 to get the other.
- `configure_audio_channel_frequencies`: Selects between two sets of audio parameters based on d0: when zero it sets INTENA to 384, otherwise to 1536.
- `load_and_parse_chunk_data`: Disables custom interrupts by writing 1920 to INTENA, stores two input words from d0 and d2 into global variables, clears a flag byte, then branches on whether d0 is 0, 1, or greater.
- `parse_vhdr_body_chunk`: Scans a data buffer pointed to by a0 for a chunk tagged VHDR, then for a chunk tagged BODY. When the VHDR chunk has a zero field at offset 4, it reads a value from offset 8 of that chunk and computes a timing constant by dividing an address by the word at offset 16 of the VHDR chunk.
- `frag_lsl_adda_move_suba_rts`: Short code fragment that shifts d7 left by 4, then adds d7 to a6, then copies d1 to the memory at an offset from a6, then copies d2 to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then subtracts d7 from a6, then returns.
- `iterate_grid_cells_with_callback`: Computes a base address from a global pointer indexed by a word shifted left 4 bits, then resolves a starting cell coordinate from packed fields in d0 using nibble offsets and a multiplier of 220 to index into a data structure.
- `rotate_left_and_call_subroutine_loop`: Loops d1 times, calling a routine via a2 each iteration while rotating d2 and d3 left.
- `rotate_and_call_handler_loop`: Compares the two 16-bit halves of d1, selects the larger as the loop count in d7 and initializes a working accumulator in d4 from half that value.
- `rotate_right_and_call_subroutine_loop`: Loops d1 times, calling a routine via a2 each iteration while rotating d2 and d3 right.
- `frag_and_rts`: Short code fragment that masks the memory at a1 (advancing a1) with d2, then masks the memory at an offset from a1 with d2 (3 times in a row), then returns.
- `frag_or_and_rts`: Short code fragment that merges d3 into the memory at a1 (advancing a1), then masks the memory at an offset from a1 with d2 (3 times in a row), then returns.
- `frag_and_or_rts`: Short code fragment that masks the memory at a1 (advancing a1) with d2, then merges d3 into the memory at an offset from a1, then masks the memory at an offset from a1 with d2 (2 times in a row), then returns.
- `frag_or_and_rts_2`: Short code fragment that merges d3 into the memory at a1 (advancing a1), then merges d3 into the memory at an offset from a1, then masks the memory at an offset from a1 with d2 (2 times in a row), then returns.
- `frag_and_or_rts_2`: Short code fragment that masks the memory at a1 (advancing a1) with d2, then masks the memory at an offset from a1 with d2, then merges d3 into the memory at an offset from a1, then masks the memory at an offset from a1 with d2, then returns.
- `frag_or_and_rts_3`: Short code fragment that merges d3 into the memory at a1 (advancing a1), then masks the memory at an offset from a1 with d2, then merges d3 into the memory at an offset from a1, then masks the memory at an offset from a1 with d2, then returns.
- `frag_and_or_rts_3`: Short code fragment that masks the memory at a1 (advancing a1) with d2, then merges d3 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d2, then returns.
- `frag_or_and_rts_4`: Short code fragment that merges d3 into the memory at a1 (advancing a1), then merges d3 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d2, then returns.
- `frag_and_or_rts_4`: Short code fragment that masks the memory at a1 (advancing a1) with d2, then masks the memory at an offset from a1 with d2 (2 times in a row), then merges d3 into the memory at an offset from a1, then returns.
- `frag_or_and_rts_5`: Short code fragment that merges d3 into the memory at a1 (advancing a1), then masks the memory at an offset from a1 with d2 (2 times in a row), then merges d3 into the memory at an offset from a1, then returns.
- `transform_coordinates_and_call_handler`: Saves all registers, reads two signed byte values from a PC-relative table indexed by d7 doubled, sign-extends them, multiplies each by d4, and shifts right by 8 to produce scaled offsets.

### E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:loader

- `load_dos_and_boot_file`: Opens dos.library, reads a filename from a buffer skipping leading spaces, opens and reads the file named 'e-swat' (1005 decimal bytes) into memory, then loads a second file into chip RAM at address a fixed address.
- `relocate_stack_frame_and_jump`: Reads a return address from offset 32 of the structure in a0, overwrites that slot with two RTI instructions, then copies d0 bytes between the old and new locations in forward or reverse order depending on their relative addresses.

### E-Swat - Cyber Police (1990)(U. S. Gold)(Disk 1 of 2)[cr Angels - Defjam].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (nop, nop) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_addq_rts`: Small routine of 2 instructions that adds 6 to d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_lea_bsr_btst_bne_bra`: Short code fragment that saves registers on the stack, then copies 135 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_buffers_and_structures`: Clears a large memory area with zeros, fills another area with 65535, calls another routine in a loop, and then populates several fields in a structure using values from a table and a pointer in a6.
- `unpack_sprite_data_from_stream`: Clears 99 longwords below offset 400 of a0, then reads bytes from a global pointer and looks them up in a table at an absolute address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_3`: Returns the constant -1 in d0 to the caller without any other effect.
