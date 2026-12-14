# Game 1960 (leander (1991)(psygnosis)(disk 1 of 3)[cr skr][t +6 dc]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01960). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2704528 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 24 of 24 named (0 author symbols), 24 of 24 described (0 by rule, 1 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 414 of 414 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 623 of 623 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3935 |
| code | 1980 |
| data | 2480494 |
| padding | 7 |
| unused | 218112 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf:bootblock | 1 | 49 | 2 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf boot-block load | 1 | 93 | 3 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf boot-block load | 1 | 155 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 326 | 16 |

## Cases handled

- leander (1991)(psygnosis)(disk 1 of 3)[cr skr][t +6 dc]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 2 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 2 of 3).adf: custom-format (non-DOS) disk, 1695 non-empty blocks: matched against track-loaded segments
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 3 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 3 of 3).adf: custom-format (non-DOS) disk, 1400 non-empty blocks: matched against track-loaded segments
- leander (1991)(psygnosis)(disk 1 of 3)[cr skr][t +6 dc]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf: the boot block reads 2048 bytes from disk offset 899072 to an address (found statically); recovered as a unit
- leander (1991)(psygnosis)(disk 1 of 3)[cr skr][t +6 dc]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf: the boot block reads 2560 bytes from disk offset 1536 to an address (found statically); recovered as a unit
- runtime segment an address: 264 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- leander (1991)(psygnosis)(disk 1 of 3)[cr skr][t +6 dc]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf: 2 logged loads cover 4608 bytes of the image
- leander (1991)(psygnosis)(disk 1 of 3)[cr skr][t +6 dc]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.95)
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 2 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 2 of 3).adf: blocks 2-4 (bytes 1024-2560) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.37)
- leander (1991)(psygnosis)[cr skr][t +3 goonies](disk 3 of 3)/Leander (1991)(Psygnosis)[cr SKR][t +3 Goonies](Disk 3 of 3).adf: blocks 2-3 (bytes 1024-2048) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.67)
- 3 packed track region(s), 2474496 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf:bootblock

- `allocate_memory_and_init_request`: Boot block that calls the exec library to allocate memory and makes one library call at offset minus 456, then stores fixed values into a request structure, including a pointer to a fixed address.
- `set_request_fields_call_library`: Stores fixed values into four fields of a request structure, makes one library call at offset minus 456, then calls code at a fixed address.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf boot-block load

- `write_decrementing_global_until_wrap`: Writes a decrementing word to a global variable on each pass of a loop that runs until the counter wraps around, then returns an all-ones value.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SKR][t +6 DC].adf boot-block load

- `decompress_arithmetic_coded_stream`: Decodes an arithmetic-coded bitstream by copying bytes from a source table into a destination buffer, then enters a loop that reads encoded bits via two helper routines to select offsets and lengths for back-references into the already-decoded data.
- `fetch_longword_and_shift`: Reads a longword from the address just below a pointer, stores a word combining the low byte of that longword with a register byte, and returns the longword shifted right by one with the top bit set.
- `shift_bits_with_refill`: Loops a counted number of times shifting a bit register right by one, and when the register empties it calls a refill routine to load the next value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `install_trap_and_copy_longwords`: Stores the address of a routine in a global variable, raises trap zero, then copies three longwords from a fixed memory area into three fixed low memory locations.
- `wait_blitter_then_program_display`: Waits for the blitter-busy bit in the DMA control read register to clear, then programs the bitplane modulo, control and window registers and the sprite position register, and writes the interrupt enable register.
- `read_fire_button_and_update`: Checks a flag byte in a structure and a global state before reading the CIA port that carries the joystick and fire buttons, then makes one call and updates state.
- `set_bitplane_pointer_and_decrement`: Writes the interrupt request register, sets the first bitplane pointer register, calls two routines, and decrements a global counter if it is non-zero.
- `shift_bit_array_left`: Repeatedly shifts a block of 16-bit words left by one bit through a carry, walking backwards from a fixed address over a counted number of passes.
- `call_routine_sixteen_times`: Calls one routine sixteen times in a loop and returns the last result plus one.
- `init_structure_fields_and_call`: Writes fixed values into seven fields of a structure, then calls one routine.
- `init_structure_fields_and_call_2`: Writes fixed values into seven fields of a structure, then calls one routine.
- `wait_while_flag_bit_set`: Polls a byte in a structure until bit 6 is clear, then returns.
- `step_byte_toward_target_bounded`: Copies a byte from one structure into another, then steps a counter field in a structure up or down toward the value of a global byte, stopping at the bound of 18.
- `decode_top_bit_byte_stream_2`: Looks up a type byte in a table indexed by a value, and for type one converts a number into its decimal digit characters stored into a global variable, with other types handled separately.
- `decode_top_bit_byte_stream`: Reads a byte stream from a pointer, branching on whether each byte has its top bit set, and writes the decoded bytes to a destination.
- `copy_bytes_with_strided_pairs`: Copies seven source bytes at a stride of 60 bytes into a destination at a stride of 92 bytes, writing each byte also at an offset 46 bytes further on.
- `copy_bytes_at_strided_offsets`: Copies seven source bytes at a stride of 60 bytes into a destination at a stride of 46 bytes.
- `build_pointer_table_from_strings`: Walks a series of zero-terminated strings starting at a fixed address and stores a pointer to each string in a table at a fixed address.
- `stub_two_instruction_routine`: A two-instruction routine reached through an address-taken reference from one caller, for which the decompiler produced no pseudo-code.
