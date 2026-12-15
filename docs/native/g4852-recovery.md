# Game 4852 (Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h ACU - Phantasie][docs]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04852). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4665680 top-level bytes in 19 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 65 of 65 named (0 author symbols), 65 of 65 described (20 by rule, 31 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 222 of 222 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1031 of 1031 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 150227 |
| code | 8156 |
| data | 3655310 |
| padding | 2579 |
| unused | 849408 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| type | 2 | 117 | 2 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:x | 2 | 117 | 2 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:menu | 2 | 24 | 4 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:1 | 1 | 216 | 5 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:4 | 7 | 230 | 17 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 88 | 3 |
| Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:1#unpacked | 5 | 229 | 12 |
| unit:u4#packproof-None#unpacked | 3 | 1420 | 19 |

## Cases handled

- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: custom-format (non-DOS) disk, 1721 non-empty blocks: matched against track-loaded segments
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: custom-format (non-DOS) disk, 1718 non-empty blocks: matched against track-loaded segments
- space ace (1990)(readysoft)(disk 4 of 5)(3)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr QTX].adf: custom-format (non-DOS) disk, 1724 non-empty blocks: matched against track-loaded segments
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: custom-format (non-DOS) disk, 1719 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 33 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h ACU - Phantasie][docs]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:1: crunched executable decrunched by XFDMaster (Titanics Cruncher 1.1 (xfd), 15100 -> 16504 bytes), 8 of 9 windows confirmed in reference RAM: recovered as a hunk executable
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h ACU - Phantasie][docs]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:4: Imploder (xfd) stream found by ancient scan (76696 -> 159632 bytes) but only 0 of 63 sampled windows are in reference RAM: not used
- u4#packproof-None: code lead from fmtread (159632 bytes, hunk exe), 0 of 63 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 2-1085 (bytes 1024-556032) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.94)
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 1087-1469 (bytes 556544-752640) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.09)
- space ace (1990)(readysoft)(disk 2 of 5)(1)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 2 of 5)(1)[cr QTX].adf: blocks 1472-1725 (bytes 753664-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.80)
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 2-115 (bytes 1024-59392) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.78)
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 117-1015 (bytes 59904-520192) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.86)
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 1019-1497 (bytes 521728-766976) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.95)
- space ace (1990)(readysoft)(disk 3 of 5)(2)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 3 of 5)(2)[cr QTX].adf: blocks 1500-1725 (bytes 768000-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.65)
- space ace (1990)(readysoft)(disk 4 of 5)(3)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 4 of 5)(3)[cr QTX].adf: blocks 2-1725 (bytes 1024-883712) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.72)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 2-553 (bytes 1024-283648) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.67)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 556-1542 (bytes 284672-790016) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.94)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 1544-1559 (bytes 790528-798720) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.09)
- space ace (1990)(readysoft)(disk 5 of 5)(4)[cr qtx]/Space Ace (1990)(ReadySoft)(Disk 5 of 5)(4)[cr QTX].adf: blocks 1562-1725 (bytes 799744-883712) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.64)
- Space Ace (1990)(ReadySoft)(Boot & 5)[cr QTX][h ACU - Phantasie][docs]/Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:4: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:x

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value stored at an index computed from each entry's second field.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:menu

- `frag_jsr_beq_movea_move_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a6, then copies a fixed memory address to d1, then copies 140 to d2, then copies a fixed memory address to d3, then calls another routine (2 times in a row), then returns.
- `frag_movea_lea_jsr_move_tst_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then tests d0, then returns.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_output`: Wrapper that calls the dos library function Output and returns its result to the caller.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:1

- `initialize_game_memory`: Opens dos.library, allocates chip memory for game structures, reads a packed data table via a helper routine, then iterates over entries allocating chip memory regions and storing chunk sizes at their headers.
- `frag_movem_move_jsr_movea_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies a location in the code to d2, then copies 5120 to d3, then calls another routine, then restores saved registers from the stack, then copies a location in the code to a0, then returns.
- `decode_run_length_bytes`: Decodes run-length-encoded data from a source buffer into the output buffer pointed to by a1, using a bit-reading helper that returns values in d2.
- `frag_moveq_lsl_bne_bsr_roxl_dbra_rts`: Short code fragment that loads 0 into d2, then shifts d0 left by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_move_cmpa_bne_bsr_roxl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares a0 with a location in the code, then branches if the last result was not zero, then calls another routine, then copies 16 to the condition codes, then rotates d0 left through the extend flag by 1, then returns.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:4

