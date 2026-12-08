# Game 6006 (One Step Beyond (1993)(Ocean)[h ATX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06006). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903920 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 16 of 16 named (0 author symbols), 16 of 16 described (3 by rule, 6 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 34 of 34 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 695 of 695 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 70235 |
| code | 2180 |
| data | 830615 |
| padding | 890 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| One Step Beyond (1993)(Ocean)[h ATX].adf:bootblock | 1 | 22 | 2 |
| logged disk load from One Step Beyond (1993)(Ocean)[h ATX].adf boot-block load | 1 | 217 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 31 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 425 | 7 |

## Cases handled

- One Step Beyond (1993)(Ocean)[h ATX]/One Step Beyond (1993)(Ocean)[h ATX].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- One Step Beyond (1993)(Ocean)[h ATX]/One Step Beyond (1993)(Ocean)[h ATX].adf: the boot block reads 71680 bytes from disk offset 799232 to an address (found statically); recovered as a unit
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 29 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- One Step Beyond (1993)(Ocean)[h ATX]/One Step Beyond (1993)(Ocean)[h ATX].adf: 1 logged loads cover 71680 bytes of the image
- One Step Beyond (1993)(Ocean)[h ATX]/One Step Beyond (1993)(Ocean)[h ATX].adf: blocks 2-1560 (bytes 1024-799232) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.96)
- One Step Beyond (1993)(Ocean)[h ATX]/One Step Beyond (1993)(Ocean)[h ATX].adf: blocks 1701-1759 (bytes 870912-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.45)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### One Step Beyond (1993)(Ocean)[h ATX].adf:bootblock

- `initialize_dma_channels`: Sets up DMA channel configuration by writing specific values to hardware registers, performs I/O operations through the exec library, and manages a counter in a global variable before executing a trap instruction.
- `frag_move_clr_lea_jmp`: Short code fragment that copies 9984 to the status register, then copies 32767 to a fixed memory address (2 times in a row), then clears a fixed memory address, then loads the address of a fixed memory address into a7, then jumps to another point in the code.

### logged disk load from One Step Beyond (1993)(Ocean)[h ATX].adf boot-block load

- `reconstruct_and_copy_buffer`: This routine reconstructs a sequence of 16-bit or 32-bit values from a source memory range and copies or copies-back a block of data to a stack-allocated buffer.
- `extract_flag_bit_from_table`: Scans a table of word pairs until a condition on a global mask is met, then reads a byte from a table entry and uses it as an index into a global mask to extract a bit, calling another routine if a borrow condition is detected.
- `frag_and_sub_bge_bsr_lsr_rts`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `frag_moveq_lsl_move_dbra_rts`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `decode_and_fill_table`: The routine reads a count, fills a buffer from another routine, then iterates over a stack buffer and a table, writing bit masks and derived values into table entries based on matching bytes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_output_pins`: Checks conditions based on global variables and decrements a counter, then sequentially writes specific byte values to a hardware port register in a predetermined sequence.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_game_state`: Manages game state transitions by checking flags, updating counters, performing arithmetic operations on data pointers, and executing conditional branches that may call other processing routines based on input values.
- `save_registers_to_memory`: Sets a global byte to 255 and saves registers d0 through d4 and a0 into a block of memory starting at a specific address.
- `initialize_dma_and_audio`: Initializes DMA and audio hardware by clearing memory blocks, setting up structure fields, configuring hardware registers including AUD0LCH and DMACON, and calling other routines to complete the setup process.
- `clear_structure_fields`: Evaluates multiple conditional flags and byte values, clears specific fields in a data structure when conditions are met, updates a 16-bit word field, and returns an incremented value from a register.
- `process_graphics_data`: Processes graphical information by loading data from memory tables, calculating offsets, updating structure fields with computed values, and conditionally executing indirect function calls based on register contents.
- `frag_movem_moveq_move_cmp_beq_dbra_rts`: Short code fragment that saves registers on the stack, then loads 1 into d1, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `frag_movea_lsr_bcc_move_beq_cmp_bne`: Short code fragment that copies the memory at a1 (advancing a1) to a5, then shifts d0 right by 1, then branches if the carry flag is clear, then copies the memory at an offset from a5 to d1, then branches if the last result was zero, then copies the memory at an offset from a5 to a0, then copies d1 to the memory at a0, then compares d1 with a fixed memory address, then branches if the last result was not zero.
