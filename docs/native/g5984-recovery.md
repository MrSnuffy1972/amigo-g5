# Game 5984 (Virus (1988)(Firebird)[cr QTX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05984). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (905632 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 71 of 71 named (0 author symbols), 71 of 71 described (18 by rule, 46 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 252 of 252 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 454656 bytes, 26 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1672 of 1672 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 16 |
| code | 4322 |
| data | 116772 |
| padding | 1674 |
| unused | 782848 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 117 | 2 |
| Virus (1988)(Firebird)[cr QTX].adf:virus | 2 | 25 | 2 |
| Virus (1988)(Firebird)[cr QTX].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 794 | 30 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 140 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 80 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| Virus (1988)(Firebird)[cr QTX].adf:virus#unpacked | 1 | 486 | 26 |

## Cases handled

- runtime segment an address: 32 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 113 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 72 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Virus (1988)(Firebird)[cr QTX]/Virus (1988)(Firebird)[cr QTX].adf:virus: crunched executable unpacked with ancient scan (BK: ByteKiller, 102176 -> 454656 bytes), 72 of 72 windows confirmed in reference RAM, loaded at an address: recovered as u8
- Virus (1988)(Firebird)[cr QTX]/Virus (1988)(Firebird)[cr QTX].adf:virus: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 454656 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Virus (1988)(Firebird)[cr QTX].adf:virus

