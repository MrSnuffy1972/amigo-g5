# Game 59 (Xenon v1.1 0399): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00059). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (505177 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 15 of 15 units identical (bytes and relocations), 79 raw-word lines |
| Functions named and described | pass, 600 of 600 named (0 author symbols), 600 of 600 described (166 by rule, 116 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6464 of 6479 (99.77%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 14905 of 14905 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 397540 |
| code | 51674 |
| data | 52856 |
| padding | 35 |
| unused | 3072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Xenon.Slave | 1 | 275 | 44 |
| logged disk load from Disk.1 | 1 | 132 | 3 |
| logged disk load from Disk.1 | 1 | 5386 | 125 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 413 | 14 |
| logged disk load from Disk.1 | 1 | 47 | 3 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 97 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3299 | 161 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2185 | 79 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2991 | 130 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 50 | 28 |

## Cases handled

- Xenon_v1.1_0399/Xenon/Disk.1: raw disk image (447488 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- extended reference run ignored: it does not re-execute 2182 of the 2200 PCs the canonical run logged (19 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- 7 logged WHDLoad disk loads recovered as units built from the disk image bytes
- prefix run f150 ignored: it logged 1 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 1 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1877 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1389 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-opt-0): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2450 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate, 1 address, 1 branch displacement, 1 jump target
- Xenon_v1.1_0399/Xenon/Disk.1: 7 logged loads cover 414208 bytes of the image
- Xenon_v1.1_0399/Xenon/Disk.1: chunks 4-43 (bytes 1024-11264) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.72)
- Xenon_v1.1_0399/Xenon/Disk.1: chunks 312-351 (bytes 79872-90112) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.80)
- Xenon_v1.1_0399/Xenon/Disk.1: chunks 1392-1407 (bytes 356352-360448) outside the filesystem hold data, not code (opcode density 0.013, entropy 5.10)
- Xenon_v1.1_0399/Xenon/Disk.1: chunks 1650-1671 (bytes 422400-428032) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.85)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `reset_channel_state_flags` (Disk.1 +an address loaded at an address (61952 bytes)): Clears nine state flag bytes and writes a sequence of values into the audio control shadow, ending with zero. Kind: hardware state reset/initialization. Pass path: the instruction immediately following the call (tst.b an address(a3)).
- `shift_noise_bit_register` (Disk.1 +an address loaded at an address (61952 bytes)): Shifts one bit derived from a status value into a 16-bit shift register and a second shared word, then returns four times the computed value. Kind: bit-stream/serial data validation. Pass path: the branch at an address (beq.b an address) is taken if the bit check fails, meaning the code continues normally if the bit pattern matches expectations.

## Functions


