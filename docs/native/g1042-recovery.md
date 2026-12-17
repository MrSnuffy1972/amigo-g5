# Game 1042 (universe (1994)(core design)(m4)[cr psg](disk 1 of 6)[a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01042). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (5411568 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 44 of 44 named (0 author symbols), 44 of 44 described (13 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 32 of 32 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 688 of 688 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 30497 |
| code | 2264 |
| data | 4915332 |
| padding | 627 |
| unused | 462848 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf:bootblock | 1 | 65 | 2 |
| Universe (1994)(Core Design)(M4)[cr PSG](Disk 2 of 6)[a].adf:bootblock | 1 | 18 | 1 |
| Universe (1994)(Core Design)(M4)[cr PSG](Disk 3 of 6)[a].adf:bootblock | 1 | 18 | 1 |
| Universe (1994)(Core Design)(M4)[cr PSG](Disk 4 of 6)[a].adf:bootblock | 1 | 18 | 1 |
| Universe (1994)(Core Design)(M4)[cr PSG](Disk 5 of 6).adf:bootblock | 1 | 18 | 1 |
| Universe (1994)(Core Design)(M4)[cr PSG](Disk 6 of 6).adf:bootblock | 1 | 18 | 1 |
| logged disk load from Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf boot-block load | 1 | 116 | 2 |
| logged disk load from Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf boot-block load | 1 | 23 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 114 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 280 | 18 |

## Cases handled

