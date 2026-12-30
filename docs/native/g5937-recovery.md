# Game 5937 (pinball dreams (1992)(21st century)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05937). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902856 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 15 of 15 named (0 author symbols), 15 of 15 described (3 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 253 of 253 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 834632 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 584 of 584 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 424 |
| code | 2070 |
| data | 897796 |
| padding | 2054 |
| unused | 512 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Pinball Dreams (1992)(21st Century).adf:PinballDreams | 4 | 160 | 5 |
| Pinball Dreams (1992)(21st Century).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 289 | 8 |
| Pinball Dreams (1992)(21st Century).adf:PD.Dat (raw code file, load address unknown) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 122 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 0 |

## Cases handled

- pinball dreams (1992)(21st century)/Pinball Dreams (1992)(21st Century).adf:PD.Doc.pp: PowerPacker Data (xfd)-packed, unpacked with ancient (1000 -> 1851 bytes)
- pinball dreams (1992)(21st century)/Pinball Dreams (1992)(21st Century).adf:PD.Dat: high-entropy data file (7.80 bits/byte), classified as packed data
- runtime segment an address: 96 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- pinball dreams (1992)(21st century)/Pinball Dreams (1992)(21st Century).adf:PinballDreams: CrunchMania Normal (xfd) stream found by ancient scan (3188 -> 4988 bytes) but only 1 of 3 sampled windows are in reference RAM: not used
- pinball dreams (1992)(21st century)/Pinball Dreams (1992)(21st Century).adf:PD.Dat: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 4 static segment(s), 536 bytes: code static descent found outside every recovered unit (RECOV_STATIC)
- 1 never-loaded region(s), 834632 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Pinball Dreams (1992)(21st Century).adf:PinballDreams

- `decrement_to_minus_one_2`: The routine loads a short value from a register, repeatedly decrements it until it reaches -1, and then returns.
- `decrement_to_minus_one`: The routine loads a short value from a register, repeatedly decrements it until it reaches -1, and then returns.
- `decode_byte_stream_tokens`: Reads a bit-packed stream from a data table, extracting tokens of variable width (1, 2, 4, or 8 bits) via repeated random-access calls, and writes decoded byte values into an output buffer pointed to by a1.
- `select_half_or_input_word`: Returns half of a second word when a flag equals one, otherwise returns the input word unchanged.
- `mask_word_with_table_entry`: Looks up a word in a fixed table using an index passed in a register, and returns it ANDed with the input word.

### Pinball Dreams (1992)(21st Century).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_libraries_on_startup`: Opens two libraries by name from string tables, storing the first library pointer in one global variable and the second in another.
- `allocate_chip_memory_handle_events`: Checks available chip memory, allocates two blocks (one large fast block and one smaller chip-memory block), then enters a loop that retrieves an event message pointer and reads its flags field at offset 20.
- `dispatch_message_event_handler`: Loops calling another routine to retrieve a message pointer, then reads a flags field at offset 20 of the message.
- `open_library_and_fill_buffer`: Opens a library by name, stores the returned base pointer and two fields from its node into a global structure at offsets 20 and 24, copies two longwords from the library base to offsets 4 and 8 of that structure, then closes the library.
- `frag_movea_move_jsr_tst_beq_rts`: Short code fragment that copies the memory at an offset from a0 to a0, then copies a0 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a0, then tests d0, then branches if the last result was zero, then calls another routine, then returns.
- `create_window_and_draw_elements`: Checks that the system library version is at least 36, then conditionally calls another routine.
- `call_close_window`: Wrapper that calls the intuition library function CloseWindow and returns its result to the caller.
- `initialize_data_table_fields`: Writes the value 2 as a byte at offset 0 of a structure pointed to by a1, then loads three successive addresses from a table and writes the values 2, 1, and 2 respectively as bytes at offset 4 of each structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `convert_nibbles_to_ascii_display`: Converts 4-bit nibble data pointed to by a1 into ASCII characters at global buffer 19448, replacing zero nibbles with spaces and non-zero nibbles with their hex digit equivalents (0-9, A-F).
