# Game 6284 (jet set willy ii (1991)(software projects)[cr nemesis]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06284). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902896 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 14 of 14 named (0 author symbols), 14 of 14 described (3 by rule, 10 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 94 of 94 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1024 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 292 of 292 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1742 |
| code | 958 |
| data | 896612 |
| unused | 3584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf:bootblock | 1 | 21 | 3 |
| logged disk load from Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf boot-block load | 1 | 108 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 163 | 9 |
| Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- jet set willy ii (1991)(software projects)[cr nemesis]/Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf: custom-format (non-DOS) disk, 1751 non-empty blocks: matched against track-loaded segments
- jet set willy ii (1991)(software projects)[cr nemesis]/Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf: the boot block reads 2048 bytes from disk offset 895488 to an address (found statically); recovered as a unit
- runtime segment an address: 78 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- jet set willy ii (1991)(software projects)[cr nemesis]/Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- jet set willy ii (1991)(software projects)[cr nemesis]/Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf: 2 logged loads cover 3072 bytes of the image
- jet set willy ii (1991)(software projects)[cr nemesis]/Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf: blocks 1753-1759 (bytes 897536-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.70)
- 1 never-loaded region(s), 1024 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 889856 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf:bootblock

- `frag_move_jsr_jmp`: Short code fragment that copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 2048 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `setup_and_trap`: Loads a program counter relative address into a0, stores it at offset 128 of the structure in a5, and executes a trap instruction.
- `initialize_hardware`: Sets interrupt enable, interrupt request, and DMA control registers to maximum values, then copies data from a source table to a destination buffer using a loop that processes 481 longwords.

### logged disk load from Jet Set Willy II (1991)(Software Projects)[cr Nemesis].adf boot-block load

- `extract_and_shift_bits`: Extracts the lowest byte from a longword at the top of the stack, stores it in a memory location, sets the carry flag, and shifts the original value right by one bit.
- `bit_shift_and_call_loop`: Shifts a value right by one bit and calls another routine if the result is zero, otherwise continues shifting until a counter reaches zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_and_interrupts`: Initializes display registers including bitplane modulos, screen dimensions, and DMA control, sets interrupt enable and DMA enable bits, and copies data from a source to a destination buffer using a loop.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `copy_data_and_jump`: Calls another routine through an indirect pointer, copies 208 bytes from a fixed location to a memory area at offset 90758, then jumps to an unpredictable address.
- `check_and_branch`: Saves registers to the stack, loads two addresses into a0 and a3, initializes a counter to 11, compares words at a0 with the value 17545, and branches based on the comparison results.
- `process_and_compare_data`: Calls another routine twice, performs bitwise operations on longwords from two memory areas, stores results in a third area, and continues processing until all 128 iterations are complete or a comparison fails.
- `frag_move_and_lsl_or_rts_movem`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `process_data_loop`: Decrements a counter at offset 606 of the structure in a6 and returns if not zero, otherwise reads words from a buffer, processes them with bitwise operations, and writes results to a memory area.
- `toggle_keyboard_clock_line`: Tests bit 3 of a word at offset 30 of the structure in a5 and returns if clear, otherwise reads keyboard serial data, sets bit 6 of CIAA control register A to start a clock pulse, runs a delay loop counting down from 1536, then clears bit 6 of the control register.
- `frag_lea_move_swap_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies a0 to d0, then copies d0 to the memory at an offset from a6, then swaps the halves of d0, then copies d0 to the memory at an offset from a6, then returns.
