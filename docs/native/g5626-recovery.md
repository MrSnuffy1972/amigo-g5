# Game 5626 (Leander (1991)(Psygnosis)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05626). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (912976 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 139 of 139 named (0 author symbols), 139 of 139 described (56 by rule, 42 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1016 of 1016 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2560 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2809 of 2809 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 108734 |
| code | 12732 |
| data | 790471 |
| padding | 15 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf:bootblock | 1 | 66 | 3 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf boot-block load | 1 | 556 | 39 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf boot-block load | 1 | 382 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1231 | 46 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 90 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 144 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 227 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 99 | 5 |
| Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf bytes 5632-8192 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Leander (1991)(Psygnosis)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf: custom-format (non-DOS) disk, 1740 non-empty blocks: matched against track-loaded segments
- Leander (1991)(Psygnosis)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Leander (1991)(Psygnosis)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf: the boot block reads 108544 bytes from disk offset 792576 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500-unpk00): 706 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 82 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 50 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 138 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Leander (1991)(Psygnosis)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf: bytes 5632-8192 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate, 1 address+address
- Leander (1991)(Psygnosis)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf: 3 logged loads cover 115712 bytes of the image
- Leander (1991)(Psygnosis)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Leander (1991)(Psygnosis)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf: blocks 19-19 (bytes 9728-10240) outside the filesystem hold data, not code (opcode density 0.020, entropy 0.57)
- 1 never-loaded region(s), 2560 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 781312 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf:bootblock

- `bootblock_load_and_launch`: Calls a helper routine, sets up an IO request structure at offset 28 of the structure in a1 for chip memory, then attempts to allocate memory blocks of decreasing size (a fixed address units with type 4, a fixed address with type 2, a fixed address with type 4) via AllocMem.
- `frag_move_lea_moveq_dbra_bra`: Short code fragment that copies 384 to a fixed memory address, then copies 0 to a fixed memory address, then loads the address of a location in the code into a5, then loads the address of a fixed memory address into a6, then loads 63 into d0, then copies the memory at a5 (advancing a5) to the memory at a6 (advancing a6), then loops back while counting down d0, then jumps to another point in the code.
- `frag_lsr_move_cmp_beq_dbra_rts`: Short code fragment that shifts d7 right by 5, then copies d7 to the stack, then copies a fixed memory address to d7, then compares d7 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d7, then loops back while counting down d7, then returns.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf boot-block load

