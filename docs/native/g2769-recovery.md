# Game 2769 (aufschwung ost (1993)(sunflowers)(de)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02769). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1814768 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 94 raw-word lines |
| Functions named and described | pass, 83 of 83 named (0 author symbols), 83 of 83 described (12 by rule, 14 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 608 of 608 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1742 of 1742 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 50190 |
| code | 9082 |
| data | 1728360 |
| unused | 27136 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf:bootblock | 1 | 8 | 1 |
| logged disk load from Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf boot-block load | 1 | 139 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 114 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 819 | 41 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 662 | 19 |

## Cases handled

- aufschwung ost (1993)(sunflowers)(de)(disk 1 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf: custom-format (non-DOS) disk, 1727 non-empty blocks: matched against track-loaded segments
- aufschwung ost (1993)(sunflowers)(de)(disk 2 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1736 non-empty blocks: matched against track-loaded segments
- aufschwung ost (1993)(sunflowers)(de)(disk 1 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf: the boot block reads 47104 bytes from disk offset 854016 to an address (found statically); recovered as a unit
- runtime segment an address: 23 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 160 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 425 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- aufschwung ost (1993)(sunflowers)(de)(disk 1 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf: 1 logged loads cover 47104 bytes of the image
- aufschwung ost (1993)(sunflowers)(de)(disk 1 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf: 4 track-loaded blocks found in recovered runtime segments and classified through them
- aufschwung ost (1993)(sunflowers)(de)(disk 1 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf: blocks 2-27 (bytes 1024-14336) outside the filesystem hold data, not code (opcode density 0.015, entropy 7.16)
- aufschwung ost (1993)(sunflowers)(de)(disk 1 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf: blocks 32-425 (bytes 16384-218112) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.24)
- aufschwung ost (1993)(sunflowers)(de)(disk 1 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf: blocks 434-828 (bytes 222208-424448) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.98)
- aufschwung ost (1993)(sunflowers)(de)(disk 1 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf: blocks 830-1038 (bytes 424960-531968) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.59)
- aufschwung ost (1993)(sunflowers)(de)(disk 1 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf: blocks 1058-1664 (bytes 541696-852480) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.00)
- aufschwung ost (1993)(sunflowers)(de)(disk 2 of 2)/Aufschwung Ost (1993)(Sunflowers)(De)(Disk 2 of 2).adf: blocks 24-1759 (bytes 12288-901120) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.28)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `copy_and_wait_for_input` (Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf boot-block load +an address to an address (47104 bytes)): Copies data between memory locations, performs bit manipulation on hardware registers, and waits for input before jumping to a specific address. Kind: disk hardware check. Pass path: The routine reads from CIAA_PRA and waits for a specific input condition (bit 5 clear), suggesting it's checking for a particular hardware state or user input — likely a disk drive or peripheral status check to verify authenticity or preven.

## Functions


### Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf:bootblock

- `frag_movea_move_jsr_movem_jmp`: Short code fragment that copies a fixed memory address to a6, then copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 47104 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then calls another routine, then saves registers on the stack, then jumps to another point in the code.

### logged disk load from Aufschwung Ost (1993)(Sunflowers)(De)(Disk 1 of 2).adf boot-block load

- `setup_and_execute`: Configures system registers and memory locations, copies data from one memory area to another using a loop, then jumps to the copied code.
- `initialize_memory_copy`: Sets up address pointers for memory copying operations and performs a conditional branch based on pointer comparison.
- `copy_and_wait_for_input`: Copies data between memory locations, performs bit manipulation on hardware registers, and waits for input before jumping to a specific address.
- `process_data_structure`: Processes a data structure by validating header information, performing bit operations, and managing memory pointers with conditional branches.
- `frag_move_sub_adda_subq_bne_rts`: Short code fragment that copies a1 to d0, then subtracts a0 from d0, then adds d0 to a2, then copies the memory just below a1 (moving a1 down) to the memory just below a2 (moving a2 down), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_lsr_beq_rts`: Short code fragment that shifts d5 right by 1, then branches if the last result was zero, then returns.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_beq_roxl_dbra_rts`: Short code fragment that loads 0 into d1, then shifts d5 right by 1, then branches if the last result was zero, then rotates d1 left through the extend flag by 1, then loops back while counting down d0, then returns.
- `frag_move_roxr_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then jumps to another point in the code.
- `copy_and_process_data`: Copies bytes from a buffer to a queue and processes them based on conditions, with multiple conditional branches and loop controls.
- `frag_bsr_move_addq_dbra_cmpa_bcs_rts`: Short code fragment that calls another routine, then copies d1 to d3, then adds 1 to d2, then copies an indexed entry from a3 to the memory just below a3 (moving a3 down), then loops back while counting down d2, then compares a2 with a3, then branches if the carry flag is set, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_ciaa_button_release`: Preserves d0, repeatedly delays with a 4097-iteration DBRA count and tests bit 6 of CIAA PRA until it becomes set, then restores d0 and returns.
- `call_service_10_preserve_d0_d1`: Saves d0 and d1, loads decimal 10 into d0, calls the absolute service entry, restores both registers, and returns.
- `call_service_2_preserve_d0_d1`: Saves d0 and d1, loads decimal 2 into d0, calls the absolute service entry, restores both registers, and returns.
- `set_d2_19_and_branch`: Loads decimal 19 into d2, then branches forward into the shared continuation without touching memory or returning at this entry point.
- `update_register_memory_state_073`: Updates registers a0, d0, d1, d2; decimal constants 1, 4, 3, 14, 60; memory offsets -120, -80, -40, 40 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `update_register_memory_state_074`: Updates registers a0, d1; decimal constants 252, 241, 195, 0, 11400; memory offsets -120, -80, -40, 40 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `update_register_memory_state_075`: Updates registers a0, a1, a2, d0, d1, d2; decimal constants 24, 1, 4, 11400; memory offsets -120, -80, -40, 40 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `copy_pixel_data`: Copies pixel data from a source buffer to multiple target locations with specific offsets, iterating through a loop of 24 iterations and processing 7 bytes per iteration.
- `initialize_fixed_values_077`: Writes the listed immediate values to its fixed memory destinations in order, changes only the explicitly named registers or locations, then returns.
- `prepare_and_call_sequence_078`: Prepares arguments and control state, uses a0, d1, d2, d3; loads decimal an address, 16, 65516, performs 1 explicit call, and follows the listed branches before returning or transferring control.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_video_registers`: Writes predefined word values to various video register addresses in a specific sequence, followed by clearing two longword registers, and updates a word value at a fixed offset from a5 register.
- `setup_display_parameters`: Writes a series of word values to display parameter registers, updating multiple addresses with specific values, and concludes by setting a word value at a fixed offset from a5 register.
- `clear_longword_block_081`: Clears consecutive longwords through a0 for d0 initialized to 6119 plus the final DBRA iteration, advances a0 after each store, then returns.
- `update_register_memory_state_082`: Updates only the listed machine state in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `dispatch_a2_table_by_d1`: Loads a3 from the longword table entry at a2 indexed by d1, then jumps through a3 without saving a return address.
- `clear_longword_block_084`: Clears consecutive longwords through a0 for d0 initialized to 24 plus the final DBRA iteration, advances a0 after each store, then returns.
- `update_register_memory_state_085`: Updates registers a0, d0, d1, d2, d3, d4; decimal constants 24; memory offsets 2, 4, 6, 8 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `clear_longword_block_086`: Clears consecutive longwords through a0 for d0 initialized to 29 plus the final DBRA iteration, advances a0 after each store, then returns.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address (6 times in a row), then returns.
- `update_register_memory_state_088`: Updates registers a0, a1, d0; decimal constants 145, 85, 447, 321 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `update_register_memory_state_089`: Updates decimal constants 100 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `clear_longword_block_090`: Clears consecutive longwords through a0 for d0 initialized to 2719 plus the final DBRA iteration, advances a0 after each store, then returns.
- `update_register_memory_state_091`: Updates registers a0, a1, a2, d0, d1, d2; decimal constants 23, 0 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `update_register_memory_state_092`: Updates registers a0, d0; decimal constants 2047, an address in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `update_register_memory_state_093`: Updates registers a2, d3; decimal constants 2047, an address, 255 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `update_register_memory_state_094`: Updates registers a2, d3; decimal constants 4, 0 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `prepare_and_call_sequence_095`: Prepares arguments and control state, uses a0, a2, a3, a4, a6; loads decimal 10880, 1023, 544, 20, performs 1 explicit call, and follows the listed branches before returning or transferring control.
- `update_register_memory_state_096`: Updates registers a0, a2, a4, a6, a7, d0; decimal constants 0 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `prepare_and_call_sequence_097`: Prepares arguments and control state, uses a0, a1, a5, d0, d1; loads decimal 0, 256, 6, 4; accesses offsets 102, 100, performs 2 explicit calls, and follows the listed branches before returning or transferring control.
- `prepare_and_call_sequence_098`: Prepares arguments and control state, uses a0, a1, a2, a5, d0; loads decimal 65534, an address, 3680, 24; accesses offsets 102, 98, 96, performs 10 explicit calls, and follows the listed branches before returning or transferring control.
- `prepare_and_call_sequence_099`: Prepares arguments and control state, uses a0, a1, d0; loads decimal 1280, 20480, 2080, performs 3 explicit calls, and follows the listed branches before returning or transferring control.
- `update_register_memory_state_100`: Updates registers a0, a1, a7, d1; decimal constants 31, 40, 8; memory offsets -20480, 4, -20476, 256 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `update_register_memory_state_101`: Updates registers a2 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `update_register_memory_state_102`: Updates registers a0, a1, a2, a3, a5, d0; decimal constants 0, 13, 204, 648, 26; memory offsets 2, 102, 66, 100 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS.
- `prepare_and_call_sequence_103`: Prepares arguments and control state, uses d0, d3; loads decimal an address, an address, 2, performs 1 explicit call, and follows the listed branches before returning or transferring control.
- `update_register_memory_state_104`: Updates registers d0, d3; decimal constants 1, 252 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `process_input_buffer`: Reads input bytes from a global table, processes them through a series of conditional checks and arithmetic operations, and writes results back to the same table while managing pointers and loop control.
- `prepare_and_call_sequence_106`: Prepares arguments and control state, uses a0, a2, a4, a7, d0; loads decimal 204, 25, performs 1 explicit call, and follows the listed branches before returning or transferring control.
- `swap_buffer_pointers_clear_old_107`: Swaps the two stored buffer pointers through a0, clears the first word of the previously active buffer, and returns.
- `update_register_memory_state_108`: Updates registers a3, d0; decimal constants 1023, 2 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `call_service_a_selector_preserve_d0_d1`: Saves d0 and d1, loads decimal a selector into d0, calls the absolute service entry, restores both registers, and returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `clear_byte_block_110`: Clears consecutive bytes through a0 for d0 initialized to 1874 plus the final DBRA iteration, advancing a0 after every byte before returning.
- `fill_memory_pattern`: Writes the value 255 to multiple global memory locations, then writes 254 to four specific memory locations, and finally calls another routine.
- `fill_memory_block`: Writes the value 255 to a series of memory locations starting at a specific address, then writes the value 254 to four additional locations, and finally calls another routine.
- `initialize_byte_values`: Sets multiple memory locations to the value 255, followed by setting four specific locations to 254, and then invokes a global function.
- `clear_byte_block_114`: Clears consecutive bytes through a0 for d0 initialized to 255 plus the final DBRA iteration, advancing a0 after every byte before returning.
- `copy_and_process_data_2`: Copies bytes from one memory region to another while processing values, updating a table with offsets when encountering a specific marker value, and terminates the table with two zero words.
- `frag_move_rts_2`: Short code fragment that copies 10 to a fixed memory address, then copies 90894 to a fixed memory address, then copies 49184 to the memory at an offset from a5, then copies 5 to a fixed memory address, then returns.
- `handle_keyboard_input`: Reads a byte from the keyboard serial register, processes its bits to update a global variable, and performs a loop of function calls with conditional updates to the same global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `prepare_and_call_sequence_118`: Prepares arguments and control state, uses a0, a1, a5, a6, d0; loads decimal 8, 4, 2544, 33344; accesses offsets 150, 66, 100, performs 1 explicit call, and follows the listed branches before returning or transferring control.
- `wait_a5_status_bit_clear`: Repeatedly tests bit 6 of the byte at offset 2 from a5 while it is set, then returns as soon as the bit clears.
- `update_register_memory_state_120`: Updates registers a0, a1, a2, a3, a4, a6; decimal constants 10240, an address, 320, 0, 40 in the exact instruction order, follows the explicit branches or DBRA tests, and returns only where an RTS is present.
- `wait_bit8_edges_d0_times`: Repeatedly tests bit 8 of the longword at a5 offset 4, waiting for clear then set, and decrements d0 through every cycle.
- `expand_signed_byte_runs`: Copies literal byte runs from a0 to a2 or repeats one source byte, stopping when a0 reaches a1.
- `build_nibble_rank_frames`: Clears 32 words, counts three nibbles above each threshold from 14 downward, delays using d1, then copies 32 words to a5 offset 384.
- `animate_nibble_counts_down`: Copies 32 source words, snapshots 32 words to a5 offset 448, decreases qualifying nibble fields through 15 thresholds, then clears 16 longwords at offset 384.
- `initialize_display_control_words`: Writes 33536, 10625 and 10689 into a5 control fields, clears four words at offsets 258 through 266, and returns.
- `store_masked_control_and_d1`: Temporarily writes 32767, stores d1 at a5 offset 128, clears offset 136, then stores the offset 2 word combined with 33408.
- `run_intro_and_wait_for_fire`: Performs the staged display, copy, delay and decompression calls, polls CIAA_PRA bit 6 during three waits, then writes 32767 to three a5 words.
- `copy_five_wrapped_bitplanes`: Copies five bytes per iteration between wrapped source and destination bitplanes, advances both pointers by 41, invokes a zero-count delay, and repeats using d2.
- `install_audio_callback_control`: Calls the audio setup entry, stores its callback address in a global longword, writes 49156 at a5 offset 154, and returns.
- `stop_audio_and_set_control4`: Calls the audio stop entry, writes 4 to the word at a5 offset 154, and returns.
- `service_audio_interrupt_preserving_all`: Saves d0 through d7 and a0 through a6, calls the audio service entry, restores them, writes 4 at a5 offset 156, then returns from exception.
- `prepare_sample_pointer_table`: Finds the maximum among 128 bytes, builds 31 cumulative sample pointers, clears their target longwords, silences four audio volumes, and resets three globals.
- `silence_four_channels_disable_dma`: Clears all four audio volume registers, writes 15 to DMACON to disable the selected channels, and returns.
- `tick_four_audio_voice_states`: Increments a six-step counter, branches to sequence advancement on rollover, otherwise tests four voice-active bytes and dispatches each active channel state using a5 and a6.
- `apply_voice_effect_or_restart_audio`: Applies period or volume effects selected by a6 bytes, or rebuilds four channel states, waits 501 counts, enables accumulated DMA, and advances playback indices.
- `decode_voice_event_and_program_dma`: Loads a voice event into a6 fields, programs channel pointer, length and period through a5, updates DMA state, and handles event commands including CIAA_PRA output.
