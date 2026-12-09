# Game 5946 (alien world (1992)(hitec software)[cr nemesis]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05946). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (921632 top-level bytes in 52 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 16 of 16 units identical (bytes and relocations), 16 raw-word lines |
| Functions named and described | pass, 155 of 155 named (0 author symbols), 155 of 155 described (60 by rule, 58 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1644 of 1644 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 409234 bytes, 50 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3152 of 3153 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 291135 |
| code | 8686 |
| data | 610934 |
| padding | 8829 |
| unused | 2048 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:nemesis | 2 | 85 | 3 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:pal | 1 | 2 | 1 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:surge | 2 | 85 | 3 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 729 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 190 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 423 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 800 | 49 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:nemesis#unpacked | 1 | 158 | 19 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:surge#unpacked | 1 | 451 | 25 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev3.prg (raw code file, load address unknown) | 1 | 0 | 0 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:alien.prg#unpacked (raw code file, load address unknown) | 1 | 1 | 1 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev1.prg#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:intro.prg#unpacked (raw code file, load address unknown) | 1 | 218 | 5 |
| Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev2.prg#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:title.dat: Exploder Style Data File (xfd)-packed, unpacked with ancient (14348 -> 23760 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:alien.prg: Exploder Style Data File (xfd)-packed, unpacked with ancient (23484 -> 43102 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev1_3.dat: Exploder Style Data File (xfd)-packed, unpacked with ancient (9732 -> 16208 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev2_2.dat: Exploder Style Data File (xfd)-packed, unpacked with ancient (7920 -> 13616 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev1_1.dat: Exploder Style Data File (xfd)-packed, unpacked with ancient (21016 -> 33036 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev1.prg: Exploder Style Data File (xfd)-packed, unpacked with ancient (4400 -> 9320 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:intro.prg: Exploder Style Data File (xfd)-packed, unpacked with ancient (197852 -> 294736 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:end.dta: Exploder Style Data File (xfd)-packed, unpacked with ancient (80124 -> 97971 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:anim.prg: Exploder Style Data File (xfd)-packed, unpacked with ancient (46804 -> 78752 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev1_4.dat: Exploder Style Data File (xfd)-packed, unpacked with ancient (8896 -> 13494 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:alien.np: Exploder Style Data File (xfd)-packed, unpacked with ancient (70640 -> 86696 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev1_2.dat: Exploder Style Data File (xfd)-packed, unpacked with ancient (3460 -> 6782 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev2_1.dat: Exploder Style Data File (xfd)-packed, unpacked with ancient (17600 -> 27482 bytes)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev2.prg: Exploder Style Data File (xfd)-packed, unpacked with ancient (4308 -> 9622 bytes)
- runtime segment an address (play-rs-m1500-unpk02): 552 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 187 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 270 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 476 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:nemesis: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 22496 -> 38876 bytes), 18 of 18 windows confirmed in reference RAM, loaded at an address: recovered as u9
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:surge: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 2988 -> 5248 bytes), 3 of 3 windows confirmed in reference RAM, loaded at an address: recovered as u10
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev3.prg: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:alien.prg#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev1.prg#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:intro.prg#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- alien world (1992)(hitec software)[cr nemesis]/Alien World (1992)(HiTEC Software)[cr Nemesis].adf:lev2.prg#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-rs-m1500-unpk02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- 6 never-loaded region(s), 403986 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Alien World (1992)(HiTEC Software)[cr Nemesis].adf:intro.prg#unpacked (raw code file, load address unknown)

## Copy protection found

- none found

## Functions


### Alien World (1992)(HiTEC Software)[cr Nemesis].adf:nemesis

- `depack_packed_stream_backward`: Decodes a packed stream by calling a bit-reader refill and a multi-bit read routine, copying literal and back-reference runs backwards into memory.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Alien World (1992)(HiTEC Software)[cr Nemesis].adf:pal

- `frag_move_rts`: Short code fragment that copies 32 to a fixed memory address, then returns.

### Alien World (1992)(HiTEC Software)[cr Nemesis].adf:surge

