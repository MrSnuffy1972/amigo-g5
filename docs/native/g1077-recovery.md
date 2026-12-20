# Game 1077 (ruff 'n' tumble (1994)(renegade)(disk 1 of 2)[cr psg][o]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01077). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1813584 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 43 of 43 named (0 author symbols), 43 of 43 described (18 by rule, 21 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2 of 2 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 703 of 703 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5879 |
| code | 2262 |
| data | 1801859 |
| unused | 3584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf:bootblock | 1 | 32 | 1 |
| logged disk load from Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load | 1 | 124 | 2 |
| logged disk load from Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load | 1 | 543 | 39 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |

## Cases handled

- ruff 'n' tumble (1994)(renegade)(disk 1 of 2)[cr psg][o]/Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf: custom-format (non-DOS) disk, 1773 non-empty blocks: matched against track-loaded segments
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 2 of 2)/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- ruff 'n' tumble (1994)(renegade)(disk 1 of 2)[cr psg][o]/Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf: the boot block reads 2560 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- ruff 'n' tumble (1994)(renegade)(disk 1 of 2)[cr psg][o]/Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf: the boot block reads 5632 bytes from disk offset 12288 to an address (found statically); recovered as a unit
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- ruff 'n' tumble (1994)(renegade)(disk 1 of 2)[cr psg][o]/Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf: 2 logged loads cover 8192 bytes of the image
- ruff 'n' tumble (1994)(renegade)(disk 1 of 2)[cr psg][o]/Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf: blocks 22-23 (bytes 11264-12288) outside the filesystem hold data, not code (opcode density 0.039, entropy 5.91)
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 2 of 2)/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.007, entropy 7.19)
- 3 packed track region(s), 898560 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `setup_dma_registers` (Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load +an address to an address (5632 bytes)): Initializes several hardware registers related to DMA and disk operations with specific values, including enabling DMA channels and setting up disk transfer parameters. Kind: disk hardware check. Pass path: branch taken when bne.b an address is not taken (i.e., when the result of bsr.w an address is zero).
- `check_disk_status` (Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load +an address to an address (5632 bytes)): Tests a specific bit in a hardware register and performs conditional operations based on the result, updating status flags and returning different values accordingly. Kind: disk hardware check. Pass path: branch taken at an address (after bne.b).
- `frag_move_tst_bpl_moveq` (Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load +an address to an address (5632 bytes)): Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1. Kind: disk hardware check. Pass path: beq.b an address (branch taken when check passes).
- `frag_move_addq_bclr_bset_rts` (Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load +an address to an address (5632 bytes)): Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: The routine checks CIAB_PRB (disk hardware register) to verify specific hardware conditions, likely a manual/code-wheel or colour-card lookup check. When the check passes, execution continues normally through the bra.w an address instruction whic.
- `frag_moveq_move_bclr_bsr_bra` (Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load +an address to an address (5632 bytes)): Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code. Kind: disk hardware check. Pass path: branch taken when CIAB_PRB reading confirms expected disk hardware signature.
- `clear_input_bits` (Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load +an address to an address (5632 bytes)): Clears specific bits in a memory location through a series of bit clearing operations, then sets certain bits before storing the final value back to memory. Kind: disk hardware check. Pass path: branch taken when CIAB_PRB reading confirms valid disk hardware.
- `frag_bsr_move_rts` (Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load +an address to an address (5632 bytes)): Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns. Kind: disk hardware check. Pass path: The routine checks CIAB_PRB (disk hardware register) to verify proper disk drive operation or hardware state. When the check passes, execution continues normally through the 'lea.l an address(pc), a0' instruction in the first call site, indicatin.
- `update_input_flags` (Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load +an address to an address (5632 bytes)): Modifies bits in a memory location based on calculated offsets and conditions, then performs additional bit testing and clearing operations before returning. Kind: disk hardware check. Pass path: tst.b d1; bmi.b an address; bclr.b #an address, d0 (branch taken when check passes).

## Functions


### Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf:bootblock

- `allocate_and_execute_boot_code`: Performs an I/O operation using a provided structure, allocates a memory block of 5888 bytes, and enters a loop that performs further I/O operations until a specific byte in the allocated memory is not zero, finally jumping to an address stored in the allocated block.

### logged disk load from Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load

- `select_half_or_input_word`: Returns half of a word from a register if a flag in d7 is one, otherwise it returns the input word in d0 unchanged.
- `apply_bitmask_to_word`: Calculates an index based on d1, fetches a word from a table at an offset determined by that index, and returns the bitwise AND of that word with the value in d6.

### logged disk load from Ruff 'N' Tumble (1994)(Renegade)(Disk 1 of 2)[cr PSG][o].adf boot-block load

- `initialize_hardware_and_copy_data`: Sets specific values in hardware registers for color and DMA, then copies a block of data from one memory location to another using a loop.
- `calculate_position_offset`: Processes input parameters to compute position offsets and coordinate adjustments, performs division and comparison operations, updates memory locations with calculated values, and calls another routine to handle collision detection based on the computed results.
- `concatenate_d0_and_a6_word`: Calls another routine, then returns a 64-bit value whose upper long word is d0 and whose lower long word is the long word read from the address 4 bytes past a6.
- `initialize_dma_buffer`: Sets up a DMA buffer area by clearing multiple word-sized memory locations, loading specific values into the buffer, and performing several arithmetic operations on coordinates before calling other routines to process game state.
- `process_game_loop`: Executes a loop that calls several other routines, performs comparisons between values, and updates counters in memory locations based on conditional branches.
- `validate_and_update_word_pair`: Calls unpack_word_bytes and checks that it succeeded, that d1 matches the 16-bit value at offset -18 from a6, that d2 is less than 11, and that d3 is at most 11; if any check fails it branches to another routine.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `handle_collision_detection`: Performs collision detection calculations using multiple memory locations and registers, with conditional branches based on comparison results and bit testing operations.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `unpack_word_bytes`: Extracts two bytes from a word value and stores them in separate registers, with the high byte shifted right by 8 bits and the low byte masked to 8 bits.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `merge_bit_pairs`: Processes pairs of 32-bit values from two memory locations, combines them using bitwise operations, and stores the result in a third location.
- `setup_dma_registers`: Initializes several hardware registers related to DMA and disk operations with specific values, including enabling DMA channels and setting up disk transfer parameters.
- `check_disk_status`: Tests a specific bit in a hardware register and performs conditional operations based on the result, updating status flags and returning different values accordingly.
- `frag_moveq_move_tst_rts`: Short code fragment that loads 0 into d0, then copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_bra`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code.
- `update_position_and_direction`: Calculates position changes based on input values, performs bit operations to determine direction, and updates memory locations with calculated results before returning.
- `initialize_joystick_input`: Tests a specific bit in a hardware register and performs conditional operations including calling another routine, with a loop that decrements a counter until zero.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `clear_input_bits`: Clears specific bits in a memory location through a series of bit clearing operations, then sets certain bits before storing the final value back to memory.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `update_input_flags`: Modifies bits in a memory location based on calculated offsets and conditions, then performs additional bit testing and clearing operations before returning.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts_bra`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns, then copies 3855 to a fixed memory address, then jumps to another point in the code.
- `setup_tables_and_copy_data`: Populates a table with memory addresses using a loop, calls another routine, and then performs a second loop to copy fifteen words from a source to a destination before writing three values to a structure in a6.
- `copy_signed_bytes_loop`: Contains a loop that reads a byte, extends it to a word, and if the value is not negative, copies bytes from a source to a destination until a counter reaches zero.
- `copy_bytes_with_decrement`: Contains a loop that reads a byte from a source, decrements it, and copies bytes from a second source to a destination until the byte reaches zero.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `add_byte_with_carry`: Adds a byte from d0 to d2 with carry and then returns.