- `initialize_and_free_memory`: The routine serves as the program entry point.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `iterate_callback_three_times_accumulating`: Loops up to three times, each iteration calling a function pointer in a4 to advance through records, then calls a local helper whose sign determines whether to continue or skip ahead; increments a counter and exits when it reaches 3.
- `accumulate_values_through_callback`: Doubles d0 and branches on its sign; if negative it reads two values via a helper routine, stores one in d6, calls a function pointer in a4, then loops reading offsets from the helper and adding the value of a1 into longword entries of a table at a3 indexed by those offsets.
- `frag_beq_movea_bsr_bra`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_cmpa_beq_move_subq_bne_rts`: Short code fragment that compares a2 with a6, then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to the memory at a1 (advancing a1) (4 times in a row), then subtracts 2 from d0, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d0, then returns.
- `decode_bitpacked_run_block`: Decodes a block of bit-packed run-length data from the backward-reading compressed stream in a0 into the output buffer pointed to by a2.
- `frag_moveq_add_bne_move_addx_dbra_addq`: Short code fragment that loads 2 into d7, then adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d0 and the extend flag to d0, then loops back while counting down d7, then adds 6 to d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_bitpacked_command_stream`: Reads variable-length bit-packed tokens from the compressed stream pointed to by a0, decoding shift counts via repeated add/branch pairs with inline byte fetches, then uses a lookup table indexed by a counter in d7 to select decoded values into d6.
- `frag_add_bne_move_addx_bra`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_run_copy_to_buffer_2`: Reads a length byte from the stream in a0, shifts d1 left that many times (loading additional bytes from a0 as needed) to compute a run length, then loops copying bytes from a source pointer into the buffer at a3 while decrementing a counter in d5 and wrapping the source pointer within bounds relative to a2.
- `decode_run_copy_to_buffer`: Reads a length byte from the stream in a0, shifts d1 left that many times (loading additional bytes from a0 as needed) to compute a run length, then adds it to an offset loaded via a PC-relative table indexed by d3 and wraps the result within bounds using a stride value.
- `frag_move_movem_bra`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then returns.
- `load_three_file_records_sequentially`: Calls a helper routine three times in sequence, each time passing a different filename pointer in a2 along with five parameter values in d3 through d7, to load three separate data records from disk.
- `validate_and_load_dos_library`: Allocates 1024 bytes of chip memory, opens dos.library, and reads the first 1024 bytes from a given file into that buffer.

### Space Ace (1990)(ReadySoft)(Disk 1 of 5)(Boot & 5)[cr QTX][h ACU - Phantasie][docs].adf:1#unpacked

- `frag_jsr_moveq_rts_2`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then returns.
- `load_three_file_records_sequentially_2`: Performs the same three sequential helper calls as another routine, loading three records by passing distinct filename pointers and parameter sets in registers d3 through d7 to a shared file-loading subroutine.
- `validate_and_load_dos_library_copy`: Allocates 1024 bytes of chip memory, opens dos.library, and reads the first 1024 bytes from a given file into that buffer.
- `install_trapdoor_handler_and_boot`: Writes a trapdoor vector to absolute address zero, checks the Amiga OS version byte at offset 530 of the system base to choose between two trapdoor values, opens dos.library, reads a file into a buffer, and writes a 78-byte string from that buffer.
- `frag_move_subq_bne_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `decode_literal_or_copy_token`: Reads 2 bits via the bit reader into d2; if less than 2 it exits, if equal to 3 it jumps elsewhere, otherwise reads 8 more bits.
- `frag_moveq_bra_4`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `read_bits_select_and_read`: Reads 2 bits via the bit reader into d2, then branches: if less than 2 it exits, if equal to 3 it jumps elsewhere, otherwise it reads 8 more bits into d2, stores that value in d3, sets d1 to 12 and branches onward.
- `copy_decompressed_block_and_check_bounds`: Copies 9 plus a byte-count worth of bytes from a source offset relative to a2 into the buffer at a2 using a backward-counting loop, then stores a0 into the COLOR00 hardware register, compares the updated pointer against an end address in a1, and either branches back or jumps to chip ROM at address 60000 if a flag is zero.
- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### unit:u4#packproof-None#unpacked