- `init_hardware_and_copy_trapdoor`: Calls SuperState, sets up the stack pointer, disables all DMA and interrupts by writing 32767 to the interrupt-enable and DMA-control registers, then toggles bits on the CIA port B register.
- `frag_lea_move_subq_bne_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 25632 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.

### Virus (1988)(Firebird)[cr QTX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_globals_enable_dma`: Clears four 32-bit global variables to zero and writes a value of 15 to the DMA controller register to enable the DMA channels, then returns.
- `frag_tst_bne_subi_neg_asr_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then subtracts 8192 from d1, then negates d1, then shifts d1 right by 2, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `select_and_copy_sprite_data`: Looks up an entry in a pointer table indexed by d0, reads a type word at offset 2 of that entry, and checks it against four global type slots; if the type matches one slot, branches to a handler.
- `frag_movem_or_add_rts`: Short code fragment that copies several registers to or from memory, then merges the memory at an offset from a1 into d6, then adds a location in the code to d4, then copies several registers to or from memory, then restores saved registers from the stack, then returns.
- `frag_tst_bpl_btst_bne_move_add_movem_rt`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not negative, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to d4, then adds a location in the code to d4, then copies d4 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `frag_cmp_bgt_lea_bra`: Short code fragment that compares d1 with d2, then branches if the comparison was greater, then compares d1 with d3, then branches if the comparison was greater, then compares d1 with the memory at an offset from a0, then branches if the comparison was greater, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_cmp_bgt_lea_bra_2`: Short code fragment that compares d2 with d3, then branches if the comparison was greater, then compares d2 with the memory at an offset from a0, then branches if the comparison was greater, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_cmp_bgt_lea_bra_3`: Short code fragment that compares d3 with the memory at an offset from a0, then branches if the comparison was greater, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `initialize_audio_dma_channels`: Loads three PC-relative data addresses into a0 and corresponding Amiga audio DMA register bases (AUD0LCH, AUD1LCH, AUD2LCH) into a1, calling a subroutine after each pair to set up audio playback parameters.
- `update_dma_audio_playback`: Loops through audio playback entries pointed to by a0, updating position counters and length fields in the structure at a1, clamping position to 4095 when it exceeds that value.
- `write_bitmask_or_all_planes`: Validates d1 below 314 and d2 below 193, computes a destination pointer from a global bitmap base using d1 and d2 as coordinates, and selects a source pattern from a table at offset a fixed address indexed by d0.
- `apply_bitmask_or_all_planes`: Loops eight times, reading a byte from a1 and shifting it right by a negated amount from d1, then OR-ing the result into words at offsets 0, 7998, 15998, and 23998 from a0.
- `write_bitmask_mixed_planes_third`: Validates d1 below 314 and d2 below 193, computes a destination pointer from a global bitmap base using d1 and d2 as coordinates, and selects a source pattern from a table at offset a fixed address indexed by d0.
- `apply_bitmask_and_or_mixed_third`: Loops eight times reading a byte from a1, shifting right by a negated d1 value, then AND-ing the complement into offsets 0 and 7998 while OR-ing the shifted value into offset 15998 and AND-ing the complement into offset 23998.
- `write_bitmask_and_or_first_set`: Validates d1 below 314 and d2 below 193, computes a destination pointer from a global bitmap base using d1 and d2 as coordinates, and selects a source pattern from a table at offset a fixed address indexed by d0.
- `apply_bitmask_and_or_first_set`: Loops eight times, reading a byte from a1 and shifting right by a negated d1 value, then AND-ing the complement into offset 0 while OR-ing the shifted value into offsets 7998, 15998, and 23998.
- `write_bitmask_mixed_planes_fourth`: Validates d1 below 314 and d2 below 193, computes a destination pointer from a global bitmap base using d1 and d2 as coordinates, and selects a source pattern from a table at offset a fixed address indexed by d0.
- `apply_bitmask_and_or_mixed_fourth`: Loops eight times reading a byte from a1, shifting right by a negated d1 value, then AND-ing the complement into offset 0, OR-ing the value into offsets 7998 and 15998, and AND-ing the complement into offset 23998.
- `write_bitmask_or_and_upper_planes`: Validates d1 below 314 and d2 below 193, computes a destination pointer from a global bitmap base using d1 and d2 as coordinates, and selects a source pattern from a table at offset a fixed address indexed by d0.
- `apply_bitmask_or_and_upper_planes`: Loops eight times, reading a byte from a1 and shifting right by a negated d1 value, then OR-ing the result into offsets 0 and 7998 while AND-ing the complement into offsets 15998 and 23998.
- `apply_bitmask_to_triple_planes`: Computes a pixel address from three coordinate registers using a stride of 40 bytes, then loops eight times reading a byte from a bitmask table at a fixed address and applies it to three parallel bitplane buffers offset by 8000 bytes each, AND-ing the complement into one plane and OR-ing the mask into another.
- `apply_bitmask_and_or_second_set`: Loops eight times reading a byte from a1, shifting right by a negated d1 value, then AND-ing the complement into offset 0 while OR-ing the value into offset 7998 and AND-ing the complement into offsets 15998 and 23998.
- `draw_bitmask_or_and_outer_planes`: After bounds-checking d1 and d2, computes a destination pointer from the bitmap base and a source pointer from a font table indexed by d0, then loops eight times reading mask bytes and OR-ing the shifted value into the first plane at offset 0 and the fourth plane at offset 23998 while AND-ing the complement into the two middle planes at offsets 7998 and 15998.
- `apply_bitmask_or_and_outer_planes`: Loops eight times, reading a byte from a1 and shifting right by a negated d1 value, then OR-ing the result into offsets 0 and 23998 while AND-ing the complement into offsets 7998 and 15998.
- `erase_bitmask_from_all_four_planes`: After bounds-checking d1 and d2, computes a destination pointer from the bitmap base and a source pointer from a font table indexed by d0, then loops eight times reading mask bytes, shifting by a bit offset from d1, AND-ing the complement into all four bitplane offsets (0, 7998, 15998, 23998) without OR-ing into any plane.
- `apply_bitmask_and_all_planes`: Loops eight times, reading a byte from a1 and shifting right by a negated d1 value, then AND-ing the complement into all four plane offsets at 0, 7998, 15998, and 23998.
- `draw_bitmask_or_first_clear_rest`: After bounds-checking d1 and d2, computes a destination pointer from the bitmap base and a source pointer from a font table indexed by d0, then loops eight times reading mask bytes and OR-ing the shifted value into only the first plane at offset 0 while AND-ing the complement into the three remaining planes at offsets 7998, 15998, and 23998.
- `apply_bitmask_or_first_and_rest`: Loops eight times reading a byte from a1, shifting right by a negated d1 value, then OR-ing the result into offset 0 while AND-ing the complement into offsets 7998, 15998, and 23998.
- `frag_tst_bne_move_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then copies 11796 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address, then copies 4 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `frag_jsr_tst_bne_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `install_interrupt_handlers`: Disables all interrupts via INTENA, installs vector handlers for traps and system exceptions, configures CIA interrupt control registers, clears pending interrupt requests, then enables VBI, raster, disk, and audio interrupts via INTENA before returning.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `handle_vbi_raster_interrupts`: Handles VBI and raster interrupts by reading JOY0DAT for mouse deltas, CIAA_PRA and POTGOR for button state, updating cumulative counters, optionally copying eight color registers from a pointer table, setting up blitter DMA parameters, and calling another routine.
- `handle_ciaa_keyboard_interrupt`: Handles CIAA interrupts: on bit 3, reads the keyboard serial data register, reinitializes timer and control registers, stores a computed value into a table entry and a global variable, then clears the interrupt request; on bit 2, disables timer autostop in the control register A and acknowledges the interrupt.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 128 to the memory at a1, then copies 128 to the memory at an offset from a1, then returns.
- `frag_movea_movem_move_andi_rts`: Short code fragment that copies an address to a1, then copies several registers to or from memory, then copies the memory at a1 to d2, then masks d2 with 3, then returns.
- `frag_move_andi_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_display_hardware`: Stores two chip memory addresses into global variables, populates two sprite definition tables by writing word pairs derived from those addresses with increments of 8000 in decimal, then programs Amiga display hardware registers including copper list address, bit-plane control, sprites zeroed via BPLCON0, and DMA control.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_chip_memory_block`: Loads the source address from chip memory at offset 140 in a0 and the destination at address 256 in a1, then loops 25632 times copying longwords from source to destination using post-increment on both pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_virus_game_module`: Opens the graphics library and loads a game module file into chip memory at address an address, then sets up the supervisor stack pointer to an address, restores all CPU registers from a saved context block at the start of the loaded module, and jumps to the module's entry point via a vector at offset 8 in the chip-resident jump table.

### Virus (1988)(Firebird)[cr QTX].adf:virus#unpacked

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `select_and_copy_sprite_data_2`: Looks up an entry in a pointer table using an index, compares a word at offset 2 of the entry against four global type identifiers, and if no match is found selects one of four global threshold values to compare against the same word.
- `frag_movem_or_add_rts_2`: Short code fragment that copies several registers to or from memory, then merges the memory at an offset from a1 into d6, then adds a location in the code to d4, then copies several registers to or from memory, then restores saved registers from the stack, then returns.
- `check_flag_and_load_word_with_offset`: Tests whether the word at offset 6 of the structure in a0 is non-negative; if so it tests bit 6 of that word and branches away if set, otherwise it loads the word at offset 8 into d4, adds a value from a table indexed by PC-relative addressing to d4, stores the result at offset 8 of the structure in a1, restores registers d1 through d7 and a0 through a1 from the stack, and returns.
- `compare_d1_against_three_thresholds`: Compares d1 against d2, then against d3, then against the word at offset 4 of the structure in a0, branching to different targets when each comparison is greater; if none are greater it loads a PC-relative address into a1 and branches unconditionally to another location.
- `frag_cmp_bgt_lea_bra_4`: Short code fragment that compares d2 with d3, then branches if the comparison was greater, then compares d2 with the memory at an offset from a0, then branches if the comparison was greater, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_cmp_bgt_lea_bra_5`: Short code fragment that compares d3 with the memory at an offset from a0, then branches if the comparison was greater, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `compute_dma_descriptor_fields`: Loads six 16-bit fields from offsets 8 through 21 of the structure in a0 into registers d1 through d5 and a2, then tests bit 4 of d3; if clear it branches to an alternate path.
- `load_descriptor_copy_fields_set_flag`: Loads the word at offset 6 of the structure in a0 into d6 and branches forward if it is zero.
- `frag_clr_move_rts`: Short code fragment that clears the memory at a0, then copies a2 to a fixed memory address, then returns.
- `copy_descriptor_words_and_enable_dma`: Copies a long and a word from a PC-relative table indexed by d3 into offsets 0 and 4 of the structure in a1, shifts d4 right by 8 bits, adds 124 to it, stores the result at offset 6 of the structure, then ORs a2 with 32768 and writes that value to DMACON to enable DMA channels, sets bit 15 of d3, and branches onward.
- `apply_bitmask_or_all_planes_2`: Loops a number of times controlled by d0, reading two bytes from the source pointer in a1 each iteration.
- `apply_bitmask_and_or_mixed_planes`: Loops eight times, reading two bytes from a1 per iteration.
- `apply_bitmask_and_or_first_plane`: Loops eight times, reading two bytes from a1 per iteration.
- `apply_bitmask_mixed_and_or_planes`: Loops eight times reading two bytes from a1.
- `apply_bitmask_or_and_first_two_planes`: Loops eight times reading two bytes from a1.
- `apply_bitmask_and_or_second_plane`: Loops eight times reading two bytes from a1.
- `apply_bitmask_or_and_outer_planes_2`: Loops eight times reading two bytes from a1.
- `apply_bitmask_and_all_planes_2`: Loops eight times, reading a byte from the source in a1 and shifting it right by a negated amount from d1, then AND-ing the complement into words at offsets 0, 7998, 15998, and 23998 from a0.
- `apply_bitmask_or_and_planes`: Loops eight times, reading a byte from the source in a1 and shifting it right by a negated amount from d1, then OR-ing the result into words at offsets 0 and 7998 while AND-ing the complement into offsets 15998 and 23998.
- `frag_clr_move_movem_rte`: Short code fragment that clears a fixed memory address, then copies 32864 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `handle_cia_a_keyboard_interrupt`: CIA-A interrupt handler for keyboard events.
- `frag_andi_clr_bra_2`: Short code fragment that masks d0 with 127, then clears an indexed entry from a0, then jumps to another point in the code.
- `handle_cia_interrupt_request`: Tests bit 1 of d0 and branches if clear.
- `set_handler_and_call_repeatedly`: Stores six different code addresses into a global variable at offset 4118 in sequence, calling another routine twice after each store.
- `frag_lea_movea_move_movem_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies 999 to d7, then copies several registers to or from memory (2 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
