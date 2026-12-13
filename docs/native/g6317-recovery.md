# Game 6317 (lethal zone (1991)(infernal byte systems)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06317). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922432 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 66 raw-word lines |
| Functions named and described | pass, 158 of 158 named (0 author symbols), 158 of 158 described (58 by rule, 84 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2671 of 2671 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4096 bytes, 10 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5172 of 5172 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 512 |
| code | 32968 |
| data | 725134 |
| padding | 490 |
| unused | 163328 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lethal Zone (1991)(Infernal Byte Systems).adf:bootblock | 1 | 182 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 928 | 69 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3776 | 63 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 42 | 1 |
| Lethal Zone (1991)(Infernal Byte Systems).adf bytes 11264-12288 (code never loaded by a reference run) | 1 | 154 | 7 |
| Lethal Zone (1991)(Infernal Byte Systems).adf bytes 464384-464896 (code never loaded by a reference run) | 1 | 61 | 1 |
| Lethal Zone (1991)(Infernal Byte Systems).adf bytes 467456-468480 (code never loaded by a reference run) | 1 | 23 | 1 |
| Lethal Zone (1991)(Infernal Byte Systems).adf bytes 473088-474624 (code never loaded by a reference run) | 1 | 6 | 1 |

## Cases handled

- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: custom-format (non-DOS) disk, 1439 non-empty blocks: matched against track-loaded segments
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 494 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2031 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: bytes 11264-12288 look like code no run loaded: recovered position-independently (load address unknown)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: bytes 464384-464896 look like code no run loaded: recovered position-independently (load address unknown)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: bytes 467456-468480 look like code no run loaded: recovered position-independently (load address unknown)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: bytes 473088-474624 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: 4 logged loads cover 4096 bytes of the image
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: 27 track-loaded blocks found in recovered runtime segments and classified through them
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.043, entropy 2.00)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 37-40 (bytes 18944-20992) outside the filesystem hold data, not code (opcode density 0.004, entropy 1.74)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 217-229 (bytes 111104-117760) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.79)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 233-682 (bytes 119296-349696) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.04)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 689-894 (bytes 352768-458240) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.64)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 898-900 (bytes 459776-461312) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.83)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 916-916 (bytes 468992-469504) outside the filesystem hold data, not code (opcode density 0.059, entropy 5.52)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 928-929 (bytes 475136-476160) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.12)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 931-938 (bytes 476672-480768) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.79)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 1309-1417 (bytes 670208-726016) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.89)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 1419-1527 (bytes 726528-782336) outside the filesystem hold data, not code (opcode density 0.009, entropy 7.04)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 1529-1539 (bytes 782848-788480) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.39)
- lethal zone (1991)(infernal byte systems)/Lethal Zone (1991)(Infernal Byte Systems).adf: blocks 1738-1738 (bytes 889856-890368) outside the filesystem hold data, not code (opcode density 0.016, entropy 1.87)
- 1 never-loaded region(s), 1536 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 248832 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lethal Zone (1991)(Infernal Byte Systems).adf:bootblock

