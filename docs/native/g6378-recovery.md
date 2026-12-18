# Game 6378 (paperboy 2 (1992)(mindscape)[cr nemesis]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06378). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902944 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 23 of 23 named (0 author symbols), 23 of 23 described (8 by rule, 9 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 11 of 11 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 62464 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 351 of 351 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5991 |
| code | 1958 |
| data | 888479 |
| padding | 372 |
| unused | 6144 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf:bootblock | 1 | 26 | 1 |
| logged disk load from Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf boot-block load | 1 | 99 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 226 | 20 |
| Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf bytes 11264-12800 (code never loaded by a reference run) | 1 | 0 | 0 |
| Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf bytes 14336-75264 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- paperboy 2 (1992)(mindscape)[cr nemesis]/Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf: custom-format (non-DOS) disk, 1744 non-empty blocks: matched against track-loaded segments
- paperboy 2 (1992)(mindscape)[cr nemesis]/Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- paperboy 2 (1992)(mindscape)[cr nemesis]/Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf: bytes 11264-12800 look like code no run loaded: recovered position-independently (load address unknown)
- paperboy 2 (1992)(mindscape)[cr nemesis]/Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf: bytes 14336-75264 look like code no run loaded: recovered position-independently (load address unknown)
- paperboy 2 (1992)(mindscape)[cr nemesis]/Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf: 3 logged loads cover 68096 bytes of the image
- paperboy 2 (1992)(mindscape)[cr nemesis]/Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- paperboy 2 (1992)(mindscape)[cr nemesis]/Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf: blocks 159-1759 (bytes 81408-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.77)
- 2 never-loaded region(s), 62464 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 4608 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf:bootblock

- `initialize_io_request`: Sets up an I/O request structure with command code 2 and specific memory values, then executes the I/O operation using a library function.

### logged disk load from Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf boot-block load

- `load_and_rotate`: Loads a long word from memory, extracts its byte components, stores one component to a location, and performs a right rotate operation on the loaded value before returning it.
- `bit_shift_and_loop`: Performs bit shifting operations on a value while decrementing a counter, calling another routine when certain conditions are met.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compare_and_advance`: Compares a value from a pointer with a stored value and advances the pointer when they don't match.
- `initialize_linked_list_node`: Calls a library function at offset -204, then splices a new node into a doubly-linked list by swapping pointers between the node and its predecessor.
- `update_animation_state_flags`: Checks a global flag byte at offset 12532; if non-zero it calls another routine, then stores a word parameter into a global variable at offset 12570 and a byte into offset 12573.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `setup_and_execute`: Configures memory locations based on input parameters and executes a library function depending on a comparison result.
- `frag_movea_jsr_move_adda_rts`: Short code fragment that copies the memory at an offset from a4 to a6, then calls another routine, then copies the memory at an offset from a7 to d0, then adds 8 to a7, then returns.
- `frag_cmpi_beq_clr_move_movea_jsr_rts`: Short code fragment that compares the memory at an offset from a7 with 0, then branches if the last result was zero, then clears d0, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a4 to a6, then calls another routine, then returns.
- `frag_movea_move_lsl_or_jsr_rts`: Short code fragment that copies the memory at an offset from a4 to a6, then copies an address to d1, then copies the memory at an offset from a7 to d2, then shifts d2 left by 1, then merges d2 into d1, then calls another routine, then returns.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `frag_movea_move_clr_lsl_jsr_rts`: Short code fragment that copies the memory at an offset from a4 to a6, then copies the memory at an offset from a7 to d0, then clears d1, then copies the memory at an offset from a7 to d1, then shifts d1 left by 1, then calls another routine, then returns.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `frag_movea_cmpi_beq_jsr_tst_moveq_rts`: Short code fragment that copies the memory at an offset from a4 to a0, then compares the memory at an offset from a0 with 0, then branches if the last result was zero, then copies the memory at an offset from a4 to a1, then copies the memory at an offset from a4 to a6, then calls another routine, then tests d0, then branches if the last result was zero, then loads 1 into d0, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies 1 to d0, then returns.
- `clear_flag_and_call_library`: Reads a byte at offset 56 of a structure pointed to by a global variable; if it is zero the routine returns immediately.
- `frag_move_bne_bra`: Short code fragment that copies the memory at an offset from a1 to d0, then branches if the last result was not zero, then copies 8 to a fixed memory address, then copies 1024 to a fixed memory address, then jumps to another point in the code.
- `frag_subq_move_bne_rts`: Short code fragment that subtracts 1 from d0, then copies d0 to the memory at an offset from a1, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies 1024 to a fixed memory address, then returns.
- `frag_suba_cmpi_bne_beq_adda_rts`: Short code fragment that subtracts 6 from a7, then compares the memory at an offset from a7 with 3, then branches if the last result was not zero, then compares the memory at an offset from a4 with 0, then branches if the last result was zero, then adds 6 to a7, then returns.
- `setup_audio_dma_channel`: Computes an audio channel index from a stack parameter, writes a data pointer, length (shifted right by 1), period, and volume into the corresponding CUSTOM chip audio registers starting at base address a fixed address.
- `frag_clr_move_lsl_rts`: Short code fragment that clears d0, then copies the memory at an offset from a7 to d0, then copies 1 to d1, then shifts d1 left by d0, then copies d1 to a fixed memory address, then returns.
- `call_library_vector_114`: Library stub: loads a library base from a global variable and calls the library function at offset minus 114 of that base, returning its result to the caller.
