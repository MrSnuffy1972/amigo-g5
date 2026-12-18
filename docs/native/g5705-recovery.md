# Game 5705 (Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05705). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906184 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 25 of 25 named (0 author symbols), 25 of 25 described (4 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 709 of 709 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 812 of 812 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 10954 |
| code | 3200 |
| data | 583752 |
| padding | 54 |
| unused | 308224 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf:bootblock | 1 | 63 | 2 |
| logged disk load from Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 660 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 73 | 3 |

## Cases handled

- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: custom-format (non-DOS) disk, 1156 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 378 of the 731 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is Kickstart's handler, which the harness does not have (the real machine Alerts);)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: the boot block reads 9216 bytes from disk offset 17408 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 120941 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120941 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 571 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 73 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 branch displacement
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: 1 logged loads cover 9216 bytes of the image
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 2-33 (bytes 1024-17408) outside the filesystem hold data, not code (opcode density 0.042, entropy 4.42)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 88-118 (bytes 45056-60928) outside the filesystem hold data, not code (opcode density 0.003, entropy 2.71)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 120-651 (bytes 61440-333824) outside the filesystem hold data, not code (opcode density 0.039, entropy 6.03)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 660-1079 (bytes 337920-552960) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.90)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 1210-1210 (bytes 619520-620032) outside the filesystem hold data, not code (opcode density 0.023, entropy 0.49)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 1212-1213 (bytes 620544-621568) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.66)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 1298-1302 (bytes 664576-667136) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.18)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 1309-1320 (bytes 670208-676352) outside the filesystem hold data, not code (opcode density 0.002, entropy 2.23)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 1650-1683 (bytes 844800-862208) outside the filesystem hold data, not code (opcode density 0.021, entropy 5.19)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 1693-1711 (bytes 866816-876544) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.49)
- Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN]/Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf: blocks 1750-1751 (bytes 896000-897024) outside the filesystem hold data, not code (opcode density 0.014, entropy 1.07)
- 1 packed track region(s), 24576 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Prince of Persia v1.0 (1991)(Domark)(GB)[cr Angels][h Spaikers][t +3 FSN].adf:bootblock

- `boot_load_chip_setup_and_jump`: Calls the library routine at offset -456 twice: first with command 2 to load from address 98304, length 9216, value 17408; then with command 9 and length 0.
- `initialize_display_and_byte_swap_memory`: Calls the library routine at offset -456 three times to configure display parameters: first sets command 2 with a source address from register a4, length 1024, and value 59904; then command 2 with address an address, length 1024, and zero; finally command 9 with length 0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `submit_two_disk_i_o_requests`: Fills an IORequest structure pointed to by a1 with command 2, address an address, sector count 57344, and another field set to an address, stores the pointer in a global variable, then calls exec.DoIO followed by a jump to the handler at absolute address an address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_bsr_movea_lea_jsr_moveq_jmp`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies a fixed memory address to a6, then loads the address of a location in the code into a1, then calls another routine, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then jumps to another point in the code.
- `open_graphics_library_and_set_copper`: Disables DMA and interrupts, opens graphics.library via exec, stores the base pointer, writes its copper list pointer to COP1LCH and restores DMA and interrupts.
- `open_graphics_library_and_set_copper_2`: Disables DMA and interrupts, opens graphics.library via exec.OldOpenLibrary and stores the returned pointer in a global variable, returning if it is null.
- `frag_addi_cmpi_beq_rts_bsr_move`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was zero, then returns, then calls another routine, then copies 0 to a fixed memory address, then returns.
- `frag_move_subi_bne_rts`: Short code fragment that copies 4095 to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_move_swap_bsr_rts`: Short code fragment that copies an address to d0, then copies d0 to a fixed memory address, then swaps the halves of d0, then copies d0 to a fixed memory address, then calls another routine, then returns.
- `cycle_counter_process_typed_byte`: Calls two subroutines, increments a global counter modulo 8, and on reaching 8 resets it and advances a second index to read a byte from a table at offset 37520.
- `frag_move_rts`: Short code fragment that copies 63984 to a fixed memory address, then copies 0 to a fixed memory address (3 times in a row), then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 4 to a fixed memory address (2 times in a row), then copies 530 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 63984 to a fixed memory address, then copies 0 to a fixed memory address, then copies 65535 to a fixed memory address, then copies 4095 to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then copies 8724 to a fixed memory address, then returns.
- `copy_eight_forty_byte_records`: Multiplies d0 by 1, adds the result to absolute address an address to form a source pointer, sets a destination pointer to absolute address an address, then loops 8 times copying one byte from source to destination and advancing both pointers by 40 bytes each iteration.
- `build_sprite_descriptor_table`: Fills a table with entries of sprite number, byte, next number and zero, then appends a four-byte pointer looked up from a byte-indexed table, looping until the counter reaches the limit.
- `frag_move_lea_add_adda_dbra_rts`: Short code fragment that copies 131 to d0, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then copies the memory at a1 to d1, then copies the memory at a2 (advancing a2) to d2, then adds d2 to d1, then copies d1 to the memory at a1, then adds 8 to a1, then loops back while counting down d0, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_clr_move_bclr_rts`: Short code fragment that clears a fixed memory address (5 times in a row), then copies 15 to a fixed memory address, then clears bit 1 of a fixed memory address, then returns.
- `initialize_audio_channels`: Initializes four audio channel structures by copying pattern data from chip RAM into a local table, computing per-channel offsets, setting up hardware register pointers for each of the four DMA audio channels (clearing lengths and periods, setting initial length to 256), reading event bytes from pattern headers to populate command stream pointers and volume parameters, then enabling DMA and interrupt requests.
- `update_channel_sequence`: Reads the next event byte from a per-channel pattern stream pointed to by a pointer at offset 34 of the structure in a0, advancing the pattern pointer by two bytes each call.
- `parse_command_stream`: Reads a byte stream to update internal state, manipulate a global bitmask, and control pointers based on encoded commands.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (btst.l, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a4, so the target is only known at run time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decode_bitstream_to_custom_colors`: Reads bits one at a time from a 32-bit word loaded from a table via a bit-refill helper, using them to select between two decoding modes: in one mode it copies bytes backward from a source buffer into the custom color register area, and in the other it assembles new 8-bit values by shifting in bits from the stream.
- `xor_random_and_shift_register`: Pops a 32-bit value from the stack pointed to by a0, XORs it with a global variable at the custom color register base address, stores the result back, then performs a rotate-right-through-extend by one bit on the original value (with the extend flag set by clearing the CCR) and returns.
- `extract_bit_field_from_value`: Takes a count in d1 and a source value in d0, then loops that many times shifting d0 right by one bit each iteration.