### Xenon.Slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `store_hook_and_call_table`: Calls routines through a structure pointer held in a register, stores a routine address and the structure pointer into two globals, then makes two further structure-table calls and a call through a global pointer.
- `patch_jump_if_matched`: Calls a routine from a table at a fixed offset and compares its short result with two fixed values.
- `save_struct_field_around_call`: Copies a longword from a fixed offset in a structure into a global, calls a routine through a stored structure table entry, then stores the data register word into a global.
- `save_second_field_around_call`: Copies a longword from another fixed offset in a structure into a global, calls a routine through a stored structure table entry, then stores the data register word into a global.
- `call_table_entry_conditionally`: Calls a routine through a stored structure table entry, then calls it again when a global flag is nonzero.
- `frag_movea_cmpa_bne_lea_move_rts`: Short code fragment that copies the memory at an offset from a0 to a1, then compares a1 with an address, then branches if the last result was not zero, then loads the address of a fixed memory address into a1, then copies a1 to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d1, then returns.
- `handle_flag_then_call_table`: Tests a byte flag in the data register.
- `write_word_and_call_table`: Writes back a word at a fixed offset.
- `execute_indirect_calls_2`: Performs a series of indirect calls using offsets from a pointer stored in a register.
- `rewrite_word_at_offset`: Rewrites the 16-bit value at a fixed offset before the address input with the same value, then returns.
- `copy_word_to_self`: Copies a word from a memory location back to the same location.
- `execute_indirect_calls`: Stores the routine's own address and a value from a register into global variables, then performs several indirect calls using offsets from those values.
- `call_unresolved_jump_pointer`: Calls through a pointer whose target could not be recovered from the listing, then returns.
- `execute_indirect_jump`: Performs an indirect jump to an address stored in a table.
- `read_global_masked_flags`: Reads a 32-bit global value, clears bits four to six of its lowest byte, and returns the result.
- `store_stack_word_to_global`: Copies the 16-bit value passed on the stack into a global variable and returns.
- `return_zero_constant`: Returns the constant zero and performs no other work.
- `set_flag_in_struct`: Sets bit one in the byte at offset 14 of the structure whose pointer is in address register A1.
- `return_immediately`: Returns straight away without touching any data or calling anything.
- `call_subroutine_and_return`: Calls a single unnamed subroutine with no arguments and returns when that call finishes.
- `store_register_to_global`: Copies the 32-bit value in data register D0 into a global variable.
- `load_and_jump`: Loads a value into a global variable and performs an indirect jump.
- `copy_struct_byte_to_base`: Copies one byte from the structure addressed by A0 at offset six into memory at offset 2048 from base register A6.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `check_global_constant`: Compares a global variable to a specific constant value and returns 4 if they match, otherwise returns 1.
- `initialize_pointer_chain`: Writes minus two into the slot addressed by A3, then stores the address of the next slot into offset 132 of the structure in A4 and offsets 50 and 54 of the structure in A2.
- `copy_nested_pointer_fields`: Reads the pointers held at offsets four and eight of the source structure and copies the 32-bit value at offset four of each pointed-to structure into offsets 50 and 54 of the destination.
- `return_minus_one_if_nonzero`: Returns minus one when the input value in D0 is non-zero and zero when it is zero, producing a full-width mask from a single test.
- `calculate_table_offset`: Reads values from a global table and performs arithmetic operations including division, multiplication, and addition.
- `dispatch_status_by_flags`: Clears the status byte at offset 31 of the structure in A1, then sets it to 29 when a flag at offset 64 is set.
- `toggle_byte_flag`: Flips the top bit of the byte at offset 65 in the structure addressed by A3.
- `store_inverted_bit_test`: Stores 255 at offset 32 of the structure addressed by A1 when the bit numbered by the byte at offset 67 of A3 is clear in a global mask, and zero when that bit is set.
- `return_immediately_2`: Returns at once without touching any data.
- `return_from_subroutine`: The routine is empty and performs no operations before returning.
- `signal_pending_bit_event`: Clears one bit in a global flag byte, selected by the byte at offset 67 of A3, and only when that bit was set does it mark bit one at offset 64.
- `return_immediately_6`: This routine is an empty function that performs an immediate return to its caller without executing any instructions or modifying any data.
- `frag_move_bra`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_bsr_jmp`: Short code fragment that loads the address of the memory at an offset from a5 into a6, then calls return_immediately_3, then jumps to the address in a6.
- `return_immediately_3`: Returns at once without touching any data.
- `tiny_ori`: Small routine of 1 instruction that merges 0 into d0.
- `stub_bad_instruction_data`: Contains only undecodable bytes, so the decompiled flow stops immediately and no behaviour can be recovered.

### logged disk load from Disk.1

- `load_executable_from_allocated_block`: Allocates a memory block through the system library, issues two library I/O requests on a request record, and clears a fixed block of longwords.
- `load_hunk_sections`: Parses an AmigaDOS executable hunk table: code and data hunks are copied word by word into memory, and BSS hunks are zero-filled.
- `return_immediately_4`: Returns at once without touching any data.

### logged disk load from Disk.1

- `set_dma_control_and_update_pointers`: Sets a specific bit in a byte addressed through a3 using a mask from d1, clears two bytes at offset 59 of the buffer in a0, then busy-waits for approximately an address iterations.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `clamp_scroll_position_and_wait`: Clears a flag byte at offset 1449 of the global structure, checks a status byte at offset 1346 and branches away if nonzero, then saves and resets a byte at offset 1349 to one.
- `poll_cia_joy_wait_exit`: Calls two subroutines, sets a byte at offset 1326 to 70 and clears a byte at offset 1440, then polls CIA port A bits 2-3 in a loop.
- `frag_jsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 24 into d0, then calls another routine, then returns.
- `frag_jsr_move_cmp_bls_bsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then copies the memory at an offset from a5 to d7, then compares d7 with 9, then branches if the comparison was lower or same (unsigned), then calls another routine, then copies the top of the stack to d0, then copies d0 to the memory at an offset from a5, then loads 0 into d0, then returns.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_chip_and_driver`: Waits for vertical blank by polling the video position register until the scanline exceeds 128, then disables all DMA channels.
- `initialize_chip_memory_pointers`: Initializes numerous memory pointers within the structure pointed to by a5, using an incrementing base address in d7.
- `frag_move_addq_rts`: Short code fragment that copies d0 to the stack, then copies the status register to d0, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then copies a fixed memory address to a fixed memory address (3 times in a row), then adds 1 to a fixed memory address, then returns.
- `frag_move_moveq_clr_tst_beq_cmp_bne_bse`: Short code fragment that copies d0 to the stack, then loads 0 into d0, then copies the memory at an offset from a5 to d0, then clears the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then compares d0 with 88, then branches if the last result was not zero, then sets bit 6 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmp_bne_bset_bra`: Short code fragment that compares d0 with 82, then branches if the last result was not zero, then sets bit 5 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmp_bne_bset_bra_2`: Short code fragment that compares d0 with 64, then branches if the last result was not zero, then sets bit 4 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_cmp_bne_bchg_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then compares d0 with 95, then branches if the last result was not zero, then flips bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d0 with 85, then branches if the last result was not zero, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmp_beq_clr_move_rts`: Short code fragment that compares d0 with 89, then branches if the last result was zero, then clears the memory at an offset from a5, then copies the top of the stack to d0, then returns.
- `frag_move_lsr_rts`: Short code fragment that copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then returns.
- `initialize_driver_subsystem`: Saves registers d1 through d7 and a0 through a6 on the stack, stores the input pointer plus 14 into offset 0 of the structure in a5, then calls six subroutines in sequence to initialize subsystems.
- `save_and_reset_custom_registers`: Reads INTENAR, INTREQR, DMACONR, and ADKCONR from the custom chip base at a fixed address and stores them into offsets 4, 6, 8, and 10 of the structure in a5, then writes new values to DMACON (16), INTENA (16384), INTREQ (2), and ADKCON (first 32767 then 33024) to reconfigure DMA and audio.
- `frag_bclr_moveq_dbra_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then loops back while counting down d0, then calls another routine, then returns.
- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 3000 to d6, then loops back while counting down d6, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bclr_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_ciab_bit2_and_wait`: Calls a subroutine, then clears bit 2 of the CIAB parallel register (CIA-B Port B data register), stores 33296 at offset 150 and copies a long from the pointer in a5 to offset 32 of the structure in a6.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6, then copies 16 to the memory at an offset from a6, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d6 (2 times in a row), then tests bit 4 of d6, then branches if the last result was zero, then returns.
- `set_bit_fifteen_on_four_words`: Reads four 16-bit words from offsets 4, 6, 8, and 10 of the structure in a5, sets bit 15 on each value, then stores them to offsets 150, 154, 156, and 158 respectively of the structure in a6.
- `scan_word_table_for_sentinel_2`: Loads a pointer from offset 0 of the structure in a5 and iterates over 14112 words, shifting each left by one bit up to 16 times per word and checking whether the upper half equals 17492.
- `scan_word_table_for_sentinel`: Iterates over words pointed to by a0, advancing through d3 outer iterations and up to 16 inner shifts per word, checking whether the upper 16 bits equal 17492; if found it compares a counter in d5 against 6700 and clears a byte at offset 12 of the structure in a5 when above that threshold, otherwise it sets that byte to 1 after all iterations complete.
- `frag_subi_bmi_move_rts`: Short code fragment that subtracts 6700 from d5, then branches if the last result was negative, then copies 0 to the memory at an offset from a5, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a5, then returns.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `set_bits_verify_checksum_branch`: Sets bit d1 in a byte at offset d0 of the table in a2 and in a byte pointed to by a1, then masks a word at offset -128 plus a6w from a0 with constant 18407.
- `reset_state_and_blit_copper`: Resets multiple fields in the global structure via a5 (clearing words at offsets 972, 974, 978 and setting byte flags), then configures four copper-list blits by writing bitplane pointers from offsets 564 and 568 of the structure into BltApth and BltDpth with BltSize 12820, advancing each pointer by 8960 per iteration.
- `frag_move_addi_jsr_addq_bsr_movem_rts`: Short code fragment that copies the memory at an offset from a5 to the stack, then adds 96 to the top of the stack, then calls another routine, then adds 4 to a7, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `xor_check_constant_block`: Loads a longword from a global table at offset 624, then XORs it with the following 117 longwords in a loop of 118 iterations.
- `decode_sprite_data_to_buffer`: Selects a sprite definition table based on two bytes from the game state, then iterates up to 289 entries writing a one-word offset per entry and copying decoded sprite pixel data into a buffer via an inner loop that processes variable-length chunks.
- `copy_sprite_data_to_buffer_loop`: Loops d6 times, reading bytes from a source table at absolute address 480 using offsets derived from d7 and writing five bytes per iteration into the buffer in a1.
- `frag_move_addq_cmp_ble_rts`: Short code fragment that copies 0 to the memory at a1 (advancing a1), then adds 1 to d1, then adds 1 to d3, then compares d1 with 288, then branches if the comparison was less or equal, then returns.
- `verify_checksum_and_branch`: Saves three registers, loads two 32-bit values from a table at offset 1572, XORs them together over a loop of 118 iterations (counter initialized to 117), then compares the result against the constant a fixed address.
- `reset_state_and_run_sequence`: Pops three registers from the stack, sets byte at offset 1228 of the structure in a5 to 1, clears words at offsets 972, 974, and 978, sets byte at offset 1343 to 4, and stores 64 into both offsets 984 and 982.
- `increment_phase_counter_with_wrap`: Adds 8 to a word at offset 984 of the structure in a5, then adds 8 to a word at offset 974 and compares the result to 16; if equal it resets that word to 0, increments a word at offset 972, and reloads both offset 984 and offset 970 with 160 before branching forward.
- `advance_phase_counter_run_callbacks`: Increments words at offsets 982 and 984 of the structure in a5 by 4 each iteration of a loop driven by d1, then calls a helper routine.
- `cycle_phase_counter_with_callback`: Sets word 972 of the structure in a5 to 276, clears byte 1245, increments byte 1343, then calls a subroutine twice via a loop.
- `frag_jsr`: Short code fragment that calls another routine.
- `frag_jsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_jsr_rts_3`: Short code fragment that calls another routine (4 times in a row), then returns.
- `save_registers_verify_xor_checksum`: Saves registers d0 through d2 and a0 onto the stack, then computes an XOR checksum over seven longwords starting at absolute address 778.
- `read_joystick_and_fill_bitplane`: Calls a subroutine, reads CIAA_PRA and CIAB_PRA to obtain joystick data, then selects a destination buffer from offset 564 or 576 of the structure in a5 depending on bit 0 of offset 434.
- `checksum_data_block`: XORs 117 consecutive 32-bit words from a table into an accumulator, then compares the result against a constant; if they match it branches forward, otherwise it zeroes a long at a nearby address.
- `mute_audio_and_stop_sounds`: Loops four times calling a volume-setting subroutine with index zero, then calls another routine with channel 10 and volume 0.
- `frag_movem_moveq_bra`: Short code fragment that saves registers on the stack, then loads 1 into d1, then jumps to another point in the code.
- `frag_movem_movea_bra`: Short code fragment that saves registers on the stack, then copies an address to a4, then jumps to another point in the code.
- `copy_sprite_data_to_copper`: For each of d1 entries, copies 1312-byte blocks from a source table to chip memory at a fixed address via two sub-calls using pointers from the game structure, then waits for six vertical blank interrupts by polling the custom interrupt request register and calling a delay routine.
- `initialize_sprite_channel_slots`: Checks bit 6 of a status word at offset 2 in the structure pointed to by a3, then stores a0 as a pointer at offset 80 and sets fields at offsets 100, 102, 64, 66, 68, and 70 to zero, thirty-two, two thousand fifty-five, and negative one.
- `save_registers_verify_xor_checksum_alt`: Saves registers d0 through d2 and a0 onto the stack, then computes an XOR checksum over seven longwords starting at absolute address 778.
- `read_joystick_and_blend_bitplane`: Calls two subroutines and a local helper, then reads CIAA_PRA and CIAB_PRA for joystick input.
- `frag_movem_movea_bsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the memory at an offset from a5 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `apply_mask_to_four_bitplanes`: Adds 2430 to a6, loads a mask table from offset 1548 (skipping the first word), then loops 40 rows by 3 columns applying each mask word with AND operations to four bitplane destinations spaced 8960 bytes apart.
- `checksum_global_table`: Saves registers, then XOR-accumulates 117 longwords from a global table at address 1572 into d0 and compares the result against a constant; if they do not match, it zeroes four bytes of a local buffer.
- `frag_movem_lea_moveq_move_dbra_rts`: Short code fragment that restores saved registers from the stack, then saves registers on the stack, then loads the address of the memory at an offset from a5 into a0, then loads 7 into d1, then loads 0 into d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `clear_strided_byte_table`: Clears a global byte at offset 1239 of the structure in a5, then loops 24 times writing zero to each element of a strided table pointed to by a pointer loaded from offset 536 of that structure, advancing by 10 bytes per iteration.
- `verify_checksum_and_branch_2`: Saves three registers, loads two 32-bit values from a table at offset 778, XORs them together over a loop of 7 iterations (counter initialized to 6), then compares the result against the constant a fixed address.
- `blit_bitmask_to_two_planes_2`: Pops saved registers from the stack, then rearranges values between d2, d4, d1, d0, and d5 to set up a nested loop.
- `frag_cmp_blt_bge_rts`: Short code fragment that compares d0 with 16, then branches if the comparison was less, then compares d0 with 224, then branches if the comparison was greater or equal, then compares d1 with 4, then branches if the comparison was less, then compares d1 with 196, then branches if the comparison was less, then returns.
- `blit_bitmask_to_two_planes`: Copies bits from a source value in d2 into two bitplane buffers (pointers from offsets 564 and 568 of the structure in a5) at a row computed from d0 and d1, iterating four rows with a stride of 8960 bytes; each bit is set or cleared based on the LSB of d2 which is shifted right each iteration.
- `compute_trigonometric_displacement_loop`: Saves registers, copies two input words from d0 and d1 into d4 and d5, then loops 360 times.
- `look_up_sine_table_value`: Reads a word index from d7, doubles it, and selects one of four quadrant ranges by comparing against thresholds 180, 360, and 540.
- `frag_subi_move_neg_bra`: Short code fragment that subtracts 360 from d0, then copies an indexed entry from a0 to d0, then negates d0, then jumps to another point in the code.
- `frag_subi_move_sub_bra`: Short code fragment that subtracts 180 from d0, then copies 180 to d1, then subtracts d0 from d1, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `look_up_cosine_table_value`: Reads a word index from d7, doubles it, and selects one of four quadrant ranges by comparing against thresholds 180, 360, and 540.
- `frag_subi_neg_move_bra`: Short code fragment that subtracts 360 from d0, then negates d0, then copies an indexed entry from a0 to d0, then negates d0, then jumps to another point in the code.
- `frag_subi_move_sub_neg_bra`: Short code fragment that subtracts 180 from d0, then copies 180 to d1, then subtracts d0 from d1, then negates d1, then copies an indexed entry from a0 to d0, then negates d0, then jumps to another point in the code.
- `frag_neg_move_movem_rts`: Short code fragment that negates d0, then copies an indexed entry from a0 to d0, then restores saved registers from the stack, then returns.
- `frag_tst_bmi_mulu_swap_rts`: Short code fragment that tests d0, then branches if the last result was negative, then multiplies d0 by d1 (unsigned), then swaps the halves of d0, then returns.
- `frag_neg_mulu_swap_rts`: Short code fragment that negates d0, then multiplies d0 by d1 (unsigned), then swaps the halves of d0, then negates d0, then returns.
- `blend_two_bitplane_structures`: Calls another routine, then reads two base pointers from offsets 572 and 576 of the structure in a5, swapping them if a flag byte at offset 434 has bit 0 set.
- `initialize_display_and_wait`: Sets bits in two memory locations pointed to by a2 and a1, tests a bit at a3, then saves all registers and calls three subroutines: one at 1628, one at 1770 with parameters for 16 items from a table at 980, and one at 1670 with the address of offset 1008 in a5.
- `frag_jsr_movem_rts`: Short code fragment that calls another routine (2 times in a row), then restores saved registers from the stack, then returns, then restores saved registers from the stack, then returns.
- `update_active_sprite_pointer`: Tests bit 0 of a flag at offset 434 in the structure pointed to by a5; if clear it loads a base pointer from offset 572, otherwise from offset 576.
- `format_number_as_decimal_string`: Fills 7 bytes at the buffer in a0 with the character '<' (hex 3C), then repeatedly subtracts a large constant from the value in d0, counting how many times it fits to produce a digit.
- `advance_pointer_with_wraparound`: Reads a pointer from offset 956 of the structure in a5, increments it, and wraps it back if it reaches offset 9824.
- `copy_block_and_init_coprocessor`: Copies 153 bytes from a global source at offset 826 to offset 9421 of the structure in a5, stores a pointer to that destination at offset 956.
- `initialize_coprocessor_jump_table`: Writes four longword entries into the buffer pointed to by a0 using values derived from d7 incremented by 8704 each iteration, then copies 57 longwords from a fixed table at offset 9326 into the buffer at a1, and finally copies 9 words from a2 into a1 at stride 4 starting at offset 170.
- `toggle_pointer_swap_two_fields`: Tests byte d0 and based on its value copies either the longword at offset 124 or 128 of the structure in a5 into offset 438, then clears or sets the longword at offset 132 to 1 and writes 0 or 1 into byte 434.
- `set_up_coprocessor_list`: Initializes a coprocessor instruction list at offset 136 of the structure in a5 by storing a self-pointer at offset 14, a zero longword at offset 18, a code pointer from a PC-relative address at offset 10, and setting bytes at offsets 9 and 8 to 127 and 2.
- `copy_words_to_two_buffers`: Saves all registers, calls a subroutine through address zero, then reads two destination pointers from offsets 124 and 128 of the structure in a5, advancing each by 6.
- `frag_movem_moveq_lea_clr_dbra_bsr_rts`: Short code fragment that saves registers on the stack, then loads 31 into d0, then loads the address of the memory at an offset from a5 into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then calls another routine, then restores saved registers from the stack, then returns.
- `clear_and_initialize_bcd_table`: Clears 16 words starting at offset 8 of the structure in a5 to zero using a loop, then calls another routine.
- `initialize_coprocessor_and_sprites`: Clears 64 words starting at offset 1486 of the structure in a5, then copies 363 bytes from a PC-relative table to offset 1758.
- `copy_word_arrays_and_poll_input`: Copies 31 words from offset 1486 to offset 1764 of the structure in a5, then copies 15 words from offset 1490 to offset 1980, and finally copies another 15 words from offset 1982 to offset 2048.
- `stub_returns_immediately`: The routine contains no meaningful operations; it returns immediately without reading or writing any registers, memory, or hardware.
- `frag_move_moveq_add`: Short code fragment that copies the memory at a1 (advancing a1) to d2, then copies the memory at a1 (advancing a1) to d3, then loads 0 into d0, then loads 0 into d1, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a5 to d1, then adds d2 to d0, then adds d3 to d1.
- `allocate_slot_fill_sprite_fields`: Compares bytes 1239 and 1238 of the structure in a5; if unequal, increments 1239, walks a linked list at offset 536 in 10-byte steps to find a free slot by testing bit 0, sets that bit, optionally sets bit 1 based on byte 1242, then stores d0, d1, d4 and d6 multiplied by 40 into fields at offsets 2 through 8 of the found slot.
- `test_rectangle_overlap_scan_objects`: First performs a bounding-box overlap test using coordinates in d0-d7 and velocities to return 1 or 0.
- `call_single_subroutine`: Calls a subroutine at address 2352 and then returns immediately without further processing.
- `wait_for_input_byte_change`: Reads the input byte at offset 1326 of the game state structure in a5, then loops comparing it against itself until it changes, indicating a new joystick or button press has been registered.
- `update_game_frame_logic`: Updates game state by toggling double buffers, validating camera coordinates against map boundaries, and checking for collisions between the player ship and enemy objects.
- `validate_range_return_zero`: Adds d1 to d0, checks that the result is non-negative, between 10 and 170 inclusive, and that a byte at offset 1252 of the structure in a5 is nonzero; if all conditions pass it zeroes d1 and returns, otherwise it falls through without modifying registers.
- `frag_movem_movea_lea_move_clr_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a0, then loads the address of the memory at an offset from a5 into a1, then copies the memory at an offset from a5 to a2, then copies 511 to d0, then clears the memory at an offset from a5, then jumps to another point in the code.
- `swap_double_buffer_pointers`: Toggles a flip flag at offset 430 of the structure in a5, then selects source and destination word pointers from offsets 420 and 428 based on the new flag state.
- `blit_sprites_and_update_scrolling`: Checks a global flag and optionally exits early.
- `emit_four_bytes_via_subroutine`: Loops four times, each iteration reading a byte from the table at global offset 290 plus the value in d7 into d2, adding twice that value to a base of 253 in d0, calling another routine via an absolute jump through a function pointer at offset 764, and incrementing d1 by one.
- `check_and_dispatch_two_state_changes`: Compares the byte at offset 1362 of the structure in a5 with the stored value at offset 1363; if they differ, stores the new value, doubles it, negates it into d2, sets d0 to 254, and calls another routine.
- `call_routine_five_times`: Reads a byte from the address pointed to by a0 into d2, adds it to a base value of 155 in d1, calls another routine, then increments d0 and repeats this sequence five times using dbra.
- `update_hud_digit_display`: Loops over 10 entries comparing bytes at offsets 1369 and 1379 of the structure in a5; when they differ it calls a digit-rendering routine three times per changed entry using coordinates from a table.
- `render_number_as_digits`: Reads a large value from a global variable and repeatedly divides it by decreasing powers of ten starting at an address, extracting each decimal digit.
- `render_single_digit_from_table`: Subtracts 48 from a character in d2 to get a digit index, then selects between two glyph tables based on the mode byte in d3.
- `frag_movem_suba_bra`: Short code fragment that saves registers on the stack, then subtracts a2 from a2, then jumps to another point in the code.
- `process_sprite_entries_and_blit`: Saves registers d0-d7 and a0-a4/a6, computes a row offset by multiplying a value by 40, adds it to two pointer tables at offsets 564 and 568 of the structure in a5, and calls another routine for each.
- `blit_rows_from_table_entries`: Programs the blitter with full masks, modulo 38, and control word 2544, then loops 169 times reading source and destination pointers from a table at offset 6026 in a5.
- `frag_cmpi_beq_bra`: Short code fragment that compares the memory at an offset from a5 with 1, then branches if the last result was zero, then jumps to another point in the code.
- `program_blitter_bitplane_copies`: Checks a game-state flag at offset 1234 of the global structure in a5; if not equal to 14, programs the Amiga blitter with full first and last word masks, modulo 36 for destination, control word 2544, and loops four times copying bitplane data from source pointers in a0 and a2 into chip memory destinations, advancing each by 8960 bytes per iteration and waiting for the blitter to finish via DMACONR.
- `frag_movem_bset_bsr_rts`: Short code fragment that saves registers on the stack, then sets bit 0 of the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then returns.
- `blit_sprite_to_bitplane`: Uses the Amiga blitter to copy sprite data pointed to by a0 into a chip memory destination computed from two 16-bit offsets in a global structure (multiplied by 40 and added to a base address at offset 488), performing up to three vertical passes spaced 8960 bytes apart.
- `allocate_sprite_slot_and_initialize`: Scans a table of 11-word entries for one with bit 0 of its flags byte at offset 15 clear, stores the count of active entries found into a global byte, then zeroes the selected entry's first 11 words.
- `frag_movem_movea_lea_bset_bra`: Short code fragment that saves registers on the stack, then copies a0 to a1, then loads the address of a fixed memory address into a3, then copies a2 to a0, then sets bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_movem_movea_bsr_bset_bra`: Short code fragment that saves registers on the stack, then copies a0 to a1, then calls another routine, then copies a2 to a0, then sets bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_movem_movea_lea_bclr_bra`: Short code fragment that saves registers on the stack, then copies a0 to a1, then loads the address of a fixed memory address into a3, then clears bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `setup_copper_display_list`: Calculates memory offsets for a display list based on coordinates in d0/d1 and a count in d7, then writes copper move instructions into a buffer pointed to by a3.
- `register_table_slot_and_blit`: Searches a table of 31 longword slots starting at offset 3430 for a matching value from a1, storing it in the first empty slot if absent.
- `frag_jmp_move_bsr_ori_movem_rts`: Short code fragment that jumps to another point in the code, then copies a fixed memory address to d7, then copies 16383 to a fixed memory address, then calls another routine, then merges 32768 into d7, then copies d7 to a fixed memory address, then restores saved registers from the stack, then returns.
- `disable_cia_interrupts_and_send_disk`: Clears the CIA-A Control register and writes decimal 136 to the CIA-A Interrupt Control register, then stores a global pointer value.
- `copy_bytes_between_buffers_2`: Copies bytes one at a time from a source buffer (base in parameter, offset accumulated at offset 20) to a destination buffer (base in parameter, offset accumulated on the stack), looping until the counter equals the count stored at offset 16 of the frame.

### logged disk load from Disk.1

- `initialize_channel_records`: Fills four 38-byte channel records with default flags, pointers and a handler address taken from a fixed table.
- `reset_channel_state_flags`: Clears nine state flag bytes and writes a sequence of values into the audio control shadow, ending with zero.
- `update_audio_channel_playback`: Advances playback on four audio channels, loading each channel's sample pointer and length into the audio registers when its countdown expires.
- `advance_audio_channel_pointer`: Reads a word offset from offset 10 of the structure in a0, adds it to a base address loaded from offset 8 of that structure into a2, then tests the word at a3 plus the computed offset; if nonzero it reloads the base address, sets d0 to 2, loads a long from a3 plus the offset into a1, adds a3 to a1, stores 2 back to offset 10 of the structure in a0, and branches away.
- `frag_clr_move_bset_bra`: Short code fragment that clears the memory at an offset from a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then sets bit 1 of the memory at an offset from a0, then jumps to another point in the code.
- `copy_audio_descriptor_fields`: Copies the word at offset 28 of the structure in a0 to offset 30, stores a1 into offset 4, writes a global pointer into offset 0 of the structure in a4 and sets its offset 4 to decimal 32; if the byte at offset 11 of that structure is nonzero it branches away, otherwise it writes the same global pointer into offset 10 of the structure in a6 and sets its offset 100 to decimal 32 before branching.
- `jump_to_update_audio_channel_playback`: Jump stub: passes control straight on to update_audio_channel_playback.
- `jump_to_reset_channel_state_flags`: Jump stub: passes control straight on to reset_channel_state_flags.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_st_move_clr_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_sf_bra`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `initialize_single_audio_channel`: Sets ADKCON to disable automatic triggers, stores a channel index into a global word, then loops to find the correct audio DMA slot by doubling a bitmask.
- `shift_noise_bit_register`: Shifts one bit derived from a status value into a 16-bit shift register and a second shared word, then returns four times the computed value.
- `advance_audio_channel_state`: Counts down a per-channel timer and, when it reaches zero, reloads four words from a source record into the audio channel's pointer, length, period and volume registers.

