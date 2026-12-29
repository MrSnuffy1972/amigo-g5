# Game 1268 (rotox (1990)(u. s. gold)[cr mayhem - inner city]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01268). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (970264 top-level bytes in 89 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 40 of 40 units identical (bytes and relocations), 224 raw-word lines |
| Functions named and described | pass, 486 of 486 named (0 author symbols), 486 of 486 described (156 by rule, 302 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 8975 of 8975 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1024 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 15007 of 15009 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 724204 |
| code | 58308 |
| data | 92293 |
| padding | 13027 |
| unused | 82432 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| TYPE | 2 | 434 | 15 |
| WM | 2 | 3 | 1 |
| Rotox (1990)(U. S. Gold)[cr Mayhem - Inner City].adf:rox1pb | 1 | 233 | 14 |
| Rotox (1990)(U. S. Gold)[cr Mayhem - Inner City].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2808 | 91 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4380 | 119 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 980 | 31 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2207 | 46 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 49 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 54 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 55 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 723 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 57 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 981 | 44 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 36 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 36 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 31 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1466 | 63 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 49 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 103 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 57 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 2 |
| Rotox (1990)(U. S. Gold)[cr Mayhem - Inner City].adf:oldstyle.fnt (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- rotox (1990)(u. s. gold)[cr mayhem - inner city]/Rotox (1990)(U. S. Gold)[cr Mayhem - Inner City].adf:maths.tab: high-entropy data file (7.63 bits/byte), classified as packed data
- runtime segment an address (play-k3r1s0): 1983 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 2442 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-long-keys): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 602 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 950 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 37 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 41 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 39 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 618 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 41 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 717 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 21 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 20 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 20 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 1017 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 37 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 91 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 23 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 27 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- rotox (1990)(u. s. gold)[cr mayhem - inner city]/Rotox (1990)(U. S. Gold)[cr Mayhem - Inner City].adf:maths.tab: looks code-like by opcode density but its bytes are proven data: UNITFIX: file maths.tab (12290 bytes) proven by fmtread table: fmtread fmtread-47 whole file proven: xprove mathtab: 2 segment(s) tile 12290 bytes exactly: sin w2> A=65536 N=16384 sin-f32 floor x4097; sqrt w4> S=131072 c=1 floor x1024
- rotox (1990)(u. s. gold)[cr mayhem - inner city]/Rotox (1990)(U. S. Gold)[cr Mayhem - Inner City].adf:oldstyle.fnt: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address (play-long-keys)): both forms recovered; writer: runtime segment an address (play-k3r1s0) +48F4, runtime segment an address (play-long-keys) +4, runtime segment an address (play-k3r1s0) +4
- self-modifying code at an address (4 bytes change between runtime segment an address (play-long-keys) and runtime segment an address (play-k3r1s0)): both forms recovered; writer: runtime segment an address (play-k3r1s0) +48F4, runtime segment an address (play-long-keys) +4, runtime segment an address (play-k3r1s0) +4
- self-modifying code at an address (41 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (45 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (37 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: runtime segment an address (play-k3r1s0) +3384, runtime segment an address (play-k3r1s0) +337C, runtime segment an address (play-k3r1s0) +3374, runtime segment an address (play-k3r1s0) +2952
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: runtime segment an address (play-k3r1s0) +3384, runtime segment an address (play-k3r1s0) +337C, runtime segment an address (play-k3r1s0) +3374, runtime segment an address (play-k3r1s0) +2952
- self-modifying code at an address (31 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (32 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-k3r1s0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-k3r1s0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 9 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 6 immediate, 1 jump target, 1 immediate+address, 1 displacement
- 1 never-loaded region(s), 1024 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### TYPE

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longs_then_call`: If the destination pointer is set, copies sixteen longwords from a fixed offset in a structure into it, then calls a routine through a pointer.
- `initialize_level_resources`: Allocates graphics resources for a level by calling an allocation function through a pointer with type code 232, using data from a table in a0 indexed by a level number and default fallback buffers.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_index_and_call_handler`: Computes a byte index by shifting a long value at offset 224 of the structure in a1 left by two bits and adding the long at offset 228, reads a byte from a table in a0 at that index into d2, then divides a pointer loaded from offset 928 of a4 by four.
- `compute_index_and_dispatch_event`: Computes a byte index by shifting a long at offset 220 of a structure left by 2 bits and adding the long at offset 224, reads a byte from that indexed position in another buffer, calls a handler function pointer with the value and parameters including 240, then compares the result to 72 or 78 to branch accordingly.
- `process_table_entries_and_allocate`: Increments a counter at offset 224 of the structure in a1, then loops while it does not exceed a byte value indexed from a table in a0.
- `initialize_bitmaps_and_counters`: Stores a value of 1 at offset 616 of the structure in a2, then repeatedly calls a routine via a5 with size 232 and source pointers from offsets 216, 220, and 148 of that structure.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `read_line_with_echo_check`: Checks a flag at offset 612 in the structure pointed to by a2; if zero, returns immediately.
- `read_input_until_newline`: Reads a character via a routine called through a5 with operation code 16 on a handle from offset 224 of the structure in a2.
- `free_multiple_resource_handles`: Checks two global pointers at offsets 604 and 608 in the structure pointed to by a2; if nonzero, loads each as an argument and calls a routine via a5 twice per pointer with operation code 12 on handles from offsets 244/252 and 248/256.

### WM

- `wait_while_flag_bit_set`: Busy-waits while a bit in a global flag is set, then returns.

### Rotox (1990)(U. S. Gold)[cr Mayhem - Inner City].adf:rox1pb

- `initialise_and_call_four_routines`: Program entry of 12 instructions that calls four unnamed routines in sequence.
- `install_handler_and_enable_interrupts`: Stores a handler address in a data slot and an interrupt vector field, writes the DMA and interrupt control registers, and sets a state global to a fixed value.
- `forbid_and_save_display_state`: Calls exec Forbid, then saves four state values from a structure and clears the DMA and interrupt enable registers with a clear-all mask.
- `restore_saved_state_and_permit`: Restores the four saved state values, rewrites the DMA and interrupt enable registers with them, and calls the exec Permit function.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `run_handlers_if_flag_then_clear`: If bit four of a state global is set, calls two unnamed routines, then clears bit fourteen of that global.
- `initialise_table_and_sprite_registers`: Stores fixed word values into data slots, clears sixteen sprite-register words, and performs further setup in a 32-instruction routine.
- `call_then_wait_for_status`: Calls one unnamed routine, then busy-waits while bit six of a global flag is set.
- `advance_pointer_and_accumulate`: Reads a byte at a pointer and adds it to then subtracts it from a global variable, then advances the pointer, wrapping to a fixed address when the next byte is zero.
- `program_blitter_and_advance_table`: Waits for the blitter to be idle, programs its source, destination, modulo, size and control registers with fixed values, then decrements a countdown and advances a table pointer when it reaches zero.
- `copy_eight_strided_bytes`: Selects a row in a table from a character-based index, then copies eight bytes from that row into a destination at a fixed stride.
- `decompress_bitstream_to_chip_buffer`: Disables interrupts by clearing bit 14 of the interrupt enable register, then reads a packed bitstream from a source table pointed to by a0 and decodes it into a chip-memory destination buffer starting at address 32544 (pointed to by a1).
- `shift_bit_array_right_by_count`: Shifts a multiword bit array right by a count held in a register, moving bits from one longword to the next with carry.

### Rotox (1990)(U. S. Gold)[cr Mayhem - Inner City].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_ori_andi_subi_addi_rts`: Short code fragment that merges 2 into d1, then masks d3 with 4, then subtracts 6 from d5, then adds 7 to d7, then returns.
- `process_audio_and_clear_registers`: Scans up to 128 bytes starting at offset 952 of the structure in a0 to find the first byte greater than zero, then computes an address from that index multiplied by 1024 plus 1084 added to the base.
- `decrement_audio_volumes_and_clear`: Loads d7 with 50, conditionally skips ahead if a computed value exceeds a global variable, then stores d7 into four word offsets (168, 184, 200, 216) of the structure in a6 and decrements d7 each iteration until it reaches zero.
- `dispatch_audio_channel_data`: Increments a frame counter in a global variable, resets it when it reaches a limit, then selects one of four audio channels by dividing the counter by 3 and extracting nibbles from a command byte.
- `process_display_object_command`: Processes a display object command structure pointed to by a6, extracting type nibbles from bytes at offsets 0 and 2 to look up graphics data from a table via a1 and a3, computing screen positions and dimensions into the structure fields.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `dispatch_object_command_handler`: Reads the command type from the low nibble of a word at offset 2 of the structure in a6 and branches to one of several handlers for types zero through four and eleven through fifteen, each modifying position or velocity fields at offsets sixteen and eighteen with clamping.
- `frag_st_move_bra`: Short code fragment that sets a fixed memory address to all ones, then copies a0 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_beq_sf_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then calls another routine, then returns.
- `frag_bsr_btst_bne_moveq_rts`: Short code fragment that calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then loads 0 into d0, then returns.
- `calculate_audio_parameters`: Iterates through a table of up to 128 bytes to find the first value exceeding a running maximum, then computes fifteen 32-bit pointer values into a global array using a formula based on offsets read from a data structure at 30-byte intervals.
- `frag_move_clr_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `tick_frame_and_dispatch_channels`: Increments a global frame counter and, when it reaches 6, resets it and calls another routine that updates audio hardware registers (AUD0LCH through AUD3LCH) and clears several flags.
- `dispatch_command_nibble`: Reads a byte at offset 2 of the structure in a6, masks it with 15 to obtain a command code, then branches through successive comparisons against values 0, 1, 2, 12, 14, and 15 to jump to one of several handler blocks; if none match it returns.
- `dispatch_on_game_mode`: Compares a global variable against values 1 through 5 using successive compare-and-branch instructions, jumping to one of three different code paths depending on which value matches.
- `frag_clr_move_lsr_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `frag_lsl_clr_move_lea_cmp_beq_addq_bra`: Short code fragment that shifts d0 left by 1, then clears d1, then copies the memory at an offset from a6 to d1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d2, then compares d1 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_add_cmpi_bmi_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then adds d0 to the memory at a4, then compares the memory at a4 with 856, then branches if the last result was negative, then copies 856 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_sub_cmpi_bpl_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at a4, then compares the memory at a4 with 113, then branches if the last result was not negative, then copies 113 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `set_flag_bit_from_command`: Sets bit value 2 of a global variable from bit zero of a command byte, leaving the other bits unchanged.
- `frag_clr_move_andi_rts`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then copies d0 to a fixed memory address, then returns.
- `frag_cmpa_bne_lea_rts`: Short code fragment that compares a6 with 77374, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_cmpa_bne_lea_rts_2`: Short code fragment that compares a6 with 77398, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_cmpa_bne_lea_rts_3`: Short code fragment that compares a6 with 77422, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a location in the code into a4, then returns.
- `update_audio_and_counters`: Updates audio hardware registers and clears several flags.
- `initialize_object_from_descriptor`: Loads a descriptor pointer from a table indexed by d1 into a6, extracts the upper nibble of byte 2 as an object type index, and uses it to look up sprite data from two tables via a3.
- `update_object_properties`: Copies data from a source structure indexed by a register into a destination structure, updates a global variable with an offset calculation, and conditionally writes to the DMA control register.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmpa_bne_addq_movea_bsr_rts`: Short code fragment that copies 78176 to a fixed memory address, then copies 0 to d1, then compares a0 with an address, then branches if the last result was not zero, then copies 1 to d1, then adds 4 to a0, then copies the memory at a0 (advancing a0) to a1, then copies the memory at a0 (advancing a0) to d0, then calls another routine, then returns.
- `process_chunk_data_pointers`: Moves d2 into d6 and d0 into d2, then calls a chunk-scanning routine on the data in d0.
- `frag_move_bsr_adda_movea_rts`: Short code fragment that copies d2 to d6, then copies d0 to d2, then calls another routine, then copies d3 to d0, then adds the memory at an offset from a0 to a0, then copies a0 to a1, then calls another routine, then returns.
- `calculate_chunk_sizes`: Checks whether data at a0 begins with the FORM identifier, then scans forward in 2-byte steps to find the VHDR tag and stores the distance plus 8 as a 16-bit size at offset 0 of the header.
- `configure_audio_dma_channel`: Writes an audio interrupt handler address to vector table offset 112, computes channel-specific bit masks from d1, and writes them to DMACON, INTENA, and INTREQ. It sets the audio channel length, start address, volume, and period registers in the custom chip area, then busy-waits 500 iterations before clearing a global flag table entry and re-enabling DMA and interrupts with bit 15 set.
- `initialize_audio_playback_state`: Checks two global flag bytes; if both are clear it loads a data address, calls a chunk-scanning routine, advances past the header by 2 and an additional offset of 5716 bytes, then calls an audio DMA configuration routine with length 400, repeat count 0, loop size 2560, and d6 set to 40.
- `configure_alternate_audio_channel`: Loads a data address, calls a chunk-scanning routine, advances past the header by 2 and an additional offset of 5716 bytes, then calls an audio DMA configuration routine with length 350, repeat count 0, loop size 222, and d6 set to 63.
- `reconfigure_audio_with_extended_length`: Tests a global flag byte and returns immediately if it is zero.
- `handle_audio_dma_interrupts`: Reads the interrupt request register and loops over four audio channels, checking which bits are set.
- `round_up_nibble_values`: Compares two 16-bit values nibble by nibble from least significant to most significant, and whenever the first value's nibble is strictly less than the second value's nibble, it increments that nibble in the first value.
- `fill_array_rounding_up_values`: Saves all registers, then loops 16 times reading a 16-bit value from the pointer in a0 and a second value from a1, calling another routine that rounds nibble values up.
- `clear_memory_buffers_and_set_globals`: Sets a global byte to 255, then loops eight times writing zeros to both an absolute address and a location offset from a6 by 384.
- `decrement_counter_and_process_array`: Tests a global word; if nonzero it decrements a second global word and reloads it from a third global when it reaches zero, then decrements the first global.
- `round_down_nibble_values`: Compares two 16-bit values nibble by nibble from least significant to most significant, and whenever the first value's nibble is strictly greater than the second value's nibble, it decrements that nibble in the first value.
- `fill_array_rounding_down_values`: Saves all registers, then loops 16 times reading a 16-bit value from the pointer in a0 and a second value from a1, calling another routine that rounds nibble values down.
- `copy_memory_block_and_set_globals`: Clears a global byte to zero, then loops eight times copying 32-bit words from an absolute source address to a destination offset from a6 by 384.
- `decrement_counter_and_process_second`: Tests a global word; if nonzero it decrements a second global word and reloads it from a third global when it reaches zero, then decrements the first global.
- `frag_lea_tst_beq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then returns, then calls another routine, then returns.
- `check_bounds_and_update_sprite`: Tests a global byte flag; if nonzero it adjusts two boundary values in a3 and a4.
- `frag_cmp_bge_tst_bpl_add_sub_bra`: Short code fragment that compares d1 with a4, then branches if the comparison was greater or equal, then compares d0 with a3, then branches if the comparison was greater or equal, then tests d1, then branches if the last result was not negative, then adds d2 to d1, then branches if the last result was not negative, then subtracts d2 from d1, then jumps to another point in the code.
- `frag_sub_tst_bpl_lsl_add_bgt_lsr_bra`: Short code fragment that subtracts d2 from d1, then tests d0, then branches if the last result was not negative, then shifts d3 left by 4, then adds d3 to d0, then branches if the comparison was greater, then subtracts d3 from d0, then shifts d3 right by 4, then jumps to another point in the code.
- `frag_sub_lsr_movem_bsr_lea_move_rts`: Short code fragment that subtracts d3 from d0, then shifts d3 right by 4, then saves registers on the stack, then calls another routine, then loads the address of a fixed memory address into a0, then copies 0 to d7, then copies d5 to d6, then calls another routine, then restores saved registers from the stack, then returns.
- `configure_blt_registers`: Selects between two chip memory addresses based on a global flag, computes a byte count from width and height parameters, then writes to multiple blitter registers including BLTCON0, BLTAPTH, BLTAPTH, BLTCPTH, BLTSIZE, and the modulo registers.
- `update_sprite_attribute_table`: Calculates and writes new coordinate, size, and attribute data into a structured memory block pointed to by a6.
- `calculate_scaled_address`: Multiplies d1 by 40, adds it to a modified version of d0 (shifted right by 3 and masked), and stores the result in a1.
- `frag_move_lsr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then returns.
- `compute_byte_deltas_from_word`: Extracts two bytes from a word at offset 10 of the structure in a6, subtracts each from a corresponding stored byte to produce signed differences written to global variables, then copies the extracted bytes back over the originals.
- `read_joystick_fire_buttons`: Reads two joystick port words from offsets 10 and 12 of the structure in a6, extracts direction bits (including diagonal via XOR-shift) into global byte flags, checks CIAA_PRA bit 6 for the first fire button and bit 7 for the second, clearing the corresponding flag when pressed or setting it with an edge-triggered counter on release.
- `initialize_cia_interrupts_and_clear`: Saves registers, writes value 8 to the CIA-A control register at offset 154 of the custom chip base in a6, installs an interrupt handler address at vector table offset 104, clears CIA-A CRA by writing 0 to offset 3584 of the CIA base, sets CIA-A ICR to 136 at offset 3328, stores -1 into a global byte, then writes 49160 to the control register.
- `handle_disk_change_interrupt`: Enables the CIA-A interrupt for bit 3 in INTENA, reads the interrupt flag register at offset 3328 of the CIA base, and if bit 4 is clear but bit 3 is set it reads the disk data register, configures CIA-A timer and control registers, stores a rotated byte into a global variable, calls another routine to update a key-code table entry, then clears interrupt request and restores INTENA before returning via rte.
- `frag_movem_movea_sf_move_clr_bra`: Short code fragment that saves registers on the stack, then copies a0 to a1, then clears a fixed memory address, then copies 0 to d1, then clears d0, then jumps to another point in the code.
- `process_typed_characters_into_buffer`: Reads a character from a global byte, clears the ready flag, handles backspace by writing a space into the buffer and decrementing the count, appends other characters to the buffer via pointer a0 up to a maximum in d2, and exits on carriage return.
- `frag_cmp_beq_addi_move_clr_bra`: Short code fragment that compares d1 with d2, then branches if the last result was zero, then adds 1 to d1, then copies d0 to the memory at a0 (advancing a0), then clears d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `update_global_byte_from_key_code`: Stores the low byte of d0 into a global variable; if bit 7 is clear, performs a table lookup from a base address indexed by the lower 7 bits of d0 and stores the result in another global byte, then sets a flag.
- `seek_disk_track_with_retry`: Clears a global counter, then loops: sets CIAA direction via CIAB at a fixed address, tests bit 2 of CIAA_PRA for track-zero.
- `frag_moveq_bsr_rts`: Short code fragment that loads 2 into d6, then calls pulse_disk_data_bit, then calls reset_disk_track_counter, then calls seek_disk_track_by_stepping, then returns.
- `set_ciab_direction_and_clear_bit`: Sets bits 3 through 7 of the CIA-A Peripheral Data register at a fixed address (configuring those pins as outputs), then clears bit 3 plus a variable offset stored in a global word at PC-relative address 8540 from the same data register.
- `process_disk_file_entry`: Initializes CIAA and CIAB data-direction registers, patches a self-modifying code operand by adding 28416 to a global pointer, then calls subroutines for disk initialization and file lookup.
- `seek_disk_track_by_division`: Divides the input value in d0 by 11 (using divu), compares the quotient with a global variable at offset a fixed address, and returns immediately if they match.
- `verify_disk_sector_checksums`: Configures the floppy disk controller via custom registers to read sectors, searching for synchronization marks and retrying up to ten times per sector.
- `process_port_b_direction_input`: Reads a 16-bit counter from a global variable and tests bit 1 of the CIAB peripheral data register to decide whether to increment or decrement the counter, guarding against overflow in each direction.
- `seek_disk_track_by_stepping`: Steps a disk drive head toward a target track stored in d6 by comparing it with a current-track counter, setting direction and step bits in CIAB_PRB, pulsing the step line, and running delay loops between steps until the target is reached.
- `select_disk_drive_side`: Clears bit 7 and sets bits 3 through 6 of CIAB_PRB to configure drive select lines, then clears a specific data-direction bit determined by adding 3 to a global variable value.
- `pulse_disk_data_bit`: Sets a bit in CIAB_PRB at an offset derived from a global variable plus 3, sets bit 7, waits with two NOP delays, then clears that same bit again.
- `frag_move_subi_bne_rts`: Short code fragment that copies d7 to the stack, then copies 24576 to d7, then subtracts 1 from d7, then branches if the last result was not zero, then copies the top of the stack to d7, then returns.
- `frag_clr_move_btst_bne_moveq_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then tests bit 2 of d0, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `reset_disk_track_counter`: Loops up to 85 times pulsing the disk step line in CIAB_PRB while CIAA_PRA bit 4 is set, running a delay loop each iteration, then clears two global track-related variables and sets bit 2 of CIAB_PRB.
- `calculate_string_hash`: Calculates a value by iterating through a null-terminated string to determine its length, then performs a series of multiplications and additions involving the length and the ASCII values of the characters, finally returning the result in d0.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (andi.b, moveq) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (ori.b, moveq) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `initialize_sprite_structure_fields_2`: Computes a pointer into a global table using two coordinate values scaled by a global dimension, then compares them against stored previous coordinates.
- `initialize_sprite_structure_fields`: Computes an offset from two global dimension values multiplied together, adjusts a pointer by that offset, then writes zero to several word fields, stores the pointer into four long-word fields, and sets fixed values at offsets 64, 66, and 88 of the structure in a6.
- `processes_compressed_data_blocks`: A large routine that processes multiple blocks of data using repeated loops with indexed reads from tables, performing arithmetic operations on bytes and words loaded via address registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `misidentified_data_table`: This range contains fifteen sixteen-bit words of value zero that decode as no-op instructions; it is a block of zero-filled data referenced by address elsewhere, not executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `spawn_enemy_wave_formation`: Sets up sprite/enemy spawn parameters by writing position offsets (computed from a global variable using shifts, multiplications, and additions) into a structure at offsets 72 through 102, then traverses two linked lists calling a helper routine to process each node's coordinates.
- `frag_movea_clr_cmpa_bne_rts`: Short code fragment that copies a0 to a1, then clears the memory at an offset from a1, then copies the memory at a1 to a1, then compares a1 with a0, then branches if the last result was not zero, then returns.
- `update_changed_table_entries`: Iterates over 99 entries of 16-byte records starting at a global table address.
- `format_number_with_division`: Saves registers and copies d0 into d4 as the number to format.
- `blit_sprite_rows_from_list`: Reads bytes sequentially from a list pointed to by a4, calling a blit routine for each non-zero byte and advancing the row offset d1 by 8 pixels; when d1 reaches 320 it resets to zero and advances d2 by 8.
- `blit_sprite_rows_to_screen`: Computes a source address from a character code in d0 (minus 32, shifted left by 3) and a destination address from row/column indices in d0 and d1 multiplied by 40.
- `shift_bitmap_word_rows`: Takes two source bitmaps in a0 and a1 with dimensions in d0 and d1, and shifts each 16-bit word of the destination bitmap right by one bit position while inserting the corresponding bit from the source bitmap via rotate-with-extend.
- `frag_movem_move_lsr_ext_add_movea_bsr_r`: Short code fragment that saves registers on the stack, then copies d0 to d1, then shifts d1 right by 4, then sign-extends d1, then adds d1 to d1, then copies d1 to a3, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_bitmap_tiles_across_grid`: Copies 16-bit words from a source bitmap in a0 to a destination bitmap in a1 using four nested loops (4 outer, 4 row-blocks of 40 bytes stride, 320 column-blocks of 8000-byte stride, and an inner word-copy loop).
- `decompress_ilbm_form_chunks`: Validates that the data in a0 is an IFF FORM with type ILBM and BMHD chunk, stores four decompression buffer pointers spaced 8000 bytes apart into a global table, scans forward to find a BODY chunk, then calls a run-length decompression routine for each of 199 scanlines across 3 bitplanes, advancing each pointer by 40 bytes per line.
- `decompress_run_length_data`: Reads RLE-encoded bytes from the buffer in a1 and expands them into the output buffer in a3.
- `validate_and_load_ilbm_chunks`: Checks that the data in a0 begins with FORM, ILBM, and BMHD four-character codes.
- `frag_move_tst_bne_subq_dbra_rts`: Short code fragment that copies 22 to d0, then copies 43 to d3, then tests the memory at an offset from a4, then branches if the last result was not zero, then subtracts 1 from d0, then copies the memory at a1 (advancing a1) to the memory at a3 (advancing a3), then loops back while counting down d0, then returns.
- `copy_words_between_bitmaps`: Copies 16-bit words from the source bitmap in a0 to the destination bitmap in a1 using dimensions from d0 and d1.
- `frag_movem_move_jsr_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then calls another routine, then jumps to another point in the code.
- `process_linked_list_entries`: Calls another routine with a value from a global variable, then walks a linked structure via a global pointer.
- `find_zone_containing_point`: Walks a linked list of zone entries starting from a global pointer.
- `frag_tst_bmi_lsl_lea_subi_rts`: Short code fragment that tests d0, then branches if the last result was negative, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then subtracts 1 from an indexed entry from a0, then returns.
- `initialize_zone_data_structures`: Checks a global flag at address a fixed address; if zero, calls another routine four times with pointers from a table at a fixed address, sets the flag to one, and calls a library routine with parameters d0 equals 250, d1 equals 2, d2 equals 63.
- `frag_movea_cmpa_beq_move_rts`: Short code fragment that copies the memory at a2 to a3, then compares a3 with an address, then branches if the last result was zero, then copies 1 to the memory at an offset from a3, then returns.
- `draw_rectangle_outlines_from_list`: Calls a library function via an indirect jump, then walks a linked list starting at offset 12 of a global structure.
- `frag_addi_movem_rts`: Short code fragment that adds 3 to a fixed memory address, then restores saved registers from the stack, then returns.
- `draw_rectangle_outline_segments`: Takes four corner coordinates in registers a1, a2, a3, and a4.
- `process_active_object_collisions`: Calls a library function with a global frame counter, then iterates over a table of objects at a fixed address.
- `clamp_index_and_dispatch_handler`: Subtracts 2 from d2 and clamps it to a maximum of 3 if greater than 3, then calls another routine with the clamped value.
- `process_event_dispatch_loop`: Iterates over an array of event entries starting at offset 70 of a global structure, clearing a global counter first.
- `update_object_spawning`: Iterates over an array of object structures starting at a global base, checking each entry's state field at offset 0; for active entries with no linked target (offset 60 non-positive), it dispatches through a jump table indexed by the value at offset 40.
- `dispatch_event_handler_entries`: Reads a 16-bit status word at offset 70 from a global structure at a fixed address.
- `frag_lea_move_lsl_movea_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at an offset from a0 to d7, then shifts d7 left by 2, then copies an indexed entry from a1 to a1, then jumps to the address in a1.
- `frag_lea_move_lsl_movea_jmp_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at an offset from a0 to d7, then shifts d7 left by 2, then copies an indexed entry from a1 to a1, then jumps to the address in a1.
- `frag_movem_lsl_adda_bsr_rts`: Short code fragment that saves registers on the stack, then shifts d2 left by 7, then adds d2 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `invoke_blitter_with_small_parameters`: Saves all registers, loads a base pointer from a global variable and adds an offset from another global to it.
- `invoke_blitter_with_large_parameters`: Saves all registers, loads a base pointer from a global variable and adds an offset from another global to it.
- `dispatch_blitter_by_global_flag`: Saves all registers, sign-extends d2 and shifts it left by 7 to compute an offset added to a0.
- `save_registers_and_dispatch`: Saves all data and address registers onto the stack, then tests a global byte flag; if the flag is nonzero it branches to another routine, otherwise it calls a routine at a fixed address.
- `frag_jsr_sf_movem_rts`: Short code fragment that calls another routine, then clears a fixed memory address, then restores saved registers from the stack, then returns.
- `match_entries_and_store_results`: Clears eight longwords at a global table, then iterates over an array of key values.
- `find_linked_list_entry_in_bounds`: Loads a global pointer, adds an offset from its field at displacement 12 to reach the start of a linked list.
- `iterate_list_set_type_and_copy`: Loads a global pointer and adds an offset from field at displacement 12 to reach a linked list.
- `iterate_list_copy_field_backward`: Saves all registers, loads a global pointer and adds an offset from field at displacement 12 to reach a linked list.
- `copy_zone_entries_to_buffer`: Walks a linked list of zone entries starting from offset 8 of a global structure, copying each entry whose type word is between 2 and 5 inclusive into a fixed buffer at a global address.
- `process_collision_entries_in_table`: Loads two coordinate values from globals and iterates through a table starting at a fixed address with 16-byte entries.
- `compute_deltas_for_zone_entries`: Calls a library function via an indirect jump, then walks a linked list starting at offset 12 of a global structure.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `validate_coordinates_and_compute_delta`: Checks that a global threshold is at least 8192, then computes the difference between two global coordinate values and the input coordinates in d0 and d1.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `validate_and_format_coordinates`: Calls a routine with a global table address to obtain two values in d0 and d1, then checks that d0 is between 112 and 288 inclusive and d1 is between 0 and 192 inclusive.
- `frag_movem_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d0, then copies d4 to d1, then copies d5 to d2, then copies 3 to d3, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_add_bra`: Short code fragment that copies 1 to d2, then adds a fixed memory address to d2, then jumps to another point in the code.
- `frag_tst_beq_jsr_move_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies 128 to d2, then calls another routine, then returns.
- `frag_move_addi_sub_andi_divu_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then adds 2049 to d0, then subtracts d2 from d0, then masks d0 with 65535, then divides d0 by 4096 (unsigned), then copies d0 to d2, then copies the top of the stack to d0, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 19 to d0, then copies 0 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then copies 65535 to the memory at an offset from a0, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 199 to d0, then copies 69 to d1, then clears the memory at a0 (advancing a0), then loops back while counting down d1, then loops back while counting down d0, then copies 65535 to the memory at an offset from a0, then returns.
- `initialize_object_from_coordinates`: Allocates an object structure via another routine, sets its type flag at offset 0 to 1, stores x and y coordinates from d0 and d1 into offsets 2 and 6, calls a positioning routine, then fills numerous default fields including velocity values of 32000 at offsets 32 and 34, handler pointers at offsets 10 and 14, and type constants.
- `initialize_object_from_template_data`: Allocates an object structure via another routine, copies x and y coordinates from the source template in a1 at offsets 2 and 4 into the new object's offsets 2 and 6, calls a positioning routine, then populates multiple byte fields from the template (offsets 6 through 11) into word-sized fields at offsets 20, 22, 40, 42, 46, and 48 of the new object.
- `init_entry_and_start_timer`: Scans a table at a fixed address for an entry whose first word is zero, then sets that word to 1, stores d0 and d1 into offsets 2 and 4, and clears offset 6.
- `clear_table_entries_or_allocate_first`: Loads a pointer to a fixed table and checks the first word: if negative or zero, it saves registers, clears 69 bytes starting at that address using a loop with dbra, clears a long at offset 60, writes 20 as a word at offset 68, restores registers and returns.
- `spawn_entity_with_random_timer`: Walks a linked list looking for entries whose type word equals 1.
- `sum_table_values_into_field`: Starts with a base value of 20, then for each of four 16-bit fields at offsets 20, 40, 42, and 46 of the structure in a0, masks the value to its low 4 bits, doubles it as a word index, looks up the corresponding 16-bit entry from one of four separate lookup tables, and adds it to the running sum.
- `process_cel_chunks_from_list`: Initializes a global pointer to negative one, then walks a linked list copying four words from each node into a fixed buffer.
- `spawn_entities_from_source_list`: Iterates over a source entity list, copying each valid entry (type between 5 and 11, excluding type 12) into a destination buffer at a fixed address, calling a coordinate lookup routine with offsets 2 and 4 to compute a value stored at offset 14.
- `find_nearest_matching_entity`: Iterates over a linked list of entities starting from a global pointer, comparing each entity's type field (offset 0) against a value in d4.
- `initialize_entity_at_fixed_address`: Stores d0 and d1 into offsets 2 and 6 of a structure at a fixed address, calls a coordinate lookup routine with those values, stores the result at offset 38, then writes a series of constants to fields at offsets 14 through 36 (including dimensions of 30 by 30, speed 512, and color values).
- `frag_lea_tst_bmi_movem_move_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was negative, then saves registers on the stack, then copies the memory at an offset from a0 to d0, then calls another routine, then restores saved registers from the stack, then copies 65535 to the memory at an offset from a0, then returns.
- `update_projectile_positions`: Checks a global flag at offset 2 of the structure at a fixed address, returns if negative; otherwise periodically reseeds a PRNG from a table and timer to set velocity fields at offsets 32 and 34.
- `handle_object_contact_and_lifecycle`: Reads two coordinate words from a table entry indexed by d6, calls a collision-check routine with type 1, and if no collision occurs decrements a counter at offset 24 of the object.
- `compute_distance_force_magnitude`: Computes the X and Y differences between two positions (D0/D4 and D1/D5), checks that both are within plus or minus 200, divides each by 5 using a packed divs trick, then computes the squared magnitude of each vector using a 32-bit multiply routine with sign tracking in a global variable.
- `check_position_bounds`: Subtracts two global coordinate variables and a register value from d0 and d1, then checks whether each result is greater than 180 or less than -180.
- `clear_two_stride_tables`: Loops 200 times over two separate global tables, writing a zero word at each entry with a stride of 26 bytes per iteration.
- `frag_lea_move_addi_tst_beq_bmi_bra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to d0, then adds 1 to d0, then tests the memory at a0, then branches if the last result was zero, then branches if the last result was negative, then copies d0 to a fixed memory address, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code, then returns.
- `update_rectangle_edges_and_collisions`: Calls a library function with a global frame counter, then iterates over a table of rectangular objects at a fixed address.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 14 to a fixed memory address, then calls another routine, then loads the address of a fixed memory address into a0, then copies 10 to a fixed memory address, then calls another routine, then returns.
- `process_single_object_type_dispatch`: Calls a library function with a global frame counter, then iterates over a table of objects starting at offset 26 from a base pointer.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `update_sprite_frame_from_table`: Reads a sprite state word at offset 70 of a global structure; if positive and a mode field at offset 92 equals one, it indexes into two lookup tables using fields at offsets 76, 78, and 80 to select a frame entry, increments the sub-frame counter at offset 80, and wraps both counters when they exceed the frame duration.
- `apply_velocity_and_clamp_position`: Copies two long values from offsets 2 and 6 of the source structure in a1 into velocity fields at offsets 10 and 14 of the destination structure in a0, then adds those velocities to the position fields at offsets 2 and 6.
- `conditionally_apply_velocity_to_position`: Compares d0 to 2 and if equal adds the long value at offset 10 of the structure in a0 to the position at offset 2, and the long value at offset 14 to the position at offset 6, then branches forward.
- `clamp_position_to_bounds_and_negate`: Clamps the x-coordinate at offset 2 of the structure in a0 between the minimum at offset 28 and maximum at offset 32, and the y-coordinate at offset 6 between the minimum at offset 30 and maximum at offset 34, negating the velocity components at offsets 10 and 14 whenever a boundary is hit.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `clamp_coordinates_to_range`: Clamps d0 and d1 so they fall within a range defined by two global boundary variables minus an offset in d2.
- `iterate_timed_state_table`: Saves all registers, then iterates over an array of 16-byte entries starting from a fixed global address, reading a state word at offset 0 of each entry; if the state is zero it increments a counter at offset 6 and compares against thresholds of 20 or 8 to reset the state and trigger sub-routines via check_position_bounds and two animation helpers, otherwise if the state is negative it restores registers and returns.
- `frag_movem_lsl_adda_bsr_rts_2`: Short code fragment that saves registers on the stack, then shifts d2 left by 8, then shifts d2 left by 1, then adds d2 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `draw_large_sprite_block`: Advances a0 by four times the value in d2, computes a destination pointer offset by 32000 bytes, adjusts coordinates by subtracting a global variable and 16 from each axis, loads pointers from several globals into a2-a4, sets up drawing parameters (width 32, height 2, color depth 4, dimensions 40x40), checks a global flag byte, and if set calls another routine to perform the blit.
- `frag_movem_lsl_adda_bsr_rts_3`: Short code fragment that saves registers on the stack, then shifts d2 left by 7, then adds d2 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `draw_sprite_and_advance_index`: First performs a large sprite draw similar to drawing a 16x1 block with dimensions 40x40 via a called routine.
- `advance_animation_frame_counter`: Checks whether d2 equals 5; if not, it calls a dispatch routine and then another routine.
- `compute_explosion_damage_radius`: Computes squared Euclidean distance between two coordinates (from registers d0/d1 and global offsets) by dividing by 5, squaring components, and summing.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0.
- `process_projectile_movement`: Decrements a countdown at offset 20 of the structure in a0, calling another routine when it reaches zero.
- `apply_fixed_point_velocity`: Multiplies two 32-bit fixed-point values (16.16 format) using swap-and-mulu sequences with sign tracking in a global variable, then performs a 48-bit by 16-bit division via a 48-iteration shift-subtract loop.
- `frag_movem_cmpi_bne_move_jsr_clr_rts`: Short code fragment that saves registers on the stack, then compares the memory at an offset from a0 with 3, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then calls another routine, then clears the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `check_proximity_and_spawn_entry`: Loads a pointer to a table at a fixed address, advances it by 26 bytes, and tests the status word at that offset.
- `decrement_global_counter_with_floor`: Saves all registers, then checks a global flag byte at offset a fixed address; if it is nonzero the routine restores registers and returns immediately.
- `test_collision_and_resolve_contact`: Saves registers, copies input coordinates from d0, d1, and d2 into working registers, then iterates over a table at a fixed address checking whether each active entry's position (offsets 2 and 6, expanded by plus or minus 8) overlaps the input bounding box.
- `validate_proximity_and_create_entry`: Saves registers, subtracts two global position variables from d0 and d1 respectively, and checks that each difference is within plus or minus 10.
- `update_position_with_boundary_bounce`: Adds velocity fields at offsets 10 and 14 of the structure in a0 to the position fields at offsets 2 and 6, then clamps each 16-bit position against four boundary values at offsets 28, 30, 32, and 34, negating the corresponding velocity when a boundary is hit.
- `update_velocity_with_friction`: Updates position fields at offsets 2 and 6 of the structure in a0 by adding velocity fields at offsets 10 and 14, then applies friction to both velocity fields by subtracting one-sixteenth of each.
- `compute_fixed_point_product_quotient`: Multiplies two 32-bit fixed-point operands using four 16-bit partial products with sign tracking, then normalizes the result by counting leading bits and indexing a reciprocal lookup table to perform a 48-bit division via repeated shift-and-subtract over 48 iterations.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_subi_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bsr_rts`: Short code fragment that copies 20 to the memory at an offset from a0, then calls another routine, then returns.
- `frag_move_beq_subi_cmp_bgt_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then compares d0 with 20, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 40 to the memory at an offset from a0, then jumps to another point in the code.
- `update_fragment_velocity_and_friction`: Adds velocity values at offsets 10 and 14 of the structure in a0 to positions at offsets 2 and 6, then applies exponential decay by subtracting one-sixteenth of each velocity from itself.
- `multiply_fixed_and_divide_twice_2`: Multiplies two 32-bit signed fixed-point values using partial-word multiplications, applies sign correction via a global flag, adds a third operand, then performs two successive 48-bit shift-subtract division loops (each iterating 48 times) to compute quotient results stored at offsets from the address in a0.
- `multiply_fixed_and_divide_twice`: Multiplies two 32-bit signed fixed-point values using partial-word multiplications, applies sign correction via a global flag, adds a third value to the product, then looks up an inverse in a table at offset a fixed address based on the leading-zero count.
- `compute_two_divided_fixed_products`: Multiplies two 32-bit fixed-point values (d0 by d3) using partial-word multiplications, divides the signed product by a divisor in d5 via a 48-bit restoring-division loop of 48 iterations, and stores the quotient at offset 10 of the structure pointed to by a0.
- `multiply_and_divide_fixed_point`: Multiplies two 32-bit fixed-point values in d0 and d3 using partial-word multiplications, negating the result if the signs differ via a global sign flag.
- `frag_subi_bpl_move_bsr_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then copies 15 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then copies 5 to d7, then calls another routine, then returns.
- `check_proximity_and_update_animation`: Computes the differences between two global screen coordinates and the position stored at offsets 2 and 6 of the structure in a0, then returns if either difference falls outside the range -181 to 181.
- `check_proximity_and_update_state`: Reads two 16-bit values from offsets 2 and 6 of the structure in a0, subtracts each from a global reference value, and returns if either difference falls outside the range -180 to +181.
- `frag_move_beq_bsr_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then copies the memory at an offset from a0 to d2, then branches if the last result was zero, then calls another routine, then copies d2 to the memory at an offset from a0, then returns.
- `frag_move_bsr_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then copies the memory at an offset from a0 to d2, then calls another routine, then copies d2 to the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then calls another routine, then returns.
- `convert_number_to_digit_string`: Takes a 32-bit unsigned value in d0 and a digit count in d3, then repeatedly subtracts descending powers of ten (from an address down to 1) to extract each decimal digit.
- `render_null_terminated_string_characters`: Reads bytes from a null-terminated string pointed to by a0 in a loop, calling another routine for each character code and advancing an output pointer by 8 bytes per glyph.
- `conditionally_spawn_digit_glyph`: Checks a global flag and converts character code 48 to 38 on first invocation; for subsequent digit-range codes, advances a global PRNG state using additive constants and XOR operations, multiplies the result by 10, and if the high byte equals 3, selects a glyph offset from two font tables based on a secondary flag and calls a blit routine twice to render the character at two screen positions.
- `blit_character_glyph_to_bitplane`: Selects a 30-byte character glyph from one of three font tables based on the character code in d0, then copies or blends it into a bitplane buffer pointed to by a3 across 8 rows spaced 40 pixels apart.
- `reset_global_state_flags`: Stores 1, then 0, then the constant 27 into a global variable in sequence, leaving it with the value 27 before returning.
- `frag_nop_move_bsr_tst_bne_sf`: Short code fragment that pauses for one no-operation step (2 times in a row), then copies an address to a fixed memory address, then copies 368 to a fixed memory address, then calls another routine (2 times in a row), then tests a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_spawn_and_check_flag`: Calls a spawn routine, writes a sentinel value and a word constant to global addresses, then calls two more subroutines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_wait_sprite_slot`: Loops up to 10 times calling a polling routine until a global flag becomes nonzero, then initializes sprite parameters by writing position offsets and dimensions into a structure via an unaffiliated base register, waits for bit 6 of the byte at offset 2 of that structure to clear, and stores final values including a word of 25440 at offset 88.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `copy_block_and_allocate_memory`: Clears a global flag, calls another routine, then copies 12760 longwords from a source pointer loaded from a global variable to the fixed address at 6d720 using a dbra loop.
- `initialize_display_and_draw_copyright`: Writes several constant values into fields of the structure pointed to by a6 at offsets 80, 84, 100, 102, 64, 66, and conditionally 88.
- `initialize_display_and_load_table`: Writes hardware configuration values to offsets 64 through 100 of a structure in a6, including display control words and addresses.
- `draw_copyright_text_and_restore_globals`: Saves all registers, calls a text-drawing routine with a source data address and row value 220, then calls it again with a different source address and row value 230.
- `draw_copyright_text_and_restore_globals_2`: Saves all registers, calls a text-drawing routine with a source data address and row value 220, then calls it again with a different source address and row value 230.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `convert_number_to_character_codes`: Clears a global flag byte, then branches on d3 (values 1 through 9) to select a starting power-of-ten divisor from 1 down to an address.
- `render_null_terminated_string`: Sets a global flag to 255, then loops reading bytes from a string pointer in a0 until a null terminator is found.
- `initialize_display_entry_table`: Loads a base address from a table, computes an offset by multiplying a word value by 10 and adding 1, then loops 11 times calling another routine with incrementing parameters starting at offset 25 and a second parameter starting at 2, followed by a string rendering call via a function pointer, advancing the offset by 20 each iteration.
- `copy_character_attribute_block`: Uses a character code in d0 to index into one of three font data tables (digits, uppercase letters, or special characters), then copies 32 words of attribute data from the selected table entry into a destination buffer computed from position parameters in d1 and d2.
- `clear_memory_and_copy_block_data`: Clears a block of memory starting at an absolute address by writing zeros in a loop of 22439 iterations, then runs a similar parameterized loop as another routine, and finally copies word data from a source table to a destination buffer in a triple-nested loop with row strides of 4 bytes and large inter-block offsets.
- `initialize_data_structure_2`: Saves all registers, loads an address into a1, calls an initialization routine via a global function pointer, then restores registers.
- `populate_data_table`: Calculates a starting address from an input value in d0 by multiplying it by 44 and adding a constant offset, then fills a table pointed to by a global variable with structured entries consisting of incrementing values and calculated offsets over two iterations using a loop.
- `reinitialize_data_tables`: Clears a large block of memory and performs a series of data copies and table updates.
- `process_keyboard_input_buffer`: Reads key codes from a global variable in a loop, handling return (13), escape (27), and backspace (8) by writing spaces or decrementing a pointer, accepting printable characters (digits 48-57, uppercase letters 65-90, space 32) into a text buffer via a character conversion call, and clearing the buffer on enter.
- `increment_masked_variable`: Increments a global word variable and masks it with 63 (bitwise AND), then decrements a counter in d7.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 50 to d0, then clears the memory at a0 (advancing a0) (3 times in a row), then loops back while counting down d0, then returns.
- `scale_and_store_sprite_position`: Scales two coordinate values in d0 and d1 by multiplying each by 200 then dividing by a size value in d2.
- `frag_move_movem_rts`: Short code fragment that copies a0 to the memory at a2 (advancing a2), then copies d0 to the memory at a2 (advancing a2), then copies d1 to the memory at a2 (advancing a2), then copies d2 to the memory at a2 (advancing a2), then copies d3 to the memory at a2 (advancing a2), then restores saved registers from the stack, then returns.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `scale_and_draw_coordinate`: Checks that a value in d2 is positive; if so it multiplies two coordinates in d0 and d1 by 200 and divides by d2 to scale them.
- `validate_coordinate_range`: Checks if two signed 16-bit values in d0 and d1 are non-negative and fall within upper bounds of 351 and 290 respectively, calling another routine only when both values pass the range check.
- `frag_lea_movem_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then saves registers on the stack, then copies an address to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_lea_movem_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a5, then saves registers on the stack, then copies an address to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_and_register_handler`: Calls an initialization routine, clears a global variable to zero, sets a word at a global address to 2, zeroes a flag, and calls a setup routine.
- `frag_ori_cmp_bne_rts`: Short code fragment that merges 134 into d1, then compares d0 with a fixed memory address, then branches if the last result was not zero, then returns.
- `setup_handler_with_loop`: Calls an initialization routine, then enters a loop counting down from 10.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unused_data_region`: Contains fourteen consecutive no-op byte instructions that are most likely data words rather than executable code, performing no operations or calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_and_dispatch_event`: Waits until bit 6 of the flags at offset 2 of the structure in a6 is clear, then writes a value to offset 64 and clears offset 66.
- `reset_and_initialize_state_machine`: Stores 32 at offset 150 of the structure in a6, clears a global variable, then checks that global twice against a sentinel value before entering a conditional initialization block.
- `frag_lea_bsr_move_st_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then sets a fixed memory address to all ones, then calls another routine (2 times in a row), then returns.
- `scan_and_process_form_chunks`: Scans memory starting from a global pointer for the four-byte tag FORM, then calls a handler routine with parameters derived from the found chunk.
- `calculate_offset_and_call`: Computes an offset by multiplying a register value by 9, adds it to another register shifted right by 3 bits, and adds the result to a base pointer in a0.
- `configure_graphics_and_call_library`: Saves all registers, calculates an index from d2 to select coordinates from two global tables, and loads a graphics base address.
- `frag_move_jsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `copy_data_with_nested_loops`: Uses three nested loops to copy word-sized data from two source tables into a destination buffer.
- `set_structure_fields_and_wait`: Stores several values into fields of the structure pointed to by a6: a constant at offset 80, a global variable's value at offset 84, and small constants at offsets 100, 102, 64, and 66.
- `configure_blitter_and_copy_sprite_table`: Configures four blitter operations by writing source/destination addresses, control word 59888, and modulo value 10261 into a hardware register block at offsets 64 through 88 of the structure in a6.
- `advance_multi_state_sequence`: Manages a multi-state machine with states one through six by incrementing various global counters, transitioning between states when thresholds are reached, calling a sound effect routine and a graphics blit routine at specific transitions, and drawing sprites via two sub-calls when in state four.
- `compute_doubled_values_and_call`: Loads a global pointer into a2, sets a3 to 320 and a4 to 200, doubles d3 into d5 then copies it to d6, multiplies d2 by d3 into d7 and doubles that product, then calls another routine via jsr before returning.
- `execute_sequential_subroutine_calls`: Clears a global variable to zero, then makes a sequence of calls to two different routines and itself in succession, finishing with two more distinct routine calls before returning.
- `reset_flag_and_call_subroutines`: Sets a global variable to zero, then makes a sequence of subroutine calls including two consecutive calls to the same function and two recursive self-calls, with additional calls interspersed between them.
- `iterate_table_dispatch_entries`: Loops through a table of 16-bit signed values starting from an index derived from a global variable; for each non-negative entry below 101 it reads four-byte records from a data area and calls another routine in an inner loop, while entries at or above 101 are dispatched to a different handler with the value adjusted by subtracting 101.
- `process_sprite_definition_table`: Iterates over a table of 16-bit sprite type codes, dispatching codes 101, 102, and 103 to a shared handler after storing distinct data pointers, while for all other codes it reads dimensions from a lookup table indexed by the code shifted left by three, builds a multi-entry command block with stride 40 in a work buffer, and calls a drawing routine repeatedly for each row of the sprite.
- `frag_movea_bsr`: Short code fragment that copies a fixed memory address to a0, then calls another routine, then copies a fixed memory address to a0.
- `frag_lea_move_jsr_adda_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then calls another routine, then adds a0 to a1, then calls another routine, then returns.
- `scan_table_for_nonzero_entry`: Loops over a table of 16-bit words starting at a fixed address, advancing by four bytes each iteration, until it finds an entry that is nonzero; if a negative value is encountered first it sets global variables to five and six, calls several routines including one that spins on a status flag, then restores a saved value and returns.
- `generate_pseudo_random_coordinates`: Advances a global index by 2 masked to 12 bits, then computes a pseudo-random 32-bit value by XORing the seed with table data and another global, applying rotate-left and two constant XOR masks; the low 16 bits are scaled by multiplying by 1000 and extracting the high word.
- `decrement_counter_set_flags_and_call`: Decrements a 32-bit value at a pointer in a4 by 3, sets bit (d2 mod 8) of the byte at a4, calls another routine with d0 ORed with 254, then zeroes a global variable, sets another to 1, calls a function, sets two more globals to 8192 and 0, and returns.
- `reset_globals_and_call_handler`: Calls another routine, zeroes a global variable at offset from d0, sets a second global to 1, calls a function, then sets two more globals to 8192 and 0 before returning.
- `process_single_input_character`: Reads a byte from a global input variable, stores a busy flag, checks whether the byte equals carriage return to set a flag, then compares it against characters in a local text buffer indexed by a cursor position; if the character matches and the next buffer entry is negative it sets an overflow flag and calls a routine before resetting the cursor to zero, and returns early if the character is a space.
- `adjust_coordinates_from_input_and_update`: Reads three global 16-bit values and a byte from a global input variable; based on the input value it adds or subtracts 64 from two coordinate globals, adds or subtracts 512 from a third, optionally calls another routine to replace them, writes the adjusted values back to their globals, then makes three calls to a function with offsets 8, 16, and 24.
- `initialize_game_and_run_input_loop`: Initializes multiple global variables to constants, computes two hash-like values using shifts and XOR with magic constants, then calls a series of subroutines for display setup, flag clearing, and configuration.
- `clear_flags_with_overflow_check`: Clears two global bytes; if both are zero it adds 10 to a global value and compares the sum against the original, and if the sum is greater (indicating overflow) it clears both globals again before returning.
- `scan_six_bytes_for_null_terminator`: Calls another routine, sets a global to 255, then loops six times incrementing a pointer and calling another function each iteration; after the loop it stores the final pointer into a global, overwriting it with an earlier address if the byte at the pointer is zero.
- `frag_move_dbra_rts`: Short code fragment that copies 1000 to d0, then copies d0 to the memory at an offset from a6, then loops back while counting down d0, then returns.
- `frag_move_not_rts`: Short code fragment that copies 27 to a fixed memory address, then copies 368 to a fixed memory address, then inverts a fixed memory address, then returns.
- `frag_not_rts`: Short code fragment that inverts a fixed memory address, then returns.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_st_rts_2`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `frag_tst_bne_move_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `frag_tst_bne_move_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `frag_tst_bne_move_rts_4`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then returns.
- `frag_not_rts_2`: Short code fragment that inverts a fixed memory address, then returns.
- `frag_not_rts_3`: Short code fragment that inverts a fixed memory address, then returns.
- `frag_move_ori`: Short code fragment that copies d4 to d1, then merges 176 into d1, then merges 200 into d1, then merges 208 into d1, then merges 224 into d1, then merges 74 into d1, then merges 82 into d1, then merges 162 into d1 (3 times in a row).
- `frag_addi_move_cmp_bgt_clr_lsr_ori_bsr`: Short code fragment that adds 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater, then clears a fixed memory address, then shifts d0 right by 1, then merges 15 into d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `initialize_fragment_struct`: Initializes a fragment structure pointed to by a1, setting type, position from global coordinates, velocity via a pseudo-random calculation using a global seed, and various default properties like health, timers, and movement parameters.
- `initialize_game_state_variables`: Copies a long word of negative values into a table starting at a global address, then scans a linked list for an entry with the four-byte tag 'EDGE' (a fixed address) and reads four 16-bit words from it into consecutive globals.
- `set_default_configuration_values`: Stores twelve specific 16-bit constants (64, 192, 255, 160, 0, 200, 199, 100, 8, 160, 150) into a contiguous block of global words starting at offset a fixed address, copies the value 192 from offset a fixed address to another global at a fixed address, clears a word at a fixed address, and sets two additional globals to -1 and 4.
- `read_coordinates_from_tagged_entry`: Walks a linked list of 12-byte entries starting from a pointer stored in a global variable, searching for an entry whose first word equals 650 (666).
- `send_display_command_sequence`: Sends multiple command sequences to a hardware device via memory-mapped registers at offsets 64, 66, 88, and 80 of the structure in a6, waiting for bit 6 of offset 2 to clear between each write.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `send_display_list_commands`: Sends a sequence of display processor commands through the custom chip data port at offset 64 of the structure in a6, waiting on the busy bit at offset 2 until each write completes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_block_sequence`: Iterates over a table pointed to by a global pointer, writing color values (ORed with 240) into a hardware block at offsets 64 and 66 of the structure in A6, waiting on bit 6 of offset 2 as a busy flag and setting offset 88 to 12804 after each write.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `blit_sprite_rows_to_display`: Loops over a count in d3, writing each word from the source table into the hardware display-data register at offset 64 of the structure in a6 (ORed with a flag constant), clearing offset 66, then busy-waits on bit 6 of the byte at offset 2 until the bit clears.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_copy_tables`: Stores a global address into a variable, triggers a trap, disables all custom interrupt and DMA enables by writing 32767 to both registers, then clears 32 words of the color palette starting at the color register block.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `blit_sprite_data_with_wait`: Loops over a count in d3, writing each word from the source table (pointed to by the stack-top pointer) into the hardware display-data register at offset 64 of the structure in a6 ORed with a flag constant, clearing offset 66, then busy-waits on bit 6 of the byte at offset 2 until it clears.
- `frag_jsr_tst_bne_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `parse_and_load_object_data_block`: Reads a type word from the input buffer in a0; if negative it clears a flag and returns, otherwise stores the type, reads pointers and data fields, checks a sentinel value at an absolute address, calls a hash or lookup routine, and for type 2 copies bytes from a sub-block into a destination buffer using a count-length loop, finally storing a result back through the sentinel pointer.
- `frag_movem_lsr_move_eor_ror_subq_bne_rt`: Short code fragment that saves registers on the stack, then shifts d0 right by 2, then copies an address to d1, then copies the memory at a2 (advancing a2) to d2, then exclusive-ors d2 into d1, then rotates d1 right by 1, then subtracts 1 from d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (muls.w) and then falls through into the code that follows, with no return of its own.
- `advance_object_and_check_collision`: Saves all registers, advances a global pointer by 8 bytes into a table of objects, reads the next object's link field, then calls a routine at address a fixed address followed by a collision-check subroutine.
- `initialize_level_and_load_palette`: Pops all registers from the stack, writes a value into a global pointer, sets BPLCON0 to white and BPLCON1 to zero, then calls two sub-routines with fixed parameters.
- `frag_movea_move_bsr_cmpi_beq_cmp_rts`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then copies a fixed memory address to a2, then calls another routine, then compares the memory at an offset from a0 with an address, then branches if the last result was zero, then compares d1 with the memory at an offset from a0, then returns.
- `execute_display_command_list`: Reads a command list pointed to by a0, storing the first long word as a global source pointer and setting a second global to an address (the chip memory base), then calls a setup routine.
- `copy_word_block_in_grid`: Copies words from a source buffer at a0 to a destination buffer at a1 in a triple-nested loop: the innermost loop copies d0+1 words per row, advancing both pointers by one word; the middle loop repeats d1 rows with a stride of 40 bytes between source rows; the outer loop repeats four times with a stride of 8000 bytes between source blocks.
- `advance_linked_list_node_pointer`: Saves all registers, tests the word at a0 and branches to an exit if it is negative.
- `frag_cmpi_bne_lea_rts`: Short code fragment that compares the memory at a0 with 3, then branches if the last result was not zero, then loads the address of the memory at an offset from a0 into a0, then returns.
- `walk_linked_node_list`: Reads a word at the address in a0 and returns immediately if it equals negative one.
- `frag_addi_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `bounce_position_within_bounds`: Adds a velocity value at one global address to a position value at another, then compares the upper 16 bits of the result against two boundary globals; if out of range it negates the velocity and adds 32768 to a shared variable.
- `check_flags_and_copy_word_pair`: Tests a byte and a word in global variables, branching to the end if either is nonzero.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `update_scroll_and_clamp_values`: Reads two global words, adjusts one by subtracting or adding 2048 based on sign tests, calls a grid-snap helper routine, clamps several global values to zero or fixed bounds through conditional branches and calls, then conditionally decrements a word at an offset in a pointer and stores updated coordinates into global variables.
- `snap_value_to_grid_step`: Reads a global word, masks it to 16 bits, divides by 2048, and checks the quotient: if zero it skips adjustment; if less than or equal to 1024 it subtracts 256 from the global; otherwise it adds 256.
- `compute_angle_lookup_index`: Takes two signed components in d1 and d2, makes them absolute (swapping and setting a flag if d2 exceeds d1), shifts the larger right by 8 bits, divides it into the smaller to produce an index, then reads a word from a table at that doubled index.
- `compute_angle_lookup_no_offset`: Similar to the previous routine but uses an arithmetic shift right by 8 on the larger component instead of a logical shift, multiplies the final table-derived value by 182 instead of 183, and does not combine the result with a global variable or apply the 1025 offset.
- `reset_and_reinitialize_state`: Clears several global variables, runs a loop that repeatedly calls another routine while a returned word value is nonzero, then performs a second loop dividing 24576 by a decreasing counter starting at 83 and calling another routine each iteration until the quotient exceeds 8192 or the counter reaches zero.
- `run_frame_update_pipeline`: Checks two global conditions and calls a reset-and-handler routine when both are met.
- `reset_flag_and_call_handlers`: Clears a global variable to zero, calls another routine, then calls a second routine.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `spawn_sprites_from_table`: Reads four pairs of values from a global table via another routine, then stores source and destination pointers at offsets 80 and 84 of the structure in a6, sets dimensions and control words at offsets 100, 102, 64, 66, and 88, and loops four times advancing both pointers by fixed increments to configure multiple sprite entries.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_bitplanes`: Loops over a counter in d3, writing a copper-list word (d0 ORed with 240) to offset 64 of the structure in a6 and waiting for bit 6 of the byte at offset 2 to clear before storing 3332 at offset 88.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `send_copper_list_entries`: Loops over a counter in d3, writing each successive word from the table pointed to by register 60 (ORed with 2544) to offset 64 of the structure in a6, zeroing offset 66, waiting for bit 6 of the byte at offset 2 to clear, then storing 770 at offset 88.
- `frag_ext_add_move_rts`: Short code fragment that sign-extends d0, then adds d0 to a fixed memory address, then copies d0 to a fixed memory address, then copies an address to a fixed memory address, then copies 20 to a fixed memory address, then returns.
- `decrement_and_dispatch_counter`: Checks a global variable against zero and thirteen; if below thirteen or equal to itself it calls one routine, otherwise it decrements the global.
- `swap_pairs_and_process_entries`: Saves all registers, loads pointers to two tables, and loops while the next signed word read from the second table is non-negative.
- `update_random_and_toggle_table_entries`: Updates a global variable with a multi-step arithmetic hash involving XOR, shifts, and multiplication by constants, then derives an index from the result.
- `scatter_bytes_to_two_bitmaps`: Saves all registers, selects one of two source buffers based on whether d2 is zero, computes a byte offset from d0 and d1 using shifts and multiplies by 40, then calls a scatter routine twice with destination pointers loaded from two global addresses to copy data into two separate bitmap planes.
- `scatter_bytes_to_strided_rows`: Copies eight consecutive bytes from the source in a0 into four destination columns spaced 40 bytes apart, repeating for four iterations controlled by d2.
- `scatter_words_to_two_bitmaps`: Saves all registers, selects one of two source buffers based on a global word and a flag byte, computes an offset from d0 and d1 using shifts and multiplies by 40, then calls a word-scatter routine twice with destination pointers loaded from two global addresses to copy data into two separate bitmap planes.
- `scatter_words_to_strided_rows`: Copies nine consecutive 16-bit words from the source in a0 into four destination columns spaced 40 bytes apart, repeating for four iterations controlled by d2.
- `set_flags_from_dimension_thresholds`: Clears three 16-bit fields at offsets 0, 12, and 24 of the structure pointed to by a1.
- `update_game_state_and_pseudorandom`: Updates a game state variable, generates a pseudorandom number using a linear congruential generator with XOR and rotate operations, applies it to a counter clamped between zero and five, sets a flag in an indexed table, calls three subroutines with different source-destination pairs, then checks countdown and trigger flags to possibly call additional routines.
- `set_bitplane_scroll_patterns`: Computes a base address from d0 using shifts and adds an offset from a global pointer, then derives a bitmask by shifting 32768 right by the low nibble of d0.
- `fill_bitplane_pattern_blocks`: Loops 27 times, each iteration selecting a bitmask by rotating 2048 right by 2 and testing bits from a control value in d6 against a global threshold.
- `compare_and_branch_on_globals`: Saves all registers, loads a global variable into d7 and compares it against another global; if they are equal it branches forward.
- `copy_interleaved_byte_blocks`: Copies pairs of bytes from a source buffer in a0 to a destination buffer in a1, advancing the source by 22 bytes and the destination by 40 bytes per pair over 24 iterations.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `find_nearest_table_entry`: Iterates through a global table of entries with stride 35 words, computing the squared Euclidean distance from a coordinate pair in d0 and d1 to each entry's position at offsets 2 and 6.
- `process_sprite_table_entries`: Clears a global word, then iterates through a table of 32-byte entries starting at offset 16 from a base pointer, processing each entry whose first word is non-negative and whose field at offset 12 is zero by copying the value at offset 10 into offset 12.
- `decrement_active_entity_counters`: Walks a table of 8-word entries starting at a global address, checking each entry's status word at offset 0.
- `frag_lea_move_bmi_clr_bra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of the memory at an offset from a0 into a0, then copies the memory at an offset from a0 to d0, then branches if the last result was negative, then clears the memory at an offset from a0, then jumps to another point in the code, then returns.
- `initialize_position_and_call_table_lookup`: Clears two consecutive global words, negates a global word into another location, calls two sub-routines in sequence, adds two separate global words to the return values in d0 and d1, then calls a third sub-routine with those adjusted coordinates.
- `frag_moveq_bsr_subi_bne_rts`: Short code fragment that loads 1 into d4, then loads 10 into d5, then calls another routine, then subtracts 4096 from d2, then branches if the last result was not zero, then returns.
- `create_table_entry_with_coordinates`: Calls a nearest-entry search routine; if no entry is found it stores d3 as a type at offset 0 of the result table.
- `process_drop_zone_events`: Reads bounding-box coordinates and an identifier from a linked event list via a global pointer, checks whether the box overlaps a screen region defined by two global boundary values, then searches a dispatch table for a matching identifier.
- `check_entity_screen_bounds`: Iterates through a table of 14-byte entries starting at a fixed address, reading each entry's status word and four coordinate values.
- `sort_list_by_priority_key`: Walks a linked list of 12-byte entries via a global pointer, finding the entry with the smallest 32-bit value at offset 8.
- `frag_add_lsr_move_rts`: Short code fragment that adds d2 to d0, then shifts d0 right by 1, then copies d0 to a fixed memory address, then adds d3 to d1, then shifts d1 right by 1, then copies d1 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_move_movea_jsr_moveq_jmp`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies 1 to a3, then calls another routine, then copies a fixed memory address to a fixed memory address (2 times in a row), then loads 2 into d2, then jumps to another point in the code.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `activate_nearby_table_entities`: Scans a table of 20-byte entries checking whether each entry's position at offsets 11 and 12 falls within 200 units of two global coordinate values.
- `apply_camera_scroll_offset`: Checks whether a global mode variable equals 2; if so, subtracts d2 from a global counter, stores d2 and two coordinate values into consecutive globals, calls a setup routine, then calls another routine that returns updated screen coordinates which are written back to the two global position variables.
- `frag_move_rts_4`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_sf_tst_beq_cmpi_bne_st_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 6, then branches if the last result was not zero, then sets a fixed memory address to all ones, then returns.
- `initialize_and_load_resource`: Sets a byte at a fixed address to negative one and a word at another fixed address to 1, then saves registers, loads a source address, dimensions of 350 by 2, and a value of 45 into argument registers, and calls a loading routine before restoring registers.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `validate_coordinate_proximity_range`: Computes the difference between an input x-coordinate in d0 and a global reference, then checks whether both axis differences are within plus or minus 451.
- `blit_eight_rows_to_bitmaps`: Runs two identical loops of 9 iterations each, reading coordinate pairs from a table at a fixed address and calling a blit helper routine with destination addresses in the range 4f714 to 4f7a4.
- `invoke_blit_with_fixed_parameters`: Saves all data and address registers, loads constants into d2 through d7 (values 6, 1, 4, 2, 2, 12), sets a0 from d7, a2 from a global pointer, a3 to 320, a4 to 200, calls another routine via a library jump table entry, then restores all registers and returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies a fixed memory address to d0, then copies d0 to d4, then calls another routine, then copies d4 to a fixed memory address, then copies d0 to d4, then calls another routine, then copies d4 to a fixed memory address, then returns.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies d0 to d2, then copies d1 to d3, then copies a fixed memory address to d1, then copies a fixed memory address to d0, then jumps to another point in the code.
- `compute_scaled_coordinate_difference`: Calls two helper routines that each return a value, multiplies the first result by d0 and the second by d1 using signed multiply with right-shift of 15 bits for fixed-point scaling, then subtracts the second product from the first and returns the 16-bit difference in d0.
- `configure_sprite_display`: Clears a word-sized row at a computed table address, then writes sprite pointers, dimensions, and control words into fields of the structure in a6 based on values from d2 and d3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_of_zero_words`: Contains fourteen consecutive ori.b #0,d0 instructions that are actually zero-valued data words misinterpreted as code; this range serves as a data table referenced by address rather than executable logic, performing no operations or calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_repeated_display_block_entries`: Repeatedly stores a control word at offset 64 of the structure in a6 (built from d0 shifted and ORed with 2304 and 240), zeroes offset 66, conditionally writes a combined value to offset 88 based on bit 6 of byte at offset 2, stores a0 at offset 80 and a1 at offset 84, copies d1 to offsets 100 and 102, then advances a1 by 8000 bytes and increments d3 before repeating for multiple blocks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_of_zero_words_2`: Contains fifteen consecutive ori.b #0,d0 instructions that are actually zero-valued data words misinterpreted as code; this range serves as a data table referenced by address rather than executable logic, performing no operations or calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_display_entries_with_offset`: Repeatedly writes a control word to offset 64 of the structure in a6 (from d0 ORed with 240 or built as 2544), zeroes offset 66, conditionally stores a value at offset 88 from d3 shifted left 6 ORed with d2, saves a0 at offset 80 and a1-plus-8000 at offset 84, copies d1 to offsets 100 and 102, then advances a1 by 8000 for the next block iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_of_zero_words_3`: Contains thirteen consecutive ori.b #0,d0 instructions that are actually zero-valued data words misinterpreted as code; this range serves as a data table referenced by address rather than executable logic, performing no operations or calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_chip_memory_config`: Stores values into fields at offsets 64, 66, 80, 84, 88, 100, and 102 of the structure pointed to by a6, computes a combined value from d2 and d3 shifted left by six bits, conditionally stores it at offset 88 based on bit 6 of the byte at offset 2, advances a1 by 32768, and sets offset 64 to a constant with high nibble masked.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_of_zero_words_4`: Contains fourteen consecutive ori.b #0,d0 instructions that are actually zero-valued data words misinterpreted as code; this range serves as a data table referenced by address rather than executable logic, performing no operations or calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_control_flags_and_return`: Writes an immediate value with bits 4, 5, 7, 8, and 11 set into the word at offset 64 of the structure in a6, clears the word at offset 66 to zero, then computes a combined value by shifting d3 left by 6 bits and OR-ing it with d2.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs two instructions (btst.l, movep.w) and then falls through into the code that follows, with no return of its own.
- `check_bitplane_collisions_in_loop`: Calls two bitplane-test routines that compute a bitmask from d0 and check a bitmap plane table.
- `test_bitplane_collision_at_position`: Computes a bitmask from the low nibble of d0 by shifting 32768 right by that amount, then calculates an address into a bitmap plane table using coordinates from d0 and d1 scaled by a stride derived from d1.
- `count_set_bitplanes_at_position`: Copies a previous global word to another global, then computes the same bitmask and bitmap address as the collision test routine using d0 and d1.
- `dispatch_drawing_routines_by_flag`: Tests a global word flag and branches to a single drawing routine if nonzero; otherwise tests a byte flag to decide the order of two drawing sub-calls, then unconditionally calls three additional sub-routines for sprite variants and animation frame advancement before returning.
- `call_blitter_with_offset_adjustment`: Loads a base address into a0, checks a global word at offset 69252 and branches if nonzero.
- `conditionally_draw_with_drawing_routine`: Tests a global word and returns if it is zero.
- `draw_sprite_with_flag_check`: Tests a global word flag at offset a fixed address and exits if zero; otherwise loads two coordinate globals, applies offsets of -18 and +50 to d0 and d1 respectively, loads a fixed address into a0, sets d2 to 25 and d3 to 1, then checks another global byte at offset a fixed address and skips the drawing call if zero; otherwise subtracts 4 from d1 and calls the coordinate-and-draw routine.
- `draw_second_sprite_variant`: Tests a different global word flag at offset a fixed address and exits if zero; otherwise loads the same two coordinate globals, applies offsets of +6 and +50 to d0 and d1, loads a distinct fixed address into a0, sets d2 to 23 and d3 to 1, then checks the global byte at offset a fixed address and skips the drawing call if zero; otherwise subtracts 3 from d1 and calls the coordinate-and-draw routine.
- `update_explosion_animation_frame`: Advances an animation frame counter stored in a global variable, cycling it from 0 to 7 and resetting when it exceeds 7.
- `prepare_coordinates_and_call_drawing`: Loads a base address from a global variable, adds a scroll offset from another global, subtracts a third global value from d0, and loads two more word-sized globals into a3 and a4.
- `update_velocity_accumulate_position`: Stores d0 into a global, reads a 16-bit value twice, multiplies each by a result from two sub-calls, negates and doubles the products, adds them to two position accumulators, advances a pointer by 2, and resets it if the pointed-to word is non-negative.
- `process_object_list_screen_bounds`: Iterates over a linked list of object entries dispatched by type (1, 2, or 3), computes each object's screen position relative to a scroll offset using fixed-point multiplication, checks whether it falls within visible bounds against a viewport half-width of 180 pixels, and calls a coordinate-transform routine for on-screen objects before storing the result in a global variable.
- `clip_rectangle_to_viewport_bounds`: Takes a rectangle defined by d0-d1 (top-left) and d2-d3 (bottom-right), swaps coordinates if needed, then clips it against four global boundary values stored at offsets a fixed address through a fixed address using proportional interpolation to adjust edges that cross each boundary; if the resulting rectangle is fully inside all bounds it calls a blit routine, otherwise it exits without drawing.
- `update_scroll_position_and_objects`: Loops through a linked list of object entries, updating each object's scroll-relative position by adding a per-object speed value stored at offset 12 and multiplying it against base coordinates at offsets 2/6 and 4/8 to compute screen positions written to two global variables.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d4, then calls another routine, then copies d4 to a fixed memory address, then copies a fixed memory address to d4, then calls another routine, then copies d4 to a fixed memory address, then restores saved registers from the stack, then returns.
- `transform_coordinates_with_fixed_point`: Applies a 2D affine transformation to coordinates in d0 and d1 using fixed-point multiplication.
- `compose_bitplane_display_list`: Checks a global for change and if so calls a transform routine, then loops up to 49 times reading coordinate pairs from a table at a fixed address, validates them against screen bounds, computes a bitplane offset using stride 40 per row, ORs a mask into four planes spaced 8192 bytes apart, and writes the offset-mask pair into a display list buffer at a fixed address terminated by -1.
- `transform_with_scroll_and_scale_factors`: Performs a similar 2D affine transform as another routine but uses different global offsets for the origin (offsets 69362 and 69374) and adds extra constants: it adds a scroll value from offset 69358 to d2, subtracts 50 from d3 then adds a value from offset 69368.
- `frag_move_bsr_rts_3`: Short code fragment that copies a fixed memory address to d4, then calls another routine, then copies d4 to a fixed memory address, then copies a fixed memory address to d4, then calls another routine, then copies d4 to a fixed memory address, then returns.
- `transform_coordinates_by_scale`: Computes differences between input coordinates in d0/d1 and values at offsets 46 and 50 of the structure pointed to by d0, then multiplies these differences by scale factors read from two self-modifying code operands.
- `clamp_and_lookup_scaled_value`: Takes a value in d4, saves it, and checks if it equals 32768.
- `frag_neg_addi_bra`: Short code fragment that negates d4, then adds 16384 to d4, then jumps to another point in the code.
- `set_or_clear_bitplane_bits_by_mask`: Computes a byte offset from d1 using a lookup table, combines it with d0 shifted right by 3 to form a word address into a bitmap plane base from a global variable.
- `frag_or_move_lea_lsr_bcs_and_bra`: Short code fragment that merges d1 into d4, then copies d4 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then copies the memory at a0 to d4, then shifts d7 right by 1, then branches if the carry flag is set, then masks d4 with d2, then jumps to another point in the code.
- `frag_or_move_lea_lsr_bcs_and_bra_2`: Short code fragment that merges d1 into d4, then copies d4 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then copies the memory at a0 to d4, then shifts d7 right by 1, then branches if the carry flag is set, then masks d4 with d2, then jumps to another point in the code.
- `frag_or_move_lea_lsr_bcs_and_bra_3`: Short code fragment that merges d1 into d4, then copies d4 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then copies the memory at a0 to d4, then shifts d7 right by 1, then branches if the carry flag is set, then masks d4 with d2, then jumps to another point in the code.
- `frag_or_move_lea_movem_rts`: Short code fragment that merges d1 into d4, then copies d4 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then restores saved registers from the stack, then returns.
- `toggle_bitplane_bits_at_cell`: Computes a byte address in a global bitmap from coordinates in d0 and d1 using a stride of 40 bytes, then for each of four bitplanes at offsets 0, 8000, 16000, and 24000 from that address, sets or clears bit (15 minus the low nibble of d0) in the 16-bit word according to the corresponding bit in d7.
- `toggle_bitplane_bits_at_cell_variant`: Computes a byte address in a global bitmap from coordinates in d0 and d1 using a stride of 44 bytes, then for each of four bitplanes at offsets 0, 6348, 12760, and 19144 from that address, sets or clears bit (15 minus the low nibble of d0) in the 16-bit word according to the corresponding bit in d7.
- `frag_bset_move_btst_bne_bclr_bra`: Short code fragment that sets bit d3 of d4, then copies d4 to the memory at a0, then copies the memory at an offset from a0 to d4, then tests bit 1 of d7, then branches if the last result was not zero, then clears bit d3 of d4, then jumps to another point in the code.
- `frag_bset_move_btst_bne_bclr_bra_2`: Short code fragment that sets bit d3 of d4, then copies d4 to the memory at an offset from a0, then copies the memory at an offset from a0 to d4, then tests bit 2 of d7, then branches if the last result was not zero, then clears bit d3 of d4, then jumps to another point in the code.
- `frag_bset_move_adda_btst_bne_bclr_bra`: Short code fragment that sets bit d3 of d4, then copies d4 to the memory at an offset from a0, then adds 12760 to a0, then copies the memory at an offset from a0 to d4, then tests bit 3 of d7, then branches if the last result was not zero, then clears bit d3 of d4, then jumps to another point in the code.
- `frag_bset_move_movem_rts`: Short code fragment that sets bit d3 of d4, then copies d4 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `blit_bitmask_to_bitplanes`: Takes a source coordinate pair and size in d0-d3, computes a pointer into a bitplane graphics buffer via a global base address, extracts four bitmask nibbles from d7 rotated by the x-offset within an 8-pixel group, then loops over rows writing masked-and-ORed data into four interleaved bitplanes at offsets 0, 8192, 16384 and 24576 bytes apart.
- `tiny_adda_rts`: Small routine of 2 instructions that adds 40 to a0, then returns.
- `tiny_suba_rts`: Small routine of 2 instructions that subtracts 40 from a0, then returns.
- `frag_ror_bcc_rts`: Short code fragment that rotates d4 right by 1, then rotates d5 right by 1, then rotates d6 right by 1, then rotates d7 right by 1, then rotates d0 right by 1, then branches if the carry flag is clear, then returns.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 2 to a0, then returns.
- `frag_rol_bcc_rts`: Short code fragment that rotates d4 left by 1, then rotates d5 left by 1, then rotates d6 left by 1, then rotates d7 left by 1, then rotates d0 left by 1, then branches if the carry flag is clear, then returns.
- `tiny_subq_rts`: Small routine of 2 instructions that subtracts 2 from a0, then returns.
- `zero_fill_memory_block`: Zeroes a block of 12544 bytes (98 chunks of 128 bytes each) starting at offset 31524 from the base address passed in d0, by storing zero through all data and address registers via repeated movem decrements.
- `clear_structure_array_blocks`: Saves all registers, then zeroes seven data registers and six address registers.
- `increment_and_lookup_table_word`: If a global byte flag is nonzero, increments a global word counter and compares it against 48 and 24.
- `clamp_dual_axis_positions`: Calls another routine, then adds a global word delta to a position variable at offset a fixed address and clamps it between two boundary globals.
- `set_flag_and_update_counters`: Sets a global byte to -1, increments a global longword counter at offset a fixed address, and saves d0 on the stack.
- `swap_globals_and_index_table`: Swaps two adjacent global longwords at offsets a fixed address and a fixed address, then XORs a global word with 4.
- `frag_move_cmpi_beq_rts`: Short code fragment that copies 1 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was zero, then returns.
- `frag_move_rte`: Short code fragment that copies 3840 to a fixed memory address, then returns from the exception.
- `initialize_hardware_and_audio_tables`: Fills a block of memory starting at address 8 with 200 copies of a fixed pointer value, writes 33296 to DMACON and 49184 to INTENA to enable DMA and interrupts, stores several constant values into global variables, calls subroutines to initialize CIAB data direction and audio channel parameters, populates source word lists for audio playback, clears interrupt requests, and writes 65535 to POTGO.
- `initialize_data_structure`: Sets and clears specific bits in the CIAB peripheral data register, calls three subroutines, then writes several constant values including 1980 at offset 64, zero at offset 66, a pointer to a table at offset 80, minus one at offset 68, 124 at offset 84, and 2 at offset 88 into the structure pointed to by a6, then raises the interrupt priority level to 2 before returning.
- `frag_move_lea_clr`: Short code fragment that copies the memory just below a2 (moving a2 down) to d0, then copies 9984 to the status register, then loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then clears the memory at an offset from a6, then loads the address of a location in the code into a1, then loads the address of a fixed memory address into a0.
- `frag_movem_bra`: Short code fragment that copies several registers to or from memory (2 times in a row), then jumps to another point in the code.
- `write_audio_channel_parameters`: Writes eight specific word constants into a structure pointed to by a6 at offsets 256, 142, 144, 146, 148, 264, 266, and 150, setting values including 16896, 11393, 62657, 56, 208, two zeros, and 34272.
- `configure_audio_voice_parameters`: Writes the value 16896 to offset 256 of the structure in a6, then checks a global byte flag; if nonzero it calls subroutines to write audio channel parameters and populate source word lists, stores several constant values into globals, clears a flag, writes 32 to offset 150 of the structure in a6, and calls one more routine before returning.
- `build_copper_list_entries`: Loops four times writing pairs of 16-bit words into the buffer pointed to by a0: each pair consists of a y-coordinate starting at 224 and incrementing by 4, and a value read from a global variable whose upper and lower halves are stored separately.
- `set_audio_voice_frequency_and_volume`: Calls a setup subroutine, then writes specific values into the structure pointed to by a6: 26112 at offset 256, 8257 at offset 142, 16577 at offset 144, 48 at offset 146, and 220 at offset 148; stores several constants into global variables, calls a routine to populate dual source word lists, sets a volume-related field to 255, and writes 32 to offset 150 of the structure in a6.
- `build_dual_source_word_list`: Loops twice, each iteration writing eight words to the buffer in a0: pairs of incrementing offsets starting from 224 and high/low halves of two source addresses (one from a global longword at a fixed address, one initialized to a fixed address), with each address incremented by 12760 per iteration.
- `populate_single_source_word_list`: Loops four times, writing four words per iteration into the buffer in a0: pairs of incrementing offsets starting from 224 and high/low halves of a global longword at a fixed address that increases by 8000 each iteration.
- `frag_move_rts_5`: Short code fragment that copies a fixed memory address to the memory at an offset from a6, then copies the memory at an offset from a6 to d2, then returns.
- `frag_move_rts_6`: Short code fragment that copies 32767 to the memory at an offset from a6, then copies an address to a fixed memory address, then copies 49184 to the memory at an offset from a6, then returns.
- `initialize_audio_and_wait_sync`: Conditionally writes constants into a structure at offsets from a6 (including 41472 at offset 80, zero at offsets 100 and 102, 2544 at offset 64) and enters a busy-wait loop polling bit 6 of the byte at offset 2 of that structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `loop_with_memory_writes`: Performs repeated writes to offsets from a register and enters infinite loops based on memory and global variable checks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_display_and_wait_vblank`: Stores a value ORed with 240 into offset 64 of the structure in a6 and clears offset 66, then busy-waits until bit 6 of the byte at offset 2 is clear.
- `init_display_registers`: Saves d0 on the stack, copies a global pointer into offset 80 of the structure in a6 and writes 512 to offset 84, then clears words at offsets 100 and 102.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_unidentified_routine_2`: A routine consisting of 16 instructions with no available pseudo-code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_display_and_call_helper`: Stores a value ORed with 240 into offset 64 of the structure in a6, clears offset 66, then busy-waits until bit 6 at offset 2 is clear.
- `manipulate_hardware_and_globals`: Writes 16416 to the interrupt enable register, conditionally calls another routine when a global variable is nonzero, then calls two other routines.
- `clear_block_and_set_display_registers`: Clears ten longwords at the address in a0 by writing zeros through post-incremented a0, stores the original pointer into offset 80 and the advanced pointer into offset 84 of the structure in a6.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `modify_memory_via_pointer`: The routine uses a register as a pointer to write a value into a memory location.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_display_registers_and_wait`: ORs the low byte of d0 with 240 and stores the result into offset 64 of the structure in a6, then clears offset 66.
- `clear_table_and_initialize_offsets`: Clears ten longwords at the address in d0 by writing zeros through post-incremented a0, stores the original pointer into offset 80 and the advanced pointer into offset 84 of the structure in a6.
- `frag_lea_move_clr_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies 7 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_lea_dbra_rts`: Short code fragment that copies an address to a1, then copies 15 to d1, then copies a1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_button_flag_clear`: Busy-waits while bit two of a global flag is set, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_exception_vector_and_trap`: Loads the address of a data item eight bytes ahead into a0, stores that address into a low-memory absolute location at offset 128, then executes a software trap instruction number 0.
- `initialize_memory_blocks`: Raises the interrupt priority level, sets the stack pointer to chip RAM top, enables all DMA and interrupts by writing 32767 to DMACON and INTENA.
