# Game 6359 (night dawn (1987)(magic bytes)[cr hz][t hz]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06359). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901328 top-level bytes in 21 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 13 of 13 named (0 author symbols), 13 of 13 described (3 by rule, 9 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 159 of 159 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 400640 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 467 of 467 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 314368 |
| code | 1268 |
| data | 295883 |
| padding | 6673 |
| unused | 283136 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:Intro | 1 | 155 | 3 |
| Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:NightDawn | 1 | 155 | 3 |
| Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:MagicBytes | 2 | 119 | 3 |
| Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 1 |
| Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:NightDawn#unpacked | 1 | 0 | 0 |

## Cases handled

- runtime segment an address (play-lgpwide): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- night dawn (1987)(magic bytes)[cr hz][t hz]/Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:Intro: DefJam Cruncher 3.2 (xfd) stream found by ancient scan (2580 -> 8192 bytes) but only 0 of 3 sampled windows are in reference RAM: not used
- night dawn (1987)(magic bytes)[cr hz][t hz]/Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:NightDawn: crunched executable unpacked with ancient scan (DefJam Cruncher 3.2 (xfd), 232916 -> 400640 bytes), 125 of 125 windows confirmed in reference RAM, loaded at an address: recovered as u6
- night dawn (1987)(magic bytes)[cr hz][t hz]/Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:MagicBytes: Mega Cruncher 1.2 (xfd) stream found by ancient scan (17324 -> 34465 bytes) but only 0 of 14 sampled windows are in reference RAM: not used
- night dawn (1987)(magic bytes)[cr hz][t hz]/Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:NightDawn: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- night dawn (1987)(magic bytes)[cr hz][t hz]/Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:MagicBytes: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 400640 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:Intro

## Copy protection found

- none found

## Functions


### Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:Intro

- `initialize_display`: Initializes video display parameters by copying data from a source buffer to a target location, setting up color registers, and performing bit manipulation operations on data.
- `load_and_rotate_byte`: Loads a longword from memory, extracts a byte, stores it to another location, rotates the original value right by one bit, then returns.
- `bit_shift_and_copy`: Performs bit shifting operations on data and copies processed bytes to memory locations while managing counters and conditional branches.

### Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:NightDawn

- `initialize_and_process`: Initializes data pointers and processes byte values through bit manipulation operations, storing results to memory locations while managing counters and conditional branches based on computed values.
- `load_and_rotate_byte_v2`: Loads a longword from memory, extracts a byte, stores it to another location, rotates the original value right by one bit, then returns.
- `rotate_and_shift`: Processes a longword by rotating its bits right while managing a counter, and performs conditional operations based on the bit value.

### Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:MagicBytes

- `process_bit_data`: Processes bit data from a buffer through multiple conditional branches and shifts, storing results to memory locations while updating counters and status flags.
- `fetch_shifted_bit_word`: Returns the longword just before the address pointer, shifted right one bit with its top bit set.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.

### Night Dawn (1987)(Magic Bytes)[cr HZ][t HZ].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compare_flag_call_and_trap`: Loads a base pointer from a global variable into a6, then compares the byte at offset 33 of that structure against decimal 50; if they are not equal it branches away.
- `frag_movea_move`: Short code fragment that copies 81920 to a7, then copies a fixed memory address to the stack, then copies 32767 to a fixed memory address (2 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_fire_button_cop_reload`: Loads a COP1 instruction address into the coprocessor low-watermark register, triggers a coprocessor jump, then waits in a loop decrementing a counter from an address while polling bit 7 of CIAA_PRA for a fire button press.
