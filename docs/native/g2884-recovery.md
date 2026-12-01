# Game 2884 (Bill & Ted's Excellent Adventure): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02884). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (909472 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 14 of 14 named (0 author symbols), 14 of 14 described (4 by rule, 9 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 36 of 36 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 6656 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 223 of 223 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3110 |
| code | 782 |
| data | 896875 |
| padding | 1 |
| unused | 8704 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bill & Ted's Excellent Adventure.adf:bootblock | 1 | 27 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 192 | 11 |
| Bill & Ted's Excellent Adventure.adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 4 | 1 |
| Bill & Ted's Excellent Adventure.adf bytes 2560-6656 (code never loaded by a reference run) | 1 | 0 | 0 |
| Bill & Ted's Excellent Adventure.adf bytes 7168-8704 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- runtime segment an address: 36 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: bytes 2560-6656 look like code no run loaded: recovered position-independently (load address unknown)
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: bytes 7168-8704 look like code no run loaded: recovered position-independently (load address unknown)
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: 3 logged loads cover 6656 bytes of the image
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: 9 track-loaded blocks found in recovered runtime segments and classified through them
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: blocks 25-56 (bytes 12800-29184) outside the filesystem hold data, not code (opcode density 0.060, entropy 5.95)
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: blocks 586-597 (bytes 300032-306176) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.74)
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: blocks 881-887 (bytes 451072-454656) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.88)
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: blocks 1753-1753 (bytes 897536-898048) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.20)
- Bill & Ted's Excellent Adventure/Bill & Ted's Excellent Adventure.adf: blocks 1755-1755 (bytes 898560-899072) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.87)
- 3 never-loaded region(s), 6656 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 852480 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Bill & Ted's Excellent Adventure.adf:bootblock

- `setup_interrupts_and_dma`: Initializes hardware registers by setting up DMA and interrupt control bits, clears a specific memory location, loads an address from program code, and stores it to a hardware register.
- `initialize_dma_table`: Writes a fixed sequence of 10 longwords to memory starting at address 256, then copies data from a table to memory starting at address 1024 using a loop that iterates 220 times.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `handle_keyboard_input`: Reads input from a hardware register, processes bit flags to determine key state changes, updates memory locations with key codes or states, and calls another routine if a function pointer is not null.
- `update_timer_and_process_input`: Checks a flag in memory, performs XOR operations on a word value, clears the flag, copies word values to a table, updates a counter, and calls another routine before decrementing a timer value.
- `frag_clr_movea_move_sf_adda_dbra_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then copies an address to a0, then copies 19 to d0, then clears the memory at an offset from a0, then adds 90 to a0, then loops back while counting down d0, then returns.
- `copy_multiple_blocks`: Copies data between three memory regions in a nested loop structure, performing 4 iterations of inner loops that each copy 2000 longwords from one location to two other locations.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 31 into d0, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `calculate_timer_value`: Reads low and middle bits from CIA timer registers, combines them into a word value, performs arithmetic operations including multiplication and bit rotation, then stores the result in a memory location.
- `process_character_input`: Loads a word value from memory, stores it to a specific memory location, tests if the value is negative, and if not, uses it as an index to fetch a byte from another table.
- `frag_cmp_bcs_bhi_bclr_rts`: Short code fragment that compares d0 with 97, then branches if the carry flag is set, then compares d0 with 122, then branches if the comparison was higher (unsigned), then clears bit 5 of d0, then returns.
- `update_encryption_state`: Processes data using a lookup table, performs bit operations on memory addresses, applies XOR operations with longwords or words to memory locations, and updates state variables based on comparison results.
- `encrypt_string_data`: Processes a sequence of bytes from memory using a lookup table, performs arithmetic operations on byte values, and stores the results back to memory in an interleaved pattern.

### Bill & Ted's Excellent Adventure.adf bytes 1024-2048 (code never loaded by a reference run)

- `frag_beq_bclr_move_rts`: Short code fragment that branches if the last result was zero, then clears bit 31 of d1, then copies d1 to the memory at a0 (advancing a0), then returns.