### logged disk load from Disk.1

- `initialize_audio_channel_table`: If an initialization flag is clear, loops four times reading length and period pairs from a data table, building entries in a global array with pointer, halved length, and a computed value from dividing an address by the period.
- `frag_lea_sf_move_rts`: Short code fragment that loads the address of a location in the code into a3, then clears the memory at an offset from a3, then copies 15 to a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 640 to d1, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `check_and_jump_via_trap`: Performs a check against a value in d4 that may trigger a trap if the condition fails, then clears a bit in memory pointed to by a4, sets bits in a byte at offset 1 of a2, and jumps to an absolute address after loading a value from a6.
- `return_input_byte_unchanged`: Returns the byte in D0 without changing it.
- `set_fixed_bits_in_byte`: Sets bits zero, two, four, five and six of the byte in D0 and returns the result.
- `bitwise_or_byte`: Performs a bitwise OR operation between the contents of a data register and a constant value, returning the result.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `bitwise_or_byte_2`: Returns the result of a bitwise OR between a data register and a specific byte value.
- `frag_ori_divs_bra`: Short code fragment that merges 0 into d0, then divides d3 by the memory at a4 (advancing a4) (signed), then merges 1 into d0, then merges 0 into d0, then jumps to another point in the code.
- `allocate_memory_and_load_hunk_data`: Calls exec.AllocMem to allocate memory, then uses exec.Disable and exec.SuperState for privileged access.
- `process_hunk_header_entry`: Checks if the header type at the pointer in a0 equals 1011 (HUNK_HEADER); if so, reads the number of hunks from offset 8, adjusts stack pointers by that count times four, sets a byte at global offset 1352 to 3, clears bit 0 of the byte at offset 448, and conditionally decrements counters at offsets 1345 and 944.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_custom_chip_state`: Runs a fixed-length delay loop, stores the custom chip base address and several structure pointers in its stack frame, then calls helper routines and copies their results back into structure fields.
- `clamp_scroll_and_update_view`: Clears a flag byte at offset 1449 of the global structure, then if a condition byte at offset 1346 is zero, saves and sets a counter byte at offset 1349 to one.
- `initialize_game_and_check_cia`: Calls several sub-routines including one that copies a fixed block to a buffer, then sets byte 1326 of the global structure to 70 and clears byte 1440.
- `frag_jsr_moveq_rts_2`: Short code fragment that calls poll_until_flag_then_call, then calls another routine, then loads 24 into d0, then calls another routine, then returns.
- `initialize_display_and_install_interrupts`: Calls several sub-routines including one that decrements nibble-matching entries, then loads graphics view and copper list state.
- `wait_for_raster_position_sync`: Polls the raster position register until its value passes a fixed threshold, then sets a flag word and stores a set of pointers into a structure.
- `clear_buffer_and_set_pointers`: Zero-fills a buffer whose length is taken from D0, then calls a helper.
- `initialize_structure_pointer_table`: Stores a long list of pointers into a structure, each one a base address plus a fixed offset, and fills a block of 64 words with the value 65280.
- `pack_condition_flags_into_global`: Builds a flag byte from the extend, negative and zero conditions of D0, stores it together with the upper word of D0 into a global variable, and increments that variable.
- `process_joystick_key_input`: Reads a byte from offset 1324 of the structure in a5, clears it, then dispatches on its value: when a flag at offset 580 is zero it sets bits 6, 5, or 4 of the byte at offset 1316 for values 88, 82, and 64 respectively; otherwise it toggles bit 0 of offset 1351 for value 95, stores the byte into offset 1348 for value 85, or clears offset 1348 as a default.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_lsr_rts_2`: Short code fragment that copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 0 into d0, then returns.
- `initialize_driver_subsystem_2`: Stores the input pointer in d0 plus 14 into offset 0 of the structure pointed to by d0 (now in a5), then calls six subroutines in sequence to perform initialization steps, reads a byte from offset 12 of the structure into d0, restores registers d1 through d7 and a0 through a6 from the stack, and returns.
- `save_and_reset_custom_registers_2`: Reads INTENAR, INTREQR, DMACONR, and ADKCONR from the custom chip base at a fixed address and stores them into offsets 4, 6, 8, and 10 of the structure in a5, then writes new values to DMACON (16), INTENA (16384), INTREQ (2), and ADKCON (first 32767 then 33024) to reconfigure DMA and audio.
- `frag_bclr_moveq_dbra_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then loops back while counting down d0, then calls another routine, then returns.
- `frag_move_dbra_btst_bne_rts_2`: Short code fragment that copies 3000 to d6, then loops back while counting down d6, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bclr_bsr_bra_2`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `clear_ciab_bit2_and_wait_2`: Calls a subroutine, then clears bit 2 of the CIAB parallel register (CIA-B Port B data register), stores 33296 at offset 150 and copies a long from the pointer in a5 to offset 32 of the structure in a6.
- `frag_clr_move_rts_2`: Short code fragment that clears the memory at an offset from a6, then copies 16 to the memory at an offset from a6, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies a fixed memory address to d6 (2 times in a row), then tests bit 4 of d6, then branches if the last result was zero, then returns.
- `set_bit_fifteen_on_four_words_2`: Reads four 16-bit words from offsets 4, 6, 8, and 10 of the structure in a5, sets bit 15 on each value, then stores them to offsets 150, 154, 156, and 158 respectively of the structure in a6.
- `scan_bitmask_for_terminator_pattern`: Reads 32-bit words from a buffer whose base pointer is stored at offset 0 of the structure in a5, iterating over 14112 rows (decimal 14200).
- `scan_bitmask_for_terminator`: Loops over rows counted by d3, reading 32-bit words from a buffer in a0 and testing each of 16 bits (shifted left) for the high word equaling 17492; if found, it jumps to a fragment that stores zero at offset 12 of a5 and returns, otherwise it increments a row counter and continues until all rows are scanned.
- `frag_subi_bmi_move_rts_2`: Short code fragment that subtracts 6700 from d5, then branches if the last result was negative, then copies 0 to the memory at an offset from a5, then returns.
- `frag_move_rts_4`: Short code fragment that copies 1 to the memory at an offset from a5, then returns.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_movem_lea_move_moveq_eor_dbra_cmp`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies the memory at a0 (advancing a0) to d0, then loads 6 into d1, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then compares d0 with an address, then jumps to another point in the code.
- `frag_lea_clr_bra`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `blit_bitplanes_and_copy_data`: Calls another routine, sets several fields in the structure pointed to by a5 (offsets 1228, 972, 974, 978, 1343, 984, 982), then loads two bitplane pointers from offsets 568 and 564, swapping them if bit 0 of offset 434 is clear.
- `frag_movem_lea_move_moveq_eor_dbra_cmp_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies the memory at a0 (advancing a0) to d0, then loads 117 into d1, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then compares d0 with an address, then jumps to another point in the code.
- `frag_lea_clr_bra_2`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `decode_sprite_tile_data`: Reads two bytes at offset 1341 and 1353 from the structure in a5, selects a source data table based on their sum, then loops up to 289 times decoding sprite tile entries: each entry specifies a row count, per-row flags, and tile indices resolved through lookup tables at offsets 39994 or 40124, writing decoded bytes into the buffer pointed to by offset 496 in a5 and storing word offsets into the table at offset 508.
- `verify_checksum_of_data_block`: Saves registers d0 through d2 and a0 on the stack, then loads a pointer to an absolute address.
- `frag_lea_clr_bra_3`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `initialize_state_and_run_phases`: Pops registers from the stack, sets byte at offset 1228 to 1, zeroes words at offsets 972, 974, and 978 of a5, writes 4 to offset 1343, stores 64 into offsets 984 and 982, calls a four-routine sequence with d1 set to 79, then compares the word at offset 984 against 160; if less it branches to a position-stepping routine, otherwise it falls through to another phase.
- `advance_positions_and_wrap_row`: Adds eight to a position field and, after sixteen steps, wraps it to the next row and resets two fields to 160.
- `step_positions_then_countdown`: Steps two position fields by four until a helper returns zero or the position reaches 160.
- `call_four_routines_in_sequence`: Calls four unnamed routines one after another and then returns.
- `frag_jsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `call_four_routines`: Calls four different routines in succession.
- `fill_grid_with_sequence_values`: Waits briefly, then fills a grid of 16-bit cells with values from a pseudo-random sequence whose seed is read from two CIA register bytes.
- `frag_lea_clr_bra_4`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `fill_grid_with_sequence_values_2`: Repeats the grid-filling pattern of its neighbour: a short wait, then 16-bit cells are filled from a pseudo-random sequence seeded from CIA registers, looping until a flag or counter ends the fill.
- `compute_xor_checksum_loop`: Saves registers d0-d2 and a0 on the stack, then XORs 117 consecutive longwords read from a table at an absolute address into d0.
- `frag_lea_clr_bra_5`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `mute_audio_and_call_dispatch`: Pops registers, loops 4 times calling a poll-and-call helper with d0 as channel index, then calls another poll helper with d0=0 and d1=10, stores 65535 at offset 1106 of a5, zeroes all four audio volume registers (AUD0VOL through AUD3VOL), saves all registers, loads a function pointer from offset 920 of a5 into a0, and calls it with d0=0.
- `call_helpers_and_clear_field`: Calls a helper, then two function pointers taken from a structure at fixed offsets, and clears a 16-bit field.
- `poll_until_flag_then_call`: Repeats a loop until the flag byte at offset 1349 becomes non-zero.
- `poll_and_execute_loops`: Repeats a polling loop that checks a flag byte at a specific offset and executes a series of nested routine calls based on that flag.
- `poll_until_flag_then_call_2`: Repeats the same polling loop as its neighbours, waiting on the flag byte at offset 1349 and calling helpers in fixed counts.
- `setup_blit_transfer_sequence`: Waits while a busy bit in the byte at offset two of the block in A3 is set, then writes a set of word fields and pointers.
- `xor_fold_check_magic_constant`: Loads a 32-bit value from a table pointed to by a0, then XOR-folds seven consecutive 32-bit words from that same table into an accumulator using exclusive-or in a loop of seven iterations.
- `frag_lea_clr_bra_6`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `blend_pseudorandom_mask_with_cia`: Calls another routine twice, calls a third routine, then reads CIAA_PRA and CIAB_TODLOW to form a seed; it loops over 40 rows of a buffer (selected by bit 0 of offset 434) performing three masked merges per word using a pseudorandom value derived from the seed and a mask table at 41192, combining AND and OR operations across four words per row with nested loops.
- `frag_movem_movea_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the memory at an offset from a5 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `mask_buffer_with_word_table`: ANDs each of 40 rows of four consecutive words from a mask table at 41194 into a destination buffer starting at offset 2430 of the structure in a6, applying the same four-word mask to four regions spaced 8960 bytes apart (at offsets -2, +8960, +17920, and +26880 relative to the current position), advancing by 32 per row.
- `xor_check_and_clear_words`: Loads two longwords from a table at an absolute address, XORs them together in a loop of 118 iterations, and compares the result against a constant.
- `frag_lea_clr_bra_7`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `clear_word_array_at_offset`: Pops registers from the stack, loads the address at offset 5900 of a5 into a0, then writes zero as a 16-bit word eight times in succession (at offsets 0 through 14 from a0), restores registers, and returns.
- `clear_strided_byte_table_2`: Clears a global byte at offset 1239 of the structure in a5, then loops 24 times writing zero to each element of a strided table pointed to by a pointer loaded from offset 536 of that structure, advancing by 10 bytes per iteration.
- `verify_checksum_at_fixed_address`: Saves registers d0 through d2 and a0 on the stack, loads a pointer to absolute address 42914, then XORs seven consecutive longwords read from that table into d0, and compares the result to the constant an address before branching forward.
- `frag_lea_clr_bra_8`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `iterate_rows_calling_subroutine`: Sets up nested loops using counts from d3 and d4 (each decremented by one), then iterates over rows calling another routine with an incrementing column index in d0 for each iteration of the inner loop.
- `frag_cmp_blt_bge_rts_2`: Short code fragment that compares d0 with 16, then branches if the comparison was less, then compares d0 with 224, then branches if the comparison was greater or equal, then compares d1 with 4, then branches if the comparison was less, then compares d1 with 196, then branches if the comparison was less, then returns.
- `render_bitmask_row_to_buffers`: Loads two bitmap pointers from offsets 564 and 568 of a5, computes a byte offset from d0 (shifted right by 3) plus d1 multiplied by 40, then loops 4 times over rows spaced 8960 bytes apart; each iteration clears a bit in both bitmaps at the position derived from d0 modulo 8, then conditionally sets that bit based on the lowest bit of d2 which is rotated right each pass.
- `compute_trigonometric_displacement_loop_2`: Saves registers, copies two input words from d0 and d1 into d4 and d5, then loops 360 times; each iteration calls a sine lookup routine and a cosine lookup routine with an index in d7, scales the results via another helper, adds them to the saved base values in d4 and d5, passes the combined pair to a plotting routine, and increments the angle counter until it reaches 360.
- `lookup_sine_table_quadrant`: Takes a signed index in d7, doubles it, and selects a 16-bit word from a table at address 43418 using quadrant-based indexing with reflection: values below 180 are read directly, values 180-359 use a mirrored offset, and values 360-539 or above negate the result.
- `frag_subi_move_neg_bra_2`: Short code fragment that subtracts 360 from d0, then copies an indexed entry from a0 to d0, then negates d0, then jumps to another point in the code.
- `frag_subi_move_sub_bra_2`: Short code fragment that subtracts 180 from d0, then copies 180 to d1, then subtracts d0 from d1, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `lookup_cosine_table_quadrant`: Takes a signed index in d7, doubles it, and selects a 16-bit word from a table at address 43598 using quadrant-based indexing with negation: values below 180 use a negated mirrored offset, values 180-359 negate the result, and higher ranges apply further sign adjustments.
- `frag_subi_neg_move_bra_2`: Short code fragment that subtracts 360 from d0, then negates d0, then copies an indexed entry from a0 to d0, then negates d0, then jumps to another point in the code.
- `frag_subi_move_sub_neg_bra_2`: Short code fragment that subtracts 180 from d0, then copies 180 to d1, then subtracts d0 from d1, then negates d1, then copies an indexed entry from a0 to d0, then negates d0, then jumps to another point in the code.
- `frag_neg_move_movem_rts_2`: Short code fragment that negates d0, then copies an indexed entry from a0 to d0, then restores saved registers from the stack, then returns.
- `frag_tst_bmi_mulu_swap_rts_2`: Short code fragment that tests d0, then branches if the last result was negative, then multiplies d0 by d1 (unsigned), then swaps the halves of d0, then returns.
- `frag_neg_mulu_swap_rts_2`: Short code fragment that negates d0, then multiplies d0 by d1 (unsigned), then swaps the halves of d0, then negates d0, then returns.
- `xor_check_set_mode_and_call`: Loads two longwords from a table at an absolute address, XORs them together in a loop of 7 iterations, and compares the result against a constant.
- `frag_lea_clr_bra_9`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `set_mode_and_call_handler`: Tests bit 0 of a global byte at offset 1341 in the structure pointed to by a5; if set, stores 2 into a word at offset 1106, otherwise stores 0.
- `swap_block_with_fill_byte`: Copies 168 bytes in reverse from a source area (pointer at offset 472 plus 3730 of the structure in a5) into a buffer at offset 9508, simultaneously writing a fill byte—looked up from a small table indexed by a global byte at offset 1341—into each source position as it is read.
- `frag_lea_clr_bra_10`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `copy_fill_byte_reversed_block`: Reads a byte from a small lookup table indexed by a global byte at offset 1341, then copies 168 bytes in reverse from a source area (pointer at offset 472 plus 3730) into a buffer at offset 9508 of the structure in a5, overwriting each copied byte with the fill value.
- `copy_block_to_reversed_buffer_2`: Copies 168 bytes from the buffer at offset 9508 of the structure in a5 into a destination area (pointer at offset 472 plus 3730) in reverse order, with no fill byte written.
- `frag_lea_clr_bra_11`: Short code fragment that loads the address of a location in the code into a5, then clears the memory at a5 (advancing a5), then jumps to another point in the code.
- `copy_block_to_reversed_buffer`: Copies 168 bytes from a buffer at offset 9508 of the structure in a5 into a destination area (pointer at offset 472 plus 3730) in reverse order, advancing the source forward and the destination backward each iteration.
- `frag_jsr_2`: Short code fragment that calls another routine.
- `blit_word_pattern_to_bitplane`: Selects one of two bitplane pointers from offsets 572 and 576 based on bit 0 of a flag at offset 434, then performs a nested loop blitting 16-bit words from a source plane to a destination plane using a mask table loaded from a local constant area; the innermost loop applies AND/OR masking across four word offsets per row with strides of 20 and 640 bytes.
- `walk_entry_lists_with_helper`: Clears three state fields, then walks two lists of three-word entries, calling a helper for each entry until a negative entry ends the list.
- `select_buffer_and_compute_offset`: Chooses one of two buffer pointers according to bit zero of a flag byte, then stores that pointer minus forty times the row number into a structure field.
- `process_hunk_records_with_helpers`: Makes ten helper calls while comparing record types against AmigaDOS hunk codes, which marks it as part of executable loading.
- `update_display_and_draw_sprites`: Calls a helper routine, then checks a byte at offset 1449 in the structure; if it equals one it calls another routine with argument 26 and increments the byte masked to three bits.
- `format_number_as_decimal_text`: Fills a seven-byte buffer with the less-than character, then writes the decimal digits of the value in D0 by repeated division by powers of ten from one hundred thousand down, suppressing leading zeros.
- `advance_ring_buffer_entry`: Advances a pointer field through a ring of entries, wrapping at two fixed end addresses and skipping one position when a flag word is zero.
- `copy_fixed_block_to_buffer`: Copies a fixed block of 154 bytes from a constant source address into a buffer in the structure addressed by A5, then points an index field at the buffer start.
- `load_graphics_view_and_copper`: Calls two graphics library functions through the library base, one of them loading a view, and stores pointers in the structure.
- `install_copper_list_view_state`: Looks up a graphics structure through the library base and records its pointers, loading the view on the first pass.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `set_copper_registers`: Stores a constant value into a global variable and copies the address of another routine into two different global variables.
- `build_copper_entry_block`: Fills four list entries with computed addresses spaced 8960 bytes apart and stores the first entry's address.
- `tiny_ori_ori_ori`: Small routine of 3 instructions that merges 0 into d0, then merges 0 into d0, then merges 0 into d0.
- `build_copper_entry_block_2`: Performs the same block build as its neighbour: four computed entries spaced 8960 bytes apart, a 58-longword copy from a global, and ten words copied into the destination at offset 170.
- `toggle_saved_pointer_state`: Toggles a saved-pointer state: when the flag at offset 132 is set, it restores the pointer from offset 128 into offset 438 and clears the state; otherwise it saves the pointer from offset 124 and sets the state.
- `setup_interrupt_server_node`: Initializes an interrupt-server node with a handler address and a priority byte of 127, then either records a stored handler pointer or calls a library function.
- `frag_bmi`: Short code fragment that branches if the last result was negative.
- `access_interrupt_request_register`: The hardware facts show this routine touches the interrupt request register and calls one tiny routine that sets a bit in D1.
- `reinstall_interrupt_server_node`: Calls a library function to detach the stored interrupt-server node when its pointer is zero, then sets the node's handler and priority fields.
- `call_library_vector_174`: Library stub: loads a library base from a global variable and calls the library function at offset minus 174 of that base, returning its result to the caller.
- `copy_block_to_two_buffers`: Calls another routine, then copies 32 words from a structure field into two destination buffers.
- `clear_structure_word_block`: Zeroes a block of 32 words starting at offset eight of the structure addressed by A5, then calls one other routine.
- `clear_sixteen_word_block`: Zeroes sixteen words starting at offset eight of the structure addressed by A5, then calls one other routine and returns the value in D0.
- `decrement_nibble_matching_entries`: For each level from fifteen down to one, decrements every one of 32 words whose low, middle or high nibble equals that level.
- `increment_entries_matching_nibbles`: For each level from fifteen down to one, increments the destination word for every one of 32 source words whose low, middle or high nibble is at least that level.
- `decrement_sixteen_entry_nibbles`: For each level from fifteen down to one, decrements every one of sixteen words whose low, middle or high nibble equals that level.
- `copy_words_into_block`: Copies 32 words from the source address passed in A0 into the structure block at offset eight, then calls one other routine and returns D0.
- `copy_doubled_words_from_caller`: Copies sixteen words from a source buffer pointed to by offset 8 of the caller's frame into the table at offset 8 of the a5 structure, shifting each word left by one bit before storing it.
- `copy_and_double_word_table`: Reads fifteen source words from the caller's frame at offset 8, shifts each left by one bit, and stores the result into a destination table starting at offset 1108 of the structure in a5.
- `increment_sixteen_entry_nibbles`: For each level from fifteen down to one, increments the destination word for each of sixteen source words whose nibble is at least that level.
- `decrement_sixty_three_nibbles`: For each level from fifteen down to one, decrements each of 63 words in the block at offset 1486 whose low, middle or high nibble equals that level.
- `increment_sixty_three_nibbles`: For each level from fifteen down to one, increments each of 63 words in the block at offset 1486 whose nibble is at least that level, copying its source from a global table.
- `clear_and_copy_display_tables`: Clears a block of 64 words at offset 1486, copies a 364-byte table from a global into the structure at offset 1758, and copies five longwords into split high and low words at offset 1928.
- `copy_word_blocks_with_delay`: Copies a 32-word block between two offsets of the structure, then copies two further 16-word blocks, and finishes with a short delay loop.
- `scan_map_tiles_for_visible_entries`: Iterates over map tile entries advancing a row counter until it reaches one hundred, checking each entry's flag bit 0 and comparing its x-coordinate against a global offset to filter entries within a horizontal range of zero to one hundred ninety-two.
- `process_map_tile_collisions_2`: Loops up to one hundred times over map tile entries, reading each entry's position and comparing it against the current object coordinates stored at the structure in a2.
- `compute_byte_offset_pointers`: Loads a base pointer from offset 544 of a5, multiplies zero by 22 to produce offsets in d1 and d6 (both zero), multiplies 92 by 22 to produce an offset in d2 and d5.
- `scan_map_tiles_for_sprites`: Iterates over 12 rows of map data from a tile pointer table, checking each 8-byte tile entry for a positive type byte, a matching lookup-table value of 1, and bit 3 clear in the flags byte.
- `initialize_sprite_entries_from_table`: Checks a global flag at offset 1335 and returns immediately if zero; otherwise it tests bit 0 of a byte at offset 1327, sets that bit, calls another routine to obtain a table index, then loops eight times filling sixteen-byte sprite entries at the a2 pointer with coordinates derived from two bytes in a ROM table and offsets stored at positions 976, 980 and 982 of the a5 structure.
- `offset_and_process_map_entries`: Loops up to one hundred times over map tile entries, adding signed byte values at offsets 12 and 13 of each entry to the x and y coordinates at offsets 0 and 2 respectively, then calls a coordinate-processing routine.
- `compare_coordinates_select_direction`: Validates that the word at offset 0 of the structure in a2 is non-negative and at most 192, then compares it against the upper word of d2 and the word at offset 2 against the upper word of d3 to compute a direction index in d4.
- `frag_bclr_move_tst_bmi_cmp_bhi_moveq_js`: Short code fragment that clears bit 0 of the memory at an offset from a2, then copies the memory at an offset from a2 to d0, then tests d0, then branches if the last result was negative, then compares d0 with 192, then branches if the comparison was higher (unsigned), then loads 8 into d3, then copies the memory at an offset from a2 to d1, then calls another routine, then returns.
- `dispatch_state_via_jump_table`: Checks that a global flag at offset 1331 is nonzero, then computes an index from two global bytes (offsets 1341 and 1345) to look up a function pointer in a static jump table.
- `frag_ori_move_bra`: Short code fragment that merges 14 into the memory at a6 (advancing a6), then merges an address into a fixed memory address, then merges an address into d4, then merges 2 into d0, then copies 8 to the memory at an offset from a5, then jumps to another point in the code.
- `set_descriptor_fields_and_compute_offset`: Stores the value 50 as a byte at offset 1328 of the structure in a5, calls another routine with a pointer to a fixed table in a1, then writes three words into the structure at offsets 1084 (value 25), 1086 (value 40) and 1088 (value 8).
- `frag_lea_bsr_moveq_move_lsl_addi_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then calls another routine, then loads 0 into d0, then copies the memory at an offset from a5 to d0, then shifts d0 left by 3, then adds 160 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then returns.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then copies 5 to the memory at an offset from a5 (2 times in a row), then copies 75 to the memory at an offset from a5, then copies 20 to the memory at an offset from a5, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `set_descriptor_fields_and_clear_flags`: Writes the value 39 as a word at offset 1084 and 8 as a word at offset 1088 of the structure in a5, saves a0 on the stack, calls another routine, then restores a0.
- `decrement_timers_adjust_state_flags_2`: Decrements a countdown byte at offset 1 of the structure in a1, resetting it to 4 and calling another routine when it reaches zero.
- `decrement_timers_adjust_state_flags`: Decrements a countdown byte at offset 1 of the structure in a1, resetting it to 4 and calling another routine when it reaches zero.
- `frag_btst_beq_divu_move_rts`: Short code fragment that tests bit 0 of the memory at an offset from a0, then branches if the last result was zero, then divides d0 by 9 (unsigned), then branches if the last result was zero, then copies d0 to the memory at an offset from a0, then returns.
- `process_entity_type_three_effects`: Calls another routine, then checks if the word at offset 4 of the entity structure is 3.
- `check_type_and_increment_counters`: Compares the word at offset 4 of the structure in a1 against 9 and branches away if not equal.
- `decrement_counters_compute_animation`: Decrements two signed bytes at offsets 15 and 25 of the structure in a1 by 2 each.
- `frag_move_rts_5`: Short code fragment that copies 3 to the memory at an offset from a1, then returns.
- `advance_animation_frame_counter`: Calls another routine, then increments a frame counter byte at offset 1445 of the base structure in a5, masking to 4 bits.
- `clamp_counter_reload_timer_spawn_effect`: Clamps d7 to a maximum of 8 by computing 8 minus d7 when the flags indicate overflow, then stores the result into byte 8 of the structure in a1.
- `copy_descriptor_block_to_global_buffer`: Stores a2 into a global pointer at offset 900, then copies a fixed-layout record from a1 into a buffer at offset 3230 of the base: two words, a word adjusted by a global value at offset 978, a long, another word, and a count byte.
- `update_sprite_positions_and_animate`: Updates sprite screen positions by adding offsets from a 3-byte-per-entry table indexed through a pointer at offset 900 of the structure in a5, decrements a frame counter at offset 3236 and advances to the next animation entry when it reaches zero.
- `process_sprite_animation_frames_2`: Calls a helper to obtain two word values, then iterates over sprite entries of 10 bytes each from a table.
- `frag_btst_beq_bclr_bset_bra`: Short code fragment that tests bit 5 of the memory at an offset from a1, then branches if the last result was zero, then clears bit 0 of the memory at an offset from a1, then sets bit 0 of the memory at an offset from a1, then jumps to another point in the code.
- `process_sprite_animation_frames`: Clears a byte at offset 8 of the structure in a1, then reads index and count bytes from offsets 6 and 9.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `iterate_table_entries_with_loop`: Doubles d5 to use as a word index into an absolute table, loads a base pointer from offset 504 of the structure in a5, adds the indexed value and then a product of d7 times 8 (from d4) to form a final address.
- `frag_movem_andi_movea_bsr_bset_bra`: Short code fragment that saves registers on the stack, then masks d6 with 255, then copies a0 to a1, then calls another routine, then copies a2 to a0, then sets bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `configure_blitter_display_parameters`: Clamps a count in d7 to a maximum of 30, masks a value in d6 to 8 bits, calls a sprite display position setup routine, clears bit 0 of a byte at offset 1338 of the structure in a5, computes a doubled product of the clamped count and the masked value into d4, then branches forward to the main blit loop.
- `setup_sprite_display_position`: Computes chip-memory source addresses for sprite data by adjusting pointers based on scroll offsets, then writes display control words (base address, dimensions, modulo) into a four-entry table at offsets 64 through 102 of the structure in a3 using a loop of three iterations.
- `blit_chip_memory_to_bitmap`: Compares a1 against a stored pointer at offset 756 and returns if they match.
- `increment_state_byte_return_zero`: Increments the byte at offset 1326 of the structure addressed by A1 and returns zero.
- `read_mouse_joystick_state`: Reads the mouse and joystick port movement registers, with the choice driven by a status field, and compares the bits against a previously stored value.
- `return_from_subroutine_3`: performs a sequence of instructions that results in a return from the current subroutine without modifying any registers or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bset_bra`: Short code fragment that sets bit 3 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_movem_bsr_bra`: Short code fragment that saves registers on the stack, then calls another routine, then jumps to another point in the code.
- `frag_movem_bsr_bset_tst_bmi_moveq_bra`: Short code fragment that saves registers on the stack, then calls another routine, then sets bit 2 of the memory at an offset from a0, then tests d7, then branches if the last result was negative, then loads 0 into d2, then loads 1 into d3, then loads 0 into d0, then loads 0 into d1, then jumps to another point in the code.
- `initialize_object_entry_fields`: Tests bit 0 of a flag byte at offset 4 of the structure pointed to by a0 and branches away if already set; otherwise stores d0 as a word at offset 0, d1 as a word at offset 2, d2 as a byte at offset 5, sets bit 0 of the flag byte, and writes 1 to offset 6.
- `frag_adda_dbra_movem_rts`: Short code fragment that adds a1 to a0, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bset_bra`: Short code fragment that saves registers on the stack, then calls another routine, then sets bit 3 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_movem_bsr_bra_2`: Short code fragment that saves registers on the stack, then calls another routine, then jumps to another point in the code.
- `build_fragment_displacement_record`: Calls an allocator routine, sets bit 2 of a byte at offset -6 from the returned pointer, then if a sign flag in d7 is non-negative computes signed horizontal and vertical displacements from coordinates at offsets 976, 980, and 982 of a global structure plus a direction byte at offset 1235.
- `allocate_object_from_pool`: Checks whether a global counter at offset 1231 equals 50 and exits if so; otherwise increments that counter, walks a linked list of 16-byte entries from a pool pointer at offset 528 to find an unused slot (bit 0 clear), clears the first two bytes, sets bit 0 as an in-use flag, and stores d0 and d1 as words at offsets 2 and 4 of the new entry.
- `update_missile_positions`: Loops over 49 entries of a 22-byte-per-entry table pointed to by a global pointer, decrementing each active entry's timer at offset 18 and resetting it from offset 19 when it reaches zero.
- `update_projectile_positions_and_bounds`: Loops over 9 entries of 8 bytes each starting at offset 6060 in the global structure, checking bit 0 of byte 4 as an active flag.
- `update_spawn_slot_positions_2`: Updates spawn slot positions by reading a wave counter from offset 986, indexing into a table at an absolute address, calling a blitter routine via function pointer at offset 916, then looping over active slots to compute coordinates from velocity offsets stored in a secondary table.
- `frag_move_moveq_add_2`: Short code fragment that copies the memory at a1 (advancing a1) to d2, then copies the memory at a1 (advancing a1) to d3, then loads 0 into d0, then loads 0 into d1, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a5 to d1, then adds d2 to d0, then adds d3 to d1.
- `spawn_entity_from_pool`: Increments a spawn counter, scans a 10-byte entity pool for an unused slot, and if found marks it active, optionally sets a second flag, then stores type, two coordinate words, another word, and a value computed by multiplying a register by 40 into the slot.
- `update_spawn_slot_positions`: Iterates through an array of 24 spawn slots, decrementing each active slot's timer and updating its coordinates based on velocity while checking screen boundaries.
- `check_and_initialize_spawn_slots`: First checks two flag bytes at offsets 1250 and 1249 of a global structure; if offset 1250 is nonzero and offset 1249 is zero, it sets offset 1249 to 1 and returns.
- `frag_movem_moveq_move_movea_add_jsr_rts`: Short code fragment that saves registers on the stack, then loads 0 into d7, then copies the memory at an offset from a0 to d7, then copies the memory at an offset from a5 to a0, then loads 1 into d6, then adds d7 to d7, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_movea_add_jsr_rts`: Short code fragment that saves registers on the stack, then loads 14 into d7, then copies the memory at an offset from a5 to a0, then loads 1 into d6, then adds d7 to d7, then calls another routine, then restores saved registers from the stack, then returns.
- `scroll_background_strip_by_index`: Reads a scroll index byte from offset 1249 in the global structure; if nonzero, computes an x-offset by subtracting the index shifted left by 4 from the coordinate at offset 980.
- `iterate_active_slots_and_draw`: Loops up to 30 times over a table of 22-byte entries starting at offset 544 of a global structure, checking bit 0 of byte 15 in each entry.
- `deactivate_all_slots_and_check_boundary`: Calls another routine, then loops over 49 entries of 16 bytes each starting at a pointer loaded from offset 528 in the global structure.
- `frag_movem_moveq_bra_2`: Short code fragment that saves registers on the stack, then loads 2 into d6, then jumps to another point in the code.
- `frag_movem_moveq_bra_3`: Short code fragment that saves registers on the stack, then loads 3 into d6, then jumps to another point in the code.
- `frag_movem_moveq_bra_4`: Short code fragment that saves registers on the stack, then loads 0 into d6, then jumps to another point in the code.
- `dispatch_scaled_coordinate_handler`: Saves registers d2 through d6 and a1, computes an index from d2 scaled by 4 into a table at absolute address 40418, reads two words from that table entry and multiplies each by a value derived from a global byte at offset 1235, then branches on the value of d6 to call one of three different subroutines before restoring registers and returning.
- `test_rectangle_overlap`: Saves all data registers, then checks whether two axis-aligned rectangles defined by corner coordinates in d0/d1 and d4/d5 overlap with velocities d2/d3 and d6/d7; it tests each edge for intersection and returns 1 in d0 if any overlap is found or 0 otherwise, then restores registers.
- `check_overlap_and_resolve_collision`: Calls a rectangle-overlap test using a width of 6 and height of 6 against coordinates at offsets 980 and 984 plus fixed extents 20 and 22.
- `lookup_map_tile_at_grid_position`: Shifts d0 and d1 right by 4 to convert pixel coordinates to grid indices, computes a linear offset into a tile map base at absolute address 3731 adjusted by a plane pointer from offset 472 of the global base, reads one byte from that location as a tile index, and tests bit 0 of the corresponding entry in a lookup table pointed to by offset 932.
- `process_slot_collisions_and_triggers`: Clears a byte at offset 1248, then calls a boundary-check routine with width 5 and height 5.
- `frag_movem_move_moveq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a5 to d1, then loads 22 into d2, then loads 22 into d3, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_movem_moveq_bra_5`: Short code fragment that saves registers on the stack, then loads 16 into d2, then loads 7 into d3, then jumps to another point in the code.
- `check_slot_overlap_and_expire`: Calls a boundary-check routine with width 5 and height 28, then if the result in d7 is not 1, iterates over up to 30 entries of 22 bytes each starting at offset 544 in the global structure.
- `frag_move_moveq_cmpi_beq_jsr_rts`: Short code fragment that copies d4 to d0, then copies d5 to d1, then loads 8 into d3, then compares the memory at an offset from a0 with 1, then branches if the last result was zero, then loads 3 into d3, then calls another routine, then returns.
- `test_overlap_and_trigger_event`: Calls a rectangle-overlap test with width 3 against coordinates at offsets 980 and 984 plus fixed extents 20 and 22.
- `process_map_tile_collisions`: Iterates over map tiles within a 19-by-19 tile grid centered on coordinates in d1, checking each tile against a type table at 40262.
- `resolve_map_tile_collisions`: Computes tile coordinates from offsets in the structure at a5, samples a grid of map tiles via a type lookup table into a local buffer at 1256, then checks each sampled tile type against specific values and clears boundary bytes when edge conditions are met based on sub-tile position.
- `clear_structure_bytes_by_range`: Tests the sum of two byte values against several thresholds and clears specific bytes at offsets 3 through 8 in a structure pointed to by a3 when conditions are met, then branches onward.
- `iterate_slots_test_overlap`: Saves registers, then loops over an array of 30 entries advancing by 22 bytes each iteration, testing bit 0 at offset 15 and checking type or category matches before calling a rectangle overlap test; on overlap it calls additional routines through pointers and returns.
- `frag_btst_moveq_jsr_rts`: Short code fragment that tests bit d0 of the memory at a2, then tests bit d0 of d6, then tests bit d0 of the memory at an offset from a0, then loads 5 into d0, then calls another routine, then returns.
- `process_pending_event_queue`: Checks a global flag at offset 1252 and returns if nonzero; otherwise stores 1 into the byte at a6, reads a mode byte from offset 1242, and if a pending-event counter at offset 1334 is nonzero calls another routine to handle it, clears that counter and bytes 5 through 7 of the structure at a6, sets the global flag at offset 1252 to 1, then calls another routine twice before returning.
- `frag_cmpi_beq_addq_rts`: Short code fragment that compares the memory at an offset from a5 with 4, then branches if the last result was zero, then adds 1 to the memory at an offset from a5 (6 times in a row), then returns.
- `advance_event_sequence_step`: Returns immediately if a step counter at offset 1334 equals 3; otherwise checks a global flag at offset 1252 and if set calls another routine to clear it and zero the byte at a6, then calls another routine which may signal completion; if not done, stores 1 into byte offset 5 plus the current step counter value in the structure at a6 and increments that counter.
- `frag_move_moveq_jsr_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then copies the memory at an offset from a5 to d1, then loads 14 into d3, then loads 89 into d2, then loads 91 into d4, then calls another routine, then returns.
- `frag_moveq_jsr_addq_cmp_bne_rts`: Short code fragment that loads 89 into d0, then calls another routine, then adds 1 to d0, then compares d0 with 92, then branches if the last result was not zero, then returns.
- `frag_jsr_rts_4`: Short code fragment that calls another routine, then returns.
- `frag_jsr_rts_5`: Short code fragment that calls another routine, then returns.
- `frag_move_rts_6`: Short code fragment that copies 1 to the memory at an offset from a6, then copies 1 to the memory at an offset from a5, then returns.
- `frag_move_rts`: Short code fragment that copies 1 to the memory at an offset from a6 (2 times in a row), then copies 1 to the memory at an offset from a5, then copies 289 to the memory at an offset from a5, then returns.
- `frag_jsr_move_rts`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a6, then copies 1 to the memory at an offset from a5, then returns.
- `frag_moveq_jsr_rts`: Short code fragment that loads 24 into d0, then calls another routine, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1 to the memory at an offset from a6 (2 times in a row), then copies 1 to the memory at an offset from a5, then copies 289 to the memory at an offset from a5, then returns.
- `frag_cmpi_beq_addq_subi_rts`: Short code fragment that compares the memory at an offset from a5 with 252, then branches if the last result was zero, then adds 3 to the memory at an offset from a5, then subtracts 2 from the memory at an offset from a5, then returns.
- `frag_jsr_clr_move_rts`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `scan_table_for_range_match`: Loads two coordinate words from a global structure, reads two bytes from a data pointer, calls an overlap test, then scans a table of word entries looking for values matching a computed range or the sentinel 255, advancing by 2 each iteration.
- `scan_data_table_for_range_match`: Computes a row count from d3 and d1, then loops over rows advancing a pointer in a0 by 2 each iteration; for each row it compares a computed boundary value against the byte at a0, skipping to offset 1 if below, checking for a 255 sentinel or an upper-bound match before continuing, and exits early on sentinel or successful comparison.
- `frag_cmpi_beq_cmp_bcc_addq_dbra_moveq_b`: Short code fragment that compares the memory at a0 with 255, then branches if the last result was zero, then compares d1 with the memory at a0, then branches if the carry flag is clear, then adds 2 to a0, then loops back while counting down d3, then loads 0 into d0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `test_range_and_call_handler`: Saves registers d0-d5/a1, loads two coordinate words from offsets 980 and 984 of the structure in a5 into d0 and d1, sets d2 to 18 and d3 to 20, then calls another routine to test for a range match.
- `dispatch_handler_from_table`: Saves all data and address registers, computes an index by doubling the byte at offset 1345 of the structure in a5 and adding it to the byte at offset 1341, uses that sum as a word-indexed entry into a jump table, then calls the routine found at that table entry before restoring all registers and returning.
- `send_commands_update_counters`: Calls a routine through a pointer at offset 916 of the structure in a5 twice with value 260, then sets bytes at offsets 1332 and 1342 to 1, adds 5 to the long at offset 888, subtracts 8 from the word at offset 1082, and branches to another routine.
- `frag_lea_move_cmpi_beq_bra`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies the memory at an offset from a1 to d4, then copies the memory at an offset from a1 to d5, then compares the memory at an offset from a1 with 6, then branches if the last result was zero, then jumps to another point in the code.
- `offset_rectangle_and_test_overlap`: Reads signed bytes at offsets 14 and 15 of the structure in a1, adds them to coordinates d4 and d5 respectively, then adds 8 to d4 and 16 to d5 to form an offset rectangle.
- `frag_bcc_clr_btst_beq_move_bra`: Short code fragment that branches if the carry flag is clear, then clears the memory at an offset from a5 (3 times in a row), then tests bit 0 of the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `clear_flag_call_spawn_routine`: Clears a byte at offset 1367 in the global structure, calls another routine, then reads three bytes from a pointer at offset 904, adds two words from a structure at offset 3230 to form coordinates, and calls a spawning routine with those values.
- `send_command_add_score_flag`: Calls a routine through a pointer at offset 916 of the structure in a5 twice with value 267, then adds 500 to the long at offset 888, sets the byte at offset 1342 to 1, calls another routine with d3 equal to 1, and returns with d2 equal to 1.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 0 into d2, then returns.
- `iterate_and_decrement_counters`: Tests bit 0 of the byte at offset 0 of the structure in a1 and exits early if set.
- `decrement_counter_handle_expiry`: Compares a computed size against a limit, decrements a countdown byte at offset 1443, reloads it from offset 1444 when it reaches zero, clears bit 0 of the entry in a1, and if a mode byte equals 4 calls a routine then adds 5 to a score counter and sets flags.
- `check_tile_collision_flags`: Computes a pointer into a tile data table using nibbles from d0 and d1 shifted right by 4 and multiplied by 13, then tests bit 0 of successive bytes indexed through a lookup table at offset 932 of the structure in a5, branching early if any tested bit is set.
- `frag_movem_movea_bra_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a3, then jumps to another point in the code.
- `iterate_entries_test_overlap`: Saves registers, loads fixed dimensions of 16 into d2, d3, d6, and d7, then loops over an array of 30 entries advancing by 22 bytes each iteration, skipping entries whose byte at offset 21 is zero or whose bit 0 at offset 15 is clear, calling a rectangle overlap test on the remainder.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `wait_for_byte_change`: Spins on a comparison of a record byte with itself, so the loop only ends if hardware changes that byte between reads.
- `frag_movem_move_bsr_dbra_rts`: Short code fragment that saves registers on the stack, then copies d0 to d7, then calls another routine, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_lsl_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a3, then copies the memory at an offset from a3 to d0, then shifts d0 left by 8, then loads the address of a fixed memory address into a3, then copies the memory at an offset from a3 to d0, then copies d0 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `compute_wrapped_modulo_value`: Reads a 16-bit counter at offset 1072 of the structure in a5, computes its value modulo 10 using shifts and subtraction, then stores the result back.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a5 to a7, then jumps to another point in the code.
- `check_cia_and_display_status`: Reads CIA hardware registers and compares values against AmigaDOS hunk type codes, then displays status strings including 'GET', 'READY', and 'PLAYER' prompts.
- `run_main_game_frame`: Large per-frame routine called from three external routines that updates projectile positions, spawn slot timers and coordinates, moves fragments, computes a checksum over a table of 117 longwords, tests overlap across an array of 30 entries of 22 bytes each, and dispatches through a jump-table entry.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_flag_and_compute_table_offset`: Clears bit 0 of a byte at offset 448 in the global base, then tests a byte at offset 1357; if nonzero it decrements a byte at offset 1345 by 1 and subtracts 2 from a longword at offset 944.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_flag_and_load_word_pair`: Clears bit 0 of a byte at offset 448 in the global base, then conditionally decrements a byte at offset 1345 and subtracts 2 from a longword at offset 944 if a byte at offset 1357 is nonzero.
- `validate_range_return_zero_2`: Adds d1 to d0, checks that the result is non-negative, between 10 and 170 inclusive, and that a byte at offset 1252 of the structure in a5 is nonzero; if all conditions pass it zeroes d1 and returns, otherwise it falls through without modifying registers.
- `frag_move_neg_rts`: Short code fragment that copies the memory at an offset from a1 to d2, then negates d2, then returns.
- `frag_moveq_move_rts_2`: Short code fragment that loads 4 into d0, then copies the memory at an offset from a1 to d2, then returns.
- `frag_moveq_move_neg_rts`: Short code fragment that loads 6 into d0, then copies the memory at a1 to d1, then negates d1, then returns.
- `tiny_moveq_move_rts`: Small routine of 3 instructions that loads 2 into d0, then copies (a1) to d1, then returns.
- `frag_moveq_move_neg_rts_2`: Short code fragment that loads 7 into d0, then copies the memory at a1 to d1, then copies the memory at an offset from a1 to d2, then negates d1, then negates d2, then returns.
- `frag_moveq_move_neg_rts_3`: Short code fragment that loads 5 into d0, then copies the memory at an offset from a1 to d2, then copies the memory at a1 to d1, then negates d1, then returns.
- `frag_moveq_move_neg_rts_4`: Short code fragment that loads 1 into d0, then copies the memory at an offset from a1 to d2, then negates d2, then copies the memory at a1 to d1, then returns.
- `frag_moveq_move_rts`: Short code fragment that loads 3 into d0, then copies the memory at an offset from a1 to d2, then copies the memory at a1 to d1, then returns.
- `save_registers_and_branch`: Saves registers d0 and a0 through a2 on the stack, loads pointers from global offsets 418, 460, and 424 into a0, a1, and a2, sets d0 to 511, clears a word at offset 430 of the structure in a5, then branches forward into another routine.
- `toggle_parity_swap_buffers`: Toggles bit 0 of a word at offset 430 of the structure in a5, then copies 511 words between two source buffers (pointers at offsets 420 and 424) and a fixed area at offset 460, swapping which buffer is source and destination based on the new parity value.
- `blt_copy_display_planes`: Loops 200 times, each iteration setting up the Amiga blitter with specific control registers (BLTCON0=4042, BLTAMOD=65524, etc.) to copy four interleaved bitplane chunks of 112 pixels wide across a screen region, waiting for DMA readiness between transfers.
- `blit_display_planes_chip_ram`: After saving registers, checks two global flags and optionally calls two external routines, then configures the blitter for a four-iteration-by-three-row planar copy between chip-RAM source and destination addresses held in the game state.
- `frag_movem_movea_bsr_rts_2_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a5 to a0, then calls another routine, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a5 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `blit_single_column_blocks`: Configures the Amiga blitter with modulo 28 on the destination, mask 65535, control word 2544, and size 12806, then performs three blits from a0 to a1 offset by 28, advancing both pointers by 8960 each iteration and polling DMACONR bit 6 between blits.
- `advance_cell_frames_copy_blocks`: Iterates over a table of cells pointed to by a global pointer, decrementing each cell's countdown timer; when it reaches zero, the timer resets, the frame index advances (wrapping at a stored maximum), and an 8-word image block is copied from a frame table into four destination buffers spaced 8960 bytes apart in a nested loop over rows and columns.
- `loop_call_with_index_table`: Loads a byte from a table at absolute address 39966 indexed by d7, adds it to a base value in d0, and calls another routine; increments d1 each iteration and repeats for four passes controlled by d7.
- `sync_shadow_bytes_and_call`: Compares two pairs of bytes at offsets 1362/1363 and 1364/1365 in the global structure; when a source byte differs from its shadow, copies it into the shadow and calls a helper routine with a command value and the doubled-and-negated byte as arguments.
- `call_routine_sequence_five`: Calls a helper routine up to five times in sequence, selecting between two data pointers by swapping them when a mode byte at offset 1362 or 1364 matches specific values of 2, 1, negative 4, negative 2, or zero, each time passing a command word and a constant argument.
- `call_routine_five_times_2`: Reads a byte from the address pointed to by a0 into d2, adds it to a base value of 155 in d1, calls another routine, then increments d0 and repeats this sequence five times using dbra.
- `update_clamped_byte_value`: Checks that bytes at offsets 1351 and 1356 of the structure in a5 are zero and that the byte at offset 1339 is nonzero; if so, adds d0 to the byte at offset 1246, clamps the result to a maximum of 24, stores it back, and on underflow calls two subroutines through a pointer at offset 916 then another routine with coordinates from offsets 980 and 984.
- `sync_nine_bytes_tick_timers`: Copies nine bytes from a source area to a mirror area, calling the shared drawing routine three times for each byte that differs.
- `frag_movem_suba_moveq_bra`: Short code fragment that saves registers on the stack, then subtracts a6 from a6, then loads 1 into d3, then jumps to another point in the code.
- `frag_movem_moveq_move_bra`: Short code fragment that saves registers on the stack, then loads 0 into d3, then copies the memory at an offset from a5 to d7, then jumps to another point in the code.
- `render_number_as_digits_2`: Reads a large value from a global variable and repeatedly divides it by decreasing powers of ten starting at an address, extracting each decimal digit.
- `compute_offset_call_dispatch`: Subtracts 48 from a byte in d2 to form an index, checks d3 for value 1 to look up a replacement byte from a table at an absolute address, then multiplies the index by 48 and adds it to a base pointer loaded from offset 892 before calling one of two subroutines depending on whether the index was 10 or 11.
- `frag_movem_suba_bra_2`: Short code fragment that saves registers on the stack, then subtracts a2 from a2, then jumps to another point in the code.
- `compute_offset_call_twice`: Computes a byte offset from d0 and d1 by masking, shifting, and multiplying d1 by 40, then adds that offset to two base pointers stored at offsets 564 and 568 of the structure in a5.
- `frag_movem_moveq_bra_6`: Short code fragment that saves registers on the stack, then loads 1 into d5, then jumps to another point in the code.
- `draw_null_terminated_string`: Reads bytes from a buffer pointed to by a0 in a loop, calling the shared drawing routine for each byte that is not zero or carriage return.
- `fill_blitter_pointer_table`: Builds a table of blitter source and destination pointer pairs for a 12-by-12 grid, computing the source from a base address indexed by a byte lookup shifted left by 7, then calls another routine to execute the blit.
- `process_sprite_animation_state`: Clears eight entries at offset 3430, builds a twelve-by-twelve grid of blitter source pointers from tile data indexed by bytes shifted left seven, then iterates over sprite descriptors to look up animation frame tables and set state flags.
- `blit_chip_memory_blocks`: Configures the Amiga blitter for a simple block copy (no mask, first-to-last bit operation) and loops 168 times, copying four consecutive chip-memory blocks of 8960 bytes each per iteration.
- `frag_cmpi_beq_bra_2`: Short code fragment that compares the memory at an offset from a5 with 1, then branches if the last result was zero, then jumps to another point in the code.
- `program_blitter_copy_block`: Checks a game-state byte at offset 1234 and if not equal to 14, programs the Amiga blitter with full masks, destination modulo 36, control word 2544, then loops three times copying blocks of size 1026 from successive source pointers spaced 8960 bytes apart, waiting for each blit to finish.
- `conditionally_swap_and_copy_rows`: Loads two pointers from global variables at offsets 564 and 568, tests bit 0 of a flag at offset 434, swaps the two pointers if that bit is clear, then calls another routine to perform a blitter copy.
- `check_flag_call_copy_routines`: Tests a global word and returns immediately if zero; otherwise executes a trap instruction, checks a byte at offset 1346, loads two pointers from offsets 564 and 568 with an optional swap based on bit 0 of offset 434, calls another routine twice (the second time with adjusted pointers), then jumps through a function pointer in memory.
- `blit_copy_four_rows_pairs`: Programs the blitter with modulo 12, full masks, and control word 2544, then loops four times copying from a source pointer in a0 to a destination pointer in a1.
- `select_pointers_call_copy_routine`: Loads two pointers from global variables at offsets 564 and 568, tests bit 0 of a flag at offset 434, replaces both with alternate pointers from offsets 576 and 568 if the bit is set, then calls another routine to perform a blitter operation.
- `execute_double_calls`: Calls another routine twice and returns.
- `blit_clear_rows_with_stride`: Calls another routine, then programs the blitter with full masks, zero modulo, and control word 256.
- `frag_movem_adda_move_moveq_dbra_rts`: Short code fragment that saves registers on the stack, then adds 35360 to a1, then copies 2239 to d2, then loads 255 into d0, then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `frag_move_movea_bsr_rts`: Short code fragment that copies a0 to the stack, then copies the memory at an offset from a5 to a0, then calls another routine, then copies the memory at an offset from a5 to a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `blit_clear_fifty_five_rows_stride`: Adds 3282 to the pointer in a0, then programs the blitter with full masks, zero modulo, and control word 256.
- `compute_direction_code_from_deltas`: Reads two coordinate values from global variables at offsets 982 and 980, shifts each right by 4 bits, adds a third value from offset 972, then subtracts a fourth value from offset 1090 to form an x-delta.
- `check_directional_movement_collision`: Loops over four directional offsets, computing a map tile position from the entity's coordinates and calling two collision-check routines for each direction.
- `reset_state_and_copy_positions`: Sets a counter word to six, sets a state flag and a timer byte, then copies two saved position words into their working fields.
- `frag_move_clr_rts`: Short code fragment that copies 0 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies the memory at an offset from a5 to the memory at an offset from a5 (2 times in a row), then returns.
- `update_position_list_entries`: Chooses an index value from game-state fields at offsets 1242 and 1243, clears bit 0 of a flag at offset 1338, calls another routine with the index, optionally calls a second routine using a pointer from offset 604 scaled by 88, then either writes clamped coordinate pairs into a list at offset 1958 of a structure or copies two word-pairs from a lookup table into that same list.
- `update_blt_con0_register`: Reads a 16-bit value from offset 42 of the structure in a5, masks it with 65280 to get an upper word and shifts the lower nibble left by 8 bits to form a BLTCON0 control word, then writes the result to the BLTCON0 hardware register at chip memory offset 64.
- `frag_movem_bset_bsr_rts_2`: Short code fragment that saves registers on the stack, then sets bit 0 of the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then returns.
- `blit_block_column_via_blitter`: Computes a source address from game-state offsets, then uses the Amiga blitter to copy a column of blocks into chip memory across three iterations.
- `reset_blitter_modulo_registers`: Sets the blitter first and last word masks (BLTAFWM, BLTALWM) to all-ones and clears the four modulo registers (BLTAMOD through BLTDMOD) and BLTCON1 to zero by writing directly to the custom chip base address.
- `process_entity_state_dispatch`: Saves registers, sets a global flag byte at offset 1344 of the base structure in a5 to one and stores d0 at offset 1092, then indexes into a table at offset 6348 of a5 using d0 doubled to obtain an entity pointer from the entity array at offset 544.
- `update_entity_directional_state`: Reads a signed state byte at offset 14 of the entity structure in a0, decrements or increments it depending on sign, and handles wrap-around by loading a default value from a global table at offset 1336 of a5 or resetting to 241.
- `frag_bsr_jsr_tst_beq_clr_bra`: Short code fragment that calls another routine (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_subq_bpl_moveq_move_addq_jsr_bra`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then loads 4 into d2, then copies the memory at an offset from a5 to the memory at an offset from a0, then adds 5 to d0, then adds 8 to d1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_addi_bra`: Short code fragment that calls another routine, then adds 14 to d0, then jumps to another point in the code.
- `advance_timer_and_reload_counter`: Increments the word at offset 4 of d1 by 4, then loads a byte from a table indexed by d5 into a3 and stores it as a word at offset 8 of the entity in a0.
- `frag_moveq_subq_bra`: Short code fragment that loads 0 into d2, then subtracts 2 from d0, then jumps to another point in the code.
- `cycle_animation_frame_and_fetch_sprite`: Increments the byte at offset 14 of the entity in a0, masks it to a nibble with AND 15, and stores it back.
- `frag_addq_cmp_blt_moveq_bra`: Short code fragment that adds 8 to d1, then compares d2 with 94, then branches if the comparison was less, then loads 2 into d2, then jumps to another point in the code.
- `frag_moveq_jsr_bra`: Short code fragment that loads 6 into d2, then calls another routine, then jumps to another point in the code.
- `check_vertical_movement_bounds`: Checks if vertical coordinate d1 plus 2 exceeds a global limit at offset 984 of a5, adjusting direction d2 and position accordingly.
- `frag_sub_subi_move_add_cmp_blt_ble_move`: Short code fragment that subtracts d2 from d1, then subtracts 16 from d0, then copies d1 to the memory at an offset from a0, then adds the memory at an offset from a0 to d5, then compares d5 with 83, then branches if the comparison was less, then compares d5 with 85, then branches if the comparison was less or equal, then loads 83 into d5, then jumps to another point in the code.
- `frag_moveq_move_subi_bne_subq_bra`: Short code fragment that loads 85 into d5, then copies d5 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then loads 6 into d2, then subtracts 3 from d0, then jumps to another point in the code.
- `check_projectile_vertical_bounds`: Checks if a vertical coordinate plus two is within a global limit stored at offset 984, setting a direction flag accordingly.
- `frag_sub_addi_move_add_cmp_blt_ble_move`: Short code fragment that subtracts d2 from d1, then adds 16 to d0, then copies d1 to the memory at an offset from a0, then adds the memory at an offset from a0 to d5, then compares d5 with 86, then branches if the comparison was less, then compares d5 with 88, then branches if the comparison was less or equal, then loads 86 into d5, then jumps to another point in the code.
- `frag_moveq_move_subi_bne_addi_addq_jsr`: Short code fragment that loads 88 into d5, then copies d5 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then adds 14 to d0, then loads 2 into d2, then copies the memory at an offset from a5 to the memory at an offset from a0, then adds 5 to d1, then calls another routine, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 10 into d2, then jumps to another point in the code.
- `test_collision_flag_and_spawn_effect`: Tests bit 3 of the byte at offset 15 of the entity in a0; if set, clears the byte at offset 12.
- `frag_movea_adda_bra`: Short code fragment that copies a2 to a1, then adds 58 to a1, then jumps to another point in the code.
- `frag_cmpi_bne_subi_bra`: Short code fragment that compares the memory at an offset from a0 with 12, then branches if the last result was not zero, then subtracts 10 from d0, then jumps to another point in the code.
- `frag_addi_moveq_bsr_bra`: Short code fragment that adds 6 to d1, then loads 55 into d3, then calls another routine, then jumps to another point in the code.
- `frag_cmp_bgt_moveq_bra`: Short code fragment that compares d0 with the memory at an offset from a5, then branches if the comparison was greater, then loads 2 into d2, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 254 into d2, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `spawn_two_objects_with_offsets`: Checks that a word at offset 8 of the structure in a0 equals 59 and a byte at offset 11 equals 1, then adds 21 to d1, sets d2 to 4, advances d0 by 2, and calls a routine at 43914 twice (the second time with d0 advanced by an additional 26) before branching away.
- `frag_cmpi_bne_addi_moveq_jsr_bra`: Short code fragment that compares the memory at an offset from a0 with 63, then branches if the last result was not zero, then compares the memory at an offset from a0 with 1, then branches if the last result was not zero, then adds 20 to d1, then adds 15 to d0, then loads 5 into d2, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bra`: Short code fragment that compares the memory at an offset from a0 with 63, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_cmpi_beq_bra_3`: Short code fragment that compares the memory at an offset from a0 with 134, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_addq_moveq_jsr_dbra_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then adds 6 to d0, then adds 6 to d1, then loads 7 into d2, then calls another routine, then loops back while counting down d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 100 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bgt_move_moveq_jsr_clr_bra`: Short code fragment that compares the memory at an offset from a0 with 10, then branches if the comparison was greater, then copies 14 to the memory at an offset from a0, then loads 78 into d3, then calls another routine, then copies 100 to the memory at an offset from a0, then clears the memory at an offset from a0, then jumps to another point in the code.
- `advance_entity_animation_frame`: Increments an animation frame counter at offset 7 of the entity in a0, wrapping to zero when it reaches 64.
- `clear_input_flag_and_reset_joystick`: Clears bit 0 of the byte at offset 15 of the entity in a0.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.
- `frag_clr_movea_bra`: Short code fragment that clears the memory at an offset from a0, then copies a2 to a1, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_move_sub_cmp_bge_bra`: Short code fragment that copies the memory at an offset from a5 to d1, then copies the memory at an offset from a0 to d0, then subtracts d1 from d0, then compares d0 with the memory at a1 (advancing a1), then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_move_cmp_bge_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the comparison was greater or equal, then jumps to another point in the code.
- `decrement_entity_subcounter`: Reads the byte at offset 14 of the entity in a0 and branches if nonzero.
- `frag_move_clr_bra`: Short code fragment that copies the memory at a1 to the memory at an offset from a0, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_addq_bra`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a5, then copies the memory at an offset from a0 to d0, then adds 6 to d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.
- `frag_move_sub_cmp_ble_bra`: Short code fragment that copies the memory at an offset from a5 to d1, then copies the memory at an offset from a0 to d0, then subtracts d1 from d0, then compares d0 with the memory at a1 (advancing a1), then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_moveq_move_sub_cmp_bge_movea_adda`: Short code fragment that loads 0 into d2, then copies the memory at a1 (advancing a1) to d2, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a0 to d0, then subtracts d1 from d0, then compares d0 with the memory at a1 (advancing a1), then branches if the comparison was greater or equal, then copies a2 to a1, then adds d2 to a1, then jumps to another point in the code.
- `frag_moveq_move_sub_cmp_ble_movea_adda`: Short code fragment that loads 0 into d2, then copies the memory at a1 (advancing a1) to d2, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a0 to d0, then subtracts d1 from d0, then compares d0 with the memory at a1 (advancing a1), then branches if the comparison was less or equal, then copies a2 to a1, then adds d2 to a1, then jumps to another point in the code.
- `compare_entity_position_threshold`: Reads a word from (a1)+ into d2, subtracts a global word at offset 976 of the base structure in a5 from the word at offset 2 of the entity in a0, and compares the result against another word from (a1)+. If the comparison fails it branches away; otherwise it increments the word at offset 8 of the entity.
- `frag_addq_move_cmp_beq_suba_bra`: Short code fragment that adds 1 to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d2, then compares d2 with the memory at an offset from a0, then branches if the last result was zero, then subtracts 10 from a1, then jumps to another point in the code.
- `frag_move_cmp_ble_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d2, then copies the memory at an offset from a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_move_cmp_bgt_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d2, then copies the memory at an offset from a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the comparison was greater, then jumps to another point in the code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_moveq_bra_7`: Short code fragment that saves registers on the stack, then loads 30 into d2, then loads 49 into d4, then jumps to another point in the code.
- `frag_bsr_movem_moveq_lea_move_rts`: Short code fragment that calls another routine, then saves registers on the stack, then loads 0 into d3, then loads the address of the memory at an offset from a5 into a2, then copies the memory at an offset from a5 to d3, then copies 255 to an indexed entry from a2, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_bra_8`: Short code fragment that saves registers on the stack, then loads 0 into d2, then loads 29 into d4, then jumps to another point in the code.
- `frag_movem_moveq_bra_9`: Short code fragment that saves registers on the stack, then loads 50 into d2, then loads 59 into d4, then jumps to another point in the code.
- `allocate_next_free_entity_slot`: Scans up to 89 entity slots starting at index 60, using a word-index table at offset 6348 of the structure in a5 to locate each slot within the entity pool pointed to by offset 544, looking for the first slot whose byte at offset 15 has bit 0 clear.
- `clear_and_initialize_entity_slot`: First zeroes 2199 bytes starting from a pointer stored at offset 544 of the structure in a5.
- `call_routine_for_inactive_slots`: Walks 60 list slots at a 22-byte stride and, for each slot whose flag bit is clear, calls one unnamed routine.
- `call_routine_for_active_slots`: Walks 60 list slots at a 22-byte stride and, for each slot whose flag bit is set, calls one unnamed routine.
- `frag_movem_moveq_bsr_addq_cmp_bne_rts`: Short code fragment that saves registers on the stack, then loads 60 into d0, then calls another routine, then adds 1 to d0, then compares d0 with 89, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_bsr_addq_cmp_bne_rts_2`: Short code fragment that saves registers on the stack, then loads 89 into d0, then calls another routine, then adds 1 to d0, then compares d0 with 92, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `tick_slot_counter_and_flag`: Clears bit 0 of a byte at offset 15 in a structure pointed to via a lookup table, then if the slot index is below 30 and non-negative, doubles it to index a second table, decrements a counter byte, and when that counter reaches zero calls another routine if an adjacent flag is set.
- `spawn_entries_from_definition_table`: Reads a word from the input pointer; if bit 15 is clear, counts existing entries in a table at offset 1389 of the global structure, looks up a definition record by doubling the index into a table at address 36754, copies the entry count and type byte, then loops that many times reading coordinate pairs from the input stream, calling another routine for each, and storing the slot index into a per-entry array.
- `compute_direction_from_deltas`: Compares a target position in d0 and d1 against two global words at offsets 980 and 984, computing signed differences and using sign tests and range comparisons (greater than 6, less than -6) to select one of eight direction values (0 through 7) stored into d5 before returning.
- `frag_movem_move_movea_bsr_beq_exg_bclr`: Short code fragment that saves registers on the stack, then copies a2 to the stack, then copies a0 to a1, then calls another routine, then copies the top of the stack to d0, then branches if the last result was zero, then exchanges d0 and a2, then copies a4 to a1, then clears bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_movem_movea_lea_bset_bra_2`: Short code fragment that saves registers on the stack, then copies a0 to a1, then loads the address of a fixed memory address into a3, then copies a2 to a0, then sets bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_movem_movea_bsr_bset_bra_2`: Short code fragment that saves registers on the stack, then copies a0 to a1, then calls another routine, then copies a2 to a0, then sets bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `frag_movem_movea_lea_bclr_bra_2`: Short code fragment that saves registers on the stack, then copies a0 to a1, then loads the address of a fixed memory address into a3, then clears bit 0 of the memory at an offset from a5, then jumps to another point in the code.
- `queue_blt_copper_wait_list`: Computes source and destination addresses for a blit by extracting tile coordinates, masking them, looking up a chip-memory address from a table at offset 6548 in the global data area, then writes four copper wait-and-move blit command pairs into a command structure pointed to by a3, each pair advancing the source pointer by 9216 bytes and incrementing the line count.
- `register_blitter_memory_region`: Searches a table of thirty-two 32-byte entries starting at offset 3430 from a5 for a free or matching slot to store the address in a1, then programs the Amiga custom chip blitter registers (BLTAPTH, BLTBPTH, BLTDPTH, BLTCON0, BLTSIZE, and mode/modulus registers) to copy a region of memory identified by that slot index, waiting for DMA bit 6 in DMACONR to clear before each write pass.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_movem_move_bsr_ori_rts`: Short code fragment that saves registers on the stack, then copies a5 to a fixed memory address, then copies a fixed memory address to d7, then copies 16383 to a fixed memory address, then calls another routine, then merges 32768 into d7, then copies d7 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to the memory at an offset from a0, then copies 136 to the memory at an offset from a0, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then returns.
- `handle_disk_drive_interrupt`: Clears the floppy interrupt request bit via INTREQ, then reads CIAA_PRA at offset 3328 from a Kickstart base pointer; if neither bit 4 nor bit 3 is set it returns immediately.
- `issue_three_do_io_commands`: Saves all registers, retrieves an IO request structure from a global pointer, then calls exec.DoIO three times in sequence: first with command 9 and byte count 1, then with command 2 using the original d0 and d1 arguments as data fields, and finally with command 9 and byte count 0 to reset the request, before restoring registers and returning.
- `parse_ilbm_image_data`: Copies 20 bytes from a source buffer into a local area and checks for a four-character identifier, returning negative one if it does not match.
- `copy_bytes_between_buffers`: Copies a block of bytes from a source buffer (pointer at offset 8 plus an incrementing index at offset 20) to a destination buffer (pointer at offset 12) using a local counter, looping until the counter equals the length stored at offset 16, then returns that length.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_node_after_lookup`: Calls another routine whose result populates d1 and a0, then conditionally replaces a value with the longword at offset 12 of the structure in a0 if bit 7 of d1 is set, stores the result at offset 16 of that structure, and if bit 1 of the first byte is set and the byte at offset 21 is nonzero, decrements the first byte before control flow continues into adjacent data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_immediately_5`: Returns at once without touching any data.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_from_subroutine_2`: This routine is empty and performs no operations before returning.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_immediately_7`: This routine is empty and performs no operations before returning to its caller.
- `return_immediately_8`: This routine performs no operations and returns immediately to its caller.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_immediately_9`: This routine is empty and performs no operations before returning to the caller.
- `do_nothing_2`: the routine is empty and performs no operations before returning.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
