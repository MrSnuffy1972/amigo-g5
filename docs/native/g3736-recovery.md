# Game 3736 (full speed (1990)(software agency)[cr fsn][t +1 fsn]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03736). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (921568 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 22 of 22 named (0 author symbols), 22 of 22 described (3 by rule, 14 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2195 of 2195 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 327674 bytes, 5 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6065 of 6065 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 232 |
| code | 20374 |
| data | 94825 |
| padding | 761 |
| unused | 805376 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Full Speed (1990)(Software Agency)[cr FSN][t +1 FSN].adf:load | 2 | 119 | 3 |
| Full Speed (1990)(Software Agency)[cr FSN][t +1 FSN].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 46 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2650 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 272 | 7 |
| Full Speed (1990)(Software Agency)[cr FSN][t +1 FSN].adf:load#unpacked | 1 | 2968 | 5 |

## Cases handled

- runtime segment an address (play-lgpwide): 40 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1840 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 199 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- full speed (1990)(software agency)[cr fsn][t +1 fsn]/Full Speed (1990)(Software Agency)[cr FSN][t +1 FSN].adf:load: crunched executable unpacked with ancient scan (Mega Cruncher 1.0 (xfd), 85380 -> 327674 bytes), 73 of 73 windows confirmed in reference RAM, loaded at an address: recovered as u5
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target, 1 immediate+address
- full speed (1990)(software agency)[cr fsn][t +1 fsn]/Full Speed (1990)(Software Agency)[cr FSN][t +1 FSN].adf:load: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Full Speed (1990)(Software Agency)[cr FSN][t +1 FSN].adf:load

- `decode_bitstream`: Processes a bitstream to decode color values, storing decoded bytes into a buffer while updating hardware color registers.
- `fetch_shifted_bit_word`: Returns the longword just before the address pointer, shifted right one bit with its top bit set.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.

### Full Speed (1990)(Software Agency)[cr FSN][t +1 FSN].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics`: Sets up graphics hardware registers including bitplane and display window configuration, initializes copper lists, and configures DMA control for video output.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_graphics_data`: Loads and processes graphics data based on character input, updating hardware registers for bitmap blitting operations.
- `initialize_graphics_2`: Configures bitmap blitting operations by setting up hardware registers for display and graphics transfer parameters, then initializes a coprocessor chain for video rendering.
- `initialize_bitmap_blitting`: Initializes bitmap blitting operations by configuring hardware registers for display and setting up graphics transfer parameters.
- `shift_data_backward`: Moves 128 words of data backward through a series of memory locations, updating a global variable with each step.
- `format_numeric_data`: Converts numeric values into ASCII character representations for display purposes using division and modulo operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_audio_volumes`: Clears audio volume registers for four channels and updates a global variable with data from a table, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `manage_audio_channels`: Manages audio channel updates by incrementing a counter, calling another routine multiple times, and setting audio registers based on conditions.
- `process_input_commands`: Processes input commands based on byte values and updates various game state variables, including joystick input handling and audio configuration.
- `compare_a6_against_global_variable`: Compares the address in a6 against three different global variable addresses in succession and returns immediately upon finding a match.
- `update_dma_and_render_object`: Loads object data from memory tables, performs arithmetic operations to update rendering parameters, and writes updated values to DMA control registers while managing conditional rendering states through multiple branches.

### Full Speed (1990)(Software Agency)[cr FSN][t +1 FSN].adf:load#unpacked

- `setup_display`: Initializes display parameters by configuring hardware registers such as bitplane modes, window boundaries, and copper list addresses.
- `manage_audio_dma`: Manages audio DMA operations by incrementing a counter, checking against a limit, and calling routines to process audio commands for multiple audio channels based on conditional checks.
- `process_audio_commands`: Processes audio command data by calculating values from a table, calling another routine in a loop, then performing several conditional updates to a value in a4 and modifying the CIAA_PRA register.
- `update_dma_channels`: Updates DMA channel registers for audio playback by loading object data from memory tables, performing arithmetic operations to update rendering parameters, and writing updated values to DMA control registers.
- `update_dma_and_render_object_2`: Loads object data from memory tables, performs arithmetic operations to update rendering parameters, and writes updated values to DMA control registers while managing conditional rendering states through multiple branches.
