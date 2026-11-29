# Game 3298 (Cytron v1.02 0110): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03298). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4108400 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 63 of 63 named (0 author symbols), 63 of 63 described (36 by rule, 19 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 516 of 516 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 256 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 880 of 880 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 625698 |
| code | 2882 |
| data | 3378187 |
| padding | 1 |
| unused | 101632 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 166 | 13 |
| disk.2:bootblock | 1 | 10 | 1 |
| logged disk load from disk.1 | 1 | 21 | 2 |
| logged disk load from disk.3 | 1 | 0 | 0 |
| logged disk load from disk.1 | 1 | 76 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 567 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 39 | 21 |
| disk.1 bytes 0-256 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Cytron_v1.02_0110/Cytron_v1.02_0110_hdf/Cytron/disk.1: raw disk image (551936 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Cytron_v1.02_0110/Cytron_v1.02_0110_hdf/Cytron/disk.2: custom-format (non-DOS) disk, 1650 non-empty blocks: matched against track-loaded segments
- Cytron_v1.02_0110/Cytron_v1.02_0110_hdf/Cytron/disk.3: raw disk image (380928 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Cytron_v1.02_0110/Cytron_v1.02_0110.hdf: hard-disk image (AmigaDOS OFS, 4416 blocks): its filesystem parses and all 7 files in it are byte-identical to the extracted tree Cytron_v1.02_0110_hdf, which is recovered file by file; no block outside the filesystem holds data
- 3 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 360 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Cytron_v1.02_0110/Cytron_v1.02_0110_hdf/Cytron/disk.1: bytes 0-256 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate, 1 immediate+address
- Cytron_v1.02_0110/Cytron_v1.02_0110_hdf/Cytron/disk.1: 3 logged loads cover 240896 bytes of the image
- Cytron_v1.02_0110/Cytron_v1.02_0110_hdf/Cytron/disk.1: chunks 46-1079 (bytes 11776-276480) hold a RNC1: Rob Northen RNC1 Compressor stream (264704 -> 111804 bytes)
- Cytron_v1.02_0110/Cytron_v1.02_0110_hdf/Cytron/disk.2: blocks 22-1671 (bytes 11264-856064) hold a RNC1: Rob Northen RNC1 Compressor stream (844800 -> 113600 bytes)
- Cytron_v1.02_0110/Cytron_v1.02_0110_hdf/Cytron/disk.3: 1 logged loads cover 380928 bytes of the image
- 1 never-loaded region(s), 256 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_and_dispatch`: Initializes several memory locations with specific values, performs conditional checks on a register's value, and updates memory with addresses of various routines.
- `setup_jump_table`: Writes jump table entries to fixed memory addresses and then executes a function through an indirect jump, modifying several memory locations before returning.
- `frag_pea_move_jmp`: Short code fragment that pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then jumps to another point in the code.
- `initialize_hardware`: Initializes various hardware registers with specific values and sets up jump table entries for different routines, then jumps to a fixed address.
- `scale_coordinates`: Multiplies two 16-bit values by 512 and stores the results in registers, then calls a function through a pointer table and returns a zero value.
- `process_input_loop`: Checks if a condition is met, and if not, performs a multiplication operation on coordinates before calling a function.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `copy_byte_block`: Copies bytes from one memory location to another in a loop, using a counter and incrementing pointers, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `update_memory_values`: Updates specific memory locations with 16-bit values based on the input byte, handling four different cases for different memory offsets.
- `update_memory_values_2`: Updates specific memory locations based on the value in d1 register, with different actions for values 129, 130, 131 and 249.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.

### disk.2:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### logged disk load from disk.1

- `initialize_dma_channels`: Initializes DMA channels by setting specific registers in the custom hardware, enabling interrupts and DMA functionality.
- `frag_move_lea_movea_dbra_jmp`: Short code fragment that copies 9984 to the status register, then loads the address of a location in the code into a1, then copies an address to a2, then copies 3839 to d0, then copies the memory just below a1 (moving a1 down) to the memory just below a2 (moving a2 down), then loops back while counting down d0, then jumps to another point in the code.

### logged disk load from disk.1

- `decode_data_stream`: Processes a compressed data stream by reading bits and either copying literal bytes or performing back references with length and distance values, writing decoded bytes to a destination buffer.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `rotate_and_xor_data`: Performs bit rotation operations on data from a memory location, updating values through a loop that processes 16-bit words.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (clr.l) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_and_configure`: Loads a table pointer, performs a loop of up to 2 iterations calling another routine, then compares a value with a constant and sets a flag accordingly.
- `process_input_and_dma`: Clears several global variables, performs DMA setup operations, and handles conditional execution based on joystick input status before jumping to a fixed address.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a0, so the target is only known at run time.
- `clear_and_compare_memory`: Clears memory locations and performs comparisons between values, with conditional branches based on comparison results and a loop that processes four memory locations.
- `tiny_clr_moveq_rts`: Small routine of 3 instructions that clears (a2), then loads 1 into d1, then returns.
- `frag_tst_bne_move_bra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a0 to a fixed memory address (2 times in a row), then jumps to another point in the code, then tests a fixed memory address, then branches if the last result was not zero, then copies a0 to a fixed memory address (2 times in a row), then returns.
- `process_relocation_data`: Processes relocation information from a data stream, updating global variables with calculated offsets and performing conditional operations based on parsed values.
- `initialize_coprocessor`: Sets up coprocessor pointers and DMA control registers with specific values, then performs a loop of calling two other routines 49 times each.
- `setup_display_registers`: Initializes display-related hardware registers by clearing specific memory locations and setting up coprocessor pointers before returning.
- `frag_move_btst_bne_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 129 to a fixed memory address, then copies 55 to a fixed memory address, then copies 25 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `update_accumulated_values`: Processes 32 words from a global table by applying bitwise operations and subtraction, updating each word in place.
- `update_with_difference`: Processes 32 pairs of words from a global table and a memory location at a fixed address, calculating differences and applying bitwise operations to update values in the global table.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (bchg.b, ori.w, ori.w) and then falls through into the code that follows, with no return of its own.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `execute_subroutine_chain`: Checks a magic constant, then executes a sequence of subroutines with varying instruction counts.
- `parse_bit_table`: Scans a table of words for a matching condition, then calculates a bit mask based on byte values and register contents.
- `frag_and_sub_bge_bsr_lsr_rts`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `frag_moveq_lsl_move_dbra_rts`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `build_huffman_tree_nodes`: Iterates over a buffer to match bytes against a running value, writing masks, shifted values, and node properties into a destination array to build a tree structure.
- `generate_crc_table`: Performs a nested loop to calculate bitwise transformations using an XOR with a constant, stores the results in a table pointed to by a2, and then performs a second loop to calculate a value based on a byte from a1 and a table at a2, finally decrementing d0 and returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