- universe (1994)(core design)(m4)[cr psg](disk 1 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf: custom-format (non-DOS) disk, 1686 non-empty blocks: matched against track-loaded segments
- universe (1994)(core design)(m4)[cr psg](disk 2 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 2 of 6)[a].adf: custom-format (non-DOS) disk, 1468 non-empty blocks: matched against track-loaded segments
- universe (1994)(core design)(m4)[cr psg](disk 3 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 3 of 6)[a].adf: custom-format (non-DOS) disk, 1577 non-empty blocks: matched against track-loaded segments
- universe (1994)(core design)(m4)[cr psg](disk 4 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 4 of 6)[a].adf: custom-format (non-DOS) disk, 1737 non-empty blocks: matched against track-loaded segments
- universe (1994)(core design)(m4)[cr psg](disk 5 of 6)/Universe (1994)(Core Design)(M4)[cr PSG](Disk 5 of 6).adf: custom-format (non-DOS) disk, 1575 non-empty blocks: matched against track-loaded segments
- universe (1994)(core design)(m4)[cr psg](disk 6 of 6)/Universe (1994)(Core Design)(M4)[cr PSG](Disk 6 of 6).adf: custom-format (non-DOS) disk, 1601 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run play-rs-m1500 slid through memory (an address: 2 64 KB pages each with >= 29491 distinct PCs executed, 29687 of its 29687 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-m3000 slid through memory (an address: 2 64 KB pages each with >= 29491 distinct PCs executed, 29687 of its 29687 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-menu slid through memory (an address: 2 64 KB pages each with >= 29491 distinct PCs executed, 29687 of its 29687 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-mixed slid through memory (an address: 2 64 KB pages each with >= 29491 distinct PCs executed, 29687 of its 29687 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- universe (1994)(core design)(m4)[cr psg](disk 1 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf: the boot block reads 4096 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- universe (1994)(core design)(m4)[cr psg](disk 1 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf: the boot block reads 26112 bytes from disk offset 843264 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 26 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- universe (1994)(core design)(m4)[cr psg](disk 1 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf: 2 logged loads cover 30208 bytes of the image
- universe (1994)(core design)(m4)[cr psg](disk 1 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf: blocks 11-12 (bytes 5632-6656) outside the filesystem hold data, not code (opcode density 0.031, entropy 2.96)
- universe (1994)(core design)(m4)[cr psg](disk 1 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf: blocks 22-1646 (bytes 11264-843264) hold a RNC1: Rob Northen RNC1 Compressor stream (832000 -> 40064 bytes)
- universe (1994)(core design)(m4)[cr psg](disk 2 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 2 of 6)[a].adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.25)
- universe (1994)(core design)(m4)[cr psg](disk 2 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 2 of 6)[a].adf: blocks 22-1488 (bytes 11264-762368) hold a RNC1: Rob Northen RNC1 Compressor stream (751104 -> 57800 bytes)
- universe (1994)(core design)(m4)[cr psg](disk 3 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 3 of 6)[a].adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.66)
- universe (1994)(core design)(m4)[cr psg](disk 3 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 3 of 6)[a].adf: blocks 22-1597 (bytes 11264-818176) hold a RNC1: Rob Northen RNC1 Compressor stream (806912 -> 64336 bytes)
- universe (1994)(core design)(m4)[cr psg](disk 4 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 4 of 6)[a].adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.016, entropy 2.42)
- universe (1994)(core design)(m4)[cr psg](disk 4 of 6)[a]/Universe (1994)(Core Design)(M4)[cr PSG](Disk 4 of 6)[a].adf: blocks 22-1757 (bytes 11264-900096) hold a RNC1: Rob Northen RNC1 Compressor stream (888832 -> 72520 bytes)
- universe (1994)(core design)(m4)[cr psg](disk 5 of 6)/Universe (1994)(Core Design)(M4)[cr PSG](Disk 5 of 6).adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.012, entropy 2.48)
- universe (1994)(core design)(m4)[cr psg](disk 5 of 6)/Universe (1994)(Core Design)(M4)[cr PSG](Disk 5 of 6).adf: blocks 22-1595 (bytes 11264-817152) hold a RNC1: Rob Northen RNC1 Compressor stream (805888 -> 59998 bytes)
- universe (1994)(core design)(m4)[cr psg](disk 6 of 6)/Universe (1994)(Core Design)(M4)[cr PSG](Disk 6 of 6).adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.016, entropy 2.11)
- universe (1994)(core design)(m4)[cr psg](disk 6 of 6)/Universe (1994)(Core Design)(M4)[cr PSG](Disk 6 of 6).adf: blocks 22-1621 (bytes 11264-830464) hold a RNC1: Rob Northen RNC1 Compressor stream (819200 -> 200796 bytes)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf:bootblock

- `setup_and_jump_to_entry`: Sets up the environment by calling a routine at offset -456, opening the trackdisk device, initializing a structure at offset 28 with a long at offsets 36, 40 and 44, and performing various library calls.
- `init_struct_and_call_lib`: Initializes a structure pointed to by a1 by storing a word at offset 28 and a long at offsets 36, 40 and 44, then jumps to a routine at offset -456 of the exec library in a6.

### Universe (1994)(Core Design)(M4)[cr PSG](Disk 2 of 6)[a].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Universe (1994)(Core Design)(M4)[cr PSG](Disk 3 of 6)[a].adf:bootblock

- `boot_entry_2`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Universe (1994)(Core Design)(M4)[cr PSG](Disk 4 of 6)[a].adf:bootblock

- `boot_entry_3`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Universe (1994)(Core Design)(M4)[cr PSG](Disk 5 of 6).adf:bootblock

- `boot_entry_4`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### Universe (1994)(Core Design)(M4)[cr PSG](Disk 6 of 6).adf:bootblock

- `boot_entry_5`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### logged disk load from Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf boot-block load

- `select_half_or_input_word`: Returns half of a word in d6 when the flag in d7 equals one, otherwise it returns the input word in d0 unchanged.
- `masked_table_lookup`: Loads a word from a table indexed by d1 at offset a fixed address, masks it against the value in d6, and returns the result.

### logged disk load from Universe (1994)(Core Design)(M4)[cr PSG](Disk 1 of 6)[a].adf boot-block load

- `frag_subq_bne_moveq_move_lsr_swap_rts`: Short code fragment that subtracts 1 from d7, then branches if the last result was not zero, then loads 16 into d7, then copies d6 to d0, then shifts d6 right by 1, then swaps the halves of d6, then copies the memory just below a2 (moving a2 down) to d6, then swaps the halves of d6, then shifts d0 right by 1, then returns.
- `tiny_lsr_rts`: Small routine of 2 instructions that shifts d6 right by 1, then returns.
- `lookup_table_masked_value`: The routine reads a 16-bit value from a table using an index derived from the input word, and returns that value masked with an input mask.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `manage_keyboard_interrupts`: A 20-instruction routine that accesses CIAA_CRA, CIAA_ICR, CIAA_SDR, INTREQ, INTREQR, and custom+0.
- `loop_until_flag_clears`: Repeatedly compares two 16-bit values stored at offsets 8 and 8 from a pointer in register A5 until they differ, then clears a byte at offset 4 and invokes another routine, looping until that byte becomes zero.
- `clear_word_block`: It clears a run of 1500 words by repeatedly storing zero through an incrementing pointer.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 79 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `wait_flag_and_reset`: It repeatedly waits until a flag byte becomes zero, then stores a fixed 24-bit constant into a global variable and clears it.
- `copy_word_array`: It copies 18000 words from a source pointer into a fixed destination buffer.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero, then tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `loop_and_zero_short`: Loops until a stored short differs from itself, then writes zero to that short and returns the input value.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 31 into d7, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 11999 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `copy_longwords_dual`: Copies a fixed number of longs from a source pointer to two destination pointers simultaneously, advancing all three, then returns.
- `frag_movem_lea_addq_bsr_move_rte`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a5, then adds 1 to the memory at an offset from a5, then calls another routine, then copies 16 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `increment_global_variable`: Repeatedly nudges a global variable toward a target by adding or subtracting two from it until the value reaches at least 64, then writes the value four to the variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_entity_data_and_update_audio`: Iterates through a sequence of data bytes to update a structure's properties, including an audio-related field at offset 150 of the hardware registers, and performs indirect calls to a table based on processed values.
- `load_audio_parameters`: If a byte at a specific address is non-zero, it writes a value to offset 150 of the structure in a5 and then copies several 32-bit and 16-bit values from a table into the structure in a5.
- `frag_cmp_ble_move_bra`: Short code fragment that compares d4 with a fixed memory address, then branches if the comparison was less or equal, then copies a fixed memory address to d4, then copies d4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_st_bra`: Short code fragment that sets the memory at an offset from a6 to all ones, then jumps to another point in the code.
- `frag_st_move_lea_movea_bra`: Short code fragment that sets the memory at an offset from a6 to all ones, then copies 0 to d4, then copies a fixed memory address to d4, then copies a0 to the stack, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d4, then copies the top of the stack to a0, then copies d4 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies d4 to the memory at an offset from a6, then jumps to another point in the code.
- `update_entity_state_and_dispatch`: Updates a structure's status and bounds based on a comparison, then enters a loop that processes a sequence of data bytes to perform indirect jumps via a jump table and updates various fields in a structure using values from a table.
- `clamp_structure_value`: Reads a byte from a structure, subtracts it from a 16-bit value in that structure, and if the result is less than a certain constant, clamps the value to that constant and branches.
- `frag_moveq_move_add_cmpi_bmi_bra`: Short code fragment that loads 0 into d2, then copies the memory at an offset from a0 to d2, then adds d2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 856, then branches if the last result was negative, then copies 856 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `calculate_table_index_and_branch`: Calculates an index using a byte from a structure, loads a value from a table, and branches to another routine or tail branches to another routine.
- `load_table_value_3`: Reads a byte from offset 3 of the structure in a0 into d2, masks d2 with 15, adds d2 to itself, adds a byte from a0 to d2, and if d2 is not less than or equal to 72, sets d2 to 72, then loads a word from a table into offset 6 of the structure in a4 before tail branching to another routine.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `update_attribute_and_state`: Updates a byte in a structure, calculates a value using a table lookup and multiplication, and updates a structure member or tail branches to another routine.
- `update_state_and_dispatch`: Updates a 16-bit value at offset 6 of a structure, modifies a byte at offset 49 of a structure based on a bit-shifted value at offset 48, and performs conditional updates to offsets 4 and 8 of the structure before calling another routine via a table.
- `frag_clr_move_bra`: Short code fragment that clears the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `process_accumulator_and_dispatch`: Updates a 16-bit value at offset 24 of a structure by adding or subtracting a value from offset 28, then performs conditional updates to offsets 4, 5, and 8 of a structure before calling another routine via a table.
- `limit_and_assign_value`: Subtracts a 16-bit value from offset 24 of a structure, compares it to a value in d2, and if the result is greater, stores the value from d2 into offset 24 and clears offset 26 of the structure.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
