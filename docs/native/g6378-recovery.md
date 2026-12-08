# Game 6378 (paperboy 2 (1992)(mindscape)[cr nemesis]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06378). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902944 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 8 of 8 named (0 author symbols), 8 of 8 described (1 by rule, 5 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 11 of 11 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 62464 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 177 of 177 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 8171 |
| code | 690 |
| data | 887567 |
| padding | 372 |
| unused | 6144 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf:bootblock | 1 | 26 | 1 |
| logged disk load from Paperboy 2 (1992)(Mindscape)[cr Nemesis].adf boot-block load | 1 | 99 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 52 | 5 |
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
- `setup_and_execute`: Configures memory locations based on input parameters and executes a library function depending on a comparison result.
- `frag_movea_jsr_move_adda_rts`: Short code fragment that copies the memory at an offset from a4 to a6, then calls another routine, then copies the memory at an offset from a7 to d0, then adds 8 to a7, then returns.
- `frag_cmpi_beq_clr_move_movea_jsr_rts`: Short code fragment that compares the memory at an offset from a7 with 0, then branches if the last result was zero, then clears d0, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a4 to a6, then calls another routine, then returns.
- `call_library_vector_114`: Library stub: loads a library base from a global variable and calls the library function at offset minus 114 of that base, returning its result to the caller.
