# Game 5879 (Altered Beast (1989)(Activision)[cr QTX][h Bandidos]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05879). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1810688 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 34 of 34 named (0 author symbols), 34 of 34 described (8 by rule, 21 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 490 of 490 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 878 of 878 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 44640 |
| code | 3726 |
| data | 1587730 |
| unused | 174592 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf:bootblock | 1 | 10 | 1 |
| Altered Beast (1989)(Activision)(Disk 2 of 2).adf:bootblock | 1 | 107 | 3 |
| logged disk load from Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf boot-block load | 1 | 144 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 617 | 25 |

## Cases handled

- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: custom-format (non-DOS) disk, 1595 non-empty blocks: matched against track-loaded segments
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1580 non-empty blocks: matched against track-loaded segments
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: the boot block reads 40960 bytes from disk offset 856064 to an address (found statically); recovered as a unit
- runtime segment an address: 490 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement, 1 immediate+address
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: 1 logged loads cover 40960 bytes of the image
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: blocks 22-654 (bytes 11264-335360) outside the filesystem hold data, not code (opcode density 0.013, entropy 5.49)
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: blocks 663-663 (bytes 339456-339968) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.30)
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: blocks 666-976 (bytes 340992-500224) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.20)
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: blocks 978-1123 (bytes 500736-575488) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.42)
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: blocks 1126-1174 (bytes 576512-601600) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.54)
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: blocks 1177-1448 (bytes 602624-741888) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.58)
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: blocks 1451-1529 (bytes 742912-783360) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.85)
- Altered Beast (1989)(Activision)[cr QTX][h Bandidos]/Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf: blocks 1654-1656 (bytes 846848-848384) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.16)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 22-379 (bytes 11264-194560) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.71)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 381-426 (bytes 195072-218624) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.67)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 430-449 (bytes 220160-230400) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.51)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 452-466 (bytes 231424-239104) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.56)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 500-654 (bytes 256000-335360) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.55)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 663-663 (bytes 339456-339968) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.30)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 666-1006 (bytes 340992-515584) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.93)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 1009-1447 (bytes 516608-741376) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.78)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 1450-1607 (bytes 742400-823296) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.62)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 1609-1625 (bytes 823808-832512) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.09)
- altered beast (1989)(activision)(disk 2 of 2)/Altered Beast (1989)(Activision)(Disk 2 of 2).adf: blocks 1627-1656 (bytes 833024-848384) outside the filesystem hold data, not code (opcode density 0.020, entropy 4.65)
- 2 packed track region(s), 10752 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf:bootblock

- `initialize_boot_block_io_request`: Saves all data and address registers, then sets fields in the IO request structure pointed to by a1: a word at offset 28 to 2, longs at offsets 36, 40, and 44 to an address, 40960, and an address respectively.

### Altered Beast (1989)(Activision)(Disk 2 of 2).adf:bootblock

- `frag_lea_move_trap`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 0.
- `bootblock_command_dispatch_loop`: Sets up CIA registers and stack pointer, then loops reading a command byte via handshake from the boot device.
- `transfer_bytes_via_handshake`: Waits in a spin loop until bit 0 of the byte at a6 XORed with d7 is zero, then reads a byte from a5 into d0, toggles bit 1 of the byte at a6 and flips bit 0 of d7 before returning.

### logged disk load from Altered Beast (1989)(Activision)(Disk 1 of 2)[cr QTX][h Bandidos].adf boot-block load