- `load_boot_code_via_trap`: Loads the PC-relative address of data immediately following this routine into a0, stores that pointer to an absolute address at 128 in chip RAM, then executes a software trap to transfer control to the Kickstart or operating system.
- `copy_code_and_clear_then_jump`: Copies 69 bytes from a source table referenced via PC-relative addressing to absolute address an address using a byte-copy loop, then writes 21 longwords of zero starting at absolute address an address, and finally jumps unconditionally to the first copied destination address.
- `frag_jsr_move_jmp`: Short code fragment that calls another routine (2 times in a row), then copies 7 to a fixed memory address, then jumps to another point in the code.
- `frag_move_lea_clr_bsr_rts`: Short code fragment that copies 16384 to a fixed memory address, then loads the address of a location in the code into a4, then clears the memory at an offset from a4 (2 times in a row), then copies 1 to the memory at an offset from a4, then calls another routine (2 times in a row), then copies 49152 to a fixed memory address, then returns.
- `configure_dma_transfer_blocks`: Sets up two DMA transfer configurations by loading a source address into a3, a parameter block pointer into a4, and constants 2 then 0 into d6 with 5632 into d7, calling a shared setup routine for each.
- `loads_disk_data_via_dma`: Disables DMA channels by writing 16384 to DMACON, then re-enables them with 33296 and configures interrupt settings.
- `configure_disk_registers_and_decode_data`: Sets Amiga custom chip disk control registers (disk sync, length, path, audio) and clears an interrupt request bit, then calls another routine to perform further setup.
- `store_code_and_delay`: Stores a fixed code byte in a global and then runs a fixed countdown delay loop before returning, touching a CIA port register.
- `frag_btst_beq_ori_bclr_bset_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then merges 7 into a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `step_motor_toggling_ciab_bits`: Clears bit 2 of CIAB port B, conditionally sets it based on d6 bit 0, then compares two values shifted right by one in a loop; when they differ and the second is negative it calls another routine that toggles bits 1 and 0 of CIAB port B four times per iteration before decrementing the first value and repeating.
- `toggle_ciab_prb_bits_and_count`: Performs four read-modify-write cycles on CIAB port B, toggling bit 1 and bit 0 in sequence (clear bit 1, set bit 0, clear bit 0, set bit 0), then either increments a counter in d3 and branches to another routine, or decrements the counter in d3, calls another routine, and loops back.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 3100 to d0, then pauses for one no-operation step (3 times in a row), then loops back while counting down d0, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (3 times in a row), then copies 247 to a fixed memory address, then copies 45056 to d0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `dispatch_audio_command_word`: Extracts a four-way slot index from bits 8-9 of the input word and checks whether that slot is busy; if free, it stores the command byte and parameter bytes into the slot's fields at offsets within the channel state block, branching on the opcode value to handle different command types including note-on, volume set, stop, and effect commands.
- `decrement_counter_and_retry_commands`: Loads a pointer to a command table via PC-relative addressing into a5 and copies the structure pointer from offset 0 of a6 into a4.
- `execute_fragment_command_byte`: Reads a command byte at offset 72 of the structure in a0, wrapping it to negative one when it equals two hundred fifty-four, then fetches a four-byte entry from a pointer table at offset 40 indexed by a word counter at offset 104 and stores it into offset 40 of the structure in a6.
- `check_channel_state_and_call`: Compares a byte at offset 72 of the structure in a0 against 129, branching away if equal.
- `frag_tst_beq_cmpi_subi_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a0 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 255 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_subi_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a0, then copies the memory at an offset from a6 to the memory at an offset from a0, then jumps to another point in the code.
- `read_command_byte_and_resolve_pointer`: Reads a byte from offset 37 of the structure in a6, masks it with 127, and stores the result as a byte at offset 72 of the structure in a0.
- `frag_move_bra_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a0, then jumps to another point in the code, then copies 255 to the memory at an offset from a0, then returns.
- `frag_move_tst_bne_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `advance_fragment_command_pointer`: Saves the current pointer at offset 40 and word at offset 104 of the structure in a0, then reads a command byte from offset 41 of the structure in a6, masks it with 127, stores it at offset 72 of a0, looks up a four-byte entry in a table at offset 1024 relative to a4 using that value shifted left by two, adds the base address of a4, and writes the result back to offset 40.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `initialize_entity_direction_state`: Checks a global initialization flag; if unset, sets it and copies speed values from offsets 43, 41 into offsets 25, 26, 27 of the structure in a6, then compares offset 24 against offset 25 to set a direction byte at offset 28 to positive one, negative one, or zero.
- `frag_move_clr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `parse_level_trigger_definitions`: Clears a bit-mask flag at offset minus one of the structure in a6, then switches on a command word at offset 802 of a level entry indexed by a slot number from the structure in a5; commands update fields such as trigger indices and counters in both structures before falling through to shared processing.
- `load_channel_entries_and_process`: Loads four channel entries from a selected block into record fields, as the neighbouring routine does, then continues with further field updates.
- `frag_bsr_clr_lea_move_movem_rts`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then loads the address of a location in the code into a1, then copies 2 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `frag_move_bra_3`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addi_bra`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then copies the memory at a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addi_bra_2`: Short code fragment that copies the memory at a0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `init_entity_direction_and_load_channels`: Increments a 16-bit counter at offset 4 of the record in a5, then if a global flag is clear sets it and initializes direction fields at offsets 25 through 28 of the entity structure in a6 from bytes in a0, comparing current versus target direction to set or negate a direction multiplier.
- `frag_move_clr_bra_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then clears the memory at an offset from a1, then jumps to another point in the code.
- `frag_subi_ori`: Short code fragment that subtracts 1194 from the memory at a6, then merges 178 into d0, then merges 196 into d0, then merges 210 into d0.
- `initialize_audio_channels_sequentially`: Loads three PC-relative addresses into a6, a5, and a4 (pointing to chip memory at offset 160), then calls another routine three times in sequence, advancing a5 by 4 bytes and a4 by 16 bytes between each call to process successive audio channel records.
- `execute_fragment_state_machine`: Reads a 16-bit state word at offset 2 of the record in a5, decrements a countdown at offset 256 when negative, and calls three subroutines.
- `frag_clr_move_bra`: Short code fragment that clears the memory at an offset from a5 (3 times in a row), then copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `frag_move_andi_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with an address, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then copies d0 to the memory at a4, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `decrement_timer_and_copy_position`: Copies a word from offset 42 of the structure in a6 to offset 66 of the record in a5, then branches away; subsequent paths test and decrement a byte at offset 98 of the record, setting it to minus one when zero or copying a decremented byte from offset 41 of a6 into offset 98 while storing a word from offset 42 of a6 into offset 64.
- `compute_output_from_indexed_table`: Reads a byte at offset 41 of the structure in a6, masks it with 127, shifts left by 2 and adds the result to a base pointer loaded from offset 0 of a6.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a5, then returns.
- `compute_sprite_x_coordinate`: Adds a byte at offset 41 of a6 to a byte at offset 17 of a5, masks to 8 bits, doubles the result as a word index into a table loaded via PC-relative addressing, reads a word from that table, adds a sign-extended word from offset 34 of a5 and a word from offset 42 of a6, then stores the sum at offset 160 of a5; if a word at offset 192 is zero it also writes the same value to offset 6 of a4.
- `compute_sprite_x_from_direction`: Reads a byte at offset 41 of a6, masks with 255, doubles it as a word index into a PC-relative table, reads a word from that table, adds a word from offset 42 of a6, and stores the result at offset 160 of a5; if a word at offset 192 is nonzero it branches away, otherwise it also writes the computed value to offset 6 of a4 before branching.
- `frag_move_tst_bne_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `set_sprite_flags_and_copy_position`: Reads a byte at offset 41 of a6, masks with 254 and stores it at offset 146 of a5, then shifts right by one and stores the result at offset 147; copies a byte from offset 43 of a6 to offset 128 of a5, sets byte at offset 129 to 1, and if a word at offset 192 is zero writes the word from offset 160 of a5 to offset 6 of a4 and clears the word at offset 144.
- `frag_move_asl_add_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then shifts d0 left by 1, then adds the memory at an offset from a5 to d0, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (4 times in a row), then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_ext_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then sign-extends d0, then copies the memory at an offset from a5 to d1, then adds d0 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at a4, then jumps to another point in the code.
- `frag_move_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a5 to d1, then adds d0 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5 (3 times in a row), then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_beq_cmpi_subi_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was zero, then compares the memory at an offset from a5 with 255, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies 255 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_subi_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a5, then returns.
- `save_and_reload_target_position`: Copies a longword from offset 48 of a5 to offset 224 and a word from offset 64 to offset 240, then reads a byte at offset 41 of a6, masks with 127, indexes into a pointer array from offset 0 of a6 scaled by 4, reads a longword at offset 1536 of the entry, adds the base pointer, and stores the result back at offset 48 of a5 along with a word from offset 42 of a6 into offset 64 before branching away.
- `frag_move_bra_11`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_move_andi_add_lsr_sub_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 65535, then adds d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at a4, then shifts d0 right by 1, then subtracts d0 from the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_12`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then copies the memory at an offset from a6 to the memory at a4, then copies 1 to the memory at an offset from a5, then copies 1 to the memory at an offset from a4, then jumps to another point in the code.
- `accumulate_position_with_timer`: If the flag byte at offset 146 of the record in a5 is nonzero, adds the signed byte at offset 128 to the short accumulator at offset 144 and sums it with the short at offset 160, storing the result into word offset 6 of the structure in a4 when the short at offset 192 is zero.
- `decrement_timer_and_accumulate`: When a flag byte in the record at A5 is set, adds a byte value to a short accumulator and, if a companion field is zero, mirrors the sum into a second record; it then decrements a counter byte and, at zero, reloads it from a companion byte and inverts and increments a byte field.
- `advance_position_with_wrap_check`: If the short at offset 192 of the record in a5 is nonzero, decrements the countdown byte at offset 131 and returns unless it reaches zero, at which point it reloads the countdown from the flag byte at offset 130.
- `countdown_and_clamp_byte_field`: When the flag byte at offset 112 of the record in a5 is nonzero and the countdown byte at offset 113 is already zero, copies the flag value into the countdown byte, then compares the byte at offset 114 against the current value at offset 96.
- `dispatch_command_into_slot_table`: Splits an input word into a four-way slot index and stores a command byte into that slot's fields.
- `reset_audio_channel_state`: Clears several fields in the state block pointed to by A6, loads four channel entries from a selected block indexed by a masked field at offset 30 into global audio variables, clamps a volume value exceeding 15 and sets a flag when so, then loops over eight slots writing default values into a table.
- `compare_and_set_direction_flag`: Tests a word at offset 46 of the structure in a6, returning early if zero.
- `frag_move_clr_movem_rts`: Short code fragment that copies 0 to the memory at an offset from a6, then clears the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `load_address_table`: Stores four addresses from a table into offsets 4, 8, 12, and 16 of a structure in a0, then restores a1 from the stack and returns.
- `reset_game_state_flags`: The routine sets a global variable to one, clears another global variable, and clears a two-byte field via an uninitialized pointer.
- `load_table_entry`: Sets a 16-bit word at offset 64 of a structure in a6 to one, uses a value in d0 to fetch a 32-bit longword from a table into offset 68 of a structure in a5, clears offset 132 of a5, and sets offset 102 of a5 to all ones.
- `init_audio_channel_state`: Sets a flag word at offset 64 of an audio structure to one, stores the low word of d0 at offset 100 and the pointer from a1 at offset 68 of a second audio structure, clears the longword at offset 132, and writes -1 as a word at offset 102.
- `set_flagged_global_from_register`: Takes a word from a data register, sets bit six of it, and stores the result in a shared variable.
- `reset_audio_hardware`: Clears four audio volume registers, sets a value of fifteen in a hardware register, and uses a value from a table to write a word to a specific offset in another table after performing bitwise operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_main_game_frame_loop`: Runs an infinite outer loop that waits until bits 8 through 16 of VPOSR equal a target vertical position, then dispatches keyboard input and conditionally processes timed transitions.
- `frag_jsr_bsr_moveq_rte`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then returns from the exception.
- `frag_move_ori_rts`: Short code fragment that copies the memory at an offset from a5 to a fixed memory address (2 times in a row), then merges 32768 into a fixed memory address (2 times in a row), then copies 32767 to the memory at an offset from a5 (3 times in a row), then returns.
- `frag_move_rts`: Short code fragment that copies 49184 to the memory at an offset from a5, then copies 34784 to the memory at an offset from a5, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `open_library_and_restore_vectors`: Saves two words at offsets 150 and 154 of the structure in a5 as 32767, opens a named library via OldOpenLibrary, copies the pointer at offset 38 of the returned node into offset 128 of the structure, closes the library, clears the word at offset 136, then restores the saved words from global variables back to offsets 150 and 154.
- `build_copper_display_list`: Constructs a Copper instruction list in chip memory starting at a fixed address, beginning with a wait-for-raster-384 and move-end-of-check command, then writes bitplane pointer pairs from multiple source tables using loops of eight or three iterations each, followed by hardcoded display control values, additional single-entry pointer blocks, and terminates the list with a done command.
- `frag_move_clr_rts`: Short code fragment that copies 73728 to the memory at an offset from a5, then clears the memory at an offset from a5, then returns.
- `encode_copper_sprite_position`: Writes the start coordinate from d1 to offset 0 and the end coordinate (d1 plus d2) to offset 2 of the structure in a0, then derives flag bits by testing bit 8 of d1, bit 8 of the sum, and bit 0 of d0, adding 4, 2, or 1 accordingly to the base value from d3.
- `read_keyboard_serial_byte`: Checks CIAA interrupt control register bit 3; if set, reads the serial data register, inverts and rotates the byte to recover the keyboard scan code into d0, then pulses CIAA control register bit 6 high for 128 iterations as a handshake.
- `frag_st_clr_move_bsr`: Short code fragment that sets a fixed memory address to all ones, then clears a fixed memory address (2 times in a row), then copies a fixed memory address to a fixed memory address, then clears a fixed memory address (3 times in a row), then calls render_tiled_playfield_build_copper.
- `reset_level_runtime_variables`: Clears two memory ranges with byte loops, rebuilds three Copper palette sections by writing incrementing word values paired with data from static tables through pointer-loaded destinations, zeroes numerous gameplay-related words, sets initial counter and timer defaults, stores a long pointer to a data table, then selects one word from a lookup table indexed by a global level or difficulty value.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `toggle_flag_update_countdowns`: Saves all registers and the status register, writes decimal 32 to offset 156 of the structure in a5, toggles a global word by XOR with all-ones, then decrements two separate countdown words; when either reaches negative it sets its associated flag word to -1 and reloads the counter (to 2 for the first, to 4 for the second).
- `handle_key_code_dispatch`: Calls a routine to obtain a key code in d0 and branches on it: if the code equals 25, jumps to a quit-handling block that sets a global variable to 5, clears another global word, calls an external routine, writes maximum values to two Amiga hardware registers, and jumps into chip RAM; otherwise if the code is zero it returns immediately.
- `frag_cmpi_bne_move_rts`: Short code fragment that compares d0 with 84, then branches if the last result was not zero, then copies 30000 to a fixed memory address, then returns.
- `frag_cmpi_bne_clr_rts`: Short code fragment that compares d0 with 85, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `frag_cmpi_bne_beq_addq_rts`: Short code fragment that compares d0 with 86, then branches if the last result was not zero, then compares a fixed memory address with 9, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns.
- `map_keyboard_code_to_game_state`: If d0 is below 7, jumps to an external handler passing d0; otherwise tests a global flag word and if non-negative clears it, toggles another global word by XOR with all-ones, then checks whether d0 is in the range decimal 80 through 83 inclusive, subtracting 79 from it, storing the result into a hardware register address, and setting a request byte to -1 before returning.
- `advance_scrolling_playfield_buffers`: Updates timed source pointers and blitter descriptors for multiple display strips, advances Copper bitplane addresses for two sets of playfield layers using word offsets from lookup tables, and stores combined row and column animation counters packed into a control word at the end.
- `update_sixteen_game_objects`: Loads scheduled object definitions from a data stream into sixteen fixed-size records of 94 bytes each, copying position, velocity, animation, and pointer fields.
- `blit_marked_object_regions`: Scans sixteen records at 94-byte intervals, clears each negative marker at offset 28, computes two adjusted buffer pointers by adding a per-record word offset and subtracting a global value, then writes dimensions and mode into the blitter fields of the structure in a5.
- `draw_sorted_active_objects`: Repeatedly selects an eligible object with the smallest word at offset 2, marks offsets 26 and 28, chooses image pointers from two tables based on a countdown at offset 44, and programs blitter fields in the structure pointed to by a5 for sixteen draws.
- `set_action_after_input_bits`: Returns unless two state words are nonnegative and an input word has bit 3 or bit 4 set; then decrements a global counter by one and sets the action flag to 255.
- `resolve_player_item_collisions`: Checks two global flags and early-returns if either is set, then tests four six-byte item records for overlap with a 100-unit range around a global coordinate; for each overlapping record it clears the entry, increments an item count, and checks whether the player overlaps using a lookup table indexed by a counter at chip RAM address a fixed address.
- `initialize_timed_transition_blits`: Checks a global state word; if negative, sets up timed blit effects by computing screen positions from camera offsets and tile tables, writing sprite coordinates, dimensions, and color values into the structure pointed to by a5.
- `frag_tst_bmi_rts_subq`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then returns, then tests a fixed memory address, then branches if the last result was negative, then returns, then subtracts 1 from a fixed memory address, then branches if the last result was negative, then returns.
- `tick_timers_and_load_copper`: Returns if a state word is nonnegative.
- `update_scrolling_viewport_and_blits`: Checks two global flags for early exit, then initializes eight blit control entries from a table at fixed memory, reads VHPOSR to derive a timing value, and programs copper-list blit commands with masked or unmasked modes.
- `draw_vertical_boundary_strips`: Computes two buffer pointers from a row index scaled by 168, then loops while a counter is below 124, writing blit control fields into the structure in a5 including mask pointer at offset 80, source pointer at offset 84, and mode word 1346 at offset 88, decrementing both pointers by 2 each iteration.
- `draw_masked_boundary_strips`: Computes a destination pointer from a row index scaled by 168, then loops while a counter is below 124, writing masked blit control fields into the structure in a5 including two fixed source addresses at offsets 76 and 80, the computed pointer at offsets 72 and 84, and mode word 1354 at offset 88, decrementing the destination by 2 each iteration.
- `process_input_fire_and_sprites`: Reads joystick direction bits from an input word at offset 12 of a5, clamps horizontal and vertical coordinates with bounds checks, decrements motion timers, reads CIAA_PRA bit 7 for fire button state, copies sprite data into two display lists using loops of three entries each, and issues sound commands via a jump to another routine.
- `update_item_and_overlay_sprites`: Writes copper sprite pointers for two structures, then branches on a flag: if negative it advances a four-part overlay by encoding positions through a called formatter and restores palette sections; otherwise it loops over four item records, writing sprite coordinates and advancing animation counters via the same formatter, or encodes two overlay sprites from a scrolling table with a repeating counter.
- `draw_player_sprite_and_test_dma`: Clears the action flag, computes sprite and screen pointers from player coordinates and a motion offset, programs a masked blit with fixed dimensions 14 by 50, then sets the action flag and decrements a counter when DMA finishes.
- `configure_object_blit_properties`: Loops 16 times, each iteration calling a viewport overlap check against a region derived from two global coordinates and returning early if no overlap is found.
- `process_object_slots_and_reset`: Loads a pointer to an object table and tests a global word for sign; if non-negative, it loops up to four times over entries spaced 6 bytes apart, calling another routine on each active entry and clearing the entry when bit 13 of a status byte at offset 2 of the returned record is clear, incrementing a global counter.
- `reset_object_and_pointer_tables`: Clears five global words, sets one flag to 1, fills two four-entry word tables from a source array with incrementing offsets starting at 416 and 424, then stores split pointers into eight descriptor fields of a structure.
- `configure_object_blit_from_coords`: Converts coordinates from offsets 2 and 4 of the object record into a source pointer and control word by subtracting fixed offsets, scaling, and bit-shifting, then writes blitter fields at offsets 64 through 100 of the structure in a5.
- `scan_eight_type12_objects`: Scans eight records spaced 94 bytes apart from a global base, skipping entries with a negative status word at offset 44 or a type field at offset 36 not equal to 12; for matching entries it computes a data pointer and composed value then calls another routine.
- `blit_and_reload_object_record`: Builds blitter source and control values from the first two object coordinates with fixed subtraction offsets, starts a transfer, then conditionally reloads multiple object fields from the pointer stored at offset 80 after decrementing both coordinate words by 4.
- `check_collision_and_process_destruction`: Checks a global flag; if non-negative, iterates over four 6-byte records computing bounding-box offsets and calling an overlap-check routine for each, then calls a destruction handler on a match.
- `find_overlapping_94_byte_record`: Clears a global result word, then iterates over records of 94 bytes each (stepping the pointer by 47 words) using a loop counter in d7.
- `configure_shifted_object_blit`: Derives source pointers, width, modulo, and control words from object fields at offsets 0, 2, 6, 20, 24, and 38, then writes a blitter transfer to the structure in a5 with a mask word of 2544 and a width computed as 120 minus twice the value at offset 38.
- `finalize_destroyed_object_state`: Starts a blitter transfer from a2 to the structure in a5, then alternate entry paths decrement a counter, clear object flags, call a routine with a constant, add packed-decimal digits from a table into two buffers using abcd instructions, and update two progression globals with bounds checks.
- `process_entity_destruction`: Checks a global flag; if negative, resets object and pointer tables, then dispatches on the entity type at offset 36 of the structure in a0 to either subtract from a countdown field at offset 18, set a state value at offset 68 to 3, or perform BCD arithmetic on two four-byte score displays using a lookup table indexed by the value at offset 38.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then returns.
- `initialize_entity_array`: Checks whether the type field at offset 36 of the structure in a0 equals 10; if so, it initializes four entity slots starting at offset 94 with stride 47 words, each receiving position offsets from the base coordinates, a facing value, a sprite pointer, and animation parameters.
- `initialize_variant_object_slot`: Copies two words from the source structure in a0 into a fixed global slot, then clears and initializes numerous fields including flags set to one byte, dimensions of sixteen by sixteen, and various constants.
- `update_copper_sprite_positions`: Updates copper-list sprite position entries by writing start and end coordinates into two parallel structures at offsets 32 and 48 from a global pointer, calling a helper routine to compute positions for each sprite pair.
- `initialize_object_with_counter_guard`: Checks a global variable against the value an address and a word counter against 9, returning early if either condition is met.
- `configure_object_and_tail_call`: Initializes fields of the structure pointed to by a5, setting a color mask at offset 68, clearing the word at offset 66, writing a value at offset 64, storing a pointer from offset 7100e into offsets 80 and 84, writing thirty-eight into words at offsets 100 and 102, and writing a command value at offset 88.
- `draw_first_nonzero_bcd_digit`: Checks bit 14 of the word at offset 2 in the structure pointed to by a5, returning early if set.
- `wait_clear_and_store_object_fields`: Waits until bit fourteen of the word at offset two in the structure pointed to by a5 is clear, then stores minus one as a long at offset sixty-eight, clears the word at offset sixty-six, and writes d0, a0, a1, and constant values into fields at offsets sixty-four through eighty-eight.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `frag_ori`: Short code fragment that merges 0 into d0 (4 times in a row).
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_countdown_and_spawn_marker`: Decrements a frame counter at offset 1016 and, when it reaches zero, decrements a countdown value at offset 1006; if that also expires, sets a status flag at offset 148.
- `configure_digit_blit_and_marker`: Checks bit fourteen of the word at offset two in the structure pointed to by a5 and exits early if set; otherwise clears the dword at offset 68 and word at offset 66, sets blit parameters (source from a1 at offset 80, destination from a0 at offset 84, control word 1537 at offset 88), then advances a four-position display counter wrapping at four.
- `advance_level_and_load_tiles`: On first entry, initializes a 16-entry table with Y-coordinates starting at 416 incrementing by 2 paired with values from a source table, sets three global parameters to 64, 4, and 50, calls an external routine, then patches a self-modifying operand.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (btst.l, bclr.b, andi.b) and then falls through into the code that follows, with no return of its own.
- `initialize_frame_and_sprites`: Tests a global flag and returns early if set; otherwise initializes a table of 16 entries by copying words from a source array with incrementing values, calls an external routine, then checks CIAA_PRA bit 7.
- `build_dual_graphics_pointer_maps`: Fills two long-pointer arrays starting at fixed addresses through sixteen groups of twenty entries each.
- `render_tiled_playfield_build_copper`: Renders a 24-by-10 grid of background tiles by writing sprite entries with control word 3073 or 1025 into a display list buffer via the structure in a5, then renders an 11-by-4 grid of foreground tiles with control word 6146.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unknown_runtime_entry_routine`: A 42-instruction routine at the start of a runtime segment, entered at a loop head during execution.

