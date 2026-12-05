# Game 3989 (imagems (1990)(brainwave entertainment)[cr trsi]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03989). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1027876 top-level bytes in 125 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 16 of 16 units identical (bytes and relocations), 21 raw-word lines |
| Functions named and described | pass, 319 of 319 named (0 author symbols), 319 of 319 described (90 by rule, 218 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2187 of 2187 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9360 of 9374 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 429046 |
| code | 24006 |
| data | 411812 |
| padding | 29892 |
| unused | 133120 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Intro | 7 | 250 | 17 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS | 5 | 252 | 6 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Finale | 7 | 250 | 17 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Game | 7 | 250 | 17 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Song | 2 | 335 | 14 |
| Disk-Validator | 1 | 386 | 1 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Start | 2 | 267 | 8 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Menue | 7 | 250 | 5 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 567 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 232 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1102 | 43 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Finale#unpacked | 3 | 475 | 17 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Start#unpacked | 1 | 562 | 14 |
| Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Menue#unpacked | 3 | 1044 | 50 |
| unit:u0#packproof-None#unpacked | 3 | 3142 | 75 |

## Cases handled

- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 457 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 185 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 529 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- imagems (1990)(brainwave entertainment)[cr trsi]/Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Intro: Imploder (xfd) stream found by ancient scan (36200 -> 113892 bytes) but only 0 of 38 sampled windows are in reference RAM: not used
- imagems (1990)(brainwave entertainment)[cr trsi]/Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS: Imploder (xfd) stream found by ancient scan (2304 -> 9532 bytes) but only 2 of 5 sampled windows are in reference RAM: not used
- imagems (1990)(brainwave entertainment)[cr trsi]/Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Finale: crunched executable decrunched by XFDMaster (Imploder (xfd), 42544 -> 79552 bytes), 18 of 33 windows confirmed in reference RAM: recovered as a hunk executable
- imagems (1990)(brainwave entertainment)[cr trsi]/Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Game: Imploder (xfd) stream found by ancient scan (139556 -> 240684 bytes) but only 0 of 100 sampled windows are in reference RAM: not used
- imagems (1990)(brainwave entertainment)[cr trsi]/Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Start: crunched executable decrunched by XFDMaster (PowerPacker 4.0 (xfd), 10744 -> 141848 bytes), 3 of 4 windows confirmed in reference RAM: recovered as a hunk executable
- imagems (1990)(brainwave entertainment)[cr trsi]/Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Menue: crunched executable decrunched by XFDMaster (Imploder (xfd), 48984 -> 83888 bytes), 34 of 36 windows confirmed in reference RAM: recovered as a hunk executable
- u0#packproof-None: code lead from fmtread (113892 bytes, hunk exe), 0 of 38 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate
- imagems (1990)(brainwave entertainment)[cr trsi]/Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Intro: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- imagems (1990)(brainwave entertainment)[cr trsi]/Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Finale: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- imagems (1990)(brainwave entertainment)[cr trsi]/Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Menue: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Intro

## Copy protection found

- none found

## Functions


### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Intro

- `run_hdinstall_entry`: Program entry for the HDinstall tool.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `initialize_and_flush_cache`: Initializes registers d5 and d6 to zero and one, then makes three sequential calls through a function pointer in a4 while advancing a data pointer by a fixed offset.
- `accumulate_values_via_callback_loop`: Tests the sign of d0 to branch; when negative it calls another routine to get a count into d1, then loops that many times calling a routine pointed to by a4 and accumulating results from repeated calls into an index in d2, adding the value returned in a1 into a longword at offset d3+d2 in the structure pointed to by a3.
- `frag_beq_movea_bsr_bra`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_cmpa_beq_move_subq_bne_rts`: Short code fragment that compares a2 with a6, then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to the memory at a1 (advancing a1) (4 times in a row), then subtracts 2 from d0, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d0, then returns.
- `decode_run_length_compressed_block`: Decodes one block of run-length compressed data by reading a table entry containing a literal count, an offset shift value, and a match length, then copying literal bytes backward from the source buffer pointed to by a0 into the destination buffer pointed to by a3.
- `frag_moveq_add_bne_move_addx_dbra_addq`: Short code fragment that loads 2 into d7, then adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d0 and the extend flag to d0, then loops back while counting down d7, then adds 6 to d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_bitstream_command_header`: Reads variable-length bit tokens from a backward-streaming compressed buffer pointed to by a0, shifting bits into d1 with carry extension.
- `frag_add_bne_move_addx_bra`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_run_length_compressed_data`: Decodes run-length encoded data from a compressed stream pointed to by a0, reading variable-length tokens that shift through d1 with carry to build multi-byte offsets and lengths.
- `decompresses_run_length_encoded_data`: Reads variable-length tokens from a compressed stream pointed to by a0, decoding a multi-byte offset (shifted left through d1 with carry) and a repeat count into a5.
- `frag_move_movem_bra`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS

- `init_and_check_pattern`: Invokes several routines and loops three times, then clears a memory location and, when a value matches a specific pattern, stores it and zeroes a global variable.
- `frag_move_lea_movea_adda_dbra_addq_rts_2`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `decompress_and_apply_deltas`: Loops twice, calling a function pointer in a4 to advance through compressed data, then reads control bytes via another routine to determine whether to decompress run-length data or apply 32-bit delta additions into the destination buffer pointed to by a3.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `decompress_run_length_data`: Decompresses run-length encoded data from the source buffer pointed to by a0 into the destination buffer pointed to by a3, reading control bytes from a table referenced via a4 to determine literal copy counts and offset-distance pairs for back-references.
- `frag_sub_ori_move_movem_bra`: Short code fragment that subtracts d0 from d0, then merges 171 into d0, then copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Finale

- `run_hdinstall_entry_2`: Program entry for the HDinstall tool.
- `frag_move_lea_movea_adda_dbra_addq_rts_3`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `clear_processor_cache_after_loading`: Calls through a function pointer in a4 three times, adjusting pointers and counters between calls, then branches based on the sign of the result from a subroutine.
- `accumulate_values_via_callback`: Tests whether a value in d0 is negative; if so, it calls a helper routine to get a count into d1, then for each iteration calls another helper for a word offset into d6, invokes a function pointer in a4, and accumulates results by adding values returned from the helper into d2 as an index while adding data from a1 into a long at that index within the structure pointed to by a3.
- `frag_beq_movea_bsr_bra_2`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_cmpa_beq_move_subq_bne_rts_2`: Short code fragment that compares a2 with a6, then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to the memory at a1 (advancing a1) (4 times in a row), then subtracts 2 from d0, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d0, then returns.
- `decode_backward_compressed_block`: Decodes one block by reading a 16-bit literal count, an offset value, and a length value from a table at the end of the routine's code.
- `read_variable_width_token`: Reads a variable-width bit token from the backward-streaming compressed buffer pointed to by a0, looping 3 times to shift in bits with carry extension into d1 and d0.
- `frag_moveq_bra_4`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_bitstream_token_header`: Reads variable-length bit tokens from a backward-streaming compressed buffer pointed to by a0, shifting bits into d1 with carry extension.
- `frag_add_bne_move_addx_bra_2`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_arithmetic_compressed_tokens`: Reads variable-length tokens from a compressed stream pointed to by a0, decoding multi-byte offsets shifted left through d1 with carry into d2 and d3, then uses those values as indices into a lookup table and as run lengths to copy bytes backward from a source buffer in a2 to a destination buffer in a3, performing LZ-style back-reference decompression.
- `decode_run_length_compressed_block_2`: Decodes one block of run-length compressed data by reading a table entry containing a literal count, an offset shift value, and a match length.
- `frag_move_movem_bra_2`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Game

- `run_hdinstall_entry_3`: Program entry for the HDinstall tool.
- `frag_move_lea_movea_adda_dbra_addq_rts_4`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `initialize_and_flush_cache_2`: Initializes registers d5 and d6 to zero and one, then makes three sequential calls through a function pointer in a4 while adjusting the data pointer in a1 by a fixed offset.
- `accumulate_values_into_table`: Doubles a value in d0 and branches on sign; if negative, reads a count into d1 and a width into d6, then loops that many times reading an offset via a helper call and adding the value from a1 into a longword at a3 plus that offset.
- `frag_beq_movea_bsr_bra_3`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_cmpa_beq_move_subq_bne_rts_3`: Short code fragment that compares a2 with a6, then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to the memory at a1 (advancing a1) (4 times in a row), then subtracts 2 from d0, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d0, then returns.
- `decode_bitstream_run_length_block`: Decodes one run-length block by reading a 16-bit literal count, an offset accumulator, and a length field from a table at a4, then copying that many bytes backward from the compressed stream in a0 to the output buffer pointed to by a3.
- `shift_bits_into_d0_loop`: Loops three times, each iteration shifting two bytes backward from the buffer in a0 into d1 and then shifting d1 into d0 with carry extension.
- `frag_moveq_bra_7`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_8`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_9`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_bitstream_token_header_2`: Reads variable-length tokens from a backward-streaming bit buffer pointed to by a0, shifting bits into d1 with carry, and selects values from a lookup table indexed by counter d7 (incremented by 4) into d6.
- `frag_add_bne_move_addx_bra_3`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_huffman_compressed_block`: Decodes a Huffman-compressed data block by reading variable-length bit tokens from a compressed stream pointed to by a0, using a lookup table indexed by code length to determine token type.
- `decode_run_length_compressed_block_3`: Decodes one block of run-length compressed data by reading a table entry containing a literal count, an offset shift value, and a match length, then expanding literals and back-references into a circular output buffer.
- `frag_move_movem_bra_3`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Song

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `initialize_music_from_interrupt`: Checks a global flag and if set, verifies that a music player structure at offset 4 has not already been initialized; if uninitialized, sets that flag to 1, writes four word values (3, 3, 3, 6) into the pattern data area of a second global structure, then calls two subroutines to initialize audio channels and process the pattern.
- `poll_audio_channel_status`: Saves registers, loads a global pointer and tests the signed byte at offset 5; if non-negative it calls another routine to load audio hardware registers, then loops up to ten times polling the byte at offset 6 of the custom chip area until it changes, and finally calls another routine before restoring registers and returning zero.
- `store_channel_and_set_cia_bit`: Stores a1 into a global variable, calls another routine, tests the byte at offset 4 of the returned pointer and stores its sign as minus-one or zero into a global flag; if not negative, writes four word values (4, 4, 4, 7) at offsets 24 through 30 of the structure in a6.
- `rebase_structure_pointers_in_place`: Loads a global base address into a6 and adds it to five consecutive longword fields at offsets 0 through 16 of the structure, then stores another global value at offset 20.
- `initialize_music_channels_from_pattern`: Sets bit 1 of the CIAA port register, then loads pointers from offsets 0, 4, 8, and 12 of the structure in a6 into registers a1 and calls another routine four times with different pattern data tables in a0 to initialize each channel.
- `initialize_note_entry_from_source`: Stores a source pointer into offset 0 of the destination structure in a0, then reads a word from a4 and uses it scaled by four as an index into the source to locate a sub-entry.
- `disable_audio_dma_and_flag_entries`: Writes the value fifteen to the DMACON register at offset 150 of the custom chip base, enabling DMA channels.
- `load_audio_hardware_registers_for`: Loads the Amiga custom chip base into a5, then loops four times over channel structures from a global pointer table.
- `process_music_channel_event`: Processes one music event for a channel by reading command bytes from the pattern data stream pointed to by offset 12 of the channel structure in a0.
- `queue_audio_channel_samples`: Loops over four entries in a table of pointers, and for each entry whose length field at offset 20 is nonzero, copies that length as a longword, the period from offset 28, the volume from offset 24, and the repeat count from offset 26 into consecutive 16-byte slots starting at offset 160 of the custom chip audio registers (AUD0LCH through AUD3LCH), then clears the source length field to zero.

### Disk-Validator

- `initialize_disk_validator_state`: Initializes disk validator state by writing a character digit into a display buffer, resetting several counters and flags in a global structure (including clearing fields at offsets 760, 764, 768, and 776), then iterates over a table to set entries to -1 and compute shift amounts and masks based on bit positions.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Start

- `load_hunk_relocations_and_data`: Parses Amiga hunk headers (types 1004, 1002, 1003) from a loaded executable image in memory, allocating chip or fast memory for each data hunk via AllocMem, copying longword data into the allocated blocks, and applying relocation entries by adding base addresses to target offsets.
- `free_memory_and_close_library`: Computes a size from the stack and calls a library function at offset -210 to free memory, then stores a pointer value into a global variable if it is zero.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decompress_byte_stream_to_buffer`: Pops a length byte from the stack pointed to by a0 and reads compressed data via subroutine calls; it decodes literal bytes or back-references into a buffer in a3, writing decoded bytes downward from a computed start position until the buffer pointer reaches or passes the original boundary, then returns.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `perform_multiword_bitwise_shift_right`: Shifts a multi-word value right by a count in d4 across d0 iterations.
- `read_hardware_register_trap`: Reads a 16-bit value from the hardware register at offset 2859 relative to a2 into d4, sets bits 3 and 4 in d2, executes a trap instruction, and ORs the result in d0 into d1.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Menue

- `initialize_program_entry_state`: Saves all registers, calls a helper routine three times to allocate or locate memory blocks, frees two of them via Exec FreeMem, clears a word on the stack, and conditionally swaps a pointer in a global table with a local address when a match is found.
- `frag_move_lea_movea_adda_dbra_addq_rts_5`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `process_menu_item_loop`: Iterates up to three times calling a helper routine through a4, reading values into registers d0 and d1.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `decompress_lz77_block`: Decompresses LZ77-compressed data into a circular output buffer.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `init_graphics_and_check_supervisor`: Saves all registers, loads a data table pointer into a5 and the custom chip base address into a6, then calls a subroutine to open graphics.library; if that call fails it restores registers and returns.
- `open_graphics_library_and_init_custom`: Calls exec.Forbid, checks the AttnFlags for a supervisor mode, opens the graphics.library by version 33, stores the library pointer and node into a structure in a5, then reads DMACONR and INTENAR to save current DMA and interrupt states.
- `restore_custom_registers_and_close`: Writes saved COP1LCH, COPJMP1, INTENA, and DMACON values from a global data block back to the custom chips, then calls the graphics.library close routine via a stored pointer.
- `reset_display_and_clear_buffer`: Clears a 30000-long buffer, sets up display list pointers and DMA control, then waits for vertical retrace before calling sub-routines to update sprites and coordinates.
- `copy_word_table_into_global_buffer`: Clears a long at offset 1834 of a global area, checks a signed index at offset 1668 and resets it to zero if negative, then increments the index by 4.
- `build_chipmunk_display_list`: Constructs multiple Amiga display list segments by writing coprocessor instruction pairs (load, move) with incrementing memory addresses into output buffers.
- `advance_lcg_seed_and_divide`: Takes a signed value in d0; if positive, it doubles a 32-bit seed stored at a global variable pointed to by a6, XORs the doubled value with a fixed constant when the result is negative or zero, stores the updated seed back, masks it to 16 bits, divides it unsigned by d0, and returns the quotient in the upper word and remainder in the lower word of d0.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `copy_character_bitmaps_to_buffer`: Checks two countdown timers in a global area; when both expire it resets one to 15, then reads 19 character codes from a source table, subtracts 32, looks up each in a font pointer table, and copies 15 bytes per row into a destination buffer at a fixed address using nested loops with stride 44 for the destination and 48 for the source.
- `initialize_structure_fields_from`: Tests bit 6 of a byte at offset 2 of the structure in a5; if clear it stores 24 at offsets 98 and 102, writes the long a fixed address at offset 64, places two fixed addresses (a fixed address and a fixed address) at offsets 84 and 76 respectively, and stores the word 16394 at offset 88.
- `update_sprite_positions_2`: Reads a delta value, decrements a countdown, and on zero loops 84 times adjusting pairs of sprite coordinates from a table with clamping to ranges around -1 to 336 and -1 to 256, then writes computed offsets into display structure fields via the a5 pointer.
- `rotate_coordinates_and_write_table`: Loads four values from a global variable area, rotates them among the same locations, then adds 704 to three of the rotated values and stores each result as two 16-bit words (low word at offset 2, high word at offset 6) into three consecutive 8-byte entries of a table starting at a PC-relative address.
- `frag_btst_bne_move_addi_rts`: Short code fragment that tests bit 14 of the memory at an offset from a5, then branches if the last result was not zero, then copies a location in the code to d0, then adds 704 to d0, then copies d0 to the memory at an offset from a5, then copies an address to the memory at an offset from a5, then copies 0 to the memory at an offset from a5, then copies 16406 to the memory at an offset from a5, then returns.
- `set_and_clear_bitfield_markers`: Loops four times reading coordinate pairs from a global structure, multiplying the second value by 40 to compute a byte offset into a bitfield at an absolute address, and setting the appropriate bit via a computed mask.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_run_main_loop`: Saves registers, calls a sequence of initialization subroutines (including opening libraries, allocating memory, and setting up interrupts), then enters a loop that repeatedly checks a global flag at offset 5 of a data structure; if the flag is set it queries for an event type, and when the result equals 4 it performs further setup including storing a pointer to a global variable and calling additional subroutines.
- `allocate_memory_and_install_interrupt`: Calls another routine with value 16 in d0 to allocate memory, stores the returned pointer into a global variable, computes an offset from that allocation, sets up fields in a local structure including a flag byte, calls through a computed function pointer, then installs an interrupt server at priority 5 via exec.AddIntServer.
- `disable_interrupt_and_remove_server`: Sets a byte to 255 in a global structure, calls the function at offset 6 of a pointer stored at offset 6 of that structure (exec.RemIntServer), then removes interrupt number 5 using a table entry as the interrupt node.
- `frag_lea_move_ori_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies the memory at an offset from a5 to d0, then merges 33280 into d0, then copies d0 to a fixed memory address, then copies 32767 to the memory at an offset from a5, then copies 33360 to the memory at an offset from a5, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 32767 to the memory at an offset from a5, then copies a location in the code to the memory at an offset from a5, then returns.
- `frag_movea_move_andi_beq_lea_jmp_rts`: Short code fragment that copies a fixed memory address to a6, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then branches if the last result was zero, then loads the address of a location in the code into a5, then jumps to another point in the code, then returns.
- `find_task_and_get_message`: Calls exec.FindTask with a null pointer to locate a task, then checks a longword at offset 172 of the returned task structure.
- `frag_lea_movea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then copies a fixed memory address to a6, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then loads 0 into d0, then returns, then loads 255 into d0, then returns.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_move_beq_movea_jmp_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at an offset from a0 to d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at a0 to d1, then copies a location in the code to a6, then jumps to another point in the code, then returns.
- `open_graphics_and_init_coppper`: Opens graphics.library via exec.OpenLibrary; if successful it copies the library's COPPER list pointer (offset 38) to custom chip register COP1LCH at offset 128 of the custom base, zeroes COPJMP1 at offset 136, and tail-jumps to exec.CloseLibrary.
- `open_intuition_and_find_function`: Opens intuition.library using a library name string stored in the data section and stores the returned base pointer into a global variable at offset 1024.
- `call_library_vector_252`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.
- `frag_movea_jsr_jmp`: Short code fragment that copies a location in the code to a6, then copies a location in the code to a0, then calls another routine, then copies a fixed memory address to a6, then copies a location in the code to a1, then jumps to another point in the code.
- `frag_lea_move_movea_jsr_tst_beq_moveq_r`: Short code fragment that loads the address of a location in the code into a0, then copies an indexed entry from a0 to d1, then copies a location in the code to a6, then calls another routine, then tests d0, then branches if the last result was zero, then loads 0 into d1, then returns, then loads 255 into d1, then returns.
- `call_library_vector_156`: Library stub: loads a library base from a global variable and calls the library function at offset minus 156 of that base, returning its result to the caller.
- `frag_move_movea_adda_addq_lea_jmp`: Short code fragment that copies a location in the code to d0, then copies d0 to a1, then adds a1 to a1 (2 times in a row), then adds 4 to a1, then loads the address of a location in the code into a0, then jumps to the address in a1.
- `allocate_memory_and_fill_pattern`: Calls a library function at offset -30 to allocate 1005 bytes (1005) of memory using a stored library base.
- `allocate_memory_and_fill_alternate`: Calls a library function at offset -30 to allocate 1006 bytes (1006) of memory using a library base from a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `free_memory_and_patch_jump_table`: Saves all registers, calls a helper routine three times to compute addresses, executes code at one computed address, frees two memory blocks via exec.FreeMem in a loop, then checks a global pointer for a specific tag value.
- `frag_move_lea_movea_adda_dbra_addq_rts_6`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `frag_move_bsr_movea_tst_bmi_bra`: Short code fragment that copies a0 to a fixed memory address, then calls another routine, then copies a location in the code to a0, then tests the memory at an offset from a0, then branches if the last result was negative, then jumps to another point in the code.
- `initialize_custom_and_load_coppper`: Reads INTENAR, ORs it with 49152, saves to a global, then sets INTENA to 32767 and DMACON to 1520.
- `dispatch_frame_by_state_value`: Reads a word from offset 182 of a global variable and dispatches through a series of comparisons against thresholds 36, 48, and 56 to select one of several action paths.
- `decrement_or_load_delay_counter`: Checks a global word counter; if it is negative it loads a new value from a table entry pointed to by a global pointer, advances that pointer by 2, and returns zero.
- `process_timed_animation_sequence`: Checks a countdown word at offset 10 of a structure in a6; if negative it loads five words from a data table into the structure, sets the countdown to 14 and clears a sub-counter.
- `frag_lea_move_addi_cmp_bgt_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a location in the code to d0, then adds 44 to d0, then compares d0 with 255, then branches if the comparison was greater, then copies d0 to the memory at a0, then copies d0 to the memory at an offset from a0, then adds 32 to a fixed memory address, then loads 0 into d0, then returns.
- `frag_move_subi_addi_cmpi_bne_moveq_rts`: Short code fragment that copies 255 to the memory at a0, then subtracts 256 from d0, then copies d0 to the memory at an offset from a0, then adds 32 to a fixed memory address, then compares a fixed memory address with 256, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `frag_lea_bsr_move_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then copies 100 to a fixed memory address, then calls another routine, then loads 255 into d0, then returns.
- `update_scroll_offset_table_and_decrement`: Reads a global word counter, multiplies it by 200, adds a base address, and stores the resulting address into five consecutive 8-byte entries in a table at a fixed location.
- `build_display_string_buffer`: Fills 16 bytes at a buffer with spaces (32), then counts non-zero bytes in a string at offset 408 of a global structure.
- `decrement_counter_and_reverse_direction`: Decrements a global word counter by one; when it reaches zero or below, reloads it with three, then adds a value from another routine's data table to a position variable at a fixed address.
- `update_scroll_blitter_state`: Decrements a global countdown; when zero, reads a 2-bit field from offset 12 of the structure in a5 to cycle an index through 0–4, computes a byte offset into two bitmap tables, and writes blitter control fields (color registers, source/destination pointers, dimensions) at offsets 64–100 for four rows each, then sets up a second pair of blitter entries from a different data table.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 4 into d0, then returns.
- `update_scroll_position_from_input`: Reads a value at offset 420 of a structure pointed to by a PC-relative address and stores it into a global variable, then calls two subroutines before checking a sign flag.
- `frag_cmp_blt_move_bra`: Short code fragment that compares d0 with 99, then branches if the comparison was less, then copies 99 to a fixed memory address, then jumps to another point in the code.
- `increment_word_with_wrap_check`: Reads a word at offset 12 of the structure in a5, masks it with 771, and branches away if the result is not 256.
- `frag_cmp_bne_lea_subq_bgt_move_bra`: Short code fragment that compares d1 with 1, then branches if the last result was not zero, then loads the address of a location in the code into a0, then subtracts 5 from the memory at a0, then branches if the comparison was greater, then copies 99 to the memory at a0, then jumps to another point in the code.
- `frag_cmp_bne_lea_addq_cmpi_ble_move_bra`: Short code fragment that compares d1 with 3, then branches if the last result was not zero, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then compares the memory at a0 with 99, then branches if the comparison was less or equal, then copies 1 to the memory at a0, then jumps to another point in the code.
- `decrement_counter_and_check_input`: Compares d1 against 768; if equal, decrements a word at a PC-relative address and resets it to 99 when it drops below zero.
- `render_name_list_entries`: Formats a global index into an entry of a table with 80-byte stride, then loops four times converting a long value to decimal digits and copying ten bytes from each 16-byte source record into a display buffer at offset 6.
- `frag_bsr_moveq_rts_2`: Short code fragment that calls another routine (2 times in a row), then loads 255 into d0, then returns.
- `handle_collision_response_actions`: Waits for a masked field at offset 4 of the structure in a5 to equal a specific value, then calls two sub-routines.
- `frag_tst_beq_move_subq_moveq_bsr_lea_br`: Short code fragment that tests d2, then branches if the last result was zero, then copies 32 to the memory just below a0 (moving a0 down), then subtracts 1 from d2, then loads 1 into d6, then calls another routine, then loads the address of a location in the code into a1, then loads 0 into d6, then calls another routine, then jumps to another point in the code.
- `frag_moveq_lea_bsr_subq_bra`: Short code fragment that loads 0 into d6, then loads the address of a location in the code into a1, then calls another routine, then loads the address of the memory at an offset from a0 into a1, then subtracts 1 from d2, then loads 0 into d6, then jumps to another point in the code.
- `initialize_blitter_for_sprite_rows`: Sets up the blitter control structure pointed to by a5 with color registers, dimensions, and source/destination addresses derived from two base tables offset by d1.
- `initialize_blitter_for_multi_row_objects`: Similar to the sprite row setup but reads a byte from a source list in a1, subtracts 31, and computes an offset into a tile table at cfa10 with a stride of 144 bytes per entry.
- `poll_cia_keyboard_serial_data`: Checks bit 3 of the CIAA interrupt control register; if set, reads the CIAA serial data register, inverts it, rotates left by one, and sets bit 6 of the CIAA control register A to start a transfer.
- `blit_rows_with_per_row_offset`: Waits for a masked field at offset 4 of the structure in a5 to transition through two specific values, then loops 15 times.
- `blit_rows_with_zero_offset`: Waits for a masked field at offset 4 of the structure in a5 to transition through two specific values, then loops 15 times.
- `step_bcd_digits_toward_target`: Reads a 16-bit BCD-encoded value from the address in a0 and compares each of its three digit fields (bits 0-3, 4-7, 8-11) against the corresponding field in d0.
- `copy_run_length_encoded_data`: Reads a count byte from the source in a0; if non-negative it copies that many literal bytes from the source to the destination at d4ab8, but if negative it fills that many bytes with a single repeated value.
- `init_struct_with_table_pointers`: Tests bit 6 of a status byte at offset 2 in the structure pointed to by a5 and returns immediately if it is set; otherwise stores the constant an address at offset 64, -1 at offset 68, zero at offset 100, two table addresses at offsets 80 and 84, and the value 65300 as a word at offset 88 of that structure.
- `process_token_list_entries`: Loops over a byte list pointed to by a0, storing a structure pointer in a6 that advances by 6 bytes each iteration.
- `frag_lea_btst_bne_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then copies an address to the memory at an offset from a5, then copies 0 to the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then copies 4628 to the memory at an offset from a5, then returns.
- `initialize_blitter_for_background_tiles`: Loops 16 times over rows of background data starting at d1ea0 with stride 480, checking a word at offset 4 of the structure in a5 masked by 1ff00 against 12c00.
- `frag_lea_tst_bne_bsr_addq_bge_rts`: Short code fragment that loads the address of a location in the code into a6, then tests the memory at an offset from a6, then branches if the last result was not zero, then calls another routine, then adds 6 to a6, then tests the memory at a6, then branches if the comparison was greater or equal, then returns.
- `init_sprite_frame_pointers`: Loads three base table pointers (one from a fixed address, two from fixed addresses adjusted by a relocation offset stored at the address in a6) and loops eight times over them.
- `initialize_blitter_for_single_row_objects`: Reads bytes from a source list in a0 until a zero terminator; for each byte it subtracts 31, computes a tile offset with stride 144 into the table at cfa10, and writes blitter registers including control value dfc, source pointers to the tile and bitmap tables, and bltlenh of 4610.
- `frag_adda_subq_ext_divu_swap_addi_move`: Short code fragment that adds d1 to a0, then subtracts 1 from d1, then sign-extends d0, then divides d0 by 10 (unsigned), then swaps the halves of d0, then adds 48 to d0, then copies d0 to the memory just below a0 (moving a0 down), then swaps the halves of d0, then loops back while counting down d1, then returns.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Finale#unpacked

- `run_finale_main_loop`: Checks that a word at offset 420 of the structure in a0 equals 99, stores the pointer to a global, then calls several initialization subroutines.
- `configure_custom_registers_and_coplist`: Reads the interrupt enable register, ORs it with bits 14 and 15, and stores the result into a global variable.
- `write_custom_register_pair`: Writes a 32-bit value from a global constant to offset 150 and another 32-bit value to offset 154 in the structure pointed to by a5, then overwrites those same offsets with two 16-bit values (a constant and a word from a global variable), and returns 8 in d0.
- `initialize_blitter_channel_registers`: Loops four times starting at a fixed memory address, writing a 16-bit pointer value to offset 2 and the upper 16 bits of an incremented source address to offset 6 within each 8-byte block.
- `decompress_run_length_encoded_data`: Reads a count byte from the source buffer in a0; if non-negative it copies that many literal bytes from source to destination in a1, and if negative it negates the count and fills that many copies of the next single byte.
- `copy_rows_with_saved_stride`: Reads a 16-bit stride word from the buffer in a0 into a global variable, then loops 15 times.
- `adjust_packed_nibbles_toward_target`: Extracts three 4-bit fields from a 16-bit value in d0 and compares each against the corresponding field of a 16-bit value stored at the pointer in a2.
- `decompress_data_and_configure_blitter`: Calls a decompression routine to expand 10240 bytes of run-length encoded data into a destination buffer, then configures two sets of blitter registers in the structure pointed to by a5.
- `frag_lea_move_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 51200 to d0, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 51200 to d0, then jumps to another point in the code.
- `setup_copper_list_for_channels`: Sets up two copper co-processor lists of 8 entries each for coprocessor channels.
- `decode_rle_block_data`: Decrements a word counter at offset 4 of the structure in a6, resetting it to 4 when zero and loading a source pointer from offset 0.
- `process_token_list_and_set_delay`: Loops over a byte list pointed to by a0, storing a structure pointer that advances by 6 bytes each iteration.
- `initialize_blitter_single_channel`: Tests bit 6 of the byte at offset 2 of the structure in a5, then writes a long constant to offset 64, clears a word at offset 102, stores a pointer to a global table at offset 84, and writes a word value to offset 88 of that structure.
- `initialize_blitter_sixteen_planes`: Loops 16 times over bitplane groups, testing a masked field at offset 4 of the structure in a5 against a constant and checking bit 6 at offset 2.
- `frag_lea_tst_bne_bsr_addq_bge_rts_2`: Short code fragment that loads the address of a location in the code into a6, then tests the memory at an offset from a6, then branches if the last result was not zero, then calls another routine, then adds 6 to a6, then tests the memory at a6, then branches if the comparison was greater or equal, then returns.
- `initialize_blitter_eight_planes`: Loops 8 times over bitplane groups, testing a masked field at offset 4 of the structure in a5 against a constant and checking bit 6 at offset 2.
- `initialize_blitter_from_token_stream`: Reads bytes from the buffer in a0 until a zero terminator is found.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Start#unpacked

- `initialize_program_entry_point`: Saves all data and address registers on the stack, loads a pointer into a5 and the custom chip base address into a6, then calls a chipset initialization routine.
- `open_graphics_library_init_chipset`: Calls exec.Forbid, checks the CPU attention flags for a supervisor mode entry via exec.Supervisor, then opens graphics.library with exec.OpenLibrary using flags 33.
- `close_graphics_library_restore_chipset`: Writes saved coprocessor and DMA/interrupt register values from a global structure to COP1LCH, COPJMP1, INTENA, and DMACON at the custom chip base.
- `initialize_start_screen_state`: Sets the custom interrupt-enable register to 16384, clears a large block of chip memory by writing longs in a loop of 30000 iterations, then stores coprocessor list and DMA control values into custom registers.
- `copy_font_data_to_buffer`: Clears a long at a global address, then checks a word index against zero; if negative it resets the index to zero.
- `build_chip_memory_maps`: Populates several chip-memory descriptor tables by writing pairs of 32-bit addresses (starting at two base values incremented by an address each iteration) along with control words, and for some entries appends pairs of register numbers from a fixed set and word values read from a source table.
- `generate_pseudorandom_divisor`: Takes a signed 16-bit divisor in d0; if positive it advances a 32-bit linear congruential generator stored at a local address by doubling and conditionally XOR-ing with a constant, then divides the low 16 bits by the divisor and returns quotient in the upper word and remainder in the lower word.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `copy_glyph_rows_to_buffer`: Checks two global word counters; when both are negative it resets one to 15, then reads a byte from a character index table, subtracts 32 to compute a glyph offset into a font table.
- `init_screen_structure_defaults`: Tests bit 6 of the status byte at offset 2 of the structure pointed to by a5 and returns early if set; otherwise stores 24 into two 16-bit fields at offsets 98 and 102, writes the constant an address into the 32-bit field at offset 64, saves two pointer addresses (from a fixed address and a fixed address) into fields at offsets 84 and 76, and stores 16394 into the 16-bit field at offset 88.
- `update_sprite_positions`: Reads a scroll offset from a table indexed by a global counter, then loops 84 times adjusting sprite X/Y positions from two coordinate tables using proportional correction based on the difference from target positions.
- `store_coordinates_and_write_table_entries`: Loads four words from a global variable area, stores the fourth into another global, saves the first three back, then adds 706 to each of the three values and writes them as two-word pairs (low word at offset 2, high word at offset 6) into three consecutive eight-byte entries of a table starting at a PC-relative address.
- `set_display_control_registers`: Tests bit 14 of the byte at offset 2 in the structure pointed to by a5 and branches back if set; otherwise stores a global value plus 706 into offset 84, writes an address to offset 64, zero to offset 102, and 16406 to offset 88 of the same structure.
- `update_bitmap_flags_and_clear_rows`: Loops four times setting individual bits in a global bitmap using coordinate pairs from a table (multiplying by 40 for row offset, shifting column right by 3 for byte index); then checks a state flag and either sets it to 1 or clears bits at two fixed offsets in the bitmap, adjusts two coordinate indices, and fills four rows of 20 bytes each with 255 across two separate memory regions.

### Imagems (1990)(Brainwave Entertainment)[cr TRSi].adf:IMAGEMS_Menue#unpacked

- `frag_move_bsr_movea_tst_bmi_bra_2`: Short code fragment that copies a0 to a fixed memory address, then calls another routine, then copies a location in the code to a0, then tests the memory at an offset from a0, then branches if the last result was negative, then jumps to another point in the code.
- `init_custom_and_cop_init`: Enables interrupts and DMA by writing to the custom interrupt-enable, interrupt-request, and DMA-control registers, then configures CIA-B port B with three sequential byte writes.
- `set_copper_registers_and_dispatch`: Writes two word values at offsets 150 and 154 of the structure in a5 to fixed display parameters, stores a long value through a pointer loaded from a global, then overwrites those same offsets with different values before returning.
- `frag_tst_bge_lea_adda_move_addq_moveq_r`: Short code fragment that tests a fixed memory address, then branches if the comparison was greater or equal, then loads the address of a location in the code into a0, then loads the address of the memory at an offset from a0 into a1, then adds the memory at a0 to a1, then copies the memory at a1 to a fixed memory address, then adds 2 to the memory at a0, then loads 0 into d0, then returns.
- `frag_subq_rts`: Short code fragment that subtracts 1 from a fixed memory address, then returns.
- `load_next_menu_display_entry`: Tests a countdown word at offset 10 of a structure in a6; if non-negative it branches away.
- `refresh_display_rows_on_countdown`: Decrements a counter at offset 12 of the structure in a6 and reloads it from offset 8 when exhausted.
- `store_counter_byte_at_two_offsets`: Loads a word from a global variable, adds 44 to it, compares against 255 and branches forward if greater; otherwise stores the low byte of that value at offset 0 and offset 4 of an absolute address, increments the global by 32, zeroes d0, and returns.
- `frag_move_subi_addi_cmpi_bne_moveq_rts_2`: Short code fragment that copies 255 to the memory at a0, then subtracts 256 from d0, then copies d0 to the memory at an offset from a0, then adds 32 to a fixed memory address, then compares a fixed memory address with 256, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `frag_lea_bsr_move_moveq_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then copies 100 to a fixed memory address, then calls another routine, then loads 255 into d0, then returns.
- `fill_display_list_with_addresses`: Reads a global counter, multiplies it by 200, adds a base address, then loops four times writing that address as a two-word pair into consecutive eight-byte entries of a table; computes a scroll value from 300 minus the counter shifted left by 8 and ORed with 193, storing it at offset 144 of the custom chip structure; if the counter is zero sets a byte to 1 in another global structure; finally decrements the counter.
- `frag_tst_beq_subq_bne_movea_bmi_bsr_mov`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies a location in the code to a0, then tests the memory at a0, then branches if the last result was negative, then calls another routine, then loads 0 into d0, then returns.
- `run_menu_main_loop`: Calls a routine with a pointer from a global, stores the result back, and sets a word to 400 before returning.
- `format_name_display_string`: Fills a 16-byte buffer with spaces, then measures the length of a name string stored at offset 408 of the structure in a6.
- `bounce_position_between_bounds`: Decrements a global countdown word and returns if still positive; otherwise resets it to 3, adds a velocity value from a global to a position variable, and if the result equals 3840 or 4010 negates the velocity and stores the new position back.
- `update_menu_selection_and_blits`: Decrements a global countdown timer at offset 1034 and returns if nonzero; otherwise reads joystick input from offset 12 of the structure in a5, cycling a menu index (0 to 4) stored at offset 1036 up or down with a 10-frame debounce delay.
- `build_name_entry_display_buffer`: Calls two setup routines with parameters for width 96 and height 12000 to configure display elements, then clears a byte at offset 408 of the global structure pointed to by a6.
- `validate_name_against_table_entries`: Calls two setup routines with fixed parameters (96 decimal width, 12000 decimal height), then iterates over a table of pointers indexed by d0.
- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a6, then jumps to another point in the code.
- `search_menu_entry_by_color_key`: Fills five bytes with space characters at a local buffer, then calls a text-rendering routine with color parameters.
- `initialize_high_score_display_entry`: Stores 1 into a word at offset 420 of the global structure pointed to by a6, calls a routine with a buffer pointer and parameter 2, then reads 3 bytes from offset 12 of that structure, subtracts 29 from each, and writes them into a local buffer.
- `initialize_single_score_display_entry`: Stores the incoming word value from d0 into a word at offset 420 of the global structure pointed to by a6, calls a routine with a buffer pointer and parameter 2, then calls two setup routines with width 160, height 16800, and 1 entry to configure the display layout before branching into the main menu loop.
- `frag_bsr_moveq_rts_3`: Short code fragment that calls another routine (2 times in a row), then loads 4 into d0, then returns.
- `adjust_numeric_value_with_wrapping`: Reads an initial value at offset 420 of a global structure, then enters a loop that polls the CIAA port for a key press and adjusts a numeric variable by steps of one or five depending on which direction is selected, wrapping between one and ninety-nine.
- `frag_cmp_blt_move_bra_2`: Short code fragment that compares d0 with 99, then branches if the comparison was less, then copies 99 to a fixed memory address, then jumps to another point in the code.
- `decrement_counter_wrap_at_threshold`: Masks d1 with 769 and compares against 256; if equal, increments a word at a PC-relative address by 5 and resets it to 1 when it exceeds 99.
- `frag_cmp_bne_lea_subq_bgt_move_bra_2`: Short code fragment that compares d1 with 1, then branches if the last result was not zero, then loads the address of a location in the code into a0, then subtracts 5 from the memory at a0, then branches if the comparison was greater, then copies 99 to the memory at a0, then jumps to another point in the code.
- `increment_counter_wrap_at_threshold`: Compares d1 against 3; if equal, increments a word at a PC-relative address by 1 and resets it to 1 when it exceeds 99.
- `decrement_lives_counter_and_wait_input`: Compares d1 against 768; if not equal it branches away.
- `render_scoreboard_name_entries`: Formats a global index into a table entry with 80-byte stride, then loops four times converting a long value to decimal digits and copying ten bytes from each 16-byte source record into a display buffer at offset 6.
- `frag_bsr_moveq_rts_4`: Short code fragment that calls another routine (2 times in a row), then loads 255 into d0, then returns.
- `handle_menu_keyboard_input`: Clears a counter, calls two subroutines to configure display elements, then polls the vertical position register against 76800.
- `conditionally_pad_and_configure_sprites`: Tests whether d2 is zero; if not, it writes a space byte before a0, decrements d2, then calls two sub-routines: one with d6 set to 1 and another with d6 set to 0 after loading a table address into a1.
- `frag_moveq_lea_bsr_subq_bra_2`: Short code fragment that loads 0 into d6, then loads the address of a location in the code into a1, then calls another routine, then loads the address of the memory at an offset from a0 into a1, then subtracts 1 from d2, then loads 0 into d6, then jumps to another point in the code.
- `configure_copper_display_list`: Loops over entries indexed by a counter in d6, computing bitplane and sprite pointer offsets from two chip memory bases, then writes COP1LS (offset 64), COP1JMP (offset 88), and data/pointer registers at offsets 68 through 84 of the structure in a5 to build a copper display list for a single-plane mode with color value 36.
- `configure_multi_sprite_copper_list`: Reads byte values from a source buffer pointed to by a1, subtracting 31 and scaling each by 144 decimal to index into a sprite data table, then loops over entries in d6 writing COP1LS with ORA value 4042, multiple sprite pointer registers at offsets 72 through 84, and COP1JMP set to 770 to build a copper display list with four sprites per entry.
- `poll_cia_keyboard_trigger`: Checks CIAA interrupt control register bit 3 for a keyboard event; if set, reads the serial data register, inverts and rotates it, sets bit 6 of the CIAA control register A to start a transfer, then waits by comparing a byte at offset 6 of the structure in a5 against itself in a short loop before clearing bit 6 and returning zero or minus one.
- `wait_vblank_and_update_bcd_display`: Loops 15 times, each iteration waiting for the masked value at offset 4 of the structure in a5 to transition away from and back to 76800 decimal (a vertical-blank sync pattern).
- `wait_vblank_and_clear_bcd_display`: Loops 15 times, each iteration waiting for the masked value at offset 4 of the structure in a5 to transition away from and back to 76800 decimal.
- `adjust_bcd_nibbles_independently`: Reads a 16-bit value from the pointer in a0, splits it into three BCD-like nibble fields (bits 8-11, bits 4-7, and bits 0-3), then compares each field against the corresponding part of d0 and increments or decrements by one step (256, 16, or 1) to match, finally recombining the three fields and storing the result back through a0.
- `copy_run_length_encoded_data_2`: Reads a count byte from the source in a0; if positive it copies that many literal bytes forward into chip memory starting at a global base, and if negative it fills that many bytes with the next single byte value, repeating until the destination pointer exceeds an upper bound computed as the base plus 51200 decimal.
- `set_fixed_copper_list_entry`: Writes a single set of display registers into the structure in a5: COP1LS to a fixed address, COP1JMP to 65300, and stores two chip memory pointers (one at offset 80 from one global base and another at a second global base) along with color and position values at offsets 68 and 100.
- `parse_and_dispatch_name_entries`: Loops over entries pointed to by a0, reading the first byte and storing its negation (as a flag) at offset 5 of a structure in a6.
- `initialize_struct_fields_a5`: Tests bit 6 of the byte at offset 2 of the structure in a5 and returns if set; otherwise stores the constant an address at offset 64, zeroes the word at offset 102, writes the address of a global variable to offset 84, and sets the word at offset 88 to 4628.
- `configure_tiled_copper_list_array`: Loops 16 times over tile rows, each time checking a masked value at offset 4 of the structure in a5 against 76800 decimal, then writes two sets of display registers: one set with COP1LS 3520 and pointers from a sprite table, and another set with COP1LS 4042 and four sprite pointers advancing by 40 bytes each, building a multi-tile copper display list.
- `frag_lea_tst_bne_bsr_addq_bge_rts_3`: Short code fragment that loads the address of a location in the code into a6, then tests the memory at an offset from a6, then branches if the last result was not zero, then calls another routine, then adds 6 to a6, then tests the memory at a6, then branches if the comparison was greater or equal, then returns.
- `configure_dual_plane_copper_array`: Loops 8 times over rows, checking the masked value at offset 4 of the structure in a5 against 76800 decimal, then writes COP1LS as a fixed address with color values and four sprite pointer entries advancing by 40 bytes each from two interleaved chip memory bases, building a dual-plane copper display list across multiple rows.
- `configure_single_row_sprite_list`: Reads byte values from the buffer in a0 until a zero terminator is found; for each byte it subtracts 31 and scales by 144 to index a sprite table, then writes COP1LS with ORA 3580, stores two chip memory pointers at offsets 80 and 76 of the structure in a5, and sets COP1JMP to 4610, building a single-row copper display list.
- `convert_number_to_ascii_digits`: Converts a 16-bit value in d0 into its decimal ASCII representation, writing one digit character at a time from the end of a buffer pointed to by a0 backwards toward the start.

### unit:u0#packproof-None#unpacked

- `frag_move_bsr_bra`: Short code fragment that copies a0 to a fixed memory address, then calls another routine (8 times in a row), then jumps to another point in the code.
- `initialize_blitter_channel_descriptors`: Fills four consecutive 8-byte entries starting at a global table with 32-bit address values, incrementing each address by 40 for the first group and by 80 for the second group.
- `configure_custom_chips_and_coprocessor`: Enables interrupts and DMA by writing to the INTENA and DMACON registers, toggles CIA port B bits, then copies a table of offset-value pairs into custom chip registers using an indexed loop.
- `frag_move_movea_rts`: Short code fragment that copies 32767 to the memory at an offset from a5, then copies 1520 to the memory at an offset from a5, then copies a location in the code to a0, then copies the memory at an offset from a0 to a0, then copies a location in the code to the memory at a0, then copies 33360 to the memory at an offset from a5, then copies a location in the code to the memory at an offset from a5, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine (6 times in a row), then jumps to another point in the code.
- `set_blitter_wait_and_descriptors`: Waits in a loop until bit 6 of the custom chip configuration byte at offset 2 from a5 is clear, then writes fixed values to offsets 64, 68, and 100 of that structure.
- `decompress_run_length_encoded_data_2`: Reads a length from a global source pointer and copies that many literal bytes to a global destination buffer.
- `dispatch_sprite_blit_commands`: Loads row and column counts from a global structure, then uses nested loops to iterate over rows and columns.
- `populate_large_display_node_entry`: Reads an index from a global counter, increments it, scales it by 28 decimal to address a 28-byte node in a table.
- `populate_small_sprite_node_entry`: Reads an index from a global counter, increments it, scales by 16 decimal to address a 16-byte node.
- `initialize_single_sprite_control_block`: Clears a byte at a1, computes a bitmap offset from d4 (shifted left by 2) plus d5 multiplied by 160 decimal, and stores it at offset 4 of the structure in a6.
- `frag_lea_move_add_rts`: Short code fragment that loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0, then adds a6 to d0, then copies d0 to a fixed memory address, then copies the memory at an offset from a6 to a fixed memory address, then returns.
- `initialize_structure_from_template`: Copies a 16-bit word from offset 12 of a global source into offset 20 of a global structure at a6, stores a pointer to offset 14 of the source into offset 16 of the structure, and copies that word to another global variable.
- `clear_multiple_global_data_tables`: Zeroes several distinct global memory regions by writing zero words in loops with different strides: two entries spaced 14 bytes apart, two spaced 13 bytes apart, two spaced 8 bytes apart, and two spaced 9 bytes apart with an additional byte cleared.
- `build_blitter_list_from_tables`: Populates a blitter control structure pointed to by a5 with multiple blit entries, setting blitter control fields at offsets 64 through 100 (including source/destination pointers, control words, and modulo values) from chip memory addresses loaded via lea.
- `wait_and_call_handler_twice`: Loops 16 times, each iteration waiting until a masked value at offset 4 of the structure in a5 equals two different target values in sequence, then calls another routine 16 times with a pointer to one table and d0 set to zero, followed by 32 more calls with a pointer to a second table and d0 still zero.
- `adjust_bcd_triple_toward_target`: Reads a 16-bit packed BCD value from the word pointed to by a0, splits it into three nibble fields (hundreds, tens, units), and adjusts each field toward the corresponding field of d0 by one step (adding or subtracting 256 for hundreds, 16 for tens, 1 for units) choosing the shorter direction.
- `dispatch_blit_command_pair`: Loads a table pointer into a0, reads two consecutive entries (a source index word and a type byte) from it, and branches to one of two sub-handlers based on whether the type byte is positive or negative.
- `process_blit_pairs_first_table`: Loops twice over a descriptor table starting at a PC-relative address, advancing by 26 bytes per entry.
- `process_blit_pairs_second_table`: Loops twice over a second descriptor table starting at a different PC-relative address, advancing by 28 bytes per entry.
- `process_display_command_pair`: Checks a global flag at offset 0 of a structure pointed to by a0; if nonzero, advances past offset 24, loads two pointer entries from that structure into a1 and a6, reads a word and byte from the buffer in a1, then branches based on whether the byte is positive or negative to one of two sub-handlers.
- `process_two_descriptor_entries`: Loads the address of a descriptor table into a0 and iterates twice over two entries spaced 18 bytes apart; for each entry it checks that the word at offset 0 is nonzero and the byte at offset 17 is non-negative, then loads a pointer from offset 4 into a1 and the base address from offset 0 into a6, reads a word from the pointer into d0, calls another routine to process it, and advances a0 by 18 bytes.
- `process_blit_entries_with_type_check`: Loops over two 16-byte entries in a table starting at a global address, checking each entry's word at offset 0 for zero and its word at offset 12 against constants 1536 and 576.
- `process_blit_entries_with_sign_check`: Loops over a variable number of 28-byte entries starting at a global address, using a count loaded from a separate global word.
- `dispatch_blit_command_pair_2`: Loads two pointer pairs from a table via a0, reads a word offset into d0 and a type byte into d1 from each pair, then branches to one of two subroutines based on whether the type is positive or not.
- `set_blitter_source_for_single_entry`: Computes a byte offset from d0 by multiplying it by 160 (shifting left 5 then adding shifted copies), adds that to a global base address in a2.
- `queue_blit_command_from_type`: Based on the type byte in d1, selects source and destination addresses from different chip memory tables by computing offsets multiplied by 160 (shift-left-5 pattern), then writes blitter command parameters into a structure at offset 64 through 100 of the register-a5 base: control word, length, source pointer, destination pointer, and mask registers.
- `debounce_joystick_fire_button_input`: Reads bit 7 of CIAA port A to get the current fire button state, then compares it against a stored previous value in a global byte.
- `debounce_second_joystick_input`: Reads bits masked with 771 from offset 12 of the structure in a5, searches a table of four entries for a match, then uses the corresponding global byte as the new button state.
- `decode_delayed_byte_stream`: If a countdown byte at offset 1 of a structure is nonzero, decrements it by one and returns.
- `decode_rle_byte_stream`: Reads bytes from a stream pointed to by a pointer at offset 4 of a structure, using a word index at offset 2.
- `process_entity_state_machine`: Processes a state machine for an entity structure pointed to by a6, reading joystick input via debounce routines, updating direction fields at offsets 8 and 10, decrementing timers at offset 24, and transitioning between states using values stored at offsets 18, 20, 21, 22, and 23.
- `check_single_byte_entry`: Computes an address by adding a word from a table indexed by d4 to a coordinate value at offset 4 of the structure in a6, then adds that sum to a global base pointer.
- `evaluate_scroll_trigger_and_fill`: Checks two global flags and a timer, then reads two variable-length encoded values from descriptor structures at offsets 380E and 3806, each requiring a minimum of 150; selects the smaller value minus 10 as a threshold stored in a countdown structure at offset 312E. When the countdown reaches zero it resets the timer and calls another routine to refill.
- `apply_two_offset_adjustments`: Loads two pointer pairs from a global structure, adjusts each by subtracting fixed offsets (minus 160 and minus 2560 for the first pair, minus 156 and minus 6144 for the second), calls a shared helper routine with bsr after each adjustment, then restores the original pointers and advances them by four and two bytes respectively.
- `frag_move_bgt_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then copies the memory at a1 (advancing a1) to d1, then branches if the comparison was greater, then jumps to another point in the code.
- `find_free_slot_and_initialize_entry`: Searches through three consecutive entries of a global table, each spaced 26 bytes apart, for one whose first word is zero.
- `reset_scroll_and_update_entities`: Clears a 16-bit field at offset 70 and writes two long constants into offsets 96 and 100 of the structure in a5, then loops over three entries in a table starting at a PC-relative address, decrementing each active entry's counter at offset 8 by 4 and calling a tile-boundary check or coordinate update routine depending on whether the result is zero, equal to 28, or another value.
- `check_tile_boundary_crossing`: Reads x and y coordinates from the structure in a6 and a direction value at offset 6, then tests whether movement of 4 pixels would cross a 16-pixel tile boundary along that axis by masking with -15 or -16 and comparing.
- `update_coordinates_fill_display_pointers`: Adjusts x and y coordinates from the structure in a6 based on a direction value at offset 6, subtracting or adding an offset from a table.
- `dispatch_object_by_type`: Computes an object slot address by adding a base offset from a table indexed by d4 to a value at offset 4 of the structure in a6, then reads a word and a type byte from that slot.
- `initialize_detail_from_descriptor_buffer`: Reads a byte from the buffer pointed to by a0 and compares it against 7: if greater, it subtracts 8 and sets a direction flag of 8; otherwise it subtracts 1 and sets the flag to 1.
- `process_scroll_state_and_queue_blits`: Reads two status bytes at offsets 23 and 22 of a control structure in a4, branching on whether either is negative; when the word at offset 10 is zero it reads a type byte from a data table indexed by a coordinate offset and validates it against bounds of 7 to 12 or subtracts 6 for a secondary mode.
- `render_scroll_tile_map`: Adjusts a scroll position by a direction-dependent delta selected from a four-entry table, then writes Amiga blitter control registers (via a pointer in a5) to copy 4 rows of 16-by-16 tiles from a source bitmap at a computed offset into a destination plane, using a loop of four iterations with two source-destination pairs per pass.
- `allocate_slot_from_pool`: Checks a global slot pointer up to three times via a dbra loop; if the slot is free it computes a bitmap address from d0 and d1 (shifting x right by three, multiplying y by 400), stores it along with a secondary table-derived pointer and a type byte of three into the slot structure, then clears the global counter.
- `validate_and_register_object_slot`: Reads a type byte from a data table indexed by coordinates and checks it against a value in d6, rejecting types above 6 or mismatched.
- `frag_lea_moveq_tst_beq_bsr_dbra_rts`: Short code fragment that loads the address of a location in the code into a6, then loads 2 into d7, then tests the memory at a6, then branches if the last result was zero, then calls another routine, then loads the address of the memory at an offset from a6 into a6, then loops back while counting down d7, then returns.
- `process_fragment_and_set_copper_list`: Updates a 16-bit coordinate pair in the structure pointed to by a6 using a table indexed by a field at offset 6, then reads a type byte from a global data area at an offset stored at field 4.
- `check_typed_byte_entry`: Computes an address from a table indexed by d4 plus a coordinate offset in d2 added to a global base pointer.
- `populate_four_pointer_entry`: Computes a bitmap address from d0 shifted right by three and d1 multiplied by 400, then stores four long pointers into the structure at a1: the bitmap address at offset 4, a table-derived pointer at offset 12, a character-data pointer from a global base plus d2 at offset 8, and another table-derived pointer at offset 0.
- `allocate_blit_entry_or_queue_command`: Validates that the index in d5 is greater than 3, then looks up a type value from a table using an offset computed from the byte at offset 1 of the structure in a0 and the index.
- `frag_lea_move_tst_beq_bsr_dbra_rts`: Short code fragment that loads the address of a location in the code into a6, then copies 2 to d7, then tests the memory at an offset from a6, then branches if the last result was zero, then calls another routine, then loads the address of the memory at an offset from a6 into a6, then loops back while counting down d7, then returns.
- `advance_fragment_animation_frame`: Advances an animation state machine stored in the structure pointed to by a6, decrementing a frame-delay counter at offset 4 and a word counter at offset 14 each invocation.
- `advance_scroll_counters_for_channels`: Loops three times over structures spaced 16 bytes apart starting from a global base pointer.
- `advance_scroll_and_fill_blitter_list`: Decrements a byte counter at offset 15 of the structure in a6 and reloads it with 3 when it reaches zero, advancing a word scroll offset at offset 12 by 192 each time; if the offset reaches 1728 it clears two words via pointers from the structure and returns.
- `update_positions_and_check_screen_bounds`: Decrements a global countdown word, reloading it with 3 and advancing a scroll offset by 160 (wrapping at 480) when it expires.
- `fill_blitter_list_from_word_table`: Sets blitter control fields at offsets 64 through 100 of the structure in a5, then loads four word entries from a table via a pointer at offset 6 of the structure in a6 and uses each as an index into a global data table to compute source addresses.
- `update_positions_and_check_screen_2`: Decrements a global countdown word, reloading it with 25 and advancing a scroll offset by 160 (wrapping at 320) when it expires.
- `fill_single_blitter_node_from_structure`: Loads three longs from offsets 4, 8, and 12 of the structure in a6, adds an offset from a global constant to the first value to form a source address, then writes blitter control fields at offsets 64 through 100 of the structure in a5 with control word 5121.
- `update_sprite_animation_state`: Updates an animation state structure by decrementing delay counters at offsets 43 and 44, calling a tile-matching routine when the counter at offset 43 is active.
- `match_tiles_against_pattern`: Loads a base data pointer, a row-offset table, and a word list from the structure in a6, then loops over 6 rows comparing each word against bytes at 4-byte intervals in a tile map region.
- `configure_blitter_for_sprite_animation`: Decrements a byte counter at offset 43 of the structure in a6, reloading a word at offset 44 with 50 when it reaches zero.
- `fill_blitter_list_for_digit_rows`: Reads a word at offset 46 of the structure in a6, decrements it, and multiplies by 200 to index into a global data table for the first blitter node.
- `fill_blitter_list_from_indexed_table`: Pushes registers onto the stack, then sets blitter control fields at offsets 96 through 100 of the structure in a5.
- `decrement_frame_counters_and_update`: Decrements two global countdown timers; when both reach zero, checks a flag at offset 46 of a structure and either resets display parameters (setting bytes at offsets 23 through 26 to specific values and clearing words at offsets 10 and 12) or sets a timer to one.
- `queue_blitter_transfers_and_advance`: Checks whether the blitter busy bit at offset 2 of the structure in a5 is set, branching to one of four blocks that each wait for it to clear and then fill blitter descriptor fields (control registers at offsets 64 through 100) with source and destination addresses from two tables, a word count, and a modulo control value.
- `load_entry_from_global_table`: Reads a word from a global variable at offset 3816 of the data area, decrements it, multiplies by 16 to index into a table at a PC-relative address, and copies four longs from that entry into two global variables.
- `dispatch_keyboard_scan_code`: Calls a routine to obtain a keyboard scan code and returns if the result is negative.
- `append_terminated_byte_pair_to_buffer`: Computes a destination pointer by adding a word at offset 2 to a base pointer at offset 4 of the structure in a0.
- `poll_joystick_fire_button`: Checks bit 3 of the CIAA interrupt request register at address a fixed address and returns -1 if not set.
- `fill_blitter_list_with_inner_loop`: Sets blitter control fields at offsets 64 through 100 of the structure in a5, then checks whether d5 is negative.
- `count_and_render_text_characters`: Scans a null-terminated string from a global pointer, counting characters with positive byte values until a terminator of negative one is found, storing the count in a global variable and computing a layout value as count times 10 plus 50.
- `wait_for_key_or_fire_button`: Loops up to 250 times, each iteration first waiting for bits 8 through 16 of the long at offset 4 of a5 to differ from decimal 76800, then waiting for them to match that value.
- `fill_blitter_list_for_layout_rows`: Computes two addresses by multiplying a global word at offset 4AE2 by 400 and adding to base table addresses.
- `frag_adda_subq_ext_divu_swap_addi_move_2`: Short code fragment that adds d7 to a0, then subtracts 1 from d7, then sign-extends d0, then divides d0 by 10 (unsigned), then swaps the halves of d0, then adds 123 to d0, then copies d0 to the memory just below a0 (moving a0 down), then swaps the halves of d0, then loops back while counting down d7, then returns.
