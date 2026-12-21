# Game 2857 (BehindTheIronGate v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02857). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3374016 top-level bytes in 31 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 29 of 29 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 333 of 333 named (0 author symbols), 333 of 333 described (153 by rule, 172 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5244 of 5244 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 463190 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10794 of 10794 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 133829 |
| code | 45456 |
| data | 3194211 |
| padding | 8 |
| unused | 512 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 103 | 7 |
| BehindFloppy | 2 | 717 | 31 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 490 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7285 | 221 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2043 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 45 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| BehindTheIronGate (raw code file, load address unknown) | 1 | 0 | 0 |
| OSEmu.400 (raw code file, load address unknown) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 2 |

## Cases handled

- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/Disk.1: raw disk image (983040 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0.hdf: hard-disk image (AmigaDOS OFS, 3584 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree BehindTheIronGate_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 1 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 4 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 464 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3589 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 541 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 11 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 4 first-run image unit(s) in 1 version group(s); 186 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/BehindTheIronGate: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/OSEmu.400: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (59 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 620 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 620 displacement
- BehindTheIronGate_v1.0/BehindTheIronGate_v1.0_hdf/BehindTheIronGate/data/Disk.1: 4 logged loads cover 91648 bytes of the image
- RAMSCAN: 4 confirmed routine segment(s) from the run-end RAM image, 620 bytes, added as run-time units
- 2 never-loaded region(s), 463190 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 890880 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `manage_dma_operations` (BehindFloppy): Manages DMA operations by configuring hardware registers, controlling bit states of memory locations, and executing loops with conditional branches based on counters and status checks. Kind: disk hardware check. Pass path: The routine manipulates CIAB_PRB to control hardware signals and performs repeated checks via u1__sub_0_07A8() and u1__sub_0_070A(), suggesting a hardware-based verification (likely involving disk drive or floppy motor control). The loop st.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_system_libraries`: Opens system libraries including exec library, sets up jump table entries for interrupt handlers, configures hardware registers including DMA control, and performs a final jump to execute the initialized code structure.
- `configure_hardware_registers`: Writes predefined values to multiple hardware registers including display control and interrupt settings, then performs a jump to another routine.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_movem_mulu_moveq_movea_jsr_rts`: Short code fragment that saves registers on the stack, then multiplies d0 by 5632 (unsigned), then multiplies d1 by 5632 (unsigned), then loads 1 into d2, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `update_screen_coordinates`: Calculates screen coordinates by multiplying width and height values with a fixed multiplier, adds the results to a global variable, and calls another routine through a function pointer.
- `wait_for_cia_status`: Polls a global variable until bit 6 is zero, provided that bit 7 of the CIAA Port A register is non-zero.

### BehindFloppy

- `initialize_memory_and_libraries`: Allocates memory blocks of specific sizes and initializes system libraries, setting up global variables with allocated pointers and performing hardware register configurations.
- `configure_hardware_and_copy_data`: Configures interrupt and DMA control registers, performs a loop of subroutine calls with decrementing counter, compares data values, and copies a fixed set of bytes from one memory location to another before executing the copied code.
- `frag_move_lea_dbra_jmp_moveq_rts`: Short code fragment that copies 10689 to d7, then loads the address of a fixed memory address into a0, then copies the memory at a3 (advancing a3) to the memory at a0 (advancing a0) (4 times in a row), then loops back while counting down d7, then jumps to another point in the code, then loads 1 into d0, then returns.
- `setup_character_data_2`: Initializes character data by copying word values to memory locations, performing bit manipulation operations, and calling decoding routines with specific parameters.
- `loop_decode_character_2`: Decodes character data in a loop by calling a subroutine 16 times, decrementing a counter each iteration, and processing data through multiple operations including memory addressing and bit shifts.
- `delay_and_setup`: Pauses execution for a specified duration using a delay function, then sets up character data by configuring hardware registers with predefined values and calling subsequent setup routines.
- `configure_display_params`: Configures display parameters by setting specific values in hardware registers related to graphics and video timing, then calls a routine to process character data based on these settings.
- `frag_lea_moveq_clr_addq_dbra_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d0, then clears the memory at a0, then adds 4 to a0, then loops back while counting down d0, then loads the address of a fixed memory address into a0, then copies 376 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then returns.
- `setup_character_data`: Sets up character data by copying word values to memory locations, performing bit manipulation operations, and calling decoding routines with loop counters.
- `loop_decode_character`: Decodes character data in a loop by calling a subroutine 16 times, decrementing a counter each iteration, and processing data through multiple memory addresses.
- `decode_character_data`: Decodes character data using lookup tables and bit manipulation operations, writing the decoded bytes to an output buffer while advancing pointers through a loop.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_movem_lea_movea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies a fixed memory address to a0, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `manage_dma_operations`: Manages DMA operations by configuring hardware registers, controlling bit states of memory locations, and executing loops with conditional branches based on counters and status checks.
- `process_graphics_data`: Processes graphics data by performing bitwise operations on memory values, XORing data with a global variable, and storing results in a destination buffer while counting down registers.
- `frag_move_eor_dbra_andi_rts`: Short code fragment that copies the memory at a3 (advancing a3) to d1, then exclusive-ors d1 into d0, then loops back while counting down d7, then masks d0 with an address, then returns.
- `initialize_graphics_structure`: Initializes various fields of a graphics structure with predefined values, reads a status word from the structure, checks a bit condition, and updates the structure based on that condition.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at a4, then branches if the last result was not zero, then returns.
- `frag_bset_bclr_bsr_rts`: Short code fragment that sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then calls another routine, then returns.
- `frag_bset_bclr_rts`: Short code fragment that sets bit 3 of the memory at a5, then sets bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `frag_bset_btst_beq_bsr_bra_clr_rts`: Short code fragment that sets bit 1 of the memory at a5, then tests bit 4 of the memory at a4, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code, then clears a fixed memory address, then returns.
- `adjust_timing_parameters`: Modifies timing parameters by clearing and setting a bit in memory, performing conditional arithmetic operations, and updating a global variable through a loop with decrementing counters.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies 40 to d7, then calls another routine, then loops back while counting down d7, then calls another routine, then returns.
- `frag_tst_bmi_bpl_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was not negative, then returns.
- `frag_bclr_bsr_bset_rts`: Short code fragment that clears bit 0 of the memory at a5, then calls another routine, then sets bit 0 of the memory at a5, then returns.
- `decode_bit_stream_3`: Reads bits from a data stream and decodes them using a lookup table, writing decoded bytes to a destination buffer.
- `decode_bit_stream_2`: Processes a bit stream from a memory buffer using right rotation operations and branch conditions to decode values, then stores decoded byte.
- `decode_bit_stream`: Processes a bit stream from a memory buffer using right rotation operations and branch conditions to decode values, then stores decoded bytes.
- `decode_bits`: Processes bit streams from a memory buffer using right rotation operations and branch conditions to decode values, then stores decoded bytes into another memory area while managing control flow based on bit patterns.
- `frag_ori_bra`: Short code fragment that merges an address into d0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (clr.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `conditionally_copy_sprite_data`: Tests bit 4 of d0 and, if clear, loads a fixed address into a3, sets d2 to 4, and calls another routine to copy sprite data from an indexed table.
- `copy_sprite_data_from_indexed_table`: Computes an index by combining d1 shifted left three bits with d2, looks up a byte from a table at a fixed address, multiplies it by six hundred thirty to get an offset into a source data block.
- `update_sprite_position_and_flags`: Reads a global counter and conditionally selects a sprite descriptor pointer from a table at a fixed address.
- `decode_chunky_to_planar_bitmaps`: Advances a global scroll offset by a computed amount, then decodes chunky pixel data from multiple source tables into planar bitmap buffers at several screen destinations.
- `draw_line_in_sprite_channel`: Draws a line segment across sprite channels by computing a Bresenham-style step value from the pixel extents in d0-d3, then loops writing copper-list commands (sprite control and position data) into a display buffer at a fixed address through a pointer table.
- `compute_sprite_direction_and_allocate`: Reads two coordinate pairs from d0/d1 and d2/d3, offsets each by 80 decimal, masks them to 7-bit and 9-bit fields, then compares the pairs to determine a relative direction encoded as one of four constants ORed into a control word in d4.
- `initialize_sprite_from_template_data`: Copies fields from a source structure into a destination sprite slot: writes a control word of an address to offset 96, copies a long value from the source at offset a fixed address to offset 116, copies two words from offsets a fixed address and a fixed address to offsets 134 and 120, and stores 8737 at offset 150.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_move_rts`: Short code fragment that copies the memory at a1 to a0, then copies the memory at an offset from a0 to the memory at an offset from a1, then returns.
- `set_coprocessor_or_clear_sprite_fields`: If the pointer in a1 is non-null and its field at offset 4 is also non-null, stores that value into offset 50 of the structure in a6 and writes it to the COP2LCH hardware register at a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_sprite_slot_from_template`: Adds a global index to a0 to locate a sprite slot, checks whether a global counter exceeds 15, then writes a control value of an address at offset 64, copies d1 into offset 84, reads two words from the structure in a1 at offsets 8 and 6 into offsets 102 and 88, stores 8737 at offset 118, increments the slot counter and a global long counter, and advances a linked-list pointer by 64 bytes masked to 960.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6, then copies 14512 to the memory at an offset from a6, then copies the memory at an offset from a1 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_addq_addi_andi`: Short code fragment that copies d1 to the memory at an offset from a0, then copies an indexed entry from a1 to the memory at an offset from a0 (2 times in a row), then copies 8737 to the memory at an offset from a0, then adds 1 to a fixed memory address (2 times in a row), then adds 64 to a fixed memory address, then masks a fixed memory address with 960.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_addq_addi_andi_tst_bne_jsr`: Short code fragment that copies an indexed entry from a1 to the memory at an offset from a0, then copies 8737 to the memory at an offset from a0, then adds 1 to a fixed memory address (2 times in a row), then adds 64 to a fixed memory address, then masks a fixed memory address with 960, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `advance_sprite_frame_counter`: Increments a global frame counter at offset 74 of a base structure, advances a scroll position by 64 pixels masked to bits 6 through 9, and conditionally calls another routine when a flag is zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `iterate_sprites_update_visibility`: Loops through sprite slots advancing an index by 2 and masking it, calling a helper routine when the index wraps to zero.
- `update_frame_timing_and_iterate_sprites`: Stores 896 into a global variable, reads a timestamp from a global word, computes the difference from a stored previous value, and if positive stores it as a delta.
- `handle_keyboard_port_interrupt`: On a CIA port interrupt, reads the serial data register from SDR, pulses the timer bit in CRA to latch it, and toggles individual bits of a global byte based on comparing the XOR-ed value against eight constants.
- `copy_bitmask_fragment_blit_data`: Decrements a global countdown; if it goes negative, clears two globals and returns.
- `load_fragment_tile_data`: Loads tile data for map fragments by copying blocks of longwords and words from several source tables into a destination buffer indexed by fragment number, using bit flags in a control structure to select which data sets to copy.
- `allocate_or_release_sprite_slot`: Computes an offset from d2 shifted left by 5 into a global sprite table.
- `dispatch_map_event_action`: Dispatches on an event type in d0, branching to different handlers for values 1, 6, 7, and 10, or initializing a sprite entry at the table in a2 when d0 is zero by writing flag bytes and calling a tile-loading routine.
- `dispatch_fragment_load_request`: Dispatches on a command value in d0, branching to specialized handlers for values 1, 2, 5, 6, 7, 8 and 11 or returning early if zero.
- `update_sprite_state_byte`: Compares a global index in d1 against a global variable and branches away if they differ.
- `frag_lea_move_lsl_cmpi_beq_bra`: Short code fragment that loads the address of a fixed memory address into a3, then copies d2 to d4, then shifts d4 left by 5, then copies d1 to d3, then shifts d3 left by 5, then compares an indexed entry from a3 with 2, then branches if the last result was zero, then copies an indexed entry from a3 to d3, then jumps to another point in the code.
- `resolve_collision_overlap`: Reads a byte from offset 86 of one structure indexed by d4, masks it with 127, and compares it to a byte at offset 22 of another structure indexed by d3.
- `clear_struct_and_update_flags`: Stores a byte from d5 into a structure at offset 20 indexed by d3 and into a global variable, then clears eight longwords at offsets 64 through 92 of the structure in a3 indexed by d4.
- `frag_lea_move_lsl_bra`: Short code fragment that loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies d1 to d3, then shifts d3 left by 5, then copies an indexed entry from a2 to an indexed entry from a3 (2 times in a row), then jumps to another point in the code.
- `advance_sprite_animation_frame`: Reads a global frame counter, increments it, and tests successive bits in a bitmask byte at offset 23 of a table entry indexed by d1 times 32, looping up to eight times via dbne.
- `dispatch_event_type_initialize_slot`: Dispatches on an event type in d0, branching to specialized handlers for types 1, 5, 6, 7, 8, and 10 or to a fallback for unrecognized values.
- `accumulate_resource_percentages`: For event type 28 (and branching for type 25), reads four byte values at offsets 26 through 29 of a 32-byte sprite table entry indexed by d1 shifted left by 5, and adds each to a corresponding global accumulator.
- `frag_lea_move_lsl_bra_2`: Short code fragment that loads the address of a fixed memory address into a3, then copies d1 to d3, then shifts d3 left by 5, then copies an indexed entry from a3 to d3, then jumps to another point in the code.
- `dispatch_sprite_init_by_type`: Compares d0 against sprite type constants 1, 5, 6, 8, and 10, branching to a specialized handler for each match or to an error path if zero is not matched.
- `initialize_sprite_slot_fields`: Clears a global word, sets offset 0 of a structure to 255 then to 248, copies a byte from offset 31 of a table into offset 2 of the structure, and zeroes bytes at offsets 4, 6, and 8.
- `frag_lea_move_lsl_bra_3`: Short code fragment that loads the address of a fixed memory address into a3, then copies d1 to d3, then shifts d3 left by 5, then copies an indexed entry from a3 to d3, then jumps to another point in the code.
- `validate_and_copy_sprite_channels`: Rejects sprite types 25 and 28, checks that the target sprite slot at offset 64 in the sprite table is free, then verifies that each of four channel bytes (offsets 26 through 29) in the source sprite record is either free or matches a sentinel value in a global variable.
- `dispatch_scene_command_by_type`: Dispatches on a command type in d0 by branching to one of several handlers for values 1, 2, 5, 6, 7, or 8; if d0 is zero it clears bit d1 in a global bitmask at a fixed address, computes an offset as d1 multiplied by 1024 into a table at a fixed address, zeroes 256 bytes (128 longword pairs) at that location via a loop, clears a 16-bit flag at a fixed address, and then branches to another routine.
- `frag_lea_move_lsl_bra_4`: Short code fragment that loads the address of a fixed memory address into a3, then copies d1 to d3, then shifts d3 left by 5, then copies an indexed entry from a3 to d3, then jumps to another point in the code.
- `render_tile_block_and_mark_collisions`: Selects a tile block by bit index, reads camera coordinates from globals, unpacks 32-bit tile data into 16-bit entries across a 7-by-7 grid with vertical repetition, zeroes a collision bitmap region, then iterates an entity table to set collision bits for entities overlapping the viewport bounds.
- `initialize_map_tile_block`: Takes a 0-or-1 index, computes a 48-byte-strided block base, and if a per-index flag in a global bitmask is clear, zeroes 48 entries of a sprite descriptor array then copies 12 entries from a template table.
- `frag_moveq_and_lsl_lea_movea_jmp`: Short code fragment that loads 15 into d1, then masks d1 with a fixed memory address, then shifts d1 left by 2, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to a1, then jumps to the address in a1.
- `dispatch_state_machine_event`: Dispatches on a 16-bit argument in d0 with values zero, two, or four to handle different state transitions.
- `frag_tst_beq_cmpi_rts`: Short code fragment that tests d0, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then compares d0 with 4, then branches if the last result was zero, then returns.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `frag_cmpi_beq_bne_clr_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then compares a fixed memory address with 3, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `check_and_activate_triggered_slot`: Clears a global word at a fixed address, then reads a byte from a fixed address and exits if it is not greater than 70.
- `initialize_transition_from_pending_flag`: Tests a global long-word flag and exits if it is zero; otherwise clears that flag, checks that a separate global state word is also zero, reads two consecutive 16-bit globals as coordinate values, stores them into adjacent output words only when the second value does not exceed 160, and sets the state variable to one.
- `dispatch_on_state_value`: Compares d0 against constants 3, 2, 4, 5, and 0 in sequence, branching to different code addresses for each match.
- `initialize_globals_and_branch`: Clears two global words, sets a third to 15, stores constants 155 and 165 into two globals, writes the value 4063 and an address alternately into four consecutive longword globals, then branches unconditionally to another routine at address 10182.
- `dispatch_state_and_compute_sprite_index`: Checks a global state variable, branching to another routine if it equals 3 or falling through otherwise if it is not 2.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then loads 2 into d2, then calls another routine, then copies 5 to a fixed memory address, then returns.
- `decrement_counter_set_flag_six`: Checks a global flag and clears it if nonzero, then tests a countdown global; if conditions on two other globals are met (one greater than negative 5 and another at most 158), it copies two values from a source pair into destination globals, subtracts 6 from the countdown, clamps it to zero on borrow, and sets a state flag to 1.
- `toggle_direction_and_update_timer`: Toggles bit 0 of the byte at offset 11 in the structure pointed to by a1, then calls a boundary collision check routine with d5 set to 256.
- `allocate_and_init_sprite_slot`: If a global counter is below 230, bit 3 of a status flag is clear, and bit 3 at offset 19 of the structure in a1 is clear, it calls another routine and checks its result.
- `frag_move_lea_lsl_rts`: Short code fragment that copies a fixed memory address to d0, then loads the address of a fixed memory address into a2, then shifts d0 left by 5, then copies an indexed entry from a2 to d0, then copies d0 to a fixed memory address (5 times in a row), then returns.
- `dispatch_scene_state_transitions`: Tests a global state variable against values 3 and 2, branching to different paths for each.
- `check_tile_visibility_and_search_list`: Reads a global coordinate value and computes a clamped distance (minimum 11) from a second global variable, then tests a specific bit in a tile bitmask table at address a fixed address using the coordinate to index into it.
- `frag_move_lsr_bra`: Short code fragment that copies d1 to d2, then shifts d2 right by 3, then jumps to another point in the code.
- `compute_size_with_doubling_loop`: Reads two word values from offsets 0 and 4 of the structure in a1, sums them into d4, then repeatedly doubles d2 and adds it to d4 while doubling d0 and comparing against d4, branching out when d0 exceeds d4.
- `frag_move_add_lsr_bra`: Short code fragment that copies the memory at an offset from a1 to d2, then adds d2 to d2, then adds the memory at an offset from a1 to d2 (2 times in a row), then shifts d2 right by 5, then jumps to another point in the code.
- `frag_add_cmp_bgt_move_lsr_bra`: Short code fragment that adds d3 to d4 (2 times in a row), then adds d0 to d0, then compares d0 with d4, then branches if the comparison was greater, then copies the memory at an offset from a1 to d2, then adds the memory at an offset from a1 to d2, then shifts d2 right by 4, then jumps to another point in the code.
- `clamp_computed_size_and_call_handler`: Reads two word values from offsets 6 and 2 of the structure pointed to by a1, computes three times the value at offset 6 plus the value at offset 2 into d2, then shifts d2 right by 5.
- `decrement_counter_set_flag_eight`: Identical logic to R3 but subtracts 8 instead of 6 from the countdown global.
- `reset_pointers_and_clear_counters`: Loads the constant a fixed address into d0 and stores it as longwords into four consecutive globals at offsets a fixed address through a fixed address, then stores the low word into four globals in the 56802-56826 range and the high word (after swap) into four more.
- `return_linked_list_nodes_and_clamp`: Returns four singly-linked list nodes by unlinking each head, splicing it onto a tail pointer, and zeroing its first longword.
- `compute_sprite_addresses_from_state`: Reads a global state value, computes an index by subtracting it from 4 and masking with 7, then conditionally increments a counter and calculates a scaled offset via division.
- `fill_sprite_pair_display_table`: Fills up to 160 sprite pair entries across four display tables starting at fixed memory addresses, computing screen coordinates via signed division by a step value derived from the input parameter in d1 and looking up graphic pointers from a table indexed by the computed position.
- `fill_sprite_pair_table_loop`: Loops over a count in d7, accumulating position values in d4 and d2, writing masked bytes at offsets 3 and 1 of an entry pointed to by a3, copying the entry to a parallel structure at a4 with offset 8 added to byte 1, then loading two longwords from tables indexed by bits derived from d2 into offsets 4 of each entry.
- `dispatch_state_handler`: Compares a global state variable against values one through five and branches to the corresponding handler routine for each case, falling through to return if no match is found.
- `initialize_state_and_branch`: Clears a state flag, sets a global to 20, stores 65535 into another global, clears two more globals, writes the constants 3204 and a fixed address alternately into four longword globals, then branches unconditionally to another routine at address 10182.
- `tick_timers_and_advance_index`: Decrements a global timer; if it goes negative, clamps it to zero.
- `process_state_two_sprite_update`: Checks a global state variable for value 3 or 2, branching away otherwise.
- `process_state_machine_transitions`: Tests two guard globals (one must be non-positive, the other zero) before proceeding.
- `frag_move_clr_tst_beq_rts`: Short code fragment that copies a fixed memory address to d1, then clears a fixed memory address, then tests d1, then branches if the last result was zero, then copies 18 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (3 times in a row), then returns.
- `reset_pointers_and_clear_counters_2`: Loads the constant a fixed address into d0 and stores it as longwords into four consecutive globals, then writes the low word into four word-sized globals and the swapped high word into four more.
- `reset_scroll_and_sprite_defaults`: Checks whether a global word is at least 160 or another global is at least 2, branching out if either condition holds; if a third global is nonzero it branches to another routine.
- `compute_scroll_and_draw_sprites_2`: Reads a global variable as a guard; if nonzero, masks d1 to extract high nibble bits, combines with the upper byte of the same global shifted right by four to index three parallel lookup tables (at offsets a fixed address, a fixed address, and a fixed address), negating and complementing the indices when that value is ten or greater.
- `compute_scroll_and_draw_sprites`: Computes a combined index from d0 and d1, reads three bytes from lookup tables at offsets a fixed address, a fixed address, and a fixed address.
- `frag_cmpi_beq_tst_rts`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then tests d0, then branches if the last result was zero, then returns.
- `frag_move_clr_bra`: Short code fragment that copies an address to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies 10 to a fixed memory address, then jumps to another point in the code.
- `dispatches_on_state_value`: Compares d0 against constants 1 and 2, branching to different code paths for each match.
- `advance_frame_queue_counter`: Checks a global flag and a countdown timer, decrementing a counter from an initial value of 8 each time the timer expires.
- `iterate_sprite_entries_state_four`: Checks that a global state variable equals 4, clears it to 0, then loads a count from a global at a fixed address minus 1.
- `frag_lea_moveq_move_lsl_movea_jmp`: Short code fragment that loads the address of a fixed memory address into a2, then loads 0 into d1, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a2 to a2, then jumps to the address in a2.
- `compute_packed_viewport_dimensions`: Reads four coordinate globals, computes horizontal and vertical extents by right-shifting each pair by 4 bits, then packs the results into two global words: one stores twice the complement of the width, and the other combines the height shifted left by 6 with the width.
- `frag_lea_adda_move_lsl_addq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies the memory at a1 to d4, then shifts d4 left by 3, then copies a fixed memory address to an indexed entry from a1 (3 times in a row), then adds 1 to the memory at a1, then returns.
- `allocate_fragment_display_slots`: Selects an index from a global variable, reads up to three bytes from a table at offsets 0, 16, and 32, and writes them into consecutive display slots within a chip memory structure.
- `spawn_explosion_fragment_sequence`: Reads two coordinate values from globals, adjusts them, and spawns up to four explosion fragments into consecutive sprite slots starting at the current free slot.
- `allocate_display_entry_slots`: Calls a helper routine twice, each time writing a display entry of an address at offset 64, storing returned coordinates at offsets 84 and 88, setting a flag word to 8225 at offset 118, then advancing a slot counter and wrapping a pointer by adding 64 and masking with 960; skips writes when the counter exceeds 15.
- `frag_movea_jmp`: Short code fragment that copies a fixed memory address to a2, then jumps to the address in a2.
- `spawn_sprite_at_free_slot`: Scans an active sprite table of 32-byte entries for one whose two coordinate bytes match globals at a fixed address and a fixed address, building a bitmask of occupied quadrants; if all four quadrant bits are set it returns -1.
- `stores_descriptor_and_copies_buffer`: Stores the value 20 into a global, masks a global flag with 1 to select an index, saves d0 at that slot in a small table, then copies eight longs (32 bytes) from the structure pointed to by a1 into a table entry indexed by the same flag shifted left by 5.
- `check_dual_routine_match_advance_timer`: Checks that an input value equals 2 and that two global function-pointer slots both point to the same routine, then verifies a timer flag is nonzero and another counter is non-negative before checking a state variable equals 1.
- `check_sprite_collision_state_two`: When d0 equals 2, loads a base address at a fixed address into a3 and iterates over entries using a count from global a fixed address minus 1.
- `frag_move_rts_2`: Short code fragment that copies 40 to a fixed memory address, then copies 65532 to a fixed memory address, then returns.
- `frag_lea_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a3 into a3, then loops back while counting down d6, then returns.
- `set_bit_in_collision_mask`: When d0 equals 2, masks the word at offset 14 of a1 with 31 to get a bit index, reads a global longword at a fixed address into d1, sets that bit in d1, and if the result is nonzero stores 14 to a fixed address, writes d1 back to the global, and increments a byte at offset 11 of a1.
- `clear_bit_in_collision_mask`: When d0 equals 2, masks the word at offset 14 of a1 with 31 to get a bit index, reads a global longword at a fixed address into d1, clears that bit in d1, and if the result is zero stores 15 to a fixed address, writes d1 back to the global, and decrements a byte at offset 11 of a1.
- `frag_cmpi_bne_move_bsr_rts`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 26092 to d0, then calls another routine, then returns.
- `frag_cmpi_bne_move_bsr_rts_2`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 24718 to d0, then calls another routine, then returns.
- `frag_cmpi_bne_move_bsr_rts_3`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 25584 to d0, then calls another routine, then returns.
- `frag_cmpi_bne_move_bsr_rts_4`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 25256 to d0, then calls another routine, then returns.
- `increment_direction_and_load_speed`: When d0 equals 1, increments a word at offset 14 of a1, masks the result with 3 to select one of four entries from a table at 34104 indexed by twice the masked value, stores that word into offset 8 of a1, and writes 16 to a global at a fixed address.
- `update_vertical_scroll_position`: Reads a global at a fixed address, adds 1, clamps it to a maximum of 4, then shifts left by 2 to form a delta.
- `clamp_byte_at_offset_ten`: Computes a value from a global counter multiplied by 4, clamps it to a maximum of 16, adds it to the byte at offset 10 of the structure in a1, and wraps the result by subtracting 96 if it exceeds 95 before storing back.
- `increment_byte_with_direction_toggle`: Computes an increment from a global counter capped at 4 times 4, toggles bit 0 of the byte at offset 11 in a1 twice around the addition to temporarily flip direction, and stores the result into offset 10 only if it does not exceed 224.
- `frag_tst_bne_bsr_ori_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then calls another routine, then merges 254 into the memory at a4, then returns.
- `handle_multi_state_event_dispatch`: Dispatches on d0: when 1 it sets several globals to fixed values including 65535, 0, 31, 16, and three copies of 24, then conditionally changes a global at a fixed address from 1 to 3.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `decrement_timer_check_expiry`: Sets register d6 to 6, computes one plus a global variable into d0, then checks bit 5 of the flags byte at offset 8 of the structure in a1.
- `frag_move_bsr_beq_bne_btst_ori_bra`: Short code fragment that copies 160 to d5, then calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then merges 192 into the memory at an offset from a1, then copies 8000 to d2, then jumps to another point in the code.
- `process_sprite_state_machine`: Processes a sprite structure in a1 by checking a global flag at bit 4, toggling the animation frame bit at offset 11, then iterating through frames via a loop calling subroutines to advance animation.
- `frag_bsr_beq_bne_move_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_2`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_2`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_3`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_2`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `check_flag_and_set_timers`: Sets d6 to 6, computes a value from a global variable plus one, then checks bit 5 of the flags byte at offset 8 of the structure in a1; if clear it exits.
- `frag_move_bsr_beq_bne_btst_ori_bra_2`: Short code fragment that copies 160 to d5, then calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then merges 192 into the memory at an offset from a1, then copies 8000 to d2, then jumps to another point in the code.
- `process_sprite_frame_cycle`: Processes a sprite structure in a1 by checking a global flag bit, toggling a direction byte at offset 11, then iterating through frames via a helper call.
- `frag_bsr_beq_bne_move_bra_3`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra_2`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_4`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_4`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_5`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_6`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_2`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_3`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `decrement_timer_clear_flag`: Sets register d6 to 6, computes a value from a global variable plus one, then tests bit 5 of the flags byte at offset 8 of the structure in a1; if set it subtracts that value from the byte at offset 16 and branches out if no borrow occurred.
- `process_sprite_facing_left_state`: Loads 160 into d5 as a margin value, calls a distance computation routine and branches if it returns zero, then calls a boundary collision check and exits if that indicates no collision.
- `process_sprite_state_transition`: Processes a sprite structure in a1 by checking a global flag bit, toggling a direction byte at offset 11, then iterating over animation frames via a loop that calls subroutines to resolve sprite pointers and compute addresses.
- `frag_bsr_beq_bne_move_bra_5`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra_3`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_6`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_7`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_8`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_9`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_3`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_4`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `decrement_timer_clear_flag_2`: Sets register d6 to 6, computes a value from 1 plus a global word, then checks bit 5 of the flags byte at offset 8 of the structure in a1.
- `process_sprite_facing_right_state`: Loads 160 into d5 as a margin value, calls a distance computation routine and branches if it returns zero, then calls a boundary collision check and exits if that indicates no collision.
- `process_sprite_state_transition_2`: Processes a sprite structure in a1 by checking a global flag at bit 4, toggling a direction byte at offset 11, then iterating through remaining animation frames via a distance-based routine; when no further frames remain it sets the state byte at offset 20 to 7, ORs the byte at offset 8 with 192, and calls two subroutines including one that plays a sound effect with duration 8000.
- `frag_bsr_beq_bne_move_bra_7`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra_4`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_8`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_10`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_11`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_12`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_4`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_5`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 6 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `update_sprite_state_machine`: Processes a sprite structure in a1 by decrementing a countdown timer at offset 16 when bit 5 of the flags byte at offset 8 is set, triggering a global state change and exit if it underflows while the word at offset 14 is negative.
- `frag_cmpi_beq_tst_bne_bsr_ori_suba_move_6`: Short code fragment that compares d0 with 1, then branches if the last result was zero, then tests d0, then branches if the last result was not zero, then calls another routine, then merges 60 into the memory at a4, then subtracts 58048 from a4, then copies a4 to the memory at an offset from a1 (2 times in a row), then returns.
- `decrement_timer_and_set_flags`: Sets d6 to 60, computes a value from a global variable plus one, then tests bit 5 of the flags byte at offset 8 of the structure in a1; if set, subtracts the computed value from the byte at offset 16 and clears bit 5 when no borrow occurs.
- `check_flag_and_set_sprite_bits`: Loads 160 into d5, calls another routine and branches if it returns zero, then calls a second routine and branches if it returns nonzero.
- `process_sprite_animation_state`: Calls a routine to get a count, shifts it left by 3 and loops that many times decrementing a counter.
- `frag_bsr_beq_bne_move_bra_9`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_move_bra_5`: Short code fragment that calls another routine, then branches if the last result was zero, then copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_bne_move_bra_10`: Short code fragment that calls another routine, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_13`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_14`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 3 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_move_bra_15`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra_5`: Short code fragment that copies 4 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `calculate_distance_based_scroll_speed`: Computes the absolute horizontal and vertical distances from a structure in a1 to two global reference positions, takes the larger plus 100 as a divisor, divides a scaled value from d2 by it, then subtracts the result from a global scroll offset, negates a direction byte at offset 12, clears bit 3 of a status word, and sets sound effect globals based on a bitmask.
- `advance_sprite_frame_data`: Processes a sprite structure in a1 by reading its state byte at offset 20 and branching accordingly.
- `resolve_sprite_pointer_and_bitmask`: Looks up a sprite descriptor by indexing into a table at a fixed address using two bytes from the structure in a1, stores the pointer at offset 24 and a type byte at offset 21, then if the descriptor is valid clears an old bitmask entry in chip RAM and sets a new one, updating offsets 28 and 30 with the computed addresses.
- `copy_next_descriptor_block`: Reads a global counter at a fixed address, decrements it by one, and if the result is positive, uses it as an index into a table at a fixed address to copy eight consecutive 32-bit longs (32 bytes) from that table entry into the structure pointed to by a1 using post-increment addressing.
- `compute_chip_bitplane_addresses`: Sets a4 to the base of chip RAM at address e2c0, combines the low byte and the lower 5 bits of the byte at offset 2 from a1 into a bitplane index shifted left by 5 to form an address in a4, then extracts the lower 3 bits of the byte at offset 23 shifted left by 3 to form an indexed address into a table at cdd0 stored in a5.
- `frag_move_moveq_or_and_rts`: Short code fragment that copies the memory at a5 to d1, then loads 1 into d5, then merges d6 into d5, then masks d5 with an indexed entry from a4, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then copies 14 to a fixed memory address, then copies 25 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_moveq_or_and_rts_2`: Short code fragment that copies the memory at an offset from a5 to d1, then loads 1 into d5, then merges d6 into d5, then masks d5 with an indexed entry from a4, then returns.
- `frag_move_moveq_or_and_rts_3`: Short code fragment that copies the memory at an offset from a5 to d1, then loads 1 into d5, then merges d6 into d5, then masks d5 with an indexed entry from a4, then returns.
- `frag_move_moveq_or_and_rts_4`: Short code fragment that copies the memory at an offset from a5 to d1, then loads 1 into d5, then merges d6 into d5, then masks d5 with an indexed entry from a4, then returns.
- `check_entity_collision_conditions`: Compares the first byte of the structure in a1 against a global horizontal coordinate and the third byte against a global vertical coordinate, with additional checks on sign bytes at offsets negative 32 and negative 64 from a4 combined via AND with d4 and d5; returns 0 if all conditions fail or 1 if a match is found.
- `check_forward_right_collision`: Compares the byte at offset 0 of the structure in a1 against a global horizontal coordinate and the byte at offset 2 against a global vertical coordinate.
- `check_backward_left_collision`: Compares the byte at offset 2 of the structure in a1 against a global vertical coordinate, then tests mask bytes at offsets -1 and -2 relative to a4 ANDed with d4.
- `check_forward_left_collision`: Compares the byte at offset 2 of the structure in a1 against a global vertical coordinate, then tests mask bytes at offsets 1 and 2 relative to a4 ANDed with d4.
- `frag_movea_move_jmp`: Short code fragment that copies the memory at an offset from a5 to a6, then copies d5 to d4, then jumps to the address in a6.
- `frag_movea_move_jmp_2`: Short code fragment that copies the memory at an offset from a5 to a6, then copies d5 to d4, then jumps to the address in a6.
- `frag_movea_moveq_and_jmp`: Short code fragment that copies the memory at an offset from a5 to a6, then loads 1 into d4, then masks d4 with d5, then jumps to the address in a6.
- `frag_movea_move_jmp_3`: Short code fragment that copies the memory at an offset from a5 to a6, then copies d5 to d4, then jumps to the address in a6.
- `increment_sprite_timer_counter`: Tests bit 7 of the byte at offset 8 in a1 and returns if already set.
- `decrement_sprite_timer_counter`: Clears the upper two bits of the byte at offset 8 in a1, then tests bit 4 of the byte at offset 18.
- `check_boundary_margin_collision`: Adds d5 to the 16-bit word at offset 0 of a1 and compares against a global horizontal coordinate, then subtracts d5 twice more and compares again.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `frag_add_cmp_bpl_rts`: Short code fragment that adds a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not negative, then returns.
- `initialize_and_validate_pointer_table`: Clears 128 pairs of longwords (256 longs total) at a fixed global address starting at a fixed address by writing zero through a post-incrementing a1 in a loop.
- `build_bitmask_pointer_table`: Reads a long count from the address in a1, validates it is positive and at most an address, then computes a source pointer offset from a1.
- `reset_game_state`: Verifies a checksum against a global value, then clears multiple game state tables including player stats and entity arrays, resetting them to default values or zero.
- `compute_checksum_and_initialize`: Clears three global words at a fixed address, then computes an XOR-based checksum over a table starting at absolute address 2048 by subtracting each longword and XOR-ing with a constant.
- `initialize_memory_layout_and_copy_data`: Sets up multiple global pointer variables for chip RAM regions by reading a base address from a global variable and adding fixed offsets.
- `init_sprite_tables_and_color_ramps`: Generates four sets of sprite pixel data by copying source bytes into destination buffers with bitwise transformations including complement, negation, and offset adjustments across 64-byte rows.
- `initialize_level_geometry_and_sprites`: Clears game state variables, compacts a 128-entry sprite bounding-box table by removing entries whose bit is unset in a four-longword mask and adjusting remaining coordinates, then assigns new start-end pairs to freed slots.
- `initialize_audio_and_sprite_display_lists`: Builds display-list fragments by dispatching on a coordinate value in d0 across ranges (560-816, 816-944, 944-1008), computing tile indices from a table base and copying longword entries into the output buffer pointed to by a3.
- `copy_compressed_data_block`: Reads two 32-bit values from a table indexed by the low byte of d0, divides each by 6144 to obtain row and column coordinates, and calls a sub-routine when the height difference is at most 100.
- `frag_movem_lea_clr_sub_eori_cmpa_blt_cm`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a5, then clears d6, then subtracts the memory at a5 (advancing a5) from d6, then exclusive-ors 6536 into d6, then compares a5 with 38814, then branches if the comparison was less, then compares d6 with a fixed memory address, then jumps to another point in the code.
- `decode_compressed_data_into_buffer`: Reads a byte count from the input stream pointed to by a0, then decodes compressed data using bit-by-bit reads via lsr/roxl pairs on a shift register in d5.
- `decode_arithmetic_bitstream_1`: Reads six bits one at a time from a bitstream buffer pointed to by a0 using lsr/roxl pairs, assembling them into an index in d3, then reads three more bits into d1 as a count.
- `decode_arithmetic_bitstream_2`: Reads five bits one at a time from a bitstream buffer pointed to by a0 using roxl/lsr pairs, assembling them into an index in d3.
- `decode_arithmetic_bitstream`: Reads bits sequentially from a bitstream buffer pointed to by a0, using roxr.l to extract carry bits one at a time.
- `frag_ori_bra_2`: Short code fragment that merges an address into d0, then jumps to another point in the code.
- `frag_movea_clr_sub_eori_cmpa_bcs_lea_cm`: Short code fragment that copies 44502 to a0, then clears d7, then subtracts the memory at a0 (advancing a0) from d7, then exclusive-ors 6366 into d7, then compares a0 with 45990, then branches if the carry flag is set, then loads the address of a fixed memory address into a0, then compares d7 with the memory at an offset from a0, then jumps to another point in the code.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `toggle_cia_port_bit`: Tests a global flag and, if zero, computes a bit index from the lower two bits of another global variable plus three.
- `frag_lea_moveq_sub_eori_cmpa_bcs_cmp_br`: Short code fragment that loads the address of a fixed memory address into a4, then loads 14 into d2, then subtracts the memory at a4 (advancing a4) from d2, then exclusive-ors 453 into d2, then compares a4 with 23602, then branches if the carry flag is set, then compares d2 with a fixed memory address, then jumps to another point in the code.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_game_state_variables`: Loads a resource by identifier, conditionally initializes a structure if a global flag is zero, then populates four entries in a table at chip RAM offset 56560 with addresses spaced 40 bytes apart starting from an address in fast RAM.
- `process_input_event_message`: Reads a 16-bit event code from a global variable and dispatches on it: codes 4 through 13 increment a slot in a 10-byte table at offset a fixed address (masked to 5 bits) and clear the corresponding bit in a word-length flag register; codes 14 through 23 decrement that slot and clear the matching bit.
- `compute_byte_checksum_pair`: Reads four bytes from offsets zero through three of the buffer pointed to by a1 and accumulates them into two separate byte registers d0 and d1 using alternating XOR, subtraction, and addition operations.
- `finalize_checksum_bytes`: Continues checksum accumulation over bytes at offsets four through seven of the buffer in a1, adding to registers d0 and d1 with XOR and addition.
- `frag_movea_clr_sub_eori_cmpa_blt_lea_cm`: Short code fragment that copies 27766 to a2, then clears d6, then subtracts the memory at a2 (advancing a2) from d6, then exclusive-ors 536 into d6, then compares a2 with 49104, then branches if the comparison was less, then loads the address of a fixed memory address into a2, then compares d6 with the memory at an offset from a2, then jumps to another point in the code.
- `initialize_level_and_sprites`: Initializes the level by loading sprite definitions from compressed data tables, allocating sprite slots with budget-based overflow handling, copying 32-byte entries into a sprite buffer, and setting up hardware registers including DMA control.
- `merge_bitmask_patterns_into_buffer`: Divides a value in d0 by ten to index into a pattern table at a fixed address, then loops twenty-three times copying word-sized patterns from the table into a destination buffer pointed to by a1.
- `frag_movea_clr_sub_eori_cmpa_blt_lea_cm_2`: Short code fragment that copies 36592 to a4, then clears d7, then subtracts the memory at a4 (advancing a4) from d7, then exclusive-ors 224 into d7, then compares a4 with 45076, then branches if the comparison was less, then loads the address of a fixed memory address into a4, then compares d7 with the memory at an offset from a4, then jumps to another point in the code.
- `copy_bitmask_rows_from_table`: Reads a byte from a table indexed by a value loaded through a4, multiplies it to compute an offset into a source pattern table, then loops twenty times copying five word-sized entries per row from the source into the destination buffer in a3 using AND-then-OR masking.
- `wait_vpos_and_checksum`: Loops reading the vertical position register at a fixed address, waiting for it to equal -1 then -2, decrementing a counter in d0 each outer pass.
- `frag_jmp_movea_rts`: Short code fragment that jumps to another point in the code, then copies the top of the stack to a3, then returns.
- `store_pointer_and_compute_xor_value`: Stores the structure pointer from a0 into a global variable, then loads a table address into a1 and computes a value in d1 by subtracting a longword read through a1 (post-incremented) from 54 and XOR-ing the result with 234.
- `initialize_dma_and_audio_state`: Scans up to five hundred eleven bytes from offset two hundred fifty of the structure in a0 to find the first entry exceeding a running maximum, then computes addresses by multiplying that index by one hundred twenty-eight and adding offsets.
- `disable_dma_channels`: The routine writes to a global variable five times, the last write storing a value that sets bit 15.
- `advance_audio_playback_tick`: Saves all registers, increments a global byte counter, and compares it against a threshold byte loaded from a table; if the counter exceeds the threshold it resets the counter to zero.
- `initialize_audio_device_channels`: Loads the hardware base address into a5 and a device descriptor table pointer into a6, then calls the command dispatcher four times to initialize audio channels.
- `initialize_device_channel_entry`: Looks up or allocates a device channel entry from a table, populates it with parameters from a descriptor table indexed by a computed index (including audio pointer, length, and threshold values), then dispatches on the low nibble of the command byte to call one of several sub-handlers for device control commands such as stop, update, or play.
- `update_audio_channels_and_tracker`: Enables DMA by setting bit fifteen of the DMACON register, calls another routine twice to read timing values, then copies audio channel length and repeat data from a global structure into custom chip audio registers at offsets sixteen through fifty-two.
- `dispatch_device_command_nibble`: Dispatches on the low nibble of the command word at offset 2 of the structure in a6, handling stop, threshold lookup via a table scan, position adjustment with clamping to bounds, and timed movement toward a target position.
- `dispatch_device_command_nibble_2`: Dispatches on the low nibble of the command word at offset 2 of the structure in a6, handling stop, threshold lookup via a table scan, position read, and relative seek with clamping to bounds 113 and 856.
- `find_nearest_threshold_entry`: Searches a 74-byte table indexed by the direction byte at offset 18 of the structure in a6 for the first entry greater than or equal to the masked position word at offset 0, with a fallback to the last entry when bit 3 of the direction byte is set.
- `update_position_and_lookup_threshold`: Adjusts a position word at offset 16 of the structure in a6 by adding or subtracting a byte from offset 23 depending on a direction flag at offset 22, clamping it against a limit at offset 24 and clearing that limit when reached.
- `dispatch_control_byte_commands`: A large multi-branch dispatcher that reads a command byte from offset 3 of the structure in a6 and jumps to one of several handlers.
- `dispatch_device_control_commands`: Calls another routine, then dispatches on the low nibble of offset 2 in the structure at a6 to handle device control commands including updating a scroll position from a signed byte field, setting volume and pan values, toggling the fire button via CIAA_PRA bit 1, adjusting audio playback address with clamping, and writing nibbles into configuration fields at offsets 30 and 31.
- `dispatch_audio_control_commands`: Stores the low nibble of the command byte at offset 3 into offset 18 of the structure in a6 as its first action.
- `negate_and_advance_string`: The routine updates a signed byte field using a nibble from a byte at offset 1F and a table of values, then clears the field if its high bit is set.
- `other_routine`: The routine contains an infinite loop with no operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_encryption_data`: Loads a byte from memory, uses it as an index to calculate a shift amount, performs bit manipulation operations on a global variable, and updates multiple global variables with values read from memory tables.
- `decode_and_execute`: Decodes byte sequences from memory using lookup tables, stores results to specific memory locations, performs XOR operations on a register, then executes a jump table.
- `update_memory_operands`: Reads bytes from a table using values from a data stream as indices, writes the retrieved bytes to specific memory locations, and performs XOR operations on a value in memory.
- `update_encryption_table_3`: Reads bytes from a buffer through a pointer, uses them as indices into another table, stores results to global variables, and performs XOR operations on a word in a global array.
- `update_encryption_table_1`: Reads bytes from a buffer through a pointer, uses them as indices into another table, stores results to global variables, and performs XOR operations on a 16-bit value at a fixed offset.
- `update_encryption_table_2`: Reads bytes from a buffer through a pointer, uses them as indices into another table, stores results to global variables, and performs XOR operations on a value in a structure.
- `update_encryption_table`: Reads bytes from a buffer through a pointer, uses them as indices into another table, stores results to global variables, and performs XOR operations on a word in memory with a constant value.
- `frag_addq_move_bra_tst_beq_lea_jmp`: Short code fragment that adds 2 to a6, then copies an address to d2, then jumps to another point in the code, then tests d4, then branches if the last result was zero, then copies an indexed entry from a2 to d0, then loads the address of an indexed entry from a2 into a4, then copies an indexed entry from a2 to d7, then jumps to another point in the code.
- `decrypt_and_store`: Reads bytes from a buffer through a pointer, uses them as indices into a table, stores results to global variables, and performs XOR operations on a memory location.
- `decrypt_and_xor_2`: Reads bytes from a buffer through a pointer, uses them as indices into a table, stores results to global variables, and performs XOR operations on a value in a structure.
- `decrypt_and_xor`: Reads bytes from a buffer through a pointer, uses them as indices into a table, stores results to global variables, and performs XOR operations on a memory location with a constant value.
- `calculate_shift_indices`: Reads a byte from memory, uses it as an index to calculate a shift amount, then performs bit manipulation operations on a global variable using that shift value.
- `update_smc_operands`: Reads byte values from a table using indices from a data stream, writes them to specific memory locations, and toggles a word value at a fixed offset multiple times.
- `update_encrypted_data`: Reads bytes from a table using values from a4 as indices, writes them to global variables, and XORs a word value with memory at a6 offset 42 multiple times.
- `update_encryption_table_4`: Reads a byte from memory, uses it as an index to calculate a shift amount, then performs bit manipulation operations on a global variable us.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_jmp`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_swap_rts`: Short code fragment that copies d1 to a fixed memory address, then swaps the halves of d1, then copies d1 to a fixed memory address, then copies d2 to a fixed memory address, then swaps the halves of d2, then copies d2 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ext_or_rts`: Short code fragment that sign-extends d0, then merges d0 into a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compare_and_store`: Compares values from a table with registers, updates a global variable with a constant if all comparisons pass, then returns.
- `frag_addq_dbra_rts`: Short code fragment that adds 1 to d2, then adds 8 to a1, then loops back while counting down d7, then returns.