- `program_entry_initialize_and_run`: Loads the exec base from absolute offset 4, calls two exec functions via negative offsets from the library vector table, then calls several subroutines including display list setup, audio initialization, a blit routine, and coprocessor initialization.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `build_display_list_buffer`: Writes an Amiga display list into a buffer pointed to by a0, emitting move instructions for three sprite positions at offsets 228, 236, and 244 from source data tables, then copies word entries from global variables into the buffer at sequential offsets.
- `frag_move_and_asr_cmp_bne_jsr_eori_bsr`: Short code fragment that copies a fixed memory address to d1, then masks d1 with an address, then shifts d1 right by 8, then compares d1 with 284, then branches if the last result was not zero, then calls another routine, then exclusive-ors 2 into a fixed memory address, then calls another routine (2 times in a row), then jumps to another point in the code.
- `update_scroll_and_blit_sprites`: Checks whether a global scroll offset equals 3520, negates it if so, adjusts related offsets, then writes updated sprite position words into a display list buffer at offsets 228, 236, and 244.
- `frag_addq_cmpi_bmi_move_rts_bsr_bra`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 86472, then branches if the last result was negative, then copies 84938 to a fixed memory address, then returns, then calls another routine, then jumps to another point in the code.
- `write_sprite_display_list_entries`: Checks a global flag against a sentinel value and branches away if equal; otherwise writes three sets of sprite display-list entries at offsets 228, 236, and 244 in the buffer pointed to by a global pointer, each set containing position words derived from a fixed chip-memory address.
- `reset_sprite_display_positions`: Writes three sprite position entries into the display list buffer at offsets 228, 236, and 244 using fixed source addresses from chip memory.
- `advance_sprite_frame_counters`: Reads two structures via global pointers, decrements and wraps their low-nibble frame counters modulo 16, and when each counter reaches zero calls a scroll-offset routine with a fixed offset value followed by a blit routine.
- `advance_sprite_scroll_offset`: Increments a global word counter by 2, and when it reaches 40 resets it to zero, clears bit 7 of a byte at offset 2 of a structure pointed to by a global pointer, sets another global word to 7, and writes three fixed sprite addresses into the display list buffer.
- `blit_three_sprite_layers`: Performs three blit operations by adding a base offset from d7 to fixed chip memory addresses, calling the blitter wait routine before each one.
- `animate_and_blit_sprite_frames`: Reads a sprite descriptor pointer from a table indexed by d7, checks a frame count at offset 10, then computes a source address from two words in the descriptor multiplied by constants and adds a sub-frame offset.
- `initialize_coprocessor_and_display`: Sets Amiga custom chip display registers including DIWSTRT, DIWSTOP, DDFSTRT, DDFSTOP, and DMACON to enable DMA. It opens the graphics.library via an exec library call, copies the coprocessor start address from offset 38 of the library response into BPLCON0 at offset 128 of the custom registers, then closes the library and clears COPJMP1 and sets DMACON to a final value.
- `initialize_audio_volumes_and_reset`: Scans a table of 127 bytes looking for the largest value, then builds a pointer into a data area using that maximum scaled by 256 and 4 plus a base offset.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_frame_and_render_channels`: Saves registers, increments a global frame counter, and compares it to a limit; if below the limit it calls an input-processing routine for each of four channel structures at offsets a fixed address through a fixed address.
- `setup_audio_and_display_lists`: Reads a descriptor pointer from a table indexed by a counter in d1, extracts channel indices from its flags, loads audio sample pointers and lengths from a data table using those indices, writes DMA audio length registers at a fixed address and beyond, then copies four sets of display-list sprite position and control words into the chip-memory display list at offsets 160, 176, 192, and 208.
- `process_input_scroll_position`: Reads a 16-bit value from the address in a6, masks it to 12 bits, stores it at offset 24, and compares it with the current position at offset 16.
- `dispatch_input_command`: Reads a command code from the low nibble of offset 2 in the structure pointed by a6 and dispatches to handlers for scroll, cursor movement with bounds clamping at 113 and 856, CIAA_PRA fire-button toggling, and counter updates stored to globals.