- `copy_or_repeat_bytes_backwards`: Writes bytes into a destination buffer moving downward through memory, decrementing both source and destination pointers each iteration.
- `return_pointer_deref`: Returns the four-byte value stored at the address held in the address register, with no other work.
- `decompress_boot_block_data`: Decodes packed data into a buffer at address a fixed address by reading control bits from a flag word, using a bit-reader helper to extract literal bytes or back-reference copy operations with variable-length codes.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_with_refill`: Shifts a bit buffer right by a given count, reloading it from the preceding longword in memory whenever it runs empty and marking the top bit of the reloaded value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_main_vblank_frame_loop`: Waits in a loop until VPOSR indicates beam position 288 (line 288), then calls multiple sub-routines for audio, input, and graphics updates.
- `frag_move_jsr_cmpi_bne_bra`: Short code fragment that copies d0 to d6, then calls another routine (2 times in a row), then compares a fixed memory address with 1393, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_subi_cmpi_beq_addi_bra`: Short code fragment that subtracts 2 from a fixed memory address, then compares a fixed memory address with 16593, then branches if the last result was zero, then adds 3 to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `swap_and_store_pointer_pair`: Swaps the long values at two consecutive global variables, then loads a base address and stores the low word of the first value at offset 6 and the high word at offset 2 of that structure.
- `cycle_table_index_and_update_sprites`: Decrements a countdown counter in a global variable; when it reaches zero, increments or decrements an index by 4 (wrapping between 0 and 48 based on the sign of another global), reads two longs from tables indexed by that value, stores them into globals, and writes their high and low words as word-sized fields at offsets 2, 6, 10, and 14 of a structure.
- `update_scroll_and_sprite_attributes`: Adds a velocity to a position accumulator, reversing the velocity when the sum exceeds 336 or goes below zero; increments a table index by 2 (wrapping at 250), reads a word from that table, then writes computed byte values and flag bits into two sprite attribute structures pointed to by globals, setting direction, priority, and horizontal position fields.
- `advance_scroll_offset_state_machine`: Decrements a global countdown word at a fixed address and when it reaches zero resets it to 2, then enters a state machine that increments or decrements a global offset word by 2 depending on a direction flag.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bset.b, btst.l) and then falls through into the code that follows, with no return of its own.
- `blt_fill_screen_block`: Waits until the blitter is not busy by polling bit 6 of DMACONR, then sets BLTCON0 to a fill pattern, clears BLTAMOD, sets BLTBMOD to 72 and BLTDMOD to 16, loads source and destination pointers from registers a1, a0, and a2, and writes a blitter size of 3086 words to start the transfer.
- `copy_words_from_source_table`: Checks whether a global pointer equals minus one; if so, resets it to a fixed address.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (addx.w) and then falls through into the code that follows, with no return of its own.
- `blit_tiled_pattern_with_dma`: Checks a flag byte and adjusts a source pointer within a buffer of stride 300; then enables DMA, waits for the blitter to become idle, and runs nested loops (21 outer by 8 inner) that configure the blitter with a rotating mask pattern, copy from a fixed chip address to a destination offset by 5280 bytes, and read word-sized offsets from the source buffer to advance the destination pointer.
- `populate_pointer_table_from_chip`: Copies a long from the address in a2 into the address in a6, then fills a table of 48 longs (3 groups of 15) with pointers starting at chip address an address, incrementing by 2 within each group and by 512 between groups.
- `decode_byte_stream_and_blt_glyphs`: Reads bytes from a table indexed by a global counter; if the byte is 255 it resets the counter and returns.
- `blt_copy_fixed_chip_block`: Waits for the blitter to become idle, saves all registers on the stack, then configures the blitter with zero modulo values, a control word ORed with a global value, source pointer an address and destination pointer an address in chip memory, and a size of 624 words before restoring registers and returning.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels_periodically`: Increments a global frame counter and, when it reaches 5, resets it and updates four Amiga audio channel length registers (AUD0LCH through AUD3LCH) if their associated flag bytes equal 1.
- `dispatch_input_command_handler`: Reads the low nibble of byte at offset 2 of the structure in a6 to select a command type.
- `update_amiga_audio_channels`: Compares the channel pointer in a6 against four known addresses to return an appropriate pointer, then sets up four audio channels by reading sample-rate bytes from a pattern table indexed by a global counter and offset, calling a helper routine for each channel with its DMA base address.
- `load_audio_channel_from_table`: Copies a long from a source buffer into a channel structure, then uses the high nibble of a control byte to select a 30-byte table entry and copies its fields into the channel.
- `frag_btst_bne_move_movea_adda_rts`: Short code fragment that tests bit 14 of a fixed memory address, then branches if the last result was not zero, then copies 1024 to a fixed memory address, then copies a fixed memory address to a0, then adds 704 to a0, then copies a0 to a fixed memory address, then copies 0 to a fixed memory address, then copies an address to a fixed memory address, then copies 14358 to a fixed memory address, then returns.
- `invoke_processor_on_four_tables`: Calls another routine four times in sequence, each time loading a different base address into a0 and setting d2 to a decreasing constant (4, 3, 2, 1).
- `process_linked_list_entries`: Iterates a linked list of 8-byte entries pointed to by a0, reading a byte at offset 1 and a flag bit at offset 3 of each entry, combining them with the running value in d2 to produce an index; if the index exceeds 447 it wraps to 107.
