# Game 4182 (knobelix (1990)(gameworld)(de)[cr defjam]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04182). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903894 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 21 raw-word lines |
| Functions named and described | pass, 34 of 34 named (0 author symbols), 34 of 34 described (11 by rule, 20 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 803 of 803 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 930 of 959 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1668 |
| code | 2696 |
| data | 49860 |
| padding | 774 |
| unused | 848896 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Knobelix (1990)(Gameworld)(De)[cr Defjam].adf:knobelix.exe | 1 | 27 | 1 |
| Knobelix (1990)(Gameworld)(De)[cr Defjam].adf:bootblock | 1 | 10 | 1 |
| logged disk load from Knobelix (1990)(Gameworld)(De)[cr Defjam].adf | 1 | 87 | 4 |
| logged disk load from Knobelix (1990)(Gameworld)(De)[cr Defjam].adf | 1 | 106 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 209 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 33 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 74 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 358 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 49 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- extended reference run ignored: it does not re-execute 391 of the 806 PCs the canonical run logged (87626 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 6 64 KB pages each with >= 29491 distinct PCs executed, 87049 of its 87626 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f100 ignored: it logged 87211 PCs the canonical run never executed (not a prefix of it)
- prefix run f50 ignored: it logged 87211 PCs the canonical run never executed (not a prefix of it)
- knobelix (1990)(gameworld)(de)[cr defjam]/Knobelix (1990)(Gameworld)(De)[cr Defjam].adf: 87 executed PCs whose RAM was overwritten before any snapshot match its bytes 444944-445232: recovered as a unit run at an address
- knobelix (1990)(gameworld)(de)[cr defjam]/Knobelix (1990)(Gameworld)(De)[cr Defjam].adf: 52 executed PCs whose RAM was overwritten before any snapshot match its bytes 456000-456352: recovered as a unit run at an address
- 650 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 8 first-run image unit(s) in 1 version group(s); 528 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- knobelix (1990)(gameworld)(de)[cr defjam]/Knobelix (1990)(Gameworld)(De)[cr Defjam].adf: 2 logged loads cover 0 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Knobelix (1990)(Gameworld)(De)[cr Defjam].adf:knobelix.exe

- `init_game_system`: Initializes system libraries and sets up global data structures by opening required libraries and performing several setup operations, then jumps to the main game loop.

### Knobelix (1990)(Gameworld)(De)[cr Defjam].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### logged disk load from Knobelix (1990)(Gameworld)(De)[cr Defjam].adf

- `frag_moveq_bra`: Short code fragment that loads 72 into d5, then loads 6 into d1, then jumps to another point in the code.
- `decode_rle_run_segment`: Reads bytes from a run-length encoded data stream pointed to by a1, shifting bits out of a 32-bit bit-buffer in d0 (refilling via pop_bit_and_shift_sprite when empty) to determine the segment type: a byte 101 signals an RLE repeat where the next two bytes give a count and fill value that are written repeatedly to the output buffer at a5, while other values indicate literal copy segments.
- `pop_bit_and_shift_sprite`: Pops a long from the stack into d0, stores its low byte as a word at the address in a5, sets the extend flag via a CCR move, then rotates d0 right by one bit.
- `shift_bits_with_refill_loop`: Loops a number of times given by d1 (counting down from d1 to zero), each iteration shifting d0 right by one bit; when d0 becomes zero it calls another routine to reload a new value into d0 and continues the loop.

### logged disk load from Knobelix (1990)(Gameworld)(De)[cr Defjam].adf

- `copy_block_and_decode_bits`: Copies a block of bytes from a source table at address a fixed address into a destination buffer starting at a global pointer, advancing both pointers until the destination reaches an offset computed as that pointer plus 11432.
- `frag_ori`: Short code fragment that merges 0 into d0 (3 times in a row), then does the same 3 steps again, then merges 0 into d0.
- `is_data_table_region`: Contains sixteen no-op words that decode as ori.b #0 to d0, which change nothing; this range is a data table referenced by address rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lsr_bne_bsr_bcs`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_chipset_clear_chip_ram`: Swaps 3268 longwords between chip RAM at address a fixed address and a code area, saves custom register states, disables all interrupts and DMA, then zeroes two large chip-RAM regions (at a fixed address and a fixed address).
- `is_data_table_region_2`: Consists of eighteen no-op words that decode as ori.b #0 to d0 and are not functional code; the region is a data table accessed by pointer, not executed as instructions.
- `advance_two_animation_frames`: Advances two independent animation state machines by decrementing each frame counter; when a counter reaches zero it advances an index (wrapping at 32 entries) and reloads the next delay from a table.
- `tick_and_dispatch_event`: Decrements a 16-bit counter at a global variable pointed to by a5; when it reaches zero, resets the counter to 1, reads an index from a global word, multiplies it by 2, and uses a nibble extracted from a table entry to jump through a dispatch table via jsr.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `store_pointer_by_type`: If d1 equals 1, stores the address held in an unaffiliated register into the memory location pointed to by a5; otherwise it returns without modifying anything.
- `shift_and_pack_word_arrays`: Shifts 48 forward-moving 4-byte entries downward through a table starting at offset 3042, then reads a signed index from a global variable, clamps it to zero if negative, and stores the result; it then shifts 48 entries backward through a second table starting at offset 3582, stores the same value, and advances the global index by 2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unpack_bitmapped_sprite_rows`: Reads 303 rows of 48 bytes each from chip memory at address a fixed address, shifting each byte right by one with the carry-in from the previous row's least-significant bit, and writes the result to a destination buffer starting at a fixed address; both source and destination advance by 49 bytes per row.
- `decompress_font_to_bitplanes`: Loops 11 times over rows of 40 characters each, reading a character code from the source in a1, subtracting 32, multiplying by 8 to index an 8-byte font glyph table, and writing each of the 8 glyph bytes into consecutive planar bitplane positions at offsets 96, 192, 288, 384, 480, 576, 672, and 0 within a chip memory buffer starting at a fixed address; then calls another routine to unpack the result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_table_with_pattern`: Performs nested loops to write the value 511 into a table, using a value loaded from a source pointer and performing bitwise operations on it.
- `initialize_chipset_with_divider_value`: Saves all data and address registers on the stack, stores d0 as a word at offset 576 of the structure in a0, copies it into d7, then calls an initialization routine with a pointer to offset 384 of that structure and the source buffer in a1; subsequently calls a division-series calculation routine with the same value in d0 before restoring all registers.
- `calculate_division_series`: Calculates the result of dividing values from one table by a value in a register and stores the results in a third table through a loop of 96 iterations.
- `accumulate_and_pack_word_data`: If a counter at offset 576 of the structure in a0 is zero, selects the buffer at offset 384 as input; otherwise decrements that counter and adds 96 words from the caller's buffer into the one at offset 192.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `initialize_four_data_structures`: Saves registers a0 through a3 on the stack, then makes four consecutive calls to an initialization routine, each time loading the address of a different source table into a0 before the call.
- `initialize_object_from_template`: Clears multiple byte fields at offsets 48 through 61, word fields at offsets 40, 42, and 44, and long fields at offsets 20, 24, and 28 of the structure in a0, then sets byte offset 58 to 1.
- `process_level_event_stream`: Iterates through a byte stream pointed to by offset 16 of the structure in a0, dispatching on tag bytes from decimal 128 to 135 to load sprite pointers, background data, and scroll parameters into fields of the main state structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d0, then copies 8192 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `dispatch_or_return_byte`: ORs the low byte of d0 with a constant value of 16 and returns the result; if the ORed value is zero it calls another routine three times and then calls it once more, returning its result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
