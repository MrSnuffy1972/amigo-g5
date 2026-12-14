# Game 5073 (U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05073). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (936480 top-level bytes in 75 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 13 of 13 named (0 author symbols), 13 of 13 described (2 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 273 of 273 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 222999 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 775 of 776 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 219379 |
| code | 2452 |
| data | 660222 |
| padding | 18587 |
| unused | 35840 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:Un | 3 | 256 | 7 |
| Disk-Validator | 1 | 386 | 1 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 42 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| unit:u0#packproof-None#unpacked | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:SINE.TAB (raw code file, load address unknown) | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:B.PRG (raw code file, load address unknown) | 1 | 71 | 1 |

## Cases handled

- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:POW_BAR.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:CHR5.HUF: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:MISSION.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:SEL_BITS.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:CHR3.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:SINE.TAB: high-entropy data file (7.88 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:SHIN_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:GAMEOVER.SPR: high-entropy data file (7.91 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:PLANEBOB.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:BADDY_3.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:BACK8_5.SPR: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:MINI_PRO.SPR: high-entropy data file (7.83 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:STATUS.SPR: high-entropy data file (7.89 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:A_SPRITE.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:MAP9.HUF: high-entropy data file (7.64 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:UNLOGO.SPR: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:BADDY_10.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:CHR6.HUF: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:BADDY_8.SPR: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:MICK_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:GREG_PRO.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:BACK8.SPR: high-entropy data file (7.73 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:CHR4.HUF: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:BADDY_6.SPR: high-entropy data file (7.61 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:PROFILE2.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:PROFILES.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:BADDY_4.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:SHOP.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:CHR9.HUF: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:CHR7.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- 4 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 27 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- u0#packproof-None: code lead from fmtread (35104 bytes, code), 16 of 17 windows confirmed in reference RAM at an address: recovered
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:SINE.TAB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:B.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf: blocks 1730-1737 (bytes 885760-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.17)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:Un: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 3 never-loaded region(s), 222999 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 13824 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:Un

- `init_interrupts_and_jump_to_hunk`: Saves a0 on the stack, calls a routine that relocates hunk entries from compressed data and opens dos.library to read and check a file, then reads the Amiga custom interrupt-request register into a global variable and sets bit 15 of it.
- `relocate_hunk_entries_from_compressed`: Reads hunk count and per-hunk metadata from a compressed data block, allocates chip memory for each hunk's code and data segments, then iterates over relocation entries by AmigaDOS hunk type codes (1001 through 1010) to apply relocations into the allocated buffers.
- `increment_counter_and_copy_linked_entries`: Tests a flag in d5; if set it increments a global counter in d6, sets the flag to one and returns.
- `decompress_bitstream_to_buffer`: Decodes a compressed bit stream into an output buffer by reading flag bits from the packed data and branching on them: a set flag triggers a copy-length literal with back-reference offset, while a clear flag reads eight raw bytes one bit at a time.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `write_color_register_from_bit_stream`: Loops a number of times given by the counter in d1, writing the low word of a0 into the custom chip's background color register (COLOR03) each iteration.
- `open_dos_read_and_check`: Opens dos.library via OldOpenLibrary, retrieves a function pointer from offset -60 of the library structure and calls it with a filename string and a length of 44 bytes, then closes dos.library via CloseLibrary.

### Disk-Validator

- `format_score_and_init_hud`: Formats a multi-digit score into a display buffer by converting each digit character, then initializes HUD-related fields in a global state structure including clearing counters at offsets 764 and 776, setting up a loop that fills an array of entries with -1 sentinel values, computing bit-mask and word-index pairs from range boundaries, and populating display rows by iterating over a table indexed by a global offset.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_graphics_resources`: Opens two libraries by name, then reads a graphics structure to get its dimensions, negates offsets at fields 4 and 6 for a library call, computes remaining width and height by subtracting fields 8 and 10 from 640 and 256 for another call, checks if dimensions match 640x256 to conditionally make a third call, then opens a fourth library and stores the result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then returns.
- `frag_lea_movea_move_adda`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to a1, then copies the memory at a0 (advancing a0) to d0, then copies a0 to a3, then adds d0 to a0, then copies the memory just below a0 (moving a0 down) to d7, then copies the memory just below a0 (moving a0 down) to d6.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h Cardinals][t +4 Full-Evil].adf:B.PRG (raw code file, load address unknown)

- `save_registers_init_chip`: Writes 135 to the CIA PRB register, stores all CPU data and address registers into consecutive global variables starting at offset a fixed address, calls another routine, then polls bit 6 of CIAA PRA in a loop until it clears.
