# Game 4182 (knobelix (1990)(gameworld)(de)[cr defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04182). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (911712 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 50 of 50 named (0 author symbols), 50 of 50 described (23 by rule, 21 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 808 of 808 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1115 of 1115 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5884 |
| code | 3848 |
| data | 52318 |
| padding | 766 |
| unused | 848896 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Knobelix (1990)(Gameworld)(De)[cr Defjam].adf:knobelix.exe | 1 | 27 | 1 |
| Knobelix (1990)(Gameworld)(De)[cr Defjam].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 156 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 334 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 588 | 15 |

## Cases handled

- extended reference run ignored: it does not re-execute 391 of the 806 PCs the canonical run logged (87626 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 6 64 KB pages each with >= 29491 distinct PCs executed, 87049 of its 87626 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f100 ignored: it logged 87211 PCs the canonical run never executed (not a prefix of it)
- prefix run f50 ignored: it logged 87211 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 144 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 293 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 357 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Knobelix (1990)(Gameworld)(De)[cr Defjam].adf:knobelix.exe

- `init_game_system`: Initializes system libraries and sets up global data structures by opening required libraries and performing several setup operations, then jumps to the main game loop.

### Knobelix (1990)(Gameworld)(De)[cr Defjam].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decompress_rle_bitstream_to_buffer`: Copies bytes from a source table into a working buffer, then decodes an RLE bitstream by reading variable-length codes through a bit-shifting routine and writing decoded bytes (looked up from the buffer at computed offsets) into a destination area pointed to by a global pointer offset by an address.
- `read_byte_and_set_carry`: Pops a longword from the stack pointed to by a0 into d0, copies the low byte into d7 and stores it as a word at a5, sets the entire condition code register to 16 (which clears all flags except the extend flag), then rotates d0 right through carry by one bit position and returns.
- `shift_bits_with_carry_loop`: Decrements a counter in d1, then loops shifting d0 right by one bit; when d0 becomes zero it calls another routine to refill d0 and adds the carry flag into d2 via addx before continuing the loop.
- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_display_and_wait_input`: Swaps chip memory mapping, disables all DMA and interrupts, clears chipset memory regions, builds a display data table from a source pattern, installs a copper list pointer, enables vertical blank and blitter interrupts, calls a subroutine via the interrupt vector, then waits for a joystick fire button before restoring the original configuration.
- `swap_chip_config_and_copy_block`: ORs a value from d1 with three constants and stores the results as words at offsets 150, 154, and 158 of the structure in a6, then calls another routine.
- `run_vblank_scroll_handler`: Saves all data and address registers, loads the custom chipset base into a6, then processes two independent scroll channels by indexing into word tables at offsets 0 and 32 of a structure in a0 using a byte offset from a global variable, adding the result to accumulated values at offsets 64 and 68.
- `advance_timer_and_dispatch_handler`: Checks bit 6 of CIAA_PRA; if set, decrements a countdown word at offset 4 of the structure in a5 and returns early when it is still nonzero.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `dispatch_sprite_command_handler`: A jump table dispatcher that branches on a command value in d1: one path extracts bits 8-15 of d1, shifts left by 6 to index into a table at offset 704, masks the low byte of d1 and calls another routine with it as input; other paths store d1 directly into offsets 0, 2, or 4 of the structure pointed to by a5.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `shift_and_pack_word_arrays`: Shifts 48 forward-moving 4-byte entries downward through a table starting at one address by copying each entry from two words ahead.
- `unpack_bitmapped_sprite_rows`: Reads 303 rows of 48 bytes each from chip memory at address a fixed address, shifting each byte right by one with the carry-in from the previous row's least-significant bit, and writes the result to a destination buffer starting at a fixed address.
- `decompress_font_to_bitplanes`: Loops 11 times over rows of 40 bytes each, reading a character code from the source in a1, subtracting 32, multiplying by 8 to index an 8-byte font glyph table, and writing each of the 8 glyph bytes into consecutive planar bitplane positions at offsets 96, 192, 288, 384, 480, 576, 672, and 0 within a chip memory buffer starting at address a fixed address.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then returns.
- `fill_table_with_pattern`: Performs nested loops to write the value 511 into a table, using a value loaded from a source pointer and performing bitwise operations on it.
- `initialize_chipset_with_divider_value`: Saves all data and address registers on the stack, copies d0 into a6 and a5, stores d0 as a word at offset 576 of the structure in a0, then calls a fill-table routine with a pointer to offset 384.
- `calculate_division_series`: Calculates the result of dividing values from one table by a value in a register and stores the results in a third table through a loop of 96 iterations.
- `accumulate_and_pack_word_data`: If a counter at offset 576 of the structure in a0 is zero, selects the buffer at offset 192 as input; otherwise decrements that counter and adds 96 words from the caller's buffer into the one at offset 192.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `initialize_four_data_structures`: Saves registers a0 through a3 on the stack, then makes four consecutive calls to a routine that initializes a data structure, each time loading the address of a different source table into register a0 before the call, and finally restores the saved registers and returns.
- `initialize_object_from_template`: Clears multiple byte fields at offsets 48 through 61, word fields at offsets 40, 42, and 44, and long fields at offsets 20, 24, and 28 of the structure in a0, then sets byte offset 58 to 1.
- `process_sprite_channel_commands`: Processes a command stream for a sprite channel structure pointed to by a0, handling opcode bytes 128 through 132 to load graphics data into chip memory via DMACON writes, set animation frame pointers, configure collision masks, and reset state.
- `frag_move_rts`: Short code fragment that copies 16384 to a fixed memory address, then copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 49152 to a fixed memory address, then copies 15 to a fixed memory address, then returns.
- `frag_move_lea_tst_bne_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_lea_eori_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then exclusive-ors 1 into the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `toggle_channel_active_flag`: Selects one of four channel entries from a pointer table using the low two bits of d0, then toggles the active flag at offset 61.
- `initialize_channel_from_template`: Checks a global gate byte at offset 5 of a control structure; if zero, selects one of four channel entries from a pointer table using bits 4-5 of d0 and verifies its active flag at offset 61 is clear.
- `process_pending_command_byte`: Clears byte offset 2 of a global control structure, then if byte offset 3 is nonzero copies it to offset 1 and clears offset 3.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d0, then copies 8192 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `manage_audio_channel_state`: Checks a global flag word and clears all four audio channel volume registers at offsets 160, 176, 192, and 208 of the custom chip when set, then manages a multi-phase state machine using byte fields in a local structure to control playback transitions.
