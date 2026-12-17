# Game 5869 (Elite v2.0 (1988)(Firebird)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05869). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 13 of 13 named (0 author symbols), 13 of 13 described (8 by rule, 5 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 110 of 110 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 253 of 253 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2822 |
| code | 890 |
| data | 614870 |
| padding | 938 |
| unused | 281600 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Elite v2.0 (1988)(Firebird)[cr].adf:Game | 3 | 235 | 12 |
| Elite v2.0 (1988)(Firebird)[cr].adf:bootblock | 1 | 18 | 1 |

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Elite v2.0 (1988)(Firebird)[cr].adf:Game

- `frag_bra_movem_jmp`: Short code fragment that jumps to another point in the code, then copies several registers to or from memory, then jumps to another point in the code.
- `load_system_and_allocate_buffers`: Finds the current task, reads four bytes from its Task structure into a global variable via a loop, then opens two libraries by name.
- `allocate_mem_and_show_requester`: Attempts to allocate 256KiB of chip-rapid memory with flags for public and clear, using the size from d0 as the requester tag; if allocation fails, it retries a single-byte allocation with the same tags.
- `dispatch_combined_color_value`: Stores the low word of d2 at offset 8744 from a6, then combines bytes from d0, d1, and d2 into d7 by shifting left 8 bits between each byte.
- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_movem_movea_tst_beq_adda_bra`: Short code fragment that saves registers on the stack, then copies a location in the code to a1, then tests d0, then branches if the last result was zero, then adds an address to a1, then jumps to another point in the code.
- `frag_subi_mulu_adda_move_subq_bne_clr_m`: Short code fragment that subtracts 19 from d1, then multiplies d1 by 5632 (unsigned), then multiplies d2 by 5632 (unsigned), then adds d1 to a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then subtracts 1 from d2, then branches if the last result was not zero, then clears the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_moveq_movea_bra`: Short code fragment that loads 1 into d0, then loads 11 into d1, then loads 1 into d2, then copies the memory at an offset from a6 to a0, then jumps to another point in the code.
- `frag_moveq_add_movea_bsr_jmp`: Short code fragment that loads 1 into d0, then loads 12 into d1, then loads 1 into d2, then adds the memory at an offset from a6 to d1, then copies the memory at an offset from a6 to a0, then calls another routine, then jumps to another point in the code.
- `copy_block_and_jump_to_chip`: Reads a count from a pointer at offset 16 of a5 and copies that many bytes from the source to chip RAM at address 1024 in a loop.
- `initialize_display_and_open_library`: Waits for a specific vertical blank position by polling VHPOSR in a loop up to 10 times.
- `frag_moveq_move_beq_rte`: Short code fragment that loads 1 into d0, then copies a location in the code to d0, then branches if the last result was zero, then loads 0 into d0, then returns from the exception.

### Elite v2.0 (1988)(Firebird)[cr].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