### Lethal Zone (1991)(Infernal Byte Systems).adf bytes 11264-12288 (code never loaded by a reference run)

- `dispatches_load_state_machine`: Reads a 12-byte entry from a table indexed by a global state word, loading source address, size, and destination buffer pointers, then calls an RLE decompression routine.
- `decompress_rle_buffer`: Decodes RLE-compressed data into a buffer pointed to by a3, reading a length byte and literal or repeat tokens from the source via repeated calls to another routine, toggling bit 1 of the CIAA port A register as a progress indicator.
- `frag_ori_2`: Short code fragment that merges 92 into d0, then merges 160 into d0, then merges 212 into d0, then merges 76 into d0.
- `decompresses_run_length_encoded_data`: Reads a length byte from the stack, then enters a loop that decodes run-length compressed data by calling helper routines to read literal bytes or repeat counts and writing decoded bytes downward through a buffer pointer in a3.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by 1, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then returns.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `shift_bits_with_carry_loop`: Loops d0+1 times shifting d5 right by one bit each iteration, rotating the carry into d1 via roxl; when d5 reaches zero it reloads d5 from the longword below a0 using roxr to pull in the carry.

### Lethal Zone (1991)(Infernal Byte Systems).adf bytes 464384-464896 (code never loaded by a reference run)

- `test_flags_and_decrement_counter`: Begins with 45 no-op instructions (ori.b #0,d0) followed by a sequence that negates a longword at the address in a4, returning if the result is negative.

### Lethal Zone (1991)(Infernal Byte Systems).adf bytes 467456-468480 (code never loaded by a reference run)

- `initialize_structure_fields_from_table`: Computes an address into a data table by adding an index (from a global word plus 17) multiplied by 168 and an offset of 20, then tests bit 6 at offset 2 of the structure in a5.

### Lethal Zone (1991)(Infernal Byte Systems).adf bytes 473088-474624 (code never loaded by a reference run)

- `frag_move_jsr_jmp`: Short code fragment that copies 5 to a fixed memory address, then copies 1 to a fixed memory address, then calls another routine, then copies 32767 to a fixed memory address (2 times in a row), then jumps to another point in the code.