- `depack_packed_stream_backward_2`: Decodes a packed stream by calling a bit-reader refill and a multi-bit read routine, copying literal and back-reference runs backwards into memory.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Alien World (1992)(HiTEC Software)[cr Nemesis].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `frag_bsr_rts_3`: Short code fragment that calls another routine (3 times in a row), then returns.
- `reset_custom_chips_and_copy`: Writes 32767 to the interrupt disable register, sets DMA control bits 4 through 8 and 0 through 3 with the enable bit, polls the vertical position byte until it equals 100, loads the copper pointer from the structure at a global location, writes zero to the copper jump strobe, then calls two other routines.
- `frag_movem_movea_clr_jsr_move_rts`: Short code fragment that saves registers on the stack, then copies an address to a1, then clears d0, then copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_move_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a fixed memory address, then copies 32767 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_move_ori_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then merges 49152 into d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies an address to a1, then copies 96 to a0, then copies 7 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies an address to a1, then copies 96 to a0, then copies 7 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `copy_relocation_table_via_supervisor`: Sets a global variable to 512, stores another routine's address into a global vector at offset 128 of the work memory, and executes a supervisor call trap.
- `pop_longs_from_stack`: Pops 120 consecutive longwords by predecrementing a0 and storing each value into d0, overwriting the previous result each time, leaving a0 decremented by 480 bytes.
- `reset_coppper_and_clear_stack`: Disables DMA and interrupts, sets up COP1 and COP2 jump addresses, enables them via COPJMP1, reads joystick/mouse fire buttons from CIAA_PRA, positions sprite pointer 0, then calls a helper that pops 120 longwords off the stack by predecrementing a pointer before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `blit_fill_and_periodic_table_copy`: Sets up a blitter fill operation with fixed source and destination pointers, a mask of all-ones, and a size of 597 words, then waits until the blitter is idle.
- `rotate_and_store_point_pairs`: Advances three global angle indices by their respective velocity values, masking each to a 512-entry range, then builds a local sine-cosine lookup table from those angles.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies 0 to the memory at an offset from a6 (2 times in a row), then copies an address to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then copies 8200 to the memory at an offset from a6, then returns.
- `frag_movea_move_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies 0 to the memory at an offset from a6 (2 times in a row), then copies an address to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then copies 13396 to the memory at an offset from a6, then returns.
- `rotate_and_accumulate_three_longs`: Reads three longs from a global block, rotates the second right by one bit and the third left by one bit, adds each rotated value back into its own global long, and adds both rotated values plus twice the first long into the first global long, then returns.
- `swap_globals_and_store_offset_words`: Rotates three consecutive global longwords by moving the first into d0, shifting the second and third down one slot, and storing the saved value into the last.
- `rotate_longwords_and_mirror_halves`: Rotates three consecutive global longwords by moving the first into a temporary register, shifting the second and third down one slot, and storing the temporary into the last.
- `handle_vblank_interrupt`: Checks whether bit 5 (vertical blank) is set in the custom interrupt request register; if so, acknowledges it, increments two global counters, then tests a third global flag and checks CIAA_PRA bit 6 (disk side-change or similar).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_tst_bsr_rte`: Short code fragment that copies 118 to a fixed memory address, then copies 55 to a fixed memory address, then copies 25 to a fixed memory address, then tests a fixed memory address, then copies 8192 to a fixed memory address, then calls another routine, then returns from the exception.
- `program_cia_timer_and_dma`: Writes 238 and 2 to the low and high timer registers of CIA-B timer A, stores a routine address in a global variable, and writes 25 to the CIA-B control register A. It then reads the CIA-B interrupt control register twice, writes 8192 to the interrupt request register, and writes the saved global variable value with bit 15 set to the DMA control register before returning.
- `program_audio_channels_and_timer`: Writes timer low byte 50 and high byte 46 to CIA-B timer A, stores a routine address in a global variable, configures the CIA-B control register, clears the interrupt request bit for bit 13, then sets the four audio channel pointers and lengths from entries in a local table at offsets 10, 38, 66, and 94 to custom chip registers.
- `initialize_cia_audio_and_find_max`: Disables and reconfigures CIA-B interrupt and timer registers, sets and clears custom chip interrupt enable and request bits, stores a routine address in a global variable, and configures the CIA-B control register.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `programs_cia_timer_and_dma`: Increments a global counter, then if it is not greater than itself loads the CIA-B timer A low and high registers with 232 and 3, sets the control register to 25, clears two global variables, calls four other routines and stores a constant in a global; otherwise it calls four other routines and stores 65535 in a global variable.
- `process_sprite_frame_and_dma`: Loads a sprite descriptor pointer from a table indexed by d1, combines high nibbles of two bytes at offsets 0 and 2 to index a graphics data table via a3, populating fields for pixel-data pointer, dimensions, and animation frame count in the descriptor.
- `adjust_coordinate_with_bounds_check`: Tests whether a word at offset 22 of the structure in a4 is nonzero; if so it reads the byte at offset 21 and either adds or subtracts it from the word at offset 16 depending on the sign flag at offset 20.
- `update_coordinate_data`: Calculates a new value using bitwise operations and multiplication from a structure, updates a field in that structure, and stores the result in another field.
- `dispatch_sprite_behavior_type`: Reads the low nibble of the behavior-type byte at offset 2 of the structure in a4 and branches to one of several handlers.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_move_andi_add_jmp`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a4 to d0, then masks d0 with 15, then adds d0 to d0, then jumps to another point in the code.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `set_global_flag_and_store_decremented`: Writes the byte value 1 to a global variable, then reads the byte at offset 3 of the structure in a4, subtracts one, and stores the result into another global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_chain_load`: Sets the supervisor state via an OS call, raises the interrupt mask to level 7, disables all DMA and interrupts by writing 32767 to both DMACON and INTENA, and sets bit 1 of CIAA_PRA.
- `build_pointer_table_from_index_2`: Loops six times writing pairs of word halves derived from the input value into consecutive 8-byte entries of a local table, stepping by the input each iteration.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to the memory at an offset from a0, then calls another routine, then copies 32767 to the memory at an offset from a6, then returns.
- `frag_lea_cmpi_bne_rts`: Short code fragment that loads the address of a fixed memory address into a6, then compares the memory at an offset from a6 with 46, then branches if the last result was not zero, then compares the memory at an offset from a6 with 46, then branches if the last result was not zero, then returns.
- `reset_keyboard_via_cia_timer`: Tests bit 3 of the CIA-A interrupt control register; if set it reads the CIA-A serial data register, clears the interrupt request, writes 56 to the timer low byte and 1 to the timer high byte, sets the serial data register to all-ones, then writes 81 to the control register.
- `frag_movem_lea_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then copies d0 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then copies d2 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `frag_jsr_moveq_rts`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `initialize_structure_from_descriptor_and`: Sets bits in a byte pointed to by a6, decrements a value on the stack by a constant and tests the result.
- `frag_moveq_move_bra`: Short code fragment that loads 247 into d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_movem_lea_bsr_bmi_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then calls another routine, then branches if the last result was negative, then calls another routine (2 times in a row), then copies the memory at an offset from a5 to d0, then restores saved registers from the stack, then returns.
- `copy_block_unpack_nibbles_verify_header`: Sets a word at offset 18 of the structure in a5 to 1, calls two subroutines, then copies 256 longwords from the source pointer at offset 8 to the destination pointer at offset 4.
- `search_table_for_matching_entry`: Calls another routine with the pointer at offset 0 of a5 and a local buffer as arguments, then loads the pointer at offset 4 of a5 plus an offset of 152 into a search pointer.
- `find_matching_entry`: Increments the pointer in a0 by 16, then enters a loop controlled by d7 that branches to another location; otherwise it sets d0 to zero and returns.
- `copy_string_limited`: Copies characters from a source to a destination until a null terminator or a newline character is encountered, up to a maximum of ten characters.
- `frag_move_clr_dbra_rts`: Short code fragment that copies d0 to the memory at an offset from a5, then copies d7 to the stack, then copies 999 to d7, then copies 3840 to a fixed memory address, then clears a fixed memory address, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `reset_joystick_and_disable_dma`: Enables DMA channels by writing to the DMACON register, sets CIAB port B data direction to all outputs, then clears bit 7 and a computed bit in the port B data register.
- `frag_move_btst_beq_subq_bne_rts`: Short code fragment that copies an address to d7, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then subtracts 1 from d7, then branches if the last result was not zero, then returns.
- `write_ciab_parallel_port`: It is an eleven-instruction routine that writes to the CIAB parallel port B register at custom+0.
- `compare_fields_set_flag`: Compares the word at offset 18 with the word at offset 16 of the structure in a5 by repeatedly halving both values and calling different routines depending on which is larger.
- `frag_bset_btst_beq_bsr_bra_clr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears the memory at an offset from a5, then returns.
- `frag_bset_bsr_subq_rts`: Short code fragment that sets bit 1 of a fixed memory address, then calls another routine, then subtracts 2 from the memory at an offset from a5, then returns.
- `frag_bclr_bset_bsr_rts`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bclr_bsr_addq_rts`: Short code fragment that clears bit 1 of a fixed memory address, then calls another routine, then adds 2 to the memory at an offset from a5, then returns.
- `frag_movem_move_lea_addi_cmp_beq_dbra_r`: Short code fragment that saves registers on the stack, then copies 65534 to d6, then loads the address of a fixed memory address into a6, then copies the memory at an offset from a6 to d7, then adds 64 to d7, then compares d7 with the memory at an offset from a6, then branches if the last result was zero, then loops back while counting down d6, then restores saved registers from the stack, then returns.
- `unpack_interleaved_words_and_verify`: Compares two 16-bit counters at offsets 16 and 20 of a structure in a5; when they differ and a helper returns non-negative, it scans a table for a matching entry using the low nibble of the counter as an index.
- `configure_disk_drive_timing`: Writes successive values to ADKCON to set disk drive speed and motor timing, selecting a higher value if the word at offset 18 of the structure in a5 is at least 80.
- `decompress_chunk_into_output_buffer`: Divides the word at offset 48 of the structure in a5 by 6, storing the quotient at offset 18 and the remainder at offset 50, then calls two subroutines.
- `frag_movea_move_dbra_addi_subi_rts`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d7, then adds 1024 to the memory at an offset from a5, then subtracts 1024 from the memory at an offset from a5, then returns.
- `call_function_update_pointer`: Stores a byte from offset 12 of the object in a0 into offset 38 of the structure in a5, then loads a pointer from offset 30 of that structure into a0.
- `frag_move_subq_beq`: Short code fragment that copies the memory at an offset from a5 to d6, then copies the memory at a1 (advancing a1) to d0, then subtracts 1 from d7, then branches if the last result was zero.
- `frag_cmp_beq_move_tst_bne_rts`: Short code fragment that compares d0 with d6, then branches if the last result was zero, then copies d0 to the memory at a0 (advancing a0), then tests d7, then branches if the last result was not zero, then returns.
- `frag_moveq_move_subq_beq`: Short code fragment that loads 0 into d0, then copies the memory at a1 (advancing a1) to d1, then subtracts 1 from d7, then branches if the last result was zero.
- `frag_move_subq_beq_2`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then subtracts 1 from d7, then branches if the last result was zero.
- `frag_move_subq_bne_tst_rts`: Short code fragment that copies d1 to the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then tests d7, then branches if the last result was not zero, then returns.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a2, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a2, then jumps to another point in the code.
- `frag_lea_move_cmpi_bcs_rts`: Short code fragment that loads the address of a location in the code into a2, then copies a2 to the memory at an offset from a5, then compares the memory at an offset from a5 with 1024, then branches if the carry flag is set, then copies d0 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then returns.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a2, so the target is only known at run time.
- `reset_disk_drive_and_read_sector`: Saves all registers, zeroes 10 words of a local structure, stores the AmigaOS base address and input pointer into it, then resets the disk subsystem by writing to DSKSYNC, DMACON, ADKCON and CIAB PRB.
- `update_timer_set_direction_flag`: Reads a word from offset 1002 of the custom chip area via a6, stores d0 into that location, and clears bit 1 of the byte pointed to by a5.
- `frag_bsr_bclr_nop_bset_move_dbra_rts`: Short code fragment that calls another routine, then clears bit 0 of the memory at a5, then pauses for one no-operation step, then sets bit 0 of the memory at a5, then copies 12288 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `process_level_data_and_unpack_block`: Tests bit 5 of a hardware register at offset 3841 from a5 and returns immediately if set.
- `bk_refill_bit_buffer_3`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `rotate_bits_through_carry`: Decrements d1 by one as a loop counter and clears d2.
- `process_level_data_and_check_bitplanes`: Processes level data by dividing an input value by 11, storing results at offsets 1002 and 1006 of a structure in a6, then conditionally sets bit 2 of a byte pointed to by a5.
- `load_library_and_jump_chip`: Calls two routines through a library base at address 5120 with PC-relative data addresses as arguments, then calls a third routine through the same base with a chip memory address of an address.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### Alien World (1992)(HiTEC Software)[cr Nemesis].adf:nemesis#unpacked

- `frag_jmp_bsr_rts`: Short code fragment that jumps to another point in the code, then calls another routine, then returns, then calls another routine, then returns.
- `frag_bsr_rts_4`: Short code fragment that calls another routine (3 times in a row), then returns.
- `reset_custom_chips_and_copy_2`: Writes 32767 to the interrupt disable register, sets DMA control bits 4 through 8 and 0 through 3 with the enable bit, polls the vertical position byte until it equals 100, loads the copper pointer from the structure at a global location, writes zero to the copper jump strobe, then calls two other routines.
- `frag_movem_movea_clr_jsr_move_rts_2`: Short code fragment that saves registers on the stack, then copies an address to a1, then clears d0, then copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_move_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a fixed memory address, then copies 32767 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_move_ori_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then merges 49152 into d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies an address to a1, then copies 96 to a0, then copies 7 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_dbra_rts_4`: Short code fragment that saves registers on the stack, then copies an address to a1, then copies 96 to a0, then copies 7 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `adjust_counter_and_clamp_to_maximum`: Reads a byte at offset 3 of the structure in a4; if nonzero it stores that value at offset 21 and clears offset 3.
- `clamp_counter_to_maximum`: Subtracts the value in d0 from a word at offset 16 of the structure in a4, then compares that result with the word at offset 22; if the result is less than the maximum, it copies the maximum into offset 16 and clears offset 22.
- `compute_scaled_offset_add_position`: Reads a byte from offset 3 of the structure in a4 and stores it into offset 24 if nonzero.
- `frag_sub_move_lsr_andi_add_rts`: Short code fragment that subtracts d2 from d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a4 to d0, then shifts d0 right by 2, then masks d0 with 60, then adds d0 to the memory at an offset from a4, then returns.
- `search_table_find_threshold_entry`: Reads the low nibble of the byte at offset 3 of the structure in a4, doubles it as an index into a table of 36 word entries starting at a PC-relative address.
- `frag_move_rts_3`: Short code fragment that copies an indexed entry from a0 to the memory at an offset from a5, then returns.
- `decrement_and_clamp_word`: Subtracts a byte value from a 16-bit word at a specific offset in a structure, clamps the result to a minimum value of 113, and stores the final result.
- `frag_moveq_move_add_cmpi_bmi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then adds d0 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then compares d0 with 856, then branches if the last result was negative, then copies 856 to the memory at an offset from a4, then copies the memory at an offset from a4 to the memory at an offset from a5, then returns.
- `frag_bmi_move_moveq_rts`: Short code fragment that branches if the last result was negative, then copies 64 to the memory at an offset from a4, then loads 0 into d0, then copies the memory at an offset from a4 to d0, then copies d0 to the memory at an offset from a5, then returns.
- `frag_ori_jsr_move_subq_rts`: Short code fragment that merges 5 into d1, then calls another routine, then copies 1 to a fixed memory address, then copies the memory at an offset from a4 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then returns.

### Alien World (1992)(HiTEC Software)[cr Nemesis].adf:surge#unpacked

- `initialize_hardware_load_programs`: Sets up the supervisor stack pointer, calls SuperState through the exec base, raises the interrupt priority to 7, clears zeroed memory at address zero and the exec base pointer, then disables interrupts and DMA by writing 32767 to INTENA and DMACON.
- `build_pointer_table_from_index`: Builds six pointer halves that step by the input value in d0, writes a decimal digit derived from dividing the input by 40 into a text location, copies sixteen words from a table selected by the input multiplied by 6, and sets fixed words in the state record via a6.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to the memory at an offset from a0, then calls another routine, then copies 32767 to the memory at an offset from a6, then returns.
- `wait_for_vpos_then_reset_disk`: Waits until byte 6 of the custom chip region (vertical position) equals decimal 46, then checks bit 3 of a CIA interrupt control register; if set it saves registers, reads and clears CIA interrupt request and data registers, writes to CIA timer and serial data registers, computes a value from the read byte into d7, and finally writes 8 to the DMA control request register before restoring registers.
- `frag_movem_lea_move_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then copies d0 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then copies d2 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `process_fragment_via_table`: Called during fragment movement and pointer-table construction, this routine calls a table search using the pointer at offset 0 of the structure in a5 and a local buffer, then loads a pointer from offset 4 of the structure plus an offset.
- `frag_movem_lea_bsr_bmi_move_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then calls another routine, then branches if the last result was negative, then calls another routine (2 times in a row), then copies the memory at an offset from a5 to d0, then restores saved registers from the stack, then returns.
- `load_and_unpack_level_data`: Sets a counter at offset 18 of the structure in a5 to 1, calls two subroutines, then copies 256 longwords from a source pointer at offset 8 into a destination buffer at offset 4.
- `compare_structure_entries`: Compares a structure's first longword, second longword, and short value against corresponding values in a table of entries, returning a pointer to the matching entry or zero after fifty-four comparisons.
- `copy_string_limited_2`: Copies characters from a source to a destination until a null terminator or a newline character is encountered, up to a maximum of ten characters.
- `frag_move_clr_dbra_rts_2`: Short code fragment that copies d0 to the memory at an offset from a5, then copies d7 to the stack, then copies 999 to d7, then copies 3840 to a fixed memory address, then clears a fixed memory address, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `configure_disk_dma_and_clear_bit`: Loads the custom chip base into a6, reads a word at offset 56 of the structure in a5 plus 3 as a bit index, writes decimal 33296 to DMACON at offset 150, sets CIAB_PRB to all-ones then clears bit 7 and the computed bit.
- `wait_for_cia_bit_clear`: Loops up to an address times while bit 5 of the CIAA peripheral data register remains set, decrementing a counter each iteration.
- `set_flag_by_parity_of_field`: Compares two word fields at offsets 18 and 16 of the structure in a5 by repeatedly halving both; if one is smaller it calls one routine, otherwise another.
- `frag_bset_btst_beq_bsr_bra_clr_rts_2`: Short code fragment that sets bit 1 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears the memory at an offset from a5, then returns.
- `frag_bset_bsr_subq_rts_2`: Short code fragment that sets bit 1 of a fixed memory address, then calls another routine, then subtracts 2 from the memory at an offset from a5, then returns.
- `frag_bclr_bset_bsr_rts_2`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bclr_bsr_addq_rts_2`: Short code fragment that clears bit 1 of a fixed memory address, then calls another routine, then adds 2 to the memory at an offset from a5, then returns.
- `wait_for_vpos_offset_sixtyfour`: Saves d6 and d7 on the stack, loads the custom chip base into a6, then loops up to 65534 times reading byte 6 of the vertical position register.
- `unpack_and_checksum_words`: Compares two stored counters at offsets 16 and 20 of the structure in a5, returning early if they match or if a sign test fails.
- `init_disk_and_wait_for_interrupt`: Writes successive values to ADKCON at offset 158 of the custom chip registers, conditionally selecting a higher rate when a field in a5 exceeds 80.
- `decompress_chunk_into_buffer`: Divides a word at offset 48 of the structure in a5 by 6, stores the quotient at offset 18 and remainder at offset 50, then calls two subroutines.
- `frag_cmp_beq_move_tst_bne_rts_moveq_sub`: Short code fragment that compares d0 with d6, then branches if the last result was zero, then copies d0 to the memory at a0 (advancing a0), then tests d7, then branches if the last result was not zero, then returns, then loads 0 into d0, then copies the memory at a1 (advancing a1) to d1, then subtracts 1 from d7, then branches if the last result was zero.
- `frag_move_subq_beq_3`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then subtracts 1 from d7, then branches if the last result was zero.
- `fill_buffer_with_repeated_byte_pattern`: Stores byte d1 repeatedly into the buffer pointed to by a0 for d0 iterations using a decrement-and-branch loop.

### Alien World (1992)(HiTEC Software)[cr Nemesis].adf:alien.prg#unpacked (raw code file, load address unknown)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### Alien World (1992)(HiTEC Software)[cr Nemesis].adf:intro.prg#unpacked (raw code file, load address unknown)

- `decompress_and_copy_memory_block`: Clears a 16000-byte block at chip memory, then applies an XOR-based decompression from a packed source using opcodes for zero-terminated runs, absolute-offset patches, and two-byte offset patches.
- `initialize_audio_block_table`: Fills a table of eight entries starting at a local data area, each entry consisting of a 16-bit address value and a 16-bit increment of 40, building a sequence of addresses spaced 40 bytes apart from a base.
- `configure_audio_dma_channels`: Checks a counter at offset 4 of the structure in a4 against d0 and clears it if exceeded.
- `populate_pointer_table_and_call`: Stores four pointers into consecutive slots of a table in memory, each pointer referencing successive entries spaced 18 bytes apart starting from a local data block.
- `select_and_copy_audio_block`: Tests the sign word at offset 16 of successive table entries; the first negative entry selects a power-of-two mask (1, 2, 4, or 8) which is ORed into a field at offset 14 of the structure in a4.
