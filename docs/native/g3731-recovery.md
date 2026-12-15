# Game 3731 (fruitmania (1989)(bbs de saen)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03731). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906832 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 42 of 42 named (0 author symbols), 42 of 42 described (9 by rule, 33 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 463 of 463 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 512 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1248 of 1248 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 10716 |
| data | 541300 |
| unused | 354816 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Fruitmania (1989)(BBS de Saen).adf:bootblock | 1 | 60 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 72 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1027 | 32 |
| Fruitmania (1989)(BBS de Saen).adf bytes 532480-532992 (code never loaded by a reference run) | 1 | 89 | 1 |

## Cases handled

- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: custom-format (non-DOS) disk, 1065 non-empty blocks: matched against track-loaded segments
- runtime segment an address (play-lgpc01): 71 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 346 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: bytes 532480-532992 look like code no run loaded: recovered position-independently (load address unknown)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: 1 logged loads cover 512 bytes of the image
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: 9 track-loaded blocks found in recovered runtime segments and classified through them
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 2-23 (bytes 1024-12288) hold ASCII text
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 44-78 (bytes 22528-40448) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.84)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 80-104 (bytes 40960-53760) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.40)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 110-111 (bytes 56320-57344) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.63)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 113-114 (bytes 57856-58880) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.63)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 118-121 (bytes 60416-62464) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.72)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 123-124 (bytes 62976-64000) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.84)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 130-132 (bytes 66560-68096) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.12)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 137-138 (bytes 70144-71168) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.43)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 140-143 (bytes 71680-73728) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.12)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 148-152 (bytes 75776-78336) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.14)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 158-161 (bytes 80896-82944) outside the filesystem hold data, not code (opcode density 0.010, entropy 2.88)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 170-171 (bytes 87040-88064) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.53)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 190-190 (bytes 97280-97792) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 198-200 (bytes 101376-102912) outside the filesystem hold data, not code (opcode density 0.029, entropy 4.66)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 220-222 (bytes 112640-114176) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.15)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 224-454 (bytes 114688-232960) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.33)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 462-477 (bytes 236544-244736) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.30)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 484-676 (bytes 247808-346624) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.62)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 681-686 (bytes 348672-351744) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.43)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 694-694 (bytes 355328-355840) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.61)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 704-722 (bytes 360448-370176) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.67)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 724-790 (bytes 370688-404992) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.71)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 792-809 (bytes 405504-414720) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.64)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 812-829 (bytes 415744-424960) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.44)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 832-849 (bytes 425984-435200) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.22)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 852-869 (bytes 436224-445440) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.39)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 872-874 (bytes 446464-448000) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.94)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 876-880 (bytes 448512-451072) outside the filesystem hold data, not code (opcode density 0.006, entropy 1.29)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 892-892 (bytes 456704-457216) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.81)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 902-974 (bytes 461824-499200) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.07)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 976-980 (bytes 499712-502272) outside the filesystem hold data, not code (opcode density 0.002, entropy 1.93)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 993-994 (bytes 508416-509440) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.56)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 996-997 (bytes 509952-510976) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.20)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 999-1000 (bytes 511488-512512) outside the filesystem hold data, not code (opcode density 0.008, entropy 0.85)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 1002-1002 (bytes 513024-513536) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.98)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 1012-1022 (bytes 518144-523776) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.17)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 1024-1026 (bytes 524288-525824) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.95)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 1028-1033 (bytes 526336-529408) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.16)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 1044-1051 (bytes 534528-538624) outside the filesystem hold data, not code (opcode density 0.012, entropy 3.70)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 1056-1253 (bytes 540672-642048) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.57)
- fruitmania (1989)(bbs de saen)/Fruitmania (1989)(BBS de Saen).adf: blocks 1265-1275 (bytes 647680-653312) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.68)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `boot_device_initialization` (bootblock): Initializes device parameters including addresses, sizes, and status flags, then calls system functions to perform I/O operations and handle device setup. Kind: track/checksum verification. Pass path: The check passes if exec_DoIO succeeds and the high bit of uRam01000138 is not set (i.e., no error). If the high bit IS set, u0__sub_00BC() is called, indicating a protection check failure or special handling..
- `call_do_i_o` (bootblock): Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller. Kind: trackdisk.device I/O check. Pass path: The call_do_i_o routine performs a DoIO operation using trackdisk.device, likely checking for valid disk geometry or presence of specific tracks/data. When successful, it would continue execution normally (e.g., the 'jsr -an address(a6)' in sub_0.

## Functions


### Fruitmania (1989)(BBS de Saen).adf:bootblock

- `boot_device_initialization`: Initializes device parameters including addresses, sizes, and status flags, then calls system functions to perform I/O operations and handle device setup.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a2, so the target is only known at run time.
- `initialize_device`: Initializes a device by clearing a global variable, setting a status byte, and calling system functions to find a task, add a port, and open a device.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `frag_movea_bsr_lea_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a1, then calls another routine, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jsr_btst_bne_rts`: Short code fragment that copies 34048 to a fixed memory address, then calls another routine (2 times in a row), then copies a fixed memory address to a fixed memory address, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns.
- `blit_sprite_frames_to_chip_memory`: Loops 320 times reading two bytes from a table at address a fixed address to compute an offset, then sets BltApth and BltDpth to chip addresses derived from that offset plus base pointers a fixed address and a fixed address.
- `initialize_libraries_and_copy_data`: Clears two chip memory regions from a fixed address to a fixed address and from a fixed address to a fixed address, then calls the exec library's OldOpenLibrary function with a name string at address 58616.
- `frag_cmpi_beq_btst_bne_movea_move_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a0, then copies 58444 to the memory at an offset from a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_main_game_tick`: Calls multiple subroutines including sprite deactivation, frame counter toggling, score digit rendering, position bounding-box checks, DMA enable via exec, and joystick button release polling.
- `run_main_game_loop_frame`: Stores 15999 into a global, calls another routine, sets bit 0 and clears bits 1 and 2 of a flags byte, calls a timer update routine, then loops over four countdown entries clearing bit 0 if any is zero.
- `conditionally_deactivate_sprite_slot`: Tests bit 0 of a global flags variable; if clear it returns immediately.
- `handle_frame_event_and_advance`: Tests bit 1 of a global flags byte and returns if clear; otherwise stores 15999 into a global, calls another routine, clears bits 2 and 3 of the flags byte, calls two more routines, adds a byte from a global to a score variable, extracts a byte from a global word shifted left by 8, builds a mask from it, ANDs the global with that mask, calls another routine, and clears the source global.
- `frag_btst_bne_rts_bclr_jsr`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was not zero, then returns, then clears bit 2 of a fixed memory address, then calls another routine, then returns.
- `deactivate_sprite_slots_in_sequence`: Calls a sprite drawing routine four times with indices 3 down to 0, each time passing 0 as the second argument.
- `check_position_against_bounding_boxes`: Compares two coordinate values from global variables against a stored previous position; if unchanged it returns zero.
- `process_input_and_collisions`: Checks CIAA_PRA bits 7 and 6 for fire buttons and CIAA_SDR for key code 69; if both fire buttons are pressed it adds 1000 to a score variable.
- `draw_two_sprites_via_graphics_library`: Reads a global word value, extracts its low byte and high byte separately, multiplies each by 12 and adds 192 to compute a vertical position.
- `update_timers_and_run_subroutine`: Loops over four entries indexed from 3 down to 0; for each entry whose type byte in a table equals 14, it decrements a countdown byte and when that reaches zero calls another routine followed by a delay loop of 2640 iterations.
- `toggle_sprite_state_and_draw_it`: Saves all registers, then toggles bit 0 of the high byte of a global word variable by XOR-ing with 1.
- `frag_movem_movea_move_clr_addi_jsr_rts`: Short code fragment that saves registers on the stack, then copies an address to a0, then copies 2000 to d0, then clears d1, then adds 350 to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `call_enable`: Wrapper that calls the exec library function Enable and returns its result to the caller.
- `initialize_graphics_and_sprites`: Opens the graphics library using a name string from a global address, saves the library pointer, copies word data from four chip-memory source regions into four destination tables in loops of 31 and 15 iterations each, then creates five bitmaps via two graphics library calls (one to allocate and one to load), storing pointers between structures.
- `toggle_sprites_on_frame_counter`: Increments a global frame counter and returns unless it equals 8000 or 16000.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `draw_sprite_from_indexed_table`: Uses the value in d0 to index into a table at address 2672 with 8-byte stride, reading four words for position and size parameters.
- `advance_animation_frame_and_draw_sprite`: Increments a byte counter at an indexed position in a table starting at a fixed address, wrapping it to zero when it reaches 24.
- `advance_timer_and_draw_sprite`: Reads a byte from a table indexed by d0, adds 14 to it, and if the result is less than 42 stores it back; otherwise calls another routine to reset the byte to zero.
- `wait_vposr_store_delayed_value`: Reads bits 0 through 5 of the vertical beam position register in a loop until the value reaches at least 54, then stores that value into three consecutive bytes starting at offset 3 of a global table.
- `render_digit_sprites_from_score`: Converts a global score value to a decimal string via another routine, then loops three times reading one ASCII digit character from the string buffer.
- `play_audio_sample_on_channel_zero`: Disables DMA for audio, sets AUD0LCH to the pointer in a0, divides d0 by 2 and writes it to AUD0LEN, writes d1 to AUD0PER, sets AUD0VOL to 64, then enables DMA with bit 15 set.
- `convert_number_to_decimal_string`: Converts the unsigned long value in d0 into a 5-digit ASCII decimal string stored at the buffer pointed to by a0.
- `read_mouse_and_update_position`: Reads two bytes from JOY0DAT at custom offsets 10 and 11 as signed deltas, subtracts them from stored previous values in global variables to compute movement, stores the new raw values, accumulates the deltas into position globals masked to 9 bits, calls another routine, then clears JOYTEST.
- `read_joypad_register_state`: Clears a four-byte status buffer at a fixed address, then reads two joystick data registers and one trigger register.
- `manage_game_state_and_input`: Sets a state byte to 1, tests bit 1 of a flags byte and returns if clear; otherwise saves registers, sets a graphics pointer in a library structure, calls another routine, then polls CIAA_PRA bit 6 for fire button release.
- `update_sprite_activity_flags_periodically`: Decrements a global countdown by one; when it reaches zero, resets it to 6, increments a slot index in a global variable (wrapping at 2), then loops over 12 entries reading a byte from a table indexed by that slot.
- `check_collisions_and_play_sounds`: Clears a counter, reads VHPOSR twice to build a base value, then loops calling another routine that decrements the counter.
- `reset_sprites_and_advance_counter`: Clears 12 words to zero in a sprite parameter table at stride 4, adds 200 to a global score variable, then increments a slot counter.
- `invoke_graphics_library_vector`: Saves all registers, sets up eight data registers and three address registers with constants (0, 10, 12, -1) and pointers to two memory areas, then calls the function at offset -30 in the graphics library whose base is loaded from a global variable.
- `draw_digit_sprites_from_score`: Converts a global score value to a decimal string via another routine, then loops three times reading one ASCII digit character from the string, subtracting 48, multiplying by 12 and adding 193 to compute a sprite index, and calls a graphics library vector through a6 with parameters including pointers to two data tables.
- `wait_for_joystick_button_release`: Polls CIAA_PRA bit 6 in a loop waiting for the fire button to be released, reading CIAA_SDR each iteration.

### Fruitmania (1989)(BBS de Saen).adf bytes 532480-532992 (code never loaded by a reference run)

- `initialize_audio_dma`: Sets up audio DMA channels by configuring register values, initializes sound parameters, and performs multiple operations to prepare audio output.
