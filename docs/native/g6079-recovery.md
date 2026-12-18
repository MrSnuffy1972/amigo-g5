# Game 6079 (blue boy (1992)(micromania)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06079). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902836 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 16 raw-word lines |
| Functions named and described | pass, 19 of 19 named (0 author symbols), 19 of 19 described (6 by rule, 12 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 215 of 216 (99.54%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 391 of 417 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 1612 |
| data | 2140 |
| padding | 12 |
| unused | 899072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Blue Boy (1992)(Micromania).adf:bootblock | 1 | 130 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 161 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 120 | 4 |

## Cases handled

- extended reference run ignored: it does not re-execute 117 of the 223 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 121188 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121188 PCs the canonical run never executed (not a prefix of it)
- 216 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 3 first-run image unit(s) in 1 version group(s); 724 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate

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

- `frag_movem_btst_beq_ori_jmp`: Short code fragment that saves registers on the stack, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then merges 0 into d0, then restores saved registers from the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_initialization_and_game_loop`: Calls several sub-routines to set up globals including a base address and a stride of 10240, then enters a main loop that increments a frame counter up to 2000 while calling multiple sub-routines each iteration.
- `run_main_game_loop`: Increments a global frame counter up to 2000, calling several sub-routines each iteration and reading a value from another routine.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `increment_counter_wrap_at_31`: Increments a global word variable and resets it to zero when it exceeds 31.
- `increment_counter_wrap_at_319`: Increments a global word variable and resets it to zero when it exceeds 319 (319).
- `increment_counter_wrap_at_399`: Increments a global word variable and resets it to zero when it exceeds 399.
- `increment_counter_wrap_at_417`: Increments a global word variable and resets it to zero when it exceeds 417 (417).
- `compare_byte_table_entries`: Iterates over a 9-row by 5-column table with stride 28, comparing each byte against a corresponding entry in a global array.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_keyboard_for_menu_input`: Checks a global flag; if it is zero, reads the CIAA keyboard serial data register, inverts and shifts right by one bit, then compares the result against constants 69 and 65 to branch on specific key codes.
- `reset_display_buffers_conditionally`: Increments a global counter that wraps at 14.
- `initialize_bitplane_pointers`: Loops four times writing a 32-bit address into consecutive 8-byte entries of a table starting at a fixed global location.
- `blit_repeated_rows_via_coprocessor`: Reads a repeat count from a global variable into d6, sets BltCon0 to 2544 and clears BltCon1 and BltAmod.
