# Game 5064 (U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05064). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902352 top-level bytes in 73 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 23 of 23 named (0 author symbols), 23 of 23 described (4 by rule, 15 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 306 of 306 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 232951 bytes, 6 functions |
| Independent decoder cross-check (Ghidra against capstone) | 896 of 897 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 219147 |
| code | 2020 |
| data | 618495 |
| padding | 18146 |
| unused | 44544 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:unsquadron | 1 | 126 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:load | 1 | 58 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 316 | 10 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:unsquadron#unpacked | 1 | 316 | 5 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:SINE.TAB (raw code file, load address unknown) | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:B.PRG (raw code file, load address unknown) | 1 | 71 | 1 |

## Cases handled

- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:POW_BAR.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:CHR5.HUF: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:MISSION.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:SEL_BITS.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:CHR3.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:SINE.TAB: high-entropy data file (7.88 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:SHIN_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:GAMEOVER.SPR: high-entropy data file (7.91 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:PLANEBOB.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:BADDY_3.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:BACK8_5.SPR: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:MINI_PRO.SPR: high-entropy data file (7.83 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:STATUS.SPR: high-entropy data file (7.89 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:A_SPRITE.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:MAP9.HUF: high-entropy data file (7.64 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:UNLOGO.SPR: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:BADDY_10.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:CHR6.HUF: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:BADDY_8.SPR: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:MICK_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:GREG_PRO.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:BACK8.SPR: high-entropy data file (7.73 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:CHR4.HUF: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:BADDY_6.SPR: high-entropy data file (7.61 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:PROFILE2.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:PROFILES.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:BADDY_4.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:SHOP.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:CHR9.HUF: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:CHR7.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- runtime segment an address: 180 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:unsquadron: crunched executable unpacked with ancient scan (Syncro Packer 4.6 (xfd), 20228 -> 45056 bytes), 16 of 16 windows confirmed in reference RAM, loaded at an address: recovered as u4
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:SINE.TAB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:B.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf: blocks 1730-1737 (bytes 885760-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.17)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:unsquadron: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 3 never-loaded region(s), 232951 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 13824 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:unsquadron

- `process_color_data`: Reads color data from a table and updates color registers through a loop, with conditional branches modifying the data processing flow based on counter values.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (clr.w) and then falls through into the code that follows, with no return of its own.
- `update_color_register`: Updates a color register by XORing a value with the current register contents and shifts bits through a loop, then returns.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:load

- `load_game_data`: Initializes system hardware registers, allocates memory, opens and reads a data file into the allocated memory, then copies the loaded data to a specific memory location before jumping to it.
- `copy_block_loop`: Copies data from one memory location to another in a loop, decrementing a counter each iteration until it reaches zero.
- `frag_move_subq_bne_jmp_eori_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code, then exclusive-ors 112 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics_and_dma`: Initializes custom hardware registers including DMA control and interrupt settings, copies a block of data from one memory location to another, and configures copper list pointers before entering a vertical blanking loop.
- `clear_array_to_zero`: The routine clears a block of 32-bit words to zero.
- `load_table_values_3`: Casts an index value to a signed byte and stores a byte from a global table into the first byte of a destination buffer.
- `load_table_values`: Casts an index value to a signed byte and stores a byte from a global table into the first byte of a destination buffer.
- `frag_movea_moveq_addq_tst_bpl_lsr_subi`: Short code fragment that copies a0 to a1, then loads 255 into d0, then adds 1 to d0, then tests the memory at a1 (advancing a1), then branches if the last result was not negative, then shifts d0 right by 1, then subtracts 22 from d0, then negates d0, then copies d0 to the memory at an offset from a5, then returns.
- `update_direction_index`: Updates a direction index based on boundary conditions and sets values in global variables, then returns.
- `decrement_counter_and_update`: Decrements a counter and updates a value based on conditional logic, storing the result in a global variable.
- `parse_input_data`: Processes input bytes from a buffer, converts ASCII digits to binary values, and stores them in a table while handling special control cases.
- `process_input_and_update`: Reads joystick or mouse fire button status from a hardware register, updates global variables based on the input, and modifies values in a table according to specific conditions.
- `update_table_values`: Iterates through a data table, updates specific memory locations with calculated values based on conditional checks, and calls another routine for further processing.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:unsquadron#unpacked

- `initialize_graphics_and_dma_2`: Initializes custom hardware registers including DMA control and interrupt settings, sets up color and coprocessor pointers, copies data from a source table to a destination buffer, and configures display-related variables before entering a vertical blanking loop.
- `clear_array_to_zero_2`: The routine clears a block of 32-bit words to zero.
- `load_table_values_4`: Casts an index value to a signed byte and stores a byte from a global table into the first byte of a destination buffer.
- `load_table_values_2`: Casts an index value to a signed byte and stores a byte from a global table into the first byte of a destination buffer.
- `count_until_zero`: Counts bytes in a buffer until it reaches zero, then calculates a value from the count and stores it into a global variable.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][t +4 Full-Evil].adf:B.PRG (raw code file, load address unknown)

- `initialize_game_state`: Sets up initial values for game-related variables and initializes memory areas used during gameplay.