- `frag_cmpi_beq_bra`: Short code fragment that compares d1 with 5, then branches if the last result was zero, then compares d1 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `init_disk_buffer_and_search`: Stores the buffer pointer from a0 into a global variable, sets an offset to 4096 and another to 5632, then calls a disk seek routine.
- `frag_movea_bset_bclr_btst_bne_rts`: Short code fragment that copies a fixed memory address to a6, then sets bit 3 of a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bset_movea_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies a fixed memory address to a6, then returns.
- `poll_joystick_fire_button`: Calls another routine, sets bit 1 of the CIA secondary data port register, then enters a loop that tests bit 4 of the CIA primary data port register (joystick fire).
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (asr.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `seek_track_and_decode_disk`: Seeks the disk drive head by stepping the CIAB motor-direction and side-select lines until a target track count matches, sets the drive-ready LED, then programs the Amiga disk-controller registers (track pointer, sync marker, pulse width) and polls for an index pulse.
- `frag_move_and_lsl_or_rts_bra`: Short code fragment that copies the memory at a3 (advancing a3) to d4, then copies the memory at a3 (advancing a3) to d5, then masks d4 with d2, then masks d5 with d2, then shifts d4 left by 1, then merges d4 into d5, then returns, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `frag_ori_asr_bne_jsr_rts`: Short code fragment that merges 191 into d6, then shifts d1 right by 8, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_move_nop_movea_cmpa_bne_jmp`: Short code fragment that copies 20085 to a fixed memory address, then pauses for one no-operation step, then copies an address to a0, then copies 23702 to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a0 with an address, then branches if the last result was not zero, then copies 24806 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_movem_cmpi_beq_bra`: Short code fragment that saves registers on the stack, then compares d1 with 5, then branches if the last result was zero, then compares d1 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_addi`: Short code fragment that copies a0 to a fixed memory address, then copies 4096 to a fixed memory address, then copies a0 to d7, then adds 4258 to d7, then copies d7 to a fixed memory address, then copies 5632 to a fixed memory address.
- `frag_bsr_movem_clr_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then clears d0, then returns.
- `match_descriptor_and_store_fields`: Stores a1 into a global variable, then computes a pointer by subtracting 4258 from a global base pointer and compares two 32-bit fields at offsets 0 and 4 of the descriptor in a0 against entries in a table of 16-byte records pointed to by that pointer.
- `compare_entry_and_reload_display`: Advances a pointer in a2 by 16 bytes and increments a counter in d0, looping until the counter reaches 80.
- `frag_bset_bclr_btst_bne_rts`: Short code fragment that sets bit 3 of a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bset_bclr_rts`: Short code fragment that sets bit 3 of a fixed memory address, then sets bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then returns.
- `frag_jsr_bset_btst_beq_bclr_move_bra`: Short code fragment that calls another routine, then sets bit 1 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 2304 to d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_jsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then returns.
- `seek_floppy_and_read_track`: Calls an initialization routine, then reads a 32-bit value from a global variable and loops subtracting 5632 until the sign bit is set to compute a track number and side.
- `reset_floppy_and_read_track`: Pulses the floppy drive motor by toggling bits 1, 0, and then 0 of the CIAB Port B register, sets data register d7 to 2304, and calls a disk read-and-verify routine.
- `read_and_verify_disk_track`: Configures the floppy disk controller registers (disk length, track, sync, DMA) and reads sectors from the disk into a buffer, scanning for sync markers of value 17545 to locate each sector.
- `decompress_disk_sector_block`: Calls a helper routine to read a value into d5, extracts a high-byte pointer into a1 and a count from the low byte; if the count exceeds 40 it jumps away.
- `frag_clr_movea_tst_beq_adda_bra`: Short code fragment that clears a fixed memory address, then copies a fixed memory address to a0, then copies 24760 to a1, then tests the memory at a1, then branches if the last result was zero, then adds 4 to a1, then jumps to another point in the code.
- `frag_move_suba_cmpa_bne`: Short code fragment that copies the memory at a1 to d0, then subtracts 4 from a1, then compares a1 with 24756, then branches if the last result was not zero.
- `frag_movea_andi_clr_move_tst_beq_subi_b`: Short code fragment that copies 24800 to a1, then masks d0 with an address, then copies d0 to a2, then clears d0, then copies the memory at a2 (advancing a2) to d1, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `store_byte_and_check_sector`: Stores a byte from d1 through a0, increments a global byte counter at offset 24858, decrements a global longword counter at offset 24842, and branches if that counter reaches zero.
- `frag_clr_bclr_bset_move_jsr_bra`: Short code fragment that clears a fixed memory address, then clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 2304 to d7, then calls another routine, then jumps to another point in the code.
- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `frag_move_and_lsl_or_rts`: Short code fragment that copies the memory at a3 (advancing a3) to d4, then copies the memory at a3 (advancing a3) to d5, then masks d4 with d2, then masks d5 with d2, then shifts d4 left by 1, then merges d4 into d5, then returns.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `frag_ori_asr_bne_jsr_rts_2`: Short code fragment that merges 191 into d6, then shifts d1 right by 8, then branches if the last result was not zero, then calls another routine, then returns.
- `initialize_and_jump_to_loader`: Stores three long-word constants into global variables at offsets 4278, 4274, and 4266, then calls a floppy seek-and-read subroutine.
- `frag_not_cmp_bne_move`: Short code fragment that inverts d0, then compares d0 with 80, then branches if the last result was not zero, then copies 1 to a fixed memory address.
- `dispatch_key_code_to_handler`: Compares the byte in d0 against ASCII values 81 through 87 ('Q' through 'W') in sequence.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Two Live Crew][f Two Live Crew][t +8 Two Live Crew].adf boot-block load

- `fill_3d_bitmaps_from_seed`: For each of three source bitmaps (at offsets 4, 1064, and 2124 in chip memory), reads a seed longword and fills 8 rows of 32 pixels each by replicating that longword across every pixel position in the row, advancing one pixel per iteration.
- `decrement_sprite_attribute_planes`: Decrements 30 bytes across two sprite attribute planes (offsets 1 and 3, then offsets 5 and 7 within each 8-byte entry) by one, tests the second plane byte at offset 3, and if nonzero decrements a third set of 30 bytes across the same two planes plus an additional byte at offset 5.
- `configure_blit_and_start_dma`: Waits until bit 6 of the DMA control register is clear, then sets up a blit by loading source and destination pointers from registers a3 and a4, configuring modulo and size registers, and writing to the blitter control and interrupt enable registers.
- `frag_movea_jsr_adda_rts`: Short code fragment that copies a2 to a4, then calls another routine, then adds 5120 to a3, then adds 4096 to a4, then calls another routine, then adds 5120 to a3, then adds 4096 to a4, then calls another routine, then returns.
- `scan_table_entries_by_index`: Loops through a table at a fixed address indexed by a 16-bit counter in global memory, checking for a sentinel byte of 255 to exit or a value of 1 to branch elsewhere; otherwise stores the third byte of the entry into another global variable, increments the index by 14, and repeats.
- `frag_move_addq_st_bra`: Short code fragment that copies an indexed entry from a0 to a fixed memory address (2 times in a row), then adds 4 to a fixed memory address, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `parse_characters_and_call_handler`: Loops reading bytes from a buffer indexed by d0, converts space characters to a different value, computes a row and column offset into a table using division and multiplication, calls a handler routine with the computed address in a3, increments two global counters, and resets one counter when it reaches 1125.
- `frag_addi_bra`: Short code fragment that adds 4 to d0, then jumps to another point in the code.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `frag_tst_beq_clr_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_subi_cmpi_beq_rts`: Short code fragment that subtracts 64 from a fixed memory address, then compares a fixed memory address with 200, then branches if the last result was zero, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then copies 2 to a fixed memory address (3 times in a row), then returns.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address (3 times in a row), then jumps to another point in the code.
- `frag_lsr_move_cmp_beq_dbra_rts_2`: Short code fragment that shifts d0 right by 5, then copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_chip_and_jump_to_reset_2`: Stores three configuration values into global variables, calls a disk seek-and-decode routine, then writes all-ones to the custom DMA control register.
- `process_disk_command`: Dispatches on a command value in d1: command 5 resets a buffer pointer and size globals then calls another routine; otherwise it scans up to 80 sixteen-byte table entries comparing the first two words against data at a0, and on match copies offsets 8 and 12 of the entry into global variables before calling that routine.
- `frag_bset_bclr_btst_bne_rts_2`: Short code fragment that sets bit 3 of a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bset_bclr_rts_2`: Short code fragment that sets bit 3 of a fixed memory address, then sets bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then returns.
- `poll_port_and_toggle_bits`: Calls another routine, sets bit 1 of a port register, then enters a loop that tests bit 4 of the CIAA parallel register; while set it clears and re-sets bits 0 and 1 of the CIAB port register and calls a delay routine with value 900 in d0, otherwise it clears a global word and calls another routine.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `seek_disk_and_decode_track`: Seeks the disk drive to a target track by stepping the head one track at a time via CIA-B port bits with a delay between steps, then engages the motor.
- `combine_masked_values_with_shift`: Pops two 32-bit values from the stack pointer in a3, masks each with d2, shifts the first left by one bit, ORs them into d5, and returns; the trailing instruction writes the value of the COLOR00 hardware register to another custom chip register.
- `frag_ori_asr_bne_jsr_rts_3`: Short code fragment that merges 191 into d6, then shifts d1 right by 8, then branches if the last result was not zero, then calls another routine, then returns.
- `reset_chip_and_jump_to_reset`: Stores three configuration values into global variables, calls a disk seek-and-decode routine, then writes all-ones to the custom DMA control and interrupt enable registers to reset them.
- `decompress_arithmetic_coded_stream`: Decodes an arithmetic-coded compressed stream by reading variable-length bit decisions from a backward-scanning source pointer, using lookup tables at offsets 104, 112, and 122 to select literal bytes or back-references with lengths and distances.
- `frag_moveq_jsr_rts`: Short code fragment that loads 0 into d1, then calls another routine, then returns.
- `call_another_routine_repeatedly`: Calls another routine six times in sequence and then returns.
- `frag_move_lea_jsr_tst_bne_rts`: Short code fragment that copies 0 to d2, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `retry_load_then_update_globals`: Calls another routine with a source address, destination address, and zero in d2, repeating until it returns zero; then calls a copy routine with two chip-RAM addresses, stores the destination address into a global variable, sets a 16-bit global to 1, and calls a final routine before returning.
- `retry_loading_then_initialize`: Calls a loading routine in a loop until it returns zero, passing a source address in a0 and destination in a1 with counter 8 in d2; after success it copies data between two chip memory addresses, then calls four additional subroutines in sequence, one of which receives the value 40 in d0.
- `retry_loading_then_copy_block`: Calls a loading routine repeatedly until it returns zero, passing a source address from a chip memory location and a destination in chip memory with counter 8 in d2; once successful it copies eight bytes between two adjacent chip memory addresses and returns.
- `load_block_from_first_source`: Clears d2, calls a loading routine with a source address from offset 5c36 in a word-sized table and destination at a fixed chip memory buffer; if the load succeeds (returns zero), calls a copy routine to transfer data from that buffer to an adjacent destination.
- `load_block_from_second_source`: Clears d2, calls a loading routine with a source address from offset 5c3e in a word-sized table and destination at the same fixed chip memory buffer; if the load succeeds (returns zero), calls a copy routine to transfer data from that buffer to an adjacent destination.
- `load_block_from_third_source`: Clears d2, calls a loading routine with a source address from offset 5c46 in a word-sized table and destination at the same fixed chip memory buffer; if the load succeeds (returns zero), calls a copy routine to transfer data from that buffer to an adjacent destination.
- `retry_loading_then_call_helpers`: Calls a loading routine in a loop until it returns zero, passing a source address from chip memory and a destination with counter 8 in d2; after success it calls two other routines, then copies data between two chip memory addresses eight bytes apart.
- `wait_and_call_in_loops`: Sets a counter to 63, then for each count waits until a global variable reads minus one, calls a subroutine 32 times, and decrements the counter until it reaches minus one.
- `count_up_waiting_and_calling`: Sets a counter to zero and counts up to 64, and each pass waits until a global variable reads minus one, then calls a subroutine 32 times.
- `wait_for_global_then_spin`: Waits until a global variable equals minus two, then spins forever in an empty loop.
- `lookup_nibbles_into_word`: Uses three fields of a source word as indices into a byte table at a computed base, combines the looked-up bytes with carries into one word, and stores it through a destination pointer.
- `initialize_blitter_and_memory`: Copies eight longwords from a fixed source into a fixed destination, clears 10000 longwords of memory, advances a counter with wrap-around, and writes a set of constants to blitter registers.
- `frag_cmpi_bne_move_lea_clr_rts`: Short code fragment that compares a fixed memory address with 144, then branches if the last result was not zero, then copies 992 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 33792 to a fixed memory address, then copies 33760 to a fixed memory address, then returns.
- `install_vector_and_enable_interrupts`: Stores a routine address into a global variable and then writes a constant value to another global variable.
- `handle_interrupt_request_flags`: Checks bit five of a global byte to call gated subroutines, otherwise writes bit six or bit four to the global variable while touching interrupt and custom registers.
- `perform_table_operations`: Clears a block of memory, copies a series of values from one table to another, calls another routine repeatedly, and then writes several zeroed longwords to a series of memory locations.
- `initialize_audio_channels`: Clears audio volume registers for all four channels and resets several global variables related to audio state and timing.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_amiga_audio_channels`: Updates a state machine variable and advances a pattern index if the state is not active.
- `execute_audio_command_entry`: Reads a 32-bit command entry from a table indexed by a counter, extracts an upper-nibble channel selector and a lower-nibble operation code, looks up audio sample parameters (pointer, length, loop offset) from two parallel tables, and writes the resolved values into the command structure.
- `update_limit_status`: Compares a value from a pointer against a threshold and updates a byte in a structure to indicate if the value is less than that threshold.
- `process_command_structure`: Dispatches on the low nibble of a command byte at offset 2 of a structure pointed to by a6, performing operations such as adding or subtracting a value from offset 3 against fields at offsets 16 and 18, storing results masked to 12 bits into the output structure in a5.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies a0 to a fixed memory address, then calls another routine (5 times in a row), then returns.
- `frag_move_ori_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (4 times in a row), then copies 16 to a fixed memory address, then copies 2 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 33024 to a fixed memory address, then merges 120 into a fixed memory address, then returns.
- `frag_bclr_moveq_dbra_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then loops back while counting down d0, then calls another routine, then returns.
- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 3000 to d6, then loops back while counting down d6, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bclr_bsr_bra_rts`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code, then returns.
- `wait_for_disk_and_pulse_port`: Tests bit 4 of the CIAA parallel register and if set calls a helper routine and loops back to re-test; once clear it enters a countdown loop that clears bits 1 and 0 then sets bit 0 of the CIAB port register, calls another routine each iteration, and decrements the counter.
- `configure_dma_and_poll_status`: Configures DMA parameters and disk controller registers before entering a loop that polls a global status byte while decrementing a counter.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d6 (2 times in a row), then tests bit 4 of d6, then branches if the last result was zero, then returns.
- `enable_interrupts_and_dma_channels`: Sets bits 7 and 3 then clears bit 3 in a hardware port register, then reads three global words, sets bit 15 on each to enable interrupts and DMA, and writes them to the interrupt enable, DMA control, and audio control registers respectively.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_intro_tables_and_interrupts`: Fills a 127-entry longword table with an increasing sequence, finds the largest value in a byte table to derive a scale, and builds thirty records from a source table.
- `initialize_dma_and_audio`: Stores a value from a memory location into a global variable and writes several values to DMA and audio volume registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `load_table_and_configure_cop`: Calls a table-loading routine with counter 8 and a source address, stores the resulting address into two global words, then waits for bit 7 of the vertical horizontal position register to become set; once set it writes to the DMA control register, loads a COPPER list address, reads the coprocessor jump register twice, and re-enables DMA.
- `clear_dma_memory`: Clears a 719-byte memory block starting at a fixed address, configures DMA control registers and coprocessor pointers using fixed addresses and values, then enables interrupts and DMA channels.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies 49208 to a fixed memory address, then returns.
- `frag_btst_bne_move_rte`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was not zero, then copies 64 to a fixed memory address, then returns from the exception.
- `frag_move_rte`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_movem_jsr_rte`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_btst_bne_move_rte_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was not zero, then copies 64 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_movem_jsr_rte_2`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `setup_display_dma`: Writes the same value to multiple memory locations in a display-related structure, then configures DMA channels and interrupt settings for video processing using fixed addresses and values.
- `load_data_table`: Iterates through a table to load multiple values from a source into a destination, either clearing the destination or copying data based on a specific byte value.
- `wait_for_variable`: Polls a global variable in a loop until it equals negative one, then writes two values to a global variable.
- `frag_move`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0 (5 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jmp`: Short code fragment that copies 32 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_global_values`: Calls another routine and then performs a series of writes to a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decode_packed_string_table`: Reads a bit-packed table of codes and copies the matching text string into a destination buffer, decoding one packed byte at a time.
- `wait_for_condition_and_set_flag`: Loops checking a global variable for equality with 1; if not equal it calls a routine that returns zero to break out of the loop, otherwise it calls two subroutines and waits until bit 7 of the CIAA parallel register clears; after breaking from the inner loop it sets the global variable to 1 and returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then returns.
- `frag_lea_adda_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies a1 to a fixed memory address, then returns.
- `frag_lea_move_rts_4`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then returns.
- `frag_cmpi_bne_jsr_move_lea_moveq_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then calls another routine, then copies 200 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 1 into d1, then calls another routine, then returns.
- `frag_jsr_lea_moveq_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 0 into d1, then calls another routine, then returns.
- `frag_movem_moveq_jsr_tst_bne_move_rts`: Short code fragment that saves registers on the stack, then loads 0 into d1, then calls another routine, then restores saved registers from the stack, then tests d0, then branches if the last result was not zero, then copies 628 to d4, then returns.
- `initialize_with_zero_parameter`: Checks a global variable for equality with 1, branching to skip the first initialization call if equal.
- `frag_movea_bra`: Short code fragment that copies a fixed memory address to a0, then jumps to another point in the code.
- `initialize_with_fifteen_parameter`: Checks the same global variable for equality with 1, branching to skip the first initialization call if equal.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_jsr_lea_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine (2 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_dispatch`: Disables interrupts via DMACON and INTENA, installs two interrupt handler vectors, resets POTGO, then calls several initialization subroutines.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `handle_blitter_interrupts`: Amiga custom-chip interrupt handler that checks bits 5, 4, and 3 of INTREQR. For bit 5 (blitter), it saves all registers, reads a global state variable, and dispatches to one of three sub-handlers based on whether the value is zero, four, or another value.
- `frag_lea_bclr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears bit 1 of the memory at a0, then copies 127 to the memory at an offset from a0, then copies 136 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then returns.
