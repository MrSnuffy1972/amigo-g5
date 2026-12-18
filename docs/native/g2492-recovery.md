# Game 2492 (cavitas (1992)(nite time games)[b]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02492). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 21 of 21 named (0 author symbols), 21 of 21 described (3 by rule, 0 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 44 of 44 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 4096 bytes, 20 functions |
| Independent decoder cross-check (Ghidra against capstone) | 586 of 586 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 2204 |
| data | 871778 |
| padding | 2 |
| unused | 27136 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cavitas (1992)(Nite Time Games)[b].adf:bootblock | 1 | 56 | 1 |
| Cavitas (1992)(Nite Time Games)[b].adf bytes 1024-5120 (code never loaded by a reference run) | 1 | 530 | 20 |

## Cases handled

- extended reference run ignored: it does not re-execute 1 of the 50 PCs the canonical run logged (251838 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 16 64 KB pages each with >= 29491 distinct PCs executed, 251468 of its 251838 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-m1500 slid through memory (an address: 16 64 KB pages each with >= 29491 distinct PCs executed, 255571 of its 255952 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-m3000 slid through memory (an address: 16 64 KB pages each with >= 29491 distinct PCs executed, 255571 of its 255952 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-menu slid through memory (an address: 16 64 KB pages each with >= 29491 distinct PCs executed, 255571 of its 255952 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-rs-mixed slid through memory (an address: 16 64 KB pages each with >= 29491 distinct PCs executed, 255571 of its 255952 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: bytes 1024-5120 look like code no run loaded: recovered position-independently (load address unknown)
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: 1 logged loads cover 4096 bytes of the image
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: blocks 22-24 (bytes 11264-12800) outside the filesystem hold data, not code (opcode density 0.036, entropy 3.31)
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: blocks 1688-1693 (bytes 864256-867328) outside the filesystem hold data, not code (opcode density 0.020, entropy 1.32)
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: blocks 1699-1704 (bytes 869888-872960) outside the filesystem hold data, not code (opcode density 0.020, entropy 1.32)
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: blocks 1710-1715 (bytes 875520-878592) outside the filesystem hold data, not code (opcode density 0.020, entropy 1.32)
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: blocks 1721-1726 (bytes 881152-884224) outside the filesystem hold data, not code (opcode density 0.020, entropy 1.32)
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: blocks 1732-1737 (bytes 886784-889856) outside the filesystem hold data, not code (opcode density 0.020, entropy 1.32)
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: blocks 1743-1748 (bytes 892416-895488) outside the filesystem hold data, not code (opcode density 0.020, entropy 1.32)
- cavitas (1992)(nite time games)[b]/Cavitas (1992)(Nite Time Games)[b].adf: blocks 1754-1759 (bytes 898048-901120) outside the filesystem hold data, not code (opcode density 0.020, entropy 1.32)
- 2 packed track region(s), 844800 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Cavitas (1992)(Nite Time Games)[b].adf:bootblock

- `initialize_disk_io`: Allocates memory for disk I/O operations, opens the trackdisk.device, and sets up I/O request structures with specific parameters before returning a success code.

### Cavitas (1992)(Nite Time Games)[b].adf bytes 1024-5120 (code never loaded by a reference run)

- `setup_graphics_system`: Allocates memory using system calls, initializes color table data by copying compressed source to destination buffer, and configures graphics registers with specific values.
- `validate_graphics_setup`: Executes a series of validation checks on graphics-related data structures, updating error codes based on the results of each check and returning zero on success or negative values on failure.
- `frag_movem_movea_bsr_moveq_rts_move`: Short code fragment that saves registers on the stack, then copies a location in the code to a5, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns, then copies 65535 to a fixed memory address.
- `initialize_graphics_colors_2`: Initializes graphics color settings by copying data from a compressed source to a destination buffer, updating global variables with memory addresses and values, and performing division operations on size parameters before returning.
- `setup_color_table`: Initializes color table data by copying a global variable to memory, then performs validation and updates related registers before returning.
- `copy_compressed_data`: Copies data from one memory location to another while advancing both pointers, decrementing a counter until it reaches zero, then returns with the final value in d0.
- `decode_compressed_data`: Decompresses data from a source buffer into a destination buffer using a custom compression format with variable-length codes and copy operations.
- `validate_hunk_header`: Checks if a data structure matches specific AmigaDOS hunk type codes and performs relocation operations on a table of pointers.
- `compare_string_pairs`: Compares byte sequences from two memory locations and returns a negative value when strings differ or zero when they match completely.
- `get_string_identifier`: Checks if a specific four-byte signature exists at a pointer offset and returns a value from a subsequent offset.
- `validate_color_table`: Validates color data in a table by comparing bytes against a reference pattern and updates a hardware register with specific values.
- `allocate_io_buffers`: Allocates memory for I/O operations and initializes device access structures, returning an error code when allocation fails.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `frag_movea_lea_jsr_move_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then calls another routine, then copies the memory at an offset from a5 to a1, then copies 5632 to d0, then calls another routine, then copies a location in the code to a1, then copies 512 to d0, then calls another routine, then returns.
- `execute_io_request`: Sets up an I/O request with command two and executes it using the Amiga OS library function DoIO.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `frag_movea_lea_move_jsr_tst_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then copies 14 to the memory at an offset from a1, then calls another routine, then tests d0, then returns.
- `frag_movea_lea_move_jsr_tst_rts_2`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then copies 13 to the memory at an offset from a1, then calls another routine, then tests d0, then returns.
- `perform_io_command_two_scaled`: Configures an I/O request with command two, calculates a buffer address based on an input value, and executes the request.
